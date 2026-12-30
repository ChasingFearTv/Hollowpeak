pub use crate::chunk_wire::Mesh;
#[cfg(test)]
use std::{collections::HashSet, sync::mpsc, time::Duration};
use crate::chunk_wire::{WorkerHello, encode_request};
use crate::java_worker::{JavaWorker, WORKER_TIMEOUT};
use crate::graphics::{DEFAULT_RADIUS, MAX_RADIUS, MIN_RADIUS};
#[cfg(test)]
use crate::java_worker::{REQUEST_RETAIN_BYTES, recycle_request, wait_worker};
#[cfg(test)]
use crate::chunk_wire::{handshake, receive, merge_deep, merge_deep_before_water, validate_mesh, words};
use crate::{
    journal::Journal,
    world::{Key, World, key},
};
use glam::{IVec3, Vec3};
use std::{
    collections::HashMap,
    io,
    time::Instant,
};

#[derive(Default)]
struct StreamTelemetry {
    worker: crate::profile::Samples,
    serialize: crate::profile::Samples,
    ready_wait: crate::profile::Samples,
    upload: crate::profile::Samples,
    edit: crate::profile::Samples,
    accepted: u64,
    discarded: u64,
}
impl StreamTelemetry {
    fn report(&self) -> String {
        let mut text = format!("Chunk responses: {} accepted / {} discarded\n", self.accepted, self.discarded);
        text.push_str(&self.serialize.report("Request serialization on main thread"));
        text.push_str(&self.worker.report("Worker round trip (generation + pipe + decode)"));
        text.push_str(&self.ready_wait.report("Ready packet wait for main thread"));
        text.push_str(&self.upload.report("Chunk GPU upload / CPU publish"));
        text.push_str(&self.edit.report("Block edit until its chunk is rebuilt"));
        text
    }
}
/// CPU streaming owns residency and edit ordering, not a graphics device.
/// The generic sink is statically dispatched and allows real headless tests.
pub(crate) trait MeshSink {
    fn retain_chunks(&mut self, center: Key, radius: i32);
    fn publish_mesh(&mut self, key: Key, mesh: &Mesh);
}
pub(crate) fn in_radius(key: Key, center: Key, radius: i32) -> bool {
    key.x.abs_diff(center.x).max(key.y.abs_diff(center.y)) <= radius as u32
}
/// Lanes that may load chunks. One more is kept for chunks the player changed,
/// so an edit never waits for a slow piece of new terrain. Leaves processor
/// time for the game itself, and more lanes brought little when measured.
fn load_lanes() -> usize {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    (threads / 2).saturating_sub(1).clamp(1, 4)
}
const EDIT_LANES: usize = 1;
/// Main thread time to spend on finished chunks in a frame, past the first.
const PUBLISH_BUDGET: std::time::Duration = std::time::Duration::from_millis(2);
/// A request the worker has not answered yet.
struct Flight {
    id: u32,
    key: Key,
    sent: Instant,
    /// Rebuilds a resident chunk after an edit, rather than loading a new one.
    edit: bool,
    /// Edited since it was sent, so the reply must be thrown away.
    stale: bool,
}
pub struct Stream {
    worker: JavaWorker,
    lanes: usize,
    flights: Vec<Flight>,
    next_id: u32,
    /// Resident chunks to rebuild, with the time of their first unseen edit.
    dirty: HashMap<Key, Instant>,
    settled_center: Option<Key>,
    resident_center: Option<Key>,
    radius: i32,
    telemetry: Option<StreamTelemetry>,
    pub log: Journal,
    pub(crate) flow: crate::flow::Flow,
}
impl Stream {
    pub fn start(seed: i32, bench: bool, log: Journal) -> io::Result<(Self, World)> {
        let candidate = std::env::args().any(|a| a == "--native-base")
            && (bench || std::env::args().any(|a| a == "--smoke"));
        Self::start_backend(seed, bench, log, cfg!(test), candidate, std::env::args().any(|a| a=="--smooth"))
    }
    #[cfg(test)]
    fn start_mode(seed: i32, bench: bool, log: Journal, verify: bool) -> io::Result<(Self, World)> {
        Self::start_backend(seed, bench, log, verify, false, false)
    }
    fn start_backend(seed: i32, bench: bool, log: Journal, verify: bool, native_base: bool, smooth: bool) -> io::Result<(Self, World)> {
        let profiling = std::env::args().any(|a| a == "--profile" || a == "--bench");
        let lanes = load_lanes() + EDIT_LANES;
        let (worker, WorkerHello { start, solid_ids, collision, ray_rules }) = JavaWorker::start(seed, bench, verify, native_base, smooth, profiling, lanes)?;
        Ok((
            Self {
                worker,
                lanes,
                flights: Vec::new(),
                next_id: 0,
                dirty: HashMap::new(),
                settled_center: None,
                resident_center: None,
                radius: DEFAULT_RADIUS,
                telemetry: profiling.then(StreamTelemetry::default),
                flow: Default::default(),
                log,
            },
            World {
                chunks: HashMap::new(),
                solid_ids,
                collision: Some(collision), ray_rules: Some(ray_rules),
                start,
            },
        ))
    }
    pub(crate) fn report_working_set(&self){
        self.worker.report_working_set();
        print!("{}", self.profile_report());
    }
    pub(crate) fn profile_report(&self) -> String {
        self.telemetry.as_ref().map_or_else(String::new, StreamTelemetry::report)
    }
    fn request(&mut self, k: Key) -> io::Result<()> {
        if self.flights.len() >= self.lanes { return Err(io::Error::other("Every generator lane is busy")); }
        let start = Instant::now();
        let mut msg = self.worker.buffer();
        encode_request(k, &self.log.edits, &mut msg)?;
        let sent = Instant::now();
        let id = self.next_id;
        self.worker.send(id, msg)?;
        self.next_id = id.wrapping_add(1);
        self.flights.push(Flight { id, key: k, sent, edit: self.dirty.contains_key(&k), stale: false });
        if let Some(t) = &mut self.telemetry { t.serialize.add(sent.saturating_duration_since(start)); }
        Ok(())
    }
    pub fn edit(&mut self, w: &mut World, p: IVec3, id: u16) -> io::Result<()> {
        if !w.can_edit(p) {
            return Ok(());
        }
        self.log.append(p, id)?;
        self.publish_edit(w, p, id);
        Ok(())
    }
    pub(crate) fn edit_plan(&mut self, w: &mut World, plan: &crate::doors::Plan, snapshot: Option<crate::journal::Snapshot>) -> io::Result<()> {
        self.edit_cells(w,plan.edits(),snapshot)
    }
    pub(crate) fn edit_cells(&mut self,w:&mut World,edits:&[crate::journal::Edit],snapshot:Option<crate::journal::Snapshot>)->io::Result<()> {
        if edits.iter().any(|&(p, _)| !w.can_edit(p)) { return Err(io::ErrorKind::InvalidInput.into()); }
        if let [(p, word)] = edits {
            if let Some((state, worn)) = snapshot {
                self.log.transaction(state, worn, crate::journal::Mutation::Block(*p, *word))?;
            } else { self.log.append(*p, *word)?; }
        } else {
            self.log.batch(edits, snapshot)?;
        }
        // Durable success is the only point at which geometry and invalidation
        // become visible. No request can observe half the pair.
        let wake=edits.iter().all(|&(p,id)|
            id==0 && w.word(p).is_some_and(|v|!crate::felling::natural(v)));
        if let [(p, word)] = edits {
            self.publish_edit(w, *p, *word);
        } else {
            // A large tree or support collapse can touch thousands of cells but
            // only a few chunk halos. Publish all cells before invalidation.
            let mut quadrants = HashMap::new();
            for &(p, word) in edits {
                let changed = w.edit(p, word);
                debug_assert!(changed, "preflighted edit must publish");
                let quadrant = ((p.x & 16) != 0) as u8 | (((p.z & 16) != 0) as u8) << 1;
                *quadrants.entry(key(p)).or_insert(0u8) |= 1 << quadrant;
            }
            self.settled_center = None;
            for (k, mask) in quadrants {
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        if halo_intersects(mask, dx, dz) {
                            self.invalidate(w, k + Key::new(dx, dz));
                        }
                    }
                }
            }
        }
        if wake {for &(p,_) in edits{self.flow.wake(w,p);}}
        Ok(())
    }
    fn publish_edit(&mut self, w: &mut World, p: IVec3, id: u16) {
        w.edit(p, id);
        self.settled_center = None;
        // Mesher samples a 16-cell halo, including diagonal light propagation.
        for z in (p.z - 16) >> 5..=(p.z + 16) >> 5 {
            for x in (p.x - 16) >> 5..=(p.x + 16) >> 5 {
                self.invalidate(w, Key::new(x, z));
            }
        }
    }
    fn invalidate(&mut self, w: &World, k: Key) {
        if w.chunks.contains_key(&k) { self.dirty.entry(k).or_insert_with(Instant::now); }
        for flight in &mut self.flights { flight.stale |= flight.key == k; }
    }
    /// A policy change invalidates both cached residency and settled state.
    /// Pending responses are still drained and tested against the new radius.
    pub fn set_radius(&mut self, radius: i32) {
        let radius = radius.clamp(MIN_RADIUS, MAX_RADIUS);
        if self.radius != radius {
            self.radius = radius;
            self.settled_center = None;
            self.resident_center = None;
        }
    }
    pub fn pump(&mut self, w: &mut World, g: &mut impl MeshSink, eye: Vec3, wait: bool) -> io::Result<bool> {
        let center = key(eye.floor().as_ivec3());
        if self.flights.is_empty() && self.settled_center == Some(center) {
            return Ok(true);
        }
        self.settled_center = None;
        let radius = self.radius;
        let near = |k: Key| in_radius(k, center, radius);
        // Evict outside the current neighborhood even while an old request is
        // in flight. A stale or slow worker must not keep an obsolete view alive.
        // Retain scans only run when the player actually crosses a chunk boundary.
        if self.resident_center != Some(center) {
            w.chunks.retain(|&k, _| near(k));
            self.dirty.retain(|&k, _| near(k));
            g.retain_chunks(center, radius);
            self.resident_center = Some(center);
        }
        let start = Instant::now();
        let mut wait = wait;
        while let Some(sent) = self.flights.iter().map(|f| f.sent).min() {
            let remaining = (sent + WORKER_TIMEOUT).saturating_duration_since(Instant::now());
            let packet = if std::mem::take(&mut wait) {
                self.worker.wait(remaining)?
            } else {
                match self.worker.poll()? {
                    Some(packet) => packet,
                    None if remaining.is_zero() => return Err(io::Error::new(io::ErrorKind::TimedOut, "Generator deadline exceeded")),
                    None => break,
                }
            };
            let at = self.flights.iter().position(|f| f.id == packet.id)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Generator answered an unknown request"))?;
            let flight = self.flights.swap_remove(at);
            let k = flight.key;
            let accepted = near(k) && !flight.stale;
            if let Some(t) = &mut self.telemetry {
                if let Some(received) = packet.received {
                    t.worker.add(received.saturating_duration_since(flight.sent));
                    t.ready_wait.add(Instant::now().saturating_duration_since(received));
                }
                if !accepted { t.discarded = t.discarded.saturating_add(1); }
            }
            if accepted {
                let upload_start = Instant::now();
                g.publish_mesh(k, &packet.mesh);
                w.chunks.insert(k, packet.chunk);
                let edited = self.dirty.remove(&k);
                if let Some(t) = &mut self.telemetry {
                    t.upload.add(upload_start.elapsed());
                    if let Some(edited) = edited { t.edit.add(edited.elapsed()); }
                    t.accepted = t.accepted.saturating_add(1);
                }
            }
            if start.elapsed() >= PUBLISH_BUDGET { break; }
        }
        while self.flights.len() < self.lanes {
            // A stale request does not count: its chunk may be asked for again
            // at once, and the number tells the two replies apart.
            let busy = |k: Key| self.flights.iter().any(|f| f.key == k && !f.stale);
            let changed = |k: Key| self.dirty.contains_key(&k) && !busy(k);
            let loading = self.flights.iter().filter(|f| !f.edit).count();
            let next = if loading + EDIT_LANES < self.lanes {
                next_request(center, radius, |k| w.chunks.contains_key(&k) || busy(k), changed)
            } else {
                next_request(center, radius, |_| true, changed)
            };
            let Some(k) = next else { break };
            self.request(k)?;
        }
        if self.flights.is_empty() { self.settled_center = Some(center); }
        Ok(self.flights.is_empty())
    }
}
// A cell in a 32x32 chunk reaches its own chunk and the neighbor on
// its side of each 16-cell midpoint. The four quadrant bits encode the
// exact union of the old per-cell +/-16 halo, including diagonals.
fn halo_intersects(mask: u8, dx: i32, dz: i32) -> bool {
    let x = match dx { -1 => 0b0101, 0 => 0b1111, 1 => 0b1010, _ => 0 };
    let z = match dz { -1 => 0b0011, 0 => 0b1111, 1 => 0b1100, _ => 0 };
    mask & x & z != 0
}
#[test]
fn batched_halo_matches_per_cell_invalidation() {
    for base in [Key::ZERO, Key::new(-3, 2)] {
        for mask in 1..16u8 {
            let mut old = HashSet::new();
            for z in 0..32 {
                for x in 0..32 {
                    let q = ((x >= 16) as u8) | (((z >= 16) as u8) << 1);
                    if mask & (1 << q) == 0 { continue; }
                    let px = base.x * 32 + x;
                    let pz = base.y * 32 + z;
                    for cz in (pz-16)>>5..=(pz+16)>>5 {
                        for cx in (px-16)>>5..=(px+16)>>5 { old.insert(Key::new(cx,cz)); }
                    }
                }
            }
            let mut new = HashSet::new();
            for dz in -1..=1 { for dx in -1..=1 {
                if halo_intersects(mask,dx,dz) { new.insert(base+Key::new(dx,dz)); }
            }}
            assert_eq!(old,new);
        }
    }
}
// A missing chunk under or immediately beside the player must not be delayed
// behind a distant remesh. Elsewhere retain the existing remesh preference and
// deterministic z/x traversal. The caller owns all residency and dirty state.
fn next_request(center: Key, radius: i32, loaded: impl Fn(Key) -> bool, dirty: impl Fn(Key) -> bool) -> Option<Key> {
    let mut best = None;
    for z in -radius..=radius {
        for x in -radius..=radius {
            let k = center + Key::new(x, z);
            let resident = loaded(k);
            let changed = dirty(k);
            if resident && !changed { continue; }
            let d2 = x*x + z*z;
            let tier = if !resident && d2 <= 2 { 0 } else { 1 };
            let score = (tier, d2 + if changed { 0 } else { 32 });
            if best.is_none_or(|(old, _)| score < old) { best = Some((score, k)); }
        }
    }
    best.map(|(_, k)| k)
}

