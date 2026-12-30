use crate::{
    collision::CollisionTable,
    journal::Journal,
    ray::RayRules,
    world::{Chunk, Key, World, key},
};
use glam::{IVec3, Vec3};
use std::{
    collections::{HashMap, HashSet},
    io::{self, BufReader, BufWriter, ErrorKind::InvalidData, Read, Write},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, SyncSender},
    thread::JoinHandle,
    time::{Duration, Instant},
};

pub struct Mesh {
    // HPL8 sends daylight/cutout, water, then underground-only geometry.
    // Preserve the daylight range through the combined upload.
    pub shadow_indices: u32,
    pub water: u32,
    pub furniture: Vec<u32>,
    pub heights: (f32, f32),
    pub v: Vec<u32>,
    pub i: Vec<u32>,
    pub grass: Vec<u32>,
    pub leaves: Vec<u32>,
}
struct Packet {
    chunk: Chunk,
    mesh: Mesh,
    received: Option<Instant>,
    request_buffer: Vec<u8>,
}
fn number(r: &mut impl Read) -> io::Result<u32> {
    let mut b = [0; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_be_bytes(b))
}
fn words(r: &mut impl Read, stride: usize) -> io::Result<Vec<u32>> {
    let n = number(r)? as usize;
    if n > 16 * 1024 * 1024 || !n.is_multiple_of(stride) {
        return Err(InvalidData.into());
    }
    let mut data = Vec::new();
    data.try_reserve_exact(n).map_err(io::Error::other)?;
    data.resize(n, 0u32);
    r.read_exact(bytemuck::cast_slice_mut(&mut data))?;
    // HPL8 word payloads are little-endian, irrespective of host endian.
    #[cfg(target_endian = "big")]
    for word in &mut data {
        *word = u32::from_le(*word);
    }
    Ok(data)
}
fn validate_mesh(v: &[u32], i: &[u32]) -> io::Result<()> {
    if !v.len().is_multiple_of(7) || !i.len().is_multiple_of(3) || i.iter().any(|&j| j as usize >= v.len() / 7) {
        return Err(InvalidData.into());
    }
    Ok(())
}
fn merge_deep(v: &mut Vec<u32>, i: &mut Vec<u32>, dv: Vec<u32>, di: Vec<u32>) -> io::Result<()> {
    // Validate each mesh in its own index space before merging. Checking only
    // the combined mesh could allow invalid shallow indices into deep vertices.
    validate_mesh(v, i)?;
    validate_mesh(&dv, &di)?;
    let base = u32::try_from(v.len() / 7).map_err(|_| io::ErrorKind::InvalidData)?;
    let count = v.len().checked_add(dv.len()).ok_or(InvalidData)? / 7;
    if u32::try_from(count).is_err() { return Err(InvalidData.into()); }
    v.try_reserve_exact(dv.len()).map_err(io::Error::other)?;
    i.try_reserve_exact(di.len()).map_err(io::Error::other)?;
    v.extend(dv);
    i.extend(di.into_iter().map(|j| j + base));
    Ok(())
}
fn merge_deep_before_water(v: &mut Vec<u32>, i: &mut Vec<u32>, dv: Vec<u32>, di: Vec<u32>, water: usize) -> io::Result<()> {
    if water > i.len() || !water.is_multiple_of(3) { return Err(InvalidData.into()); }
    let dry = i.len() - water;
    merge_deep(v, i, dv, di)?;
    // The wire puts shallow water last. Deep opaque triangles must precede it.
    // Rotate only when both spans exist; the common no-deep path does no copy.
    i[dry..].rotate_left(water);
    Ok(())
}
fn receive(r: &mut impl Read, data: &mut Vec<u8>) -> io::Result<Packet> {
    let n = number(r)? as usize;
    if n > 4 * 1024 * 1024 {
        return Err(InvalidData.into());
    }
    // Reuse the compressed chunk staging buffer across requests. The decoded
    // chunk owns its arrays, so no packet borrows the scratch storage.
    data.try_reserve(n.saturating_sub(data.len())).map_err(io::Error::other)?;
    data.resize(n, 0);
    r.read_exact(data)?;
    let mut src = &data[..];
    let mut chunk = Chunk::decode(&mut src)?;
    r.read_exact(&mut chunk.bio)?;
    let mut farm = [0];
    r.read_exact(&mut farm)?;
    chunk.farm = farm[0] != 0;
    if farm[0] > 1 || !src.is_empty() {
        return Err(InvalidData.into());
    }
    let mut v = words(r, 7)?;
    let mut i = words(r, 3)?;
    validate_mesh(&v, &i)?;
    let water = number(r)?;
    if water as usize > i.len() || !water.is_multiple_of(3) {
        return Err(InvalidData.into());
    }
    let shadow_indices = i.len() as u32 - water;
    let grass = words(r, 4)?;
    let leaves = words(r, 5)?;
    let mut deep = [0];
    r.read_exact(&mut deep)?;
    match deep[0] {
        0 => (),
        1 => merge_deep_before_water(&mut v, &mut i, words(r, 7)?, words(r, 3)?, water as usize)?,
        _ => return Err(InvalidData.into()),
    }
    if !grass.len().is_multiple_of(4) || !leaves.len().is_multiple_of(5) {
        return Err(InvalidData.into());
    }
    let furniture = words(r, 6)?;
    if !furniture.len().is_multiple_of(6) {
        return Err(InvalidData.into());
    }
    let mut lo = u32::MAX;
    let mut hi = 0;
    for pos in v
        .iter()
        .step_by(7)
        .chain(grass.iter().step_by(4))
        .chain(leaves.iter().step_by(5))
    {
        let y = pos >> 16;
        lo = lo.min(y);
        hi = hi.max(y);
    }
    Ok(Packet {
        chunk,
        received: None,
        request_buffer: Vec::new(),
        mesh: Mesh {
            shadow_indices,
            water,
            furniture,
            heights: (lo.min(hi) as f32 / 120., hi as f32 / 120.),
            v,
            i,
            grass,
            leaves,
        },
    })
}
// Keep process ownership in Stream, not the blocking pipe reader thread.
// Dropping a Stream kills/reaps its disposable generation worker, including
// when a request is still outstanding or the startup handshake fails.
// The worker owns its process, pipe thread and only request sender. Close the
// request channel before terminating the child, then join the pipe thread.
// This also covers startup failures after the thread was spawned.
struct WorkerChild {
    child: Child,
    tx: Option<SyncSender<Vec<u8>>>,
    thread: Option<JoinHandle<()>>,
}
impl Drop for WorkerChild {
    fn drop(&mut self) {
        self.tx.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
// Retain ordinary edit requests, but do not pin the largest historical
// neighborhood after a large construction or terrain edit.
const REQUEST_RETAIN_BYTES: usize = 512 * 1024;
fn recycle_request(mut buffer: Vec<u8>) -> Vec<u8> {
    if buffer.capacity() > REQUEST_RETAIN_BYTES {
        return Vec::new();
    }
    buffer.clear();
    buffer
}
use crate::graphics::{DEFAULT_RADIUS, MAX_RADIUS, MIN_RADIUS};
// A generous watchdog bounds a hung child, not the per-frame processing budget.
// Normal streaming remains nonblocking. The worker is reaped on failure/drop.
const WORKER_TIMEOUT: Duration = Duration::from_secs(180);
fn wait_worker<T>(rx: &Receiver<io::Result<T>>, timeout: Duration) -> io::Result<T> {
    match rx.recv_timeout(timeout) {
        Ok(result) => result,
        Err(mpsc::RecvTimeoutError::Timeout) => Err(io::Error::new(io::ErrorKind::TimedOut, "Generator deadline exceeded")),
        Err(mpsc::RecvTimeoutError::Disconnected) => Err(io::Error::new(io::ErrorKind::BrokenPipe, "Generator stopped")),
    }
}
struct WorkerHello {
    start: Vec3,
    solid_ids: [u8; 256],
    collision: CollisionTable,
    ray_rules: RayRules,
}
fn handshake(r: &mut impl Read, seed: i32) -> io::Result<WorkerHello> {
    let mut magic = [0; 4];
    r.read_exact(&mut magic)?;
    if magic != *b"HPL8" { return Err(InvalidData.into()); }
    let x = f32::from_bits(number(r)?);
    let z = f32::from_bits(number(r)?);
    let mut solid_ids = [0; 256];
    r.read_exact(&mut solid_ids)?;
    if !x.is_finite() || !z.is_finite() || solid_ids.iter().any(|&v| v > 1) { return Err(InvalidData.into()); }
    let collision = CollisionTable::read(r)?;
    let rules = RayRules::read(r, seed)?;
    Ok(WorkerHello { start: Vec3::new(x, 0., z), solid_ids, collision, ray_rules: rules })
}
#[derive(Default)]
struct StreamTelemetry {
    started: Option<Instant>,
    worker: crate::profile::Samples,
    serialize: crate::profile::Samples,
    ready_wait: crate::profile::Samples,
    upload: crate::profile::Samples,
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
pub struct Stream {
    request_buffer: Vec<u8>,
    rx: Receiver<io::Result<Packet>>,
    _child: WorkerChild,
    pending: Option<Key>,
    deadline: Option<Instant>,
    stale: bool,
    dirty: HashSet<Key>,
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
        let root = crate::paths::root().parent().unwrap();
        let mut child = WorkerChild { child: Command::new("java")
            .current_dir(root)
            .args([
                "-Xmx2g",
                "--enable-native-access=ALL-UNNAMED",
                if verify {
                    "-Dhp.verify=true"
                } else {
                    "-Dhp.verify=false"
                },
                if native_base { "-Dhp.nativeLand=true" } else { "-Dhp.nativeLand=false" },
                if smooth { "-Dcubic=false" } else { "-Dcubic=true" },
                "-Dhp.made=test-home/made",
                "-cp",
                if cfg!(windows) {
                    "native/target/bridge;out;out-test;lib/*"
                } else {
                    "native/target/bridge:out:out-test:lib/*"
                },
                "hp.Live",
                &seed.to_string(),
                &bench.to_string(),
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?, tx: None, thread: None };
        let mut r = BufReader::new(child.child.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?);
        let mut w = BufWriter::new(child.child.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?);
        let (tx, requests) = mpsc::sync_channel::<Vec<u8>>(1);
        child.tx = Some(tx);
        let (results, rx) = mpsc::channel();
        let (ready, ready_rx) = mpsc::sync_channel(1);
        let profiling = std::env::args().any(|a| a == "--profile" || a == "--bench");
        // Exactly one outstanding chunk. Re-evaluate priority after every reply.
        child.thread = Some(std::thread::Builder::new().name("hollowpeak-generator".into()).spawn(move || {
            let initial = handshake(&mut r, seed);
            let ok = initial.is_ok();
            if ready.send(initial).is_err() || !ok { return; }
            let mut scratch = Vec::new();
            for request in requests {
                let reply = w
                    .write_all(&request)
                    .and_then(|_| w.flush())
                    .and_then(|_| receive(&mut r, &mut scratch))
                    .map(|mut packet| {
                        if profiling { packet.received = Some(Instant::now()); }
                        packet.request_buffer = recycle_request(request);
                        packet
                    });
                let failed = reply.is_err();
                if results.send(reply).is_err() || failed {
                    break;
                }
            }
            drop(w);
            drop(r);
        })?);
        let WorkerHello { start, solid_ids, collision, ray_rules } = wait_worker(&ready_rx, WORKER_TIMEOUT).map_err(|e| {
            io::Error::new(e.kind(), format!("Generator HPL8 startup seed={seed} reference={bench} verify={verify} native_base={native_base} smooth={smooth}: {e}"))
        })?;
        if ray_rules.cubic_mode()==smooth {
            return Err(io::Error::new(InvalidData,"Generator returned the wrong terrain mode"));
        }
        Ok((
            Self {
                request_buffer: Vec::new(),
                rx,
                _child: child,
                pending: None,
                deadline: None,
                stale: false,
                dirty: HashSet::new(),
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
        crate::working_set::report(&self._child.child);
        print!("{}", self.profile_report());
    }
    pub(crate) fn profile_report(&self) -> String {
        self.telemetry.as_ref().map_or_else(String::new, StreamTelemetry::report)
    }
    fn request(&mut self, k: Key) -> io::Result<()> {
        if self.pending.is_some() { return Err(io::Error::other("Generator already has a pending request")); }
        let serialize_start = self.telemetry.as_ref().map(|_| Instant::now());
        // Exact wire size: coordinates, nine counts, six bytes per edit.
        let mut size = 44usize;
        for z in -1..=1 {
            for x in -1..=1 {
                let count = self.log.edits.get(&(k + Key::new(x, z))).map_or(0, HashMap::len);
                if count > 32 * 32 * 512 { return Err(InvalidData.into()); }
                size = size.checked_add(count * 6).ok_or(InvalidData)?;
            }
        }
        let mut msg = std::mem::take(&mut self.request_buffer);
        msg.clear();
        msg.try_reserve_exact(size).map_err(io::Error::other)?;
        msg.extend(k.x.to_be_bytes());
        msg.extend(k.y.to_be_bytes());
        for z in -1..=1 {
            for x in -1..=1 {
                let edits = self.log.edits.get(&(k + Key::new(x, z)));
                msg.extend((edits.map_or(0, HashMap::len) as u32).to_be_bytes());
                if let Some(edits) = edits {
                    for (&i, &b) in edits {
                        msg.extend((i as u32).to_be_bytes());
                        msg.extend(b.to_be_bytes())
                    }
                }
            }
        }
        debug_assert_eq!(msg.len(), size);
        let now = Instant::now();
        let tx = self._child.tx.as_ref().ok_or(io::ErrorKind::BrokenPipe)?;
        tx.try_send(msg).map_err(|e| match e {
            mpsc::TrySendError::Full(_) => io::Error::other("Generator request queue unexpectedly full"),
            mpsc::TrySendError::Disconnected(_) => io::ErrorKind::BrokenPipe.into(),
        })?;
        self.pending = Some(k);
        self.deadline = Some(now + WORKER_TIMEOUT);
        if let Some(t) = &mut self.telemetry {
            t.started = Some(now);
            if let Some(start) = serialize_start { t.serialize.add(now.saturating_duration_since(start)); }
        }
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
        if w.chunks.contains_key(&k) { self.dirty.insert(k); }
        if self.pending == Some(k) { self.stale = true; }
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
        if self.pending.is_none() && self.settled_center == Some(center) {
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
            self.dirty.retain(|&k| near(k));
            g.retain_chunks(center, radius);
            self.resident_center = Some(center);
        }
        if let Some(k) = self.pending {
            let remaining = self.deadline.ok_or_else(|| io::Error::other("Missing generator deadline"))?.saturating_duration_since(Instant::now());
            let packet = if wait {
                wait_worker(&self.rx, remaining)?
            } else {
                match self.rx.try_recv() {
                    Ok(r) => r?,
                    Err(mpsc::TryRecvError::Empty) if remaining.is_zero() => return Err(io::Error::new(io::ErrorKind::TimedOut, "Generator deadline exceeded")),
                    Err(mpsc::TryRecvError::Empty) => return Ok(false),
                    Err(_) => return Err(io::ErrorKind::BrokenPipe.into()),
                }
            };
            self.pending = None;
            self.deadline = None;
            self.request_buffer = packet.request_buffer;
            let accepted = near(k) && !self.stale;
            if let Some(t) = &mut self.telemetry {
                if let (Some(start), Some(received)) = (t.started.take(), packet.received) {
                    t.worker.add(received.saturating_duration_since(start));
                    t.ready_wait.add(Instant::now().saturating_duration_since(received));
                }
                if !accepted { t.discarded = t.discarded.saturating_add(1); }
            }
            if accepted {
                let upload_start = self.telemetry.as_ref().map(|_| Instant::now());
                g.publish_mesh(k, &packet.mesh);
                w.chunks.insert(k, packet.chunk);
                self.dirty.remove(&k);
                if let (Some(t), Some(start)) = (&mut self.telemetry, upload_start) {
                    t.upload.add(start.elapsed());
                    t.accepted = t.accepted.saturating_add(1);
                }
            }
            self.stale = false;
        }
        if let Some(k) = next_request(center, radius, |k| w.chunks.contains_key(&k), |k| self.dirty.contains(&k)) {
            self.request(k)?;
            Ok(false)
        } else {
            self.settled_center = Some(center);
            Ok(true)
        }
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
    let packet = wait_worker(&s.rx, WORKER_TIMEOUT).unwrap();
    s.pending = None;
    let expected = &fixture.chunks[&Key::splat(3)];
    assert_same_slice(&packet.chunk.cells, &expected.cells, "forest blocks", 5, k);
    assert_same_slice(&packet.chunk.density, &expected.density, "forest density", 5, k);
    assert!(!packet.mesh.leaves.is_empty() && !packet.mesh.grass.is_empty());
    world.chunks.insert(k, packet.chunk);
    world.spawn().unwrap();
    let p = world.start.floor().as_ivec3() - IVec3::Y;
    s.edit(&mut world, p, 80).unwrap();
    s.request(k).unwrap();
    let changed = wait_worker(&s.rx, WORKER_TIMEOUT).unwrap();
    assert_eq!(changed.chunk.cells[crate::world::index(p)], 80);
    // Exercise the actual HPL8 material/shape metadata, not merely the synthetic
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
    s.pending=None;
    s.request(k).unwrap();
    let packet=wait_worker(&s.rx,WORKER_TIMEOUT).unwrap();
    assert_eq!(packet.chunk.cells[crate::world::index(p)],77|0x0400);
    assert_eq!(packet.chunk.cells[crate::world::index(q)],77|0x0c00);
    let table=world.collision.as_ref().unwrap();
    assert_ne!(table.boxes(77),table.boxes(77|0x0400));
    assert_eq!(table.boxes(77|0x0400),table.boxes(77|0x0c00));
    let (mut other, _) = Stream::start(-123, false, Journal::default()).unwrap();
    other.request(Key::new(-4, -5)).unwrap();
    assert!(!wait_worker(&other.rx, WORKER_TIMEOUT).unwrap().mesh.v.is_empty());
}

// Verify the production branch too: the existing live_reference test enables
// Java verification, which alone does not exercise applyColumns.
#[test]
#[ignore = "requires prepared generator bridge and game assets"]
fn live_column_production() {
    for (seed, k) in [(5, Key::new(65, 58)), (-123, Key::new(-4, -5))] {
        let (mut oracle, _) = Stream::start_mode(seed, false, Journal::default(), true).unwrap();
        oracle.request(k).unwrap();
        let expected = wait_worker(&oracle.rx, WORKER_TIMEOUT).unwrap().chunk;
        drop(oracle);
        let (mut production, _) = Stream::start_mode(seed, false, Journal::default(), false).unwrap();
        production.request(k).unwrap();
        let actual = wait_worker(&production.rx, WORKER_TIMEOUT).unwrap().chunk;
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
    let mut bytes = b"HPL8".to_vec();
    bytes.extend(1.5f32.to_bits().to_be_bytes());
    bytes.extend((-20.0f32).to_bits().to_be_bytes());
    bytes.extend([1u8; 256]);
    bytes.extend(crate::collision::fixture(&[crate::collision::FULL], |_| 0));
    bytes.extend([0u8; 513]);
    assert_eq!(handshake(&mut &bytes[..], 5).unwrap().start, Vec3::new(1.5, 0., -20.));
    assert!(handshake(&mut &bytes[..20], 5).is_err());
    assert!(handshake(&mut &bytes[..bytes.len()-1], 5).is_err());
    let mut old = bytes.clone();
    old[3] = b'7';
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
        let expected = wait_worker(&oracle.rx, WORKER_TIMEOUT).unwrap();
        drop(oracle);
        let (mut candidate, _) = Stream::start_backend(seed, false, Journal::default(), false, true, false).unwrap();
        candidate.request(k).unwrap();
        let actual = wait_worker(&candidate.rx, WORKER_TIMEOUT).unwrap();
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
        let packet=wait_worker(&s.rx,WORKER_TIMEOUT).unwrap();
        s.pending=None;
        s.deadline=None;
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
    // HPL8's empty chunk: unlit, one RLE run for blocks and one for density.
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
    assert!(stream.pending.is_some_and(|k| !in_radius(k,center,2)));
    stream.set_radius(2);
    assert!(stream.pump(&mut world,&mut sink,eye,true).unwrap());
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
    assert!(stream.request_buffer.capacity() >= 44);
    // Closing a world during generation must terminate and join the pipe
    // thread rather than leaving it detached until a later request.
    stream.set_radius(3);
    assert!(!stream.pump(&mut world,&mut sink,eye,false).unwrap());
    assert!(stream.pending.is_some());
    drop(stream);
}


#[test]
fn worker_word_lengths_checked_before_payload() {
    for (count, stride) in [(8u32, 7usize), (4, 3), (16 * 1024 * 1024 + 1, 1)] {
        let bytes = count.to_be_bytes();
        assert_eq!(words(&mut &bytes[..], stride).unwrap_err().kind(), InvalidData);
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
