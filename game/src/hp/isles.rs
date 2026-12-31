#[allow(unused_imports)]
use crate::prelude::*;

/// Floating islands: pieces torn out of the land, with broken rock layers, hanging spires, loose rubble, ponds that spill over the rim, and rising wind that
/// carries a glider up.
#[derive(Default)]
#[repr(C)]
pub struct Isles {
    pub g: Fin<Ref<Gen>>,
    pub N: Fin<Ref<Noise>>,
    pub c: Fin<Ref<gen_::Col>>,
    // the column being looked at
    pub act: Fin<Arr<Ref<Lobe>>>,
    pub rel: Fin<Arr<f64>>,
    pub n: Var<i32>,
    pub surf: Var<f64>,
    pub small: Var<f64>,
    /// After at(): surface height above the point, and how deep the point lies in its rock mass (0 to 1).
    pub top_at: Var<f64>,
    pub deep_at: Var<f64>,
    pub wet: Var<f64>,
    pub cut: Var<f64>,
    pub puff: Var<f64>,
}
impl rt::Obj for Isles {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 272, name: "hp.Isles", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.N, to);
        rt::cycles::see(&self.c, to);
        rt::cycles::see(&self.act, to);
        rt::cycles::see(&self.rel, to);
    }
}
/// What all of `Isles` share.
#[derive(Default)]
pub struct IslesStatics { pub NONE: Fin<Any>, }
static ISLES_STATICS: rt::shared::Statics<IslesStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Isles {
    pub const CELL: i32 = 340;
    pub const FAR: f64 = 120.;
    pub const PLAIN: i32 = 0;
    pub const CRAG: i32 = 1;
    pub const SPLIT: i32 = 2;
    pub const RUIN: i32 = 3;
    pub const WIND: f64 = 5.5;
    #[inline]
    pub fn st() -> &'static IslesStatics { ISLES_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static IslesStatics) { Fin::init(&st.NONE, Any::fresh()); }
    pub fn new(g: &Ref<Gen>) -> Ref<Isles> {
        let it = Ref::<Isles>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Gen>) {
        Fin::init(&self.c, gen_::Col::new());
        Fin::init(&self.act, Arr::<Ref<Lobe>>::new(40));
        Fin::init(&self.rel, Arr::<f64>::new(40));
        Fin::init(&self.g, g.clone());
        Fin::init(&self.N, g.N.clone());
    }
    // ------------------------------------------------------------ placing
    pub fn near(&self, x: f64, z: f64, rad: f64) -> List<Ref<Isle>> {
        let out: List<Ref<Isle>> = List::new();
        let q: f64 = rad + Isles::FAR;
        {
            let mut i: i32 = ((x - q) / Isles::CELL as f64).floor() as i32;
            while i as f64 <= ((x + q) / Isles::CELL as f64).floor() {
                {
                    let mut j: i32 = ((z - q) / Isles::CELL as f64).floor() as i32;
                    while j as f64 <= ((z + q) / Isles::CELL as f64).floor() {
                        let s: Ref<Isle> = self.cell(i, j);
                        if !s.is_null() && hypot(s.x.get() - x, s.z.get() - z) < rad + s.reach.get() { out.add(s.clone()); }
                        j += 1;
                    }
                }
                i += 1;
            }
        }
        out
    }
    /// Isles whose middle lies in a square.
    pub fn in_(&self, x0: i32, z0: i32, size: i32) -> List<Ref<Isle>> {
        let out: List<Ref<Isle>> = List::new();
        {
            let mut i: i32 = floor_div(x0, Isles::CELL);
            while i <= floor_div(x0 + size, Isles::CELL) {
                {
                    let mut j: i32 = floor_div(z0, Isles::CELL);
                    while j <= floor_div(z0 + size, Isles::CELL) {
                        let s: Ref<Isle> = self.cell(i, j);
                        if !s.is_null() && s.x.get() >= x0 as f64 && s.z.get() >= z0 as f64 && s.x.get() < (x0 + size) as f64 && s.z.get() < (z0
                            + size) as f64 { out.add(s.clone()); }
                        j += 1;
                    }
                }
                i += 1;
            }
        }
        out
    }
    pub fn cell(&self, gx: i32, gz: i32) -> Ref<Isle> {
        let k: i64 = Chunk::key(gx, gz);
        let mut o: Any = self.g.S.isles.get(&k);
        if o.is_null() {
            let s: Ref<Isle> = self.build(gx, gz);
            o = if s.is_null() { Isles::st().NONE.clone() } else { Any::of(s.clone()) };
            let old: Any = self.g.S.isles.put_if_absent(k, o.clone());
            if !old.is_null() { o = old.clone(); }
        }
        if o == Isles::st().NONE { Ref::NULL } else { o.take::<Ref<Isle>>() }
    }
    pub fn lobe(&self, x: f64, z: f64, r: f64, deep: f64, top: f64, pow: f64, loose: bool) -> Ref<Lobe> {
        let l: Ref<Lobe> = Lobe::new();
        l.x.set(x);
        l.z.set(z);
        l.r.set(r);
        l.deep.set(deep);
        l.top.set(top);
        l.pow.set(pow);
        l.loose.set(loose);
        l
    }
    pub fn build(&self, gx: i32, gz: i32) -> Ref<Isle> {
        if self.N.hash(gx, gz, 191) > self.g.S.style.get().isles.get() { return Ref::NULL; }
        let r: Ref<noise::Rng> = noise::Rng::new((self.N.hash(gx, gz, 192) * 2147483647.) as i32);
        let s: Ref<Isle> = Isle::new();
        s.R.set(9. + 46. * hpcore::exact::pow(r.next(), 2.2));
        s.x.set((gx as f64 + 0.2 + 0.6 * r.next()) * Isles::CELL as f64);
        s.z.set((gz as f64 + 0.2 + 0.6 * r.next()) * Isles::CELL as f64);
        s.seed.set(r.set_next(9000));
        let R: f64 = s.R.get();
        let k: f64 = r.next();
        if hypot(s.x.get(), s.z.get()) < 60. + R { return Ref::NULL; }
        s.kind.set(if R < 14. || k < 0.34 { Isles::PLAIN } else if k < 0.60 { Isles::CRAG } else if k < 0.80 { Isles::SPLIT } else { Isles::RUIN });
        let D: f64 = s.deep.put(R * (0.85 + 0.65 * r.next()) * (if R < 14. { 1.45 } else { 1. }));
        let l: List<Ref<Lobe>> = List::new();
        l.add(self.lobe(s.x.get(), s.z.get(), R * 0.80, D, 0., 0.62, false));
        {
            let mut i: i32 = 2 + r.set_next(4);
            let a0: i32 = r.set_next(360);
            let m: i32 = i;
            while i > 0 {
                let a: f64 = a0 as f64 * 0.01745 + i as f64 * 6.283 / m as f64 + (r.next() - 0.5) * 0.9;
                let q: f64 = R * (0.42 + 0.34 * r.next());
                l.add(self.lobe(s.x.get() + hpcore::exact::cos(a) * q, s.z.get() + hpcore::exact::sin(a) * q, R * (0.30 + 0.28 * r.next()), D * (0.34
                    + 0.52 * r.next()), 0., 0.55 + 0.5 * r.next(), false));
                i -= 1;
            }
        }
        for i in (1..=3 + (R / 9.) as i32).rev() {
            let a: f64 = r.next() * 6.283;
            let q: f64 = R * 0.58 * r.next().sqrt();
            let e: f64 = q / R;
            l.add(self.lobe(s.x.get() + hpcore::exact::cos(a) * q, s.z.get() + hpcore::exact::sin(a) * q, max(2.2, R * (0.11 + 0.15 * r.next())),
                D * (1.02 - 0.5 * e) * (0.72 + 0.46 * r.next()), -D * 0.16, 1.05, false));
        }
        // hanging spires
        for i in (1..=3 + r.set_next(5) + (R / 14.) as i32).rev() {
            let a: f64 = r.next() * 6.283;
            let q: f64 = R * (1.12 + 0.62 * r.next()) + 2.;
            let e: f64 = 1.4 + (R * 0.11 + 1.) * r.next() * r.next() * 1.7;
            l.add(self.lobe(s.x.get() + hpcore::exact::cos(a) * q, s.z.get() + hpcore::exact::sin(a) * q, e, e * (1.3 + 1.1 * r.next()),
                (r.next() * 1.15 - 0.85) * D * 0.7, 0.8, true));
        }
        // rubble that broke off
        s.lobes.set(l.to_arr());
        let mut deepest: f64 = 0.;
        for q in s.lobes.peek().slice() {
            s.reach.set(max(s.reach.get(), hypot(q.x.get() - s.x.get(), q.z.get() - s.z.get()) + q.r.get() * 1.45 + 2.));
            deepest = max(deepest, if q.loose.get() { q.deep.get() - q.top.get() } else { q.deep.get() - q.top.get() });
        }
        let mut mh: f64 = Blocks::SEA as f64;
        for i in 0..19 {
            let a: f64 = i as f64 * 2.4;
            let q: f64 = s.reach.get() * (i as f64 / 18.).sqrt();
            self.g.column(s.x.get() + hpcore::exact::cos(a) * q, s.z.get() + hpcore::exact::sin(a) * q, &self.c);
            mh = max(mh, self.c.h.get() + self.c.mm.get() * 9.);
            if i == 0 { s.bio.set(if self.c.mm.get() > 0.45 { 8 } else { self.c.bio.get() }); }
        }
        s.y.set(max((Blocks::SEA + 58) as f64 + 130. * hpcore::exact::pow(r.next(), 1.4), mh + deepest + 15.).floor());
        s.lo.set((s.y.get() - deepest - 6.) as i32);
        let peak: f64 = if s.kind.get() == Isles::CRAG { R * (0.62 + 0.4 * r.next()) } else { 0. };
        s.hi.set((s.y.get() + peak * 1.2 + 9.) as i32);
        if s.hi.get() > Blocks::H - 34 { return Ref::NULL; }
        for q in s.lobes.peek().slice() {
            if q.loose.get() { q.top.add(s.y.get()); }
        }
        let a: f64 = r.next() * 6.283;
        s.ca.set(hpcore::exact::cos(a));
        s.sa.set(hpcore::exact::sin(a));
        let t: f64 = (r.next() - 0.5) * 0.16;
        s.tx.set(-s.sa.get() * t);
        s.tz.set(s.ca.get() * t);
        s.px.set(s.x.get() + s.ca.get() * R * 0.26);
        s.pz.set(s.z.get() + s.sa.get() * R * 0.26);
        s.peak_h.set(peak);
        self.rim(&s);
        if s.kind.get() != Isles::CRAG && R > 13. || R > 24. { self.brook(&s, &r); }
        self.wind(&s, &r);
        if s.brook.get() { self.rim(&s); }
        self.plant(&s, &r);
        s
    }
    pub fn rim(&self, s: &Ref<Isle>) {
        for i in 0..48 {
            let a: f64 = i as f64 * 6.28318 / 48.;
            let x: f64 = hpcore::exact::cos(a);
            let z: f64 = hpcore::exact::sin(a);
            let mut q: f64 = s.R.get() * 1.35;
            {
                'l2: while q > 1. {
                    'c1: {
                        if self.column(s, s.x.get() + x * q, s.z.get() + z * q, false) == 0 { break 'c1; }
                        if self.at(s, s.x.get() + x * q, self.surf.get() - 1.7, s.z.get() + z * q, false) > 0. { break 'l2; }
                    }
                    q -= 0.5;
                }
            }
            s.rim.set(i, q);
        }
    }
    pub fn brook(&self, s: &Ref<Isle>, r: &Ref<noise::Rng>) {
        if r.next() > 0.72 { return; }
        let a0: i32 = r.set_next(48);
        let mut best_d: f64 = 9.;
        for i in 0..24 {
            let k: i32 = (a0 + i * 2) % 48;
            let a: f64 = k as f64 * 6.28318 / 48.;
            let dx: f64 = hpcore::exact::cos(a);
            let dz: f64 = hpcore::exact::sin(a);
            let lx: f64 = s.x.get() + dx * s.rim[k];
            let lz: f64 = s.z.get() + dz * s.rim[k];
            let back: f64 = min(15., s.rim[k] * 0.62);
            if s.kind.get() == Isles::CRAG && dx * s.ca.get() + dz * s.sa.get() > -0.2 { continue; }
            let mut ok: bool = true;
            {
                let mut q: f64 = -back - 5.;
                while q < 2. && ok {
                    self.g.column(lx + dx * q, lz + dz * q, &self.c);
                    ok = self.c.wl.get() < 0. && self.c.h.get() > (Blocks::SEA + 1) as f64 && self.c.edge.get() > 3.;
                    q += 2.5;
                }
            }
            if !ok { continue; }
            let drop: f64 = s.y.get() - Blocks::SEA as f64;
            let X: f64 = lx + dx * (1.5 + drop * 0.012);
            let Z: f64 = lz + dz * (1.5 + drop * 0.012);
            self.g.column(X, Z, &self.c);
            let land: f64 = if self.c.wl.get() >= 0. { self.c.wl.get() } else if self.c.h.get() < (Blocks::SEA - 1) as f64 { Blocks::SEA as f64 - 0.12 } else { 0. };
            let mut pr: f64 = 0.;
            let mut pl: f64 = 0.;
            let mut d: f64 = 0.;
            if land == 0. {
                if self.c.mm.get() > 0.3 || self.c.edge.get() < 16. || self.c.h.get() < (Blocks::SEA + 3) as f64 { continue; }
                pr = 4.2 + s.R.get() * 0.07;
                let mut lo: f64 = self.c.h.get();
                let mut hi: f64 = self.c.h.get();
                for q in 0..14 {
                    self.g.column(X + hpcore::exact::cos(q as f64 * 0.449) * pr * 1.25, Z + hpcore::exact::sin(q as f64 * 0.449) * pr * 1.25, &self.c);
                    lo = min(lo, self.c.h.get());
                    hi = max(hi, self.c.h.get());
                }
                d = hi - lo;
                pl = if lo.floor() + 0.5 > lo - 0.05 { lo - 0.2 } else { lo - 0.1 };
                if d > 2.6 || d >= best_d || !self.g.clear(X, Z, 20.) { continue; }
            }
            best_d = d;
            s.brook.set(true);
            s.lx.set(lx);
            s.lz.set(lz);
            s.dx.set(dx);
            s.dz.set(dz);
            s.w.set(0.85 + s.R.get() * 0.020);
            s.level.set(s.y.get() + 0.6);
            s.sx.set(lx - dx * back);
            s.sz.set(lz - dz * back);
            s.sr.set(2.4 + s.R.get() * 0.065);
            s.land.set(if land == 0. { pl } else { land });
            s.pool_x.set(X);
            s.pool_z.set(Z);
            s.pool_r.set(pr);
            s.pool_l.set(pl);
            if d < 0.8 { break; }
        }
    }
    pub fn wind(&self, s: &Ref<Isle>, r: &Ref<noise::Rng>) {
        let a0: i32 = r.set_next(48);
        for i in 0_i32..48 {
            let k: i32 = (a0 + i * 7) % 48;
            let a: f64 = k as f64 * 6.28318 / 48.;
            let q: f64 = s.rim[k] + Isles::WIND + 2.5;
            let X: f64 = s.x.get() + hpcore::exact::cos(a) * q;
            let Z: f64 = s.z.get() + hpcore::exact::sin(a) * q;
            if s.brook.get() && hypot(X - s.pool_x.get(), Z - s.pool_z.get()) < 14. { continue; }
            let mut free: bool = true;
            for l in s.lobes.peek().slice() {
                if l.loose.get() && hypot(l.x.get() - X, l.z.get() - Z) < l.r.get() * 1.4 + Isles::WIND { free = false; }
            }
            self.g.column(X, Z, &self.c);
            if !free || self.c.h.get() < (Blocks::SEA + 2) as f64 || self.c.edge.get() < 9. || self.c.mm.get() > 0.5 { continue; }
            let h: f64 = self.c.h.get();
            self.g.column(X + 3., Z, &self.c);
            let e: f64 = (self.c.h.get() - h).abs();
            self.g.column(X, Z + 3., &self.c);
            if max(e, (self.c.h.get() - h).abs()) > 2.4 { continue; }
            s.ux.set(X);
            s.uz.set(Z);
            s.ug.set(h);
            return;
        }
    }
    pub fn plant(&self, s: &Ref<Isle>, r: &Ref<noise::Rng>) {
        self.g.column(s.x.get(), s.z.get(), &self.c);
        let thick: f64 = Noise::clamp(self.c.tree.get(), 0.08, 0.9);
        let want: i32 = (s.R.get() * s.R.get() * 0.030 * (0.25 + thick)) as i32 + 1;
        {
            let mut i: i32 = 0;
            while i < want * 2 && s.trees.size() < want {
                'c3: {
                    let a: f64 = r.next() * 6.283;
                    let q: f64 = r.next().sqrt() * 0.93;
                    let k: i32 = (a / 6.28318 * 48.) as i32 % 48;
                    let x: i32 = (s.x.get() + hpcore::exact::cos(a) * q * s.rim[k]).floor() as i32;
                    let z: i32 = (s.z.get() + hpcore::exact::sin(a) * q * s.rim[k]).floor() as i32;
                    if self.column(s, x as f64 + 0.5, z as f64 + 0.5, false) == 0 { break 'c3; }
                    let h: f64 = self.surf.get();
                    if self.wet.get() < 1.6 || s.kind.get() == Isles::RUIN && hypot(x as f64 - s.x.get(), z as f64 - s.z.get()) < 9. { break 'c3; }
                    self.column(s, x as f64 + 1.5, z as f64 + 0.5, false);
                    let mut e: f64 = (self.surf.get() - h).abs();
                    self.column(s, x as f64 + 0.5, z as f64 + 1.5, false);
                    e = max(e, (self.surf.get() - h).abs());
                    if e > 0.85 { break 'c3; }
                    let y: i32 = self.ground(s, x, z);
                    if y < 0 { break 'c3; }
                    let mut close: bool = false;
                    for t in s.trees.look() { close |= (t.x.get() - x).abs() + (t.z.get() - z).abs() < 5; }
                    if close { break 'c3; }
                    let p: f64 = r.next();
                    let t: Ref<gen_::Tree> = gen_::Tree::new();
                    t.x.set(x);
                    t.y.set(y);
                    t.z.set(z);
                    t.seed.set(r.set_next(1000000));
                    t.t.set(match s.bio.get() {
                        0 | Gen::FIELDS => { if p < 0.6 { s!("oak") } else { s!("birch") } }
                        1 => { if p < 0.6 { s!("oak") } else { s!("birch") } }
                        2 => { if p < 0.85 { s!("autumn") } else { s!("birch") } }
                        3 => { s!("cherry") }
                        4 | Gen::BADLANDS => { if p < 0.5 { s!("acacia") } else { s!("cactus") } }
                        5 => { s!("acacia") }
                        6 => { if p < 0.5 { s!("jungle") } else { s!("joak") } }
                        Gen::MARSH => { s!("willow") }
                        Gen::ELDER => { if p < 0.7 { s!("joak") } else { s!("oak") } }
                        Gen::GLADE => { if p < 0.75 { s!("shroom") } else { s!("birch") } }
                        _ => { s!("pine") }
                    });
                    if self.g.S.ecology.get() {
                        let cold: bool = s.bio.get() == 7 || s.bio.get() == 29 || y > Blocks::SEA + 200;
                        t.t.set(if cold { s!("pine") } else { Ecology::of(s.bio.get()).pick(p) });
                        if t.t.peek().is_null() || t.t.peek().equals(&s!("giant")) || t.t.peek().equals(&s!("willow")) { t.t.set(Ecology::of(13).pick(p)); }
                        if q > 0.8 || s.kind.get() == Isles::RUIN && hypot(x as f64 - s.x.get(), z as f64 - s.z.get()) < 14. { break 'c3; }
                        Grove::size(&t, 13, 0.5 + 0.45 * q, &self.N, 0, self.g.S.wilds.get());
                        t.snowy.set(cold);
                    }
                    s.trees.add(t.clone());
                }
                i += 1;
            }
        }
    }
    /// Highest solid voxel of an isle in a column, or -1.
    pub fn ground(&self, s: &Ref<Isle>, x: i32, z: i32) -> i32 {
        if self.column(s, x as f64 + 0.5, z as f64 + 0.5, true) == 0 { return -1; }
        let mut y: i32 = self.surf.get() as i32 + 2;
        {
            let mut k: i32 = 0;
            while k < 8 {
                if self.at(s, x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5, true) > 0. { return y; }
                k += 1;
                y -= 1;
            }
        }
        -1
    }
    // ------------------------------------------------------------ shape
    pub fn hill(&self, s: &Ref<Isle>, x: f64, z: f64) -> f64 {
        let mut h: f64 = s.y.get() + 2.1 * self.N.n2(x * 0.034 + s.seed.get() as f64, z * 0.034) + 0.7 * self.N.n2(x * 0.11, z * 0.11 + s.seed.get() as f64)
            + s.tx.get() * (x - s.x.get()) + s.tz.get() * (z - s.z.get());
        if s.peak_h.get() > 0. {
            let p: f64 = 1. - hypot(x - s.px.get(), z - s.pz.get()) / (s.R.get() * 0.62) + 0.22 * self.N.n2(x * 0.06 + 9., z * 0.06 + s.seed.get() as f64);
            if p > 0. {
                let e: f64 = 1. - self.N.n2(x * 0.085 + s.seed.get() as f64, z * 0.085).abs();
                h += s.peak_h.get() * hpcore::exact::pow(min(1., p), 1.35) * (0.55 + 0.6 * e * e);
            }
        }
        if s.kind.get() == Isles::SPLIT { h -= Noise::ss(-0.5, 0.5, self.side(s, x, z)) * (1.6 + s.R.get() * 0.085); }
        self.wet.set(99.);
        if s.brook.get() {
            let ax: f64 = x - s.lx.get();
            let az: f64 = z - s.lz.get();
            let along: f64 = ax * s.dx.get() + az * s.dz.get();
            let off: f64 = -ax * s.dz.get() + az * s.dx.get();
            let len: f64 = hypot(s.sx.get() - s.lx.get(), s.sz.get() - s.lz.get());
            let chan: f64 = if along < -len || along > 5. { 99. } else {
                (off - 0.9 * hpcore::exact::sin((along + len) * 0.42) * Noise::ss(0., 4., -along) * Noise::ss(0., 4., along + len)).abs() - s.w.get()
            };
            let pond: f64 = hypot(x - s.sx.get(), z - s.sz.get()) / (1. + 0.22 * self.N.n2(x * 0.16, z * 0.16 + s.seed.get() as f64)) - s.sr.get();
            self.wet.set(min(chan, pond));
            let k: f64 = 1. - Noise::ss(1.2, 8., self.wet.get());
            h = Noise::lerp(h, s.level.get() + 0.32, k);
            if self.wet.get() < 0. { h = s.level.get() - min(1.5, 0.35 - self.wet.get() * 0.75); }
        }
        h
    }
    pub fn side(&self, s: &Ref<Isle>, x: f64, z: f64) -> f64 {
        let dx: f64 = x - s.x.get();
        let dz: f64 = z - s.z.get();
        dx * s.ca.get() + dz * s.sa.get() + s.R.get() * 0.10 + 2.6 * self.N.n2(x * 0.07, z * 0.07 + s.seed.get() as f64) + 1.1 * self.N.n2(x * 0.2
            + s.seed.get() as f64, z * 0.2)
    }
    /// Looks up everything about a column of an isle; returns how many rock masses can be met there.
    pub fn column(&self, s: &Ref<Isle>, x: f64, z: f64, loose: bool) -> i32 {
        self.n.set(0);
        let ex: f64 = x - s.x.get();
        let ez: f64 = z - s.z.get();
        if ex * ex + ez * ez > s.reach.get() * s.reach.get() { return 0; }
        let mut first: bool = true;
        let mut big: f64 = 0.;
        for l in s.lobes.get().iter() {
            if l.loose.get() && !loose || self.n.get() == self.act.len() { continue; }
            let dx: f64 = x - l.x.get();
            let dz: f64 = z - l.z.get();
            let q: f64 = dx * dx + dz * dz;
            let m: f64 = l.r.get() * 1.42 + 1.5;
            if q > m * m { continue; }
            if first {
                first = false;
                big = self.N.n2(x * 0.052 + s.seed.get() as f64, z * 0.052) * 0.26;
                self.small.set(self.N.n2(x * 0.17, z * 0.17 + s.seed.get() as f64) * 0.11);
                self.surf.set(self.hill(s, x, z));
                self.cut.set(if s.kind.get() == Isles::SPLIT { self.side(s, x, z) } else { 99. });
            }
            self.act.set(self.n.get(), l.clone());
            self.rel.set(self.n.inc(), q.sqrt() / l.r.get() * (1. + (if l.loose.get() { self.small.get() * 2.2 } else { big + self.small.get() })));
        }
        self.n.get()
    }
    /// Density at a height of the current column, positive inside. rough adds cracks and ledges.
    pub fn at(&self, s: &Ref<Isle>, x: f64, y: f64, z: f64, rough: bool) -> f64 {
        let mut best: f64 = -9.;
        let mut loose: bool = false;
        {
            let mut i: i32 = 0;
            while i < self.n.get() {
                'c4: {
                    let l: Ref<Lobe> = self.act[i].clone();
                    let up: f64 = (if l.loose.get() { l.top.get() + self.small.get() * 6. } else { self.surf.get() + l.top.get() }) - y;
                    let t: f64 = up / l.deep.get();
                    if up < -4. || t > 1.2 { break 'c4; }
                    let tt: f64 = Noise::clamp(t, 0., 1.);
                    let prof: f64 = if l.pow.get() == 1.05 { 1. - tt } else { hpcore::exact::pow(1. - tt, l.pow.get()) };
                    let notch: f64 = if up > 1.4 && up < 6.2 { 1. - (up - 3.8).abs() / 2.4 } else { 0. };
                    // the soil under the turf has crumbled away
                    let lat: f64 = (prof - self.rel[i]) * l.r.get() * 0.84 - max(0., notch) * min(1.5, l.r.get() * 0.10) - max(0., t - 1.) * l.deep.get() * 0.5;
                    let d: f64 = min(lat, up);
                    if d > best {
                        best = d;
                        self.top_at.set(if l.loose.get() { l.top.get() + self.small.get() * 6. } else { self.surf.get() });
                        self.deep_at.set(t);
                        loose = l.loose.get();
                    }
                }
                i += 1;
            }
        }
        if !loose && self.cut.get() < 98. {
            let up: f64 = self.top_at.get() - y;
            let gap: f64 = self.cut.get().abs() - max(0., 1.7 + s.R.get() * 0.025 - up * 0.045);
            if gap < best { best = gap; }
        }
        if rough && best > -3.4 && best < 3.4 {
            let up: f64 = self.top_at.get() - y;
            if up > 0.7 {
                best = min(best + self.g.crag(x, y, z) * (if loose { 0.45 } else { min(1.25, 0.5 + s.R.get() / 34.) }) * Noise::ss(0.7, 4.5, up), max(best,
                    up));
            }
        }
        best
    }
    /// What an isle is made of. depth counts solid voxels below the open air, up is how far the turf lies above, t the depth within the rock mass.
    pub fn rock(&self, s: &Ref<Isle>, x: f64, y: f64, z: f64, depth: i32, ny: f64, up: f64, t: f64) -> i32 {
        let dry: bool = s.bio.get() == 4 || s.bio.get() == Gen::BADLANDS || s.bio.get() == 5;
        let cold: bool = s.bio.get() == 7 || self.g.S.ecology.get() && s.bio.get() == 29;
        let soil: f64 = 2.3 + 1.3 * self.N.n2(x * 0.12, z * 0.12 + s.seed.get() as f64);
        if self.g.S.ecology.get() && depth == 0 && !dry && !cold && up < 2. && y < (Blocks::SEA + 186) as f64 && ny > 0.62 && self.wet.get() > 1.
            && self.wet.get() < 3.6 { return Blocks::MOSS; }
        if depth == 0 && up < 3. && ny > 0.42 {
            return if s.brook.get() && self.wet.get() < 0.9 { if self.N.n2(x * 0.3, z * 0.3) > 0. { Blocks::STONE } else { Blocks::SAND } } else if cold
                || y > (Blocks::SEA + 200) as f64 + 12. * self.N.n2(x * 0.08, z * 0.08) { Blocks::SNOW } else if s.bio.get() == 4 { Blocks::SAND } else if s.bio.get() == Gen::BADLANDS && self.N.n2(x * 0.06, z * 0.06) > 0.05 { Blocks::REDROCK } else if ny < 0.6 { Blocks::STONE } else { Blocks::GRASS };
        }
        if up < soil && (s.kind.get() != Isles::CRAG || ny > 0.5 || y < s.y.get() + 3.) { return if s.bio.get() == 4 { Blocks::SAND } else { Blocks::DIRT }; }
        if depth == 0 && ny > 0.55 && t < 0.6 && self.N.n2(x * 0.13 + 5., z * 0.13) > -0.15 { return if dry { Blocks::REDROCK } else { Blocks::MOSS }; }
        if t > 0.28 && depth < 2 && t < 1.1 && self.N.n3(x * 0.23, y * 0.23, z * 0.23 + s.seed.get() as f64) > 0.66 { return Blocks::SKYSILVER; }
        let q: f64 = (y + 2.6 * self.N.n2(x * 0.037, z * 0.037 + s.seed.get() as f64) + 0.7 * self.N.n2(x * 0.15, z * 0.15)) * 0.27;
        let b: i32 = q.floor() as i32;
        let h: f64 = self.N.hash(b, s.seed.get(), 7);
        if t > 0.72 { return if h < 0.55 { Blocks::SLATE } else { Blocks::SKYSTONE }; }
        if dry {
            if h < 0.46 { Blocks::REDROCK } else if h < 0.66 { Blocks::CLAY } else if h < 0.84 { Blocks::STONE } else { Blocks::SLATE }
        } else if h < 0.44 { Blocks::STONE } else if h < 0.66 { Blocks::SLATE } else if h < 0.80 { Blocks::SKYSTONE } else if h < 0.90 { Blocks::CLAY } else { Blocks::STONE }
    }
    // ------------------------------------------------------------ into the chunk
    /// Digs the pool a brook falls into, on otherwise dry land.
    pub fn pool(&self, s: &Ref<Isle>, x: f64, z: f64, o: &Ref<gen_::Col>) {
        if !s.brook.get() || s.pool_r.get() == 0. || o.wl.get() >= 0. { return; }
        let d: f64 = hypot(x - s.pool_x.get(), z - s.pool_z.get()) / (s.pool_r.get() * (1. + 0.2 * self.N.n2(x * 0.19, z * 0.19)));
        if d > 2.4 { return; }
        let L: f64 = s.pool_l.get();
        if d < 1. {
            o.h.set(L - 0.35 - 2.4 * (1. - d * d));
            o.wl.set(o.near.put(L));
            o.edge.set(0.);
            o.fx.set(o.fz.put(0.));
            o.foam.set(Noise::clamp(1.1 - hypot(x - s.pool_x.get(), z - s.pool_z.get()) / 3.4, 0., 1.));
        } else {
            let k: f64 = Noise::ss(1., 2.4, d);
            o.h.set(Noise::lerp(max(L + 0.22, min(o.h.get(), L + 0.8)), o.h.get(), k));
            o.edge.set(min(o.edge.get(), (d - 1.) * s.pool_r.get()));
        }
    }
    pub fn in_pool(&self, x: f64, z: f64) -> bool {
        for s in self.near(x, z, 4.).iter() {
            if s.brook.get() && s.pool_r.get() > 0. && hypot(x - s.pool_x.get(), z - s.pool_z.get()) < s.pool_r.get() * 1.4 + 1. || s.ug.get() > 0.
                && hypot(x - s.ux.get(), z - s.uz.get()) < Isles::WIND { return true; }
        }
        false
    }
    /// Water, roots, vines, crystals, ruins and trees.
    pub fn dress(&self, ck: &Ref<Chunk>, list: &List<Ref<Isle>>, X0: i32, Z0: i32, p: &Fun<dyn Fn(i32, i32, i32, i32)>) {
        for s in list.iter() {
            if s.brook.get() {
                for z in 0_i32..Blocks::CS {
                    for x in 0_i32..Blocks::CS {
                        let px: f64 = (X0 + x) as f64 + 0.5;
                        let pz: f64 = (Z0 + z) as f64 + 0.5;
                        if (px - s.sx.get()).abs() + (pz - s.sz.get()).abs() > 48. || self.column(&s, px, pz, false) == 0
                            || self.wet.get() >= 0.25 { continue; }
                        let i: i32 = x + z * Blocks::CS;
                        let b: i32 = i * Blocks::H;
                        let top: i32 = s.level.get().ceil() as i32 - 1;
                        let mut y: i32 = top;
                        while y > top - 4 && Blocks::st().KIND[ck.T.get()[b + y] as i32 & 255] as i32 != Blocks::K_SMOOTH as i32 { y -= 1; }
                        if y == top || y == top - 4 { continue; }
                        for q in y + 1..=top {
                            ck.T.get().set(b + q, Blocks::WATER as i16);
                            ck.D.get().set(b + q, -128_i32 as i8);
                        }
                        for q in top + 1..top + 3 {
                            if Blocks::st().KIND[ck.T.get()[b + q] as i32 & 255] as i32 == Blocks::K_PLANT as i32 { ck.T.get().set(b + q, Blocks::AIR as i16); }
                        }
                        let near: f64 = Noise::ss(12., 0., hypot(px - s.lx.get(), pz - s.lz.get()));
                        let v: f64 = 0.35 + 1.5 * near;
                        ck.level.set(i, round(s.level.get() * 64.) as i16);
                        ck.flow_x.set(i, (s.dx.get() * v * 32.) as i32 as i8);
                        ck.flow_z.set(i, (s.dz.get() * v * 32.) as i32 as i8);
                        ck.foam.set(i, (255. * Noise::clamp(near * 1.3 - 0.55, 0., 0.8)) as i32 as i8);
                    }
                }
            }
            let r: Ref<noise::Rng> = noise::Rng::new(s.seed.get() * 31 + 5);
            let dry: bool = s.bio.get() == 4 || s.bio.get() == Gen::BADLANDS || s.bio.get() == 7;
            let leaf: i32 = if s.bio.get() == 6 || s.bio.get() == Gen::ELDER { Blocks::L_JUNGLE } else if s.bio.get() == 3 { Blocks::L_CHERRY } else if s.bio.get() == 2 { Blocks::L_AUTUMN } else { Blocks::L_WILLOW };
            for i in (1..=(s.R.get() * (if dry { 0.5 } else { 1.1 })) as i32 + 3).rev() {
                // roots
                let a: f64 = r.next() * 6.283;
                let q: f64 = s.rim[(a / 6.28318 * 48.) as i32 % 48] - 0.9;
                let len: f64 = 3. + r.next() * (3. + s.R.get() * 0.16);
                let out: f64 = 0.9 + r.next() * 1.5;
                let th: f64 = 0.75 + r.next() * 0.35;
                let sw: f64 = r.next() * 6.;
                let cx: f64 = hpcore::exact::cos(a);
                let cz: f64 = hpcore::exact::sin(a);
                let x: f64 = s.x.get() + cx * q;
                let z: f64 = s.z.get() + cz * q;
                if !Isles::close(x, z, X0, Z0, 8.) { continue; }
                if self.column(&s, x, z, false) == 0 { continue; }
                let y: f64 = self.surf.get() - 1.3;
                {
                    let mut t: f64 = 0.;
                    while t <= 1. {
                        let o: f64 = out * hpcore::exact::sin(min(1., t * 2.4) * 1.57);
                        let px: f64 = x + cx * o + hpcore::exact::cos(sw + t * 5.) * t * 0.9;
                        let pz: f64 = z + cz * o + hpcore::exact::sin(sw + t * 5.) * t * 0.9;
                        let py: f64 = y - len * hpcore::exact::pow(t, 1.3);
                        let rr: f64 = th * (1. - t * 0.55);
                        Isles::ball(p, px, py, pz, rr, Blocks::ANCIENTWOOD);
                        t += 0.45 / len;
                    }
                }
            }
            if !dry {
                for i in (1..=(s.R.get() * 2.6) as i32 + 4).rev() {
                    let a: f64 = r.next() * 6.283;
                    let q: f64 = s.rim[(a / 6.28318 * 48.) as i32 % 48] + 0.4 + r.next() * 0.9;
                    let len: i32 = 2 + r.set_next(5 + (s.R.get() * 0.25) as i32);
                    let x: i32 = (s.x.get() + hpcore::exact::cos(a) * q).floor() as i32;
                    let z: i32 = (s.z.get() + hpcore::exact::sin(a) * q).floor() as i32;
                    if !Isles::close(x as f64, z as f64, X0, Z0, 1.) || self.column(&s, x as f64 + 0.5, z as f64 + 0.5, false) == 0 { continue; }
                    let y: i32 = (self.surf.get() - 0.4) as i32;
                    for k in 0..len { (p)(x, y - k, z, leaf); }
                }
            }
            for l in s.lobes.get().iter() {
                if !l.loose.get() && l.pow.get() == 1.05 && Isles::close(l.x.get(), l.z.get(), X0, Z0, 8.) && self.N.hash(l.x.get() as i32, l.z.get() as i32,
                    3) < 0.5 {
                    let y: f64 = s.y.get() + l.top.get() - l.deep.get();
                    let id: i32 = if self.N.hash(l.x.get() as i32, l.z.get() as i32, 4) < 0.6 { Blocks::CRYSTAL_CYAN } else { Blocks::CRYSTAL_PINK };
                    {
                        let mut t: f64 = 0.;
                        while t < 1. {
                            Isles::ball(p, l.x.get(), y + 2.6 - t * 4.6, l.z.get(), 1.35 * (1. - t) + 0.25, id);
                            t += 0.1;
                        }
                    }
                }
            }
            if s.kind.get() == Isles::RUIN && Isles::close(s.x.get(), s.z.get(), X0, Z0, 9.) {
                let m: i32 = 7;
                for i in 0..m {
                    let x: i32 = round(s.x.get() + hpcore::exact::cos(i as f64 * 6.283 / m as f64) * 5.4) as i32;
                    let z: i32 = round(s.z.get() + hpcore::exact::sin(i as f64 * 6.283 / m as f64) * 5.4) as i32;
                    let y: i32 = self.ground(&s, x, z);
                    let h: i32 = 2 + r.set_next(5);
                    if y < 0 { continue; }
                    (p)(x, y + 1, z, Blocks::BR_MOSSY);
                    for k in 2..=h { (p)(x, y + k, z, Blueprint::sh(Blocks::MARBLE, Blocks::S_PILLAR)); }
                    if h > 4 { (p)(x, y + h + 1, z, Blocks::MARBLE); }
                }
                let y: i32 = self.ground(&s, s.x.get() as i32, s.z.get() as i32);
                if y > 0 {
                    (p)(s.x.get() as i32, y + 1, s.z.get() as i32, Blocks::CHEST);
                    (p)(s.x.get() as i32 + 1, y + 1, s.z.get() as i32, Blocks::MOONBLOOM);
                }
            }
            for t in s.trees.iter() {
                if Isles::close(t.x.get() as f64, t.z.get() as f64, X0, Z0, (if self.g.S.ecology.get() { t.reach.get() } else { 10 }) as f64) { Gen::grow_tree(&t, p); }
            }
        }
    }
    pub fn close(x: f64, z: f64, X0: i32, Z0: i32, m: f64) -> bool {
        x > X0 as f64 - m && z > Z0 as f64 - m && x < (X0 + Blocks::CS) as f64 + m && z < (Z0 + Blocks::CS) as f64 + m
    }
    pub fn ball(p: &Fun<dyn Fn(i32, i32, i32, i32)>, x: f64, y: f64, z: f64, r: f64, id: i32) {
        let a: i32 = (r + 0.6).ceil() as i32;
        let X: i32 = x.floor() as i32;
        let Y: i32 = y.floor() as i32;
        let Z: i32 = z.floor() as i32;
        for i in -a..=a {
            for j in -a..=a {
                for k in -a..=a {
                    let dx: f64 = (X + i) as f64 + 0.5 - x;
                    let dy: f64 = (Y + j) as f64 + 0.5 - y;
                    let dz: f64 = (Z + k) as f64 + 0.5 - z;
                    let d: f64 = r - (dx * dx + dy * dy + dz * dz).sqrt();
                    if d > -0.9 { crate::hand::dens(p, X + i, Y + j, Z + k, id, d); }
                }
            }
        }
    }
    /// Adds the brooks that leave their isle near a chunk to its waterfalls.
    pub fn falls(f: &Arr<f32>, list: &List<Ref<Isle>>, X0: i32, Z0: i32) -> Arr<f32> {
        let mut f = f.clone();
        for s in list.look() {
            if s.brook.get() && Isles::close(s.lx.get(), s.lz.get(), X0, Z0, 14.) {
                f = f.copy_of(f.len() + Chunk::FALL);
                let q: Arr<f32> = arr![s.lx.get() as f32, s.lz.get() as f32, s.dx.get() as f32, s.dz.get() as f32, s.w.get() as f32, s.level.get() as f32,
                    s.land.get() as f32, 1.];
                q.copy_to(0, &f, f.len() - Chunk::FALL, Chunk::FALL);
            }
        }
        f.clone()
    }
    /// Shows the rising winds near the hero: leaves and pale streaks that circle upward.
    pub fn gusts(&self, g: &Ref<Game>, dt: f64) {
        self.puff.sub(dt);
        if self.puff.get() > 0. { return; }
        self.puff.set(0.05);
        let a: Ref<Actor> = g.player.peek().a.clone();
        for s in self.near(a.m.x(), a.m.z(), 90.).iter() {
            if s.ug.get() <= 0. || hypot(a.m.x() - s.ux.get(), a.m.z() - s.uz.get()) > 90. { continue; }
            let q: f64 = chance() * PI * 2.;
            let r: f64 = Isles::WIND * (0.25 + 0.6 * chance().sqrt());
            let low: f64 = max(s.ug.get(), a.m.y() - 25.);
            let y: f64 = low + chance() * max(2., min(s.y.get(), a.m.y() + 40.) - low);
            let x: f64 = s.ux.get() + q.sin() * r;
            let z: f64 = s.uz.get() + q.cos() * r;
            let tx: f64 = q.cos() * 1.6;
            let tz: f64 = -q.sin() * 1.6;
            g.fx.add(Fx::PUFF, x, y, z, tx, 7. + chance() * 3., tz, 0.7 + chance() * 0.8, 1.8, 0x58f0faff, 0.35, 0., 0.);
            if chance() < 0.5 { g.fx.add(Fx::SPARK, x, y, z, tx, 9., tz, 0.10, 1.4, 0xffe8fbff_u32 as i32, 0.8, 0., 0.); }
            if chance() < 0.6 {
                g.fx.add(Fx::LEAF, x, y, z, tx, 6. + chance() * 3., tz, 0.26, 2.4, if chance() < 0.5 { 0xffa8d060_u32 as i32 } else { 0xffe8c860_u32 as i32 },
                    0., 0., 0.);
            }
            if hypot(a.m.x() - s.ux.get(), a.m.z() - s.uz.get()) < 30. && a.m.y() < s.y.get() - 8.
                && g.done.add(s!("hint:wind")) { g.toast(&s!("Warm air rises here. Open your glider in it and let it carry you up to the isle")); }
        }
    }
    /// Pale ribbons that wind upward where the air rises, like the ones a kite would follow. Draw phase.
    pub fn streaks(&self, g: &Ref<Game>) {
        let a: Ref<Actor> = g.player.peek().a.clone();
        for s in self.near(a.m.x(), a.m.z(), 120.).iter() {
            let far: f64 = hypot(a.m.x() - s.ux.get(), a.m.z() - s.uz.get());
            if s.ug.get() <= 0. || far > 120. { continue; }
            let low: f64 = max(s.ug.get(), a.m.y() - 30.);
            let high: f64 = min(s.y.get() + 10., a.m.y() + 60.);
            if high < low + 8. { continue; }
            for k in 0..7 {
                let t: f64 = g.clock.get() * 0.16 + k as f64 / 7.;
                let life: f64 = t - t.floor();
                let y0: f64 = low + life * (high - low - 7.);
                let turn: f64 = k as f64 * 2.4 + t.floor() * 1.7;
                let r: f64 = Isles::WIND * (0.35 + 0.5 * ((k * 5 % 7) as f64 / 7.));
                let al: i32 = (150. * min(1., min(life, 1. - life) * 6.) * min(1., (120. - far) / 30.)) as i32;
                if al < 4 { continue; }
                let pts: List<Arr<f64>> = List::new();
                for i in 0..=12 {
                    let v: f64 = i as f64 / 12.;
                    let y: f64 = y0 + v * 7.;
                    let q: f64 = turn + y * 0.32;
                    let w: f64 = 0.07 * (v * PI).sin() + 0.005;
                    let x: f64 = s.ux.get() + q.sin() * r;
                    let z: f64 = s.uz.get() + q.cos() * r;
                    let n: f64 = q.cos();
                    let m: f64 = -q.sin();
                    pts.add(arr![x - n * w, y - w, z - m * w, x + n * w, y + w, z + m * w, 0.5]);
                }
                g.fx.ribbon(&pts, al << 24 | 0xf0fbff, 0.9);
            }
        }
    }
    /// Speed of the rising wind at a place, 0 outside.
    pub fn lift(&self, x: f64, y: f64, z: f64) -> f64 {
        for s in self.near(x, z, 8.).iter() {
            if s.ug.get() <= 0. || y < s.ug.get() - 2. || y > s.y.get() + 16. { continue; }
            let d: f64 = hypot(x - s.ux.get(), z - s.uz.get());
            if d < Isles::WIND {
                return 10.5 * Noise::ss(Isles::WIND, Isles::WIND * 0.6, d) * Noise::ss(s.y.get() + 16., s.y.get() + 9., y);
            }
        }
        0.
    }
}

/// One rock mass: middle, radius, depth, how far its top lies below the turf (or its own height when loose), and how pointed it is.
#[derive(Default)]
#[repr(C)]
pub struct Lobe {
    pub x: Var<f64>,
    pub z: Var<f64>,
    pub r: Var<f64>,
    pub deep: Var<f64>,
    pub top: Var<f64>,
    pub pow: Var<f64>,
    pub loose: Var<bool>,
}
impl rt::Obj for Lobe {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 273, name: "hp.Isles$Lobe", above: &[] };
}
#[allow(dead_code)]
impl Lobe {
    pub fn new() -> Ref<Lobe> {
        let it = Ref::<Lobe>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

#[derive(Default)]
#[repr(C)]
pub struct Isle {
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub R: Var<f64>,
    pub reach: Var<f64>,
    pub deep: Var<f64>,
    pub peak_h: Var<f64>,
    pub tx: Var<f64>,
    pub tz: Var<f64>,
    pub px: Var<f64>,
    pub pz: Var<f64>,
    pub ca: Var<f64>,
    pub sa: Var<f64>,
    pub lo: Var<i32>,
    pub hi: Var<i32>,
    pub kind: Var<i32>,
    pub bio: Var<i32>,
    pub seed: Var<i32>,
    pub lobes: Var<Arr<Ref<Lobe>>>,
    pub rim: Fin<Arr<f64>>,
    pub trees: Fin<List<Ref<gen_::Tree>>>,
    /// The brook: lip, direction, half width, level, spring pond, and where it lands.
    pub brook: Var<bool>,
    pub lx: Var<f64>,
    pub lz: Var<f64>,
    pub dx: Var<f64>,
    pub dz: Var<f64>,
    pub w: Var<f64>,
    pub level: Var<f64>,
    pub sx: Var<f64>,
    pub sz: Var<f64>,
    pub sr: Var<f64>,
    pub land: Var<f64>,
    /// Pool dug for it on dry ground.
    pub pool_x: Var<f64>,
    pub pool_z: Var<f64>,
    pub pool_r: Var<f64>,
    pub pool_l: Var<f64>,
    /// Rising wind: place and height of the ground (0 = none).
    pub ux: Var<f64>,
    pub uz: Var<f64>,
    pub ug: Var<f64>,
}
impl rt::Obj for Isle {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 274, name: "hp.Isles$Isle", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.lobes, to);
        rt::cycles::see(&self.rim, to);
        rt::cycles::see(&self.trees, to);
    }
}
#[allow(dead_code)]
impl Isle {
    pub fn new() -> Ref<Isle> {
        let it = Ref::<Isle>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.rim, Arr::<f64>::new(48));
        Fin::init(&self.trees, List::new());
    }
}

