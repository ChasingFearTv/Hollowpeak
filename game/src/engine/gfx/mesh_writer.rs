#[allow(unused_imports)]
use crate::prelude::*;

/// Builds geometry in the engine's packed formats. A game's mesher extends this and calls V/tri/box/frustum/leaf and so on.
/// Vertex: 7 ints. Grass tuft: 4 ints. Leaf card: 5 ints. The matching decoders are in res/shaders/common.glsl.
#[derive(Default)]
#[repr(C)]
pub struct MeshWriter {
    pub v: Fin<Ref<Buf>>,
    pub si: Fin<Ref<Buf>>,
    pub ci: Fin<Ref<Buf>>,
    pub wi: Fin<Ref<Buf>>,
    pub g: Fin<Ref<Buf>>,
    pub l: Fin<Ref<Buf>>,
    pub vf: Var<Arr<f32>>,
    // position and normal of every vertex written so far
    /// Index list that tri() appends to: si solid, ci cut-out, wi water.
    pub cur: Var<Ref<Buf>>,
    pub scale: Var<f32>,
    pub cap_layer: Var<i32>,
    /// Current light (sky, warm, cool; 0..1) used by the shape helpers.
    pub ls: Var<f64>,
    pub lw: Var<f64>,
    pub lc: Var<f64>,
    /// 128 while something is written that only stands in for a model from afar (see mesh.vert).
    pub stand: Var<i32>,
    pub co: Fin<Arr<f64>>,
    /// Makes solid triangles that no daylight reaches a mesh of their own (MeshData.deep).
    pub parts: Var<bool>,
    /// Leaves those triangles out altogether, for land that is only seen from afar.
    pub shallow: Var<bool>,
}
impl rt::Obj for MeshWriter {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 103, name: "engine.gfx.MeshWriter", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.v, to);
        rt::cycles::see(&self.si, to);
        rt::cycles::see(&self.ci, to);
        rt::cycles::see(&self.wi, to);
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.l, to);
        rt::cycles::see(&self.vf, to);
        rt::cycles::see(&self.cur, to);
        rt::cycles::see(&self.co, to);
    }
}
/// What all of `MeshWriter` share.
#[derive(Default)]
pub struct MeshWriterStatics {
    // corner tables shared by every box face: +x -x +y -y +z -z
    pub DIR: Fin<Arr<Arr<i32>>>,
}
static MESH_WRITER_STATICS: rt::shared::Statics<MeshWriterStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl MeshWriter {
    /// How a surface is shaded.
    pub const F_GROUND: i32 = 0;
    pub const F_BLOCK: i32 = 1;
    pub const F_CRYSTAL: i32 = 2;
    pub const F_PLAIN: i32 = 3;
    pub const F_BARK: i32 = 4;
    pub const F_LAVA: i32 = 5;
    pub const F_CUT: i32 = 6;
    pub const F_WATER: i32 = 7;
    pub const F_FALL: i32 = 8;
    pub const F_GLASS: i32 = 9;
    pub const VERT: i32 = 7;
    pub const TUFT: i32 = 4;
    pub const CARD: i32 = 5;
    // ------------------------------------------------------------ packing
    /// Heights are stored in steps of 1 / YS, so meshes reach up to 546 m.
    pub const YS: i32 = 120;
    // ------------------------------------------------------------ primitives
    pub const TAU: f64 = PI * 2.;
    #[inline]
    pub fn st() -> &'static MeshWriterStatics { MESH_WRITER_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MeshWriterStatics) {
        Fin::init(&st.DIR, arr![arr![1, 0, 0], arr![-1, 0, 0], arr![0, 1, 0], arr![0, -1, 0], arr![0, 0, 1], arr![0, 0, -1]]);
    }
    pub fn construct(&self) {
        Fin::init(&self.v, Buf::new(1_i32 << 18));
        Fin::init(&self.si, Buf::new(1_i32 << 17));
        Fin::init(&self.ci, Buf::new(1_i32 << 13));
        Fin::init(&self.wi, Buf::new(1_i32 << 13));
        Fin::init(&self.g, Buf::new(1_i32 << 16));
        Fin::init(&self.l, Buf::new(1_i32 << 17));
        self.vf.set(Arr::<f32>::new(1_i32 << 17));
        self.cur.set(self.si.clone());
        self.scale.set(1024.);
        self.ls.set(1.);
        Fin::init(&self.co, Arr::<f64>::new(3));
    }
    pub fn light_at(&self, x: f64, y: f64, z: f64) {
        if let Some(it) = rt::shared::under::<_, Mesher>(self) { return it.light_at_own(x, y, z); }
        self.light_at_own(x, y, z)
    }
    /// `light_at` as `MeshWriter` does it.
    pub fn light_at_own(&self, x: f64, y: f64, z: f64) {}
    /// Starts a new mesh. Positions are stored in 1/posScale steps and may range from -4 to 65535 / posScale - 4.
    pub fn begin(&self, pos_scale: f32) {
        self.v.n.set(self.si.n.put(self.ci.n.put(self.wi.n.put(self.g.n.put(self.l.n.put(0))))));
        self.cur.set(self.si.clone());
        self.scale.set(pos_scale);
    }
    pub fn u8(f: f64) -> i32 { if f <= 0. { 0 } else if f >= 1. { 255 } else { (f * 255. + 0.5) as i32 } }
    pub fn s8(f: f64) -> i32 { (if f <= -1. { -127 } else if f >= 1. { 127 } else { round(f * 127.) as i32 }) & 255 }
    pub fn oct(mut x: f64, mut y: f64, mut z: f64) -> i32 {
        let mut s: f64 = x.abs() + y.abs() + z.abs();
        if s < 1e-9 {
            y = 1.;
            s = 1.;
        }
        x /= s;
        z /= s;
        if y < 0. {
            let ox: f64 = (1. - z.abs()) * (if x >= 0. { 1 } else { -1 }) as f64;
            z = (1. - x.abs()) * (if z >= 0. { 1 } else { -1 }) as f64;
            x = ox;
        }
        round(x * 32767.) as i32 & 0xffff | (round(z * 32767.) as i32 & 0xffff) << 16
    }
    pub fn rgb(r: f64, gg: f64, b: f64) -> i32 {
        (if r <= 0. { 0 } else if r >= 255. { 255 } else { r as i32 }) | (if gg <= 0. { 0 } else if gg >= 255. { 255 } else { gg as i32 }) << 8 | (if b <= 0. { 0 } else if b >= 255. { 255 } else { b as i32 }) << 16
    }
    pub fn hex(c: i32) -> i32 { c >> 16 & 255 | c & 0xff00 | (c & 255) << 16 }
    pub fn pxy(&self, x: f64, y: f64) -> i32 {
        round((x + 4.) * self.scale.get() as f64) as i32 & 0xffff | (round(max(0., y) * MeshWriter::YS as f64) as i32 & 0xffff) << 16
    }
    pub fn pz(&self, z: f64) -> i32 { round((z + 4.) * self.scale.get() as f64) as i32 & 0xffff }
    pub fn V(&self, x: f64, y: f64, z: f64, nx: f64, ny: f64, nz: f64, flag: i32, col: i32, em: f64, layer: i32, mat: i32, ls: f64, lw: f64, lc: f64, ao: f64,
        tu: f64, tv: f64) -> i32 {
        self.v.need(7);
        let n: i32 = self.v.n.get() / 7;
        let a: Arr<i32> = self.v.a.get();
        let o: i32 = self.v.n.get();
        a.set(o, self.pxy(x, y));
        a.set(o + 1, self.pz(z) | (flag | self.stand.get()) << 16 | layer << 24);
        a.set(o + 2, col & 0xffffff | MeshWriter::u8(em) << 24);
        a.set(o + 3, mat);
        a.set(o + 4, MeshWriter::u8(ls) | MeshWriter::u8(lw) << 8 | MeshWriter::u8(lc) << 16 | MeshWriter::u8(ao) << 24);
        a.set(o + 5, MeshWriter::oct(nx, ny, nz));
        a.set(o + 6, round(tu * 16384.) as i32 & 0xffff | (round(tv * 16384.) as i32 & 0xffff) << 16);
        self.v.n.add(7);
        if n * 6 + 6 > self.vf.peek().len() { self.vf.set(self.vf.get().copy_of(self.vf.peek().len() * 2)); }
        let f: i32 = n * 6;
        self.vf.peek().set(f, x as f32);
        self.vf.peek().set(f + 1, y as f32);
        self.vf.peek().set(f + 2, z as f32);
        self.vf.peek().set(f + 3, nx as f32);
        self.vf.peek().set(f + 4, ny as f32);
        self.vf.peek().set(f + 5, nz as f32);
        n
    }
    pub fn tri(&self, a: i32, b: i32, c: i32) {
        let q: Ref<Buf> = self.cur.get();
        q.need(3);
        q.a.get().set(q.n.inc(), a);
        q.a.get().set(q.n.inc(), b);
        q.a.get().set(q.n.inc(), c);
    }
    pub fn quad(&self, a: i32, b: i32, c: i32, d: i32) {
        self.tri(a, b, c);
        self.tri(a, c, d);
    }
    pub fn leaf(&self, x: f64, y: f64, z: f64, nx: f64, ny: f64, nz: f64, rnd: f64, col: i32, layer: i32, size: f64, ls: f64, lw: f64, lc: f64, ao: f64) {
        self.l.need(5);
        let o: i32 = self.l.n.get();
        let a: Arr<i32> = self.l.a.get();
        a.set(o, self.pxy(x, y));
        a.set(o + 1, self.pz(z) | MeshWriter::u8(rnd) << 16 | MeshWriter::u8(size / 6.) << 24);
        a.set(o + 2, col & 0xffffff | layer << 24);
        a.set(o + 3, MeshWriter::u8(ls) | MeshWriter::u8(lw) << 8 | MeshWriter::u8(lc) << 16 | MeshWriter::u8(ao) << 24);
        a.set(o + 4, MeshWriter::oct(nx, ny, nz));
        self.l.n.add(5);
    }
    /// A tuft of three grass blades standing on ground with the given normal. Write them in mixed order: far away only the first ones of a mesh are drawn.
    pub fn tuft(&self, x: f64, y: f64, z: f64, nx: f64, nz: f64, rnd: f64, col: i32) {
        self.g.need(MeshWriter::TUFT);
        let o: i32 = self.g.n.get();
        let light: i32 = MeshWriter::u8(self.ls.get()) | MeshWriter::u8(self.lw.get()) << 8 | MeshWriter::u8(self.lc.get()) << 16 | 0xff000000_u32 as i32;
        self.g.a.get().set(o, self.pxy(x, y));
        self.g.a.get().set(o + 1, self.pz(z) | MeshWriter::s8(nx) << 16 | MeshWriter::s8(nz) << 24);
        self.g.a.get().set(o + 2, col & 0xffffff | MeshWriter::u8(rnd) << 24);
        self.g.a.peek().set(o + 3, light);
        self.g.n.add(MeshWriter::TUFT);
    }
    pub fn frustum(&self, ax: f64, ay: f64, az: f64, bx: f64, by: f64, bz: f64, r0: f64, r1: f64, n: i32, layer: i32, col: i32, flag: i32, em: f64, v0: f64,
        v1: f64, cap: bool) {
        let mut dx: f64 = bx - ax;
        let mut dy: f64 = by - ay;
        let mut dz: f64 = bz - az;
        let mut L: f64 = (dx * dx + dy * dy + dz * dz).sqrt();
        if L < 1e-6 { return; }
        dx /= L;
        dy /= L;
        dz /= L;
        let mut ux: f64 = Default::default();
        let mut uy: f64 = Default::default();
        let mut uz: f64 = Default::default();
        if dy.abs() > 0.7 {
            ux = 1. - dx * dx;
            uy = -dx * dy;
            uz = -dx * dz;
        } else {
            ux = -dx * dy;
            uy = 1. - dy * dy;
            uz = -dy * dz;
        }
        L = (ux * ux + uy * uy + uz * uz).sqrt();
        ux /= L;
        uy /= L;
        uz /= L;
        let vx: f64 = dy * uz - dz * uy;
        let vy: f64 = dz * ux - dx * uz;
        let vz: f64 = dx * uy - dy * ux;
        let s0: i32 = self.v.n.get() / 7;
        let mat: i32 = 0;
        for i in 0..=n {
            let a: f64 = i as f64 * MeshWriter::TAU / n as f64;
            let c: f64 = a.cos();
            let s: f64 = a.sin();
            let nx: f64 = ux * c + vx * s;
            let ny: f64 = uy * c + vy * s;
            let nz: f64 = uz * c + vz * s;
            let tu: f64 = (if flag == MeshWriter::F_BARK { 1. } else { 2. }) * i as f64 / n as f64;
            self.V(ax + nx * r0, ay + ny * r0, az + nz * r0, nx, ny, nz, flag, col, em, layer, mat, self.ls.get(), self.lw.get(), self.lc.get(), 0.85, tu, v0);
            self.V(bx + nx * r1, by + ny * r1, bz + nz * r1, nx, ny, nz, flag, col, em, layer, mat, self.ls.get(), self.lw.get(), self.lc.get(), 1., tu, v1);
        }
        for i in 0..n {
            let a: i32 = s0 + i * 2;
            self.tri(a, a + 2, a + 1);
            self.tri(a + 1, a + 2, a + 3);
        }
        if cap && r1 > 0.02 {
            let la: i32 = if layer != 0 { self.cap_layer.get() } else { 0 };
            let c0: i32 = self.V(bx, by, bz, dx, dy, dz, flag, col, em, la, mat, self.ls.get(), self.lw.get(), self.lc.get(), 1., 0.5, 0.5);
            for i in 0..=n {
                let a: f64 = i as f64 * MeshWriter::TAU / n as f64;
                let c: f64 = a.cos();
                let s: f64 = a.sin();
                self.V(bx + (ux * c + vx * s) * r1, by + (uy * c + vy * s) * r1, bz + (uz * c + vz * s) * r1, dx, dy, dz, flag, col, em, la, mat,
                    self.ls.get(), self.lw.get(), self.lc.get(), 1., 0.5 + c * 0.48, 0.5 + s * 0.48);
            }
            for i in 0..n { self.tri(c0, c0 + 1 + i, c0 + 2 + i); }
        }
    }
    pub fn mix(a: i32, b: i32, t: f64) -> i32 {
        MeshWriter::rgb((a & 255) as f64 + ((b & 255) - (a & 255)) as f64 * t, (a >> 8 & 255) as f64 + ((b >> 8 & 255) - (a >> 8 & 255)) as f64 * t,
            (a >> 16 & 255) as f64 + ((b >> 16 & 255) - (a >> 16 & 255)) as f64 * t)
    }
    pub fn dome(&self, x: f64, y: f64, z: f64, r: f64, h: f64, col: i32, col2: i32, em: f64) {
        let n: i32 = 10;
        let m: i32 = 4;
        let s0: i32 = self.v.n.get() / 7;
        for j in 0..=m {
            let p: f64 = j as f64 * PI / 2. / m as f64;
            let cr: f64 = p.cos() * r;
            let cy: f64 = p.sin() * h;
            for i in 0..=n {
                let a: f64 = i as f64 * MeshWriter::TAU / n as f64;
                let c: f64 = a.cos();
                let s: f64 = a.sin();
                self.V(x + c * cr, y + cy, z + s * cr, c * p.cos(), p.sin() + 0.15, s * p.cos(), MeshWriter::F_PLAIN, MeshWriter::mix(col2, col,
                    j as f64 / m as f64), em, 0, 0, self.ls.get(), self.lw.get(), self.lc.get(), 1., 0., 0.);
            }
        }
        for j in 0..m {
            for i in 0..n {
                let a: i32 = s0 + j * (n + 1) + i;
                let b: i32 = a + n + 1;
                self.tri(a, b, a + 1);
                self.tri(a + 1, b, b + 1);
            }
        }
        let c0: i32 = self.V(x, y + h * 0.18, z, 0., -1., 0., MeshWriter::F_PLAIN, MeshWriter::mix(0, col2, 0.8), em * 0.7, 0, 0, self.ls.get(), self.lw.get(),
            self.lc.get(), 0.8, 0., 0.);
        for i in 0..=n {
            let a: f64 = i as f64 * MeshWriter::TAU / n as f64;
            self.V(x + a.cos() * r, y, z + a.sin() * r, 0., -1., 0., MeshWriter::F_PLAIN, col2, em * 0.7, 0, 0, self.ls.get(), self.lw.get(), self.lc.get(),
                0.8, 0., 0.);
        }
        for i in 0..n { self.tri(c0, c0 + 1 + i, c0 + 2 + i); }
    }
    pub fn shard(&self, x: f64, y: f64, z: f64, nx: f64, ny: f64, nz: f64, len: f64, rad: f64, c: &Arr<f32>, em: f64) {
        let mut ux: f64 = Default::default();
        let mut uy: f64 = Default::default();
        let mut uz: f64 = Default::default();
        if ny.abs() > 0.7 {
            ux = 1.;
            uy = { uz = 0.; uz };
        } else {
            ux = { uz = 0.; uz };
            uy = 1.;
        }
        let mut vx: f64 = ny * uz - nz * uy;
        let mut vy: f64 = nz * ux - nx * uz;
        let mut vz: f64 = nx * uy - ny * ux;
        let L: f64 = (vx * vx + vy * vy + vz * vz).sqrt();
        vx /= L;
        vy /= L;
        vz /= L;
        ux = vy * nz - vz * ny;
        uy = vz * nx - vx * nz;
        uz = vx * ny - vy * nx;
        for i in 0..5 {
            let p: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(4);
            for k in 0..4 {
                let a: f64 = (i + (if k == 1 || k == 2 { 1 } else { 0 })) as f64 * MeshWriter::TAU / 5.;
                let r: f64 = if k < 2 { rad * 0.8 } else { rad };
                let h: f64 = if k < 2 { -0.15 } else { len * 0.68 };
                let cc: f64 = a.cos() * r;
                let s: f64 = a.sin() * r;
                p.set(k, arr![x + nx * h + ux * cc + vx * s, y + ny * h + uy * cc + vy * s, z + nz * h + uz * cc + vz * s]);
            }
            let a: f64 = (i as f64 + 0.5) * MeshWriter::TAU / 5.;
            let cc: f64 = a.cos();
            let s: f64 = a.sin();
            let fx: f64 = ux * cc + vx * s;
            let fy: f64 = uy * cc + vy * s;
            let fz: f64 = uz * cc + vz * s;
            let sh: f64 = 0.82 + 0.09 * (i * 7 % 3) as f64;
            let col: i32 = MeshWriter::rgb(c[0] as f64 * sh, c[1] as f64 * sh, c[2] as f64 * sh);
            let cl: i32 = MeshWriter::rgb(c[0] as f64, c[1] as f64, c[2] as f64);
            let q: Arr<i32> = Arr::<i32>::new(4);
            for k in 0..4 {
                q.set(k, self.V(p[k][0], p[k][1], p[k][2], fx, fy, fz, MeshWriter::F_CRYSTAL, col, em * (if k > 1 { 1. } else { 0.5 }), 0, 0, self.ls.get(),
                    self.lw.get(), self.lc.get(), 1., 0., 0.));
            }
            self.quad(q[0], q[1], q[2], q[3]);
            let tx: f64 = fx * 0.8 + nx * 0.6;
            let ty: f64 = fy * 0.8 + ny * 0.6;
            let tz: f64 = fz * 0.8 + nz * 0.6;
            self.tri(self.V(p[3][0], p[3][1], p[3][2], tx, ty, tz, MeshWriter::F_CRYSTAL, cl, em, 0, 0, self.ls.get(), self.lw.get(), self.lc.get(), 1., 0.,
                0.), self.V(p[2][0], p[2][1], p[2][2], tx, ty, tz, MeshWriter::F_CRYSTAL, cl, em, 0, 0, self.ls.get(), self.lw.get(), self.lc.get(), 1., 0.,
                0.), self.V(x + nx * len, y + ny * len, z + nz * len, tx, ty, tz, MeshWriter::F_CRYSTAL, MeshWriter::mix(cl, 0xffffff, 0.6), em, 0, 0,
                self.ls.get(), self.lw.get(), self.lc.get(), 1., 0., 0.));
        }
    }
    pub fn cross(&self, x: f64, y: f64, z: f64, w: f64, h: f64, layer: i32, n: i32, sway: f64, col: i32, rot: f64) {
        // Three pairs of leaves can share the same budget as three upright cards.
        // Each pair fans out from the crown, cupping toward the central stem.
        let o: Ref<Buf> = self.cur.get();
        self.cur.set(self.ci.clone());
        for k in 0..n {
            let a: f64 = rot + k as f64 * PI / n as f64;
            let c: f64 = a.cos();
            let s: f64 = a.sin();
            let r: f64 = w * 0.5;
            let lean: f64 = (if k % 2 == 0 { 1 } else { -1 }) as f64 * r * (0.33 + 0.17 * (3. * a).cos());
            let high: f64 = h * (0.89 + 0.11 * (4. * a).sin());
            let bend: f64 = 0.14 * r;
            let m: i32 = MeshWriter::u8(sway);
            let l: i32 = self.V(x - 0.63 * c * r, y, z - 0.63 * s * r, -c * 0.42, 1., -s * 0.42, MeshWriter::F_CUT, col, 0., layer, 0, self.ls.get(),
                self.lw.get(), self.lc.get(), 0.60, 0., 1.);
            let e: i32 = self.V(x + 0.63 * c * r, y, z + 0.63 * s * r, c * 0.42, 1., s * 0.42, MeshWriter::F_CUT, col, 0., layer, 0, self.ls.get(),
                self.lw.get(), self.lc.get(), 0.60, 1., 1.);
            let t: i32 = self.V(x + r * c - s * lean, y + high * 0.92, z + r * s + c * lean, c * 0.7 - s * 0.2, 0.8, s * 0.7 + c * 0.2, MeshWriter::F_CUT, col,
                0., layer, m, self.ls.get(), self.lw.get(), self.lc.get(), 0.94, 1., 0.);
            let u: i32 = self.V(x - r * c - s * lean, y + high, z - r * s + c * lean, -c * 0.7 - s * 0.2, 0.8, -s * 0.7 + c * 0.2, MeshWriter::F_CUT, col, 0.,
                layer, m, self.ls.get(), self.lw.get(), self.lc.get(), 1., 0., 0.);
            let v0: i32 = self.V(x + s * bend, y, z - c * bend, 0., 1., 0., MeshWriter::F_CUT, col, 0., layer, 0, self.ls.get(), self.lw.get(), self.lc.get(),
                0.56, 0.5, 1.);
            let v1: i32 = self.V(x - s * (lean - bend), y + high * 1.045, z + c * (lean - bend), s * 0.28, 1., -c * 0.28, MeshWriter::F_CUT, col, 0., layer, m,
                self.ls.get(), self.lw.get(), self.lc.get(), 1., 0.5, 0.);
            self.quad(l, v0, v1, u);
            self.quad(v0, e, t, v1);
        }
        self.cur.set(o.clone());
    }
    pub fn corner(f: i32, u: f64, w: f64, o: &Arr<f64>) {
        match f {
            0 => {
                o.set(0, 1.);
                o.set(2, 1. - u);
                o.set(1, w);
            }
            1 => {
                o.set(0, 0.);
                o.set(2, u);
                o.set(1, w);
            }
            2 => {
                o.set(1, 1.);
                o.set(0, u);
                o.set(2, 1. - w);
            }
            3 => {
                o.set(1, 0.);
                o.set(0, u);
                o.set(2, w);
            }
            4 => {
                o.set(2, 1.);
                o.set(0, u);
                o.set(1, w);
            }
            _ => {
                o.set(2, 0.);
                o.set(0, 1. - u);
                o.set(1, w);
            }
        }
    }
    /// An axis-aligned box inside voxel (x,y,z). Texture coordinates follow the block grid; skip is a bit mask of faces to leave out.
    pub fn box_(&self, x: f64, y: f64, z: f64, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, lay: &Arr<i32>, col: i32, flag: i32, em: f64, skip: i32,
        lit: bool) {
        for f in 0..6 {
            if skip >> f & 1 != 0 { continue; }
            let n: Arr<i32> = MeshWriter::st().DIR[f].clone();
            let q: Arr<i32> = Arr::<i32>::new(4);
            let la: i32 = if lay.is_null() { 0 } else { lay[if f == 2 { 0 } else if f == 3 { 2 } else { 1 }] };
            for k in 0..4 {
                let u: f64 = (if k == 1 || k == 2 { 1 } else { 0 }) as f64;
                let w: f64 = (if k > 1 { 1 } else { 0 }) as f64;
                MeshWriter::corner(f, u, w, &self.co);
                let px: f64 = x0 + (x1 - x0) * self.co[0];
                let py: f64 = y0 + (y1 - y0) * self.co[1];
                let pz: f64 = z0 + (z1 - z0) * self.co[2];
                let tu: f64 = if f < 2 { if f == 0 { 1. - pz } else { pz } } else if f == 5 { 1. - px } else { px };
                let tv: f64 = if f == 2 { pz } else if f == 3 { 1. - pz } else { 1. - py };
                if lit { self.light_at(x + px + n[0] as f64 * 0.3, y + py + n[1] as f64 * 0.3, z + pz + n[2] as f64 * 0.3); }
                q.set(k, self.V(x + px, y + py, z + pz, n[0] as f64, n[1] as f64, n[2] as f64, flag, col, em, la, 0x0f, self.ls.get(), self.lw.get(),
                    self.lc.get(), 1., tu, tv));
            }
            self.quad(q[0], q[1], q[2], q[3]);
        }
    }
    /// Takes the dark triangles out of the solid list.
    pub fn take_dark(&self) -> Ref<MeshData> {
        let mut lit: i32 = 0;
        let mut n: i32 = 0;
        let mut k: i32 = 0;
        let to: Arr<i32> = Arr::<i32>::new(self.v.n.get() / MeshWriter::VERT);
        let dv: Ref<Buf> = Buf::new(if self.shallow.get() { 0 } else { self.v.n.get() / 2 + MeshWriter::VERT * 3 });
        let di: Ref<Buf> = Buf::new(if self.shallow.get() { 0 } else { self.si.n.get() });
        {
            let mut t: i32 = 0;
            while t < self.si.n.get() {
                'c1: {
                    let a: i32 = self.si.a.peek()[t];
                    let b: i32 = self.si.a.peek()[t + 1];
                    let c: i32 = self.si.a.peek()[t + 2];
                    if (self.v.a.peek()[a * MeshWriter::VERT + 4] | self.v.a.peek()[b * MeshWriter::VERT + 4] | self.v.a.peek()[c * MeshWriter::VERT
                        + 4]) & 255 != 0 {
                        self.si.a.get().set(rt::num::inc(&mut lit), a);
                        self.si.a.get().set(rt::num::inc(&mut lit), b);
                        self.si.a.get().set(rt::num::inc(&mut lit), c);
                        break 'c1;
                    }
                    if self.shallow.get() { break 'c1; }
                    {
                        k = 0;
                        while k < 3 {
                            let q: i32 = self.si.a.peek()[t + k];
                            if to[q] == 0 {
                                to.set(q, { n += 1; n });
                                dv.need(MeshWriter::VERT);
                                self.v.a.get().copy_to(q * MeshWriter::VERT, &dv.a.get(), dv.n.get(), MeshWriter::VERT);
                                dv.n.add(MeshWriter::VERT);
                            }
                            di.a.get().set(di.n.inc(), to[q] - 1);
                            k += 1;
                        }
                    }
                }
                t += 3;
            }
        }
        self.si.n.set(lit);
        if n == 0 { return Ref::NULL; }
        let m: Ref<MeshData> = MeshData::new();
        m.dark.set(true);
        m.v.set(dv.out());
        m.nv.set(n);
        m.i.set(di.out());
        m.n_solid.set(di.n.get());
        m.g.set(m.l.put(Arr::<i32>::new(0)));
        MeshWriter::heights(&m);
        m.y1.add(1.);
        m
    }
    /// Drops vertices nobody uses any more.
    pub fn compact(&self) {
        let to: Arr<i32> = Arr::<i32>::new(self.v.n.get() / MeshWriter::VERT);
        for b in arr![self.si.clone(), self.ci.clone(), self.wi.clone()].iter() {
            {
                let mut t: i32 = 0;
                while t < b.n.get() {
                    to.set(b.a.peek()[t], 1);
                    t += 1;
                }
            }
        }
        let mut n: i32 = 0;
        for q in 0..to.len() {
            if to[q] != 0 {
                if n != q {
                    self.v.a.get().copy_to(q * MeshWriter::VERT, &self.v.a.get(), n * MeshWriter::VERT, MeshWriter::VERT);
                }
                to.set(q, rt::num::inc(&mut n));
            }
        }
        self.v.n.set(n * MeshWriter::VERT);
        for b in arr![self.si.clone(), self.ci.clone(), self.wi.clone()].iter() {
            {
                let mut t: i32 = 0;
                while t < b.n.get() {
                    b.a.peek().set(t, to[b.a.peek()[t]]);
                    t += 1;
                }
            }
        }
    }
    pub fn heights(m: &Ref<MeshData>) {
        let mut lo: i32 = 0xffff;
        let mut hi: i32 = 0;
        {
            let mut i: i32 = 0;
            while i < m.v.peek().len() {
                let y: i32 = (m.v.peek()[i] as u32 >> 16) as i32;
                lo = min(lo, y);
                hi = max(hi, y);
                i += MeshWriter::VERT;
            }
        }
        m.y0.set(lo as f32 / MeshWriter::YS as f32);
        m.y1.set(hi as f32 / MeshWriter::YS as f32);
    }
    pub fn finish(&self) -> Ref<MeshData> {
        let mut deep: Ref<MeshData> = Ref::NULL;
        if self.parts.get() {
            deep = self.take_dark();
            self.compact();
        }
        let m: Ref<MeshData> = MeshData::new();
        m.deep.set(deep.clone());
        m.v.set(self.v.out());
        m.nv.set(self.v.n.get() / MeshWriter::VERT);
        m.n_solid.set(self.si.n.get());
        m.n_cut.set(self.ci.n.get());
        m.n_water.set(self.wi.n.get());
        m.i.set(Arr::<i32>::new(self.si.n.get() + self.ci.n.get() + self.wi.n.get()));
        self.si.a.get().copy_to(0, &m.i.get(), 0, self.si.n.get());
        self.ci.a.get().copy_to(0, &m.i.get(), self.si.n.get(), self.ci.n.get());
        self.wi.a.get().copy_to(0, &m.i.get(), self.si.n.get() + self.ci.n.get(), self.wi.n.get());
        m.g.set(self.g.out());
        m.ng.set(self.g.n.get() / MeshWriter::TUFT);
        m.l.set(self.l.out());
        m.nl.set(self.l.n.get() / MeshWriter::CARD);
        MeshWriter::heights(&m);
        {
            let mut i: i32 = 0;
            while i < self.l.n.get() {
                m.y1.set(max(m.y1.get(), (self.l.a.peek()[i] as u32 >> 16) as i32 as f32 / MeshWriter::YS as f32 + 1.5));
                i += MeshWriter::CARD;
            }
        }
        m.y0.set(min(m.y0.get(), m.y1.get()));
        m.y1.add(1.);
        m
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Buf {
    pub a: Var<Arr<i32>>,
    pub n: Var<i32>,
}
impl rt::Obj for Buf {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 104, name: "engine.gfx.MeshWriter$Buf", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.a, to); }
}
#[allow(dead_code)]
impl Buf {
    pub fn new(c: i32) -> Ref<Buf> {
        let it = Ref::<Buf>::alloc(); it.construct(c); it
    }
    pub fn construct(&self, c: i32) { self.a.set(Arr::<i32>::new(c)); }
    pub fn need(&self, k: i32) {
        if self.n.get() + k > self.a.peek().len() { self.a.set(self.a.get().copy_of(max(self.a.peek().len() * 2, self.n.get() + k))); }
    }
    pub fn out(&self) -> Arr<i32> { self.a.get().copy_of(self.n.get()) }
}