#[test]
fn near_missing_chunks_precede_distant_remesh() {
    let c = Key::new(-15, 20);
    let far = c + Key::new(3, 3);
    let close = c + Key::new(0, -1);
    let distant = c + Key::new(2, 1);
    assert_eq!(next_request(c, DEFAULT_RADIUS, |k| k != c && k != close, |k| k == far), Some(c));
    assert_eq!(next_request(c, DEFAULT_RADIUS, |k| k != close, |k| k == far), Some(close));
    assert_eq!(next_request(c, DEFAULT_RADIUS, |k| k != distant, |k| k == far), Some(far));
    assert_eq!(next_request(c, DEFAULT_RADIUS, |_| true, |_| false), None);
    assert_eq!(next_request(c, DEFAULT_RADIUS, |_| false, |_| false), Some(c));
}

#[test]
#[ignore = "requires generator bridge and hp.Export"]
fn live_reference() {
    let fixture = World::decode(&std::fs::read("target/forest.hp1").unwrap()).unwrap();
    let (mut s, mut world) = Stream::start(5, true, Journal::default()).unwrap();
    // Full real worker export, not the synthetic offline fixture.
    let table = world.collision.as_ref().unwrap();
    assert!(table.boxes(0).is_empty());
    assert_eq!(table.boxes(80 | (1 << 8)), &[[0., 0., 0., 1., 0.5, 1.]]);
    assert_eq!(table.boxes(80 | (2 << 8)), &[[0., 0.5, 0., 1., 1., 1.]]);
    assert!(table.boxes(80 | (14 << 8))[0][4] > 1.);
    let k = key(world.start.floor().as_ivec3());
    s.request(k).unwrap();
    let packet = s.worker.wait(WORKER_TIMEOUT).unwrap();
    s.flights.clear();
    let expected = &fixture.chunks[&Key::splat(3)];
    assert_same_slice(&packet.chunk.cells, &expected.cells, "forest blocks", 5, k);
    assert_same_slice(&packet.chunk.density, &expected.density, "forest density", 5, k);
    assert!(!packet.mesh.leaves.is_empty() && !packet.mesh.grass.is_empty());
    world.chunks.insert(k, packet.chunk);
    world.spawn().unwrap();
    let p = world.start.floor().as_ivec3() - IVec3::Y;
    s.edit(&mut world, p, 80).unwrap();
    s.request(k).unwrap();
    let changed = s.worker.wait(WORKER_TIMEOUT).unwrap();
    assert_eq!(changed.chunk.cells[crate::world::index(p)], 80);
    // Exercise the actual wire material/shape metadata, not merely the synthetic
    // ray fixture. All edits here are in-memory on a disposable reference world.
    let slab = IVec3::new(k.x*32+12, 490, k.y*32+12);
    assert!(world.edit(slab, 80 | (1 << 8)));
    assert!(world.edit(slab + IVec3::Y, 30));
    assert!(world.edit(slab + IVec3::Y*2, 0));
    assert_eq!(world.pick(slab.as_vec3()+Vec3::new(0.5,2.5,0.5), Vec3::NEG_Y), Some((slab,slab+IVec3::Y)));
    // Real original door collision metadata and pair reload through the worker.
    let p=slab+IVec3::X*3;
    let q=p+IVec3::Y;
    assert!(world.edit(p,0));assert!(world.edit(q,0));
    let plan=crate::doors::placement(&world,p,77,|_|false).unwrap();
    s.edit_plan(&mut world,&plan,None).unwrap();
    let (plan,open)=crate::doors::toggle(&world,q).unwrap();assert!(open);
    s.edit_plan(&mut world,&plan,None).unwrap();
    s.flights.clear();
    s.request(k).unwrap();
    let packet=s.worker.wait(WORKER_TIMEOUT).unwrap();
    assert_eq!(packet.chunk.cells[crate::world::index(p)],77|0x0400);
    assert_eq!(packet.chunk.cells[crate::world::index(q)],77|0x0c00);
    let table=world.collision.as_ref().unwrap();
    assert_ne!(table.boxes(77),table.boxes(77|0x0400));
    assert_eq!(table.boxes(77|0x0400),table.boxes(77|0x0c00));
    let (mut other, _) = Stream::start(-123, false, Journal::default()).unwrap();
    other.request(Key::new(-4, -5)).unwrap();
    assert!(!other.worker.wait(WORKER_TIMEOUT).unwrap().mesh.v.is_empty());
}

