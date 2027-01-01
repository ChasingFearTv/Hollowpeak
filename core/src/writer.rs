//! Geometry in the engine's packed formats, the same as MeshWriter.java.
use super::ground::{oct, quant};
use super::rules::Rules;

pub const F_GROUND: u32 = 0;
pub const SOLID: usize = 0;
pub const CUT: usize = 1;
pub const WATER: usize = 2;
pub const F_BLOCK: u32 = 1;
pub const F_CRYSTAL: u32 = 2;
pub const F_PLAIN: u32 = 3;
pub const F_BARK: u32 = 4;
pub const F_LAVA: u32 = 5;
pub const F_CUT: u32 = 6;
pub const F_WATER: u32 = 7;
pub const F_FALL: u32 = 8;
pub const F_GLASS: u32 = 9;
/// Plants of the waters, whose layer counts from the first of them; second number of the material: stands in the air.
pub const F_WEED: u32 = 10;
/// the ends of a sawn log
const LOGTOP: u32 = 24;
pub const DIR: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

#[derive(Default)]
pub struct Writer {
    /// vertices of seven numbers, and position and normal of each
    pub v: Vec<u32>,
    pub vf: Vec<f32>,
    /// triangles: solid, cut-out, water
    pub lists: [Vec<u32>; 3],
    /// the list that tri adds to
    pub cur: usize,
    /// leaf cards of five numbers
    pub l: Vec<u32>,
    /// the light that shapes are written with: sky, warm, cool
    pub ls: f64,
    pub lw: f64,
    pub lc: f64,
    /// 128 while something is written that only stands in for a model from afar
    pub stand: u32,
    /// positions are stored in steps of 1/scale and reach from -4 to 65535 / scale - 4
    pub scale: f64,
}

pub fn u8_(f: f64) -> u32 {
    (f * 255. + 0.5) as u8 as u32
}
pub fn rgb(r: f64, g: f64, b: f64) -> u32 {
    u32::from_le_bytes([r as u8, g as u8, b as u8, 0])
}
pub fn hex(c: u32) -> u32 {
    c >> 16 & 255 | c & 0xff00 | (c & 255) << 16
}
pub fn mix(a: u32, b: u32, t: f64) -> u32 {
    let one = |s: u32| {
        let (a, b) = ((a >> s & 255) as i32, (b >> s & 255) as i32);
        a as f64 + (b - a) as f64 * t
    };
    rgb(one(0), one(8), one(16))
}
/// Where corner (u, w) of a face lies in the cell.
pub fn corner(f: usize, u: f64, w: f64) -> [f64; 3] {
    match f {
        0 => [1., w, 1. - u],
        1 => [0., w, u],
        2 => [u, 1., 1. - w],
        3 => [u, 0., w],
        4 => [u, w, 1.],
        _ => [1. - u, w, 0.],
    }
}
/// The corners of a face one after another.
pub fn uv(k: usize) -> (f64, f64) {
    (if k == 1 || k == 2 { 1. } else { 0. }, if k > 1 { 1. } else { 0. })
}

