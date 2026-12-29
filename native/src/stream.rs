use crate::{
    gpu::Gpu,
    journal::Journal,
    world::{Chunk, Key, World, key},
};
use glam::{IVec3, Vec3};
use std::{
    collections::{HashMap, HashSet},
    io::{self, BufReader, BufWriter, ErrorKind::InvalidData, Read, Write},
    path::Path,
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver, Sender},
};

pub struct Mesh {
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
}
fn number(r: &mut impl Read) -> io::Result<u32> {
    let mut b = [0; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_be_bytes(b))
}
fn words(r: &mut impl Read) -> io::Result<Vec<u32>> {
    let n = number(r)? as usize;
    if n > 16 * 1024 * 1024 {
        return Err(InvalidData.into());
    }
    let mut data = vec![0u32; n];
    r.read_exact(bytemuck::cast_slice_mut(&mut data))?;
    Ok(data)
}
fn receive(r: &mut impl Read) -> io::Result<Packet> {
    let n = number(r)? as usize;
    if n > 4 * 1024 * 1024 {
        return Err(InvalidData.into());
    }
    let mut data = vec![0; n];
    r.read_exact(&mut data)?;
    let mut src = &data[..];
    let mut chunk = Chunk::decode(&mut src)?;
    r.read_exact(&mut chunk.bio)?;
    let mut farm = [0];
    r.read_exact(&mut farm)?;
    chunk.farm = farm[0] != 0;
    if !src.is_empty() {
        return Err(InvalidData.into());
    }
    let mut v = words(r)?;
    let mut i = words(r)?;
    let water = number(r)?;
    if water as usize > i.len() || water % 3 != 0 {
        return Err(InvalidData.into());
    }
    let wet = i.split_off(i.len() - water as usize);
    let grass = words(r)?;
    let leaves = words(r)?;
    let mut deep = [0];
    r.read_exact(&mut deep)?;
    if deep[0] != 0 {
        let base = (v.len() / 7) as u32;
        v.extend(words(r)?);
        i.extend(words(r)?.into_iter().map(|j| j + base));
    }
    i.extend(wet);
    if v.len() % 7 != 0
        || i.len() % 3 != 0
        || grass.len() % 4 != 0
        || leaves.len() % 5 != 0
        || i.iter().any(|&j| j as usize >= v.len() / 7)
    {
        return Err(InvalidData.into());
    }
    let furniture = words(r)?;
    if furniture.len() % 6 != 0 {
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
        mesh: Mesh {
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
pub const RADIUS: i32 = 3;
pub struct Stream {
    tx: Sender<Vec<u8>>,
    rx: Receiver<io::Result<Packet>>,
    pending: Option<Key>,
    stale: bool,
    dirty: HashSet<Key>,
    pub log: Journal,
}
impl Stream {
    pub fn start(seed: i32, bench: bool, log: Journal) -> io::Result<(Self, World)> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut child = Command::new("java")
            .current_dir(root)
            .args([
                "-Xmx2g",
                "--enable-native-access=ALL-UNNAMED",
                if cfg!(test) {
                    "-Dhp.verify=true"
                } else {
                    "-Dhp.verify=false"
                },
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
            .spawn()?;
        let mut r = BufReader::new(child.stdout.take().unwrap());
        let mut w = BufWriter::new(child.stdin.take().unwrap());
        let mut magic = [0; 4];
        r.read_exact(&mut magic)?;
        if magic != *b"HPL6" {
            return Err(InvalidData.into());
        }
        let x = f32::from_bits(number(&mut r)?);
        let z = f32::from_bits(number(&mut r)?);
        let mut solid_ids = [0; 256];
        r.read_exact(&mut solid_ids)?;
        let (tx, requests) = mpsc::channel::<Vec<u8>>();
        let (results, rx) = mpsc::channel();
        // Exactly one outstanding chunk. Re-evaluate priority after every reply.
        std::thread::spawn(move || {
            for request in requests {
                let reply = w
                    .write_all(&request)
                    .and_then(|_| w.flush())
                    .and_then(|_| receive(&mut r));
                let failed = reply.is_err();
                if results.send(reply).is_err() || failed {
                    break;
                }
            }
            drop(w);
            drop(r);
            let _ = child.wait();
        });
        Ok((
            Self {
                tx,
                rx,
                pending: None,
                stale: false,
                dirty: HashSet::new(),
                log,
            },
            World {
                chunks: HashMap::new(),
                solid_ids,
                start: Vec3::new(x, 0., z),
            },
        ))
    }
    fn request(&mut self, k: Key) {
        let mut msg = Vec::new();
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
        self.tx.send(msg).expect("Generator stopped");
        self.pending = Some(k);
    }
    pub fn edit(&mut self, w: &mut World, p: IVec3, id: u16) -> io::Result<()> {
        if !w.can_edit(p) {
            return Ok(());
        }
        self.log.append(p, id)?;
        w.edit(p, id);
        // Mesher samples a 16-cell halo, including diagonal light propagation.
        for z in (p.z - 16) >> 5..=(p.z + 16) >> 5 {
            for x in (p.x - 16) >> 5..=(p.x + 16) >> 5 {
                let k = Key::new(x, z);
                if w.chunks.contains_key(&k) {
                    self.dirty.insert(k);
                }
                if self.pending == Some(k) {
                    self.stale = true
                }
            }
        }
        Ok(())
    }
    pub fn pump(&mut self, w: &mut World, g: &mut Gpu, eye: Vec3, wait: bool) -> io::Result<bool> {
        let center = key(eye.floor().as_ivec3());
        let near = |k: Key| (k - center).abs().max_element() <= RADIUS;
        if let Some(k) = self.pending {
            let packet = if wait {
                self.rx.recv().expect("Generator stopped")?
            } else {
                match self.rx.try_recv() {
                    Ok(r) => r?,
                    Err(mpsc::TryRecvError::Empty) => return Ok(false),
                    Err(_) => return Err(io::ErrorKind::BrokenPipe.into()),
                }
            };
            self.pending = None;
            if near(k) && !self.stale {
                g.upload(k, &packet.mesh);
                w.chunks.insert(k, packet.chunk);
                self.dirty.remove(&k);
            }
            self.stale = false;
        }
        w.chunks.retain(|&k, _| near(k));
        self.dirty.retain(|&k| near(k));
        g.retain(near);
        let mut best = None;
        for z in -RADIUS..=RADIUS {
            for x in -RADIUS..=RADIUS {
                let k = center + Key::new(x, z);
                let dirty = self.dirty.contains(&k);
                if !dirty && w.chunks.contains_key(&k) {
                    continue;
                }
                let score = x * x + z * z + if dirty { 0 } else { 32 };
                if best.is_none_or(|(s, _)| score < s) {
                    best = Some((score, k))
                }
            }
        }
        if let Some((_, k)) = best {
            self.request(k);
            Ok(false)
        } else {
            Ok(true)
        }
    }
}
#[test]
#[ignore = "requires generator bridge and hp.Export"]
fn live_reference() {
    let fixture = World::decode(&std::fs::read("target/forest.hp1").unwrap()).unwrap();
    let (mut s, mut world) = Stream::start(5, true, Journal::default()).unwrap();
    let k = key(world.start.floor().as_ivec3());
    s.request(k);
    let packet = s.rx.recv().unwrap().unwrap();
    let expected = &fixture.chunks[&Key::splat(3)];
    assert!(expected.cells == packet.chunk.cells);
    assert!(expected.density == packet.chunk.density);
    assert!(!packet.mesh.leaves.is_empty() && !packet.mesh.grass.is_empty());
    world.chunks.insert(k, packet.chunk);
    world.spawn().unwrap();
    let p = world.start.floor().as_ivec3() - IVec3::Y;
    s.edit(&mut world, p, 80).unwrap();
    s.request(k);
    let changed = s.rx.recv().unwrap().unwrap();
    assert_eq!(changed.chunk.cells[crate::world::index(p)], 80);
    let (mut other, _) = Stream::start(-123, false, Journal::default()).unwrap();
    other.request(Key::new(-4, -5));
    assert!(!other.rx.recv().unwrap().unwrap().mesh.v.is_empty());
}