// Verify the production branch too: the existing live_reference test enables
// Java verification, which alone does not exercise applyColumns.
#[test]
#[ignore = "requires prepared generator bridge and game assets"]
fn live_column_production() {
    for (seed, k) in [(5, Key::new(65, 58)), (-123, Key::new(-4, -5))] {
        let (mut oracle, _) = Stream::start_mode(seed, false, Journal::default(), true).unwrap();
        oracle.request(k).unwrap();
        let expected = oracle.worker.wait(WORKER_TIMEOUT).unwrap().chunk;
        drop(oracle);
        let (mut production, _) = Stream::start_mode(seed, false, Journal::default(), false).unwrap();
        production.request(k).unwrap();
        let actual = production.worker.wait(WORKER_TIMEOUT).unwrap().chunk;
        assert_same_slice(&actual.cells, &expected.cells, "blocks", seed, k);
        assert_same_slice(&actual.density, &expected.density, "density", seed, k);
        assert_same_slice(&actual.bio, &expected.bio, "biomes", seed, k);
        assert_eq!(actual.farm, expected.farm, "town at {seed} {k:?}");
    }
}

#[test]
fn worker_mesh_indices_are_local() {
    let shallow = vec![0; 21];
    let deep = vec![0; 21];
    assert!(validate_mesh(&shallow, &[0, 1, 3]).is_err());
    assert!(validate_mesh(&shallow[..20], &[0, 1, 2]).is_err());
    let mut v = shallow.clone();
    let mut i = vec![0, 1, 2];
    assert!(merge_deep(&mut v, &mut i, deep.clone(), vec![0, 1, u32::MAX]).is_err());
    assert_eq!(v, shallow);
    assert_eq!(i, vec![0, 1, 2]);
    merge_deep(&mut v, &mut i, deep, vec![2, 1, 0]).unwrap();
    assert_eq!(v.len(), 42);
    assert_eq!(i, vec![0, 1, 2, 5, 4, 3]);
}