#[allow(clippy::too_many_arguments)]
impl Writer {
    pub fn begin(&mut self) {
        self.v.clear();
        self.vf.clear();
        self.lists.iter_mut().for_each(Vec::clear);
        self.l.clear();
        self.cur = SOLID;
        self.stand = 0;
        self.scale = 1024.;
    }
    pub fn next(&self) -> u32 {
        (self.v.len() / 7) as u32
    }
    pub fn vertex(&mut self, x: f64, y: f64, z: f64, nx: f64, ny: f64, nz: f64, flag: u32, col: u32, em: f64, layer: u32, mat: u32, light: [f64; 3], ao: f64, tu: f64, tv: f64) -> u32 {
        let n = self.next();
        self.v.extend_from_slice(&[
            quant((x + 4.) * self.scale) | quant(if y > 0. { y } else { 0. } * 120.) << 16,
            quant((z + 4.) * self.scale) | (flag | self.stand) << 16 | layer << 24,
            col & 0xffffff | u8_(em) << 24,
            mat,
            u8_(light[0]) | u8_(light[1]) << 8 | u8_(light[2]) << 16 | u8_(ao) << 24,
            oct(nx, ny, nz),
            quant(tu * 16384.) | quant(tv * 16384.) << 16,
        ]);
        self.vf.extend_from_slice(&[x as f32, y as f32, z as f32, nx as f32, ny as f32, nz as f32]);
        n
    }
    /// A vertex in the light that is set.
    pub fn at(&mut self, x: f64, y: f64, z: f64, nx: f64, ny: f64, nz: f64, flag: u32, col: u32, em: f64, layer: u32, mat: u32, ao: f64, tu: f64, tv: f64) -> u32 {
        let light = [self.ls, self.lw, self.lc];
        self.vertex(x, y, z, nx, ny, nz, flag, col, em, layer, mat, light, ao, tu, tv)
    }
    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.lists[self.cur].extend_from_slice(&[a, b, c]);
    }
    pub fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.lists[self.cur].extend_from_slice(&[a, b, c, a, c, d]);
    }
    pub fn leaf(&mut self, x: f64, y: f64, z: f64, nx: f64, ny: f64, nz: f64, rnd: f64, col: u32, layer: u32, size: f64, ao: f64) {
        self.l.extend_from_slice(&[
            quant((x + 4.) * self.scale) | quant(if y > 0. { y } else { 0. } * 120.) << 16,
            quant((z + 4.) * self.scale) | u8_(rnd) << 16 | u8_(size / 6.) << 24,
            col & 0xffffff | layer << 24,
            u8_(self.ls) | u8_(self.lw) << 8 | u8_(self.lc) << 16 | u8_(ao) << 24,
            oct(nx, ny, nz),
        ]);
    }

    pub fn frustum(&mut self, t: &Rules, a: [f64; 3], b: [f64; 3], r0: f64, r1: f64, n: usize, layer: u32, col: u32, flag: u32, em: f64, v0: f64, v1: f64, cap: bool) {
        let ([ax, ay, az], [bx, by, bz]) = (a, b);
        let (mut dx, mut dy, mut dz) = (bx - ax, by - ay, bz - az);
        let mut l = (dx * dx + dy * dy + dz * dz).sqrt();
        if l < 1e-6 {
            return;
        }
        dx /= l;
        dy /= l;
        dz /= l;
        let (mut ux, mut uy, mut uz) = if dy.abs() > 0.7 { (1. - dx * dx, -dx * dy, -dx * dz) } else { (-dx * dy, 1. - dy * dy, -dy * dz) };
        l = (ux * ux + uy * uy + uz * uz).sqrt();
        ux /= l;
        uy /= l;
        uz /= l;
        let (vx, vy, vz) = (dy * uz - dz * uy, dz * ux - dx * uz, dx * uy - dy * ux);
        let s0 = self.next();
        let circle = &t.round[n];
        for (i, &[c, s]) in circle.iter().enumerate() {
            let (nx, ny, nz) = (ux * c + vx * s, uy * c + vy * s, uz * c + vz * s);
            let tu = if flag == F_BARK { 1. } else { 2. } * i as f64 / n as f64;
            self.at(ax + nx * r0, ay + ny * r0, az + nz * r0, nx, ny, nz, flag, col, em, layer, 0, 0.85, tu, v0);
            self.at(bx + nx * r1, by + ny * r1, bz + nz * r1, nx, ny, nz, flag, col, em, layer, 0, 1., tu, v1);
        }
        for i in 0..n as u32 {
            let a = s0 + i * 2;
            self.tri(a, a + 2, a + 1);
            self.tri(a + 1, a + 2, a + 3);
        }
        if cap && r1 > 0.02 {
            let la = if layer != 0 { LOGTOP } else { 0 };
            let c0 = self.at(bx, by, bz, dx, dy, dz, flag, col, em, la, 0, 1., 0.5, 0.5);
            for &[c, s] in circle {
                self.at(bx + (ux * c + vx * s) * r1, by + (uy * c + vy * s) * r1, bz + (uz * c + vz * s) * r1, dx, dy, dz, flag, col, em, la, 0, 1., 0.5 + c * 0.48, 0.5 + s * 0.48);
            }
            for i in 0..n as u32 {
                self.tri(c0, c0 + 1 + i, c0 + 2 + i);
            }
        }
    }
    pub fn dome(&mut self, t: &Rules, x: f64, y: f64, z: f64, r: f64, h: f64, col: u32, col2: u32, em: f64) {
        let s0 = self.next();
        for (j, &[cp, sp]) in t.ring.iter().enumerate() {
            let (cr, cy) = (cp * r, sp * h);
            for &[c, s] in &t.round[10] {
                self.at(x + c * cr, y + cy, z + s * cr, c * cp, sp + 0.15, s * cp, F_PLAIN, mix(col2, col, j as f64 / 4.), em, 0, 0, 1., 0., 0.);
            }
        }
        for j in 0..4 {
            for i in 0..10 {
                let a = s0 + j * 11 + i;
                let b = a + 11;
                self.tri(a, b, a + 1);
                self.tri(a + 1, b, b + 1);
            }
        }
        let c0 = self.at(x, y + h * 0.18, z, 0., -1., 0., F_PLAIN, mix(0, col2, 0.8), em * 0.7, 0, 0, 0.8, 0., 0.);
        for &[c, s] in &t.round[10] {
            self.at(x + c * r, y, z + s * r, 0., -1., 0., F_PLAIN, col2, em * 0.7, 0, 0, 0.8, 0., 0.);
        }
        for i in 0..10 {
            self.tri(c0, c0 + 1 + i, c0 + 2 + i);
        }
    }
    pub fn shard(&mut self, t: &Rules, x: f64, y: f64, z: f64, nx: f64, ny: f64, nz: f64, len: f64, rad: f64, c: [f64; 3], em: f64) {
        let (mut ux, mut uy, mut uz) = if ny.abs() > 0.7 { (1., 0., 0.) } else { (0., 1., 0.) };
        let (mut vx, mut vy, mut vz) = (ny * uz - nz * uy, nz * ux - nx * uz, nx * uy - ny * ux);
        let l = (vx * vx + vy * vy + vz * vz).sqrt();
        vx /= l;
        vy /= l;
        vz /= l;
        ux = vy * nz - vz * ny;
        uy = vz * nx - vx * nz;
        uz = vx * ny - vy * nx;
        for i in 0..5 {
            let p: [[f64; 3]; 4] = std::array::from_fn(|k| {
                let [c, s] = t.round[5][i + usize::from(k == 1 || k == 2)];
                let r = if k < 2 { rad * 0.8 } else { rad };
                let h = if k < 2 { -0.15 } else { len * 0.68 };
                let (cc, s) = (c * r, s * r);
                [x + nx * h + ux * cc + vx * s, y + ny * h + uy * cc + vy * s, z + nz * h + uz * cc + vz * s]
            });
            let [cc, s] = t.five[i];
            let (fx, fy, fz) = (ux * cc + vx * s, uy * cc + vy * s, uz * cc + vz * s);
            let sh = 0.82 + 0.09 * (i * 7 % 3) as f64;
            let (col, cl) = (rgb(c[0] * sh, c[1] * sh, c[2] * sh), rgb(c[0], c[1], c[2]));
            let q: [u32; 4] = std::array::from_fn(|k| self.at(p[k][0], p[k][1], p[k][2], fx, fy, fz, F_CRYSTAL, col, em * if k > 1 { 1. } else { 0.5 }, 0, 0, 1., 0., 0.));
            self.quad(q[0], q[1], q[2], q[3]);
            let (tx, ty, tz) = (fx * 0.8 + nx * 0.6, fy * 0.8 + ny * 0.6, fz * 0.8 + nz * 0.6);
            let a = self.at(p[3][0], p[3][1], p[3][2], tx, ty, tz, F_CRYSTAL, cl, em, 0, 0, 1., 0., 0.);
            let b = self.at(p[2][0], p[2][1], p[2][2], tx, ty, tz, F_CRYSTAL, cl, em, 0, 0, 1., 0., 0.);
            let d = self.at(x + nx * len, y + ny * len, z + nz * len, tx, ty, tz, F_CRYSTAL, mix(cl, 0xffffff, 0.6), em, 0, 0, 1., 0., 0.);
            self.tri(a, b, d);
        }
    }
    /// Upright cards of a plant, in pairs that fan out from its crown.
    pub fn cross(&mut self, x: f64, y: f64, z: f64, w: f64, h: f64, layer: u32, n: usize, sway: f64, col: u32, rot: f64) {
        let o = std::mem::replace(&mut self.cur, CUT);
        for k in 0..n {
            let a = rot + k as f64 * std::f64::consts::PI / n as f64;
            let (c, s, r) = (a.cos(), a.sin(), w * 0.5);
            let lean = if k % 2 == 0 { 1. } else { -1. } * r * (0.33 + 0.17 * (3. * a).cos());
            let high = h * (0.89 + 0.11 * (4. * a).sin());
            let bend = 0.14 * r;
            let m = u8_(sway);
            let l = self.at(x - 0.63 * c * r, y, z - 0.63 * s * r, -c * 0.42, 1., -s * 0.42, F_CUT, col, 0., layer, 0, 0.60, 0., 1.);
            let e = self.at(x + 0.63 * c * r, y, z + 0.63 * s * r, c * 0.42, 1., s * 0.42, F_CUT, col, 0., layer, 0, 0.60, 1., 1.);
            let t = self.at(x + r * c - s * lean, y + high * 0.92, z + r * s + c * lean, c * 0.7 - s * 0.2, 0.8, s * 0.7 + c * 0.2, F_CUT, col, 0., layer, m, 0.94, 1., 0.);
            let u = self.at(x - r * c - s * lean, y + high, z - r * s + c * lean, -c * 0.7 - s * 0.2, 0.8, -s * 0.7 + c * 0.2, F_CUT, col, 0., layer, m, 1., 0., 0.);
            let v0 = self.at(x + s * bend, y, z - c * bend, 0., 1., 0., F_CUT, col, 0., layer, 0, 0.56, 0.5, 1.);
            let v1 = self.at(x - s * (lean - bend), y + high * 1.045, z + c * (lean - bend), s * 0.28, 1., -c * 0.28, F_CUT, col, 0., layer, m, 1., 0.5, 0.);
            self.quad(l, v0, v1, u);
            self.quad(v0, e, t, v1);
        }
        self.cur = o;
    }
    #[allow(clippy::too_many_arguments)]
    pub fn weed(&mut self, [x, y, z]: [f64; 3], w: f64, h: f64, layer: u32, sway: f64, lean: [f64; 2], rot: f64, dry: bool) {
        let o = std::mem::replace(&mut self.cur, CUT);
        let (air, m) = (if dry { 255 << 8 } else { 0 }, u8_(sway));
        for k in 0..2 {
            let a = rot + k as f64 * std::f64::consts::PI / 2.;
            let (c, s, r) = (a.cos() * w * 0.5, a.sin() * w * 0.5, 0.35);
            // three rows, so that it bends like something alive
            let row: [[u32; 2]; 3] = std::array::from_fn(|q| {
                let t = q as f64 / 2.;
                let (px, pz, py) = (x + lean[0] * t * t * h, z + lean[1] * t * t * h, y + h * t);
                let mat = (m as f64 * t * t) as u32 | air;
                let side = |e: f64| (px + c * e, pz + s * e);
                let ((ax, az), (bx, bz)) = (side(-1.), side(1.));
                let ao = 0.62 + 0.38 * t;
                [self.at(ax, py, az, -c * r, 1., -s * r, F_WEED, 0xffffff, 0., layer, mat, ao, 0., 1. - t), self.at(bx, py, bz, c * r, 1., s * r, F_WEED, 0xffffff, 0., layer, mat, ao, 1., 1. - t)]
            });
            for q in 0..2 {
                self.quad(row[q][0], row[q][1], row[q + 1][1], row[q + 1][0]);
            }
        }
        self.cur = o;
    }
}
