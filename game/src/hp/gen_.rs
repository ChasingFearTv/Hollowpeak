#[allow(unused_imports)]
use crate::prelude::*;

/// World generation: Minecraft-style layers (climate, continents, erosion, peaks, caves, ores, features) over a smooth density field.
#[derive(Default)]
#[repr(C)]
pub struct Gen {
    pub S: Fin<Ref<Shared>>,
    pub N: Fin<Ref<Noise>>,
    pub rivers: Fin<Ref<Rivers>>,
    pub isles: Fin<Ref<Isles>>,
    pub craters: Fin<Ref<Craters>>,
    pub w: Fin<Arr<f64>>,
    pub t_c: Fin<Ref<Col>>,
    pub t_c2: Fin<Ref<Col>>,
    pub c_c: Fin<Ref<Col>>,
    pub cols: Fin<Arr<Ref<Col>>>,
    pub lat: Fin<Arr<Arr<f64>>>,
    pub filler: Var<Ref<core::Filler>>,
    pub shade: Var<Arr<f32>>,
    pub lock_: Monitor,
}
impl rt::Obj for Gen {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 235, name: "hp.Gen", above: &[] };
    const WATCHED: bool = true;
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.S, to);
        rt::cycles::see(&self.N, to);
        rt::cycles::see(&self.rivers, to);
        rt::cycles::see(&self.isles, to);
        rt::cycles::see(&self.craters, to);
        rt::cycles::see(&self.w, to);
        rt::cycles::see(&self.t_c, to);
        rt::cycles::see(&self.t_c2, to);
        rt::cycles::see(&self.c_c, to);
        rt::cycles::see(&self.cols, to);
        rt::cycles::see(&self.lat, to);
        rt::cycles::see(&self.filler, to);
        rt::cycles::see(&self.shade, to);
    }
}
/// What all of `Gen` share.
#[derive(Default)]
pub struct GenStatics {
    pub BIOMES: Fin<Arr<Str>>,
    /// Climate of each biome: temperature, humidity, variety, ground colour r g b, tree density, how much variety counts.
    pub BIO: Fin<Arr<Arr<f64>>>,
    /// Biome number of each climate row (later additions continue after the fixed special biomes).
    pub ID: Fin<Arr<i32>>,
    /// Shape of the land in each climate: height above the coast, then the size of broad, middle and small swells in metres, share of highland terraces.
    pub SHAPE: Fin<Arr<Arr<f64>>>,
    pub NONE_: Fin<Any>,
    /// Each thread's places and answers.
    pub ROOM: Fin<Local<Ref<core::Room>>>,
    pub FC: Fin<Arr<i32>>,
    pub KINDS: Fin<Arr<Arr<i32>>>,
}
static GEN_STATICS: rt::shared::Statics<GenStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Gen {
    pub const MARSH: i32 = 14;
    pub const MOOR: i32 = 15;
    pub const ELDER: i32 = 16;
    pub const BADLANDS: i32 = 17;
    pub const GLADE: i32 = 18;
    pub const FIELDS: i32 = 19;
    // ------------------------------------------------------------ great chasms that open into a glowing hollow
    pub const CHC: i32 = 520;
    // ------------------------------------------------------------ chunk generation
    pub const LN: i32 = Blocks::CS / 4 + 1;
    pub const LY: i32 = Blocks::H / 4 + 2;
    #[inline]
    pub fn st() -> &'static GenStatics { GEN_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static GenStatics) {
        Fin::init(&st.BIOMES, arr![s!("Verdant Meadow"), s!("Whisperwood"), s!("Amber Woods"), s!("Blossom Vale"), s!("Sunscar Desert"), s!("Golden Steppe"),
            s!("Mistfern Jungle"), s!("Frostfell"), s!("Pinewatch"), s!("Skyreach Peaks"), s!("Azure Coast"), s!("Deep Hollow"), s!("Caverns"), s!("Sky Isle"),
            s!("Mirefen Marsh"), s!("Heatherfell Moor"), s!("Elderwood"), s!("Painted Badlands"), s!("Shimmercap Glade"), s!("Sunpetal Fields"),
            s!("Ruins of Caldris"), s!("Gloam Barrows"), s!("Dawnspire Gardens"), s!("March of the Keep"), s!("Glassroot Basin"), s!("Cinder March"),
            s!("Moonlit Sanctuary"), s!("Briar Court"), s!("Ivory Reach"), s!("Frostveil Steps"), s!("Saffron Bazaar")]);
        Fin::init(&st.BIO, arr![arr![0.05, -0.12, -0.12, 122., 156., 78., 0.09, 0.6], arr![0., 0.42, -0.30, 92., 138., 74., 0.8, 0.6], arr![-0.22, 0.06, 0.50,
            198., 150., 78., 0.62, 0.6], arr![0.20, 0.36, 0.46, 132., 170., 106., 0.42, 0.6], arr![0.86, -0.52, -0.20, 206., 180., 96., 0.05, 0.25], arr![0.46,
            -0.10, -0.32, 194., 170., 96., 0.10, 0.3], arr![0.62, 0.56, 0., 78., 140., 68., 0.95, 0.1], arr![-0.82, -0.20, 0., 150., 176., 136., 0.06, 0.1],
            arr![-0.50, 0.36, -0.16, 84., 144., 92., 0.7, 0.25], arr![0.26, 0.68, -0.52, 116., 128., 74., 0.24, 0.6], arr![-0.40, -0.26, 0.12, 134., 136., 88.,
            0.05, 0.4], arr![-0.14, 0.66, 0.12, 84., 126., 70., 0.62, 0.5], arr![0.62, -0.44, 0.56, 176., 140., 92., 0.04, 0.5], arr![0.08, 0.62, 0.86, 92.,
            150., 122., 0.10, 0.7], arr![0.18, -0.32, 0.52, 138., 166., 84., 0.06, 0.6], arr![0.10, -0.04, 0.24, 133., 134., 93., 0.025, 0.75], arr![-0.31,
            0.22, -0.54, 70., 65., 89., 0.17, 0.48], arr![0.35, 0.12, 0.1, 186., 208., 115., 0.16, 0.6], arr![-0.22, -0.09, -0.09, 99., 153., 85., 0.12, 0.65],
            arr![-0.38, 0.54, 0.49, 78., 170., 162., 0.06, 0.6], arr![0.53, -0.34, 0.08, 146., 83., 61., 0.04, 0.45], arr![0.03, 0.28, -0.76, 100., 129., 179.,
            0.23, 0.5], arr![0.43, 0.55, -0.35, 97., 80., 99., 0.57, 0.55], arr![0.46, -0.05, 0.58, 199., 182., 142., 0.04, 0.6], arr![-0.68, 0.18, 0.39, 167.,
            195., 204., 0.09, 0.4], arr![0.72, 0.07, -0.2, 199., 151., 77., 0.07, 0.4]]);
        Fin::init(&st.ID, arr![0, 1, 2, 3, 4, 5, 6, 7, 8, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30]);
        Fin::init(&st.SHAPE, arr![arr![2., 5., 1.6, 0.35, 0.06], arr![5., 8., 3., 0.5, 0.10], arr![9., 10., 3.6, 0.55, 0.25], arr![4., 7., 2.4, 0.4, 0.10],
            arr![4., 4., 0.6, 0.2, 0.], arr![4., 4.5, 1.1, 0.3, 0.04], arr![8., 12., 5., 0.7, 0.25], arr![5., 5., 1.4, 0.4, 0.05], arr![14., 14., 4.4, 0.6,
            0.5], arr![-6.3, 0.9, 0.9, 0.55, 0.], arr![27., 12., 3.6, 0.6, 0.9], arr![10., 9., 3.4, 0.6, 0.12], arr![9., 4., 1.8, 0.5, 0.], arr![1., 5., 2.2,
            0.45, 0.1], arr![4., 7., 1., 0.25, 0.], arr![5., 4., 1., 0.28, 0.15], arr![10., 8., 3., 0.5, 0.52], arr![3., 5., 1., 0.22, 0.08], arr![7., 7., 2.,
            0.35, 0.32], arr![1., 5., 1., 0.38, 0.], arr![16., 12., 5., 0.66, 0.64], arr![4., 6., 2., 0.4, 0.04], arr![9., 7., 2., 0.55, 0.17], arr![13., 8.,
            2., 0.45, 0.37], arr![19., 9., 2., 0.5, 0.7], arr![6., 4., 1., 0.28, 0.08]]);
        Fin::init(&st.NONE_, Any::fresh());
        Fin::init(&st.ROOM, Local::with(fun!(move || core::Room::new())));
        Fin::init(&st.FC, arr![900, 170, 210, 240, 900, Dungeon::CELL, Dungeon::CAVES, Summit::CELL, Place::CELL, Lair::CELL, Deepwell::CELL, 820, 1180, 1060,
            570, 1060]);
        Fin::init(&st.KINDS, arr![arr![0, 1], arr![0, 1, 2], arr![0, 1, 3, 4], arr![0, 1, 2, 3, 4]]);
    }
    pub fn new(s: &Ref<Shared>) -> Ref<Gen> {
        let it = Ref::<Gen>::alloc(); it.construct(s); it
    }
    pub fn construct(&self, s: &Ref<Shared>) {
        Fin::init(&self.craters, Craters::new(&me(self)));
        Fin::init(&self.w, Arr::<f64>::new(Gen::st().BIO.len()));
        Fin::init(&self.t_c, Col::new());
        Fin::init(&self.t_c2, Col::new());
        Fin::init(&self.c_c, Col::new());
        Fin::init(&self.cols, Arr::<Ref<Col>>::new(34 * 34));
        Fin::init(&self.lat, Arr::<Arr<f64>>::new(4));
        Fin::init(&self.S, s.clone());
        Fin::init(&self.N, s.n.clone());
        Fin::init(&self.rivers, Rivers::new(&me(self), &s.rivers));
        Fin::init(&self.isles, Isles::new(&me(self)));
        for i in 0..self.cols.len() { self.cols.set(i, Col::new()); }
    }
    pub fn new_2(s: &Ref<Shared>, light: bool) -> Ref<Gen> {
        let it = Ref::<Gen>::alloc(); it.construct_2(s, light); it
    }
    pub fn construct_2(&self, s: &Ref<Shared>, light: bool) {
        Fin::init(&self.craters, Craters::new(&me(self)));
        Fin::init(&self.w, Arr::<f64>::new(Gen::st().BIO.len()));
        Fin::init(&self.t_c, Col::new());
        Fin::init(&self.t_c2, Col::new());
        Fin::init(&self.c_c, Col::new());
        Fin::init(&self.cols, Arr::<Ref<Col>>::new(34 * 34));
        Fin::init(&self.lat, Arr::<Arr<f64>>::new(4));
        Fin::init(&self.S, s.clone());
        Fin::init(&self.N, s.n.clone());
        Fin::init(&self.rivers, Rivers::new(&me(self), &s.rivers));
        Fin::init(&self.isles, Isles::new(&me(self)));
    }
    /// Leaf colour seen from far away.
    pub fn leaf(o: &Ref<Col>) -> i32 {
        if !o.habitat.peek().is_null() { return Ecology::leaf(&Ecology::species(o, 0.4, false)); }
        if o.mm.get() > 0.3 { Blocks::L_PINE } else {
            match o.surface_bio.get() {
                2 => { Blocks::L_AUTUMN }
                3 => { Blocks::L_CHERRY }
                7 | 8 | Gen::MOOR => { Blocks::L_PINE }
                5 => { Blocks::L_ACACIA }
                6 => { Blocks::L_JUNGLE }
                Gen::MARSH => { Blocks::L_WILLOW }
                Gen::ELDER => { Blocks::L_ELDER }
                _ => { Blocks::L_OAK }
            }
        }
    }
    /// World data shared by every generator thread.
    pub fn spacing(&self) -> i32 { if self.S.frontier.get() { 570 } else { 900 } }
    /// How far the ground of a town may reach beyond the cell its middle lies in.
    pub fn town_reach(&self) -> i32 { if self.S.wilds.get() { 215 } else { 120 } }
    // ------------------------------------------------------------ climate and height
    /// The finished land at a point, with rivers and lakes worked in.
    pub fn column(&self, x: f64, z: f64, o: &Ref<Col>) -> Ref<Col> {
        if Core::st().on.get() && self.in_rust(x, z, o, true) { return o.clone(); }
        self.land_in_java(x, z, o);
        self.water_in_java(x, z, o)
    }
    /// The land as it would be without any fresh water.
    pub fn land(&self, x: f64, z: f64, o: &Ref<Col>) -> Ref<Col> {
        if Core::st().on.get() && self.in_rust(x, z, o, false) { o.clone() } else { self.land_in_java(x, z, o) }
    }
    /// Works rivers, lakes and their banks into the land.
    pub fn water_in_java(&self, x: f64, z: f64, o: &Ref<Col>) -> Ref<Col> {
        if o.land.get() > 0.02 { self.rivers.shape(x, z, o); } else { Gen::dry(o); }
        if self.S.ecology.get() { Ecology::banks(o, self.S.wilds.get()); }
        o.clone()
    }
    pub fn in_rust(&self, x: f64, z: f64, o: &Ref<Col>, water: bool) -> bool {
        let r: Ref<core::Room> = Gen::st().ROOM.get();
        if r.places.peek().len() < 2 { r.places.set(Arr::<f64>::new(2)); }
        r.places.peek().set(0, x);
        r.places.peek().set(1, z);
        if !r.columns(&self.S, 1, water) { return false; }
        self.read(o, r.found.peek(), 0, water);
        true
    }
    /// Where the places for columns go, x and z of each.
    pub fn places(n: i32) -> Arr<f64> {
        let r: Ref<core::Room> = Gen::st().ROOM.get();
        if r.places.peek().len() < n * 2 { r.places.set(Arr::<f64>::new(n * 2)); }
        r.places.get()
    }
    /// column() for the first n of the places, or land() when there should be no water.
    pub fn columns(&self, n: i32, o: &Arr<Ref<Col>>, water: bool) {
        let r: Ref<core::Room> = Gen::st().ROOM.get();
        if Core::st().on.get() && r.columns(&self.S, n, water) {
            for i in 0..n { self.read(&o[i], r.found.peek(), i * Core::COLUMN, water); }
            return;
        }
        let p: Arr<f64> = r.places.get().copy_of(n * 2);
        for i in 0..n {
            self.land_in_java(p[i * 2], p[i * 2 + 1], &o[i]);
            if water { self.water_in_java(p[i * 2], p[i * 2 + 1], &o[i]); }
        }
    }
    /// One column from Rust, see Col.numbers in world.rs.
    pub fn read(&self, c: &Ref<Col>, f: &Arr<f64>, k: i32, water: bool) {
        c.h.set(f[k]);
        c.mm.set(f[k + 1]);
        c.T.set(f[k + 2]);
        c.Hu.set(f[k + 3]);
        c.V.set(f[k + 4]);
        c.wd.set(f[k + 5]);
        c.land.set(f[k + 6]);
        c.r.set(f[k + 7]);
        c.g.set(f[k + 8]);
        c.b.set(f[k + 9]);
        c.bio.set(f[k + 10] as i32);
        c.surface_bio.set(f[k + 11] as i32);
        let h: i32 = f[k + 12] as i32;
        c.habitat.set(if h < 0 { Ref::NULL } else { Ecology::of(h) });
        if h >= 0 {
            c.moisture.set(f[k + 13]);
            c.patch.set(f[k + 14]);
            c.bank.set(f[k + 15]);
            c.exposure.set(f[k + 16]);
        }
        c.tree.set(f[k + 17]);
        c.river.set(f[k + 18]);
        if water {
            c.wl.set(f[k + 19]);
            c.fall.set(f[k + 20]);
            c.edge.set(f[k + 21]);
            c.fx.set(f[k + 22]);
            c.fz.set(f[k + 23]);
            c.foam.set(f[k + 24]);
            c.near.set(f[k + 25]);
            c.ww.set(f[k + 26]);
            c.scar.set(f[k + 27]);
        }
    }
    pub fn dry(o: &Ref<Col>) {
        o.scar.set(0.);
        o.wl.set(-1.);
        o.edge.set(99.);
        o.fall.set(o.fx.put(o.fz.put(o.foam.put(o.near.put(o.ww.put(0.))))));
    }
    /// A mountain ridge with a slightly rounded crest.
    pub fn crest(n: f64, round: f64) -> f64 { 1. - (n * n + round).sqrt() + round.sqrt() * 0.5 }
    /// The land as it would be without any fresh water. land.rs does the same: change both.
    pub fn land_in_java(&self, x: f64, z: f64, o: &Ref<Col>) -> Ref<Col> {
        let N: Ref<Noise> = self.N.clone();
        let wx: f64 = x + 38. * N.n2(x * 0.0041 + 3.1, z * 0.0041);
        let wz: f64 = z + 38. * N.n2(x * 0.0041, z * 0.0041 + 9.7);
        let c: f64 = self.S.planet.coast(x, z, wx, wz);
        let L: Lands = self.S.style.get();
        // mountains stand in long ranges with foothills; most of the land lies between them
        let land: f64 = Noise::ss(-0.10, 0.12, c);
        let rg: f64 = 1. - (N.n2(wx * 0.00023 + 300., wz * 0.00023 - 120.) + 0.10 * N.n2(wx * 0.0016, wz * 0.0016 + 77.)).abs();
        let where_: f64 = Noise::ss(-0.06, 0.24, N.n2(x * 0.00036 + 71., z * 0.00036 + 23.)) * Noise::ss(0.02, 0.28, c);
        let wide: f64 = rg + 0.07 * N.n2(wx * 0.0011 - 55., wz * 0.0011 + 8.);
        let mm: f64 = Noise::ss(0.40 + L.ranges.get() * 0.8, 0.97 + L.ranges.get() * 0.2, wide) * where_;
        let foot: f64 = Noise::ss(0.22 + L.ranges.get() * 0.8, 0.66 + L.ranges.get() * 0.5, wide) * where_;
        let climate: f64 = if self.S.frontier.get() { 2.15 } else { 1. };
        let mut bx: f64 = x;
        let mut bz: f64 = z;
        if self.S.vast.get() {
            bx = 0.322 * x + 92. * N.n2(x * 0.00012 + 520., z * 0.00012 - 310.);
            bz = 0.322 * z + 92. * N.n2(x * 0.00012 - 730., z * 0.00012 + 640.);
        }
        // broad() of land.rs
        let mut T: f64 = Noise::clamp((N.n2(bx * 0.00056 * climate + 100., bz * 0.00056 * climate) * 0.88 + N.n2(bx * 0.0036, bz * 0.0036
            + 50.) * 0.09) * 1.22, -1., 1.);
        let mut Hu: f64 = Noise::clamp((N.n2(bx * 0.00064 * climate - 60., bz * 0.00064 * climate + 210.) * 0.88 + N.n2(bx * 0.004 + 31.,
            bz * 0.004) * 0.09) * 1.22 + 0.10, -1., 1.);
        let mut V: f64 = Noise::clamp((N.n2(bx * 0.00078 * climate + 410., bz * 0.00078 * climate + 77.) * 0.88 + N.n2(bx * 0.0044 + 5., bz * 0.0044
            + 8.) * 0.09) * 1.4, -1., 1.);
        T = Noise::clamp(L.t0.get() + (T + 0.38 * hpcore::exact::sin(z * 1.047e-4)) * L.t1.get(), -1., 1.);
        Hu = Noise::clamp(L.h0.get() + Hu * L.h1.get(), -1., 1.);
        V = Noise::clamp(L.v0.get() + V * L.v1.get(), -1., 1.);
        // colder towards the north (-z), hotter towards the south
        let mut sw: f64 = 0.;
        let mut best: f64 = -1.;
        let mut r: f64 = 0.;
        let mut g: f64 = 0.;
        let mut b: f64 = 0.;
        let mut tr: f64 = 0.;
        let mut lift: f64 = 0.;
        let mut a1: f64 = 0.;
        let mut a2: f64 = 0.;
        let mut a3: f64 = 0.;
        let mut hi: f64 = 0.;
        let mut second: f64 = -1.;
        let mut bi: i32 = 0;
        let mut other: i32 = 0;
        {
            let mut i: i32 = 0;
            while i < (if self.S.frontier.get() { Gen::st().BIO.len() } else { 15 }) {
                let q: Arr<f64> = Gen::st().BIO[i].clone();
                let f: Arr<f64> = Gen::st().SHAPE[i].clone();
                let dt: f64 = T - q[0];
                let dh: f64 = Hu - q[1];
                let dv: f64 = V - q[2];
                let e: f64 = hpcore::exact::exp(-17. * (dt * dt + dh * dh * 0.85 + dv * dv * q[7])) + 1e-9;
                self.w.set(i, e);
                sw += e;
                if e > best {
                    second = best;
                    other = bi;
                    best = e;
                    bi = i;
                } else if e > second {
                    second = e;
                    other = i;
                }
                r += q[3] * e;
                g += q[4] * e;
                b += q[5] * e;
                tr += q[6] * e;
                lift += f[0] * e;
                a1 += f[1] * e;
                a2 += f[2] * e;
                a3 += f[3] * e;
                hi += f[4] * e;
                i += 1;
            }
        }
        // Mix the two closest climates in continuous patches. The sign depends on
        // their fixed IDs so the pattern continues when the two trade places.
        o.surface_bio.set(Gen::st().ID[bi]);
        let gap: f64 = (best - second) / (best + second);
        if gap < 0.64 {
            let patch: f64 = 0.53 * N.n2(x * 0.046 + 113., z * 0.046 - 61.) + 0.26 * N.n2(x * 0.151 - 32., z * 0.151 + 17.) + 0.16 * N.n2(x * 0.44 + 47.,
                z * 0.44);
            if (if bi < other { patch } else { -patch }) > gap { o.surface_bio.set(Gen::st().ID[other]); }
        }
        bi = Gen::st().ID[bi];
        r /= sw;
        g /= sw;
        b /= sw;
        tr /= sw;
        lift /= sw;
        a1 /= sw;
        a2 /= sw;
        a3 /= sw;
        hi /= sw;
        a1 *= L.swell.get();
        a2 *= L.swell.get();
        tr *= L.trees.get();
        let wb: f64 = self.w[12] / sw;
        let dune: f64 = self.w[4] / sw;
        let wd: f64 = wb + dune;
        let marsh: f64 = self.w[9] / sw;
        let swell: f64 = (N.n2(wx * 0.0023, wz * 0.0023) * 1.7 * a1 + N.n2(wx * 0.0095, wz * 0.0095 + 40.) * 1.25 * a2 + N.n2(x * 0.042, z * 0.042) * 1.4 * a3
            + N.n2(x * 0.11, z * 0.11 + 9.) * 0.22) * Noise::ss(0., 0.3, c);
        let mut h: f64 = (Blocks::SEA + 7) as f64 + lift * Noise::ss(0.02, 0.34, c) + swell + 6. * Noise::ss(0.2, 0.8, c) * (1. - marsh) + foot * (7.
            + 9. * N.n2(wx * 0.0056 + 21., wz * 0.0056));
        if mm > 0. {
            // a broad body with long main ridges; side ridges run down from them and fade out towards the blunt summits
            let ux: f64 = x + 64. * N.n2(x * 0.0017 + 17., z * 0.0017) + 7. * N.n2(x * 0.0075, z * 0.0075 + 51.);
            let uz: f64 = z + 64. * N.n2(x * 0.0017, z * 0.0017 - 29.) + 7. * N.n2(x * 0.0075 + 51., z * 0.0075);
            let mut a: f64 = Gen::crest(N.n2(ux * 0.0011 + 11., uz * 0.0011), 0.022);
            let mut d: f64 = Gen::crest(N.n2(ux * 0.0031, uz * 0.0031 + 5.), 0.036);
            let e: f64 = Gen::crest(N.n2(ux * 0.0096 + 60., uz * 0.0096), 0.040);
            let k: f64 = N.n2(ux * 0.026 + 7., uz * 0.026 - 3.);
            a *= a;
            d *= d;
            let tall: f64 = 0.46 + 0.70 * Noise::ss(-0.35, 0.30, N.n2(x * 0.00041 - 90., z * 0.00041 + 140.));
            let top: f64 = Noise::ss(0.50, 0.90, a);
            let saddle: f64 = N.n2(wx * 0.0023 + 33., wz * 0.0023 - 71.);
            // some ranges are giants, others only rocky hills
            let mut v: f64 = 0.15 + a * (0.54 + 0.20 * saddle) + d * (0.09 + 0.15 * a) * (1. - 0.55 * top) + e * (0.045 + 0.04 * a) * (1. - 0.90 * top)
                + k * 0.014 * (1. - 0.8 * top);
            if v > 0.56 { v = 0.56 + 0.36 * (1. - hpcore::exact::exp((0.56 - v) / 0.36)); }
            let sh: f64 = N.n2(ux * 0.0047 - 13., uz * 0.0047 + 88.);
            h += mm * (18. + 400. * L.tall.get() * tall * v + (Noise::ss(0.02, 0.22, sh) * 26. + Noise::ss(0.30, 0.50, sh) * 24.) * tall * (1. - top * 0.8));
            // shoulders with cliffs below them
        }
        let p: f64 = N.n2(wx * 0.0038 - 40., wz * 0.0038 + 12.);
        let pm: f64 = Noise::ss(-0.2, 0.15, N.n2(x * 0.0016 + 9., z * 0.0016 - 31.));
        h += (Noise::ss(0.10, 0.21, p) * 13. + Noise::ss(0.38, 0.48, p) * 13.) * pm * land * (1. - mm * 0.95) * max(hi, foot * 0.45);
        if wd > 0.02 {
            let du: f64 = 1. - N.n2(wx * 0.014, wz * 0.009).abs();
            let q: f64 = N.n2(wx * 0.0055 + 70., wz * 0.0055);
            h += (du * du * 9. * dune + (Noise::ss(0.02, 0.09, q) * 24. + Noise::ss(0.24, 0.30, q) * 20. + Noise::ss(0.42, 0.47, q) * 14.) * wb) * land;
        }
        let river: f64 = 0.;
        h = Noise::lerp(if c > -0.1 { (Blocks::SEA - 7) as f64 } else {
            (Blocks::SEA - 7) as f64 - 22. * Noise::ss(-0.1, -0.6, c) - 30. * Noise::ss(-0.5, -1.3, c) + (5. * N.n2(x * 0.006, z * 0.006 + 33.)
                + 2. * N.n2(x * 0.03, z * 0.03)) * Noise::ss(-0.1, -0.5, c)
        }, h, land);
        if marsh > 0.25 {
            let low: f64 = Blocks::SEA as f64 + 1.1 + 2.7 * N.n2(x * 0.021 + 61., z * 0.021) + 1.3 * N.n2(x * 0.057, z * 0.057 - 44.);
            h = Noise::lerp(h, min(h, low), Noise::ss(0.25, 0.65, marsh) * land * (1. - foot) * 0.92);
        }
        // wetland: pools between low banks
        if self.S.wilds.get() {
            let glass: f64 = self.w[19] / sw;
            let frost: f64 = self.w[24] / sw;
            let level: f64 = land * (1. - foot) * (1. - mm);
            if glass > 0.28 { h = Ecology::basin(&N, x, z, h, Noise::ss(0.28, 0.68, glass) * level); }
            if frost > 0.28 { h = Ecology::benches(&N, x, z, h, Noise::ss(0.28, 0.62, frost) * land * (1. - mm)); }
        }
        if h > 440. { h = 440. + (h - 440.) * 0.30; }
        let al: f64 = mm * 0.7;
        r = Noise::lerp(r, 112., al);
        g = Noise::lerp(g, 156., al);
        b = Noise::lerp(b, 80., al);
        let pt: f64 = N.n2(x * 0.021, z * 0.021) * 0.07 + N.n2(x * 0.006 + 9., z * 0.006) * 0.08;
        r *= 1. + pt * 1.2;
        g *= 1. + pt * 0.5;
        b *= 1. - pt;
        o.h.set(h);
        o.mm.set(mm);
        o.T.set(T);
        o.Hu.set(Hu);
        o.V.set(V);
        o.bio.set(bi);
        o.wd.set(wd);
        o.land.set(land);
        o.river.set(river);
        o.r.set(Noise::clamp(r, 0., 255.));
        o.g.set(Noise::clamp(g, 0., 255.));
        o.b.set(Noise::clamp(b, 0., 255.));
        self.settle(o, N.n2(x * 0.013 + 88., z * 0.013), pt, tr);
        o.clone()
    }
    /// Habitat and woods, from the numbers of land().
    pub fn settle(&self, o: &Ref<Col>, field: f64, pt: f64, tr: f64) {
        let L: Lands = self.S.style.get();
        if self.S.ecology.get() {
            let row: i32 = if o.surface_bio.get() < 9 { o.surface_bio.get() } else { o.surface_bio.get() - 5 };
            Ecology::climate(o, field, pt, Gen::st().BIO[row][6] * L.trees.get(), tr, L.trees.get(), self.S.wilds.get());
        } else {
            o.habitat.set(Ref::NULL);
            o.tree.set(tr * Noise::ss(-0.35, 0.3, field) * 1.25);
        }
    }
    pub fn over(&self, x: f64, y: f64, z: f64) -> f64 {
        self.N.n3(x * 0.023, y * 0.031, z * 0.023) * 0.84 + self.N.n3(x * 0.062, y * 0.075, z * 0.062) * 0.13
    }
    /// Craggy detail of rock faces in metres: upright cracked columns broken by ledges.
    pub fn crag(&self, x: f64, y: f64, z: f64) -> f64 {
        let a: f64 = self.N.n3(x * 0.105, y * 0.022, z * 0.105).abs();
        let b: f64 = self.N.n3(x * 0.21 + 40., y * 0.060, z * 0.21).abs();
        let w: f64 = self.N.n3(x * 0.019, y * 0.013, z * 0.019 + 70.);
        let ly: f64 = (y + 9. * w) * (0.135 + 0.02 * w);
        let f: f64 = ly - ly.floor();
        let on: f64 = Noise::ss(-0.12, 0.30, self.N.n3(x * 0.027 + 140., y * 0.031, z * 0.027));
        // ledges only here and there
        (0.30 - min(a, 0.42)) * 3.4 + (0.20 - min(b, 0.32)) * 1.5 + (Noise::ss(0., 0.22, f) - f) * 1.5 * on
    }
    pub fn chasm(&self, gx: i32, gz: i32) -> Arr<f64> {
        let o: Any = self.S.chasms.compute_if_absent(Chunk::key(gx, gz), |&k: &i64| {
            let k = Some(k);
            let g: Ref<Gen> = Gen::new_2(&self.S, true);
            if self.N.hash(gx, gz, 91) < 0.5 {
                for t in 0..6 {
                    let x: f64 = ((gx as f64 + 0.15 + 0.7 * self.N.hash(gx, gz, 92 + t * 3)) * Gen::CHC as f64).floor();
                    let z: f64 = ((gz as f64 + 0.15 + 0.7 * self.N.hash(gx, gz, 93 + t * 3)) * Gen::CHC as f64).floor();
                    if x * x + z * z < 8100. { continue; }
                    let c: Ref<Col> = g.column(x, z, &g.c_c);
                    if c.h.get() > (Blocks::SEA + 9) as f64 && c.mm.get() < 0.4 && c.edge.get() > 52. { return Any::of(arr![x, z, 8. + 4. * self.N.hash(gx, gz,
                        94), c.h.get()]); }
                }
            }
            return Gen::st().NONE_.clone();
        });
        if o == Gen::st().NONE_ { Arr::NULL } else { o.take::<Arr<f64>>() }
    }
    pub fn chasms_near(&self, x: f64, z: f64, rad: f64) -> List<Arr<f64>> {
        let out: List<Arr<f64>> = List::new();
        {
            let mut i: i32 = ((x - rad) / Gen::CHC as f64).floor() as i32;
            while i as f64 <= ((x + rad) / Gen::CHC as f64).floor() {
                {
                    let mut j: i32 = ((z - rad) / Gen::CHC as f64).floor() as i32;
                    while j as f64 <= ((z + rad) / Gen::CHC as f64).floor() {
                        let q: Arr<f64> = self.chasm(i, j);
                        if !q.is_null() && hypot(q[0] - x, q[1] - z) < rad { out.add(q.clone()); }
                        j += 1;
                    }
                }
                i += 1;
            }
        }
        out
    }
    pub fn chasm_d(&self, x: f64, y: f64, z: f64, c: &Arr<f64>) -> f64 {
        let dx: f64 = x - c[0];
        let dz: f64 = z - c[1];
        let dd: f64 = (dx * dx + dz * dz).sqrt();
        if dd > 64. { return 99.; }
        let wob: f64 = self.N.n3(x * 0.06, y * 0.05, z * 0.06) * 2.6;
        let mut d: f64 = 99.;
        if y > 54. { d = dd - (c[2] + wob + Noise::ss((Blocks::SEA + 5) as f64, (Blocks::SEA + 34) as f64, y) * 3.); }
        let ey: f64 = (y - 64.) / (if y > 64. { 22 } else { 17 }) as f64;
        let er: f64 = dd / 46.;
        let e: f64 = (er * er + ey * ey).sqrt();
        min(d, (e - 1.) * 14. + wob * 1.6)
    }
    // ------------------------------------------------------------ caves: big chambers plus winding tunnels
    pub fn cave_att(&self, o: &Ref<Col>, x: f64, z: f64, y: f64) -> f64 {
        let dep: f64 = o.h.get() - y;
        if o.edge.get() < 9. { return Noise::ss(7., 17., dep); }
        if o.h.get() > (Blocks::SEA + 9) as f64 && (o.mm.get() > 0.3 || self.N.n2(x * 0.008 + 500., z * 0.008) > 0.12) { return 1.; }
        if o.h.get() < (Blocks::SEA + 5) as f64 { Noise::ss(7., 17., dep) } else { Noise::ss(3., 12., dep) }
    }
    /// rock is 1 in the heart of a mountain: chambers go as high there as the rock does. halls widens whole regions into connected systems.
    pub fn cave_combine(t1: f64, t2: f64, cv: f64, y: f64, dep: f64, att: f64, rock: f64, halls: f64) -> f64 {
        let r: f64 = (t1 * t1 + t2 * t2).sqrt();
        let dc: f64 = (r - 0.125 * att * Noise::ss(3., 8., y)) * 21. + (1. - att) * 8.;
        let thr: f64 = 0.40 + (1. - Noise::ss(6., 22., y)) * 0.5 + Noise::ss((Blocks::SEA - 6) as f64, (Blocks::SEA + 60) as f64,
            y) * (0.32 - 0.26 * rock * Noise::ss(14., 34., dep)) - halls * Noise::ss(20., 40., dep) + (1. - Noise::ss(7., 20., dep)) * 1.2;
        min(dc, (thr - cv) * 24.)
    }
    pub fn cave_d(&self, o: &Ref<Col>, x: f64, y: f64, z: f64) -> f64 {
        Gen::cave_combine(self.N.n3(x * 0.0155, y * 0.023, z * 0.0155), self.N.n3(x * 0.0155 + 200., y * 0.023, z * 0.0155), self.N.n3(x * 0.011, y * 0.019,
            z * 0.011 + 90.) * 0.75 + self.N.n3(x * 0.03, y * 0.038, z * 0.03) * 0.3, y, o.h.get() - y, self.cave_att(o, x, z, y), Noise::ss(0.25, 0.5,
            o.mm.get()), self.halls(x, z))
    }
    /// Here and there the chambers under the land run together into one great system.
    pub fn halls(&self, x: f64, z: f64) -> f64 { 0.11 * Noise::ss(0.12, 0.45, self.N.n2(x * 0.0031 + 90., z * 0.0031 - 40.)) }
    /// How deep in the snow a place lies, for land seen from afar: 0 forty metres below the snow line or lower, one half at the line, 1 far above it or in
    /// lands that are always white.
    pub fn white(&self, o: &Ref<Col>, y: f64, x: f64, z: f64) -> f64 {
        if self.S.ecology.get() { return Ecology::snow(o, y, self.N.n2(x * 0.09, z * 0.09), self.S.wilds.get()); }
        if o.scar.get() > 0.5 || y < (Blocks::SEA + 2) as f64 || o.surface_bio.get() == 4 || o.surface_bio.get() == Gen::BADLANDS && y < (Blocks::SEA
            + 172) as f64 + o.T.get() * 62. { return 0.; }
        if o.surface_bio.get() == 7 || o.surface_bio.get() == 29 { return 1.; }
        Noise::clamp(0.5 + (y - ((Blocks::SEA + 172) as f64 + o.T.get() * 62. + self.N.n2(x * 0.09, z * 0.09) * 12.)) / 80., 0., 1.)
    }
    pub fn sea_ice(&self, o: &Ref<Col>, x: f64, z: f64) -> bool {
        if !self.S.ecology.get() { return o.T.get() < -0.62 && o.bio.get() == 7; }
        if o.T.get() > -0.49 || o.wl.get() >= 0. { return false; }
        let shelf: f64 = 0.075 * self.N.n2(x * 0.037 - 61., z * 0.037) + 0.032 * self.N.n2(x * 0.146, z * 0.146 + 13.);
        o.T.get() + shelf < -0.62 && (o.surface_bio.get() == 7 || o.surface_bio.get() == 29)
    }
    pub fn snow_tree(&self, o: &Ref<Col>, x: f64, z: f64) -> bool {
        if self.S.ecology.get() { return self.white(o, o.h.get(), x, z) > 0.52; }
        o.bio.get() == 7 || o.bio.get() == 29 || self.cover(o, 1., o.h.get(), x, z) == Blocks::SNOW
    }
    pub fn cover(&self, o: &Ref<Col>, ny: f64, y: f64, x: f64, z: f64) -> i32 {
        let nn: f64 = self.N.n2(x * 0.09, z * 0.09);
        let snow: f64 = (Blocks::SEA + 172) as f64 + o.T.get() * 62. + nn * 12.;
        if self.S.ecology.get() { return Ecology::surface(o, ny, y, nn, self.S.wilds.get()); }
        if o.scar.get() > 0.5 { return if nn > 0.1 { Blocks::SLATE } else { Blocks::STONE }; }
        if ny < 0.56 + nn * 0.06 {
            return if y > snow && ny > 0.4 { Blocks::SNOW } else if o.wd.get() + nn * 0.10 + self.N.n2(x * 0.021 + 40.,
                z * 0.021) * 0.16 > 0.3 { Blocks::REDROCK } else { Blocks::STONE };
        }
        if o.edge.get() < 0.8 && y > Blocks::SEA as f64 - 0.5 {
            return if o.foam.get() > 0.5 || o.mm.get() > 0.15 { Blocks::STONE } else if nn > 0.3 { Blocks::CLAY } else if nn < -0.3
                && o.wd.get() < 0.2 { Blocks::STONE } else { Blocks::SAND };
        }
        if y < (Blocks::SEA - 1) as f64 {
            return if o.surface_bio.get() == Gen::MARSH { if nn > 0.1 { Blocks::CLAY } else { Blocks::DIRT } } else if nn > 0.35 { Blocks::CLAY } else { Blocks::SAND };
        }
        if y < Blocks::SEA as f64 + 1.6 && (o.land.get() < 0.98 || o.wd.get() > 0.2) { return Blocks::SAND; }
        if o.surface_bio.get() == 4 { return Blocks::SAND; }
        if o.surface_bio.get() == Gen::BADLANDS {
            let q: f64 = self.N.n2(x * 0.019 + 7., z * 0.019);
            return if q > 0.16 { Blocks::REDROCK } else if q > -0.10 { Blocks::SAND } else { Blocks::GRASS };
        }
        if y > snow { return Blocks::SNOW; }
        if (o.surface_bio.get() == Gen::ELDER || o.surface_bio.get() == Gen::GLADE) && o.mm.get() < 0.45 && self.N.n2(x * 0.05, z * 0.05
            + 9.) > 0.30 { return Blocks::MOSS; }
        if o.surface_bio.get() == 25 && nn > -0.12 { return Blocks::REDROCK; }
        if o.surface_bio.get() == 30 && nn > 0.03 { return Blocks::SAND; }
        if o.surface_bio.get() == 29 { return Blocks::SNOW; }
        if o.surface_bio.get() == Gen::MOOR && nn > 0.34 { return Blocks::STONE; }
        if o.surface_bio.get() == 7 || o.surface_bio.get() == 8 && self.N.n2(x * 0.03, z * 0.03) + nn * 0.3 > 0.28 { return Blocks::SNOW; }
        Blocks::GRASS
    }
    // ------------------------------------------------------------ trees
    pub fn trees_for(&self, cx: i32, cz: i32) -> List<Ref<Tree>> {
        // 16-block cells
        if !self.S.ecology.get() { return self.candidates(cx, cz); }
        let key: i64 = Chunk::key(cx, cz);
        let mut done: List<Ref<Tree>> = self.S.trees.get(&key);
        if !done.is_null() { return done; }
        // Compare against raw neighbours, never recursively against their survivors.
        // Eviction or a concurrent rebuild cannot change a candidate's priority.
        let local: List<Ref<Tree>> = self.candidates(cx, cz);
        let winners: List<Ref<Tree>> = List::new();
        for t in local.iter() {
            let mut win: bool = true;
            let halo: i32 = Grove::halo(&t);
            let left: i32 = floor_div(t.x.get() - halo, 16);
            let right: i32 = floor_div(t.x.get() + halo, 16);
            let top: i32 = floor_div(t.z.get() - halo, 16);
            let bottom: i32 = floor_div(t.z.get() + halo, 16);
            'l1: for j in top..=bottom {
                for i in left..=right {
                    for q in (if i == cx && j == cz { local.clone() } else { self.candidates(i, j) }).iter() {
                        if Grove::beats(&q, &t) {
                            win = false;
                            break 'l1;
                        }
                    }
                }
            }
            if win { winners.add(t.clone()); }
        }
        done = List::copy_all(&winners);
        if self.S.trees.size() > 48000 { self.S.trees.clear(); }
        self.S.trees.put_quiet(key, done.clone());
        done
    }
    pub fn candidates(&self, cx: i32, cz: i32) -> List<Ref<Tree>> {
        let cache: Map<i64, List<Ref<Tree>>> = if self.S.ecology.get() { self.S.candidates.clone() } else { self.S.trees.clone() };
        let key: i64 = Chunk::key(cx, cz);
        let mut out: List<Ref<Tree>> = cache.get(&key);
        if !out.is_null() { return out; }
        out = List::new();
        let X0: i32 = cx * 16;
        let Z0: i32 = cz * 16;
        // Cells that are already wooded get up to eight more places, numbered below zero.
        {
            let mut turn: i32 = 0;
            'l2: while turn < (if self.S.wilds.get() { 18 } else { 10 }) {
                'c3: {
                    if turn == 10 && out.size() < 4 { break 'l2; }
                    let k: i32 = if turn < 10 { turn } else { 9 - turn };
                    let x: i32 = X0 + (self.N.hash(cx, cz, 300 + k) * 16.) as i32;
                    let z: i32 = Z0 + (self.N.hash(cx, cz, 330 + k) * 16.) as i32;
                    self.column(if self.S.ecology.get() { x as f64 + 0.5 } else { x as f64 }, if self.S.ecology.get() { z as f64 + 0.5 } else { z as f64 },
                        &self.t_c);
                    let h: f64 = self.t_c.h.get();
                    if h < Blocks::SEA as f64 + 1.1 || self.t_c.edge.get() < 1.6 { break 'c3; }
                    let roll: f64 = self.N.hash(cx, cz, 360 + k);
                    let mut prob: f64 = self.t_c.tree.get();
                    let beach: bool = h < Blocks::SEA as f64 + 2.6 && self.t_c.land.get() < 0.98;
                    if !self.S.ecology.get() && self.t_c.mm.get() > 0.25 {
                        prob = if h > (Blocks::SEA + 180) as f64 { 0. } else {
                            (if self.t_c.wd.get() < 0.3 { 0.34 } else { 0.07 }) * (1. - Noise::ss((Blocks::SEA + 100) as f64, (Blocks::SEA + 180) as f64, h))
                        };
                    }
                    if !self.S.ecology.get() && beach { prob = if self.t_c.T.get() > -0.1 { 0.16 } else { 0. }; }
                    if roll > prob { break 'c3; }
                    let s: f64 = hypot(self.column((x + 2) as f64, z as f64, &self.t_c2).h.get() - h, self.column(x as f64, (z + 2) as f64,
                        &self.t_c2).h.get() - h) / 2.;
                    if s > 0.75 { break 'c3; }
                    if !self.S.ecology.get() {
                        for q in out.iter() {
                            if (q.x.get() - x).abs() + (q.z.get() - z).abs() < (if q.t.peek().equals(&s!("giant"))
                                || q.t.peek().equals(&s!("shroom")) { 8 } else { 4 }) { break 'c3; }
                        }
                    }
                    let A: f64 = self.t_c.mm.get() * 5.5 + Noise::clamp(s - 0.7, 0., 1.2) * 4.;
                    let mut y: i32 = h.floor() as i32;
                    if A > 0.5 {
                        y = (h + A * 0.8).floor() as i32;
                        while y > Blocks::SEA && h - (y as f64 + 0.5) + A * self.over(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5) <= 0. { y -= 1; }
                    } else if (h - y as f64) < 0.5 { y -= 1; }
                    if self.cave_d(&self.t_c, x as f64 + 0.5, y as f64 - 0.5, z as f64 + 0.5) < 2.5 || self.isles.in_pool(x as f64, z as f64)
                        || !self.craters.near(x as f64, z as f64, 1.).is_null() { break 'c3; }
                    for c in self.chasms_near(x as f64, z as f64, 20.).iter() {
                        if hypot(c[0] - x as f64, c[1] - z as f64) < c[2] + 6. { break 'c3; }
                    }
                    if !self.doors_near(x as f64, z as f64, 17.).is_empty() { break 'c3; }
                    if !self.S.ecology.get() {
                        for f in self.features_near(x as f64, z as f64, 26., false).iter() {
                            if f.taken(x, z) { break 'c3; }
                        }
                    }
                    let r: f64 = self.N.hash(x, z, 17);
                    let t: Ref<Tree> = Tree::new();
                    t.x.set(x);
                    t.y.set(y);
                    t.z.set(z);
                    t.seed.set((r * 1e6) as i32 + k);
                    t.t.set(if self.S.ecology.get() { Ecology::species(&self.t_c, r,
                        self.S.wilds.get()) } else if beach { s!("palm") } else if self.t_c.mm.get() > 0.25 && self.t_c.wd.get() < 0.3 { s!("pine") } else {
                        match self.t_c.surface_bio.get() {
                            0 => { if r < 0.7 { s!("oak") } else { s!("birch") } }
                            1 => { if r < 0.62 { s!("oak") } else { s!("birch") } }
                            2 => { if r < 0.85 { s!("autumn") } else { s!("birch") } }
                            3 => { if r < 0.78 { s!("cherry") } else { s!("birch") } }
                            4 => { s!("cactus") }
                            5 => { s!("acacia") }
                            6 => { if r < 0.3 { s!("jungle") } else if r < 0.8 { s!("joak") } else { s!("palm") } }
                            Gen::MARSH => { if r < 0.82 { s!("willow") } else { s!("birch") } }
                            Gen::ELDER => { if r < 0.52 { s!("giant") } else if r < 0.8 { s!("joak") } else { s!("oak") } }
                            Gen::BADLANDS => { if r < 0.6 { s!("cactus") } else { s!("acacia") } }
                            Gen::GLADE => { if r < 0.8 { s!("shroom") } else { s!("birch") } }
                            Gen::FIELDS => { if r < 0.5 { s!("birch") } else if r < 0.85 { s!("oak") } else { s!("cherry") } }
                            _ => { s!("pine") }
                        }
                    });
                    t.snowy.set(self.snow_tree(&self.t_c, x as f64, z as f64));
                    if self.S.ecology.get() {
                        Grove::size(&t, self.t_c.surface_bio.get(), self.t_c.exposure.get(), &self.N, k, self.S.wilds.get());
                        if self.reserved(&t) { break 'c3; }
                    }
                    out.add(t.clone());
                }
                turn += 1;
            }
        }
        // boulders and bushes between the trees
        for k in 0_i32..4 {
            let x: i32 = X0 + (self.N.hash(cx, cz, 400 + k) * 16.) as i32;
            let z: i32 = Z0 + (self.N.hash(cx, cz, 420 + k) * 16.) as i32;
            self.column(if self.S.ecology.get() { x as f64 + 0.5 } else { x as f64 }, if self.S.ecology.get() { z as f64 + 0.5 } else { z as f64 }, &self.t_c);
            let h: f64 = self.t_c.h.get();
            if h < Blocks::SEA as f64 + 1.5 || self.t_c.edge.get() < (if k < 2 { 0.3 } else { 1. }) { continue; }
            let stone: bool = k < 2;
            let roll: f64 = self.N.hash(cx, cz, 440 + k);
            let mut prob: f64 = if stone {
                (match self.t_c.bio.get() {
                    Gen::MOOR => { 0.42 }
                    7 | 8 | 0 | Gen::BADLANDS => { 0.20 }
                    Gen::ELDER | 2 => { 0.15 }
                    4 | Gen::MARSH | Gen::FIELDS => { 0.05 }
                    _ => { 0.11 }
                }) + self.t_c.mm.get() * 0.3
            } else if self.t_c.bio.get() == 4 || self.t_c.bio.get() == 7 || self.t_c.mm.get() > 0.4 { 0. } else if self.t_c.bio.get() == Gen::BADLANDS { 0.04 } else { 0.10 + self.t_c.tree.get() * 0.34 };
            if self.S.ecology.get() && !stone {
                prob = match self.t_c.surface_bio.get() {
                    4 | 7 | 25 | 29 => { 0. }
                    27 => { 0.55 }
                    20 | 24 | 26 => { 0.16 }
                    28 | 30 => { 0.038 }
                    _ => { prob }
                };
            }
            if self.S.wilds.get() && !stone && prob > 0. { prob += 0.5 * self.t_c.tree.get() * max(0., 0.8 - self.t_c.tree.get()); }
            // scrub along the edges of the woods
            if roll > prob { continue; }
            let s: f64 = hypot(self.column((x + 2) as f64, z as f64, &self.t_c2).h.get() - h, self.column(x as f64, (z + 2) as f64,
                &self.t_c2).h.get() - h) / 2.;
            if s > 0.6 { continue; }
            let mut bad: bool = self.cave_d(&self.t_c, x as f64 + 0.5, h - 1.5, z as f64 + 0.5) < 2.5;
            if !self.S.ecology.get() {
                for q in out.iter() {
                    if (q.x.get() - x).abs() + (q.z.get() - z).abs() < (if stone { 5 } else { 3 }) { bad = true; }
                }
            }
            for c in self.chasms_near(x as f64, z as f64, 20.).iter() {
                if hypot(c[0] - x as f64, c[1] - z as f64) < c[2] + 6. { bad = true; }
            }
            if bad { continue; }
            if !self.doors_near(x as f64, z as f64, 17.).is_empty() { continue; }
            if !self.S.ecology.get() {
                for f in self.features_near(x as f64, z as f64, 26., false).iter() {
                    if f.taken(x, z) { bad = true; }
                }
            }
            if bad { continue; }
            let t: Ref<Tree> = Tree::new();
            t.x.set(x);
            t.y.set((h - 0.5).floor() as i32);
            t.z.set(z);
            t.seed.set((self.N.hash(x, z, 23) * 1e6) as i32 + k);
            t.t.set(if stone {
                if self.t_c.wd.get() > 0.3 { s!("redrock") } else if self.t_c.bio.get() == Gen::ELDER
                    || self.t_c.bio.get() == Gen::MARSH { s!("mossrock") } else { s!("rock") }
            } else {
                match self.t_c.bio.get() {
                    2 => { s!("bush_autumn") }
                    3 => { s!("bush_cherry") }
                    5 | Gen::BADLANDS => { s!("bush_acacia") }
                    6 | Gen::ELDER => { s!("bush_jungle") }
                    Gen::MARSH => { s!("bush_willow") }
                    _ => { s!("bush_oak") }
                }
            });
            if self.S.ecology.get() {
                if stone {
                    t.t.set(if self.t_c.habitat.peek().stone == Blocks::REDROCK { s!("redrock") } else if self.t_c.moisture.get() > 0.62 { s!("mossrock") } else { s!("rock") });
                } else {
                    t.t.set(match Ecology::leaf(&Ecology::species(&self.t_c, 0.38, self.S.wilds.get())) {
                        Blocks::L_CHERRY => { s!("bush_cherry") }
                        Blocks::L_AUTUMN => { s!("bush_autumn") }
                        Blocks::L_WILLOW => { s!("bush_willow") }
                        Blocks::L_JUNGLE | Blocks::L_ELDER => { s!("bush_jungle") }
                        Blocks::L_ACACIA => { s!("bush_acacia") }
                        _ => { s!("bush_oak") }
                    });
                }
                Grove::size(&t, self.t_c.surface_bio.get(), self.t_c.exposure.get(), &self.N, 10 + k, self.S.wilds.get());
                if self.reserved(&t) || self.isles.in_pool(x as f64, z as f64) || !self.craters.near(x as f64, z as f64,
                    t.reach.get() as f64).is_null() { continue; }
            }
            out.add(t.clone());
        }
        if self.S.ecology.get() { out = List::copy_all(&out); }
        if cache.size() > (if self.S.ecology.get() { 48000 } else { 60000 }) { cache.clear(); }
        cache.put_quiet(key, out.clone());
        out
    }
    pub fn reserved(&self, t: &Ref<Tree>) -> bool {
        Frontier::reserved(&me(self), t.x.get(), t.z.get(), t.reach.get()) || self.built(t.x.get(), t.z.get(), t.reach.get())
    }
    /// Does a building or a town keep a tree of this reach away?
    pub fn built(&self, x: i32, z: i32, r: i32) -> bool {
        for f in self.features_near(x as f64, z as f64, (r + 12) as f64, false).iter() {
            if f.town.peek().is_null() {
                if f.keep_clear.get() > 0. && hypot((x - f.x.get()) as f64, (z - f.z.get()) as f64) < f.keep_clear.get() + r as f64 { return true; }
                if x + r >= f.min_x.get() && x - r <= f.max_x.get() && z + r >= f.min_z.get() && z - r <= f.max_z.get() { return true; }
            } else {
                for i in x - r >> 1..=x + r >> 1 {
                    for j in z - r >> 1..=z + r >> 1 {
                        if f.busy.contains(&Settle::key(i, j)) { return true; }
                    }
                }
            }
        }
        false
    }
    pub fn blob(p: &Fun<dyn Fn(i32, i32, i32, i32)>, R: &Ref<noise::Rng>, cx: f64, cy: f64, cz: f64, rx: f64, ry: f64, id: i32) {
        let a: i32 = rx.ceil() as i32;
        let b: i32 = ry.ceil() as i32;
        let X: i32 = rt::names::round(cx) as i32;
        let Y: i32 = rt::names::round(cy) as i32;
        let Z: i32 = rt::names::round(cz) as i32;
        let ox: f64 = cx - X as f64;
        let oz: f64 = cz - Z as f64;
        for y in -b..=b {
            for z in -a..=a {
                for x in -a..=a {
                    let px: f64 = x as f64 + ox;
                    let pz: f64 = z as f64 + oz;
                    if (px * px + pz * pz) / (rx * rx) + (y * y) as f64 / (ry * ry) < 1. - R.next() * 0.22 { (p)(X + x, Y + y, Z + z, id); }
                }
            }
        }
    }
    pub fn branch(p: &Fun<dyn Fn(i32, i32, i32, i32)>, x: i32, y: i32, z: i32, dx: f64, dz: f64, n: i32, id: i32) -> Arr<i32> {
        let mut e: Arr<i32> = arr![x, y, z];
        for i in 1..=n {
            e = arr![x + rt::names::round(dx * i as f64) as i32, y + i, z + rt::names::round(dz * i as f64) as i32];
            (p)(e[0], e[1], e[2], id);
        }
        e
    }
    pub fn grow_tree(t: &Ref<Tree>, p: &Fun<dyn Fn(i32, i32, i32, i32)>) {
        if t.height.get() > 0 {
            Grove::grow(t, p);
            return;
        }
        let R: Ref<noise::Rng> = noise::Rng::new(t.seed.get() * 7919 + 13);
        let X: i32 = t.x.get();
        let Y: i32 = t.y.get() + 1;
        let Z: i32 = t.z.get();
        match t.t.get().as_str() {
            "rock" | "mossrock" | "redrock" => {
                // a few leaning, angular lumps half sunk into the soil
                let id: i32 = if t.t.peek().equals(&s!("rock")) { Blocks::STONE } else if t.t.peek().equals(&s!("redrock")) { Blocks::REDROCK } else { Blocks::MOSS };
                let n: i32 = 1 + R.set_next(3);
                let big: f64 = 1.1 + R.next() * R.next() * 2.6;
                let b: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(n);
                for i in 0..n {
                    let a: f64 = R.next() * 6.28;
                    let q: f64 = if i == 0 { 0. } else { big * (0.7 + R.next() * 0.5) };
                    let k: f64 = if i == 0 { 1. } else { 0.45 + R.next() * 0.3 };
                    b.set(i, arr![X as f64 + 0.5 + hpcore::exact::cos(a) * q, Y as f64 + big * (0.12 + R.next() * 0.3) * k, Z as f64 + 0.5
                        + hpcore::exact::sin(a) * q, big * k * (0.8 + R.next() * 0.5), big * k * (0.75 + R.next() * 0.5), big * k * (0.8 + R.next() * 0.5),
                        R.next() * 3., R.next() * 6.]);
                }
                let a: i32 = (big * 2.6).ceil() as i32;
                let up: i32 = (big * 1.9).ceil() as i32;
                for y in -up..=up {
                    for z in -a..=a {
                        for x in -a..=a {
                            let mut d: f64 = -9.;
                            for q in b.slice() {
                                let dx: f64 = (X + x) as f64 + 0.5 - q[0];
                                let dy: f64 = (Y + y) as f64 + 0.5 - q[1];
                                let dz: f64 = (Z + z) as f64 + 0.5 - q[2];
                                let c: f64 = hpcore::exact::cos(q[6]);
                                let s: f64 = hpcore::exact::sin(q[6]);
                                let px: f64 = (dx * c - dz * s) / q[3];
                                let pz: f64 = (dx * s + dz * c) / q[5];
                                let py: f64 = (dy + px * 0.3) / q[4];
                                let m: f64 = max(px.abs(), max(py.abs(), pz.abs()));
                                let e: f64 = (px * px + py * py + pz * pz).sqrt();
                                d = max(d, (1. - (m * 0.45 + e * 0.62)) * min(q[3], q[4]));
                            }
                            if d > -1. { crate::hand::dens(p, X + x, Y + y, Z + z, id, d); }
                        }
                    }
                }
            }
            "bush_oak" | "bush_autumn" | "bush_cherry" | "bush_acacia" | "bush_jungle" | "bush_willow" => {
                let leaf: i32 = match t.t.get().as_str() {
                    "bush_autumn" => { Blocks::L_AUTUMN }
                    "bush_cherry" => { Blocks::L_CHERRY }
                    "bush_acacia" => { Blocks::L_ACACIA }
                    "bush_jungle" => { Blocks::L_JUNGLE }
                    "bush_willow" => { Blocks::L_WILLOW }
                    _ => { Blocks::L_OAK }
                };
                Gen::blob(p, &R, X as f64, Y as f64, Z as f64, 1.3 + R.next() * 0.7, 1.1, leaf);
                if R.next() < 0.5 {
                    Gen::blob(p, &R, (X + 1 + R.set_next(2)) as f64, Y as f64 - 0.3, (Z + R.set_next(3) - 1) as f64, 1.1 + R.next() * 0.4, 1., leaf);
                }
                if R.next() < 0.25 { (p)(X, Y + 1, Z + 1, Blocks::BERRY); }
            }
            "willow" => {
                let h: i32 = 5 + R.set_next(3);
                let mut a: f64 = R.next() * 6.28;
                for i in -1..=h { (p)(X, Y + i, Z, Blocks::T_OAK); }
                Gen::blob(p, &R, X as f64, (Y + h + 1) as f64, Z as f64, 3.6, 1.7, Blocks::L_WILLOW);
                {
                    let mut i: i32 = 0;
                    while i < 3 {
                        let e: Arr<i32> = Gen::branch(p, X, Y + h - 2, Z, hpcore::exact::cos(a), hpcore::exact::sin(a), 2, Blocks::T_OAK);
                        Gen::blob(p, &R, e[0] as f64, (e[1] + 1) as f64, e[2] as f64, 2.5, 1.3, Blocks::L_WILLOW);
                        i += 1;
                        a += 2.1;
                    }
                }
                {
                    let mut i: i32 = 0;
                    while i < 22 {
                        let q: f64 = 2.7 + R.next() * 1.9;
                        let x: i32 = X + rt::names::round(hpcore::exact::cos(a) * q) as i32;
                        let z: i32 = Z + rt::names::round(hpcore::exact::sin(a) * q) as i32;
                        let n: i32 = 2 + R.set_next(4);
                        for y in 0..n { (p)(x, Y + h + 1 - y, z, Blocks::L_WILLOW); }
                        i += 1;
                        a += 0.2856;
                    }
                }
            }
            "giant" => {
                // towering old tree with buttress roots
                let h: i32 = 24 + R.set_next(11);
                let mut a: f64 = R.next() * 6.28;
                for i in -2_i32..=h {
                    for z in -1_i32..=1 {
                        for x in -1_i32..=1 {
                            if x == 0 && z == 0 || (i as f64) < h as f64 * 0.72 && x.abs() + z.abs() < 2 || i < 5 { (p)(X + x, Y + i, Z + z,
                                Blocks::T_JUNGLE); }
                        }
                    }
                }
                {
                    let mut i: i32 = 0;
                    while i < 5 {
                        for k in 1..=4 {
                            for y in -2..=4 - k {
                                (p)(X + rt::names::round(hpcore::exact::cos(a) * (k as f64 + 0.8)) as i32, Y + y, Z
                                    + rt::names::round(hpcore::exact::sin(a) * (k as f64 + 0.8)) as i32, Blocks::T_JUNGLE);
                            }
                        }
                        i += 1;
                        a += 1.257;
                    }
                }
                Gen::blob(p, &R, X as f64, (Y + h + 1) as f64, Z as f64, 4.6, 2.6, Blocks::L_ELDER);
                {
                    let mut i: i32 = 0;
                    while i < 7 {
                        let e: Arr<i32> = Gen::branch(p, X, Y + (h as f64 * 0.52) as i32 + i * (h / 16 + 1), Z, hpcore::exact::cos(a) * 1.2,
                            hpcore::exact::sin(a) * 1.2, 4, Blocks::T_JUNGLE);
                        Gen::blob(p, &R, e[0] as f64, (e[1] + 1) as f64, e[2] as f64, 3.9 - i as f64 * 0.12, 1.8, Blocks::L_ELDER);
                        i += 1;
                        a += 2.4;
                    }
                }
            }
            "shroom" => {
                // giant mushroom with a rounded cap
                let h: f64 = 5. + R.next() * 9.;
                let w: f64 = 2.6 + h * 0.26 + R.next();
                let th: f64 = 0.7 + h * 0.045;
                let lx: f64 = (R.next() - 0.5) * 2.4;
                let lz: f64 = (R.next() - 0.5) * 2.4;
                let a: i32 = w.ceil() as i32 + 3;
                {
                    let mut y: i32 = -2;
                    while y as f64 <= h + w {
                        for z in -a..=a {
                            for x in -a..=a {
                                let f: f64 = Noise::clamp((y as f64 + 0.5) / h, 0., 1.);
                                let cx: f64 = lx * f * f;
                                let cz: f64 = lz * f * f;
                                let q: f64 = hypot(x as f64 - cx, z as f64 - cz);
                                let stem: f64 = if y as f64 + 0.5 > h + 0.4 { -9. } else { th * (1.25 - 0.45 * f + 0.7 * hpcore::exact::exp(-max(0,
                                    y) as f64 * 0.9)) - q };
                                let u: f64 = (y as f64 + 0.5 - h) / (w * 0.62);
                                let e: f64 = (q * q / (w * w) + u * u).sqrt();
                                let cap: f64 = min((1. - e) * w * 0.62, y as f64 + 0.5 - h + 0.9 - q * q / (w * w) * 0.9);
                                let d: f64 = max(stem, cap);
                                if d > -1. {
                                    crate::hand::dens(p, X + x, Y + y, Z + z, if cap > stem { Blocks::CAPFLESH } else { Blocks::STEMFLESH }, d);
                                }
                            }
                        }
                        y += 1;
                    }
                }
            }
            "oak" | "autumn" | "joak" => {
                let h: i32 = 4 + R.set_next(3) + (if t.t.peek().equals(&s!("joak")) { 2 } else { 0 });
                let leaf: i32 = if t.t.peek().equals(&s!("oak")) { Blocks::L_OAK } else if t.t.peek().equals(&s!("autumn")) { Blocks::L_AUTUMN } else { Blocks::L_JUNGLE };
                Gen::blob(p, &R, X as f64, (Y + h + 1) as f64, Z as f64, 2.6 + R.next() * 0.7, 2.1, leaf);
                let n: i32 = 2 + R.set_next(2);
                let mut a: f64 = R.next() * 6.28;
                {
                    let mut i: i32 = 0;
                    while i < n {
                        let e: Arr<i32> = Gen::branch(p, X, Y + h - 2 + (i & 1), Z, hpcore::exact::cos(a) * 0.95, hpcore::exact::sin(a) * 0.95, 2,
                            Blocks::T_OAK);
                        Gen::blob(p, &R, e[0] as f64, (e[1] + 1) as f64, e[2] as f64, 1.9 + R.next() * 0.6, 1.6, leaf);
                        i += 1;
                        a += 6.28 / n as f64 + R.next() * 0.7;
                    }
                }
                for i in 0..=h { (p)(X, Y + i, Z, Blocks::T_OAK); }
            }
            "birch" => {
                let h: i32 = 7 + R.set_next(3);
                Gen::blob(p, &R, X as f64, (Y + h - 1) as f64, Z as f64, 1.9, 3.1, Blocks::L_BIRCH);
                Gen::blob(p, &R, (X + (if R.next() < 0.5 { 1 } else { -1 })) as f64, (Y + h - 3) as f64, (Z + (if R.next() < 0.5 { 1 } else { -1 })) as f64,
                    1.6, 1.4, Blocks::L_BIRCH);
                for i in 0..=h { (p)(X, Y + i, Z, Blocks::T_BIRCH); }
            }
            "pine" => {
                let h: i32 = 9 + R.set_next(7);
                let b0: i32 = 2 + R.set_next(2);
                for y in b0..=h + 1 {
                    let f: f64 = (y - b0) as f64 / (h + 1 - b0) as f64;
                    let saw: f64 = floor_mod(h - y, 3) as f64 / 3.;
                    let r: f64 = Noise::lerp(3.1, 0.7, f) * (0.62 + 0.5 * saw);
                    let a: i32 = r.ceil() as i32;
                    for z in -a..=a {
                        for x in -a..=a {
                            if ((x * x + z * z) as f64) < r * r + 0.3 { (p)(X + x, Y + y, Z + z, Blocks::L_PINE); }
                        }
                    }
                }
                (p)(X, Y + h + 2, Z, Blocks::L_PINE);
                for i in 0..=h { (p)(X, Y + i, Z, Blocks::T_PINE); }
            }
            "cherry" => {
                let h: i32 = 3 + R.set_next(2);
                let mut a: f64 = R.next() * 6.28;
                {
                    let mut i: i32 = 0;
                    while i < 3 {
                        let e: Arr<i32> = Gen::branch(p, X, Y + h - 1, Z, hpcore::exact::cos(a), hpcore::exact::sin(a), 2 + (i & 1), Blocks::T_CHERRY);
                        Gen::blob(p, &R, e[0] as f64, (e[1] + 1) as f64, e[2] as f64, 2.7 + R.next() * 0.6, 1.5, Blocks::L_CHERRY);
                        i += 1;
                        a += 2.1 + R.next() * 0.4;
                    }
                }
                Gen::blob(p, &R, X as f64, (Y + h + 3) as f64, Z as f64, 2.8, 1.6, Blocks::L_CHERRY);
                for i in 0..=h + 1 { (p)(X, Y + i, Z, Blocks::T_CHERRY); }
            }
            "acacia" => {
                let h: i32 = 4 + R.set_next(2);
                let a: f64 = R.next() * 6.28;
                for i in 0..=h { (p)(X, Y + i, Z, Blocks::T_OAK); }
                let mut e: Arr<i32> = Gen::branch(p, X, Y + h, Z, hpcore::exact::cos(a), hpcore::exact::sin(a), 2, Blocks::T_OAK);
                Gen::blob(p, &R, e[0] as f64, (e[1] + 1) as f64, e[2] as f64, 3.6, 1.05, Blocks::L_ACACIA);
                e = Gen::branch(p, X, Y + h - 2, Z, -hpcore::exact::cos(a), -hpcore::exact::sin(a), 2, Blocks::T_OAK);
                Gen::blob(p, &R, e[0] as f64, (e[1] + 1) as f64, e[2] as f64, 2.4, 1., Blocks::L_ACACIA);
            }
            "jungle" => {
                let h: i32 = 13 + R.set_next(7);
                Gen::blob(p, &R, X as f64 + 0.4, (Y + h + 1) as f64, Z as f64 + 0.4, 4.6, 2.1, Blocks::L_JUNGLE);
                let mut a: f64 = R.next() * 6.28;
                {
                    let mut i: i32 = 0;
                    while i < 3 {
                        let e: Arr<i32> = Gen::branch(p, X, Y + h - 6 + i * 2, Z, hpcore::exact::cos(a), hpcore::exact::sin(a), 3, Blocks::T_JUNGLE);
                        Gen::blob(p, &R, e[0] as f64, (e[1] + 1) as f64, e[2] as f64, 2.7, 1.5, Blocks::L_JUNGLE);
                        i += 1;
                        a += 2.1;
                    }
                }
                for i in -1..=h {
                    (p)(X, Y + i, Z, Blocks::T_JUNGLE);
                    (p)(X + 1, Y + i, Z, Blocks::T_JUNGLE);
                    (p)(X, Y + i, Z + 1, Blocks::T_JUNGLE);
                    (p)(X + 1, Y + i, Z + 1, Blocks::T_JUNGLE);
                }
            }
            "palm" => {
                let h: i32 = 6 + R.set_next(3);
                let mut x: i32 = X;
                let mut z: i32 = Z;
                let a: f64 = R.next() * 6.28;
                let k: f64 = 1. + R.next() * 1.6;
                for i in 0..=h {
                    let f: f64 = i as f64 / h as f64;
                    x = X + rt::names::round(hpcore::exact::cos(a) * k * f * f) as i32;
                    z = Z + rt::names::round(hpcore::exact::sin(a) * k * f * f) as i32;
                    (p)(x, Y + i, z, Blocks::T_PALM);
                }
                (p)(x, Y + h + 1, z, Blocks::PALMTOP);
            }
            "cactus" => {
                let h: i32 = 2 + R.set_next(3);
                for i in 0..h { (p)(X, Y + i, Z, Blocks::CACTUS); }
                if h > 2 {
                    let d: i32 = if R.next() < 0.5 { 1 } else { -1 };
                    let ax: bool = R.next() < 0.5;
                    for i in 1..3 { (p)(if ax { X + d } else { X }, Y + i, if ax { Z } else { Z + d }, Blocks::CACTUS); }
                }
            }
            _ => {}
        }
    }
    // cell size per feature type: 11 and 12 are the dungeons and shelters of realms, 13 its ruined settlements, 14 its trails and 15 the roads to the ruins
    /// The plan of a deep place, by its kind.
    pub fn plan(kind: i32) -> i32 { if kind < 3 { 4 + kind } else { 8 + kind } }
    /// Distance to the nearest river or lake.
    pub fn dry_2(&self, x: f64, z: f64) -> f64 { self.column(x, z, &self.c_c).edge.get() }
    pub fn ground_y(&self, x: f64, z: f64) -> i32 { (self.column(x, z, &self.c_c).h.get() - 0.5).floor() as i32 }
    /// Nothing big stands here.
    pub fn clear(&self, x: f64, z: f64, rad: f64) -> bool {
        self.features_near(x, z, rad, false).is_empty() && self.doors_near(x, z, rad + 20.).is_empty()
    }
    pub fn features_near(&self, x: f64, z: f64, rad: f64, deep: bool) -> List<Ref<Feature>> {
        if self.S.bare.get() { return List::new(); }
        let mut out: List<Ref<Feature>> = List::NULL;
        if deep {
            for s in self.deep_near(x, z, rad + self.deep_reach() as f64).iter() {
                let f: Ref<Feature> = self.deep_feature(&s);
                if !f.is_null() && x + rad >= f.min_x.get() as f64 && x - rad <= f.max_x.get() as f64 && z + rad >= f.min_z.get() as f64
                    && z - rad <= f.max_z.get() as f64 {
                    if out.is_null() { out = List::new(); }
                    out.add(f.clone());
                }
            }
        }
        {
            let mut t: i32 = 0;
            while t < (if self.S.realms.get() { 14 } else { 11 }) {
                let C: i32 = if t == 0 { self.spacing() } else { Gen::st().FC[t] };
                let q: f64 = rad + (if t == 13 { Ruin::REACH } else if t == 10 { Deepwell::FAR } else if t == 0 { self.town_reach() } else if t >= 8 { 36 } else if t == 7 { 26 } else { 20 }) as f64;
                {
                    let mut i: i32 = ((x - q) / C as f64).floor() as i32;
                    while i as f64 <= ((x + q) / C as f64).floor() {
                        {
                            let mut j: i32 = ((z - q) / C as f64).floor() as i32;
                            while j as f64 <= ((z + q) / C as f64).floor() {
                                'c4: {
                                    if t == 0 {
                                        let s: Ref<town::Site> = self.site(i, j);
                                        if s.is_null() || hypot(max(0., (s.x.get() as f64 - x).abs() - rad), max(0.,
                                            (s.z.get() as f64 - z).abs() - rad)) > s.radius.get() + 34. { break 'c4; }
                                    }
                                    let f: Ref<Feature> = self.feature(t, i, j);
                                    if !f.is_null() && x + rad >= f.min_x.get() as f64 && x - rad <= f.max_x.get() as f64 && z + rad >= f.min_z.get() as f64
                                        && z - rad <= f.max_z.get() as f64 {
                                        if out.is_null() { out = List::new(); }
                                        out.add(f.clone());
                                    }
                                }
                                j += 1;
                            }
                        }
                        i += 1;
                    }
                }
                t = if t == 3 { 7 } else if t == 10 { 13 } else { t + 1 };
            }
        }
        if out.is_null() { List::new() } else { out.clone() }
    }
    /// What stands in a cell, planned by Rust where it can be.
    pub fn made(&self, t: i32, gx: i32, gz: i32) -> Ref<Feature> {
        let p: Ref<core::Plan> = if Core::st().on.get() { Core::plan(&self.S, t, gx, gz) } else { Ref::NULL };
        if p.is_null() { return if self.S.realms.get() { Ref::NULL } else { self.build_feature(t, gx, gz) }; }
        if p == core::Plan::st().NONE { return Ref::NULL; }
        let f: Ref<Feature> = Feature::read(&p.n, &p.v, &p.r);
        match t {
            0 => { Town::new_4(&me(self), &self.site(gx, gz), &f, &p.n); }
            4 | 5 | 6 => { Dungeon::new_4(&me(self), &self.deep(t - 4, gx, gz), &f, &p.n); }
            11 | 12 => { Dungeon::new_4(&me(self), &self.deep(t - 8, gx, gz), &f, &p.n); }
            13 => { f.ruin.set(Ruin::new(&p.n)); }
            14 | 15 => { f.trail.set(Trail::new(&p.n)); }
            7 => { Summit::new(&me(self), &f, &p.n); }
            8 | 9 | 10 => { Place::new_3(&me(self), &f, &p.n); }
            _ => {}
        }
        f
    }
    /// Plans a landmark once, however many threads ask for it at the same time.
    pub fn feature(&self, t: i32, gx: i32, gz: i32) -> Ref<Feature> {
        let k: i64 = Chunk::key(gx * 16 + t, gz);
        {
            loop {
                'c5: {
                    let mut value: Any = self.S.feats.get(&k);
                    if value == Gen::st().NONE_ { return Ref::NULL; }
                    let mut ref_: Weak<Any> = Default::default();
                    if value.bind_to(&mut ref_) {
                        let mut plan: Ref<Feature> = Default::default();
                        if ref_.get().bind_to(&mut plan) { return plan.clone(); }
                        self.S.feats.remove_pair(&k, &Any::of(ref_.clone()));
                        break 'c5;
                    }
                    if value.is_null() {
                        let pending: Task<Ref<Feature>> = Task::of({
                            let this = me(self);
                            fun!(move || Gen::new_2(&this.S, true).made(t, gx, gz))
                        });
                        if !self.S.feats.put_if_absent(k, Any::of(pending.clone())).is_null() { break 'c5; }
                        pending.run();
                        value = Any::of(pending.clone());
                    }
                    {
                        let end = attempt(|| -> Flow<Ref<Feature>> {
                            let result: Ref<Feature> = value.take::<Task<Ref<Feature>>>().get();
                            if result.is_null() { self.S.feats.replace(&k, &value, Gen::st().NONE_.clone()); } else if self.S.ecology.get()
                                && self.S.feats.replace(&k, &value, Any::of(Weak::of(&Any::of(result.clone())))) { self.S.remember(&result); }
                            if self.S.ecology.get() && self.S.feats.size() > 8192 && self.S.feats.size() & 1023 == 0 {
                                self.S.feats.remove_values(|v: &Any| {
                                    let mut r: Weak<Any> = Default::default();
                                    *v == Gen::st().NONE_ || v.bind_to(&mut r) && r.is(&Any::NULL)
                                });
                            }
                            return Flow::Return(result.clone());
                            #[allow(unreachable_code)] Flow::On
                        });
                        match end {
                            Ok(Flow::On) => unreachable!(),
                            Ok(Flow::Return(v)) => { return v; }
                            #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                            Err(e) if e.is(Catch::Only(ExKind::Interrupted)) => {
                                Thread::current().interrupt();
                                Ex::caused(ExKind::IllegalState, &e).throw();
                            }
                            Err(e) if e.is(Catch::Only(ExKind::Runtime)) => { Ex::both(ExKind::IllegalState, &cat!("landmark ", t, " ", gx, " ", gz),
                                &e.get_cause()).throw(); }
                            Err(e) => e.throw(),
                        }
                    }
                }
            }
        }
    }
    /// The dungeon site of a cell, or null: kind 0 is the lair of that cell's town, 1 a place nobody lives near, 2 one that is entered from a cave, 3 and 4 a
    /// dungeon and a shelter of realms.
    pub fn deep(&self, kind: i32, gx: i32, gz: i32) -> Ref<dungeon::Site> {
        let k: i64 = Chunk::key(gx * 8 + kind, gz);
        let mut o: Any = self.S.deeps.get(&k);
        if o.is_null() {
            let g: Ref<Gen> = Gen::new_2(&self.S, true);
            let mut s: Ref<dungeon::Site> = Default::default();
            let q: Ref<core::Numbers> = if Core::st().on.get() { Core::site(&self.S, if kind < 3 { kind } else { kind + 2 }, gx, gz) } else { Ref::NULL };
            if !q.is_null() {
                s = if q == core::Numbers::st().NONE { Ref::NULL } else { Dungeon::read(&q, kind == 2, &(if kind == 0 { self.site(gx,
                    gz) } else { Ref::NULL })) };
            } else if self.S.realms.get() { s = Ref::NULL; } else if kind == 0 {
                let t: Ref<town::Site> = self.site(gx, gz);
                s = if t.is_null() { Ref::NULL } else { Dungeon::lair(&g, &t, gx, gz) };
            } else { s = if kind == 1 { Dungeon::wild(&g, gx, gz) } else { Dungeon::cave(&g, gx, gz) }; }
            if !s.is_null() { s.cell.set(arr![Gen::plan(kind), gx, gz]); }
            // Publish only after the cell key used by deepFeature has been assigned.
            self.S.deeps.put_quiet(k, { o = if s.is_null() { Gen::st().NONE_.clone() } else { Any::of(s.clone()) }; o.clone() });
        }
        if o == Gen::st().NONE_ { Ref::NULL } else { o.take::<Ref<dungeon::Site>>() }
    }
    /// How far a dungeon may reach from its door in this kind of world.
    pub fn deep_reach(&self) -> i32 { if self.S.realms.get() { Dungeon::DEPTH } else { Dungeon::REACH } }
    /// Dungeons whose entrance lies within rad.
    pub fn deep_near(&self, x: f64, z: f64, rad: f64) -> List<Ref<dungeon::Site>> { self.deep_near_4(x, z, rad, 3) }
    /// The same, but only those with a door under the open sky.
    pub fn doors_near(&self, x: f64, z: f64, rad: f64) -> List<Ref<dungeon::Site>> { self.deep_near_4(x, z, rad, 2) }
    /// Signposts within rad.
    pub fn posts_near(&self, x: f64, z: f64, rad: f64) -> List<Ref<trail::Post>> {
        let l: List<Ref<trail::Post>> = List::new();
        if !self.S.realms.get() { return l; }
        for t in 14..16 {
            let C: i32 = Gen::st().FC[t];
            let a: i32 = (x / C as f64).floor() as i32;
            let b: i32 = (z / C as f64).floor() as i32;
            for i in a - Trail::BACK..=a + Trail::ON {
                for j in b - Trail::BACK..=b + Trail::ON {
                    let f: Ref<Feature> = self.feature(t, i, j);
                    if !f.is_null() {
                        for p in f.trail.peek().posts.iter() {
                            if hypot(p.x as f64 - x, p.z as f64 - z) < rad { l.add(p.clone()); }
                        }
                    }
                }
            }
        }
        l
    }
    /// Ruined settlements within rad.
    pub fn ruins_near(&self, x: f64, z: f64, rad: f64) -> List<Ref<Ruin>> {
        let l: List<Ref<Ruin>> = List::new();
        if !self.S.realms.get() { return l; }
        let C: i32 = Gen::st().FC[13];
        {
            let mut i: i32 = ((x - rad) / C as f64).floor() as i32;
            while i as f64 <= ((x + rad) / C as f64).floor() {
                {
                    let mut j: i32 = ((z - rad) / C as f64).floor() as i32;
                    while j as f64 <= ((z + rad) / C as f64).floor() {
                        let f: Ref<Feature> = self.feature(13, i, j);
                        if !f.is_null() && hypot(f.x.get() as f64 - x, f.z.get() as f64 - z) < rad { l.add(f.ruin.get()); }
                        j += 1;
                    }
                }
                i += 1;
            }
        }
        l
    }
    pub fn deep_near_4(&self, x: f64, z: f64, rad: f64, kinds: i32) -> List<Ref<dungeon::Site>> {
        let l: List<Ref<dungeon::Site>> = List::new();
        for k in Gen::st().KINDS[(if self.S.realms.get() { 2 } else { 0 }) + (if kinds == 3 { 1 } else { 0 })].clone().iter() {
            let C: i32 = if k == 0 { self.spacing() } else { Gen::st().FC[Gen::plan(k)] };
            let q: f64 = rad + (if k == 0 { 360 } else { 0 }) as f64;
            {
                let mut i: i32 = ((x - q) / C as f64).floor() as i32;
                while i as f64 <= ((x + q) / C as f64).floor() {
                    {
                        let mut j: i32 = ((z - q) / C as f64).floor() as i32;
                        while j as f64 <= ((z + q) / C as f64).floor() {
                            let s: Ref<dungeon::Site> = self.deep(k, i, j);
                            if !s.is_null() && hypot(s.x.get() as f64 - x, s.z.get() as f64 - z) < rad { l.add(s.clone()); }
                            j += 1;
                        }
                    }
                    i += 1;
                }
            }
        }
        l
    }
    pub fn deep_feature(&self, s: &Ref<dungeon::Site>) -> Ref<Feature> { self.feature(s.cell.peek()[0], s.cell.peek()[1], s.cell.peek()[2]) }
    /// The full plan of a dungeon; the first call works it out.
    pub fn dungeon(&self, s: &Ref<dungeon::Site>) -> Ref<Dungeon> {
        let f: Ref<Feature> = self.deep_feature(s);
        if f.is_null() { Ref::NULL } else { f.dungeon.get() }
    }
    /// The village of a grid cell, or null. Quick: only the place and the name are worked out.
    pub fn site(&self, gx: i32, gz: i32) -> Ref<town::Site> {
        let k: i64 = Chunk::key(gx, gz);
        let mut o: Any = self.S.sites.get(&k);
        if o.is_null() {
            let q: Ref<core::Numbers> = if Core::st().on.get() { Core::site(&self.S, 3, gx, gz) } else { Ref::NULL };
            let s: Ref<town::Site> = if q.is_null() { if self.S.realms.get() { Ref::NULL } else { Town::place(&Gen::new_2(&self.S, true), gx,
                gz) } } else if q == core::Numbers::st().NONE { Ref::NULL } else { Town::read(&me(self), &q) };
            self.S.sites.put_quiet(k, { o = if s.is_null() { Gen::st().NONE_.clone() } else { Any::of(s.clone()) }; o.clone() });
        }
        if o == Gen::st().NONE_ { Ref::NULL } else { o.take::<Ref<town::Site>>() }
    }
    /// The village around a place, or null.
    pub fn town_at(&self, x: f64, z: f64, margin: f64) -> Ref<Town> {
        {
            let mut i: i32 = ((x - self.town_reach() as f64) / self.spacing() as f64).floor() as i32;
            while i as f64 <= ((x + self.town_reach() as f64) / self.spacing() as f64).floor() {
                {
                    let mut j: i32 = ((z - self.town_reach() as f64) / self.spacing() as f64).floor() as i32;
                    while j as f64 <= ((z + self.town_reach() as f64) / self.spacing() as f64).floor() {
                        let s: Ref<town::Site> = self.site(i, j);
                        if !s.is_null() && hypot(s.x.get() as f64 - x, s.z.get() as f64 - z) < s.radius.get() + margin {
                            let f: Ref<Feature> = self.feature(0, i, j);
                            if !f.is_null() { return f.town.get(); }
                        }
                        j += 1;
                    }
                }
                i += 1;
            }
        }
        Ref::NULL
    }
    /// Buildings that stand alone in the land, within rad.
    pub fn places_near(&self, x: f64, z: f64, rad: f64) -> List<Ref<Place>> { self.places_near_4(8, x, z, rad) }
    /// Homes of great creatures within rad.
    pub fn lairs_near(&self, x: f64, z: f64, rad: f64) -> List<Ref<Place>> { self.places_near_4(9, x, z, rad) }
    /// Both.
    pub fn standing(&self, x: f64, z: f64, rad: f64) -> List<Ref<Place>> {
        let l: List<Ref<Place>> = self.places_near_4(8, x, z, rad);
        l.add_all(&self.places_near_4(9, x, z, rad));
        l
    }
    /// Villages of the lizard folk whose cavern or arch lies within rad.
    pub fn wells_near(&self, x: f64, z: f64, rad: f64) -> List<Ref<Place>> {
        let l: List<Ref<Place>> = List::new();
        let C: i32 = Gen::st().FC[10];
        let q: f64 = rad + Deepwell::FAR as f64;
        {
            let mut i: i32 = ((x - q) / C as f64).floor() as i32;
            while i as f64 <= ((x + q) / C as f64).floor() {
                {
                    let mut j: i32 = ((z - q) / C as f64).floor() as i32;
                    while j as f64 <= ((z + q) / C as f64).floor() {
                        let f: Ref<Feature> = self.feature(10, i, j);
                        if !f.is_null() && (hypot(f.x.get() as f64 - x, f.z.get() as f64 - z) < rad || hypot(f.place.peek().site.x.get() as f64 - x,
                            f.place.peek().site.z.get() as f64 - z) < rad) { l.add(f.place.get()); }
                        j += 1;
                    }
                }
                i += 1;
            }
        }
        l
    }
    /// The one this point lies in, or null.
    pub fn well_at(&self, x: f64, y: f64, z: f64) -> Ref<Place> {
        for p in self.wells_near(x, z, 40.).iter() {
            if p.deep(x, y, z) { return p; }
        }
        Ref::NULL
    }
    pub fn places_near_4(&self, t: i32, x: f64, z: f64, rad: f64) -> List<Ref<Place>> {
        let l: List<Ref<Place>> = List::new();
        let C: i32 = if t == 0 { self.spacing() } else { Gen::st().FC[t] };
        {
            let mut i: i32 = ((x - rad) / C as f64).floor() as i32;
            while i as f64 <= ((x + rad) / C as f64).floor() {
                {
                    let mut j: i32 = ((z - rad) / C as f64).floor() as i32;
                    while j as f64 <= ((z + rad) / C as f64).floor() {
                        let f: Ref<Feature> = self.feature(t, i, j);
                        if !f.is_null() && hypot(f.x.get() as f64 - x, f.z.get() as f64 - z) < rad { l.add(f.place.get()); }
                        j += 1;
                    }
                }
                i += 1;
            }
        }
        l
    }
    /// Summits with something on top, by their place, within rad.
    pub fn summits_near(&self, x: f64, z: f64, rad: f64) -> List<Ref<Summit>> {
        let l: List<Ref<Summit>> = List::new();
        let C: i32 = Gen::st().FC[7];
        {
            let mut i: i32 = ((x - rad) / C as f64).floor() as i32;
            while i as f64 <= ((x + rad) / C as f64).floor() {
                {
                    let mut j: i32 = ((z - rad) / C as f64).floor() as i32;
                    while j as f64 <= ((z + rad) / C as f64).floor() {
                        let f: Ref<Feature> = self.feature(7, i, j);
                        if !f.is_null() && hypot(f.x.get() as f64 - x, f.z.get() as f64 - z) < rad { l.add(f.summit.get()); }
                        j += 1;
                    }
                }
                i += 1;
            }
        }
        l
    }
    pub fn near_site(&self, x: f64, z: f64, margin: f64) -> bool {
        {
            let mut i: i32 = ((x - self.town_reach() as f64 - 10.) / self.spacing() as f64).floor() as i32;
            while i as f64 <= ((x + self.town_reach() as f64 + 10.) / self.spacing() as f64).floor() {
                {
                    let mut j: i32 = ((z - self.town_reach() as f64 - 10.) / self.spacing() as f64).floor() as i32;
                    while j as f64 <= ((z + self.town_reach() as f64 + 10.) / self.spacing() as f64).floor() {
                        let s: Ref<town::Site> = self.site(i, j);
                        if !s.is_null() && hypot(s.x.get() as f64 - x, s.z.get() as f64 - z) < s.radius.get() + margin { return true; }
                        j += 1;
                    }
                }
                i += 1;
            }
        }
        false
    }
    /// May a landmark stand here?
    pub fn vacant(&self, x: i32, z: i32) -> bool {
        !self.near_site(x as f64, z as f64, 24.) && self.doors_near(x as f64, z as f64, 34.).is_empty() && self.standing(x as f64, z as f64, 46.).is_empty()
            && self.wells_near(x as f64, z as f64, 30.).is_empty()
    }
    /// build/ in Rust does the same: change both.
    pub fn build_feature(&self, t: i32, gx: i32, gz: i32) -> Ref<Feature> {
        if t == 0 {
            let q: Ref<town::Site> = self.site(gx, gz);
            if q.is_null() { return Ref::NULL; }
            let f: Ref<Feature> = Feature::new();
            Town::new(&me(self), &q, &f);
            return f;
        }
        if t == 7 {
            let q: Ref<summit::Site> = Summit::find(&me(self), gx, gz);
            if q.is_null() { return Ref::NULL; }
            let f: Ref<Feature> = Feature::new();
            Summit::new_3(&me(self), &q, &f);
            return f;
        }
        if t == 8 {
            let q: Ref<place::Site> = Place::find(&me(self), gx, gz);
            if q.is_null() { return Ref::NULL; }
            let f: Ref<Feature> = Feature::new();
            Place::new(&me(self), &q, &f);
            return f;
        }
        if t == 10 {
            let q: Ref<place::Site> = Deepwell::find(&me(self), gx, gz);
            if q.is_null() { return Ref::NULL; }
            let f: Ref<Feature> = Feature::new();
            Place::new(&me(self), &q, &f);
            return f;
        }
        if t == 9 {
            let q: Ref<place::Site> = Lair::find(&me(self), gx, gz);
            if q.is_null() { return Ref::NULL; }
            let f: Ref<Feature> = Feature::new();
            Place::new(&me(self), &q, &f);
            return f;
        }
        if t > 3 {
            let q: Ref<dungeon::Site> = self.deep(t - 4, gx, gz);
            if q.is_null() { return Ref::NULL; }
            let f: Ref<Feature> = Feature::new();
            Dungeon::new(&me(self), &q, &f);
            return f;
        }
        let C: i32 = if t == 0 { self.spacing() } else { Gen::st().FC[t] };
        let c: Ref<Col> = Col::new();
        let R: Ref<noise::Rng> = noise::Rng::new((self.N.hash(gx, gz, 700 + t) * 4e9) as i64 as i32);
        for tr in 0_i32..3 {
            let x: i32 = ((gx as f64 + 0.12 + 0.76 * R.next()) * C as f64).floor() as i32;
            let z: i32 = ((gz as f64 + 0.12 + 0.76 * R.next()) * C as f64).floor() as i32;
            self.column(x as f64, z as f64, &c);
            if c.h.get() < (Blocks::SEA + 3) as f64 || c.edge.get() < 12. || !self.vacant(x, z) { continue; }
            let h: f64 = c.h.get();
            let bio: i32 = c.bio.get();
            let mm: f64 = c.mm.get();
            let wd: f64 = c.wd.get();
            let mut ch: bool = false;
            for q in self.chasms_near(x as f64, z as f64, 70.).iter() {
                if hypot(q[0] - x as f64, q[1] - z as f64) < q[2] + 22. { ch = true; }
            }
            if ch { continue; }
            let mut rg: f64 = 0.;
            let q: i32 = 5;
            for i in 0_i32..8 {
                let a: f64 = i as f64 * 0.7854;
                let hh: f64 = self.column(x as f64 + hpcore::exact::cos(a) * q as f64, z as f64 + hpcore::exact::sin(a) * q as f64, &c).h.get();
                if hh < Blocks::SEA as f64 + 1.5 { rg = 99.; }
                rg = max(rg, (hh - h).abs());
            }
            let f: Ref<Feature> = Feature::new();
            f.x.set(x);
            f.y.set((h - 0.5).floor() as i32);
            f.z.set(z);
            if t == 1 {
                if rg > 3.5 || mm > 0.5 || R.next() > self.S.style.get().ruins.get() { continue; }
                self.ruin(&f, &R, wd > 0.4);
                return f;
            }
            if t == 2 {
                if rg > 3.5 || mm > 0.1 || !(bio == 1 || bio == 3 || bio == 6 || (bio == 0 || bio == Gen::ELDER || bio == Gen::FIELDS)
                    && R.next() < self.S.style.get().giants.get()) { continue; }
                self.ancient(&f, &R, bio);
                return f;
            }
            if rg > 6. || !(bio == 2 || bio == 7 || bio == 8 || mm > 0.2 || R.next() < 0.25 + self.S.style.get().spires.get()) { continue; }
            self.spire(&f, &R);
            return f;
        }
        Ref::NULL
    }
    pub fn stamp(&self, f: &Ref<Feature>, b: &Ref<Blueprint>, x: i32, y: i32, z: i32, turns: i32) {
        let mut b = b.clone();
        b = b.rotated(turns);
        if self.S.wilds.get() { Dressing::dress_5(&me(self), f, &b, x, z); }
        let low: Map<i64, i32> = Map::new();
        let foot: Set<i64> = Set::new();
        for c in b.cells.iter() {
            f.add(x + c[0], y + c[1], z + c[2], c[3], 0);
            if c[3] != Blocks::AIR && !Props::hangs(c[3] & 255) && Blocks::st().KIND[c[3] & 255] as i32 != Blocks::K_PLANT as i32 { low.merge(Settle::key(x
                + c[0], z + c[2]), c[1], |&a0: &i32, &a1: &i32| min(a0, a1)); }
        }
        for e in low.entries().iter() {
            if e.get_value() <= 0 { foot.add(e.get_key()); }
        }
        f.foot.add_all(&foot.to_list());
        for k in foot.iter() {
            let cx: i32 = (k >> 32) as i32;
            let cz: i32 = k as i32;
            let bottom: i32 = y + low.get(&k).unwrap_or_else(|| rt::shared::null());
            let mut deep: f64 = 1e9;
            for dz in -1..=1 {
                for dx in -1..=1 {
                    let h: f64 = self.column((cx + dx) as f64 + 0.5, (cz + dz) as f64 + 0.5, &self.c_c).h.get();
                    deep = min(deep, if foot.contains(&Settle::key(cx + dx, cz + dz)) { if dx == 0 && dz == 0 { h } else { 1e9 } } else { Settle::target(h,
                        y as f64, if dx != 0 && dz != 0 { 0.7 } else { 0.5 }, settle::Reach::HOUSE) });
                }
            }
            {
                let mut yy: i32 = bottom - 1;
                while (yy + 1) as f64 > deep - 0.6 && yy > y - 12 {
                    f.add(cx, yy, cz, Blocks::COBBLE, 0);
                    yy -= 1;
                }
            }
            for dz in -6_i32..=6 {
                for dx in -6_i32..=6 {
                    let q: i64 = Settle::key(cx + dx, cz + dz);
                    if foot.contains(&q) { continue; }
                    let d: i32 = (100. * hypot(max(0., dx.abs() as f64 - 0.5), max(0., dz.abs() as f64 - 0.5))) as i32;
                    let o: Arr<i32> = f.soil.get(&q);
                    if o.is_null() || d < o[3] {
                        f.soil.put_quiet(q, arr![cx + dx, cz + dz, y, d]);
                        f.min_x.set(min(f.min_x.get(), cx + dx));
                        f.max_x.set(max(f.max_x.get(), cx + dx));
                        f.min_z.set(min(f.min_z.get(), cz + dz));
                        f.max_z.set(max(f.max_z.get(), cz + dz));
                    }
                }
            }
        }
    }
    pub fn ruin(&self, f: &Ref<Feature>, R: &Ref<noise::Rng>, desert: bool) {
        f.keep_clear.set(9.);
        let br: i32 = if desert { Blocks::BR_SAND } else if R.next() < 0.5 { Blocks::BR_MOSSY } else { Blocks::MARBLE };
        let k: i32 = R.set_next(3);
        let y0: i32 = f.y.get() + 1;
        if k == 0 {
            // broken ring of pillars around a rune
            let n: i32 = 8;
            for i in 0..n {
                let x: i32 = f.x.get() + rt::names::round(hpcore::exact::cos(i as f64 * 6.2832 / n as f64) * 6.4) as i32;
                let z: i32 = f.z.get() + rt::names::round(hpcore::exact::sin(i as f64 * 6.2832 / n as f64) * 6.4) as i32;
                let g: i32 = self.ground_y(x as f64 + 0.5, z as f64 + 0.5);
                let h: i32 = 2 + R.set_next(5);
                f.add(x, g, z, br, 0);
                for y in 1..=h { f.add(x, g + y, z, Blueprint::sh(br, Blocks::S_PILLAR), 0); }
                if h > 4 { f.add(x, g + h + 1, z, br, 0); }
            }
            for z in -2_i32..=2 {
                for x in -2_i32..=2 {
                    f.add(f.x.get() + x, y0 - 1, f.z.get() + z, if x.abs() + z.abs() < 2 { Blocks::RUNESTONE } else { br }, 0);
                    f.add(f.x.get() + x, y0 - 2, f.z.get() + z, br, 0);
                }
            }
            f.add(f.x.get(), y0, f.z.get(), Blocks::CHEST, 0);
            f.add(f.x.get(), y0 + 0, f.z.get() + 1, Blocks::MOONBLOOM, 0);
        } else if k == 1 {
            // great arch
            let ax: bool = R.next() < 0.5;
            for i in -5_i32..=5 {
                for y in 0_i32..12 {
                    for w in 0_i32..2 {
                        let d: f64 = hypot(i as f64, max(0, y - 5) as f64);
                        if d < 3.7 || d > 5.7 || R.next() < 0.1 + (if i > 2 && y > 6 { 0.55 } else { 0. }) { continue; }
                        f.add(if ax { f.x.get() + i } else { f.x.get() + w }, y0 + y - 1, if ax { f.z.get() + w } else { f.z.get() + i }, if y == 10
                            || i.abs() == 5 && y == 5 { Blocks::RUNESTONE } else { br }, 0);
                    }
                }
            }
            f.add(f.x.get() + 1, y0, f.z.get() + 1, Blocks::MOONBLOOM, 0);
        } else {
            // ruined tower
            for y in 0_i32..11 {
                for z in -3_i32..=3 {
                    for x in -3_i32..=3 {
                        let d: i32 = x * x + z * z;
                        if d >= 12 || d < 7 || z == 3 && x.abs() < 1 && y < 3 { continue; }
                        let top: f64 = 5. + 5. * self.N.n2(x as f64 * 0.4 + f.x.get() as f64, z as f64 * 0.4) + 2.;
                        if (y as f64) < top && R.next() > 0.08 {
                            f.add(f.x.get() + x, y0 - 1 + y, f.z.get() + z, if y == 4 && x + z & 3 == 0 { Blocks::RUNESTONE } else { br }, 0);
                        }
                    }
                }
            }
            f.add(f.x.get(), y0, f.z.get(), Blocks::CHEST, 0);
            f.add(f.x.get() + 1, y0, f.z.get(), Blocks::GLOWCAP, 0);
        }
    }
    pub fn ancient(&self, f: &Ref<Feature>, R: &Ref<noise::Rng>, bio: i32) {
        f.keep_clear.set(12.);
        let h: i32 = 24 + R.set_next(12);
        let lean: f64 = R.next() * 6.28;
        let rr: f64 = 2.3 + R.next();
        let base: i32 = f.y.get();
        for y in -4..=h {
            // smooth trunk with flared roots
            let t: f64 = max(0, y) as f64 / h as f64;
            let cx: f64 = f.x.get() as f64 + 0.5 + hpcore::exact::cos(lean) * t * t * 4.;
            let cz: f64 = f.z.get() as f64 + 0.5 + hpcore::exact::sin(lean) * t * t * 4.;
            let q: i32 = 8;
            for z in -q..=q {
                for x in -q..=q {
                    let px: f64 = (f.x.get() + x) as f64 + 0.5 - cx;
                    let pz: f64 = (f.z.get() + z) as f64 + 0.5 - cz;
                    let a: f64 = pz.atan2(px);
                    let r: f64 = rr * (1. - t * 0.5) + hpcore::exact::exp(-max(0, y + 1) as f64 * 0.42) * (2.4 + 1.9 * hpcore::exact::cos(a * 5. + lean));
                    let d: f64 = r - hypot(px, pz);
                    if d > -1. {
                        f.add(f.x.get() + x, base + y, f.z.get() + z, Blocks::ANCIENTWOOD, rt::names::round(Noise::clamp(d, -0.99, 1.) * 127.) as i32 | 1);
                    }
                }
            }
        }
        let ex: i32 = f.x.get() + rt::names::round(hpcore::exact::cos(lean) * 4.) as i32;
        let ez: i32 = f.z.get() + rt::names::round(hpcore::exact::sin(lean) * 4.) as i32;
        let leaf: i32 = if bio == 3 { Blocks::L_CHERRY } else { Blocks::L_ANCIENT };
        let p: Fun<dyn Fn(i32, i32, i32, i32)> = {
            let f = f.clone();
            fun!(move |x: i32, y: i32, z: i32, v: i32| { f.add(x, y, z, v, 0); })
        };
        Gen::blob(&p, R, ex as f64, (base + h + 2) as f64, ez as f64, 7.2, 3.4, leaf);
        let n: i32 = 6;
        let mut a: f64 = R.next() * 6.;
        {
            let mut i: i32 = 0;
            while i < n {
                let by: i32 = base + h - 9 + R.set_next(7);
                let len: i32 = 6 + R.set_next(3);
                let mut px: i32 = f.x.get();
                let mut pz: i32 = f.z.get();
                let mut py: i32 = by;
                let tt: f64 = (by - base) as f64 / h as f64;
                let ox: f64 = f.x.get() as f64 + hpcore::exact::cos(lean) * tt * tt * 4.;
                let oz: f64 = f.z.get() as f64 + hpcore::exact::sin(lean) * tt * tt * 4.;
                for k in 1..=len {
                    px = rt::names::round(ox + hpcore::exact::cos(a) * k as f64) as i32;
                    pz = rt::names::round(oz + hpcore::exact::sin(a) * k as f64) as i32;
                    py = by + k * 2 / 3;
                    if k > 1 { f.add(px, py, pz, Blocks::T_JUNGLE, 0); }
                }
                Gen::blob(&p, R, px as f64, (py + 1) as f64, pz as f64, 4.4, 2.2, leaf);
                for g in 0..2 { f.add(px + R.set_next(5) - 2, py - 2, pz + R.set_next(5) - 2, Blocks::GLOWFRUIT, 0); }
                i += 1;
                a += 6.283 / n as f64;
            }
        }
    }
    pub fn spire(&self, f: &Ref<Feature>, R: &Ref<noise::Rng>) {
        f.keep_clear.set(8.);
        let id: i32 = if R.next() < 0.5 { Blocks::CRYSTAL_CYAN } else { Blocks::CRYSTAL_PINK };
        let n: i32 = 5 + R.set_next(4);
        for i in 0..n {
            let a: f64 = if i == 0 { 0. } else { R.next() * 6.283 };
            let tilt: f64 = if i == 0 { 0.1 } else { 0.3 + R.next() * 0.45 };
            let len: f64 = if i == 0 { 13. + R.next() * 8. } else { 4. + R.next() * 6. };
            let rad: f64 = if i == 0 { 2. + R.next() * 0.7 } else { 0.9 + R.next() * 0.7 };
            let dx: f64 = hpcore::exact::cos(a) * hpcore::exact::sin(tilt);
            let dy: f64 = hpcore::exact::cos(tilt);
            let dz: f64 = hpcore::exact::sin(a) * hpcore::exact::sin(tilt);
            let ox: f64 = f.x.get() as f64 + 0.5 + hpcore::exact::cos(a) * (if i == 0 { 0. } else { 2.4 });
            let oz: f64 = f.z.get() as f64 + 0.5 + hpcore::exact::sin(a) * (if i == 0 { 0. } else { 2.4 });
            let oy: f64 = (f.y.get() - 1) as f64;
            let e: i32 = (len * hpcore::exact::sin(tilt) + rad + 2.).ceil() as i32;
            {
                let mut y: i32 = -2;
                while y as f64 <= len + 2. {
                    for z in -e..=e {
                        for x in -e..=e {
                            let px: f64 = (f.x.get() + x) as f64 + 0.5 - ox;
                            let py: f64 = (f.y.get() + y) as f64 + 0.5 - oy;
                            let pz: f64 = (f.z.get() + z) as f64 + 0.5 - oz;
                            let t: f64 = px * dx + py * dy + pz * dz;
                            let qx: f64 = px - dx * t;
                            let qy: f64 = py - dy * t;
                            let qz: f64 = pz - dz * t;
                            let ang: f64 = qz.atan2(qx);
                            let r: f64 = (qx * qx + qy * qy + qz * qz).sqrt();
                            let hex: f64 = hpcore::exact::cos((ang % 1.0472 + 1.0472) % 1.0472 - 0.5236);
                            let d: f64 = min(rad * min(1., (len - t) / (len * 0.38)) - r * hex, t + 3.) * 0.9;
                            if d > -1. {
                                f.add(f.x.get() + x, f.y.get() + y, f.z.get() + z, id, rt::names::round(Noise::clamp(d, -0.99, 1.) * 127.) as i32 | 1);
                            }
                        }
                    }
                    y += 1;
                }
            }
        }
    }
    pub fn generate(&self, ck: &Ref<Chunk>) {
        if self.filler.peek().is_null() { self.filler.set(crate::hp::core::Filler::new()); }
        if !self.filler.get().fill(&self.S, ck) { Ex::text(ExKind::IllegalState, &cat!("no ground for ", ck.cx.get(), " ", ck.cz.get())).throw(); }
        ck.state.set(Chunk::READY);
    }
    // chunk.rs does the same: change both.
    /// The same without Rust.
    /// Once more, for a piece of land that could not be made at the first try.
    pub fn in_java(&self, ck: &Ref<Chunk>) { self.generate(ck) }
    pub fn map_pix(ck: &Ref<Chunk>, ci: i32, c: &Arr<i32>, sh: f64) {
        for q in 0..3 { ck.map.set(ci * 3 + q, Noise::clamp(c[q] as f64 * sh, 0., 255.) as i32 as i8); }
    }
    pub fn ore(&self, T: &Arr<i16>, R: &Ref<noise::Rng>, x: i32, y: i32, z: i32, id: i32, r: f64) {
        let a: i32 = r.ceil() as i32;
        for dz in -a..=a {
            for dx in -a..=a {
                for dy in -a..=a {
                    let X: i32 = x + dx;
                    let Y: i32 = y + dy;
                    let Z: i32 = z + dz;
                    if X < 0 || Z < 0 || X >= Blocks::CS || Z >= Blocks::CS || Y < 3 || Y > Blocks::H - 8 || (dx * dx + dy * dy
                        + dz * dz) as f64 > r * r * (0.6 + R.next() * 0.6) { continue; }
                    let i: i32 = Y + Blocks::H * (X + Blocks::CS * Z);
                    let t: i32 = T[i] as i32;
                    if t == Blocks::STONE || t == Blocks::SLATE || t == Blocks::REDROCK || t == Blocks::MOSS { T.set(i, id as i16); }
                }
            }
        }
    }
    pub fn vein(&self, T: &Arr<i16>, R: &Ref<noise::Rng>, n: f64, id: i32, y0: i32, y1: i32, r: f64) {
        let c: i32 = (n + R.next()) as i32;
        for i in 0..c {
            self.ore(T, R, R.set_next(Blocks::CS), y0 + (R.next() * (y1 - y0) as f64) as i32, R.set_next(Blocks::CS), id, r + R.next() * 0.6);
        }
    }
    pub fn features(&self, ck: &Ref<Chunk>, built: &List<Ref<Feature>>) {
        let np: List<Arr<i32>> = List::new();
        let X0: i32 = ck.cx.get() * Blocks::CS;
        let Z0: i32 = ck.cz.get() * Blocks::CS;
        for f in built.look() {
            if !f.soil.is_empty() {
                let land: Fun<dyn settle::Land> = {
                    struct Own243 { outer: Ref<Gen>, ck: Ref<Chunk>, X0: i32, Z0: i32, }
                    impl settle::Land for Own243 {
                        fn seen_(&self, to: &mut rt::cycles::Trace) {
                            let _ = &to; rt::cycles::see(&self.outer, to); rt::cycles::see(&self.ck, to); rt::cycles::see(&self.X0,
                                to); rt::cycles::see(&self.Z0, to);
                        }
                        fn get(&self, x: i32, y: i32, z: i32) -> i32 {
                            if y < 0 { Blocks::BEDROCK } else if y >= Blocks::H { Blocks::AIR } else { self.ck.T.get()[y + Blocks::H * (x - self.X0
                                + Blocks::CS * (z - self.Z0))] as i32 & 0xffff }
                        }
                        fn raw(&self, x: i32, y: i32, z: i32) -> i32 {
                            (if y < 0 || y >= Blocks::H { 0 } else { self.ck.D.get()[y + Blocks::H * (x - self.X0 + Blocks::CS * (z - self.Z0))] }) as i32
                        }
                        fn blocks(&self) -> bool { false }
                    }
                    Fun::<dyn settle::Land>::of(std::sync::Arc::new(Own243 { outer: me(self), ck: ck.clone(), X0: X0, Z0: Z0, }))
                };
                // the plan is made with exact heights
                let l: List<Arr<i32>> = List::new();
                for c in f.soil.values().iter() {
                    if c[0] < X0 || c[1] < Z0 || c[0] >= X0 + Blocks::CS || c[1] >= Z0 + Blocks::CS || f.foot.contains(&Settle::key(c[0], c[1])) { continue; }
                    let h: f64 = Settle::surface(&land, c[0], c[2], c[1]);
                    if h == h {
                        Settle::column(&land, c[0], c[1], c[2], Settle::target(h, c[2] as f64, c[3] as f64 / 100., settle::Reach::HOUSE), &l);
                    }
                }
                for c in l.look() {
                    let i: i32 = c[1] + Blocks::H * (c[0] - X0 + Blocks::CS * (c[2] - Z0));
                    ck.T.get().set(i, c[3] as i16);
                    ck.D.get().set(i, c[4] as i8);
                }
            }
            if !f.paint.is_empty() {
                for c in f.paint.values().iter() {
                    let x: i32 = c[0] - X0;
                    let z: i32 = c[2] - Z0;
                    if x < 0 || z < 0 || x >= Blocks::CS || z >= Blocks::CS { continue; }
                    let b: i32 = Blocks::H * (x + Blocks::CS * z);
                    let mut y: i32 = min(Blocks::H - 4, c[1] + 5);
                    while y > c[1] - 7 && Blocks::st().KIND[ck.T.get()[b + y] as i32 & 255] as i32 != Blocks::K_SMOOTH as i32 { y -= 1; }
                    if y <= c[1] - 7 || (ck.T.get()[b + y] as i32) < 0 { continue; }
                    if c[3] != 0 {
                        ck.T.get().set(b + y, c[3] as i16);
                        if Blocks::st().KIND[ck.T.get()[b + y - 1] as i32 & 255] as i32 == Blocks::K_SMOOTH as i32 { ck.T.get().set(b + y - 1, c[3] as i16); }
                    }
                    let up: i32 = Blocks::st().KIND[ck.T.get()[b + y + 1] as i32 & 255] as i32;
                    if c[4] != 0 && (up == Blocks::K_AIR as i32 || up == Blocks::K_PLANT as i32) {
                        ck.T.get().set(b + y + 1, c[4] as i16);
                        if c[5] != 0 { ck.T.get().set(b + y + 2, c[5] as i16); }
                    }
                }
            }
            for c in f.cells.look() {
                let x: i32 = c[0] - X0;
                let z: i32 = c[2] - Z0;
                if x < 0 || z < 0 || x >= Blocks::CS || z >= Blocks::CS { continue; }
                let i: i32 = c[1] + Blocks::H * (x + Blocks::CS * z);
                let v: i32 = c[3];
                let old: i32 = ck.T.get()[i] as i32;
                if c[4] != 0 {
                    if c[4] > ck.D.get()[i] as i32 {
                        ck.D.get().set(i, c[4] as i8);
                        if c[4] > 0 { ck.T.get().set(i, v as i16); }
                    }
                    continue;
                }
                let k: i32 = Blocks::st().KIND[v & 255] as i32;
                if (k == Blocks::K_LEAF as i32 || k == Blocks::K_PLANT as i32 || k == Blocks::K_TRUNK as i32 || Props::hangs(v & 255))
                    && Blocks::st().KIND[old & 255] as i32 != Blocks::K_AIR as i32 && Blocks::st().KIND[old & 255] as i32 != Blocks::K_LEAF as i32
                    && Blocks::st().KIND[old & 255] as i32 != Blocks::K_PLANT as i32 { continue; }
                if Blocks::smooth(old) { ck.D.get().set(i, -128_i32 as i8); }
                ck.T.get().set(i, v as i16);
            }
            if !f.vol.peek().is_null() { f.vol.peek().lay(ck, X0, Z0); }
            for n in f.npcs.iter() {
                if n[0] >= X0 && n[0] < X0 + Blocks::CS && n[2] >= Z0 && n[2] < Z0 + Blocks::CS { np.add(n.clone()); }
            }
        }
        if !np.is_empty() {
            ck.npcs.set(Arr::<i32>::new(np.size() * Chunk::FOLK));
            {
                let mut i: i32 = 0;
                while i < np.size() {
                    np.get(i).copy_to(0, &ck.npcs.get(), i * Chunk::FOLK, Chunk::FOLK);
                    i += 1;
                }
            }
        }
    }
    pub fn shade(&self, ck: &Ref<Chunk>, x0: i32, z0: i32) {
        if self.shade.peek().is_null() { self.shade.set(Arr::<f32>::new(Blocks::CS * Blocks::CS)); } else { self.shade.get().fill(0.); }
        for j in -1..=2 {
            for i in -1..=2 {
                for t in self.trees_for(ck.cx.get() * 2 + i, ck.cz.get() * 2 + j).iter() {
                    if t.crown.get() <= 0. { continue; }
                    let x: i32 = t.x.get() - x0;
                    let z: i32 = t.z.get() - z0;
                    let r: i32 = (t.crown.get() + 1.).ceil() as i32;
                    let scale: f64 = 1. / ((t.crown.get() + 1.) * (t.crown.get() + 1.));
                    {
                        let mut b: i32 = max(0, z - r);
                        while b <= min(Blocks::CS - 1, z + r) {
                            {
                                let mut a: i32 = max(0, x - r);
                                while a <= min(Blocks::CS - 1, x + r) {
                                    let cover: f32 = (1. - ((a - x) * (a - x) + (b - z) * (b - z)) as f64 * scale) as f32;
                                    self.shade.peek().set(a + b * Blocks::CS, max(self.shade.peek()[a + b * Blocks::CS], cover));
                                    a += 1;
                                }
                            }
                            b += 1;
                        }
                    }
                }
            }
        }
    }
    pub fn plants(&self, ck: &Ref<Chunk>, X0: i32, Z0: i32, W: i32, y_top: i32, ch: bool) {
        let T: Arr<i16> = ck.T.get();
        for z in 0_i32..Blocks::CS {
            for x in 0_i32..Blocks::CS {
                let o: Ref<Col> = self.cols[x + 1 + (z + 1) * W].clone();
                let wx: i32 = X0 + x;
                let wz: i32 = Z0 + z;
                let base: i32 = (x + z * Blocks::CS) * Blocks::H;
                for y in (3 + 1..=min(y_top, Blocks::H - 8)).rev() {
                    let i: i32 = base + y;
                    let t: i32 = T[i] as i32;
                    if Blocks::st().KIND[t & 255] as i32 != Blocks::K_SMOOTH as i32 || t < 0 { continue; }
                    let isle: bool = y as f64 > o.h.get() + o.A.get() + 12.;
                    if T[i + 1] as i32 == Blocks::AIR && y >= Blocks::SEA - 1 {
                        if self.S.ecology.get() {
                            if (isle || (o.h.get() - y as f64).abs() < 3. + o.A.get() && o.s.get() < 0.91 && o.scar.get() < 0.3) && T[i
                                + 2] as i32 == Blocks::AIR {
                                let patch: f64 = self.N.n2(wx as f64 * 0.069 + 20., wz as f64 * 0.069) + 0.32 * o.patch.get();
                                T.set(i + 1, Ecology::ground(&o, t, self.shade.peek()[x + Blocks::CS * z] as f64, patch, self.N.hash(wx, wz, 41 + y),
                                    self.N.hash(wx, wz, 47 + y), isle) as i16);
                            }
                        } else if t == Blocks::GRASS {
                            let mut r: f64 = self.N.hash(wx, wz, 41 + y);
                            let fl: f64 = self.N.n2(wx as f64 * 0.035 + 20., wz as f64 * 0.035);
                            let k: f64 = self.N.n2(wx as f64 * 0.02 + 70., wz as f64 * 0.02 - 9.);
                            let pick: f64 = self.N.hash(wx, wz, 47 + y);
                            let mut p: i32 = 0;
                            let b: i32 = if isle { 0 } else { o.surface_bio.get() };
                            let tg: f64 = match b {
                                5 => { 0.20 }
                                6 => { 0.16 }
                                Gen::MARSH => { 0.22 }
                                Gen::MOOR | Gen::FIELDS => { 0.06 }
                                _ => { 0.085 }
                            };
                            let bloom: f64 = if isle { 0.16 } else {
                                match b {
                                    Gen::FIELDS => { if fl > -0.30 { 0.27 } else { 0.06 } }
                                    Gen::MOOR => { if fl > -0.12 { 0.34 } else { 0.05 } }
                                    0 | 3 => { if fl > 0.16 { 0.20 } else { 0.012 } }
                                    7 | Gen::BADLANDS => { 0.008 }
                                    _ => { if fl > 0.24 { 0.13 } else { 0.008 } }
                                }
                            };
                            let fern: f64 = match b { Gen::ELDER => { 0.17 } 6 | Gen::MARSH => { 0.10 } 1 | 8 | Gen::GLADE => { 0.055 } _ => { 0. } };
                            if r < tg { p = Blocks::TALLGRASS; } else if ({ r -= tg; r }) < bloom {
                                p = if b == Gen::MOOR { if pick < 0.9 { Blocks::HEATHER } else { Blocks::FL_WHITE } } else if b == Gen::FIELDS
                                    && k > 0.22 { Blocks::HEATHER } else if b == 2 { if pick < 0.8 { Blocks::FL_RED } else { Blocks::FL_YELLOW } } else if pick < 0.14 { Blocks::FL_WHITE } else if k > 0.3 { Blocks::FL_BLUE } else if k > 0. { Blocks::FL_YELLOW } else if k > -0.3 { Blocks::FL_WHITE } else { Blocks::FL_RED };
                            } else if ({ r -= bloom; r }) < fern { p = Blocks::FERN; } else if ({ r -= fern; r }) < 0.006 { p = Blocks::BERRY; } else if ({ r -= 0.006; r }) < (if b == Gen::GLADE { 0.05 } else if b == 1 || b == 2 || b == 8 || b == Gen::ELDER { 0.010 } else { 0. }) { p = Blocks::MUSHROOM; } else if r < (if b == Gen::GLADE { 0.09 } else if isle || b == 3 { 0.018 } else if b == Gen::ELDER { 0.014 } else { 0. }) { p = Blocks::MOONBLOOM; } else if r < (if b == Gen::GLADE { 0.13 } else { 0. }) { p = Blocks::GLOWCAP; } else if (o.h.get() < Blocks::SEA as f64 + 1.4 || o.edge.get() < 2.2 && o.wl.get() < 0.) && r < (if b == Gen::MARSH { 0.42 } else { 0.30 }) { p = Blocks::REED; }
                            if p != 0 { T.set(i + 1, p as i16); }
                        } else if (t == Blocks::SAND || t == Blocks::REDROCK) && y > Blocks::SEA {
                            if self.N.hash(wx, wz, 43) < (if o.bio.get() == Gen::BADLANDS { 0.02 } else { 0.008 }) { T.set(i + 1, Blocks::DEADBUSH as i16); }
                        } else if t == Blocks::SAND && y >= Blocks::SEA - 1 && o.T.get() < 0.5 && self.N.hash(wx, wz, 44) < 0.03 { T.set(i + 1,
                            Blocks::REED as i16); }
                    }
                    if (!self.S.ecology.get() || o.foam.get() < 0.04 && o.fall.get() == 0. && o.fx.get() * o.fx.get() + o.fz.get() * o.fz.get() < 0.12) && T[i
                        + 1] as i32 == Blocks::WATER && T[i + 2] as i32 == Blocks::AIR && (y >= Blocks::SEA - 4 && y < Blocks::SEA && o.edge.get() > 3.
                        || o.wl.get() > 0. && o.fx.get() * o.fx.get() + o.fz.get() * o.fz.get() < 0.3 && o.wl.get() > (y + 1) as f64) && o.land.get() > 0.98
                        && o.T.get() > -0.3 && self.N.hash(wx, wz, 45) < (if o.bio.get() == Gen::MARSH { 0.16 } else { 0.06 }) { T.set(i + 2,
                            Blocks::LILY as i16); }
                    if o.h.get() - y as f64 > 7. + o.A.get() {
                        let deep: bool = ch && y < 44;
                        if self.S.ecology.get() {
                            if t == Blocks::STONE || t == Blocks::SLATE || t == Blocks::MOSS || t == Blocks::REDROCK { Ecology::cavern(&T, i, y, o.hollow.get()
                                && y < 55, &self.N, wx, wz); }
                            continue;
                        }
                        if T[i + 1] as i32 == Blocks::AIR && T[i + 2] as i32 == Blocks::AIR {
                            let r: f64 = self.N.hash(wx * 3 + y, wz, 51);
                            let m: f64 = self.N.n3(wx as f64 * 0.05, y as f64 * 0.05, wz as f64 * 0.05);
                            if deep && r < 0.012 && T[i + 4] as i32 == Blocks::AIR && T[i + 5] as i32 == Blocks::AIR { T.set(i + 1,
                                Blocks::BIGGLOW as i16); } else if r < (if deep { 0.07 } else if m > 0.15 { 0.035 } else { 0.006 }) { T.set(i + 1,
                                Blocks::GLOWCAP as i16); } else if r > 0.965 { T.set(i + 1, Blocks::STALAG as i16); } else if deep && r > 0.93 { T.set(i + 1,
                                Blocks::FERN as i16); }
                        }
                        if T[i - 1] as i32 == Blocks::AIR && T[i - 2] as i32 == Blocks::AIR && self.N.hash(wx, wz * 3 + y, 52) < 0.035 { T.set(i - 1,
                            Blocks::STALAC as i16); }
                    }
                }
            }
        }
    }
    // ------------------------------------------------------------ start position: open country with a long view, near a village when possible
    pub fn find_spawn(&self) -> Arr<f64> {
        if Core::st().on.get() {
            let p: Arr<f64> = Core::spawn(&self.S);
            if !p.is_null() { return p; }
        }
        let o: Ref<Col> = Col::new();
        let q: Ref<Col> = Col::new();
        let mut best: Arr<f64> = arr![0., 0., self.column(0., 0., &o).h.get(), 0.];
        let mut bs: f64 = -1e9;
        let looked: i32 = 0;
        {
            let mut r: i32 = 0;
            while r < 2200 && !(bs > 5.2 && r > 300) {
                {
                    let mut k: i32 = 0;
                    let n: i32 = max(1, r / 40);
                    while k < n {
                        'c6: {
                            let a: f64 = k as f64 / n as f64 * 6.2832 + r as f64;
                            let x: f64 = rt::names::round(hpcore::exact::cos(a) * r as f64) as f64;
                            let z: f64 = rt::names::round(hpcore::exact::sin(a) * r as f64) as f64;
                            self.column(x, z, &o);
                            if o.h.get() < (Blocks::SEA + 4) as f64 || o.h.get() > (Blocks::SEA + 40) as f64 || o.mm.get() > 0.01 || o.edge.get() < 6.
                                || !(o.bio.get() == 0 || o.bio.get() == 3 || o.bio.get() == Gen::FIELDS || o.bio.get() == 1 && o.tree.get() < 0.3
                                || self.S.style.get() == Lands::NORTH && (o.bio.get() == 8 || o.bio.get() == Gen::MOOR || o.bio.get() == 7)) { break 'c6; }
                            let h: f64 = o.h.get();
                            let bio: i32 = o.bio.get();
                            if (self.column(x + 3., z, &q).h.get() - h).abs() + (self.column(x, z + 3., &q).h.get() - h).abs() > 1.8 { break 'c6; }
                            let mut seen: i32 = 1_i32 << bio;
                            let mut open: i32 = 0;
                            let mut view: f64 = -1.;
                            let mut by: f64 = 0.;
                            for j in 0..12 {
                                let b: f64 = j as f64 / 12. * 6.2832;
                                let mut near: f64 = 0.;
                                let mut far: f64 = 0.;
                                for d in (90..=330).step_by(80) {
                                    near = max(near, (self.column(x + hpcore::exact::cos(b) * d as f64, z + hpcore::exact::sin(b) * d as f64,
                                        &q).h.get() - h) / d as f64);
                                }
                                seen |= 1_i32 << q.bio.get();
                                for d in (700..=1900).step_by(400) {
                                    self.column(x + hpcore::exact::cos(b) * d as f64, z + hpcore::exact::sin(b) * d as f64, &q);
                                    if q.land.get() > 0.9 { seen |= 1_i32 << q.bio.get(); }
                                    far = max(far, q.h.get() - h);
                                }
                                if near < 0.07 { open += 1; }
                                let v: f64 = min(far, 110.) / 110. - near * 5.;
                                if v > view {
                                    view = v;
                                    by = b;
                                }
                            }
                            let mut sc: f64 = -r as f64 * 0.0006 + (if bio == 0 || bio == Gen::FIELDS { 0.3 } else { 0. }) + open as f64 * 0.16
                                + bit_count(seen) as f64 * 0.30 + view * 1.2;
                            let vl: Ref<town::Site> = self.site((x / self.spacing() as f64).floor() as i32, (z / self.spacing() as f64).floor() as i32);
                            if !vl.is_null() {
                                let d: f64 = hypot(vl.x.get() as f64 - x, vl.z.get() as f64 - z);
                                if d < vl.radius.get() + 25. { sc -= 2.; } else { sc += 1.3 * max(0., 1. - d / 420.); }
                            }
                            let mut bad: bool = !self.chasms_near(x, z, 30.).is_empty();
                            bad |= !self.doors_near(x, z, 30.).is_empty();
                            for f in self.features_near(x, z, 8., false).iter() {
                                if f.keep_clear.get() > 0. || !f.town.peek().is_null() { bad = true; }
                            }
                            if bad { break 'c6; }
                            if sc > bs {
                                bs = sc;
                                best = arr![x, z, h, by];
                            }
                        }
                        k += 1;
                    }
                }
                r += 60;
            }
        }
        best
    }
    /// How rich a chest is at a place: 0 in a village house, 1 to 2 in ruins, up to 5 in the deepest dungeon.
    pub fn loot_level(&self, x: i32, y: i32, z: i32) -> f64 {
        for s in self.deep_near(x as f64, z as f64, self.deep_reach() as f64).iter() {
            let d: Ref<Dungeon> = self.dungeon(&s);
            if !d.is_null() && d.holds(x as f64, y as f64, z as f64) {
                return min(5., 1.3 + s.might.get() * 2.6 + (if !d.vault.peek().is_null() && d.vault.peek()[0] == x && d.vault.peek()[1] == y
                    && d.vault.peek()[2] == z { 0.9 } else { 0. }));
            }
        }
        for s in self.summits_near(x as f64, z as f64, 30.).iter() {
            if (y - s.site.y.get()).abs() < 14 { return 5.; }
        }
        for s in self.standing(x as f64, z as f64, 32.).iter() {
            if (x - s.site.x.get()).abs() < s.site.type_.get().reach.get() && (z - s.site.z.get()).abs() < s.site.type_.get().reach.get()
                && y > s.top.get() - 4 { return s.level.get(); }
        }
        let ground: f64 = self.land(x as f64, z as f64, &Col::new()).h.get();
        let deep: f64 = ground - y as f64;
        if deep > 9. { min(5., 1.4 + deep / 45.) } else if y > 330 { 3.2 } else { (if self.near_site(x as f64, z as f64, 10.) { 0 } else { 1 }) as f64 }
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Col {
    /// Water level (-1 = dry), level above a fall, distance to the water's edge, current in m/s, white water 0 to 1, then level and half width of the nearest
    /// fresh water.
    pub near: Var<f64>,
    pub ww: Var<f64>,
    pub scar: Var<f64>,
    pub wl: Var<f64>,
    pub fall: Var<f64>,
    pub edge: Var<f64>,
    pub fx: Var<f64>,
    pub fz: Var<f64>,
    pub foam: Var<f64>,
    pub h: Var<f64>,
    pub mm: Var<f64>,
    pub T: Var<f64>,
    pub Hu: Var<f64>,
    pub V: Var<f64>,
    pub wd: Var<f64>,
    pub land: Var<f64>,
    pub river: Var<f64>,
    pub A: Var<f64>,
    pub s: Var<f64>,
    pub sx: Var<f64>,
    pub sz: Var<f64>,
    pub tree: Var<f64>,
    pub r: Var<f64>,
    pub g: Var<f64>,
    pub b: Var<f64>,
    pub bio: Var<i32>,
    pub surface_bio: Var<i32>,
    pub hollow: Var<bool>,
    pub habitat: Var<Ref<ecology::Profile>>,
    pub moisture: Var<f64>,
    pub patch: Var<f64>,
    pub bank: Var<f64>,
    pub exposure: Var<f64>,
}
impl rt::Obj for Col {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 236, name: "hp.Gen$Col", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.habitat, to); }
}
#[allow(dead_code)]
impl Col {
    pub fn new() -> Ref<Col> {
        let it = Ref::<Col>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.wl.set(-1.);
        self.edge.set(99.);
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Tree {
    pub x: Var<i32>,
    pub y: Var<i32>,
    pub z: Var<i32>,
    pub seed: Var<i32>,
    pub t: Var<Str>,
    pub snowy: Var<bool>,
    pub height: Var<i32>,
    pub reach: Var<i32>,
    pub lean: Var<i32>,
    pub slot: Var<i32>,
    pub rank: Var<f64>,
    pub crown: Var<f64>,
    pub pack: Var<f64>,
}
impl rt::Obj for Tree {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 237, name: "hp.Gen$Tree", above: &[] };
}
#[allow(dead_code)]
impl Tree {
    pub fn new() -> Ref<Tree> {
        let it = Ref::<Tree>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { self.pack.set(0.66); }
}

pub type Put = dyn Fn(i32, i32, i32, i32);

/// One immutable generation per world. All terrain, feature and LOD caches belong to it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Generation(pub i16);
#[derive(Default)]
pub struct GenerationData {}
rt::kinds!(Generation, GenerationData, GenerationStatics, "hp.Gen.Generation", ["CLASSIC", "FRONTIER", "ECOLOGY", "WILDS", "REALMS", "VAST", "TIDES"]);
/// What all of `Generation` share.
#[derive(Default)]
pub struct GenerationStatics { pub all: rt::shared::Kinds<Generation, GenerationData>, }
static GENERATION_STATICS: rt::shared::Statics<GenerationStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Generation {
    pub const CLASSIC: Generation = Generation(0);
    pub const FRONTIER: Generation = Generation(1);
    pub const ECOLOGY: Generation = Generation(2);
    pub const WILDS: Generation = Generation(3);
    pub const REALMS: Generation = Generation(4);
    /// REALMS with regions 2.5 to 4 times as wide.
    pub const VAST: Generation = Generation(5);
    /// VAST with beds and plants of their own under water, see core/src/waters.rs.
    pub const TIDES: Generation = Generation(6);
    #[inline]
    pub fn st() -> &'static GenerationStatics { GENERATION_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static GenerationStatics) { st.all.make(7, Generation); }
    pub fn construct(self) {}
    /// What a new world gets. REALMS and all after it are made by Rust alone, see core/src/realm.
    pub fn newest() -> Generation { if Core::st().on.get() { Generation::TIDES } else { Generation::WILDS } }
}

#[derive(Default)]
#[repr(C)]
pub struct Shared {
    pub generation: Fin<Generation>,
    pub frontier: Fin<bool>,
    pub ecology: Fin<bool>,
    pub wilds: Fin<bool>,
    pub realms: Fin<bool>,
    pub vast: Fin<bool>,
    pub tides: Fin<bool>,
    /// For surveys of the land alone: no towns, sites or dungeons are planned.
    pub bare: Var<bool>,
    pub n: Fin<Ref<Noise>>,
    pub chasms: Fin<Map<i64, Any>>,
    pub isles: Fin<Map<i64, Any>>,
    pub feats: Fin<Map<i64, Any>>,
    pub sites: Fin<Map<i64, Any>>,
    pub deeps: Fin<Map<i64, Any>>,
    pub craters: Fin<Map<i64, Arr<f64>>>,
    pub trees: Fin<Map<i64, List<Ref<Tree>>>>,
    pub candidates: Fin<Map<i64, List<Ref<Tree>>>>,
    // A town or dungeon can own megabytes of cells. Keep a small working set and
    // let abandoned plans go after long journeys. Actors keep their live plan alive.
    pub recent: Fin<Arr<Ref<Feature>>>,
    pub cursor: Var<i32>,
    pub rivers: Fin<Ref<rivers::Data>>,
    pub seed: Fin<i32>,
    /// The kind of world, see Lands.
    pub style: Fin<Lands>,
    pub planet: Fin<Ref<Planet>>,
    /// Chunks somebody had changed before there were lairs, which keep away from them.
    pub old: Var<Set<i64>>,
    /// The same from before the lizard folk came.
    pub older: Var<Set<i64>>,
    /// What land.rs has to know about this kind of world, in the order in which it reads it.
    pub numbers: Fin<Arr<f64>>,
    pub core: Vol<Seg>,
    pub lock_: Monitor,
}
impl rt::Obj for Shared {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 240, name: "hp.Gen$Shared", above: &[] };
    const WALL: u8 = 1;
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.generation, to);
        rt::cycles::see(&self.n, to);
        rt::cycles::see(&self.chasms, to);
        rt::cycles::see(&self.isles, to);
        rt::cycles::see(&self.feats, to);
        rt::cycles::see(&self.sites, to);
        rt::cycles::see(&self.deeps, to);
        rt::cycles::see(&self.craters, to);
        rt::cycles::see(&self.trees, to);
        rt::cycles::see(&self.candidates, to);
        rt::cycles::see(&self.recent, to);
        rt::cycles::see(&self.rivers, to);
        rt::cycles::see(&self.style, to);
        rt::cycles::see(&self.planet, to);
        rt::cycles::see(&self.old, to);
        rt::cycles::see(&self.older, to);
        rt::cycles::see(&self.numbers, to);
        self.core.see(to);
    }
}
#[allow(dead_code)]
impl Shared {
    pub fn new(seed: i32) -> Ref<Shared> {
        let it = Ref::<Shared>::alloc(); it.construct(seed); it
    }
    pub fn construct(&self, seed: i32) { self.construct_2(seed, Lands::WILD); }
    pub fn new_2(seed: i32, style: Lands) -> Ref<Shared> {
        let it = Ref::<Shared>::alloc(); it.construct_2(seed, style); it
    }
    pub fn construct_2(&self, seed: i32, style: Lands) { self.construct_3(seed, style, Generation::WILDS); }
    pub fn new_3(seed: i32, style: Lands, generation: Generation) -> Ref<Shared> {
        let it = Ref::<Shared>::alloc(); it.construct_3(seed, style, generation); it
    }
    pub fn construct_3(&self, seed: i32, style: Lands, generation: Generation) {
        Fin::init(&self.chasms, Map::new());
        Fin::init(&self.isles, Map::new());
        Fin::init(&self.feats, Map::new());
        Fin::init(&self.sites, Map::new());
        Fin::init(&self.deeps, Map::new());
        Fin::init(&self.craters, Map::new());
        Fin::init(&self.trees, Map::new());
        Fin::init(&self.candidates, Map::new());
        Fin::init(&self.recent, Arr::<Ref<Feature>>::new(128));
        Fin::init(&self.rivers, rivers::Data::new());
        self.old.set(Set::new());
        self.older.set(Set::new());
        Fin::init(&self.generation, generation);
        Fin::init(&self.frontier, generation != Generation::CLASSIC);
        Fin::init(&self.tides, generation == Generation::TIDES);
        Fin::init(&self.vast, self.tides.get() || generation == Generation::VAST);
        Fin::init(&self.realms, self.vast.get() || generation == Generation::REALMS);
        Fin::init(&self.wilds, self.realms.get() || generation == Generation::WILDS);
        Fin::init(&self.ecology, self.wilds.get() || generation == Generation::ECOLOGY);
        Fin::init(&self.seed, seed);
        Fin::init(&self.style, style);
        Fin::init(&self.n, Noise::new(seed));
        Fin::init(&self.planet, Planet::new(&self.n));
        let a: Arr<f64> = Arr::<f64>::new(15 + Gen::st().BIO.len() * 14 + 31 * 4 + 9);
        let mut k: i32 = 0;
        for v in arr![(if self.frontier.get() { 1 } else { 0 }) as f64, (if self.wilds.get() { 1 } else { 0 }) as f64,
            (if self.ecology.get() { 1 } else { 0 }) as f64, style.t0.get(), style.t1.get(), style.h0.get(), style.h1.get(), style.v0.get(), style.v1.get(),
            style.ranges.get(), style.tall.get(), style.swell.get(), style.trees.get(), style.wet.get(),
            Gen::st().BIO.len() as f64].iter() { a.set(rt::num::inc(&mut k), v); }
        for r in Gen::st().BIO.slice() {
            for v in r.iter() { a.set(rt::num::inc(&mut k), v); }
        }
        for r in Gen::st().SHAPE.slice() {
            for v in r.iter() { a.set(rt::num::inc(&mut k), v); }
        }
        for v in Gen::st().ID.iter() { a.set(rt::num::inc(&mut k), v as f64); }
        for i in 0..31 {
            let r: Arr<f64> = Ecology::woods(i);
            if !r.is_null() {
                a.set(k, 1.);
                r.copy_to(0, &a, k + 1, 3);
            }
            k += 4;
        }
        a.set(k, style.isles.get());
        a.set(k + 1, seed as f64);
        a.set(k + 2, style.ruins.get());
        a.set(k + 3, style.giants.get());
        a.set(k + 4, style.spires.get());
        a.set(k + 5, style.villages.get() as f64);
        a.set(k + 6, (if self.realms.get() { 1 } else { 0 }) as f64);
        a.set(k + 7, (if self.vast.get() { 1 } else { 0 }) as f64);
        a.set(k + 8, (if self.tides.get() { 1 } else { 0 }) as f64);
        Fin::init(&self.numbers, a.clone());
    }
    pub fn remember(&self, plan: &Ref<Feature>) {
        let _in = self.lock_.enter();
        self.recent.set(self.cursor.inc() & self.recent.len() - 1, plan.clone());
    }
    /// Has to be told before anybody asks for buildings.
    pub fn past(&self, a: &Set<i64>, b: &Set<i64>) {
        {
            let _in = self.lock_.enter(); self.old.set(a.clone());
            self.older.set(b.clone());
            self.core.set(Seg::NULL);
        }
    }
    /// The same world in Rust.
    pub fn core(&self) -> Seg {
        let mut c: Seg = self.core.get();
        if c.is_null() {
            {
                let _in = self.lock_.enter(); c = self.core.get();
                if c.is_null() {
                    c = Core::world(&me(self), &self.numbers);
                    if self.bare.get() || !self.old.peek().is_empty() || !self.older.peek().is_empty() { Core::before(&c, self.old.peek(), self.older.peek(),
                        self.bare.get()); }
                    self.core.set(c.clone());
                }
            }
        }
        c
    }
}

// ------------------------------------------------------------ large features: villages, ruins, ancient trees, crystal spires
#[derive(Default)]
#[repr(C)]
pub struct Feature {
    pub x: Var<i32>,
    pub y: Var<i32>,
    pub z: Var<i32>,
    pub keep_clear: Var<f64>,
    pub cells: Fin<List<Arr<i32>>>,
    // x,y,z,voxel,density(0 = plain block)
    pub npcs: Fin<List<Arr<i32>>>,
    /// Soil shaped up to the houses: x, z, base height, distance * 100.
    pub soil: Fin<Map<i64, Arr<i32>>>,
    pub foot: Fin<Set<i64>>,
    pub min_x: Var<i32>,
    pub max_x: Var<i32>,
    pub min_z: Var<i32>,
    pub max_z: Var<i32>,
    pub town: Var<Ref<Town>>,
    pub dungeon: Var<Ref<Dungeon>>,
    pub summit: Var<Ref<Summit>>,
    pub place: Var<Ref<Place>>,
    pub ruin: Var<Ref<Ruin>>,
    pub trail: Var<Ref<Trail>>,
    /// Voxels laid over the land, or null.
    pub vol: Var<Ref<dungeon::Vol>>,
    /// Ground colour and small things that stand on the natural ground: x, y, z, soil (0 keeps it), voxel, voxel above.
    pub paint: Fin<Map<i64, Arr<i32>>>,
    pub busy: Fin<Set<i64>>,
}
impl rt::Obj for Feature {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 241, name: "hp.Gen$Feature", above: &[] };
    const WATCHED: bool = true;
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.cells, to);
        rt::cycles::see(&self.npcs, to);
        rt::cycles::see(&self.soil, to);
        rt::cycles::see(&self.foot, to);
        rt::cycles::see(&self.town, to);
        rt::cycles::see(&self.dungeon, to);
        rt::cycles::see(&self.summit, to);
        rt::cycles::see(&self.place, to);
        rt::cycles::see(&self.ruin, to);
        rt::cycles::see(&self.trail, to);
        rt::cycles::see(&self.vol, to);
        rt::cycles::see(&self.paint, to);
        rt::cycles::see(&self.busy, to);
    }
}
#[allow(dead_code)]
impl Feature {
    pub fn new() -> Ref<Feature> {
        let it = Ref::<Feature>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.cells, List::new());
        Fin::init(&self.npcs, List::new());
        Fin::init(&self.soil, Map::new());
        Fin::init(&self.foot, Set::new());
        self.min_x.set(1_i32 << 30);
        self.max_x.set(-(1_i32 << 30));
        self.min_z.set(1_i32 << 30);
        self.max_z.set(-(1_i32 << 30));
        Fin::init(&self.paint, Map::new());
        Fin::init(&self.busy, Set::new());
    }
    pub fn grow(&self, X: i32, Z: i32) {
        self.min_x.set(min(self.min_x.get(), X));
        self.max_x.set(max(self.max_x.get(), X));
        self.min_z.set(min(self.min_z.get(), Z));
        self.max_z.set(max(self.max_z.get(), Z));
    }
    pub fn paint(&self, X: i32, Y: i32, Z: i32, soil: i32, v: i32, up: i32) {
        let o: Arr<i32> = self.paint.get(&Settle::key(X, Z));
        if !o.is_null() && (soil == Blocks::PATH && (o[3] == Blocks::TILTH || o[4] != 0) || soil == 0 && o[3] != 0) { return; }
        self.paint.put_quiet(Settle::key(X, Z), arr![X, Y, Z, soil, v, up]);
        self.grow(X, Z);
    }
    pub fn busy(&self, x0: i32, z0: i32, x1: i32, z1: i32) {
        for z in z0 >> 1..=z1 >> 1 {
            for x in x0 >> 1..=x1 >> 1 { self.busy.add(Settle::key(x, z)); }
        }
    }
    /// Nothing may grow here.
    pub fn taken(&self, X: i32, Z: i32) -> bool {
        if !self.town.peek().is_null() { self.busy.contains(&Settle::key(X >> 1, Z >> 1)) } else {
            self.keep_clear.get() > 0. && hypot((self.x.get() - X) as f64, (self.z.get() - Z) as f64) < self.keep_clear.get()
        }
    }
    pub fn stamp(&self, g: &Ref<Gen>, b: &Ref<Blueprint>, X: i32, Y: i32, Z: i32) { g.stamp(&me(self), b, X, Y, Z, 0); }
    /// The parts every plan has, from Rust: Plan.numbers in build/plan.rs.
    pub fn read(n: &Ref<core::Numbers>, v: &Arr<i16>, r: &Arr<i8>) -> Ref<Feature> {
        let f: Ref<Feature> = Feature::new();
        f.x.set(n.i());
        f.y.set(n.i());
        f.z.set(n.i());
        f.keep_clear.set(n.d());
        f.min_x.set(n.i());
        f.max_x.set(n.i());
        f.min_z.set(n.i());
        f.max_z.set(n.i());
        for k in (1..=n.i()).rev() { f.cells.add(n.set_i(5)); }
        for k in (1..=n.i()).rev() { f.npcs.add(n.set_i(Chunk::FOLK)); }
        for k in (1..=n.i()).rev() {
            let c: Arr<i32> = n.set_i(4);
            f.soil.put_quiet(Settle::key(c[0], c[1]), c.clone());
        }
        for k in (1..=n.i()).rev() { f.foot.add(Settle::key(n.i(), n.i())); }
        for k in (1..=n.i()).rev() {
            let c: Arr<i32> = n.set_i(6);
            f.paint.put_quiet(Settle::key(c[0], c[2]), c.clone());
        }
        for k in (1..=n.i()).rev() { f.busy.add(Settle::key(n.i(), n.i())); }
        let box_: bool = n.i() != 0;
        let b: Arr<i32> = n.set_i(6);
        if box_ { f.vol.set(dungeon::Vol::new(&b, v, r)); }
        f
    }
    pub fn add(&self, X: i32, Y: i32, Z: i32, v: i32, d: i32) {
        if Y < 2 || Y > Blocks::H - 3 { return; }
        self.cells.add(arr![X, Y, Z, v, d]);
        self.min_x.set(min(self.min_x.get(), X));
        self.max_x.set(max(self.max_x.get(), X));
        self.min_z.set(min(self.min_z.get(), Z));
        self.max_z.set(max(self.max_z.get(), Z));
    }
}