#[test]
fn worker_handshake_and_deadline() {
    let mut bytes = b"HPL9".to_vec();
    bytes.extend(1.5f32.to_bits().to_be_bytes());
    bytes.extend((-20.0f32).to_bits().to_be_bytes());
    bytes.extend([1u8; 256]);
    bytes.extend(crate::collision::fixture(&[crate::collision::FULL], |_| 0));
    bytes.extend([0u8; 513]);
    assert_eq!(handshake(&mut &bytes[..], 5).unwrap().start, Vec3::new(1.5, 0., -20.));
    assert!(handshake(&mut &bytes[..20], 5).is_err());
    assert!(handshake(&mut &bytes[..bytes.len()-1], 5).is_err());
    let mut old = bytes.clone();
    old[3] = b'8';
    assert!(handshake(&mut &old[..], 5).is_err());
    bytes[12] = 2;
    assert!(handshake(&mut &bytes[..], 5).is_err());
    let (tx, rx) = mpsc::channel::<io::Result<u32>>();
    assert_eq!(wait_worker(&rx, Duration::ZERO).unwrap_err().kind(), io::ErrorKind::TimedOut);
    tx.send(Ok(42)).unwrap();
    assert_eq!(wait_worker(&rx, Duration::ZERO).unwrap(), 42);
    drop(tx);
    assert_eq!(wait_worker(&rx, Duration::ZERO).unwrap_err().kind(), io::ErrorKind::BrokenPipe);
}

