use crate::world::{Key, index, key};
use glam::IVec3;
use std::{
    collections::HashMap,
    fs::{File, OpenOptions},
    io::{self, ErrorKind::InvalidData, Read, Seek, Write},
    path::Path,
};

#[derive(Default)]
pub struct Journal {
    file: Option<File>,
    pub worn: Option<[crate::bag::Stack; 6]>,
    pub travel: Option<crate::travel::Travel>,
    pub containers: HashMap<IVec3, crate::storage::Container>,
    pub state: Option<[u8; 168]>,
    pub edits: HashMap<Key, HashMap<usize, u16>>,
}

impl Journal {
    pub fn open(path: &Path, seed: i32) -> io::Result<Self> {
        Self::load(path, seed, None)
    }
    pub fn load(path: &Path, seed: i32, state: Option<[u8; 168]>) -> io::Result<Self> {
        let mut f = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(path)?;
        f.try_lock().map_err(io::Error::other)?;
        let header = [
            if state.is_some() { *b"HPS1" } else { *b"HPE1" },
            seed.to_le_bytes(),
        ]
        .concat();
        if f.metadata()?.len() == 0 {
            f.write_all(&header)?;
            f.sync_all()?;
        }
        let mut data = Vec::new();
        f.rewind()?;
        f.read_to_end(&mut data)?;
        if !data.starts_with(&header) {
            return Err(InvalidData.into());
        }
        let mut log = Self {
            state,
            ..Default::default()
        };
        let n = if state.is_some() { 184 } else { 16 };
        let mut tail = &data[8..];
        while tail.len() >= n {
            let extended = state.is_some() && tail[9] & 128 != 0;
            let n = if extended { 304 } else { n };
            if tail.len() < n {
                break;
            }
            let (r, rest) = tail.split_at(n);
            tail = rest;
            if checksum(&r[..n - 4]) != r[n - 4..] {
                return Err(InvalidData.into());
            }
            let p = IVec3::new(
                i32::from_le_bytes(r[..4].try_into().unwrap()),
                u16::from_le_bytes([r[8], r[9]]) as i32,
                i32::from_le_bytes(r[4..8].try_into().unwrap()),
            );
            if let Some(snapshot) = &mut log.state {
                snapshot.copy_from_slice(&r[12..180]);
                if extended {
                    if r[10..12] == [3, 0] {
                        log.worn = Some(std::array::from_fn(|i| {
                            let b = &r[180 + 4 * i..];
                            (
                                u16::from_le_bytes([b[0], b[1]]),
                                u16::from_le_bytes([b[2], b[3]]),
                            )
                        }));
                        continue;
                    }
                    if r[10..12] == [2, 0] {
                        log.travel = Some(crate::travel::Travel::decode(&r[180..300])?);
                        continue;
                    }
                    let pos = IVec3::new(p.x, p.y & 32767, p.z);
                    if !(1..512).contains(&pos.y) || r[10..12] != [1, 0] {
                        return Err(InvalidData.into());
                    }
                    log.containers
                        .insert(pos, crate::storage::Container::decode(&r[180..300]));
                    continue;
                }
                if p.y == 0 {
                    continue;
                }
            }
            if !(1..512).contains(&p.y) {
                return Err(InvalidData.into());
            }
            // Old HPE1 records stored just the id and implied PLACED.
            let word = u16::from_le_bytes([r[10], r[11]]);
            log.insert(p, if word == 0 { 0 } else { word ^ 0x8000 });
        }
        if !tail.is_empty() {
            f.set_len((data.len() - tail.len()) as u64)?;
            f.sync_all()?
        }
        f.seek(io::SeekFrom::End(0))?;
        log.file = Some(f);
        Ok(log)
    }
    pub fn store(&mut self, p: IVec3, c: &crate::storage::Container) -> io::Result<()> {
        self.extended(p, 1, |b| c.encode(b))
    }
    pub fn equipment(&mut self, worn: [crate::bag::Stack; 6]) -> io::Result<()> {
        self.extended(IVec3::ZERO, 3, |b| {
            for (slot, (id, n)) in b.as_chunks_mut::<4>().0.iter_mut().zip(worn) {
                slot[..2].copy_from_slice(&id.to_le_bytes());
                slot[2..].copy_from_slice(&n.to_le_bytes());
            }
        })?;
        self.worn = Some(worn);
        Ok(())
    }
    pub fn checkpoint(&mut self, t: &crate::travel::Travel) -> io::Result<()> {
        self.extended(IVec3::ZERO, 2, |b| t.encode(b))
    }
    fn extended(&mut self, p: IVec3, tag: u8, write: impl FnOnce(&mut [u8])) -> io::Result<()> {
        let mut r = [0; 304];
        r[..4].copy_from_slice(&p.x.to_le_bytes());
        r[4..8].copy_from_slice(&p.z.to_le_bytes());
        r[8..10].copy_from_slice(&(p.y as u16 | 0x8000).to_le_bytes());
        r[10] = tag;
        r[12..180].copy_from_slice(&self.state.unwrap());
        write(&mut r[180..300]);
        let sum = checksum(&r[..300]);
        r[300..].copy_from_slice(&sum);
        if let Some(f) = &mut self.file {
            f.write_all(&r)?;
            f.sync_data()?;
        }
        Ok(())
    }
    fn insert(&mut self, p: IVec3, id: u16) {
        self.edits.entry(key(p)).or_default().insert(index(p), id);
    }
    pub fn append(&mut self, p: IVec3, id: u16) -> io::Result<()> {
        let mut bytes = [0; 184];
        let r = if let Some(snapshot) = self.state {
            bytes[12..180].copy_from_slice(&snapshot);
            &mut bytes[..]
        } else {
            &mut bytes[..16]
        };
        let n = r.len() - 4;
        r[..4].copy_from_slice(&p.x.to_le_bytes());
        r[4..8].copy_from_slice(&p.z.to_le_bytes());
        r[8..10].copy_from_slice(&(p.y as u16).to_le_bytes());
        r[10..12].copy_from_slice(&(if id == 0 { 0 } else { id ^ 0x8000 }).to_le_bytes());
        let sum = checksum(&r[..n]);
        r[n..].copy_from_slice(&sum);
        if let Some(f) = &mut self.file {
            f.write_all(r)?;
            f.sync_data()?;
        }
        if p.y != 0 {
            self.insert(p, id);
        }
        Ok(())
    }
}
fn checksum(data: &[u8]) -> [u8; 4] {
    data.iter()
        .fold(2166136261u32, |a, b| {
            (a ^ u32::from(*b)).wrapping_mul(16777619)
        })
        .to_le_bytes()
}
#[test]
fn recover() {
    let path = std::env::temp_dir().join(format!(
        "hollowpeak-{}-{}.hpe",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let p = IVec3::new(-1, 120, -65);
    let mut j = Journal::open(&path, 5).unwrap();
    j.append(p, 0x8050).unwrap();
    drop(j);
    let mut j = Journal::open(&path, 5).unwrap();
    assert_eq!(j.edits[&key(p)][&index(p)], 0x8050);
    j.append(p, 0).unwrap();
    assert!(Journal::open(&path, 5).is_err());
    drop(j);
    OpenOptions::new()
        .append(true)
        .open(&path)
        .unwrap()
        .write_all(&[1, 2, 3])
        .unwrap();
    assert!(Journal::open(&path, 6).is_err());
    let mut j = Journal::open(&path, 5).unwrap();
    assert_eq!(j.edits[&key(p)][&index(p)], 0);
    j.append(p, 0x0350).unwrap();
    drop(j);
    assert_eq!(
        Journal::open(&path, 5).unwrap().edits[&key(p)][&index(p)],
        0x0350
    );
    std::fs::remove_file(path).unwrap();
}
#[test]
fn survival_replay() {
    let p = std::env::temp_dir().join(format!(
        "hp-{}-{}.hps",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut j = Journal::load(&p, 1, Some([0; 168])).unwrap();
    j.state = Some([4; 168]);
    j.append(IVec3::ONE, 0x3050).unwrap();
    let pos = IVec3::new(-17, 511, 3);
    let mut c = crate::storage::Container::default();
    c.slots[22] = (1024, 81);
    j.store(pos, &c).unwrap();
    let t = crate::travel::Travel {
        eye: pos.as_vec3(),
        slot: 8,
        ..Default::default()
    };
    j.checkpoint(&t).unwrap();
    j.equipment([(40000, 168); 6]).unwrap();
    j.append(IVec3::ZERO, 0).unwrap();
    j.store(pos, &Default::default()).unwrap();
    let f = j.file.as_ref().unwrap();
    f.set_len(f.metadata().unwrap().len() - 1).unwrap();
    drop(j);
    let j = Journal::load(&p, 1, Some([0; 168])).unwrap();
    assert_eq!(j.containers[&pos], c);
    assert_eq!(j.travel, Some(t));
    assert_eq!(j.worn, Some([(40000, 168); 6]));
    assert_eq!(j.state, Some([4; 168]));
    assert_eq!(j.edits[&Key::ZERO][&index(IVec3::ONE)], 0x3050);
    drop(j);
    std::fs::remove_file(p).unwrap();
}
