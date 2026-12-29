use glam::{IVec2, IVec3, Vec3};
use std::{
    collections::HashMap,
    io::{self, ErrorKind::InvalidData, Read},
};
const COUNT: usize = 32 * 32 * 512;
pub type Key = IVec2;
pub fn key(p: IVec3) -> Key {
    IVec2::new(p.x >> 5, p.z >> 5)
}
pub fn index(p: IVec3) -> usize {
    (((p.z & 31) * 32 + (p.x & 31)) * 512 + p.y) as usize
}

pub struct Chunk {
    pub bio: [u8; 1024],
    pub farm: bool,
    pub cells: Vec<u16>,
    pub density: Vec<i8>,
}
pub struct World {
    pub chunks: HashMap<Key, Chunk>,
    pub solid_ids: [u8; 256],
    pub start: Vec3,
}
fn bytes<const N: usize>(r: &mut &[u8]) -> io::Result<[u8; N]> {
    let mut b = [0; N];
    r.read_exact(&mut b)?;
    Ok(b)
}

// hp.Chunk.pack writes unsigned base-128 run lengths and little-endian values.
fn runs<T: Copy>(
    r: &mut &[u8],
    dst: &mut [T],
    read: fn(&mut &[u8]) -> io::Result<T>,
) -> io::Result<()> {
    let mut pos = 0;
    while pos < dst.len() {
        let mut n = 0;
        for shift in [0, 7, 14] {
            let [b] = bytes(r)?;
            n |= usize::from(b & 127) << shift;
            if b < 128 {
                break;
            }
            if shift == 14 {
                return Err(InvalidData.into());
            }
        }
        if n == 0 || n > dst.len() - pos {
            return Err(InvalidData.into());
        }
        dst[pos..pos + n].fill(read(r)?);
        pos += n;
    }
    Ok(())
}

impl Chunk {
    pub fn decode(r: &mut &[u8]) -> io::Result<Self> {
        if bytes::<1>(r)? != [0] {
            return Err(InvalidData.into());
        }
        let mut cells = vec![0; COUNT];
        let mut density = vec![0; COUNT];
        runs(r, &mut cells, |r| Ok(u16::from_le_bytes(bytes(r)?)))?;
        runs(r, &mut density, |r| Ok(bytes::<1>(r)?[0] as i8))?;
        Ok(Self {
            cells,
            density,
            bio: [0; 1024],
            farm: false,
        })
    }
}
impl World {
    pub fn spawn(&mut self) -> io::Result<()> {
        let p = self.start.floor().as_ivec3();
        for y in (1..510).rev() {
            let q = IVec3::new(p.x, y, p.z);
            if self.solid(q) && !self.solid(q + IVec3::Y) && !self.solid(q + IVec3::Y * 2) {
                self.start.y = y as f32 + 2.7;
                return Ok(());
            }
        }
        Err(InvalidData.into())
    }
    #[cfg(test)]
    pub fn decode(mut r: &[u8]) -> io::Result<Self> {
        if bytes::<4>(&mut r)? != *b"HPF1" {
            return Err(InvalidData.into());
        }
        for expected in [32, 512, 7] {
            if i32::from_be_bytes(bytes(&mut r)?) != expected {
                return Err(InvalidData.into());
            }
        }
        let x = f32::from_be_bytes(bytes(&mut r)?);
        let z = f32::from_be_bytes(bytes(&mut r)?);
        let mut w = World {
            chunks: HashMap::new(),
            solid_ids: [0; 256],
            start: Vec3::new(x, 0., z),
        };
        for id in &mut w.solid_ids {
            *id = bytes::<4>(&mut r)?[3] & 1
        }
        for i in 0..49 {
            w.chunks
                .insert(Key::new(i % 7, i / 7), Chunk::decode(&mut r)?);
        }
        if !r.is_empty() {
            return Err(InvalidData.into());
        }
        w.spawn()?;
        Ok(w)
    }
    pub fn get(&self, p: IVec3) -> u8 {
        if !(0..512).contains(&p.y) {
            return 0;
        }
        self.chunks
            .get(&key(p))
            .map_or(0, |c| c.cells[index(p)] as u8)
    }
    pub fn can_edit(&self, p: IVec3) -> bool {
        (1..512).contains(&p.y) && self.chunks.contains_key(&key(p)) && self.get(p) != 21
    }
    pub fn edit(&mut self, p: IVec3, id: u16) -> bool {
        if !self.can_edit(p) {
            return false;
        }
        let c = self.chunks.get_mut(&key(p)).unwrap();
        c.cells[index(p)] = id;
        c.density[index(p)] = if (1..30).contains(&id) { 70 } else { -128 };
        true
    }
    pub fn solid(&self, p: IVec3) -> bool {
        !self.chunks.contains_key(&key(p)) || self.solid_ids[self.get(p) as usize] != 0
    }
    fn visible(&self, p: IVec3) -> bool {
        self.get(p) != 0
    }
    // Return hit and face-adjacent placement cell using voxel boundary crossings.
    pub fn pick(&self, eye: Vec3, d: Vec3) -> Option<(IVec3, IVec3)> {
        let mut p = eye.floor().as_ivec3();
        let step = d.signum().as_ivec3();
        let delta = d.recip().abs();
        let mut t = ((p.as_vec3() + d.signum().max(Vec3::ZERO) - eye) / d).abs();
        for i in 0..3 {
            if d[i] == 0. {
                t[i] = f32::INFINITY
            }
        }
        loop {
            let axis = if t.x <= t.y && t.x <= t.z {
                0
            } else if t.y < t.z {
                1
            } else {
                2
            };
            if t[axis] > 7. {
                return None;
            }
            let prev = p;
            p[axis] += step[axis];
            t[axis] += delta[axis];
            if self.visible(p) {
                return Some((p, prev));
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_runs() {
        for data in [&[0, 1][..], &[3, 2], &[128, 128, 128, 1], &[1]] {
            assert!(runs(&mut &data[..], &mut [0; 2], |r| Ok(bytes::<1>(r)?[0])).is_err());
        }
    }
    #[test]
    fn boundaries() {
        assert_eq!(key(IVec3::new(-1, 511, -33)), Key::new(-1, -2));
        assert_eq!(index(IVec3::new(-1, 511, -33)), COUNT - 1);
        assert_eq!(index(IVec3::new(32, 0, 0)), 0);
    }
    #[test]
    #[ignore = "requires hp.Export"]
    fn forest() {
        let mut w = World::decode(&std::fs::read("target/forest.hp1").unwrap()).unwrap();
        println!("eye {:?}", w.start);
        let (hit, above) = w.pick(w.start, Vec3::NEG_Y).unwrap();
        assert_eq!(above, hit + IVec3::Y);
        assert!(w.edit(above, 80));
        assert_eq!(w.pick(w.start, Vec3::NEG_Y).unwrap().0, above);
        assert!(w.edit(above, 0));
        assert_eq!(w.pick(w.start, Vec3::NEG_Y).unwrap().0, hit);
        assert_eq!(w.get(above), 0);
    }
}