#[test]
#[ignore = "requires prepared bridge and original game assets"]
fn live_native_base_production() {
    for (seed, k) in [(5, Key::new(65, 58)), (-123, Key::new(-4, -5)), (1337, Key::new(150, -122)), (67, Key::new(-310, 262))] {
        let (mut oracle, _) = Stream::start_backend(seed, false, Journal::default(), true, false, false).unwrap();
        oracle.request(k).unwrap();
        let expected = oracle.worker.wait(WORKER_TIMEOUT).unwrap();
        drop(oracle);
        let (mut candidate, _) = Stream::start_backend(seed, false, Journal::default(), false, true, false).unwrap();
        candidate.request(k).unwrap();
        let actual = candidate.worker.wait(WORKER_TIMEOUT).unwrap();
        assert_same_slice(&actual.chunk.cells, &expected.chunk.cells, "blocks", seed, k);
        assert_same_slice(&actual.chunk.density, &expected.chunk.density, "density", seed, k);
        assert_same_slice(&actual.chunk.bio, &expected.chunk.bio, "biome", seed, k);
        assert_eq!(actual.chunk.farm, expected.chunk.farm, "town {seed} {k:?}");
        assert_same_slice(&actual.mesh.v, &expected.mesh.v, "vertices", seed, k);
        assert_same_slice(&actual.mesh.i, &expected.mesh.i, "indices", seed, k);
        assert_eq!(actual.mesh.water, expected.mesh.water, "water {seed} {k:?}");
        assert_eq!(actual.mesh.shadow_indices, expected.mesh.shadow_indices, "daylight index range {seed} {k:?}");
        assert_same_slice(&actual.mesh.grass, &expected.mesh.grass, "grass", seed, k);
        assert_same_slice(&actual.mesh.leaves, &expected.mesh.leaves, "leaves", seed, k);
        assert_same_slice(&actual.mesh.furniture, &expected.mesh.furniture, "furniture", seed, k);
    }
}

