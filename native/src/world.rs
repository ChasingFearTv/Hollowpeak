use glam::{IVec3, Vec3};
use std::io::{self, ErrorKind::InvalidData, Read};

pub const SIDE: i32 = 224;
const HEIGHT: i32 = 512;
const COUNT: usize = 32 * 32 * 512;

pub struct World {
    cells: Vec<u16>,
    density: Vec<i8>,
    palette: [[u8; 4]; 256],
    pub layers: [u8; 768],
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

impl World {
    pub fn decode(mut r: &[u8]) -> io::Result<Self> {
        if bytes::<4>(&mut r)? != *b"HPF1" {
            return Err(InvalidData.into());
        }
        for expected in [32, HEIGHT, 7] {
            if i32::from_be_bytes(bytes(&mut r)?) != expected {
                return Err(InvalidData.into());
            }
        }
        let x = f32::from_be_bytes(bytes(&mut r)?);
        let z = f32::from_be_bytes(bytes(&mut r)?);
        if ![x, z].iter().all(|v| (96.0..128.0).contains(v)) {
            return Err(InvalidData.into());
        }
        let mut w = Self {
            cells: vec![0; 49 * COUNT],
            density: vec![0; 49 * COUNT],
            layers: [0; 768],
            palette: [[0; 4]; 256],
            start: Vec3::new(x, 0., z),
        };
        for color in &mut w.palette {
            *color = bytes(&mut r)?
        }
        for i in 0..49 {
            if bytes::<1>(&mut r)? != [0] {
                return Err(InvalidData.into());
            }
            let range = i * COUNT..(i + 1) * COUNT;
            runs(&mut r, &mut w.cells[range.clone()], |r| {
                Ok(u16::from_le_bytes(bytes(r)?))
            })?;
            runs(&mut r, &mut w.density[range], |r| {
                Ok(bytes::<1>(r)?[0] as i8)
            })?;
        }
        if !r.is_empty() {
            return Err(InvalidData.into());
        }
        for y in (0..HEIGHT - 2).rev() {
            let p = IVec3::new(x as i32, y, z as i32);
            if w.solid(p) && !w.solid(p + IVec3::Y) && !w.solid(p + IVec3::Y * 2) {
                w.start.y = y as f32 + 2.7;
                return Ok(w);
            }
        }
        Err(InvalidData.into())
    }

    fn index(p: IVec3) -> Option<usize> {
        let IVec3 { x, y, z } = p;
        if !(0..SIDE).contains(&x) || !(0..SIDE).contains(&z) || !(0..HEIGHT).contains(&y) {
            return None;
        }
        Some(
            (x / 32 + z / 32 * 7) as usize * COUNT
                + (((z % 32) * 32 + x % 32) * HEIGHT + y) as usize,
        )
    }
    pub fn get(&self, p: IVec3) -> u8 {
        Self::index(p).map_or(0, |i| self.cells[i] as u8)
    }
    pub fn edit(&mut self, p: IVec3, id: u8) -> bool {
        let Some(i) = Self::index(p) else {
            return false;
        };
        if p.y == 0 || self.get(p) == 21 {
            return false;
        }
        self.cells[i] = if id == 0 { 0 } else { 0x8000 | id as u16 };
        self.density[i] = -128;
        true
    }
    pub fn solid(&self, p: IVec3) -> bool {
        self.palette[self.get(p) as usize][3] & 1 != 0
    }
    fn visible(&self, p: IVec3) -> bool {
        self.palette[self.get(p) as usize][3] != 0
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

    // One eight-byte instance per exposed quad. Cell layout follows Chunk.idx.
    pub fn mesh(&self, i: usize) -> Vec<[u32; 2]> {
        let mut faces = Vec::new();
        for (j, &v) in self.cells[i * COUNT..(i + 1) * COUNT].iter().enumerate() {
            let id = v as u8;
            let [r, g, b, flags] = self.palette[id as usize];
            if flags == 0 {
                continue;
            }
            let x = i % 7 * 32 + (j / 512) % 32;
            let z = i / 7 * 32 + j / (512 * 32);
            let y = j % 512;
            let p = IVec3::new(x as i32, y as i32, z as i32);
            for (side, n) in [
                IVec3::X,
                IVec3::Y,
                IVec3::Z,
                IVec3::NEG_X,
                IVec3::NEG_Y,
                IVec3::NEG_Z,
            ]
            .into_iter()
            .enumerate()
            {
                let q = p + n;
                let neighbor = self.palette[self.get(q) as usize][3];
                if Self::index(q).is_none() || (neighbor != 0 && neighbor & 2 == 0) {
                    continue;
                }
                let face = match side {
                    1 => 0,
                    4 => 2,
                    _ => 1,
                };
                let layer = self.layers[id as usize * 3 + face] as usize;
                // Short vertical visibility probe in the adjacent column.
                let mut sky = 255u8;
                for h in 1..=16 {
                    let blocker = self.palette[self.get(q + IVec3::Y * h) as usize][3];
                    if blocker & 1 != 0 {
                        sky = 45;
                        break;
                    }
                    if blocker & 2 != 0 {
                        sky = sky.saturating_sub(55).max(60)
                    }
                }
                let [r, g, b] = if id == 30 { [43, 130, 168] } else { [r, g, b] };
                faces.push([
                    (x | z << 8 | y << 16 | side << 25 | layer << 28) as u32,
                    u32::from_le_bytes([r, g, b, sky]),
                ]);
            }
        }
        faces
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
        assert_eq!(World::index(IVec3::new(32, 0, 0)), Some(COUNT));
        assert_eq!(
            World::index(IVec3::new(223, 511, 223)),
            Some(COUNT * 49 - 1)
        );
        assert_eq!(World::index(IVec3::NEG_X), None);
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
        assert!(!w.mesh(24).is_empty());
    }
}
