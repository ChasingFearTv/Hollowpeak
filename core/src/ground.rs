//! From ItzAngel90's native port of the game.
//! hp.Mesher.ground and MeshWriter.V. Preserve the Java rounding and
//! accumulation order, including single precision diagonal comparisons.
use super::mesh_stage::{C, H, RS, W};
use super::writer::Writer;

pub(super) fn pack(v: [f64; 4]) -> u32 {
    u32::from_le_bytes(v.map(|x| (x * 255. + 0.5) as u8))
}
/// Math.round: ties go up. Cut off and corrected, because rounding down is a slow call on older processors.
pub(super) fn quant(x: f64) -> u32 {
    let i = x as i32;
    let f = x - i as f64;
    (i + i32::from(f >= 0.5) - i32::from(f < -0.5)) as u32 & 65535
}
pub(super) fn oct(mut x: f64, y: f64, mut z: f64) -> u32 {
    let s = x.abs() + y.abs() + z.abs();
    if s < 1e-9 {
        return 0;
    }
    x /= s;
    z /= s;
    if y < 0. {
        (x, z) = (
            (1. - z.abs()) * if x >= 0. { 1. } else { -1. },
            (1. - x.abs()) * if z >= 0. { 1. } else { -1. },
        );
    }
    quant(x * 32767.) | quant(z * 32767.) << 16
}

pub(super) struct Region<'a> {
    pub r: &'a [u16],
    pub kind: &'a [u8],
    pub full: &'a [u8],
    pub op: &'a [u8],
    pub light: [&'a [u8]; 3],
    pub tints: &'a [u8],
    pub mat: &'a [f32],
    pub ed: &'a [f32],
}
fn cell(id: usize) -> (usize, usize, usize, usize) {
    let (x, y, z) = (id / H % C, id % H, id / H / C);
    (x, y, z, (15 + x + RS * (15 + z)) * H + y)
}
impl Region<'_> {
    fn occ(&self, x: f64, y: f64, z: f64) -> f64 {
        let i = (x as usize + RS * z as usize) * H + (y as usize).min(H - 1);
        self.op[self.r[i] as usize] as f64
    }
    fn shade(&self, id: usize, p: &[f64], v: &mut [u32], vf: &mut [f32]) {
        let (x, y, z, rb) = cell(id);
        let [px, py, pz, nx, ny, nz] = *p.first_chunk::<6>().unwrap();
        let mut m = [0.; 8];
        let mut sum = 0.;
        let mut lights = [0.; 3];
        let mut air = 0;
        for k in 0..8 {
            let dx = k & 1;
            let dz = k >> 1 & 1;
            let i = rb + H * (dx + RS * dz) + (k >> 2);
            let mut b = self.r[i] as usize;
            if b == 0x7f01 {
                b = 1
            }
            if self.kind[b] == 1 {
                let w = if (b == 1 || b == 5) && ny > 0.1 {
                    3.5
                } else {
                    1.
                };
                let (tx, tz) = (31 + x + dx, 31 + z + dz);
                let tint = ((tx / 32 + 3 * (tz / 32)) * 1024 + tx % 32 + 32 * (tz % 32)) * 3;
                for (j, a) in m.iter_mut().enumerate() {
                    let val = if b == 1 && j < 3 {
                        self.tints[tint + j] as f64
                    } else {
                        self.mat[(b & 255) * 8 + j] as f64
                    };
                    *a += val * w;
                }
                sum += w;
            }
            if self.op[b] == 0 {
                air += 1;
                for (a, l) in lights.iter_mut().zip(self.light) {
                    *a += l[i] as f64;
                }
            }
        }
        let q = if air == 0 { 0. } else { 1. / (air * 15) as f64 };
        let bx = (15 + x) as f64 + px + 0.5;
        let by = y as f64 + py + 0.5;
        let bz = (15 + z) as f64 + pz + 0.5;
        let mut ao = 1.
            - 0.2 * self.occ(bx + nx * 1.4, by + ny * 1.4, bz + nz * 1.4)
            - 0.1 * self.occ(bx + nx * 2.6, by + ny * 2.6, bz + nz * 2.6);
        let (a, b, c) = (bx + nx, by + ny + 0.2, bz + nz);
        ao -= 0.11
            * (self.occ(a + 1.2, b, c)
                + self.occ(a - 1.2, b, c)
                + self.occ(a, b, c + 1.2)
                + self.occ(a, b, c - 1.2));
        let [r, g, blue, w0, w1, w2, w3, em] = m.map(|v| v / sum);
        let (x, y, z) = (
            x as f64 - 0.5 + px,
            y as f64 + 0.5 + py,
            z as f64 - 0.5 + pz,
        );
        vf.copy_from_slice(&[x, y, z, nx, ny, nz].map(|v| v as f32));
        v.copy_from_slice(&[
            quant((x + 4.) * 1024.) | quant(y * 120.) << 16,
            quant((z + 4.) * 1024.) | if em > 0.05 { 2 << 16 } else { 0 },
            u32::from_le_bytes([r as u8, g as u8, blue as u8, (em * 255. + 0.5) as u8]),
            pack([w0, w1, w2, w3]),
            pack([lights[0] * q, lights[1] * q, lights[2] * q, ao.max(0.3)]),
            oct(nx, ny, nz),
            0,
        ]);
    }
}
fn face(vf: &[f32], [a, b, c, d]: [i32; 4], flip: bool) -> [i32; 6] {
    let dist = |i: i32, j: i32| {
        let mut s = 0.;
        for k in 0..3 {
            let dx = vf[i as usize * 6 + k] - vf[j as usize * 6 + k];
            s += dx * dx
        }
        s
    };
    match (dist(a, c) <= dist(b, d), flip) {
        (true, false) => [a, b, c, a, c, d],
        (true, true) => [a, c, b, a, d, c],
        (false, false) => [a, b, d, b, c, d],
        (false, true) => [a, d, b, b, d, c],
    }
}