#[test]
#[ignore = "requires prepared generator bridge and game assets"]
fn live_smooth_mode_uses_density_and_canonical_mesh() {
    let (mut s,mut w)=Stream::start_backend(5,false,Journal::default(),false,false,true).unwrap();
    assert!(w.has_smooth_terrain());
    let k=key(w.start.floor().as_ivec3());
    for z in -1..=1 { for x in -1..=1 {
        let neighbor=k+Key::new(x,z);
        s.request(neighbor).unwrap();
        let packet=s.worker.wait(WORKER_TIMEOUT).unwrap();
        s.flights.clear();
        if neighbor==k { assert!(!packet.mesh.v.is_empty()); }
        w.chunks.insert(neighbor,packet.chunk);
    } }
    w.spawn().unwrap();
    let mut player=crate::player::Player::spawn(&w).unwrap();
    for _ in 0..120 {player.advance(&w,Vec3::ZERO,0.01);}
    assert!(player.eye.is_finite());
    assert!(w.floor_surface(player.eye,5).is_some());
    assert!(!w.solid_at(player.eye.as_dvec3()));
}

#[test]
fn deep_merge_keeps_water_last() {
    let mut v = vec![0; 21];
    let mut i = vec![0,1,2,2,1,0];
    merge_deep_before_water(&mut v, &mut i, vec![0;21], vec![0,2,1], 3).unwrap();
    assert_eq!(i, vec![0,1,2,3,5,4,2,1,0]);
    assert_eq!(v.len(), 42);
    let before = i.clone();
    assert!(merge_deep_before_water(&mut v, &mut i, vec![0;21], vec![0,1,3], 3).is_err());
    assert_eq!(i, before);
    assert_eq!(v.len(), 42);
    let mut v = vec![0;21];
    let mut i = vec![0,1,2];
    merge_deep_before_water(&mut v, &mut i, vec![0;21], vec![2,0,1], 0).unwrap();
    assert_eq!(i, vec![0,1,2,5,3,4]);
    let mut v = vec![0;21];
    let mut i = vec![0,1,2];
    merge_deep_before_water(&mut v, &mut i, vec![0;21], vec![2,0,1], 3).unwrap();
    assert_eq!(i, vec![5,3,4,0,1,2]);
}

