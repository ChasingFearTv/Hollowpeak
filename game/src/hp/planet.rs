#[allow(unused_imports)]
use crate::prelude::*;

/// The endless planet: continents, oceans with groups of islands, and the states that share the land. Everything is worked out from the seed, so any place can
/// be asked for at any time.
#[derive(Default)]
#[repr(C)]
pub struct Planet {
    pub N: Fin<Ref<Noise>>,
    pub masses: Fin<Map<i64, Ref<Mass>>>,
    pub islands: Fin<Map<i64, Ref<Isle>>>,
    pub states: Fin<Map<i64, Ref<State>>>,
}
impl rt::Obj for Planet {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 343, name: "hp.Planet", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.N, to);
        rt::cycles::see(&self.masses, to);
        rt::cycles::see(&self.islands, to);
        rt::cycles::see(&self.states, to);
    }
}
/// What all of `Planet` share.
#[derive(Default)]
pub struct PlanetStatics {
    pub KINDS: Fin<Arr<Str>>,
    pub COLORS: Fin<Arr<Arr<i32>>>,
    pub A: Fin<Arr<Str>>,
    pub B: Fin<Arr<Str>>,
    pub C: Fin<Arr<Str>>,
    pub D: Fin<Arr<Str>>,
}
static PLANET_STATICS: rt::shared::Statics<PlanetStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Planet {
    pub const CC: f64 = 15000.;
    pub const IC: f64 = 2600.;
    pub const SC: f64 = 3700.;
    #[inline]
    pub fn st() -> &'static PlanetStatics { PLANET_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PlanetStatics) {
        Fin::init(&st.KINDS, arr![s!("Kingdom of"), s!("Duchy of"), s!("Free Lands of"), s!("Realm of"), s!("March of"), s!("Crown of"), s!("League of"),
            s!("Dominion of"), s!("Freehold of"), s!("Principality of")]);
        Fin::init(&st.COLORS, arr![arr![0x2f5fa8, 0xf0d070], arr![0xa83232, 0xf2e6cc], arr![0x2f7d4f, 0xe8e0b0], arr![0x6a3f98, 0xe8c860], arr![0xc8782c,
            0x2c3440], arr![0x2b8a92, 0xf4f0e0], arr![0x3a3f4c, 0xd84c3c], arr![0xe0b43c, 0x5a2f22], arr![0x8a2f58, 0xb8d8e0], arr![0x5c7a34, 0xf0c090],
            arr![0x20466a, 0xa8e0d8], arr![0xd8d4c8, 0x3860a0]]);
        Fin::init(&st.A, arr![s!("Vael"), s!("Thor"), s!("Quen"), s!("Mar"), s!("Osk"), s!("Bryn"), s!("Il"), s!("Ser"), s!("Kal"), s!("Dun"), s!("Eth"),
            s!("Ro"), s!("Lys"), s!("Hal"), s!("Tir"), s!("Mor"), s!("Cae"), s!("Wen"), s!("Aur"), s!("Fen"), s!("Gal"), s!("Nor"), s!("Sil"), s!("Ard"),
            s!("Bel"), s!("Ess"), s!("Har"), s!("Ys"), s!("Oro"), s!("Vin")]);
        Fin::init(&st.B, arr![s!("a"), s!("e"), s!("o"), s!("an"), s!("en"), s!("il"), s!("or"), s!("ar"), s!(""), s!(""), s!("i"), s!("um")]);
        Fin::init(&st.C, arr![s!("mark"), s!("wyn"), s!("holt"), s!("dale"), s!("gard"), s!("eth"), s!("une"), s!("ast"), s!("mere"), s!("ria"), s!("loss"),
            s!("stead"), s!("vane"), s!("moor"), s!("ora"), s!("is"), s!("wick"), s!("tan"), s!("relle"), s!("keth")]);
        Fin::init(&st.D, arr![s!("ia"), s!("ara"), s!("eon"), s!("ora"), s!("und"), s!("aris"), s!("essa"), s!("oth"), s!("ael"), s!("une")]);
    }
    pub fn new(n: &Ref<Noise>) -> Ref<Planet> {
        let it = Ref::<Planet>::alloc(); it.construct(n); it
    }
    pub fn construct(&self, n: &Ref<Noise>) {
        Fin::init(&self.masses, Map::new());
        Fin::init(&self.islands, Map::new());
        Fin::init(&self.states, Map::new());
        Fin::init(&self.N, n.clone());
    }
    pub fn mass(&self, i: i32, j: i32) -> Ref<Mass> {
        self.masses.compute_if_absent(Chunk::key(i, j), |&k: &i64| {
            let k = Some(k);
            let m: Ref<Mass> = Mass::new();
            let home: bool = i == 0 && j == 0;
            let g: f64 = if home { 0.08 } else { 0.27 };
            m.x.set((i as f64 + g * (2. * self.N.hash(i, j, 601) - 1.)) * Planet::CC);
            m.z.set((j as f64 + g * (2. * self.N.hash(i, j, 602) - 1.)) * Planet::CC);
            m.r.set(if home { 5600. + 900. * self.N.hash(i, j, 603) } else if self.N.hash(i, j, 604) < 0.12 { 900. } else { 3700. + 2900. * self.N.hash(i, j,
                603) });
            let a: f64 = self.N.hash(i, j, 605) * 3.1416;
            m.c.set(hpcore::exact::cos(a));
            m.s.set(hpcore::exact::sin(a));
            m.w.set(1. + 0.30 * self.N.hash(i, j, 606));
            m.name.set(self.name(i * 7919 + j * 104729 + 17, true));
            return m.clone();
        })
    }
    pub fn island(&self, i: i32, j: i32) -> Ref<Isle> {
        self.islands.compute_if_absent(Chunk::key(i, j), |&k: &i64| {
            let k = Some(k);
            let m: Ref<Isle> = Isle::new();
            let g: f64 = 0.16 + 0.62 * Noise::ss(-0.05, 0.35, self.N.n2(i as f64 * 0.31 + 8.3, j as f64 * 0.31 - 2.7));
            let h: f64 = self.N.hash(i, j, 611);
            m.x.set((i as f64 + 0.18 + 0.64 * self.N.hash(i, j, 612)) * Planet::IC);
            m.z.set((j as f64 + 0.18 + 0.64 * self.N.hash(i, j, 613)) * Planet::IC);
            m.r.set(if h > g { 0. } else { 150. + 800. * (self.N.hash(i, j, 614) * self.N.hash(i, j, 614)) });
            return m.clone();
        })
    }
    /// 1 in the middle of a continent, 0 at its rough edge, -1 far out at sea.
    pub fn inland(&self, x: f64, z: f64) -> f64 {
        let mut best: f64 = -1.;
        let ci: i32 = (x / Planet::CC + 0.5).floor() as i32;
        let cj: i32 = (z / Planet::CC + 0.5).floor() as i32;
        for i in ci - 1..=ci + 1 {
            for j in cj - 1..=cj + 1 { best = max(best, Planet::field(&self.mass(i, j), x, z)); }
        }
        best
    }
    pub fn field(m: &Ref<Mass>, x: f64, z: f64) -> f64 {
        let dx: f64 = x - m.x.get();
        let dz: f64 = z - m.z.get();
        let u: f64 = (dx * m.c.get() + dz * m.s.get()) / m.w.get();
        let v: f64 = (dz * m.c.get() - dx * m.s.get()) * m.w.get().sqrt();
        max(-1., 1. - (u * u + v * v).sqrt() / m.r.get())
    }
    pub fn isle(&self, x: f64, z: f64, rough: f64) -> f64 {
        let mut best: f64 = -1.;
        let ci: i32 = (x / Planet::IC).floor() as i32;
        let cj: i32 = (z / Planet::IC).floor() as i32;
        for i in ci - 1..=ci + 1 {
            for j in cj - 1..=cj + 1 {
                let m: Ref<Isle> = self.island(i, j);
                if m.r.get() > 0. { best = max(best, 1. - hypot(x - m.x.get(), z - m.z.get()) / (m.r.get() * (1. + rough))); }
            }
        }
        best
    }
    /// Height above the coast in noise units: below -.1 is sea, above .12 dry land, about 1 deep inland.
    pub fn coast(&self, x: f64, z: f64, wx: f64, wz: f64) -> f64 {
        let k: f64 = self.inland(x + 700. * self.N.n2(x * 0.00021, z * 0.00021 + 61.), z + 700. * self.N.n2(x * 0.00021 + 47., z * 0.00021));
        let fine: f64 = self.N.n2(wx * 0.0027 + 50., wz * 0.0027);
        let mid: f64 = self.N.n2(wx * 0.00058, wz * 0.00058);
        let mut c: f64 = 1.75 * k + 0.06 + mid * (if k > 0. { 0.62 - 0.25 * min(1., k) } else { 0.40 }) + fine * 0.24 + 0.7 * hpcore::exact::exp(-(x * x
            + z * z) / 1400000.);
        if c < 0.5 {
            let i: f64 = self.isle(x, z, 0.45 * mid + 0.30 * fine);
            if i > -0.4 {
                let e: f64 = i * 0.85 + 0.05 + fine * 0.10;
                let h: f64 = Noise::clamp(0.5 + 0.5 * (e - c) / 0.2, 0., 1.);
                c = Noise::lerp(c, e, h) + 0.2 * h * (1. - h);
            }
        }
        c
    }
    pub fn warp(&self, x: f64, z: f64, o: f64) -> f64 {
        460. * self.N.n2(x * 0.00082 + o, z * 0.00082 - o) + 110. * self.N.n2(x * 0.0041 - o, z * 0.0041 + o)
    }
    pub fn jx(&self, i: i32, j: i32) -> f64 { (i as f64 + 0.5 + 0.76 * (self.N.hash(i, j, 621) - 0.5)) * Planet::SC }
    pub fn jz(&self, i: i32, j: i32) -> f64 { (j as f64 + 0.5 + 0.76 * (self.N.hash(i, j, 622) - 0.5)) * Planet::SC }
    /// The state that claims a place, and how far away its border is, in metres (in out[0]).
    pub fn state(&self, x: f64, z: f64, out: &Arr<f64>) -> Ref<State> {
        let wx: f64 = x + self.warp(x, z, 13.);
        let wz: f64 = z + self.warp(x, z, 87.);
        let mut d1: f64 = 1e18;
        let mut d2: f64 = 1e18;
        let ci: i32 = (wx / Planet::SC).floor() as i32;
        let cj: i32 = (wz / Planet::SC).floor() as i32;
        let mut bi: i32 = 0;
        let mut bj: i32 = 0;
        for i in ci - 1..=ci + 1 {
            for j in cj - 1..=cj + 1 {
                let dx: f64 = self.jx(i, j) - wx;
                let dz: f64 = self.jz(i, j) - wz;
                let d: f64 = (dx * dx + dz * dz).sqrt();
                if d < d1 {
                    d2 = d1;
                    d1 = d;
                    bi = i;
                    bj = j;
                } else if d < d2 { d2 = d; }
            }
        }
        if !out.is_null() { out.set(0, (d2 - d1) / 2.); }
        let I: i32 = bi;
        let J: i32 = bj;
        self.states.compute_if_absent(Chunk::key(bi, bj), |&k: &i64| {
            let k = Some(k);
            let s: Ref<State> = State::new();
            s.key.set(k.unwrap_or_else(|| rt::shared::null()));
            s.x.set(self.jx(I, J));
            s.z.set(self.jz(I, J));
            s.name.set(self.name(I * 73856093 ^ J * 19349663, false));
            s.kind.set(Planet::st().KINDS[(self.N.hash(I, J, 623) * Planet::st().KINDS.len() as f64) as i32].clone());
            let c: Arr<i32> = Planet::st().COLORS[(self.N.hash(I, J, 624) * Planet::st().COLORS.len() as f64) as i32].clone();
            s.a.set(c[0]);
            s.b.set(c[1]);
            return s.clone();
        })
    }
    /// Name of the continent or sea around a place. c is the coast value there.
    pub fn region(&self, x: f64, z: f64, c: f64) -> Str {
        let X: f64 = x + 700. * self.N.n2(x * 0.00021, z * 0.00021 + 61.);
        let Z: f64 = z + 700. * self.N.n2(x * 0.00021 + 47., z * 0.00021);
        let mut best: f64 = -2.;
        let mut at: Ref<Mass> = Ref::NULL;
        let ci: i32 = (X / Planet::CC + 0.5).floor() as i32;
        let cj: i32 = (Z / Planet::CC + 0.5).floor() as i32;
        for i in ci - 1..=ci + 1 {
            for j in cj - 1..=cj + 1 {
                let m: Ref<Mass> = self.mass(i, j);
                let f: f64 = Planet::field(&m, X, Z);
                if f > best {
                    best = f;
                    at = m.clone();
                }
            }
        }
        if best > -0.12 && c > -0.1 { return at.name.get(); }
        let i: i32 = (x / 14000. + 0.5).floor() as i32;
        let j: i32 = (z / 14000. + 0.5).floor() as i32;
        let n: Str = self.name(i * 6151 + j * 12289 + 5, true);
        if c > -0.1 { cat!(self.name(i * 6151 + j * 12289 + 6, true), " Isles") } else if self.N.hash(i, j, 631) < 0.5 { cat!("Sea of ", n) } else { cat!(n,
            " Ocean") }
    }
    pub fn name(&self, s: i32, big: bool) -> Str {
        let a: f64 = self.N.hash(s, 1, 641);
        let b: f64 = self.N.hash(s, 2, 642);
        let c: f64 = self.N.hash(s, 3, 643);
        let p: Str = Planet::st().A[(a * Planet::st().A.len() as f64) as i32].clone();
        let mut q: Str = Planet::st().B[(b * Planet::st().B.len() as f64) as i32].clone();
        let r: Str = if big { Planet::st().D[(c * Planet::st().D.len() as f64) as i32].clone() } else { Planet::st().C[(c * Planet::st().C.len() as f64) as i32].clone() };
        if q.len() > 0 && s!("aeiouy").index_of(q.char_at(q.len() - 1) as i32) >= 0
            && s!("aeiou").index_of(r.char_at(0) as i32) >= 0 { q = if big { cat!(q.char_at(0), "n") } else { s!("") }; }
        cat!(p, if big && q.is_empty() { s!("an") } else { q.clone() }, r)
    }
}