// The sorted IDs contain every possible positive corner of an emitted quad.
// Missing corners would be discarded by Java's face() anyway.
impl Region<'_> {
    fn faces(
        &self,
        ids: &[i32],
        vi: &[i32],
        vf: &[f32],
        indices: &mut Vec<u32>,
        grass: &mut Vec<u32>,
    ) {
        for &id in ids {
            let j = id as usize;
            let (x, y, z, i) = cell(j);
            if x == 0 || y == 0 || z == 0 {
                continue;
            }
            let e = (x + W * z) * H + y;
            let s = self.ed[e] > 0.;
            for (dir, (step, delta, u, v)) in
                [(1, 1, H, C * H), (H, H, C * H, 1), (W * H, RS * H, 1, H)]
                    .into_iter()
                    .enumerate()
            {
                if s == (self.ed[e + step] > 0.)
                    || self.kind[self.r[if s { i } else { i + delta }] as usize] != 1
                {
                    continue;
                }
                let corners = [vi[j - u - v], vi[j - u], vi[j], vi[j - v]];
                if corners.iter().any(|&c| c < 0) {
                    continue;
                }
                indices.extend(face(vf, corners, !s).map(|i| i as u32));
                let above = self.r[i + 1] as usize;
                if dir == 0
                    && s
                    && self.r[i] == 1
                    && above & 255 != 149
                    && self.kind[above] != 2
                    && self.full[above] == 0
                {
                    grass.extend(corners.map(|i| i as u32));
                }
            }
        }
    }
}

/// Turns the corners that mesh_stage found into vertices, triangles and grass patches at the start of an empty mesh.
pub(super) fn ground(region: &Region, ids: &[i32], p: &[f64], vi: &mut [i32], w: &mut Writer, grass: &mut Vec<u32>) {
    let n = ids.len();
    w.v.resize(n * 7, 0);
    w.vf.resize(n * 6, 0.);
    for (j, &id) in ids.iter().enumerate() {
        vi[id as usize] = j as i32;
        region.shade(id as usize, &p[6 * j..], &mut w.v[7 * j..7 * j + 7], &mut w.vf[6 * j..6 * j + 6]);
    }
    region.faces(ids, vi, &w.vf, &mut w.lists[0], grass);
    for &id in ids {
        vi[id as usize] = -1;
    }
}