#[test]
fn packet_preserves_daylight_shadow_range() {
    fn write_words(dst: &mut Vec<u8>, words: &[u32]) {
        dst.extend((words.len() as u32).to_be_bytes());
        for &word in words { dst.extend(word.to_le_bytes()); }
    }
    // The wire's empty chunk: unlit, one RLE run for blocks and one for density.
    let chunk = [0u8, 128, 128, 32, 0, 0, 128, 128, 32, 128];
    for (day, water, dark) in [(true,true,true),(false,false,true),(false,true,true),(true,false,false),(false,false,false)] {
        let mut bytes = (chunk.len() as u32).to_be_bytes().to_vec();
        bytes.extend(chunk);
        bytes.extend([0; 1025]); // biome and town flag
        let mut shallow = Vec::new();
        if day { shallow.extend([0,1,2]); }
        if water { shallow.extend([2,1,0]); }
        write_words(&mut bytes, &[0;21]);
        write_words(&mut bytes, &shallow);
        bytes.extend((if water {3u32} else {0}).to_be_bytes());
        write_words(&mut bytes, &[]); // grass
        write_words(&mut bytes, &[]); // leaves
        bytes.push(u8::from(dark));
        if dark { write_words(&mut bytes, &[0;21]); write_words(&mut bytes, &[0,2,1]); }
        write_words(&mut bytes, &[]); // furniture
        let mut input = &bytes[..];
        let mesh = receive(&mut input, &mut Vec::new()).unwrap().mesh;
        assert!(input.is_empty());
        let mut expected = Vec::new();
        if day { expected.extend([0,1,2]); }
        if dark { expected.extend([3,5,4]); }
        if water { expected.extend([2,1,0]); }
        assert_eq!(mesh.i, expected);
        assert_eq!(mesh.shadow_indices, if day {3} else {0});
        assert_eq!(mesh.water, if water {3} else {0});
    }
}

#[cfg(test)]
fn assert_same_slice<T: Eq + std::fmt::Debug>(actual: &[T], expected: &[T], label: &str, seed: i32, k: Key) {
    assert_eq!(actual.len(), expected.len(), "{label} length seed={seed} chunk={k:?}");
    if let Some(i) = actual.iter().zip(expected).position(|(a, b)| a != b) {
        panic!("{label} seed={seed} chunk={k:?} first mismatch at {i}: Rust={:?}, Java={:?}", actual[i], expected[i]);
    }
}

#[test]
fn variable_radius_schedules_exact_resident_square() {
    let center=Key::new(-7,19);
    for radius in MIN_RADIUS..=MAX_RADIUS {
        let mut loaded=HashSet::new();
        while let Some(k)=next_request(center,radius,|k|loaded.contains(&k),|_|false) {
            assert!((k-center).abs().max_element()<=radius);
            assert!(loaded.insert(k));
        }
        assert_eq!(loaded.len(),((2*radius+1).pow(2)) as usize);
        let outside=center+Key::new(radius+1,0);
        assert_eq!(next_request(center,radius,|_|true,|k|k==outside),None);
    }
}

#[test]
#[ignore = "requires prepared generator bridge; no GPU needed"]
fn headless_residency_edit_and_inflight_shrink() {
    #[derive(Default)]
    struct Sink { keys: HashSet<Key>, uploads: usize }
    impl MeshSink for Sink {
        fn retain_chunks(&mut self, center: Key, radius: i32) {
            self.keys.retain(|&k| in_radius(k,center,radius));
        }
        fn publish_mesh(&mut self, key: Key, mesh: &Mesh) {
            validate_mesh(&mesh.v,&mesh.i).unwrap();
            self.keys.insert(key);
            self.uploads += 1;
        }
    }
    let (mut stream,mut world)=Stream::start_mode(5,false,Journal::default(),false).unwrap();
    let eye=world.start;
    let center=key(eye.floor().as_ivec3());
    let mut sink=Sink::default();
    stream.set_radius(2);
    for _ in 0..30 {
        if stream.pump(&mut world,&mut sink,eye,true).unwrap() { break; }
    }
    assert_eq!(world.chunks.len(),25);
    assert_eq!(sink.keys,world.chunks.keys().copied().collect::<HashSet<_>>());
    stream.set_radius(3);
    assert!(!stream.pump(&mut world,&mut sink,eye,false).unwrap());
    assert!(!stream.flights.is_empty() && stream.flights.iter().all(|f| !in_radius(f.key,center,2)));
    stream.set_radius(2);
    while !stream.pump(&mut world,&mut sink,eye,true).unwrap() {}
    assert_eq!(sink.keys.len(),25);
    assert_eq!(sink.uploads,25);
    let p=IVec3::new(center.x*32+16,490,center.y*32+16);
    assert!(world.can_edit(p));
    stream.edit(&mut world,p,80).unwrap();
    for _ in 0..10 {
        if stream.pump(&mut world,&mut sink,eye,true).unwrap() { break; }
    }
    assert_eq!(world.word(p),Some(80));
    assert!(sink.uploads>25);
    assert_eq!(sink.keys,world.chunks.keys().copied().collect::<HashSet<_>>());
    assert!(stream.worker.buffer().capacity() >= 44);
    // Closing a world during generation must terminate and join the pipe
    // thread rather than leaving it detached until a later request.
    stream.set_radius(3);
    assert!(!stream.pump(&mut world,&mut sink,eye,false).unwrap());
    assert_eq!(stream.flights.len(),stream.lanes-EDIT_LANES);
    drop(stream);
}


