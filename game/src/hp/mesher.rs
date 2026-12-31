#[allow(unused_imports)]
use crate::prelude::*;

/// Turns voxels into geometry. Natural ground becomes blocks, or a smooth surface (surface nets over the density field) when Blocks.CUBIC is off. Building
/// blocks keep
/// crisp shapes, and plants, leaves, grass and crystals are added on top. Also flood-fills sky, warm and cool light. One instance per worker thread.
#[derive(Default)]
#[repr(C)]
pub struct Mesher {
    pub base: MeshWriter,
    pub gen_: Fin<Ref<Gen>>,
    pub N: Fin<Ref<Noise>>,
    pub R: Var<Arr<i16>>,
    pub RD: Var<Arr<i8>>,
    pub sky: Var<Arr<i8>>,
    pub warm: Var<Arr<i8>>,
    pub cool: Var<Arr<i8>>,
    pub ED: Var<Arr<f32>>,
    pub VI: Var<Arr<i32>>,
    /// Builds the mesh in Rust. The arrays are only there when Java does it.
    pub rust: Var<Ref<core::Builder>>,
    pub top: Fin<Arr<i32>>,
    pub low: Fin<Arr<i32>>,
    pub Q: Var<Arr<i32>>,
    pub tints: Var<Arr<Arr<i8>>>,
    /// Level of open water per column (0 = dry), its current and white water.
    pub LV: Fin<Arr<f32>>,
    pub FX: Fin<Arr<f32>>,
    pub FZ: Fin<Arr<f32>>,
    pub FO: Fin<Arr<f32>>,
    pub tr: Var<i32>,
    pub tg: Var<i32>,
    pub tb: Var<i32>,
    pub gq: Fin<Ref<mesh_writer::Buf>>,
    pub winter: Fin<Arr<i8>>,
    pub c_l: Var<f64>,
    pub c_x: Var<f64>,
    pub c_z: Var<f64>,
    pub c_o: Var<f64>,
    pub any_glass: Var<i32>,
    pub wet_glass: Var<i32>,
    // ------------------------------------------------------------ distant terrain
    pub lod_c: Var<Arr<Ref<gen_::Col>>>,
}
impl std::ops::Deref for Mesher { type Target = MeshWriter; #[inline] fn deref(&self) -> &MeshWriter { &self.base } }
impl rt::Obj for Mesher {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 317, name: "hp.Mesher", above: &[103] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::Obj::trace_(&self.base, to);
        rt::cycles::see(&self.gen_, to);
        rt::cycles::see(&self.N, to);
        rt::cycles::see(&self.R, to);
        rt::cycles::see(&self.RD, to);
        rt::cycles::see(&self.sky, to);
        rt::cycles::see(&self.warm, to);
        rt::cycles::see(&self.cool, to);
        rt::cycles::see(&self.ED, to);
        rt::cycles::see(&self.VI, to);
        rt::cycles::see(&self.rust, to);
        rt::cycles::see(&self.top, to);
        rt::cycles::see(&self.low, to);
        rt::cycles::see(&self.Q, to);
        rt::cycles::see(&self.tints, to);
        rt::cycles::see(&self.LV, to);
        rt::cycles::see(&self.FX, to);
        rt::cycles::see(&self.FZ, to);
        rt::cycles::see(&self.FO, to);
        rt::cycles::see(&self.gq, to);
        rt::cycles::see(&self.winter, to);
        rt::cycles::see(&self.lod_c, to);
    }
}
/// What all of `Mesher` share.
#[derive(Default)]
pub struct MesherStatics {
    pub EA: Fin<Arr<i32>>,
    pub EB: Fin<Arr<i32>>,
    // ------------------------------------------------------------ everything that is not smooth ground
    pub N6: Fin<Arr<i32>>,
    pub DX8: Fin<Arr<i32>>,
    pub DZ8: Fin<Arr<i32>>,
    pub BARK: Fin<Arr<i32>>,
    pub TRR: Fin<Arr<f64>>,
    /// Materials without an up or down: every block shows its texture turned another way.
    pub TURNS: Fin<Arr<bool>>,
    /// By texture layer, how natural blocks may differ: 2 turned, 1 mirrored, 0 not at all.
    pub RULES: Fin<Arr<i8>>,
    pub LT: Fin<Map<Str, Arr<f64>>>,
}
static MESHER_STATICS: rt::shared::Statics<MesherStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Mesher {
    pub const RS: i32 = 64;
    pub const P: i32 = 16;
    pub const RZ: i32 = Mesher::RS * Blocks::H;
    pub const W: i32 = Blocks::CS + 2;
    pub const C: i32 = Blocks::CS + 1;
    // region size, padding, z stride, density window, cells
    pub const TUFTS: i32 = 14;
    pub const WHITE: i32 = 0xffffff;
    #[inline]
    pub fn st() -> &'static MesherStatics { MESHER_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MesherStatics) {
        Fin::init(&st.EA, arr![0, 2, 4, 6, 0, 1, 4, 5, 0, 1, 2, 3]);
        Fin::init(&st.EB, arr![1, 3, 5, 7, 2, 3, 6, 7, 4, 5, 6, 7]);
        Fin::init(&st.N6, arr![Blocks::H, -Blocks::H, 1, -1, Mesher::RZ, -Mesher::RZ]);
        Fin::init(&st.DX8, arr![0, 1, -1, 0, 0, 1, 1, -1, -1]);
        Fin::init(&st.DZ8, arr![0, 0, 0, 1, -1, 1, -1, 1, -1]);
        Fin::init(&st.BARK, arr![Blocks::X_BARK_OAK, Blocks::X_BARK_BIRCH, Blocks::X_BARK_PINE, Blocks::X_BARK_PALM, Blocks::X_BARK_CHERRY, Blocks::X_BARK_OAK,
            Blocks::X_CACTUS]);
        Fin::init(&st.TRR, arr![0.34, 0.24, 0.3, 0.21, 0.32, 0.56, 0.36]);
        Fin::init(&st.TURNS, Arr::<bool>::new(256));
        {
            for l in arr![Blocks::X_DIRT, Blocks::X_STONE, Blocks::X_SAND, Blocks::X_SNOW, Blocks::X_CLAY, Blocks::X_SLATE, Blocks::X_MOSS, Blocks::X_ICE,
                Blocks::X_SKYSTONE, Blocks::X_ORE, Blocks::X_DEEPORE, Blocks::X_PATH, Blocks::X_CAP, Blocks::X_BEDROCK, Blocks::X_TURF_TOP, Blocks::X_LEAFB,
                Blocks::X_NEEDLEB, Blocks::X_BLOSSOMB].iter() { Mesher::st().TURNS.set(l, true); }
        }
        Fin::init(&st.RULES, Arr::<i8>::new(256));
        {
            for la in 0..256 {
                Mesher::st().RULES.set(la, (if Mesher::st().TURNS[la] { 2 } else if la == Blocks::X_LOGTOP || la >= Blocks::X_BARK_OAK
                    && la <= Blocks::X_BARK_ANCIENT || la >= Blocks::X_P_OAK && la <= Blocks::X_MARBLE || la == Blocks::X_THATCH || la == Blocks::X_PLASTER
                    || la == Blocks::X_WOOL || la == Blocks::X_ROOF || la == Blocks::X_COBBLE { 0 } else { 1 }) as i8);
            }
        }
        Fin::init(&st.LT, Map::of([(s!("oak"), arr![Blocks::L_OAK as f64, 2.6, 6.5]), (s!("autumn"), arr![Blocks::L_AUTUMN as f64, 2.6, 6.5]), (s!("joak"),
            arr![Blocks::L_JUNGLE as f64, 2.8, 8.]), (s!("birch"), arr![Blocks::L_BIRCH as f64, 1.9, 8.]), (s!("cherry"), arr![Blocks::L_CHERRY as f64, 3.,
            6.]), (s!("acacia"), arr![Blocks::L_ACACIA as f64, 3., 7.]), (s!("jungle"), arr![Blocks::L_JUNGLE as f64, 4., 16.]), (s!("pine"),
            arr![Blocks::L_PINE as f64, 2.2, 8.]), (s!("palm"), arr![Blocks::L_JUNGLE as f64, 2., 9.]), (s!("willow"), arr![Blocks::L_WILLOW as f64, 3.4, 7.]),
            (s!("giant"), arr![Blocks::L_ELDER as f64, 5.4, 25.])]));
    }
    #[inline]
    pub fn sup(&self) -> &MeshWriter { &self.base }
    pub fn new(g: &Ref<Gen>) -> Ref<Mesher> {
        let it = Ref::<Mesher>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Gen>) {
        self.base.construct();
        Fin::init(&self.top, Arr::<i32>::new(Mesher::RS * Mesher::RS));
        Fin::init(&self.low, Arr::<i32>::new(Mesher::RS * Mesher::RS));
        self.tints.set(Arr::<Arr<i8>>::new(9));
        Fin::init(&self.LV, Arr::<f32>::new(Mesher::RS * Mesher::RS));
        Fin::init(&self.FX, Arr::<f32>::new(Mesher::RS * Mesher::RS));
        Fin::init(&self.FZ, Arr::<f32>::new(Mesher::RS * Mesher::RS));
        Fin::init(&self.FO, Arr::<f32>::new(Mesher::RS * Mesher::RS));
        Fin::init(&self.gq, mesh_writer::Buf::new(1_i32 << 13));
        Fin::init(&self.winter, Arr::<i8>::new(Blocks::CS * Blocks::CS));
        self.lod_c.set(Arr::<Ref<gen_::Col>>::new(0));
        Fin::init(&self.gen_, g.clone());
        Fin::init(&self.N, g.N.clone());
        self.cap_layer.set(Blocks::X_LOGTOP);
    }
    pub fn room(&self) {
        if !self.R.peek().is_null() { return; }
        let n: i32 = Mesher::RS * Mesher::RS * Blocks::H;
        self.R.set(Arr::<i16>::new(n));
        self.RD.set(Arr::<i8>::new(n));
        self.sky.set(Arr::<i8>::new(n));
        self.warm.set(Arr::<i8>::new(n));
        self.cool.set(Arr::<i8>::new(n));
        self.ED.set(Arr::<f32>::new(Mesher::W * Mesher::W * Blocks::H));
        self.VI.set(Arr::<i32>::new(Mesher::C * Mesher::C * Blocks::H));
        self.Q.set(Arr::<i32>::new(1_i32 << 20));
    }
    // ------------------------------------------------------------ light
    pub fn push(&self, qt: i32) {
        if qt >= self.Q.peek().len() { self.Q.set(self.Q.get().copy_of(self.Q.peek().len() * 2)); }
    }
    pub fn spread(&self, A: &Arr<i8>, mut qt: i32) {
        let mut qh: i32 = 0;
        while qh < qt {
            let i: i32 = self.Q.get()[rt::num::inc(&mut qh)];
            let L: i32 = A[i] as i32 - 1;
            if L < 1 { continue; }
            let c: i32 = i >> Blocks::HB;
            let y: i32 = i & Blocks::H - 1;
            let x: i32 = c & 63;
            let z: i32 = c >> 6;
            if qt + 6 >= self.Q.peek().len() { self.Q.set(self.Q.get().copy_of(self.Q.peek().len() * 2)); }
            if y < Blocks::H - 1 && (A[i + 1] as i32) < L && !Blocks::st().LOP[self.R.peek()[i + 1] as i32 & 0xffff] {
                A.set(i + 1, L as i8);
                self.Q.get().set(rt::num::inc(&mut qt), i + 1);
            }
            if y > 0 && (A[i - 1] as i32) < L && !Blocks::st().LOP[self.R.peek()[i - 1] as i32 & 0xffff] {
                A.set(i - 1, L as i8);
                self.Q.get().set(rt::num::inc(&mut qt), i - 1);
            }
            if x > 0 && (A[i - Blocks::H] as i32) < L && !Blocks::st().LOP[self.R.peek()[i - Blocks::H] as i32 & 0xffff] {
                A.set(i - Blocks::H, L as i8);
                self.Q.get().set(rt::num::inc(&mut qt), i - Blocks::H);
            }
            if x < Mesher::RS - 1 && (A[i + Blocks::H] as i32) < L && !Blocks::st().LOP[self.R.peek()[i + Blocks::H] as i32 & 0xffff] {
                A.set(i + Blocks::H, L as i8);
                self.Q.get().set(rt::num::inc(&mut qt), i + Blocks::H);
            }
            if z > 0 && (A[i - Mesher::RZ] as i32) < L && !Blocks::st().LOP[self.R.peek()[i - Mesher::RZ] as i32 & 0xffff] {
                A.set(i - Mesher::RZ, L as i8);
                self.Q.get().set(rt::num::inc(&mut qt), i - Mesher::RZ);
            }
            if z < Mesher::RS - 1 && (A[i + Mesher::RZ] as i32) < L && !Blocks::st().LOP[self.R.peek()[i + Mesher::RZ] as i32 & 0xffff] {
                A.set(i + Mesher::RZ, L as i8);
                self.Q.get().set(rt::num::inc(&mut qt), i + Mesher::RZ);
            }
        }
    }
    pub fn light(&self) {
        self.sky.get().fill(0_i8);
        self.warm.get().fill(0_i8);
        self.cool.get().fill(0_i8);
        let mut em: Arr<i32> = Arr::<i32>::new(256);
        let mut en: i32 = 0;
        for c in 0..Mesher::RS * Mesher::RS {
            let b: i32 = c * Blocks::H;
            let mut y: i32 = Blocks::H - 1;
            while y >= 0 && self.R.peek()[b + y] as i32 == 0 { y -= 1; }
            self.top.set(c, y);
            self.sky.get().fill_range(b + y + 1, b + Blocks::H, 15_i8);
            let mut L: i32 = 15;
            while y >= 0 {
                let t: i32 = self.R.peek()[b + y] as i32 & 0xffff;
                if Blocks::st().LOP[t] { break; }
                L -= Blocks::st().ATT[t & 255] as i32;
                if L <= 0 { break; }
                self.sky.peek().set(b + y, L as i8);
                y -= 1;
            }
            self.low.set(c, y + 1);
            {
                let mut q: i32 = y;
                let lim: i32 = Blocks::SEA + 14;
                while q > lim {
                    while q > lim && Blocks::st().LOP[self.R.peek()[b + q] as i32 & 0xffff] { q -= 1; }
                    let e: i32 = q;
                    while q > lim - 40 && q > 0 && !Blocks::st().LOP[self.R.peek()[b + q] as i32 & 0xffff] { q -= 1; }
                    if e - q >= 26 {
                        for k in q + 1..=e {
                            if (self.sky.peek()[b + k] as i32) < 11 { self.sky.peek().set(b + k, 11); }
                        }
                    }
                }
            }
            // open air under a floating isle gets light from the sides
            for k in (0..=self.top[c]).rev() {
                let mut t: i32 = self.R.peek()[b + k] as i32 & 255;
                if t > 15 && (t == Blocks::LIB || t == Blocks::LIB_X || t == Blocks::LIB_Z) { t = Blocks::what(self.R.peek()[b + k] as i32); }
                if t > 15 && Blocks::st().EMW[t] as i32 | Blocks::st().EMC[t] as i32 != 0 {
                    if en == em.len() { em = em.copy_of(en * 2); }
                    em.set(rt::num::inc(&mut en), b + k);
                }
            }
        }
        let mut qt: i32 = 0;
        for z in 0..Mesher::RS {
            for x in 0..Mesher::RS {
                let c: i32 = x + z * Mesher::RS;
                let b: i32 = c * Blocks::H;
                let t: i32 = max(max(if x > 0 { self.top[c - 1] } else { 0 }, if x < Mesher::RS - 1 { self.top[c + 1] } else { 0 }),
                    max(if z > 0 { self.top[c - Mesher::RS] } else { 0 }, if z < Mesher::RS - 1 { self.top[c + Mesher::RS] } else { 0 }));
                for y in self.low[c]..=t {
                    let i: i32 = b + y;
                    let L: i32 = self.sky.peek()[i] as i32 - 1;
                    if L < 1 { continue; }
                    if x > 0 && (self.sky.peek()[i - Blocks::H] as i32) < L && !Blocks::st().LOP[self.R.peek()[i - Blocks::H] as i32 & 0xffff]
                        || x < Mesher::RS - 1 && (self.sky.peek()[i + Blocks::H] as i32) < L && !Blocks::st().LOP[self.R.peek()[i + Blocks::H] as i32 & 0xffff]
                        || z > 0 && (self.sky.peek()[i - Mesher::RZ] as i32) < L && !Blocks::st().LOP[self.R.peek()[i - Mesher::RZ] as i32 & 0xffff]
                            || z < Mesher::RS - 1 && (self.sky.peek()[i + Mesher::RZ] as i32) < L && !Blocks::st().LOP[self.R.peek()[i
                                + Mesher::RZ] as i32 & 0xffff] {
                        self.push(qt);
                        self.Q.get().set(rt::num::inc(&mut qt), i);
                    }
                }
            }
        }
        self.spread(self.sky.peek(), qt);
        qt = 0;
        for k in 0..en {
            let e: i32 = Blocks::st().EMW[Blocks::what(self.R.peek()[em[k]] as i32)] as i32;
            if e > 0 {
                self.warm.peek().set(em[k], e as i8);
                self.push(qt);
                self.Q.get().set(rt::num::inc(&mut qt), em[k]);
            }
        }
        if qt > 0 { self.spread(self.warm.peek(), qt); }
        qt = 0;
        for k in 0..en {
            let e: i32 = Blocks::st().EMC[Blocks::what(self.R.peek()[em[k]] as i32)] as i32;
            if e > 0 {
                self.cool.peek().set(em[k], e as i8);
                self.push(qt);
                self.Q.get().set(rt::num::inc(&mut qt), em[k]);
            }
        }
        if qt > 0 { self.spread(self.cool.peek(), qt); }
    }
    /// Averages light of the open voxels around a point (chunk-local block coordinates).
    pub fn light_at_own(&self, x: f64, y: f64, z: f64) {
        let mut s: i32 = 0;
        let mut w: i32 = 0;
        let mut c: i32 = 0;
        let mut n: i32 = 0;
        let x0: i32 = (x + Mesher::P as f64 - 0.5).floor() as i32;
        let y0: i32 = (y - 0.5).floor() as i32;
        let z0: i32 = (z + Mesher::P as f64 - 0.5).floor() as i32;
        for k in 0..8 {
            let yy: i32 = y0 + (k >> 1 & 1);
            if yy < 0 || yy >= Blocks::H { continue; }
            let i: i32 = yy + Blocks::H * (x0 + (k & 1) + Mesher::RS * (z0 + (k >> 2)));
            if !Blocks::st().LOP[self.R.peek()[i] as i32 & 0xffff] {
                s += self.sky.peek()[i] as i32;
                w += self.warm.peek()[i] as i32;
                c += self.cool.peek()[i] as i32;
                n += 1;
            }
        }
        if n > 0 {
            let q: f64 = 1. / (n * 15) as f64;
            self.ls.set(s as f64 * q);
            self.lw.set(w as f64 * q);
            self.lc.set(c as f64 * q);
        } else { self.ls.set(self.lw.put(self.lc.put(0.))); }
    }
    pub fn occ(&self, x: f64, y: f64, z: f64) -> i32 {
        let yy: i32 = max(0, min(Blocks::H - 1, y.floor() as i32));
        if Blocks::st().LOP[self.R.peek()[yy + Blocks::H * (x.floor() as i32 + Mesher::RS * z.floor() as i32)] as i32 & 0xffff] { 1 } else { 0 }
    }
    // ------------------------------------------------------------ smooth density helpers
    pub fn dn(&self, i: i32) -> f32 {
        let t: i32 = self.R.peek()[i] as i32 & 0xffff;
        let d: i32 = self.RD.peek()[i] as i32;
        if Blocks::st().KV[t] as i32 == Blocks::K_SMOOTH as i32 { return (if d < 1 { 1 } else { d }) as f32; }
        (if d < -127 { -127 } else if d > -1 { -1 } else { d }) as f32
    }
    pub fn dtri(&self, x: f64, y: f64, z: f64) -> f64 {
        let ix: i32 = x.floor() as i32;
        let iy: i32 = max(0, min(Blocks::H - 2, y.floor() as i32));
        let iz: i32 = z.floor() as i32;
        let i: i32 = iy + Blocks::H * (ix + Mesher::RS * iz);
        let fx: f64 = x - ix as f64;
        let fy: f64 = max(0., min(1., y - iy as f64));
        let fz: f64 = z - iz as f64;
        let a: f64 = self.dn(i) as f64 * (1. - fy) + self.dn(i + 1) as f64 * fy;
        let b: f64 = self.dn(i + Blocks::H) as f64 * (1. - fy) + self.dn(i + Blocks::H + 1) as f64 * fy;
        let c: f64 = self.dn(i + Mesher::RZ) as f64 * (1. - fy) + self.dn(i + Mesher::RZ + 1) as f64 * fy;
        let d: f64 = self.dn(i + Mesher::RZ + Blocks::H) as f64 * (1. - fy) + self.dn(i + Mesher::RZ + Blocks::H + 1) as f64 * fy;
        (a * (1. - fx) + b * fx) * (1. - fz) + (c * (1. - fx) + d * fx) * fz
    }
    /// Height of the smooth ground surface just under voxel y of a column.
    pub fn ground_y(&self, rb: i32, y: i32) -> f64 {
        if Blocks::st().CUBIC.get() { return y as f64; }
        let d1: f64 = self.dn(rb + y - 1) as f64;
        let d0: f64 = self.dn(rb + y) as f64;
        if d1 <= 0. || d0 > 0. { y as f64 } else { y as f64 - 0.5 + d1 / (d1 - d0) }
    }
    pub fn tint_at(&self, rx: i32, rz: i32) {
        let t: Arr<i8> = self.tints.peek()[(rx + 16 >> 5) + (rz + 16 >> 5) * 3].clone();
        let i: i32 = ((rx + 16 & 31) + (rz + 16 & 31) * Blocks::CS) * 3;
        self.tr.set(t[i] as i32 & 255);
        self.tg.set(t[i + 1] as i32 & 255);
        self.tb.set(t[i + 2] as i32 & 255);
    }
    // ------------------------------------------------------------ chunk mesh
    pub fn mesh(&self, ck: &Arr<Ref<Chunk>>) -> Ref<MeshData> { self.mesh_2(ck, true) }
    /// The mesh of ck[4]; the others are its neighbours. deep: with everything that lies in the dark, which only matters near the camera.
    pub fn mesh_2(&self, ck: &Arr<Ref<Chunk>>, deep: bool) -> Ref<MeshData> {
        if Core::st().on.get() {
            if self.rust.peek().is_null() { self.rust.set(core::Builder::new()); }
            let m: Ref<MeshData> = self.rust.peek().mesh(ck, &self.N, deep);
            if !m.is_null() { return m; }
            Log::info(&cat!("chunk ", ck[4].cx.get(), " ", ck[4].cz.get(), " is built with Java"));
        }
        self.room();
        let me: Ref<Chunk> = ck[4].clone();
        for j in 0..self.winter.len() { self.winter.set(j, (if me.bio[j] as i32 == 7 || me.bio[j] as i32 == 29 { 1 } else { 0 }) as i8); }
        self.begin(1024.);
        self.parts.set(true);
        self.any_glass.set(self.wet_glass.put(0));
        self.shallow.set(!deep);
        for k in 0..9 {
            let kx: i32 = k % 3;
            let kz: i32 = k / 3;
            let x0: i32 = if kx == 0 { 16 } else { 0 };
            let xn: i32 = if kx == 1 { 32 } else { 16 };
            let z0: i32 = if kz == 0 { 16 } else { 0 };
            let zn: i32 = if kz == 1 { 32 } else { 16 };
            let dx: i32 = if kx == 0 { 0 } else if kx == 1 { 16 } else { 48 };
            let dz: i32 = if kz == 0 { 0 } else if kz == 1 { 16 } else { 48 };
            self.tints.peek().set(k, ck[k].tint.clone());
            for z in 0..zn {
                for x in 0..xn {
                    let q: i32 = x0 + x + Blocks::CS * (z0 + z);
                    let d: i32 = dx + x + Mesher::RS * (dz + z);
                    let lv: f32 = self.LV.put(d, ck[k].surface(q));
                    let f: bool = lv > 0. && ck[k].level[q] as i32 > 0;
                    self.FX.set(d, if f { ck[k].flow_x[q] as f32 / 32. } else { 0. });
                    self.FZ.set(d, if f { ck[k].flow_z[q] as f32 / 32. } else { 0. });
                    self.FO.set(d, if f { (ck[k].foam[q] as i32 & 255) as f32 / 255. } else { 0. });
                }
            }
            for z in 0..zn {
                let s: i32 = Blocks::H * (x0 + Blocks::CS * (z0 + z));
                let d: i32 = Blocks::H * (dx + Mesher::RS * (dz + z));
                ck[k].t().copy_to(s, &self.R.get(), d, Blocks::H * xn);
                ck[k].d().copy_to(s, &self.RD.get(), d, Blocks::H * xn);
            }
        }
        self.light();
        let X0: i32 = me.cx.get() * Blocks::CS;
        let Z0: i32 = me.cz.get() * Blocks::CS;
        let mut y_max: i32 = 0;
        for z in Mesher::P - 1..=Mesher::P + Blocks::CS {
            for x in Mesher::P - 1..=Mesher::P + Blocks::CS { y_max = max(y_max, self.top[x + z * Mesher::RS]); }
        }
        y_max = min(y_max + 2, Blocks::H - 2);
        let lt: Arr<i16> = Arr::<i16>::new(Blocks::VOX);
        for z in 0..Blocks::CS {
            for x in 0..Blocks::CS {
                let r: i32 = Blocks::H * (Mesher::P + x + Mesher::RS * (Mesher::P + z));
                let o: i32 = Blocks::H * (x + Blocks::CS * z);
                let t: i32 = min(Blocks::H - 1, self.top[Mesher::P + x + Mesher::RS * (Mesher::P + z)] + 17);
                for y in 0..=t {
                    lt.set(o + y, if Blocks::st().LOP[self.R.peek()[r + y] as i32 & 0xffff] { 0 } else {
                        ((self.sky.peek()[r + y] as i32) << 12 | (self.warm.peek()[r + y] as i32) << 8 | (self.cool.peek()[r + y] as i32) << 4 | 15) as i16
                    });
                }
                for y in t + 1..Blocks::H {
                    lt.set(o + y, (0xf00f | (self.warm.peek()[r + y] as i32) << 8 | (self.cool.peek()[r + y] as i32) << 4) as i16);
                }
            }
        }
        if Blocks::st().CUBIC.get() {
            self.gq.n.set(0);
            self.objects(X0, Z0, y_max);
            self.grass(&me);
        } else {
            self.ground(y_max);
            self.grass(&me);
            self.objects(X0, Z0, y_max);
        }
        {
            let mut i: i32 = 0;
            while i < me.falls.peek().len() {
                self.fall(me.falls.peek(), i, X0, Z0);
                i += Chunk::FALL;
            }
        }
        if self.shallow.get() { self.plugs(); }
        let rn: Ref<noise::Rng> = noise::Rng::new(me.cx.get() * 73856093 ^ me.cz.get() * 19349663);
        let a: Arr<i32> = self.l.a.get();
        // shuffled so distant chunks can draw any prefix
        for i in (1..=self.l.n.get() / 5 - 1).rev() {
            let j: i32 = rn.set_next(i + 1);
            let p: i32 = i * 5;
            let q: i32 = j * 5;
            for k in 0..5 {
                let t: i32 = a[p + k];
                a.set(p + k, a[q + k]);
                a.set(q + k, t);
            }
        }
        let out: Ref<MeshData> = self.finish();
        out.light.set(lt.clone());
        out.glass.set(self.any_glass.get());
        out.wet_glass.set(self.wet_glass.get());
        out
    }
    pub fn ground(&self, y_max: i32) {
        for z in 0..Mesher::W {
            for x in 0..Mesher::W {
                let s: i32 = Blocks::H * (Mesher::P - 1 + x + Mesher::RS * (Mesher::P - 1 + z));
                let d: i32 = Blocks::H * (x + Mesher::W * z);
                for y in 0..=y_max + 1 {
                    let t: i32 = self.R.peek()[s + y] as i32 & 0xffff;
                    let q: i32 = self.RD.peek()[s + y] as i32;
                    self.ED.peek().set(d + y, (if Blocks::st().KV[t] as i32 == Blocks::K_SMOOTH as i32 { if q < 1 { 1 } else { q } } else if Blocks::st().FOP[t] { 2 } else if q > -1 { -1 } else { q }) as f32);
                }
            }
        }
        self.VI.get().fill(-1);
        let vc: Arr<f32> = Arr::<f32>::new(8);
        let off: Arr<i32> = arr![0, Blocks::H, Mesher::W * Blocks::H, Mesher::W * Blocks::H + Blocks::H, 1, Blocks::H + 1, Mesher::W * Blocks::H + 1,
            Mesher::W * Blocks::H + Blocks::H + 1];
        let ro: Arr<i32> = arr![0, Blocks::H, Mesher::RZ, Mesher::RZ + Blocks::H, 1, Blocks::H + 1, Mesher::RZ + 1, Mesher::RZ + Blocks::H + 1];
        for cz in 0..Mesher::C {
            for cx in 0..Mesher::C {
                let a: i32 = Blocks::H * (cx + Mesher::W * cz);
                let rb: i32 = Blocks::H * (Mesher::P - 1 + cx + Mesher::RS * (Mesher::P - 1 + cz));
                let mut m0: i32 = (if self.ED.peek()[a] > 0. { 1 } else { 0 }) | (if self.ED.peek()[a
                    + Blocks::H] > 0. { 2 } else { 0 }) | (if self.ED.peek()[a + Mesher::W * Blocks::H] > 0. { 4 } else { 0 }) | (if self.ED.peek()[a
                    + Mesher::W * Blocks::H + Blocks::H] > 0. { 8 } else { 0 });
                for y in 0..y_max {
                    let y1: i32 = a + y + 1;
                    let m1: i32 = (if self.ED.peek()[y1] > 0. { 1 } else { 0 }) | (if self.ED.peek()[y1
                        + Blocks::H] > 0. { 2 } else { 0 }) | (if self.ED.peek()[y1 + Mesher::W * Blocks::H] > 0. { 4 } else { 0 }) | (if self.ED.peek()[y1
                        + Mesher::W * Blocks::H + Blocks::H] > 0. { 8 } else { 0 });
                    let m: i32 = m0 | m1 << 4;
                    m0 = m1;
                    if m == 0 || m == 255 { continue; }
                    let mut hard: bool = false;
                    let mut cube: bool = false;
                    let mut n_s: i32 = 0;
                    for k in 0..8 {
                        let q: f32 = self.ED.peek()[a + y + off[k]];
                        vc.set(k, q);
                        if q == -128. { hard = true; }
                        if q > 0. {
                            if Blocks::st().KV[self.R.peek()[rb + y + ro[k]] as i32 & 0xffff] as i32 == Blocks::K_SMOOTH as i32 { n_s += 1; } else { cube = true; }
                        }
                    }
                    if n_s == 0 { continue; }
                    let mut px: f64 = 0.;
                    let mut py: f64 = 0.;
                    let mut pz: f64 = 0.;
                    let mut n: i32 = 0;
                    for e in 0..12 {
                        let i: i32 = Mesher::st().EA[e];
                        let j: i32 = Mesher::st().EB[e];
                        let p: f32 = vc[i];
                        let q: f32 = vc[j];
                        if (p > 0.) == (q > 0.) { continue; }
                        let t: f64 = (p / (p - q)) as f64;
                        let x: f64 = (i & 1) as f64 + (if e < 4 { t } else { 0. });
                        let z: f64 = (i >> 1 & 1) as f64 + (if e > 3 && e < 8 { t } else { 0. });
                        let yy: f64 = (i >> 2) as f64 + (if e > 7 { t } else { 0. });
                        px += x;
                        py += yy;
                        pz += z;
                        n += 1;
                    }
                    px /= n as f64;
                    py /= n as f64;
                    pz /= n as f64;
                    if hard {
                        px = px * 0.25 + 0.375;
                        py = py * 0.25 + 0.375;
                        pz = pz * 0.25 + 0.375;
                    }
                    // dug-out areas follow the voxel grid so tunnels are a full block wide
                    // The dual-grid corner next to a full block must meet the actual voxel edge,
                    // even where a path and a carved-out doorway share that corner.
                    if cube {
                        px = { pz = 0.5; pz };
                        py = 0.5;
                    }
                    let gx: f64 = (Mesher::P - 1 + cx) as f64 + px;
                    let gy: f64 = y as f64 + py;
                    let gz: f64 = (Mesher::P - 1 + cz) as f64 + pz;
                    let h: f64 = 0.85;
                    let mut nx: f64 = self.dtri(gx - h, gy, gz) - self.dtri(gx + h, gy, gz);
                    let mut ny: f64 = self.dtri(gx, gy - h, gz) - self.dtri(gx, gy + h, gz);
                    let mut nz: f64 = self.dtri(gx, gy, gz - h) - self.dtri(gx, gy, gz + h);
                    let L: f64 = (nx * nx + ny * ny + nz * nz).sqrt();
                    if L < 1e-3 {
                        nx = { nz = 0.; nz };
                        ny = 1.;
                    } else {
                        nx /= L;
                        ny /= L;
                        nz /= L;
                    }
                    let mut r: f64 = 0.;
                    let mut gg: f64 = 0.;
                    let mut b: f64 = 0.;
                    let mut w0: f64 = 0.;
                    let mut w1: f64 = 0.;
                    let mut w2: f64 = 0.;
                    let mut w3: f64 = 0.;
                    let mut em: f64 = 0.;
                    let mut sw: f64 = 0.;
                    let mut s: i32 = 0;
                    let mut wa: i32 = 0;
                    let mut co: i32 = 0;
                    let mut na: i32 = 0;
                    for k in 0..8 {
                        let i: i32 = rb + y + ro[k];
                        let mut t: i32 = self.R.peek()[i] as i32 & 0xffff;
                        if t == Blocks::MOWN { t = Blocks::GRASS; }
                        if Blocks::st().KV[t] as i32 == Blocks::K_SMOOTH as i32 {
                            let M: Arr<i32> = Blocks::st().MAT[t].clone();
                            let S: Arr<f32> = Blocks::st().SURF[t].clone();
                            let w: f64 = if (t == Blocks::GRASS || t == Blocks::SNOW) && ny > 0.1 { 3.5 } else { 1. };
                            if t == Blocks::GRASS {
                                self.tint_at(Mesher::P - 1 + cx + (k & 1), Mesher::P - 1 + cz + (k >> 1 & 1));
                                r += self.tr.get() as f64 * w;
                                gg += self.tg.get() as f64 * w;
                                b += self.tb.get() as f64 * w;
                            } else {
                                r += M[0] as f64 * w;
                                gg += M[1] as f64 * w;
                                b += M[2] as f64 * w;
                            }
                            w0 += S[0] as f64 * w;
                            w1 += S[1] as f64 * w;
                            w2 += S[2] as f64 * w;
                            w3 += S[3] as f64 * w;
                            em += Blocks::st().GLOW[t] as f64 * w;
                            sw += w;
                        }
                        if !Blocks::st().LOP[t] {
                            s += self.sky.peek()[i] as i32;
                            wa += self.warm.peek()[i] as i32;
                            co += self.cool.peek()[i] as i32;
                            na += 1;
                        }
                    }
                    let q: f64 = if na > 0 { 1. / (na * 15) as f64 } else { 0. };
                    let bx: f64 = gx + 0.5;
                    let by: f64 = gy + 0.5;
                    let bz: f64 = gz + 0.5;
                    let mut ao: f64 = 1. - 0.2 * self.occ(bx + nx * 1.4, by + ny * 1.4, bz + nz * 1.4) as f64 - 0.1 * self.occ(bx + nx * 2.6, by + ny * 2.6, bz
                        + nz * 2.6) as f64;
                    ao -= 0.11 * (self.occ(bx + nx + 1.2, by + ny + 0.2, bz + nz) + self.occ(bx + nx - 1.2, by + ny + 0.2, bz + nz) + self.occ(bx + nx, by + ny
                        + 0.2, bz + nz + 1.2) + self.occ(bx + nx, by + ny + 0.2, bz + nz - 1.2)) as f64;
                    em /= sw;
                    self.VI.get().set(y + Blocks::H * (cx + Mesher::C * cz), self.V(cx as f64 - 0.5 + px, y as f64 + 0.5 + py, cz as f64 - 0.5 + pz, nx, ny,
                        nz, if em > 0.05 { MeshWriter::F_CRYSTAL } else { MeshWriter::F_GROUND }, MeshWriter::rgb(r / sw, gg / sw, b / sw), em, 0,
                        MeshWriter::u8(w0 / sw) | MeshWriter::u8(w1 / sw) << 8 | MeshWriter::u8(w2 / sw) << 16 | MeshWriter::u8(w3 / sw) << 24, s as f64 * q,
                        wa as f64 * q, co as f64 * q, max(ao, 0.3), 0., 0.));
                }
            }
        }
        self.gq.n.set(0);
        for z in 0..Blocks::CS {
            for x in 0..Blocks::CS {
                let e: i32 = Blocks::H * (x + 1 + Mesher::W * (z + 1));
                let rb: i32 = Blocks::H * (Mesher::P + x + Mesher::RS * (Mesher::P + z));
                let q: i32 = Blocks::H * (x + 1 + Mesher::C * (z + 1));
                for y in 1..y_max {
                    let s: bool = self.ED.peek()[e + y] > 0.;
                    let sy: bool = self.ED.peek()[e + y + 1] > 0.;
                    let sx: bool = self.ED.peek()[e + Blocks::H + y] > 0.;
                    let sz: bool = self.ED.peek()[e + Mesher::W * Blocks::H + y] > 0.;
                    if s != sy && Blocks::st().KV[self.R.peek()[if s { rb + y } else { rb + y + 1 }] as i32 & 0xffff] as i32 == Blocks::K_SMOOTH as i32 {
                        let a: i32 = self.VI.peek()[q + y - Blocks::H - Mesher::C * Blocks::H];
                        let b: i32 = self.VI.peek()[q + y - Blocks::H];
                        let c: i32 = self.VI.peek()[q + y];
                        let d: i32 = self.VI.peek()[q + y - Mesher::C * Blocks::H];
                        self.face(a, b, c, d, !s);
                        if s && self.R.peek()[rb + y] as i32 == Blocks::GRASS && self.R.peek()[rb + y + 1] as i32 & 255 != Props::RUG
                            && Blocks::st().KV[self.R.peek()[rb + y + 1] as i32 & 0xffff] as i32 != Blocks::K_FLUID as i32
                            && !Blocks::st().FOP[self.R.peek()[rb + y + 1] as i32 & 0xffff] && a | b | c | d >= 0 {
                            self.gq.need(4);
                            self.gq.a.get().set(self.gq.n.inc(), a);
                            self.gq.a.get().set(self.gq.n.inc(), b);
                            self.gq.a.get().set(self.gq.n.inc(), c);
                            self.gq.a.get().set(self.gq.n.inc(), d);
                        }
                    }
                    if s != sx && Blocks::st().KV[self.R.peek()[if s { rb + y } else { rb + Blocks::H
                        + y }] as i32 & 0xffff] as i32 == Blocks::K_SMOOTH as i32 {
                        self.face(self.VI.peek()[q + y - 1 - Mesher::C * Blocks::H], self.VI.peek()[q + y - Mesher::C * Blocks::H], self.VI.peek()[q + y],
                            self.VI.peek()[q + y - 1], !s);
                    }
                    if s != sz && Blocks::st().KV[self.R.peek()[if s { rb + y } else { rb + Mesher::RZ
                        + y }] as i32 & 0xffff] as i32 == Blocks::K_SMOOTH as i32 {
                        self.face(self.VI.peek()[q + y - 1 - Blocks::H], self.VI.peek()[q + y - 1], self.VI.peek()[q + y], self.VI.peek()[q + y - Blocks::H],
                            !s);
                    }
                }
            }
        }
    }
    pub fn face(&self, a: i32, b: i32, c: i32, d: i32, flip: bool) {
        if a | b | c | d < 0 { return; }
        let f: Arr<f32> = self.vf.get();
        let A: i32 = a * 6;
        let B: i32 = b * 6;
        let Cc: i32 = c * 6;
        let D: i32 = d * 6;
        let d1: f32 = Mesher::sq(f[A] - f[Cc]) + Mesher::sq(f[A + 1] - f[Cc + 1]) + Mesher::sq(f[A + 2] - f[Cc + 2]);
        let d2: f32 = Mesher::sq(f[B] - f[D]) + Mesher::sq(f[B + 1] - f[D + 1]) + Mesher::sq(f[B + 2] - f[D + 2]);
        if d1 <= d2 {
            if flip {
                self.tri(a, c, b);
                self.tri(a, d, c);
            } else {
                self.tri(a, b, c);
                self.tri(a, c, d);
            }
        } else if flip {
            self.tri(a, d, b);
            self.tri(b, d, c);
        } else {
            self.tri(a, b, d);
            self.tri(b, c, d);
        }
    }
    pub fn sq(x: f32) -> f32 { x * x }
    pub fn mixc(a: i32, b: i32, c: i32, d: i32, sh: i32, wa: f64, wb: f64, wc: f64, wd: f64) -> i32 {
        (((a as u32 >> sh) as i32 & 255) as f64 * wa + ((b as u32 >> sh) as i32 & 255) as f64 * wb + ((c as u32 >> sh) as i32 & 255) as f64 * wc
            + ((d as u32 >> sh) as i32 & 255) as f64 * wd) as i32
    }
    /// Grass tufts are written in passes, so any prefix of the list covers the chunk evenly.
    pub fn grass(&self, me: &Ref<Chunk>) {
        let rn: Ref<noise::Rng> = noise::Rng::new(me.cx.get() * 73856093 ^ me.cz.get() * 19349663 ^ 77);
        self.g.need(self.gq.n.get() * Mesher::TUFTS);
        let V_: Arr<i32> = self.v.a.get();
        let G: Arr<i32> = self.gq.a.get();
        for k in 0..Mesher::TUFTS {
            {
                let mut q: i32 = 0;
                while q < self.gq.n.get() {
                    'c1: {
                        let u: f64 = rn.next();
                        let w: f64 = rn.next();
                        let wa: f64 = (1. - u) * (1. - w);
                        let wb: f64 = (1. - u) * w;
                        let wc: f64 = u * w;
                        let wd: f64 = u * (1. - w);
                        let a: i32 = G[q];
                        let b: i32 = G[q + 1];
                        let c: i32 = G[q + 2];
                        let d: i32 = G[q + 3];
                        let A: i32 = a * 7;
                        let B: i32 = b * 7;
                        let Cc: i32 = c * 7;
                        let D: i32 = d * 7;
                        let rnd: i32 = rn.set_next(256);
                        if !Blocks::st().CUBIC.get() && Mesher::mixc(V_[A + 3], V_[B + 3], V_[Cc + 3], V_[D + 3], 0, wa, wb, wc, wd) < 150 { break 'c1; }
                        let fa: i32 = a * 6;
                        let fb: i32 = b * 6;
                        let fc: i32 = c * 6;
                        let fd: i32 = d * 6;
                        let ny: f64 = self.vf.peek()[fa + 4] as f64 * wa + self.vf.peek()[fb + 4] as f64 * wb + self.vf.peek()[fc + 4] as f64 * wc
                            + self.vf.peek()[fd + 4] as f64 * wd;
                        if ny < 0.5 { break 'c1; }
                        let x: f64 = self.vf.peek()[fa] as f64 * wa + self.vf.peek()[fb] as f64 * wb + self.vf.peek()[fc] as f64 * wc
                            + self.vf.peek()[fd] as f64 * wd;
                        let y: f64 = self.vf.peek()[fa + 1] as f64 * wa + self.vf.peek()[fb + 1] as f64 * wb + self.vf.peek()[fc + 1] as f64 * wc
                            + self.vf.peek()[fd + 1] as f64 * wd;
                        let z: f64 = self.vf.peek()[fa + 2] as f64 * wa + self.vf.peek()[fb + 2] as f64 * wb + self.vf.peek()[fc + 2] as f64 * wc
                            + self.vf.peek()[fd + 2] as f64 * wd;
                        let o: i32 = self.g.n.get();
                        self.g.a.get().set(o, self.pxy(x, y));
                        self.g.a.get().set(o + 1, self.pz(z) | MeshWriter::s8(self.vf.peek()[fa + 3] as f64 * wa + self.vf.peek()[fb + 3] as f64 * wb
                            + self.vf.peek()[fc + 3] as f64 * wc + self.vf.peek()[fd + 3] as f64 * wd) << 16 | MeshWriter::s8(self.vf.peek()[fa
                            + 5] as f64 * wa + self.vf.peek()[fb + 5] as f64 * wb + self.vf.peek()[fc + 5] as f64 * wc + self.vf.peek()[fd
                            + 5] as f64 * wd) << 24);
                        let ca: i32 = V_[A + 2];
                        let cb: i32 = V_[B + 2];
                        let cc: i32 = V_[Cc + 2];
                        let cd: i32 = V_[D + 2];
                        let la: i32 = V_[A + 4];
                        let lb: i32 = V_[B + 4];
                        let l2: i32 = V_[Cc + 4];
                        let ld: i32 = V_[D + 4];
                        self.g.a.get().set(o + 2, Mesher::mixc(ca, cb, cc, cd, 0, wa, wb, wc, wd) | Mesher::mixc(ca, cb, cc, cd, 8, wa, wb, wc,
                            wd) << 8 | Mesher::mixc(ca, cb, cc, cd, 16, wa, wb, wc, wd) << 16 | rnd << 24);
                        self.g.a.get().set(o + 3, Mesher::mixc(la, lb, l2, ld, 0, wa, wb, wc, wd) | Mesher::mixc(la, lb, l2, ld, 8, wa, wb, wc,
                            wd) << 8 | Mesher::mixc(la, lb, l2, ld, 16, wa, wb, wc, wd) << 16 | Mesher::mixc(la, lb, l2, ld, 24, wa, wb, wc, wd) << 24);
                        self.g.n.add(4);
                    }
                    q += 4;
                }
            }
        }
    }
    // Check once per leafy column, including planted trees and mountainous snow.
    pub fn frost_at(&self, x: i32, z: i32, i: i32, y: i32) -> bool {
        let q: i32 = x + Blocks::CS * z;
        if self.winter[q] as i32 == 0 {
            self.winter.set(q, -1);
            {
                let mut k: i32 = 1;
                while k <= min(y, 36) {
                    let id: i32 = self.R.peek()[i - k] as i32 & 0xffff;
                    if id == Blocks::SNOW {
                        self.winter.set(q, 1);
                        break;
                    }
                    if Blocks::st().KV[id] as i32 == Blocks::K_SMOOTH as i32 { break; }
                    k += 1;
                }
            }
        }
        self.winter[q] as i32 > 0
    }
    pub fn snowy(color: i32, amount: f64) -> i32 { MeshWriter::mix(color, MeshWriter::rgb(235., 246., 255.), amount) }
    pub fn leaf_color(&self, id: i32, x: i32, z: i32, y: i32) -> i32 {
        let c: i32 = Blocks::st().LEAFC[id];
        let mut r: f64 = (c >> 16 & 255) as f64;
        let mut gg: f64 = (c >> 8 & 255) as f64;
        let mut b: f64 = (c & 255) as f64;
        let t: f64 = self.N.n2(x as f64 * 0.055 + 3., z as f64 * 0.055);
        if id == Blocks::L_AUTUMN {
            let k: f64 = Noise::clamp(t * 0.9 + 0.5, 0., 1.);
            r = 238. - 20. * k;
            gg = 178. - 104. * k;
            b = 50. - 12. * k;
        } else if id == Blocks::L_CHERRY {
            let k: f64 = Noise::clamp(t * 0.8 + 0.5, 0., 1.);
            r = 255. - 10. * k;
            gg = 204. - 62. * k;
            b = 222. - 36. * k;
        } else if id == Blocks::L_ANCIENT {
            let k: f64 = Noise::clamp(t + 0.5 + (y & 7) as f64 * 0.03, 0., 1.);
            r = 40. + 60. * k;
            gg = 178. + 30. * k;
            b = 170. - 70. * k;
        } else {
            r += t * 26.;
            gg += t * 10.;
        }
        let m: f64 = 0.92 + self.N.hash(x, z, y) * 0.16;
        MeshWriter::rgb(r * m, gg * m, b * m)
    }
    pub fn objects(&self, X0: i32, Z0: i32, y_max: i32) {
        let has_w: Arr<i8> = Arr::<i8>::new(Blocks::H);
        for z in Mesher::P - 3..=Mesher::P + Blocks::CS + 2 {
            for x in Mesher::P - 3..=Mesher::P + Blocks::CS + 2 {
                let b: i32 = Blocks::H * (x + Mesher::RS * z);
                let t: i32 = min(self.top[x + z * Mesher::RS], Blocks::H - 2);
                for y in 0..=t {
                    let q: i32 = self.R.peek()[b + y] as i32;
                    if q == Blocks::LAVA || q == Blocks::WATER && !self.open(x + z * Mesher::RS, y) {
                        if self.R.peek()[b + y + 1] as i32 != q { has_w.set(y, (has_w[y] as i32 | (if q == Blocks::WATER { 1 } else { 2 })) as i8); }
                    }
                }
            }
        }
        for z in 0..Blocks::CS {
            for x in 0..Blocks::CS {
                self.surface(x, z);
                let rx: i32 = Mesher::P + x;
                let rz: i32 = Mesher::P + z;
                let rb: i32 = Blocks::H * (rx + Mesher::RS * rz);
                let wx: i32 = X0 + x;
                let wz: i32 = Z0 + z;
                let yt: i32 = min(self.top[rx + rz * Mesher::RS] + 1, Blocks::H - 2);
                for y in 1..=yt {
                    let i: i32 = rb + y;
                    let vx: i32 = self.R.peek()[i] as i32 & 0xffff;
                    let id: i32 = vx & 255;
                    let k: i32 = Blocks::st().KV[vx] as i32;
                    if has_w[y] as i32 != 0 && (k == Blocks::K_FLUID as i32 || k == Blocks::K_SMOOTH as i32) { self.fluid(x, y, z, i, vx, k, has_w[y] as i32); }
                    if id == Blocks::WATER && self.LV[rx + rz * Mesher::RS] == 0. { self.falls(x, y, z, i); }
                    if k == Blocks::K_AIR as i32 || k == Blocks::K_FLUID as i32 { continue; }
                    match k {
                        1 /* K_SMOOTH */ => {
                            if Blocks::st().CUBIC.get() { self.natural(x, y, z, i, id, wx, wz); }
                            if !Blocks::st().CRYSTAL[id].is_null() { self.crystals(x, y, z, i, id, wx, wz); }
                        }
                        3 /* K_TRUNK */ => {
                            if Blocks::st().CUBIC.get() { self.full_cube(x, y, z, i, id, &Blocks::st().FACE[id], Mesher::WHITE, 0., Mesher::seed(wx, y,
                                wz)); } else { self.trunk(x, y, z, i, rb, id); }
                        }
                        4 /* K_LEAF */ => {
                            if Blocks::st().CUBIC.get() { self.foliage(x, y, z, i, id, wx, wz); } else { self.leaves(x, y, z, i, id, wx, wz); }
                        }
                        5 /* K_PLANT */ => { self.plant(x, y, z, i, rb, id, wx, wz, rx, rz); }
                        7 /* K_FIX */ => { self.fixture(x, y, z, i, rb, vx, id); }
                        6 /* K_CUBE */ => { self.cube(x, y, z, i, vx, id); }
                        _ => {}
                    }
                }
            }
        }
    }
    pub fn fluid(&self, x: i32, y: i32, z: i32, i: i32, vx: i32, k: i32, has: i32) {
        for f in 1..=2 {
            if has & f == 0 { continue; }
            let fid: i32 = if f == 1 { Blocks::WATER } else { Blocks::LAVA };
            let mut e: bool = vx == fid && self.R.peek()[i + 1] as i32 != fid && !(f == 1 && self.open(i >> Blocks::HB, y));
            if !e && k == Blocks::K_SMOOTH as i32 && !Blocks::st().CUBIC.get() {
                {
                    let mut q: i32 = 0;
                    while q < 49 && !e {
                        let j: i32 = i + (q % 7 - 3) * Blocks::H + (q / 7 - 3) * Mesher::RZ;
                        if self.R.peek()[j] as i32 == fid && self.R.peek()[j + 1] as i32 != fid && !Blocks::st().LOP[self.R.peek()[j + 1] as i32 & 0xffff]
                            && !(f == 1 && self.open(j >> Blocks::HB, y)) { e = true; }
                        q += 1;
                    }
                }
            }
            if !e { continue; }
            let yy: f64 = y as f64 + (if f == 1 { 0.88 } else { 0.8 });
            let p: Arr<i32> = Arr::<i32>::new(4);
            for c in 0..4 {
                let cx: i32 = x + (if c == 1 || c == 2 { 1 } else { 0 });
                let cz: i32 = z + (if c < 2 { 1 } else { 0 });
                if f == 1 {
                    self.light_at(cx as f64, y as f64 + 1.5, cz as f64);
                    p.set(c, self.V(cx as f64, yy, cz as f64, 0., 1., 0., MeshWriter::F_WATER, 0xffffff, 0., 0, 0, self.ls.get(), self.lw.get(), self.lc.get(),
                        1., 0., 0.));
                } else {
                    p.set(c, self.V(cx as f64, yy, cz as f64, 0., 1., 0., MeshWriter::F_LAVA, MeshWriter::rgb(255., 120., 30.), 1., 0, 0, 0., 1., 0., 1., 0.,
                        0.));
                }
            }
            let o: Ref<mesh_writer::Buf> = self.cur.get();
            if f == 1 { self.cur.set(self.wi.clone()); }
            self.quad(p[0], p[1], p[2], p[3]);
            self.cur.set(o.clone());
        }
    }
    /// Whether voxel y holds the surface of the natural water in a column, or falling water above it.
    pub fn open(&self, c: i32, y: i32) -> bool { self.LV[c] > 0. && (self.LV[c] as f64).ceil() as i32 - 1 <= y }
    pub fn wet(&self, c: i32) -> bool {
        self.LV[c] > 0. && self.R.peek()[c * Blocks::H + (self.LV[c] as f64).ceil() as i32 - 1] as i32 & 255 == Blocks::WATER
    }
    /// Water level, current and foam at a block corner, blended from the columns around it that belong to the same water.
    pub fn corner_water(&self, cx: i32, cz: i32, ref_: f64) {
        for r in 1_i32..5 {
            let mut w: f64 = 0.;
            self.c_l.set(self.c_x.put(self.c_z.put(self.c_o.put(0.))));
            for z in cz - r..cz + r {
                for x in cx - r..cx + r {
                    let c: i32 = x + z * Mesher::RS;
                    if self.LV[c] <= 0. || (self.LV[c] as f64 - ref_).abs() > 0.95 { continue; }
                    let q: f64 = 1. / (0.3 + (x as f64 + 0.5 - cx as f64) * (x as f64 + 0.5 - cx as f64) + (z as f64 + 0.5 - cz as f64) * (z as f64
                        + 0.5 - cz as f64));
                    w += q;
                    self.c_l.add(self.LV[c] as f64 * q);
                    self.c_x.add(self.FX[c] as f64 * q);
                    self.c_z.add(self.FZ[c] as f64 * q);
                    self.c_o.add(self.FO[c] as f64 * q);
                }
            }
            if w > 0. {
                self.c_l.div(w);
                self.c_x.div(w);
                self.c_z.div(w);
                self.c_o.div(w);
                return;
            }
        }
        self.c_l.set(ref_);
        self.c_x.set(self.c_z.put(self.c_o.put(0.)));
    }
    /// Open water of one column: a gently sloping piece that also reaches a little way under the banks.
    pub fn surface(&self, x: i32, z: i32) {
        let rx: i32 = Mesher::P + x;
        let rz: i32 = Mesher::P + z;
        let c: i32 = rx + rz * Mesher::RS;
        let b: i32 = c * Blocks::H;
        let mut ref_: f64 = 0.;
        if self.wet(c) { ref_ = self.LV[c] as f64; } else if Blocks::st().CUBIC.get() { return; } else {
            let mut best: i32 = 99;
            for dz in -3..=3 {
                for dx in -3..=3 {
                    let d: i32 = dx * dx + dz * dz;
                    if d >= best || !self.wet(c + dx + dz * Mesher::RS) { continue; }
                    let lv: f32 = self.LV[c + dx + dz * Mesher::RS];
                    let y: i32 = (lv as f64).ceil() as i32 - 1;
                    if Blocks::st().KV[self.R.peek()[b + y] as i32 & 0xffff] as i32 != Blocks::K_SMOOTH as i32 && (Blocks::st().KV[self.R.peek()[b
                        + y - 1] as i32 & 0xffff] as i32 != Blocks::K_SMOOTH as i32 || self.ground_y(b, y) < lv as f64 - 0.15) { continue; }
                    best = d;
                    ref_ = self.LV[c + dx + dz * Mesher::RS] as f64;
                }
            }
            if ref_ == 0. { return; }
        }
        let h: Arr<f64> = Arr::<f64>::new(4);
        let p: Arr<i32> = Arr::<i32>::new(4);
        let u: Arr<f64> = Arr::<f64>::new(12);
        for k in 0..4 {
            self.corner_water(rx + (if k == 1 || k == 2 { 1 } else { 0 }), rz + (if k < 2 { 1 } else { 0 }), ref_);
            h.set(k, self.c_l.get());
            u.set(k * 3, self.c_x.get());
            u.set(k * 3 + 1, self.c_z.get());
            u.set(k * 3 + 2, self.c_o.get());
        }
        let nx: f64 = (h[0] + h[3] - h[1] - h[2]) / 2.;
        let nz: f64 = (h[2] + h[3] - h[0] - h[1]) / 2.;
        for k in 0..4 {
            let cx: i32 = x + (if k == 1 || k == 2 { 1 } else { 0 });
            let cz: i32 = z + (if k < 2 { 1 } else { 0 });
            self.light_at(cx as f64, h[k] + 1.1, cz as f64);
            p.set(k, self.V(cx as f64, h[k], cz as f64, nx, 1., nz, MeshWriter::F_WATER, 0xffffff, u[k * 3 + 2], 0, 0, self.ls.get(), self.lw.get(),
                self.lc.get(), 1., 1. + u[k * 3] * 0.2, 1. + u[k * 3 + 1] * 0.2));
        }
        let o: Ref<mesh_writer::Buf> = self.cur.get();
        self.cur.set(self.wi.clone());
        self.quad(p[0], p[1], p[2], p[3]);
        self.cur.set(o.clone());
    }
    /// A waterfall: two curved sheets that leave the lip, bend over and drop into the pool. Each chunk draws the strips inside it.
    pub fn fall(&self, f: &Arr<f32>, o: i32, X0: i32, Z0: i32) {
        let lx: f64 = (f[o] - X0 as f32) as f64;
        let lz: f64 = (f[o + 1] - Z0 as f32) as f64;
        let dx: f64 = f[o + 2] as f64;
        let dz: f64 = f[o + 3] as f64;
        let w: f64 = f[o + 4] as f64 + 0.35;
        let up: f64 = f[o + 5] as f64;
        let lo: f64 = f[o + 6] as f64;
        let H0: f64 = up - lo;
        let t_e: f64 = (2. * (H0 + 0.4) / 9.8).sqrt();
        let v0: f64 = min(2.3, (1.45 + H0 * 0.012) / t_e);
        let n: i32 = max(3, (w * 2. / 0.7).ceil() as i32);
        let m: i32 = 5 + (H0 / 1.4).ceil() as i32;
        let keep: Ref<mesh_writer::Buf> = self.cur.get();
        self.cur.set(self.wi.clone());
        for lay in 0..2 {
            for i in 0..n {
                let sm: f64 = ((i as f64 + 0.5) / n as f64 * 2. - 1.) * w;
                let mx: f64 = lx - dz * sm;
                let mz: f64 = lz + dx * sm;
                if mx < 0. || mz < 0. || mx >= Blocks::CS as f64 || mz >= Blocks::CS as f64 { continue; }
                let cy: i32 = (up - 0.8) as i32;
                let c: i32 = (mx + dx * 0.75) as i32 + Mesher::P + ((mz + dz * 0.75) as i32 + Mesher::P) * Mesher::RS;
                if H0 > 2. && f[o + 7] == 0. && self.R.peek()[c * Blocks::H + cy] as i32 & 255 != Blocks::WATER && Blocks::st().KV[self.R.peek()[c * Blocks::H
                    + cy] as i32 & 0xffff] as i32 != Blocks::K_SMOOTH as i32 { continue; }
                let a: Arr<i32> = Arr::<i32>::new(2 * (m + 1));
                for e in 0..2 {
                    let s01: f64 = (i + e) as f64 / n as f64;
                    let s: f64 = (s01 * 2. - 1.) * w;
                    let edge: f64 = min(1., min(s01, 1. - s01) * n as f64 * 0.8);
                    let bow: f64 = (self.N.n2(f[o] as f64 + s * 0.7, (f[o + 1] + (lay * 9) as f32) as f64) * 0.28 - (1. - edge) * 0.25) * (if lay == 0 { 1. } else { 1.3 }) + lay as f64 * 0.16;
                    for k in 0..=m {
                        let back: f64 = if k == 0 { -1.1 } else if k == 1 { -0.3 } else { 0. };
                        let t: f64 = if k < 2 { 0. } else { t_e * (k as f64 - 1.) / (m - 1) as f64 };
                        let out: f64 = back + v0 * t + bow * min(1., t * 2.2);
                        let y: f64 = up + 0.03 - (if k == 0 { 0.04 } else { 0. }) - 4.9 * t * t;
                        let X: f64 = lx - dz * s + dx * out;
                        let Z: f64 = lz + dx * s + dz * out;
                        let len: f64 = if k < 2 { 1. + back } else { 1. + up - y };
                        self.light_at(X + dx * 0.7, max(y, lo + 0.6) + 0.3, Z + dz * 0.7);
                        let ny: f64 = 1. / (1. + 3. * t);
                        a.set(e * (m + 1) + k, self.V(X, y, Z, dx * (1. - ny), ny + 0.05, dz * (1. - ny), MeshWriter::F_FALL, 0xffffff,
                            (if k == 0 { 0 } else { 1 }) as f64 * (if lay == 0 { 1. } else { 0.75 }) * (0.25 + 0.75 * edge), 0, 255, self.ls.get(),
                            self.lw.get(), self.lc.get(), 1., (s + 16.) / 16. + lay as f64 * 0.37, len / 40.));
                    }
                }
                for k in 0..m { self.quad(a[k], a[k + 1], a[m + 2 + k], a[m + 1 + k]); }
            }
        }
        self.cur.set(keep.clone());
    }
    pub fn falls(&self, x: i32, y: i32, z: i32, i: i32) {
        let hh: f64 = if self.R.peek()[i + 1] as i32 == Blocks::WATER { 1. } else { 0.88 };
        let mut lit: bool = false;
        for f in 0..6 {
            if f == 2 || f == 3 { continue; }
            let n: i32 = Blocks::st().KV[self.R.peek()[i + Mesher::st().N6[f]] as i32 & 0xffff] as i32;
            if n != Blocks::K_AIR as i32 && n != Blocks::K_PLANT as i32 { continue; }
            if !lit {
                self.light_at(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5);
                lit = true;
            }
            let q: Arr<i32> = Arr::<i32>::new(4);
            for k in 0..4 {
                MeshWriter::corner(f, (if k == 1 || k == 2 { 1 } else { 0 }) as f64, (if k > 1 { 1 } else { 0 }) as f64, &self.co);
                q.set(k, self.V(x as f64 + self.co[0], y as f64 + self.co[1] * hh, z as f64 + self.co[2], MeshWriter::st().DIR[f][0] as f64, 0.,
                    MeshWriter::st().DIR[f][2] as f64, MeshWriter::F_FALL, 0xffffff, 0., 0, 0, self.ls.get(), self.lw.get(), self.lc.get(), 1., 0., 0.));
            }
            let o: Ref<mesh_writer::Buf> = self.cur.get();
            self.cur.set(self.wi.clone());
            self.quad(q[0], q[1], q[2], q[3]);
            self.cur.set(o.clone());
        }
    }
    pub fn crystals(&self, x: i32, y: i32, z: i32, i: i32, id: i32, wx: i32, wz: i32) {
        let c: Arr<f32> = Blocks::st().CRYSTAL[id].clone();
        let mut done: i32 = 0;
        {
            let mut q: i32 = 0;
            while q < 6 && done < 2 {
                'c2: {
                    let j: i32 = i + Mesher::st().N6[q];
                    if self.R.peek()[j] as i32 != 0 { break 'c2; }
                    done += 1;
                    let nx: i32 = MeshWriter::st().DIR[q][0];
                    let ny: i32 = MeshWriter::st().DIR[q][1];
                    let nz: i32 = MeshWriter::st().DIR[q][2];
                    let d1: f64 = self.dn(i) as f64;
                    let d0: f64 = self.dn(j) as f64;
                    let t: f64 = if Blocks::st().CUBIC.get() { 0.5 } else { Noise::clamp(d1 / (d1 - d0), 0.1, 0.9) };
                    self.light_at(x as f64 + 0.5 + nx as f64, y as f64 + 0.5 + ny as f64, z as f64 + 0.5 + nz as f64);
                    let n: i32 = 3 + (self.N.hash(wx, y, wz) * 3.) as i32;
                    for s in 0..n {
                        let r1: f64 = self.N.hash(wx + s * 31, y, wz + q) - 0.5;
                        let r2: f64 = self.N.hash(wx, y + s * 17, wz + q) - 0.5;
                        let r3: f64 = self.N.hash(wx, y, wz + s * 13 + q);
                        let ax: f64 = nx as f64 + r2 * 0.9;
                        let ay: f64 = ny as f64 + r3 * 0.5 - 0.1;
                        let az: f64 = nz as f64 + r1 * 0.9;
                        let L: f64 = (ax * ax + ay * ay + az * az).sqrt();
                        self.shard(x as f64 + 0.5 + nx as f64 * (t - 0.12) + (if nx != 0 { 0. } else { r1 * 0.75 }), y as f64 + 0.5 + ny as f64 * (t - 0.12)
                            + (if ny != 0 { 0. } else { (if nx != 0 { r1 } else { r2 }) * 0.75 }), z as f64 + 0.5 + nz as f64 * (t - 0.12)
                            + (if nz != 0 { 0. } else { r2 * 0.75 }), ax / L, ay / L, az / L, (if id == Blocks::COAL { 0.24 } else { 0.3 }) + r3 * 0.3, 0.08
                            + r3 * 0.07, &c, c[3] as f64);
                    }
                }
                q += 1;
            }
        }
    }
    pub fn trunk(&self, x: i32, y: i32, z: i32, i: i32, rb: i32, id: i32) {
        let r: f64 = Mesher::st().TRR[id - Blocks::T_OAK];
        let la: i32 = Mesher::st().BARK[id - Blocks::T_OAK];
        let W_: i32 = 0xffffff;
        let below: i32 = Blocks::st().KV[self.R.peek()[i - 1] as i32 & 0xffff] as i32;
        self.light_at(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5);
        for q in 0..6 {
            let j: i32 = i + Mesher::st().N6[q];
            if !Blocks::st().LOP[self.R.peek()[j] as i32 & 0xffff] {
                self.ls.set(max(self.ls.get(), self.sky.peek()[j] as f64 / 15.));
                self.lw.set(max(self.lw.get(), self.warm.peek()[j] as f64 / 15.));
                self.lc.set(max(self.lc.get(), self.cool.peek()[j] as f64 / 15.));
            }
        }
        let mut cont: bool = Blocks::st().KV[self.R.peek()[i + 1] as i32 & 0xffff] as i32 == Blocks::K_TRUNK as i32;
        {
            let mut q: i32 = 1;
            while q < 9 && !cont {
                if Blocks::st().KV[self.R.peek()[i + 1 + Mesher::st().DX8[q] * Blocks::H
                    + Mesher::st().DZ8[q] * Mesher::RZ] as i32 & 0xffff] as i32 == Blocks::K_TRUNK as i32 { cont = true; }
                q += 1;
            }
        }
        let r1: f64 = if id == Blocks::CACTUS { r } else if cont { r * 0.93 } else { r * 0.45 };
        let cx: f64 = x as f64 + 0.5;
        let cz: f64 = z as f64 + 0.5;
        if below == Blocks::K_TRUNK as i32 {
            self.frustum(cx, y as f64, cz, cx, (y + 1) as f64, cz, r, r1, 9, la, W_, MeshWriter::F_BARK, 0., 1., 0., !cont);
        } else if below == Blocks::K_SMOOTH as i32 || below == Blocks::K_CUBE as i32 {
            let gy: f64 = if below == Blocks::K_SMOOTH as i32 { self.ground_y(rb, y) - 0.35 } else { y as f64 };
            let m: f64 = max(gy + 0.5, y as f64 + 0.55);
            self.frustum(cx, gy, cz, cx, m, cz, if id == Blocks::CACTUS { r } else { r * 1.75 }, r * 1.02, 9, la, W_, MeshWriter::F_BARK, 0., 1., 0.5, false);
            self.frustum(cx, m, cz, cx, max(gy + 0.9, (y + 1) as f64), cz, r * 1.02, r1, 9, la, W_, MeshWriter::F_BARK, 0., 0.5, 0., !cont);
        } else {
            let mut px: i32 = 0;
            let mut pz: i32 = 0;
            let mut f: bool = false;
            {
                let mut q: i32 = 0;
                while q < 9 && !f {
                    if Blocks::st().KV[self.R.peek()[i - 1 + Mesher::st().DX8[q] * Blocks::H
                        + Mesher::st().DZ8[q] * Mesher::RZ] as i32 & 0xffff] as i32 == Blocks::K_TRUNK as i32 {
                        px = Mesher::st().DX8[q];
                        pz = Mesher::st().DZ8[q];
                        f = true;
                    }
                    q += 1;
                }
            }
            if f {
                self.frustum(cx + px as f64, y as f64, cz + pz as f64, cx, (y + 1) as f64, cz, r * 0.8, r1 * 0.75, 7, la, W_, MeshWriter::F_BARK, 0., 1., 0.,
                    !cont);
            } else {
                {
                    let mut q: i32 = 1;
                    while q < 5 && !f {
                        if Blocks::st().KV[self.R.peek()[i + Mesher::st().DX8[q] * Blocks::H
                            + Mesher::st().DZ8[q] * Mesher::RZ] as i32 & 0xffff] as i32 == Blocks::K_TRUNK as i32 {
                            px = Mesher::st().DX8[q];
                            pz = Mesher::st().DZ8[q];
                            f = true;
                        }
                        q += 1;
                    }
                }
                if id == Blocks::CACTUS || !f {
                    self.frustum(cx + px as f64, y as f64 + 0.45, cz + pz as f64, cx, y as f64 + 0.55, cz, r * 0.9, r * 0.9, 8, la, W_, MeshWriter::F_BARK, 0.,
                        1., 0., false);
                    self.frustum(cx, y as f64 + 0.35, cz, cx, (y + 1) as f64, cz, r * 0.9, r1 * 0.9, 8, la, W_, MeshWriter::F_BARK, 0., 1., 0., !cont);
                } else {
                    self.frustum(cx + px as f64, y as f64 + 0.4, cz + pz as f64, cx, y as f64 + 0.6, cz, r * 0.75, r * 0.62, 7, la, W_, MeshWriter::F_BARK, 0.,
                        1., 0., !cont);
                }
            }
        }
    }
    pub fn leaves(&self, x: i32, y: i32, z: i32, i: i32, id: i32, wx: i32, wz: i32) {
        let mut ex: i32 = 0;
        for q in 0..6 {
            let kk: i32 = Blocks::st().KV[self.R.peek()[i + Mesher::st().N6[q]] as i32 & 0xffff] as i32;
            if kk != Blocks::K_LEAF as i32 && kk != Blocks::K_SMOOTH as i32 { ex += 1; }
        }
        if ex == 0 { return; }
        let mut nx: f64 = 0.;
        let mut ny: f64 = 0.;
        let mut nz: f64 = 0.;
        let mut cnt: i32 = 0;
        for dz in -2..=2 {
            for dx in -2..=2 {
                for dy in -2..=2 {
                    let j: i32 = i + dy + dx * Blocks::H + dz * Mesher::RZ;
                    if y + dy > 0 && y + dy < Blocks::H && Blocks::st().KV[self.R.peek()[j] as i32 & 0xffff] as i32 == Blocks::K_LEAF as i32 {
                        nx -= dx as f64;
                        ny -= dy as f64;
                        nz -= dz as f64;
                        cnt += 1;
                    }
                }
            }
        }
        ny += 4.;
        let mut L: f64 = (nx * nx + ny * ny + nz * nz).sqrt();
        if L < 1e-3 {
            ny = 1.;
            L = 1.;
        }
        nx /= L;
        ny /= L;
        nz /= L;
        let pine: bool = id == Blocks::L_PINE;
        let mut col: i32 = self.leaf_color(id, wx, wz, y);
        let la: i32 = if pine { Blocks::X_NEEDLE } else if id == Blocks::L_CHERRY { Blocks::X_BLOSSOM } else { Blocks::X_LEAF };
        if self.frost_at(x, z, i, y) {
            col = Mesher::snowy(col, Noise::clamp(0.57 + 0.41 * ny + 0.12 * (self.N.hash(wx, wz, y) - 0.5), 0.16, 0.99));
        }
        self.light_at(x as f64 + 0.5 + nx * 0.8, y as f64 + 0.5 + ny * 0.8, z as f64 + 0.5 + nz * 0.8);
        let ao: f64 = Noise::clamp(1.12 - cnt as f64 / 125., 0.5, 1.) * (if ny < -0.2 { 0.8 } else { 1. });
        for s in 0..3 {
            let r1: f64 = self.N.hash(wx + s * 57, y, wz);
            let r2: f64 = self.N.hash(wx, y + s * 31, wz + 7);
            let r3: f64 = self.N.hash(wx + 3, y, wz + s * 91);
            self.leaf(x as f64 + 0.5 + (r1 - 0.5) * 0.9 + nx * 0.15, y as f64 + 0.5 + (r2 - 0.5) * 0.9, z as f64 + 0.5 + (r3 - 0.5) * 0.9 + nz * 0.15, nx
                + (r1 - 0.5) * 0.5, ny + (r2 - 0.5) * 0.5, nz + (r3 - 0.5) * 0.5, r1, col, la, (if pine { 1.6 } else { 1.5 }) + r2 * 0.5, self.ls.get(),
                self.lw.get(), self.lc.get(), ao);
        }
    }
    pub fn plant(&self, x: i32, y: i32, z: i32, i: i32, rb: i32, id: i32, wx: i32, wz: i32, rx: i32, rz: i32) {
        let r: f64 = self.N.hash(wx, wz, 77);
        let r2: f64 = self.N.hash(wx, wz, 78);
        let ox: f64 = x as f64 + 0.5 + (r - 0.5) * 0.4;
        let oz: f64 = z as f64 + 0.5 + (r2 - 0.5) * 0.4;
        let gy: f64 = self.ground_y(rb, y) - 0.06;
        let rot: f64 = r * 3.;
        self.light_at(x as f64 + 0.5, y as f64 + 0.7, z as f64 + 0.5);
        match id {
            Blocks::TALLGRASS => {
                self.tint_at(rx, rz);
                self.cross(ox, gy, oz, 1.1, 0.95 + r2 * 0.5, Blocks::X_TALLGRASS, 3, 1., MeshWriter::rgb(self.tr.get() as f64, self.tg.get() as f64,
                    self.tb.get() as f64), rot);
            }
            Blocks::FERN => {
                self.tint_at(rx, rz);
                self.cross(ox, gy, oz, 1.35, 0.85 + r2 * 0.3, Blocks::X_FERN, 3, 0.6, if self.ls.get() < 0.3 { MeshWriter::rgb(80., 190., 170.) } else {
                    MeshWriter::rgb(self.tr.get() as f64 * 0.8, self.tg.get() as f64 * 0.95, self.tb.get() as f64 * 0.8)
                }, rot);
            }
            Blocks::HEATHER => { self.cross(ox, gy, oz, 1., 0.72 + r2 * 0.24, Blocks::X_HEATHER, 3, 0.8, Mesher::WHITE, rot); }
            Blocks::FL_RED | Blocks::FL_YELLOW | Blocks::FL_BLUE | Blocks::FL_WHITE => {
                self.cross(ox, gy, oz, 0.98, 0.80 + r2 * 0.22, Blocks::X_FL_RED + id - Blocks::FL_RED, 2, 0.8, Mesher::WHITE, rot);
                self.cross((x + 1) as f64 - (ox - x as f64), gy, (z + 1) as f64 - (oz - z as f64), 0.86, 0.56 + r * 0.24, Blocks::X_FL_RED
                    + id - Blocks::FL_RED, 1, 0.8, Mesher::WHITE, rot + 0.8);
            }
            Blocks::MOONBLOOM => { self.cross(ox, gy, oz, 0.95, 1.05 + r2 * 0.2, Blocks::X_MOONBLOOM, 3, 0.7, Mesher::WHITE, rot); }
            Blocks::REED => { self.cross(ox, gy - 0.2, oz, 1., 2.1 + r2 * 0.5, Blocks::X_REED, 3, 0.9, Mesher::WHITE, rot); }
            Blocks::DEADBUSH => { self.cross(ox, gy, oz, 1.1, 1., Blocks::X_DEADBUSH, 2, 0.2, Mesher::WHITE, rot); }
            Blocks::SAPLING => {
                self.cross(x as f64 + 0.5, gy, z as f64 + 0.5, 0.9, 0.95, Blocks::X_SAPLING, 2, 0.6, Mesher::WHITE, rot);
            }
            Blocks::LILY => {
                // A raised blossom over the pad; a shallow tent gives it a profile from shore.
                let out: Ref<mesh_writer::Buf> = self.cur.get();
                self.cur.set(self.ci.clone());
                let tip: i32 = self.V(x as f64 + 0.5, y as f64 + 0.025, z as f64 + 0.5, 0., 1., 0., MeshWriter::F_CUT, Mesher::WHITE, 0., Blocks::X_LILY, 0,
                    self.ls.get(), self.lw.get(), self.lc.get(), 1., 0.5, 0.5);
                let p: Arr<i32> = Arr::<i32>::new(4);
                for c in 0..4 {
                    let a: f64 = rot + c as f64 * PI / 2.;
                    p.set(c, self.V(x as f64 + 0.5 + a.cos() * 0.55, y as f64 - 0.1, z as f64 + 0.5 + a.sin() * 0.55, 0.32 * a.cos(), 1., 0.32 * a.sin(),
                        MeshWriter::F_CUT, Mesher::WHITE, 0., Blocks::X_LILY, 0, self.ls.get(), self.lw.get(), self.lc.get(), 0.82, (if c == 1
                        || c == 2 { 1 } else { 0 }) as f64, (if c > 1 { 1 } else { 0 }) as f64));
                }
                for c in 0..4 { self.tri(tip, p[(c + 1) % 4], p[c]); }
                self.cur.set(out.clone());
            }
            Blocks::MUSHROOM => {
                for s in 0..3 {
                    let a: f64 = rot + s as f64 * 2.2;
                    let d: f64 = if s > 0 { 0.24 } else { 0. };
                    let h: f64 = if s > 0 { 0.22 } else { 0.38 };
                    let q: f64 = if s > 0 { 0.13 } else { 0.21 };
                    let px: f64 = ox + a.cos() * d;
                    let pz: f64 = oz + a.sin() * d;
                    self.frustum(px, gy, pz, px, gy + h, pz, q * 0.38, q * 0.3, 6, 0, MeshWriter::rgb(240., 226., 200.), MeshWriter::F_PLAIN, 0., 0., 0.,
                        false);
                    self.dome(px, gy + h * 0.85, pz, q, q * 0.85, MeshWriter::rgb(216., 92., 58.), MeshWriter::rgb(240., 180., 130.), 0.);
                }
            }
            Blocks::GLOWCAP => {
                for s in 0..4 {
                    let a: f64 = rot + s as f64 * 1.9;
                    let d: f64 = if s > 0 { 0.3 } else { 0. };
                    let h: f64 = if s > 0 { 0.2 + r2 * 0.15 } else { 0.5 };
                    let q: f64 = if s > 0 { 0.13 } else { 0.22 };
                    let px: f64 = ox + a.cos() * d;
                    let pz: f64 = oz + a.sin() * d;
                    self.frustum(px, gy, pz, px, gy + h, pz, q * 0.3, q * 0.22, 6, 0, MeshWriter::rgb(190., 240., 235.), MeshWriter::F_PLAIN, 0.25, 0., 0.,
                        false);
                    self.dome(px, gy + h * 0.85, pz, q, q * 0.9, MeshWriter::rgb(70., 225., 230.), MeshWriter::rgb(170., 255., 240.), 0.7);
                }
            }
            Blocks::BIGGLOW => {
                let h: f64 = 2.6 + r2 * 1.6;
                let bx: f64 = x as f64 + 0.5 + (r - 0.5) * 0.8;
                let bz: f64 = z as f64 + 0.5 + (r2 - 0.5) * 0.8;
                let vi: bool = r > 0.6;
                self.frustum(x as f64 + 0.5, gy - 0.2, z as f64 + 0.5, bx, gy + h * 0.55, bz, 0.34, 0.2, 9, 0, MeshWriter::rgb(170., 226., 226.),
                    MeshWriter::F_PLAIN, 0.16, 0., 0., false);
                self.frustum(bx, gy + h * 0.55, bz, bx, gy + h, bz, 0.2, 0.24, 9, 0, MeshWriter::rgb(180., 240., 236.), MeshWriter::F_PLAIN, 0.25, 0., 0.,
                    false);
                self.dome(bx, gy + h - 0.15, bz, 1.5 + r2 * 0.5, 1.05, if vi { MeshWriter::rgb(176., 104., 255.) } else { MeshWriter::rgb(46., 196., 226.) },
                    if vi { MeshWriter::rgb(236., 178., 255.) } else { MeshWriter::rgb(150., 255., 236.) }, 0.62);
            }
            Blocks::GLOWFRUIT => {
                self.frustum(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5, x as f64 + 0.5, y as f64 + 1.4, z as f64 + 0.5, 0.03, 0.03, 5, 0,
                    MeshWriter::rgb(96., 120., 70.), MeshWriter::F_PLAIN, 0., 0., 0., false);
                self.shard(x as f64 + 0.5, y as f64 + 0.75, z as f64 + 0.5, 0., -1., 0., 0.62, 0.24, &arr![255., 196., 84.], 0.9);
            }
            Blocks::STALAG | Blocks::STALAC => {
                let up: bool = id == Blocks::STALAG;
                let M: Arr<i32> = Blocks::st().MAT[if y < 30 { Blocks::SLATE } else { Blocks::STONE }].clone();
                let c: i32 = MeshWriter::rgb(M[0] as f64, M[1] as f64, M[2] as f64);
                let d1: f64 = self.dn(i + 1) as f64;
                let d0: f64 = self.dn(i) as f64;
                let ty: f64 = if !Blocks::st().CUBIC.get() && d1 > 0. && d0 < 0. { y as f64 + 1.5 - d1 / (d1 - d0) } else { (y + 1) as f64 };
                for s in 0..3 {
                    let a: f64 = rot + (s * 2) as f64;
                    let d: f64 = if s > 0 { 0.26 } else { 0. };
                    let h: f64 = if s > 0 { 0.4 + r2 * 0.3 } else { 0.9 + r * 0.8 };
                    let q: f64 = if s > 0 { 0.16 } else { 0.26 };
                    let px: f64 = ox + a.cos() * d;
                    let pz: f64 = oz + a.sin() * d;
                    if up {
                        self.frustum(px, gy - 0.2, pz, px, gy + h, pz, q, 0.02, 7, 0, c, MeshWriter::F_PLAIN, 0., 0., 0., false);
                    } else {
                        self.frustum(px, ty - h, pz, px, ty + 0.25, pz, 0.02, q, 7, 0, c, MeshWriter::F_PLAIN, 0., 0., 0., false);
                    }
                }
            }
            Blocks::BERRY => {
                for s in 0..9 {
                    let a: f64 = s as f64 * 2.4 + r * 6.;
                    let d: f64 = if s < 3 { 0.1 } else { 0.32 };
                    let yy: f64 = gy + 0.25 + (s % 3) as f64 * 0.2;
                    let nx: f64 = a.cos();
                    let nz: f64 = a.sin();
                    self.leaf(ox + nx * d, yy, oz + nz * d, nx * 0.7, 0.6, nz * 0.7, self.N.hash(wx + s, wz, 3), MeshWriter::rgb(78., 140., 60.),
                        Blocks::X_LEAF, 0.75, self.ls.get(), self.lw.get(), self.lc.get(), 0.9);
                    if s < 7 {
                        self.shard(ox + nx * 0.42, yy + 0.05, oz + nz * 0.42, nx * 0.8, 0.6, nz * 0.8, 0.13, 0.075, &arr![226., 52., 66.], 0.04);
                    }
                }
            }
            Blocks::PALMTOP => { self.palm(x, y, z, wx, wz, rot); }
            Props::WHEAT => {
                for s in 0..14 {
                    let a: f64 = self.N.hash(wx + s, wz, 31);
                    let b: f64 = self.N.hash(wx, wz + s, 32);
                    let px: f64 = x as f64 + 0.06 + a * 0.88;
                    let pz: f64 = z as f64 + 0.06 + b * 0.88;
                    let h: f64 = 0.74 + self.N.hash(wx + s, wz + s, 33) * 0.26;
                    let l: f64 = (a - 0.5) * 0.16;
                    let k: f64 = (b - 0.5) * 0.16;
                    self.frustum(px, gy, pz, px + l, gy + h, pz + k, 0.011, 0.008, 3, 0, MeshWriter::rgb(206., 170., 76.), MeshWriter::F_PLAIN, 0., 0., 0.,
                        false);
                    self.shard(px + l, gy + h - 0.04, pz + k, l, 1., k, 0.25, 0.034, &arr![240., 196., 92.], 0.02);
                }
            }
            Props::CABBAGE => {
                self.dome(ox, gy, oz, 0.20, 0.20, MeshWriter::rgb(160., 206., 108.), MeshWriter::rgb(96., 152., 74.), 0.);
                for s in 0..6 {
                    let a: f64 = rot + s as f64 * 1.047;
                    self.leaf(ox + a.cos() * 0.20, gy + 0.11, oz + a.sin() * 0.20, a.cos() * 0.6, 0.8, a.sin() * 0.6, r, MeshWriter::rgb(118., 176., 84.),
                        Blocks::X_LEAF, 0.62, self.ls.get(), self.lw.get(), self.lc.get(), 0.95);
                }
            }
            Props::PUMPKIN => {
                for s in 0..8 {
                    let a: f64 = rot + s as f64 * 0.7854;
                    self.dome(ox + a.cos() * 0.10, gy, oz + a.sin() * 0.10, 0.155, 0.33, MeshWriter::rgb(240., 146., 44.), MeshWriter::rgb(186., 88., 26.), 0.);
                }
                self.frustum(ox, gy + 0.29, oz, ox + 0.05, gy + 0.44, oz + 0.02, 0.035, 0.022, 6, 0, MeshWriter::rgb(96., 128., 62.), MeshWriter::F_PLAIN, 0.,
                    0., 0., true);
                for s in 0..3 {
                    let a: f64 = rot + 1. + s as f64 * 2.1;
                    self.leaf(ox + a.cos() * 0.36, gy + 0.09, oz + a.sin() * 0.36, 0., 1., 0., r2, MeshWriter::rgb(92., 142., 64.), Blocks::X_LEAF, 0.7,
                        self.ls.get(), self.lw.get(), self.lc.get(), 0.95);
                }
            }
            Props::CARROT => {
                for s in 0..3 {
                    let a: f64 = rot + s as f64 * 2.1;
                    let px: f64 = ox + a.cos() * 0.22;
                    let pz: f64 = oz + a.sin() * 0.22;
                    self.dome(px, gy, pz, 0.05, 0.055, MeshWriter::rgb(240., 130., 40.), MeshWriter::rgb(206., 96., 30.), 0.);
                    self.cross(px, gy + 0.04, pz, 0.34, 0.36, Blocks::X_FERN, 2, 0.5, MeshWriter::rgb(120., 200., 80.), a);
                }
            }
            Props::GRAPES => {
                self.frustum(x as f64 + 0.5, gy, z as f64 + 0.5, x as f64 + 0.5, gy + 1.5, z as f64 + 0.5, 0.035, 0.03, 6, 0, MeshWriter::rgb(122., 86., 54.),
                    MeshWriter::F_PLAIN, 0., 0., 0., true);
                for s in 0..12 {
                    let a: f64 = rot + s as f64 * 2.4;
                    let h: f64 = 0.35 + s as f64 * 0.095;
                    let nx: f64 = a.cos();
                    let nz: f64 = a.sin();
                    self.leaf(x as f64 + 0.5 + nx * 0.17, gy + h, z as f64 + 0.5 + nz * 0.17, nx * 0.8, 0.5, nz * 0.8, self.N.hash(wx + s, wz, 3),
                        MeshWriter::rgb(98., 156., 62.), Blocks::X_LEAF, 0.72, self.ls.get(), self.lw.get(), self.lc.get(), 0.92);
                    if s % 3 == 0 {
                        for e in 0..5 {
                            self.dome(x as f64 + 0.5 + nx * 0.28 + ((e % 2) as f64 - 0.5) * 0.06, gy + h - 0.05 - e as f64 * 0.035, z as f64 + 0.5 + nz * 0.28
                                + ((e / 2 % 2) as f64 - 0.5) * 0.06, 0.042, 0.042, MeshWriter::rgb(140., 74., 170.), MeshWriter::rgb(84., 40., 116.), 0.);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    pub fn palm(&self, x: i32, y: i32, z: i32, wx: i32, wz: i32, rot: f64) {
        let o: Ref<mesh_writer::Buf> = self.cur.get();
        self.cur.set(self.ci.clone());
        let col: i32 = MeshWriter::rgb(108., 178., 62.);
        for f in 0..9 {
            let a: f64 = rot + f as f64 / 9. * MeshWriter::TAU;
            let ln: f64 = 2.7 + self.N.hash(wx + f, wz, 4) * 0.8;
            let up: f64 = 0.55 + self.N.hash(wx, wz + f, 5) * 0.5;
            let c: f64 = a.cos();
            let s: f64 = a.sin();
            let px: f64 = -s * 0.55;
            let pz: f64 = c * 0.55;
            let mut pa: i32 = 0;
            let mut pb: i32 = 0;
            for q in 0..=4 {
                let t: f64 = q as f64 / 4.;
                let rr: f64 = ln * t * (1. - 0.12 * t);
                let yy: f64 = y as f64 + up * t * 1.6 - t * t * 2.6;
                let w: f64 = 0.35 + 0.65 * (min(1., t * 1.25 + 0.12) * 2.6).sin();
                let sw: i32 = MeshWriter::u8(t * 0.6);
                let A: i32 = self.V(x as f64 + 0.5 + c * rr + px * w, yy, z as f64 + 0.5 + s * rr + pz * w, c * 0.3, 0.95, s * 0.3, MeshWriter::F_CUT, col, 0.,
                    Blocks::X_FROND, sw, self.ls.get(), self.lw.get(), self.lc.get(), 0.8 + 0.2 * t, 0., 1. - t);
                let B: i32 = self.V(x as f64 + 0.5 + c * rr - px * w, yy, z as f64 + 0.5 + s * rr - pz * w, c * 0.3, 0.95, s * 0.3, MeshWriter::F_CUT, col, 0.,
                    Blocks::X_FROND, sw, self.ls.get(), self.lw.get(), self.lc.get(), 0.8 + 0.2 * t, 1., 1. - t);
                if q > 0 { self.quad(pa, pb, B, A); }
                pa = A;
                pb = B;
            }
        }
        self.cur.set(o.clone());
    }
    // A furnishing, see Props.
    // Local UVs for a complete illustration on a sub-panel. Don't crop to block coordinates.
    pub fn panel(&self, x: i32, y: i32, z: i32, b: &Arr<f64>, face: i32, layer: i32, color: i32) {
        let normal: Arr<i32> = MeshWriter::st().DIR[face].clone();
        let idx: Arr<i32> = Arr::<i32>::new(4);
        for k in 0..4 {
            let u: f64 = (if k == 1 || k == 2 { 1 } else { 0 }) as f64;
            let w: f64 = (if k > 1 { 1 } else { 0 }) as f64;
            MeshWriter::corner(face, u, w, &self.co);
            idx.set(k, self.V(x as f64 + b[0] + (b[3] - b[0]) * self.co[0], y as f64 + b[1] + (b[4] - b[1]) * self.co[1], z as f64 + b[2]
                + (b[5] - b[2]) * self.co[2], normal[0] as f64, normal[1] as f64, normal[2] as f64, MeshWriter::F_BLOCK, color, 0., layer, 0, self.ls.get(),
                self.lw.get(), self.lc.get(), 1., if layer == Blocks::X_P_OAK { w } else { u }, if layer == Blocks::X_P_OAK { 0.25 * (face % 4) as f64 + 0.02
                + 0.21 * u } else { 1. - w }));
        }
        self.quad(idx[0], idx[1], idx[2], idx[3]);
    }
    pub fn prop(&self, x: i32, y: i32, z: i32, gy: f64, vx: i32) {
        let o: Ref<props::Prop> = Props::of(vx);
        if o.is_null() { return; }
        let side: i32 = Props::side(vx);
        let q: Arr<f64> = Arr::<f64>::new(6);
        for a in o.parts.look() {
            let p: Arr<f64> = a.p.clone();
            let c: i32 = Props::color(a, vx);
            let col: i32 = MeshWriter::rgb((c >> 16 & 255) as f64, (c >> 8 & 255) as f64, (c & 255) as f64);
            p.copy_to(0, &q, 0, 3);
            Props::turn(side, &q, 0);
            if vx & 255 == Blocks::BENCH && a.tex == Blocks::X_P_OAK && p[4] - p[1] > 0.6 {
                // Vertical posts use a single board, with its grain running the length of the leg.
                for f in 0..6 { self.panel(x, y, z, &p, f, Blocks::X_P_OAK, col); }
                continue;
            }
            if vx & 255 == Blocks::BENCH && (a.tex == Blocks::X_BENCH_TOP || a.tex == Blocks::X_BENCH_SIDE) {
                let f: i32 = if a.tex == Blocks::X_BENCH_TOP { 2 } else if p[2] < 0.5 { 5 } else { 4 };
                self.box_(x as f64, y as f64, z as f64, p[0], p[1], p[2], p[3], p[4], p[5], &Arr::NULL, if f == 2 { MeshWriter::rgb(212., 200.,
                    170.) } else { MeshWriter::rgb(83., 53., 33.) }, MeshWriter::F_PLAIN, 0., 1_i32 << f, false);
                self.panel(x, y, z, &p, f, a.tex, col);
                continue;
            }
            match a.kind {
                Props::BOX => {
                    q.set(3, p[3]);
                    q.set(4, p[4]);
                    q.set(5, p[5]);
                    Props::turn(side, &q, 3);
                    self.box_(x as f64, y as f64 + gy, z as f64, min(q[0], q[3]), q[1], min(q[2], q[5]), max(q[0], q[3]), q[4], max(q[2], q[5]),
                        &(if a.tex == 0 { Arr::NULL } else { arr![a.tex, a.tex, a.tex] }), col,
                        if a.tex == 0 { MeshWriter::F_PLAIN } else { MeshWriter::F_BLOCK }, a.glow, 0, false);
                }
                Props::ROD => {
                    q.set(3, p[3]);
                    q.set(4, p[4]);
                    q.set(5, p[5]);
                    Props::turn(side, &q, 3);
                    self.frustum(x as f64 + q[0], y as f64 + gy + q[1], z as f64 + q[2], x as f64 + q[3], y as f64 + gy + q[4], z as f64 + q[5], p[6], p[7],
                        a.n, a.tex, col, if a.tex == 0 { MeshWriter::F_PLAIN } else { MeshWriter::F_BARK }, a.glow, 0., 1., p[7] > 0.02);
                }
                Props::BALL => {
                    self.dome(x as f64 + q[0], y as f64 + gy + q[1], z as f64 + q[2], p[3], p[4], col, MeshWriter::mix(0, col, 0.75), a.glow);
                }
                _ => {
                    q.set(3, p[3]);
                    q.set(4, p[4]);
                    q.set(5, p[5]);
                    Props::turn_dir(side, &q, 3);
                    let l: f64 = (q[3] * q[3] + q[4] * q[4] + q[5] * q[5]).sqrt();
                    self.shard(x as f64 + q[0], y as f64 + gy + q[1], z as f64 + q[2], q[3] / l, q[4] / l, q[5] / l, p[6], p[7], &arr![(c >> 16 & 255) as f32,
                        (c >> 8 & 255) as f32, (c & 255) as f32], a.glow);
                }
            }
        }
    }
    pub fn fixture(&self, x: i32, y: i32, z: i32, i: i32, rb: i32, vx: i32, id: i32) {
        if Furniture::st().OWN[id] && !Furniture::st().MASS[id] { return; }
        self.stand.set(if Furniture::st().MASS[id] { 128 } else { 0 });
        self.fixed(x, y, z, i, rb, vx, id);
        self.stand.set(0);
    }
    pub fn fixed(&self, x: i32, y: i32, z: i32, i: i32, rb: i32, vx: i32, id: i32) {
        let mut gy: f64 = if Blocks::st().KV[self.R.peek()[i - 1] as i32 & 0xffff] as i32 == Blocks::K_SMOOTH as i32 { self.ground_y(rb,
            y) - y as f64 } else { 0. };
        self.light_at(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5);
        let m: i32 = vx >> 8 & 127;
        let dark: i32 = MeshWriter::rgb(84., 80., 92.);
        if Props::hangs(id) { gy = 0.; } else {
            let top: f64 = Props::top(self.R.peek()[i - 1] as i32 & 255);
            if top > 0. && id != Props::TABLE { gy = top - 1.; }
        }
        if id >= Props::FIRST {
            self.prop(x, y, z, gy, vx);
            return;
        }
        if id == Blocks::TORCH {
            self.box_(x as f64, y as f64, z as f64, 0.44, gy - 0.1, 0.44, 0.56, gy + 0.55, 0.56, &Arr::NULL, MeshWriter::rgb(140., 96., 58.),
                MeshWriter::F_PLAIN, 0., 0, false);
            self.box_(x as f64, y as f64, z as f64, 0.4, gy + 0.5, 0.4, 0.6, gy + 0.66, 0.6, &Arr::NULL, MeshWriter::rgb(255., 178., 70.), MeshWriter::F_PLAIN,
                1., 0, false);
            self.box_(x as f64, y as f64, z as f64, 0.45, gy + 0.66, 0.45, 0.55, gy + 0.8, 0.55, &Arr::NULL, MeshWriter::rgb(255., 236., 150.),
                MeshWriter::F_PLAIN, 1., 0, false);
        } else if id == Blocks::LANTERN {
            self.box_(x as f64, y as f64, z as f64, 0.3, gy, 0.3, 0.7, gy + 0.08, 0.7, &Arr::NULL, dark, MeshWriter::F_PLAIN, 0., 0, false);
            self.box_(x as f64, y as f64, z as f64, 0.34, gy + 0.08, 0.34, 0.66, gy + 0.46, 0.66, &Arr::NULL, MeshWriter::rgb(255., 206., 110.),
                MeshWriter::F_PLAIN, 1., 0, false);
            self.box_(x as f64, y as f64, z as f64, 0.28, gy + 0.46, 0.28, 0.72, gy + 0.55, 0.72, &Arr::NULL, dark, MeshWriter::F_PLAIN, 0., 0, false);
            self.box_(x as f64, y as f64, z as f64, 0.42, gy + 0.55, 0.42, 0.58, gy + 0.68, 0.58, &Arr::NULL, dark, MeshWriter::F_PLAIN, 0., 0, false);
        } else if id == Blocks::DOOR {
            let b: Arr<f32> = Blocks::st().DOORB[if m & 4 != 0 { m & 3 ^ 2 } else { m & 3 }][0].clone();
            let la: i32 = if m & 8 != 0 { Blocks::X_DOOR_HI } else { Blocks::X_DOOR_LO };
            for q in 0..6 {
                let j: i32 = i + Mesher::st().N6[q];
                if !Blocks::st().LOP[self.R.peek()[j] as i32 & 0xffff] { self.ls.set(max(self.ls.get(), self.sky.peek()[j] as f64 / 15. * 0.9)); }
            }
            self.box_(x as f64, y as f64, z as f64, b[0] as f64, b[1] as f64, b[2] as f64, b[3] as f64, b[4] as f64, b[5] as f64, &arr![la, la, la],
                Mesher::WHITE, MeshWriter::F_BLOCK, 0., 0, false);
        } else {
            let s: i32 = m & 3;
            let e: f64 = 0.07;
            let o: Ref<mesh_writer::Buf> = self.cur.get();
            self.cur.set(self.ci.clone());
            let q: Arr<i32> = Arr::<i32>::new(4);
            for k in 0..4 {
                let u: f64 = (if k == 1 || k == 2 { 1 } else { 0 }) as f64;
                let w: f64 = (if k > 1 { 1 } else { 0 }) as f64;
                let px: f64 = if s == 0 { e } else if s == 1 { 1. - e } else { u };
                let pz: f64 = if s == 2 { e } else if s == 3 { 1. - e } else { u };
                q.set(k, self.V(x as f64 + px, y as f64 + w, z as f64 + pz, (if s == 0 { 1 } else if s == 1 { -1 } else { 0 }) as f64, 0.,
                    (if s == 2 { 1 } else if s == 3 { -1 } else { 0 }) as f64, MeshWriter::F_CUT, Mesher::WHITE, 0., Blocks::X_LADDER, 0, self.ls.get(),
                    self.lw.get(), self.lc.get(), 1., u, 1. - w));
            }
            self.quad(q[0], q[1], q[2], q[3]);
            self.cur.set(o.clone());
        }
    }
    pub fn cube(&self, x: i32, y: i32, z: i32, i: i32, vx: i32, id: i32) {
        if id == Blocks::LIB || id == Blocks::LIB_X || id == Blocks::LIB_Z {
            let F: Arr<i32> = Blocks::st().FACE[Blocks::what(vx)].clone();
            let s: i32 = Blocks::shape(vx);
            let m: i32 = vx >> 8 & 127;
            if Blocks::st().SEE[m] as i32 > 0 {
                self.glass(x, y, z, i, vx, s, &F, MeshWriter::hex(Blocks::st().TINT[m]), Blocks::st().SEE[m] as i32, Blocks::st().BODY[m] as f64,
                    m < Library::PICTURED && Library::st().layers.get() > 0);
                return;
            }
            if s == Blocks::S_CUBE {
                self.full_cube(x, y, z, i, id, &F, Mesher::WHITE, 0., 0);
                return;
            }
            let mut skip: i32 = 0;
            for f in 0..6 {
                if Blocks::st().FOP[self.R.peek()[i + Mesher::st().N6[f]] as i32 & 0xffff] { skip |= 1_i32 << f; }
            }
            self.parts(x, y, z, s, &F, Mesher::WHITE, MeshWriter::F_BLOCK, 0., skip);
            return;
        }
        let F: Arr<i32> = Blocks::st().FACE[id].clone();
        if F.is_null() || Furniture::st().OWN[id] && (id != Blocks::GLASS || Openings::window(vx)) { return; }
        let mut col: i32 = MeshWriter::hex(F[3]);
        let s: i32 = vx >> 8 & 127;
        let em: f64 = Blocks::st().GLOW[id] as f64;
        if id == Blocks::GRASS {
            self.tint_at(Mesher::P + x, Mesher::P + z);
            col = MeshWriter::rgb(self.tr.get() as f64, self.tg.get() as f64, self.tb.get() as f64);
        }
        if id == Blocks::BENCH {
            self.light_at(x as f64 + 0.5, y as f64 + 0.72, z as f64 + 0.5);
            self.prop(x, y, z, 0., Props::at(Blocks::BENCH, 3));
            return;
        }
        if id == Blocks::BED || id == Blocks::CHEST {
            let b: Arr<f32> = Blocks::boxes(vx)[0].clone();
            self.box_(x as f64, y as f64, z as f64, b[0] as f64, b[1] as f64, b[2] as f64, b[3] as f64, b[4] as f64, b[5] as f64, &F, col, MeshWriter::F_BLOCK,
                0., 0, true);
            return;
        }
        if id == Blocks::GLASS && (s == Blocks::S_CUBE || s == Blocks::S_SLAB || s == Blocks::S_PANEL_X || s == Blocks::S_PANEL_Z) { self.glass(x, y, z, i, vx,
            s, &F, 0xf6fcf8, Blocks::WINDOW, 0., false); }
        // the gaps in its frame
        if s == Blocks::S_CUBE {
            self.full_cube(x, y, z, i, id, &F, col, em, 0);
            return;
        }
        let o: Ref<mesh_writer::Buf> = self.cur.get();
        if id == Blocks::GLASS { self.cur.set(self.ci.clone()); }
        let fl: i32 = if id == Blocks::GLASS { MeshWriter::F_CUT } else { MeshWriter::F_BLOCK };
        let mut skip: i32 = 0;
        for f in 0..6 {
            if Blocks::st().FOP[self.R.peek()[i + Mesher::st().N6[f]] as i32 & 0xffff] { skip |= 1_i32 << f; }
        }
        if s >= Blocks::S_SLOPE && s < Blocks::S_SLOPE + 4 { self.slope(x, y, z, s - Blocks::S_SLOPE, &F, col, fl, em,
            skip); } else if s >= Blocks::S_SLOPE_TOP && s < Blocks::S_END { self.shaped(x, y, z, s, &F, col, fl, em, skip); } else if s >= Blocks::S_CORNER
            && s < Blocks::S_COUNT { self.hip(x, y, z, s - Blocks::S_CORNER & 3, s >= Blocks::S_VALLEY, &F, col, fl, em, skip); } else if s == Blocks::S_FENCE {
            self.box_(x as f64, y as f64, z as f64, 0.38, 0., 0.38, 0.62, 1., 0.62, &F, col, fl, em, skip & 12, true);
            let fd: Arr<i32> = arr![0, 1, 4, 5];
            for d in fd.iter() {
                let n: i32 = self.R.peek()[i + Mesher::st().N6[d]] as i32 & 0xffff;
                if !(n >> 8 & 127 == Blocks::S_FENCE && Blocks::st().KV[n] as i32 == Blocks::K_CUBE as i32) && !Blocks::st().FOP[n] { continue; }
                for h in arr![0.35, 0.72].iter() {
                    self.box_(x as f64, y as f64, z as f64, if d == 0 { 0.62 } else if d == 1 { 0. } else { 0.44 }, h,
                        if d == 4 { 0.62 } else if d == 5 { 0. } else { 0.44 }, if d == 0 { 1. } else if d == 1 { 0.38 } else { 0.56 }, h + 0.14,
                        if d == 4 { 1. } else if d == 5 { 0.38 } else { 0.56 }, &F, col, fl, em, if d == 0 { 3 } else if d == 1 { 3 } else { 48 }, true);
                }
            }
        } else { self.parts(x, y, z, s, &F, col, fl, em, skip); }
        self.cur.set(o.clone());
    }
    /// Faces of something that lets light through, see glass.frag. Between two pieces of the same material there are none.
    pub fn glass(&self, x: i32, y: i32, z: i32, i: i32, vx: i32, s: i32, F: &Arr<i32>, tint: i32, how: i32, body: f64, picture: bool) {
        let o: Ref<mesh_writer::Buf> = self.cur.get();
        self.cur.set(self.wi.clone());
        let own: i32 = Blocks::what(vx);
        for b in Blocks::st().SHAPES[s].slice() {
            for f in 0..6 {
                let rim: bool = if f == 0 { b[3] == 1. } else if f == 1 { b[0] == 0. } else if f == 2 { b[4] == 1. } else if f == 3 { b[1] == 0. } else if f == 4 { b[5] == 1. } else { b[2] == 0. };
                let n: i32 = self.R.peek()[i + Mesher::st().N6[f]] as i32 & 0xffff;
                if rim && (Blocks::st().FOP[n] || Blocks::what(n) == own && (Blocks::shape(n) == Blocks::S_CUBE || Blocks::shape(n) == s
                    && !(s == Blocks::S_SLAB && f == 3))) { continue; }
                let p: Arr<i32> = Arr::<i32>::new(4);
                let r: f64 = if rim { 0.5 } else { 0. };
                self.light_at((x as f32 + (b[0] + b[3]) / 2.) as f64 + MeshWriter::st().DIR[f][0] as f64 * r, (y as f32 + (b[1] + b[4]) / 2.) as f64
                    + MeshWriter::st().DIR[f][1] as f64 * r, (z as f32 + (b[2] + b[5]) / 2.) as f64 + MeshWriter::st().DIR[f][2] as f64 * r);
                let wet: bool = rim && n & 255 == Blocks::WATER;
                if wet { self.wet_glass.add(1); }
                self.any_glass.add(1);
                for q in 0..4 {
                    MeshWriter::corner(f, (if q == 1 || q == 2 { 1 } else { 0 }) as f64, (if q > 1 { 1 } else { 0 }) as f64, &self.co);
                    let X: f64 = b[0] as f64 + self.co[0] * (b[3] - b[0]) as f64;
                    let Y: f64 = b[1] as f64 + self.co[1] * (b[4] - b[1]) as f64;
                    let Z: f64 = b[2] as f64 + self.co[2] * (b[5] - b[2]) as f64;
                    p.set(q, self.V(x as f64 + X, y as f64 + Y, z as f64 + Z, MeshWriter::st().DIR[f][0] as f64, MeshWriter::st().DIR[f][1] as f64,
                        MeshWriter::st().DIR[f][2] as f64, MeshWriter::F_GLASS, tint, body, F[if f == 2 { 0 } else if f == 3 { 2 } else { 1 }],
                        how | (if wet { 8 } else { 0 }) | (if picture { 16 } else { 0 }), self.ls.get(), self.lw.get(), self.lc.get(), 1.,
                        if f < 2 { Z } else { X }, if f == 2 || f == 3 { Z } else { 1. - Y }));
                }
                self.quad(p[0], p[1], p[2], p[3]);
            }
        }
        self.cur.set(o.clone());
    }
    pub fn parts(&self, x: i32, y: i32, z: i32, s: i32, F: &Arr<i32>, col: i32, fl: i32, em: f64, skip: i32) {
        for b in Blocks::st().SHAPES[if s < Blocks::S_COUNT { s } else { 0 }].slice() {
            let mut sk: i32 = 0;
            for f in 0..6 {
                if skip >> f & 1 != 0 && (if f == 0 { b[3] == 1. } else if f == 1 { b[0] == 0. } else if f == 2 { b[4] == 1. } else if f == 3 { b[1] == 0. } else if f == 4 { b[5] == 1. } else { b[2] == 0. }) { sk |= 1_i32 << f; }
            }
            self.box_(x as f64, y as f64, z as f64, b[0] as f64, b[1] as f64, b[2] as f64, b[3] as f64, b[4] as f64, b[5] as f64, F, col, fl, em, sk, true);
        }
    }
    /// Anything from Shapes: its faces one after another, without those that lie against a whole block.
    pub fn shaped(&self, x: i32, y: i32, z: i32, s: i32, F: &Arr<i32>, col: i32, fl: i32, em: f64, skip: i32) {
        for a in Shapes::st().FACES[s].slice() {
            if a.side >= 0 && skip >> a.side & 1 != 0 { continue; }
            let p: Arr<Arr<f64>> = a.p.clone();
            let n: Arr<Arr<f64>> = a.n.clone();
            let t: Arr<Arr<f64>> = a.t.clone();
            let q: Arr<i32> = Arr::<i32>::new(p.len());
            for k in 0..p.len() {
                let c: Arr<f64> = p[k].clone();
                let m: Arr<f64> = n[k].clone();
                self.light_at(x as f64 + c[0] + m[0] * 0.3, y as f64 + c[1] + m[1] * 0.3, z as f64 + c[2] + m[2] * 0.3);
                q.set(k, self.V(x as f64 + c[0], y as f64 + c[1], z as f64 + c[2], m[0], m[1], m[2], fl, col, em, F[a.lay], if s >= Blocks::S_ROUND
                    && s < Blocks::S_ROUND + 3 || s == Blocks::S_DOME || s == Blocks::S_BALL { 0 } else { 0x0f }, self.ls.get(), self.lw.get(), self.lc.get(),
                    1., t[k][0], t[k][1]));
            }
            if q.len() == 4 { self.quad(q[0], q[1], q[2], q[3]); } else { self.tri(q[0], q[1], q[2]); }
        }
    }
    pub fn slope(&self, x: i32, y: i32, z: i32, d: i32, F: &Arr<i32>, col: i32, fl: i32, em: f64, skip: i32) {
        // local frame: a runs up the slope, c runs across it
        let ax: Arr<Arr<f64>> = arr![arr![1., 0., 0., 1., 0., 0.], arr![-1., 0., 1., -1., 1., 1.], arr![0., 1., 0., -1., 1., 0.], arr![0., -1., 1., 1., 0.,
            1.]];
        let A: Arr<f64> = ax[d].clone();
        let ux: f64 = A[0];
        let uz: f64 = A[1];
        let cx: f64 = -A[1] * (if d < 2 { 1 } else { 1 }) as f64;
        let cz: f64 = A[0];
        // across = up rotated by 90 degrees
        let ox: f64 = ((if ux < 0. { 1 } else { 0 }) + (if cx < 0. { 1 } else { 0 })) as f64;
        let oz: f64 = ((if uz < 0. { 1 } else { 0 }) + (if cz < 0. { 1 } else { 0 })) as f64;
        let r: f64 = (0.5_f64).sqrt();
        let q: Arr<i32> = Arr::<i32>::new(4);
        let P4: Arr<Arr<f64>> = arr![arr![0., 0.], arr![0., 1.], arr![1., 1.], arr![1., 0.]];
        for k in 0..4 {
            let a: f64 = P4[k][0];
            let c: f64 = P4[k][1];
            let px: f64 = ox + ux * a + cx * c;
            let pz: f64 = oz + uz * a + cz * c;
            self.light_at(x as f64 + px - ux * 0.3, y as f64 + a + 0.4, z as f64 + pz - uz * 0.3);
            q.set(k, self.V(x as f64 + px, y as f64 + a, z as f64 + pz, -ux * r, r, -uz * r, fl, col, em, F[0], 0x05, self.ls.get(), self.lw.get(),
                self.lc.get(), 1., c, 1. - a));
        }
        self.quad(q[0], q[1], q[2], q[3]);
        let back: i32 = if ux > 0. { 0 } else if ux < 0. { 1 } else if uz > 0. { 4 } else { 5 };
        self.box_(x as f64, y as f64, z as f64, 0., 0., 0., 1., 1., 1., F, col, fl, em, 63 ^ (1_i32 << back | 8) | skip, true);
        for side in 0..2 {
            let nx: f64 = if side == 0 { -cx } else { cx };
            let nz: f64 = if side == 0 { -cz } else { cz };
            let f: i32 = if nx > 0. { 0 } else if nx < 0. { 1 } else if nz > 0. { 4 } else { 5 };
            if skip >> f & 1 != 0 { continue; }
            let t: Arr<i32> = Arr::<i32>::new(3);
            let pa: Arr<Arr<f64>> = arr![arr![0., 0.], arr![1., 0.], arr![1., 1.]];
            for k in 0..3 {
                let px: f64 = ox + ux * pa[k][0] + cx * side as f64;
                let pz: f64 = oz + uz * pa[k][0] + cz * side as f64;
                self.light_at(x as f64 + px + nx * 0.3, y as f64 + pa[k][1], z as f64 + pz + nz * 0.3);
                t.set(k, self.V(x as f64 + px, y as f64 + pa[k][1], z as f64 + pz, nx, 0., nz, fl, col, em, F[1], 0, self.ls.get(), self.lw.get(),
                    self.lc.get(), 1., pa[k][0], 1. - pa[k][1]));
            }
            if side == 0 { self.tri(t[0], t[2], t[1]); } else { self.tri(t[0], t[1], t[2]); }
        }
    }
    /// Corner of a roof: a hip where two slopes meet outside, a valley where they meet inside.
    pub fn hip(&self, x: i32, y: i32, z: i32, d: i32, valley: bool, F: &Arr<i32>, col: i32, fl: i32, em: f64, skip: i32) {
        let hx: f64 = (if d == 0 || d == 3 { 1 } else { 0 }) as f64;
        let hz: f64 = (if d < 2 { 1 } else { 0 }) as f64;
        let lx: f64 = 1. - hx;
        let lz: f64 = 1. - hz;
        let r: f64 = (0.5_f64).sqrt();
        let vv: f64 = (if valley { 1 } else { 0 }) as f64;
        // the hip line runs from the low corner to the high one
        for half in 0..2 {
            let along_x: bool = half == 0;
            // this half rises with x (valley) or with z (hip)
            let a: Arr<f64> = arr![lx, 0., lz];
            let b: Arr<f64> = arr![hx, 1., hz];
            let c: Arr<f64> = arr![hx, vv, lz];
            let e: Arr<f64> = arr![lx, vv, hz];
            let m: Arr<f64> = if along_x { c.clone() } else { e.clone() };
            let rises_x: bool = along_x == valley;
            let nx: f64 = if rises_x { if hx > 0.5 { -r } else { r } } else { 0. };
            let nz: f64 = if rises_x { 0. } else if hz > 0.5 { -r } else { r };
            let t: Arr<Arr<f64>> = arr![a.clone(), m.clone(), b.clone()];
            let q: Arr<i32> = Arr::<i32>::new(3);
            for k in 0..3 {
                let p: Arr<f64> = t[k].clone();
                self.light_at(x as f64 + p[0] + nx * 0.4, y as f64 + p[1] + 0.4, z as f64 + p[2] + nz * 0.4);
                let run: f64 = if rises_x { if hx > 0.5 { p[0] } else { 1. - p[0] } } else if hz > 0.5 { p[2] } else { 1. - p[2] };
                let across: f64 = if rises_x { p[2] } else { p[0] };
                q.set(k, self.V(x as f64 + p[0], y as f64 + p[1], z as f64 + p[2], nx, r, nz, fl, col, em, F[0], 0, self.ls.get(), self.lw.get(),
                    self.lc.get(), 1., across, 1. - run));
            }
            let ux: f64 = m[0] - a[0];
            let uy: f64 = m[1] - a[1];
            let uz: f64 = m[2] - a[2];
            let wx: f64 = b[0] - a[0];
            let wy: f64 = b[1] - a[1];
            let wz: f64 = b[2] - a[2];
            let up: bool = uz * wx - ux * wz > 0.;
            if up { self.tri(q[0], q[1], q[2]); } else { self.tri(q[0], q[2], q[1]); }
        }
        let fx: i32 = if hx > 0.5 { 0 } else { 1 };
        let fz: i32 = if hz > 0.5 { 4 } else { 5 };
        self.box_(x as f64, y as f64, z as f64, 0., 0., 0., 1., 1., 1., F, col, fl, em,
            (if valley { 63 ^ (1_i32 << fx | 1_i32 << fz | 8) } else { 63 ^ 8 }) | skip, true);
        // the two sides that are triangles: for a hip those at the high corner, for a valley the opposite ones
        for k in 0..2 {
            let sx: bool = k == 0;
            let f: i32 = if sx { if valley { fx ^ 1 } else { fx } } else if valley { fz ^ 1 } else { fz };
            if skip >> f & 1 != 0 { continue; }
            let at: f64 = if sx { if valley { lx } else { hx } } else if valley { lz } else { hz };
            let n: f64 = (if at > 0.5 { 1 } else { -1 }) as f64;
            let lo: Arr<f64> = if sx { arr![at, 0., lz] } else { arr![lx, 0., at] };
            let hi0: Arr<f64> = if sx { arr![at, 0., hz] } else { arr![hx, 0., at] };
            let hi1: Arr<f64> = arr![hi0[0], 1., hi0[2]];
            let t: Arr<Arr<f64>> = arr![lo.clone(), hi0.clone(), hi1.clone()];
            let q: Arr<i32> = Arr::<i32>::new(3);
            for j in 0..3 {
                let p: Arr<f64> = t[j].clone();
                self.light_at(x as f64 + p[0] + (if sx { n * 0.3 } else { 0. }), y as f64 + p[1], z as f64 + p[2] + (if sx { 0. } else { n * 0.3 }));
                q.set(j, self.V(x as f64 + p[0], y as f64 + p[1], z as f64 + p[2], if sx { n } else { 0. }, 0., if sx { 0. } else { n }, fl, col, em, F[1], 0,
                    self.ls.get(), self.lw.get(), self.lc.get(), 1., if sx { p[2] } else { p[0] }, 1. - p[1]));
            }
            let c: f64 = if sx { (hi0[2] - lo[2]) * -n } else { (hi0[0] - lo[0]) * n };
            if c > 0. { self.tri(q[0], q[1], q[2]); } else { self.tri(q[0], q[2], q[1]); }
        }
    }
    /// A number of its own for every block of the world, never 0.
    pub fn seed(x: i32, y: i32, z: i32) -> i32 {
        let mut h: i32 = x * 0x2c1b3c6d ^ y * 0x297a2d39 ^ z * 0x5f356495;
        h = (h ^ (h as u32 >> 15) as i32) * 0x2c1b3c6d;
        h = (h ^ (h as u32 >> 12) as i32) * 0x297a2d39;
        h ^ (h as u32 >> 15) as i32 | 1
    }
    /// A block of natural ground. Tops of turf are remembered, because grass grows there.
    pub fn natural(&self, x: i32, y: i32, z: i32, i: i32, id: i32, wx: i32, wz: i32) {
        if Blocks::st().FOP[self.R.peek()[i + 1] as i32 & 0xffff] && Blocks::st().FOP[self.R.peek()[i - 1] as i32 & 0xffff] && Blocks::st().FOP[self.R.peek()[i
            + Blocks::H] as i32 & 0xffff] && Blocks::st().FOP[self.R.peek()[i - Blocks::H] as i32 & 0xffff] && Blocks::st().FOP[self.R.peek()[i
            + Mesher::RZ] as i32 & 0xffff] && Blocks::st().FOP[self.R.peek()[i - Mesher::RZ] as i32 & 0xffff] { return; }
        let F: Arr<i32> = Blocks::st().FACE[id].clone();
        let mut col: i32 = MeshWriter::hex(F[3]);
        if id == Blocks::GRASS {
            self.tint_at(Mesher::P + x, Mesher::P + z);
            col = MeshWriter::rgb(self.tr.get() as f64, self.tg.get() as f64, self.tb.get() as f64);
        }
        self.full_cube(x, y, z, i, id, &F, col, Blocks::st().GLOW[id] as f64, Mesher::seed(wx, y, wz));
    }
    /// A block of leaves: six faces with gaps, and a few twigs that stick out so that crowns look soft.
    pub fn foliage(&self, x: i32, y: i32, z: i32, i: i32, id: i32, wx: i32, wz: i32) {
        let mut open: i32 = 0;
        for f in 0..6 {
            let nb: i32 = self.R.peek()[i + Mesher::st().N6[f]] as i32 & 0xffff;
            if Blocks::st().KV[nb] as i32 != Blocks::K_LEAF as i32 && !Blocks::st().FOP[nb] { open |= 1_i32 << f; }
        }
        if open == 0 { return; }
        let mut col: i32 = self.leaf_color(id, wx, wz, y);
        let h: i32 = Mesher::seed(wx, y, wz);
        let la: i32 = if id == Blocks::L_PINE { Blocks::X_NEEDLEB } else if id == Blocks::L_CHERRY { Blocks::X_BLOSSOMB } else { Blocks::X_LEAFB };
        let frost: bool = self.frost_at(x, z, i, y);
        if frost { col = Mesher::snowy(col, if open & 4 != 0 { 0.82 } else { 0.36 }); }
        let o: Ref<mesh_writer::Buf> = self.cur.get();
        self.cur.set(self.ci.clone());
        let mut nx: f64 = 0.;
        let mut ny: f64 = 0.;
        let mut nz: f64 = 0.;
        for f in 0..6 {
            if open >> f & 1 == 0 { continue; }
            nx += MeshWriter::st().DIR[f][0] as f64;
            ny += MeshWriter::st().DIR[f][1] as f64;
            nz += MeshWriter::st().DIR[f][2] as f64;
            let fi: i32 = i + Mesher::st().N6[f];
            let t: i32 = (h as u32 >> f * 3) as i32 & 3;
            let p: Arr<i32> = Arr::<i32>::new(4);
            let aos: Arr<f64> = Arr::<f64>::new(4);
            for q in 0..4 {
                let u: f64 = (if q == 1 || q == 2 { 1 } else { 0 }) as f64;
                let w: f64 = (if q > 1 { 1 } else { 0 }) as f64;
                MeshWriter::corner(f, u, w, &self.co);
                let sx: i32 = if self.co[0] > 0.5 { Blocks::H } else { -Blocks::H };
                let sy: i32 = if self.co[1] > 0.5 { 1 } else { -1 };
                let sz: i32 = if self.co[2] > 0.5 { Mesher::RZ } else { -Mesher::RZ };
                let U: i32 = if f < 2 { sy } else { sx };
                let Vv: i32 = if f < 4 { sz } else { sy };
                let mut s: i32 = 0;
                let mut wa: i32 = 0;
                let mut c: i32 = 0;
                let mut n: i32 = 0;
                let mut full: i32 = 0;
                for k in 0..4 {
                    let j: i32 = fi + (if k & 1 != 0 { U } else { 0 }) + (if k > 1 { Vv } else { 0 });
                    let v: i32 = self.R.peek()[j] as i32 & 0xffff;
                    if Blocks::st().KV[v] as i32 == Blocks::K_LEAF as i32 || Blocks::st().LOP[v] { full += 1; }
                    if !Blocks::st().LOP[v] {
                        s += self.sky.peek()[j] as i32;
                        wa += self.warm.peek()[j] as i32;
                        c += self.cool.peek()[j] as i32;
                        n += 1;
                    }
                }
                let k: f64 = 1. / (max(n, 1) * 15) as f64;
                let ao: f64 = (1. - 0.15 * full as f64) * (if f == 3 { 0.74 } else if f == 2 { 1. } else { 0.90 });
                aos.set(q, ao);
                let g: i32 = q + t & 3;
                p.set(q, self.V(x as f64 + self.co[0], y as f64 + self.co[1], z as f64 + self.co[2], MeshWriter::st().DIR[f][0] as f64 * 0.8
                    + (self.co[0] - 0.5) * 0.7, MeshWriter::st().DIR[f][1] as f64 * 0.8 + (self.co[1] - 0.5) * 0.7 + 0.25,
                    MeshWriter::st().DIR[f][2] as f64 * 0.8 + (self.co[2] - 0.5) * 0.7, MeshWriter::F_CUT, if frost
                    && MeshWriter::st().DIR[f][1] > 0 { Mesher::snowy(col, 0.94) } else { col }, 0., la, MeshWriter::u8(0.22), s as f64 * k, wa as f64 * k,
                    c as f64 * k, ao, (if g == 1 || g == 2 { 1 } else { 0 }) as f64, (if g > 1 { 0 } else { 1 }) as f64));
            }
            if aos[0] + aos[2] >= aos[1] + aos[3] { self.quad(p[0], p[1], p[2], p[3]); } else { self.quad(p[1], p[2], p[3], p[0]); }
        }
        self.cur.set(o.clone());
        let L: f64 = (nx * nx + ny * ny + nz * nz).sqrt();
        if L < 0.5 || (h as u32 >> 20) as i32 & 3 == 0 { return; }
        nx /= L;
        ny /= L;
        nz /= L;
        self.light_at(x as f64 + 0.5 + nx * 0.8, y as f64 + 0.5 + ny * 0.8, z as f64 + 0.5 + nz * 0.8);
        let r1: f64 = ((h as u32 >> 8) as i32 & 255) as f64 / 255.;
        let r2: f64 = ((h as u32 >> 16) as i32 & 255) as f64 / 255.;
        self.leaf(x as f64 + 0.5 + nx * 0.42 + (r1 - 0.5) * 0.5, y as f64 + 0.5 + ny * 0.42 + (r2 - 0.5) * 0.4, z as f64 + 0.5 + nz * 0.42 + (r2 - 0.5) * 0.5,
            nx + (r1 - 0.5) * 0.5, ny + 0.4, nz + (r2 - 0.5) * 0.5, r1, col, if id == Blocks::L_PINE { Blocks::X_NEEDLE } else if id == Blocks::L_CHERRY { Blocks::X_BLOSSOM } else { Blocks::X_LEAF }, 0.95 + r2 * 0.35, self.ls.get(), self.lw.get(), self.lc.get(), 0.95);
    }
    /// One whole block. seed 0 keeps the texture as it is; any other number turns and shades it a little, so natural blocks differ.
    pub fn full_cube(&self, x: i32, y: i32, z: i32, i: i32, id: i32, F: &Arr<i32>, col: i32, em: f64, seed: i32) {
        let glass: bool = id == Blocks::GLASS;
        let o: Ref<mesh_writer::Buf> = self.cur.get();
        if glass { self.cur.set(self.ci.clone()); }
        for f in 0..6 {
            let nb: i32 = self.R.peek()[i + Mesher::st().N6[f]] as i32 & 0xffff;
            if Blocks::st().FOP[nb] && (Blocks::st().CUBIC.get() || Blocks::st().KV[nb] as i32 != Blocks::K_SMOOTH as i32) || glass && nb == id { continue; }
            let fi: i32 = i + Mesher::st().N6[f];
            let la: i32 = F[if f == 2 { 0 } else if f == 3 { 2 } else { 1 }];
            if self.shallow.get() && self.unlit(fi, f) { continue; }
            let p: Arr<i32> = Arr::<i32>::new(4);
            let aos: Arr<f64> = Arr::<f64>::new(4);
            // convex edges get a painted bevel: bits are u-, u+, v-, v+
            let mut edge: i32 = 0;
            for e in 0..4 {
                MeshWriter::corner(f, if e == 0 { 0. } else if e == 1 { 1. } else { 0.5 }, if e == 2 { 0. } else if e == 3 { 1. } else { 0.5 }, &self.co);
                let st: i32 = if self.co[0] != 0.5 && f > 1 { if self.co[0] > 0.5 { Blocks::H } else { -Blocks::H } } else if self.co[1] != 0.5 && f != 2
                    && f != 3 { if self.co[1] > 0.5 { 1 } else { -1 } } else if self.co[2] > 0.5 { Mesher::RZ } else { -Mesher::RZ };
                if !Blocks::st().FOP[self.R.peek()[i + st] as i32 & 0xffff] { edge |= 1_i32 << e; }
            }
            let mut turn: i32 = 0;
            let mut flip: bool = false;
            if seed != 0 {
                let s: i32 = (seed as u32 >> f * 4) as i32;
                if Mesher::st().TURNS[la] { turn = s & 3; } else { flip = s & 1 != 0 && Mesher::st().RULES[la] as i32 == 1; }
                for k in 0..turn { edge = (edge & 1) << 2 | (edge & 4) >> 1 | (edge & 2) << 2 | (edge & 8) >> 3; }
                if flip { edge = edge & 12 | (edge & 1) << 1 | (edge & 2) >> 1; }
                edge |= ((seed as u32 >> 24) as i32 | 1) << 8;
            }
            for q in 0..4 {
                let u: f64 = (if q == 1 || q == 2 { 1 } else { 0 }) as f64;
                let w: f64 = (if q > 1 { 1 } else { 0 }) as f64;
                MeshWriter::corner(f, u, w, &self.co);
                let sx: i32 = if self.co[0] > 0.5 { Blocks::H } else { -Blocks::H };
                let sy: i32 = if self.co[1] > 0.5 { 1 } else { -1 };
                let sz: i32 = if self.co[2] > 0.5 { Mesher::RZ } else { -Mesher::RZ };
                let U: i32 = if f < 2 { sy } else { sx };
                let Vv: i32 = if f < 4 { sz } else { sy };
                let o0: bool = Blocks::st().LOP[self.R.peek()[fi] as i32 & 0xffff];
                let o1: bool = Blocks::st().LOP[self.R.peek()[fi + U] as i32 & 0xffff];
                let o2: bool = Blocks::st().LOP[self.R.peek()[fi + Vv] as i32 & 0xffff];
                let o3: bool = o1 && o2 || Blocks::st().LOP[self.R.peek()[fi + U + Vv] as i32 & 0xffff];
                let mut s: i32 = 0;
                let mut wa: i32 = 0;
                let mut c: i32 = 0;
                let mut n: i32 = 0;
                if !o0 {
                    s += self.sky.peek()[fi] as i32;
                    wa += self.warm.peek()[fi] as i32;
                    c += self.cool.peek()[fi] as i32;
                    n += 1;
                }
                if !o1 {
                    s += self.sky.peek()[fi + U] as i32;
                    wa += self.warm.peek()[fi + U] as i32;
                    c += self.cool.peek()[fi + U] as i32;
                    n += 1;
                }
                if !o2 {
                    s += self.sky.peek()[fi + Vv] as i32;
                    wa += self.warm.peek()[fi + Vv] as i32;
                    c += self.cool.peek()[fi + Vv] as i32;
                    n += 1;
                }
                if !o3 {
                    s += self.sky.peek()[fi + U + Vv] as i32;
                    wa += self.warm.peek()[fi + U + Vv] as i32;
                    c += self.cool.peek()[fi + U + Vv] as i32;
                    n += 1;
                }
                let k: f64 = 1. / (max(n, 1) * 15) as f64;
                let ao: f64 = 1. - 0.17 * ((if o1 { 1 } else { 0 }) + (if o2 { 1 } else { 0 }) + (if o3 { 1 } else { 0 })) as f64;
                aos.set(q, ao);
                p.set(q, self.V(x as f64 + self.co[0], y as f64 + self.co[1], z as f64 + self.co[2], MeshWriter::st().DIR[f][0] as f64,
                    MeshWriter::st().DIR[f][1] as f64, MeshWriter::st().DIR[f][2] as f64, if glass { MeshWriter::F_CUT } else { MeshWriter::F_BLOCK }, col, em,
                    la, if glass { 0 } else { edge }, s as f64 * k, wa as f64 * k, c as f64 * k, ao, Mesher::tu(q + turn & 3, flip), Mesher::tv(q + turn & 3)));
            }
            if f == 2 && id == Blocks::GRASS && self.R.peek()[i] as i32 != Blocks::MOWN && nb & 255 != Props::RUG && seed != 0
                && Blocks::st().KV[nb] as i32 != Blocks::K_FLUID as i32 {
                self.gq.need(4);
                for q in 0..4 { self.gq.a.get().set(self.gq.n.inc(), p[q]); }
            }
            if aos[0] + aos[2] >= aos[1] + aos[3] { self.quad(p[0], p[1], p[2], p[3]); } else { self.quad(p[1], p[2], p[3], p[0]); }
        }
        self.cur.set(o.clone());
    }
    /// Do all cells in front of a block face lie in the dark? i is the cell in front of it.
    pub fn unlit(&self, i: i32, f: i32) -> bool {
        let a: i32 = if f < 2 { 1 } else { Blocks::H };
        let b: i32 = if f < 4 { Mesher::RZ } else { 1 };
        self.sky.peek()[i] as i32 | self.sky.peek()[i + a] as i32 | self.sky.peek()[i - a] as i32 | self.sky.peek()[i
            + b] as i32 | self.sky.peek()[i - b] as i32 | self.sky.peek()[i + a + b] as i32 | self.sky.peek()[i + a - b] as i32 | self.sky.peek()[i - a
            + b] as i32 | self.sky.peek()[i - a - b] as i32 == 0
    }
    /// Where the dark parts are left out, black panes close the holes through which one would look into nothing.
    pub fn plugs(&self) {
        self.lw.set(self.lc.put(0.));
        self.ls.set(1_f64 / 255.);
        for z in 0..Blocks::CS {
            for x in 0..Blocks::CS {
                let b: i32 = Blocks::H * (Mesher::P + x + Mesher::RS * (Mesher::P + z));
                let t: i32 = min(Blocks::H - 2, self.top[Mesher::P + x + Mesher::RS * (Mesher::P + z)] + 1);
                for y in 1..=t {
                    let i: i32 = b + y;
                    if self.sky.peek()[i] as i32 <= 0 || self.sky.peek()[i] as i32 > 4 || Blocks::st().LOP[self.R.peek()[i] as i32 & 0xffff] { continue; }
                    for f in 0..6 {
                        let j: i32 = i + Mesher::st().N6[f];
                        if self.sky.peek()[j] as i32 != 0 || Blocks::st().LOP[self.R.peek()[j] as i32 & 0xffff] { continue; }
                        let q: Arr<i32> = Arr::<i32>::new(4);
                        for k in 0..4 {
                            MeshWriter::corner(f, (if k == 1 || k == 2 { 1 } else { 0 }) as f64, (if k > 1 { 1 } else { 0 }) as f64, &self.co);
                            q.set(k, self.V(x as f64 + self.co[0], y as f64 + self.co[1], z as f64 + self.co[2], -MeshWriter::st().DIR[f][0] as f64,
                                -MeshWriter::st().DIR[f][1] as f64, -MeshWriter::st().DIR[f][2] as f64, MeshWriter::F_PLAIN, 0x101010, 0., 0, 0, self.ls.get(),
                                0., 0., 1., 0., 0.));
                        }
                        self.quad(q[0], q[3], q[2], q[1]);
                    }
                }
            }
        }
    }
    pub fn tu(q: i32, flip: bool) -> f64 { (if (q == 1 || q == 2) != flip { 1 } else { 0 }) as f64 }
    pub fn tv(q: i32) -> f64 { (if q > 1 { 0 } else { 1 }) as f64 }
    /// far.rs does the same: change both. A coarse tile of distant land with n by n cells. step 4: single trees, step 16: a card per tree crown, step 64: only
    /// colours.
    pub fn lod(&self, x0: i32, z0: i32, step: i32, n: i32, trees: bool) -> Ref<MeshData> {
        if Core::st().on.get() {
            if self.rust.peek().is_null() { self.rust.set(core::Builder::new()); }
            let m: Ref<MeshData> = self.rust.peek().far(&self.gen_, x0, z0, step, n, trees);
            if !m.is_null() { return m; }
        }
        let S: i32 = n + 3;
        if self.lod_c.peek().len() < S * S {
            self.lod_c.set(Arr::<Ref<gen_::Col>>::new(S * S));
            {
                let mut i: i32 = 0;
                while i < self.lod_c.peek().len() {
                    self.lod_c.get().set(i, gen_::Col::new());
                    i += 1;
                }
            }
        }
        let at: Arr<f64> = Gen::places(S * S);
        for j in 0..S {
            for i in 0..S {
                at.set((i + j * S) * 2, (x0 + (i - 1) * step) as f64);
                at.set((i + j * S) * 2 + 1, (z0 + (j - 1) * step) as f64);
            }
        }
        self.gen_.columns(S * S, self.lod_c.peek(), step <= 16);
        for j in 0..S {
            for i in 0..S {
                let o: Ref<gen_::Col> = self.lod_c.peek()[i + j * S].clone();
                if step > 16 { Gen::dry(&o); }
                if o.edge.get() < step as f64 * 0.55 && Mesher::stream(&o, step) { o.h.set(min(o.h.get(), o.near.get() - 0.5)); }
            }
        }
        self.parts.set(false);
        self.begin((if n * step <= 260 { 240 } else if n * step <= 1030 { 60 } else { 15 }) as f32);
        let sink: f64 = if step > 16 { 5. } else if step > 4 { 1.2 } else { 0.3 };
        for j in 0..=n {
            for i in 0..=n {
                let k: i32 = i + 1 + (j + 1) * S;
                let o: Ref<gen_::Col> = self.lod_c.peek()[k].clone();
                let sx: f64 = (self.lod_c.peek()[k + 1].h.get() - self.lod_c.peek()[k - 1].h.get()) / (2 * step) as f64;
                let sz: f64 = (self.lod_c.peek()[k + S].h.get() - self.lod_c.peek()[k - S].h.get()) / (2 * step) as f64;
                let L: f64 = (1. + sx * sx + sz * sz).sqrt();
                let ny: f64 = 1. / L;
                let t: i32 = self.gen_.cover(&o, ny * (if step > 16 { 0.86 } else if step > 4 { 0.92 } else { 1. }), o.h.get(), (x0 + i * step) as f64, (z0
                    + j * step) as f64);
                let M: Arr<i32> = Blocks::st().MAT[t].clone();
                let mut r: f64 = M[0] as f64;
                let mut gg: f64 = M[1] as f64;
                let mut b: f64 = M[2] as f64;
                if t == Blocks::GRASS {
                    r = o.r.get();
                    gg = o.g.get();
                    b = o.b.get();
                }
                if step > 4 && t == Blocks::GRASS {
                    let f: f64 = Noise::clamp(o.tree.get() * (if step > 16 { 1.1 } else { 0.5 }), 0., 0.8) * (1. - o.mm.get());
                    let c: i32 = Blocks::st().LEAFC[Gen::leaf(&o)];
                    r += ((c >> 16 & 255) as f64 * 0.8 - r) * f;
                    gg += ((c >> 8 & 255) as f64 * 0.8 - gg) * f;
                    b += ((c & 255) as f64 * 0.8 - b) * f;
                }
                let W_: Arr<f32> = Blocks::st().SURF[t].clone();
                self.V((i * step) as f64, max(0., o.h.get() - (if o.h.get() > Blocks::SEA as f64 && o.h.get() < Blocks::SEA as f64 + sink + 0.3 { max(0.,
                    o.h.get() - Blocks::SEA as f64 - 0.3) } else { sink })), (j * step) as f64, -sx / L, ny, -sz / L, MeshWriter::F_GROUND, MeshWriter::rgb(r,
                    gg, b), 0., 0, MeshWriter::u8(W_[0] as f64) | MeshWriter::u8(W_[1] as f64) << 8 | MeshWriter::u8(W_[2] as f64) << 16 | MeshWriter::u8(self.gen_.white(&o, o.h.get(), (x0 + i * step) as f64, (z0 + j * step) as f64) as f32 as f64) << 24, 1., 0., 0., 1., 0., 0.);
            }
        }
        for j in 0_i32..n {
            for i in 0_i32..n {
                let a: i32 = i + j * (n + 1);
                let b: i32 = a + n + 1;
                // cut each square along its flatter diagonal, so ridges and cliff edges stay straight instead of turning into teeth
                let k0: i32 = i + 1 + (j + 1) * S;
                let d1: f64 = (self.lod_c.peek()[k0].h.get() - self.lod_c.peek()[k0 + S + 1].h.get()).abs();
                let d2: f64 = (self.lod_c.peek()[k0 + 1].h.get() - self.lod_c.peek()[k0 + S].h.get()).abs();
                if d2 < d1 || d1 == d2 && i + j & 1 != 0 {
                    self.tri(a, b, a + 1);
                    self.tri(a + 1, b, b + 1);
                } else {
                    self.tri(a, b, b + 1);
                    self.tri(a, b + 1, a + 1);
                }
            }
        }
        self.cur.set(self.wi.clone());
        let wy: f64 = Blocks::SEA as f64 - 0.14;
        for j in 0..n {
            {
                let mut i: i32 = 0;
                while i < n {
                    'c3: {
                        if !self.sea(i, j, S) { break 'c3; }
                        let i0: i32 = i;
                        while i + 1 < n && self.sea(i + 1, j, S) { i += 1; }
                        let a: i32 = self.far((i0 * step) as f64, wy, ((j + 1) * step) as f64, &Ref::NULL);
                        self.far(((i + 1) * step) as f64, wy, ((j + 1) * step) as f64, &Ref::NULL);
                        self.far(((i + 1) * step) as f64, wy, (j * step) as f64, &Ref::NULL);
                        self.far((i0 * step) as f64, wy, (j * step) as f64, &Ref::NULL);
                        self.quad(a, a + 1, a + 2, a + 3);
                    }
                    i += 1;
                }
            }
        }
        if step <= 16 {
            for j in 0..n {
                for i in 0..n {
                    // rivers and lakes: the land around them cuts out their shape
                    let mut ref_: f64 = 0.;
                    let mut any: bool = false;
                    for q in 0..4 {
                        let o: Ref<gen_::Col> = self.lod_c.peek()[i + 1 + (q & 1) + (j + 1 + (q >> 1)) * S].clone();
                        if o.near.get() < Blocks::SEA as f64 || !Mesher::stream(&o, step) { continue; }
                        ref_ = max(ref_, o.near.get());
                        any |= o.wl.get() >= 0. || o.edge.get() < step as f64 * 0.55;
                    }
                    if !any { continue; }
                    let a: i32 = self.v.n.get() / 7;
                    for q in 0..4 {
                        let di: i32 = if q == 1 || q == 2 { 1 } else { 0 };
                        let dj: i32 = if q < 2 { 1 } else { 0 };
                        let o: Ref<gen_::Col> = self.lod_c.peek()[i + 1 + di + (j + 1 + dj) * S].clone();
                        self.far(((i + di) * step) as f64, (if o.near.get() >= Blocks::SEA as f64 && Mesher::stream(&o,
                            step) { o.near.get() } else { ref_ }) - 0.04, ((j + dj) * step) as f64, &o);
                    }
                    self.quad(a, a + 1, a + 2, a + 3);
                }
            }
        }
        self.cur.set(self.si.clone());
        if step == 16 {
            for j in 0..n {
                for i in 0..n {
                    // far woods: one or two cards per crown
                    let o: Ref<gen_::Col> = self.lod_c.peek()[i + 1 + (j + 1) * S].clone();
                    if o.h.get() < (Blocks::SEA + 2) as f64 || o.edge.get() < (if self.gen_.S.ecology.get() { 2 } else { 14 }) as f64
                        || o.mm.get() > 0.5 { continue; }
                    if self.gen_.S.ecology.get() && (o.tree.get() <= 0. || o.surface_bio.get() == 4 || o.surface_bio.get() == Gen::BADLANDS
                        || o.surface_bio.get() == Gen::GLADE) { continue; }
                    let c: i32 = Gen::leaf(&o);
                    let pine: bool = c == Blocks::L_PINE;
                    let many: f64 = min(3., o.tree.get() * 2.6);
                    let X: i32 = x0 + i * step;
                    let Z: i32 = z0 + j * step;
                    for q in 0..3 {
                        if self.N.hash(X + q, Z, 77) > many - q as f64 { break; }
                        let u: f64 = self.N.hash(X, Z + q, 78);
                        let w: f64 = self.N.hash(X + q, Z, 79);
                        let y: f64 = (o.h.get() * (1. - u) + self.lod_c.peek()[i + 2 + (j + 1) * S].h.get() * u) * (1. - w) + (self.lod_c.peek()[i + 1 + (j
                            + 2) * S].h.get() * (1. - u) + self.lod_c.peek()[i + 2 + (j + 2) * S].h.get() * u) * w - 1.;
                        let mut tall: f64 = 0.8 + 0.5 * self.N.hash(X, Z, 80 + q);
                        if self.gen_.S.ecology.get() {
                            tall *= (if o.surface_bio.get() == 7 || o.surface_bio.get() == 29 { 0.73 } else if o.surface_bio.get() == Gen::ELDER { 1.75 } else if o.surface_bio.get() == 6 { 1.38 } else { 1. }) * (1. - 0.26 * o.exposure.get());
                        }
                        let m: i32 = if pine { 3 } else { 2 };
                        for k in 0..m {
                            let f: f64 = k as f64 / m as f64;
                            self.leaf((i as f64 + u) * step as f64 + (if pine { 0. } else { (k as f64 - 0.5) * 3. }), y + (if pine { 3.5
                                + (k * 4) as f64 } else { 5.2 + k as f64 * 1.3 }) * tall, (j as f64 + w) * step as f64
                                + (if pine { 0. } else { (k as f64 - 0.5) * 2.2 }), (k as f64 - 0.5) * 0.5, 0.8, 0.25, self.N.hash(X, Z + k, q),
                                if self.gen_.snow_tree(&o, X as f64, Z as f64) { Mesher::snowy(self.leaf_color(c, X, Z, k), 0.68
                                + 0.22 * f) } else { self.leaf_color(c, X, Z, k) },
                                if pine { Blocks::X_NEEDLE } else if c == Blocks::L_CHERRY { Blocks::X_BLOSSOM } else { Blocks::X_LEAF },
                                (if pine { 5.6 - k as f64 * 1.5 } else { 5.6 }) * min(1., tall), 1., 0., 0., 0.8 + 0.2 * f);
                        }
                    }
                }
            }
        }
        if trees {
            let c: i32 = n * step / 16;
            let cx0: i32 = floor_div(x0, 16);
            let cz0: i32 = floor_div(z0, 16);
            for q in 0..c * c {
                for t in self.gen_.trees_for(cx0 + q % c, cz0 + q / c).iter() {
                    let s: Arr<f64> = Mesher::st().LT.get(&t.t.get());
                    if s.is_null() { continue; }
                    let pine: bool = t.t.peek().equals(&s!("pine"));
                    let m: i32 = if pine { 5 } else { 6 };
                    let la: i32 = if pine { Blocks::X_NEEDLE } else if t.t.peek().equals(&s!("cherry")) { Blocks::X_BLOSSOM } else { Blocks::X_LEAF };
                    for k in 0..m {
                        let a: f64 = k as f64 * 2.4 + t.seed.get() as f64;
                        let f: f64 = k as f64 / m as f64;
                        let mut dx: f64 = Default::default();
                        let mut dy: f64 = Default::default();
                        let mut dz: f64 = Default::default();
                        let mut sz: f64 = Default::default();
                        if pine {
                            dx = hpcore::exact::cos(a) * 0.4;
                            dz = hpcore::exact::sin(a) * 0.4;
                            dy = 2.5 + f * 11.;
                            sz = 5.4 * (1. - f * 0.72);
                        } else {
                            dx = if k > 0 { hpcore::exact::cos(a) * s[1] * 0.62 } else { 0. };
                            dz = if k > 0 { hpcore::exact::sin(a) * s[1] * 0.62 } else { 0. };
                            dy = s[2] - 1.4 + (k % 3) as f64 * 0.9;
                            sz = s[1] * 1.45;
                        }
                        if t.height.get() > 0 {
                            dy = if pine { 2. + f * t.height.get() as f64 } else { (t.height.get() + 1) as f64 - (1. - f) * max(1.,
                                t.height.get() as f64 * 0.27) };
                            let scale: f64 = t.crown.get() / s[1];
                            dx *= scale;
                            dz *= scale;
                            sz *= if pine { scale } else { 0.77 * scale };
                        }
                        self.leaf((t.x.get() - x0) as f64 + 0.5 + dx, t.y.get() as f64 + dy, (t.z.get() - z0) as f64 + 0.5 + dz,
                            if pine { hpcore::exact::cos(a) * 0.7 } else { dx / s[1] }, 0.75, if pine { hpcore::exact::sin(a) * 0.7 } else { dz / s[1] },
                            self.N.hash(t.x.get(), t.z.get(), k), if t.snowy.get() { Mesher::snowy(self.leaf_color(s[0] as i32, t.x.get(), t.z.get(), k), 0.65
                            + 0.30 * f) } else { self.leaf_color(s[0] as i32, t.x.get(), t.z.get(), k) }, la, min(sz, 6.), 1., 0., 0., 0.8 + 0.2 * f);
                    }
                }
            }
        }
        self.finish()
    }
    pub fn stream(o: &Ref<gen_::Col>, step: i32) -> bool { o.ww.get() > (if step > 4 { 2.4 } else { 0. }) }
    pub fn sea(&self, i: i32, j: i32, S: i32) -> bool {
        for q in 0..4 {
            if self.lod_c.peek()[i + 1 + (q & 1) + (j + 1 + (q >> 1)) * S].h.get() < Blocks::SEA as f64 + 0.4 { return true; }
        }
        false
    }
    pub fn far(&self, x: f64, y: f64, z: f64, o: &Ref<gen_::Col>) -> i32 {
        self.V(x, y, z, 0., 1., 0., MeshWriter::F_WATER, 0xffffff, if o.is_null() { 0. } else { o.foam.get() * 0.7 }, 0, 0, 1., 0., 0., 1.,
            if o.is_null() { 0. } else { 1. + o.fx.get() * 0.2 }, if o.is_null() { 0. } else { 1. + o.fz.get() * 0.2 })
    }
}

