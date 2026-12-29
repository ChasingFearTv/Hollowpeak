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
    pub edits: HashMap<Key, HashMap<usize, u16>>,
}

impl Journal {
    pub fn open(path: &Path, seed: i32) -> io::Result<Self> {
        let mut f = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(path)?;
        f.try_lock().map_err(io::Error::other)?;
        let header = [*b"HPE1", seed.to_le_bytes()].concat();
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
        let mut log = Self::default();
        let (records, tail) = data[8..].as_chunks::<16>();
        for r in records {
            if checksum(&r[..12]) != r[12..] {
                return Err(InvalidData.into());
            }
            let p = IVec3::new(
                i32::from_le_bytes(r[..4].try_into().unwrap()),
                u16::from_le_bytes([r[8], r[9]]) as i32,
                i32::from_le_bytes(r[4..8].try_into().unwrap()),
            );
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
    fn insert(&mut self, p: IVec3, id: u16) {
        self.edits.entry(key(p)).or_default().insert(index(p), id);
    }
    pub fn append(&mut self, p: IVec3, id: u16) -> io::Result<()> {
        let mut r = [0; 16];
        r[..4].copy_from_slice(&p.x.to_le_bytes());
        r[4..8].copy_from_slice(&p.z.to_le_bytes());
        r[8..10].copy_from_slice(&(p.y as u16).to_le_bytes());
        r[10..12].copy_from_slice(&(if id == 0 { 0 } else { id ^ 0x8000 }).to_le_bytes());
        let sum = checksum(&r[..12]);
        r[12..].copy_from_slice(&sum);
        if let Some(f) = &mut self.file {
            f.write_all(&r)?;
            f.sync_data()?;
        }
        self.insert(p, id);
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