#[test]
fn worker_word_lengths_checked_before_payload() {
    for (count, stride) in [(8u32, 7usize), (4, 3), (16 * 1024 * 1024 + 1, 1)] {
        let bytes = count.to_be_bytes();
        assert_eq!(words(&mut &bytes[..], stride).unwrap_err().kind(), io::ErrorKind::InvalidData);
    }
    let mut bytes = 3u32.to_be_bytes().to_vec();
    for v in [1u32, 0xabcdef01, 7] { bytes.extend(v.to_le_bytes()); }
    assert_eq!(words(&mut &bytes[..], 3).unwrap(), [1, 0xabcdef01, 7]);
    assert!(words(&mut &bytes[..bytes.len()-1], 3).is_err());
}

#[test]
fn request_buffer_reuse_is_bounded() {
    let mut buffer = Vec::with_capacity(4096);
    buffer.extend([1u8; 44]);
    let capacity = buffer.capacity();
    let address = buffer.as_ptr();
    let buffer = recycle_request(buffer);
    assert!(buffer.is_empty());
    assert_eq!(buffer.capacity(), capacity);
    assert_eq!(buffer.as_ptr(), address);
    assert_eq!(recycle_request(Vec::with_capacity(REQUEST_RETAIN_BYTES + 1)).capacity(), 0);
}

/// Everything a reply carries must be the same however many lanes built it.
#[test]
#[ignore = "requires prepared generator bridge and game assets"]
fn live_lanes_build_identical_chunks() {
    let edits = |k: Key| {
        // Overlapping edits in neighbouring requests: none may leak into another.
        let mut all = HashMap::new();
        for z in -1..=1 { for x in -1..=1 {
            let q = k + Key::new(x, z);
            if (q.x + q.y) & 1 == 0 { all.insert(q, HashMap::from([(512 * 5 + 200, 80u16), (512 * 1000 + 180, 0)])); }
        } }
        all
    };
    for (seed, center) in [(5, Key::new(65, 58)), (-123, Key::new(-4, -5))] {
        let keys: Vec<Key> = (-3..=3).flat_map(|z| (-3..=3).map(move |x| center + Key::new(x, z))).collect();
        let build = |lanes: usize| {
            let (worker, _) = JavaWorker::start(seed, false, false, false, false, false, lanes).unwrap();
            // Two passes: untouched, then with edits over the shared chunks.
            let mut replies: Vec<Option<crate::chunk_wire::Packet>> = (0..keys.len() * 2).map(|_| None).collect();
            let (mut sent, mut done) = (0, 0);
            while done < replies.len() {
                while sent < replies.len() && sent - done < lanes {
                    let k = keys[sent % keys.len()];
                    let mut msg = Vec::new();
                    encode_request(k, &if sent % 3 == 1 { edits(k) } else { HashMap::new() }, &mut msg).unwrap();
                    worker.send(sent as u32, msg).unwrap();
                    sent += 1;
                }
                let packet = worker.wait(WORKER_TIMEOUT).unwrap();
                let id = packet.id as usize;
                assert!(replies[id].replace(packet).is_none());
                done += 1;
            }
            replies
        };
        let (single, many) = (build(1), build(8));
        for (n, (a, b)) in many.iter().zip(&single).enumerate() {
            let (a, b, k) = (a.as_ref().unwrap(), b.as_ref().unwrap(), keys[n % keys.len()]);
            assert_same_slice(&a.chunk.cells, &b.chunk.cells, "blocks", seed, k);
            assert_same_slice(&a.chunk.density, &b.chunk.density, "density", seed, k);
            assert_same_slice(&a.chunk.bio, &b.chunk.bio, "biome", seed, k);
            assert_eq!(a.chunk.farm, b.chunk.farm);
            assert_same_slice(&a.mesh.v, &b.mesh.v, "vertices", seed, k);
            assert_same_slice(&a.mesh.i, &b.mesh.i, "indices", seed, k);
            assert_same_slice(&a.mesh.grass, &b.mesh.grass, "grass", seed, k);
            assert_same_slice(&a.mesh.leaves, &b.mesh.leaves, "leaves", seed, k);
            assert_same_slice(&a.mesh.furniture, &b.mesh.furniture, "furniture", seed, k);
            assert_eq!((a.mesh.water, a.mesh.shadow_indices), (b.mesh.water, b.mesh.shadow_indices));
        }
    }
}
