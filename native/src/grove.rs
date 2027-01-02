//! Gen.generate tree and rock placement. Keep the original 16-cell order and
//! clip to the target chunk before touching the voxel or density arrays.
use super::{outcrops, trees};
const N: usize = 32 * 32 * 512;
const AIR: u8 = 0;
const SMOOTH: u8 = 1;
const LEAF: u8 = 4;
const PLANT: u8 = 5;
struct Chunk<'a> {
    x: i32,
    z: i32,
    voxels: &'a mut [u16],
    density: &'a mut [i8],
    kind: &'a [u8],
}
impl Chunk<'_> {
    fn draw(&mut self, [x, y, z, kind, seed]: [i32; 5]) {
        let origin = [x, y + 1, z];
        let ox = x - self.x;
        let oz = z - self.z;
        // All non-density branches fit the 16-cell generation halo.
        if !(-16..48).contains(&ox) || !(-16..48).contains(&oz) {
            return;
        }
        let cell = |[dx, dy, dz]: [i32; 3], min| {
            let x = ox + dx;
            let y = y + 1 + dy;
            let z = oz + dz;
            if !(0..32).contains(&x) || !(0..32).contains(&z) || !(min..510).contains(&y) {
                return None;
            }
            Some(((z * 32 + x) * 512 + y) as usize)
        };
        if kind < 18 {
            trees::grow(kind, seed, &mut |p, v| {
                let Some(i) = cell(p, 1) else { return };
                let old = self.kind[self.voxels[i] as u8 as usize];
                if matches!(old, AIR | PLANT) || old == LEAF && self.kind[v as usize] != LEAF {
                    self.voxels[i] = v as u16;
                }
            });
        } else {
            outcrops::draw(kind, seed, origin, |p, v, d| {
                let Some(i) = cell(p, 3) else { return };
                let word = self.voxels[i];
                let old = self.kind[word as u8 as usize];
                let scaled = d.clamp(-1., 1.) * 127.;
                let q = (scaled.floor() as i32 + i32::from(scaled - scaled.floor() >= 0.5)) as i8;
                if matches!(old, AIR | PLANT | LEAF) {
                    if d > 0. {
                        self.voxels[i] = v as u16;
                        self.density[i] = q.max(1)
                    } else if old != LEAF && q > self.density[i] {
                        self.density[i] = q.min(-1)
                    }
                } else if old == SMOOTH && (word as i16) > 0 && d > 0. {
                    if matches!(word, 1 | 2 | 4 | 5) {
                        self.voxels[i] = v as u16
                    }
                    self.density[i] = self.density[i].max(q);
                }
            });
        }
    }
}
// Adapter checks VOX, the 256-entry kind array and packed descriptor sizes.
#[unsafe(no_mangle)]
unsafe extern "C" fn grove(
    x: i32,
    z: i32,
    blocks: *mut u16,
    density: *mut i8,
    kind: *const u8,
    records: *const [i32; 5],
    count: i32,
) {
    use std::slice::{from_raw_parts as read, from_raw_parts_mut as write};
    unsafe {
        let mut chunk = Chunk {
            x,
            z,
            voxels: write(blocks, N),
            density: write(density, N),
            kind: read(kind, 256),
        };
        for &row in read(records, count as usize) {
            chunk.draw(row)
        }
    }
}