/// A state: its name, what it calls itself, its two colours, where it lies, and the landmass it is part of.
#[derive(Default)]
#[repr(C)]
pub struct State {
    pub key: Var<i64>,
    pub name: Var<Str>,
    pub kind: Var<Str>,
    pub a: Var<i32>,
    pub b: Var<i32>,
    pub x: Var<f64>,
    pub z: Var<f64>,
}
impl rt::Obj for State {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 344, name: "hp.Planet$State", above: &[] };
}
#[allow(dead_code)]
impl State {
    pub fn new() -> Ref<State> {
        let it = Ref::<State>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn full(&self) -> Str { cat!(self.kind.get(), " ", self.name.get()) }
}

/// Middle, main radius, turn and stretch of a continent.
#[derive(Default)]
#[repr(C)]
pub struct Mass {
    pub x: Var<f64>,
    pub z: Var<f64>,
    pub r: Var<f64>,
    pub c: Var<f64>,
    pub s: Var<f64>,
    pub w: Var<f64>,
    pub name: Var<Str>,
}
impl rt::Obj for Mass {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 345, name: "hp.Planet$Mass", above: &[] };
}
#[allow(dead_code)]
impl Mass {
    pub fn new() -> Ref<Mass> {
        let it = Ref::<Mass>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

#[derive(Default)]
#[repr(C)]
pub struct Isle {
    pub x: Var<f64>,
    pub z: Var<f64>,
    pub r: Var<f64>,
}
impl rt::Obj for Isle {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 346, name: "hp.Planet$Isle", above: &[] };
}
#[allow(dead_code)]
impl Isle {
    pub fn new() -> Ref<Isle> {
        let it = Ref::<Isle>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

