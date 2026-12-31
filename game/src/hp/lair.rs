#[allow(unused_imports)]
use crate::prelude::*;

/// Where the great creatures live: one kind of place for each, out in the land that suits it. A hydra has a drowned cloister, a saltbound
/// captain the wreck they went down with, a bull a labyrinth of hedges. The master is at home, smaller relatives live around it, and what
/// it has gathered lies in a chest at the end. Drawn like the buildings of Place, whose life they share.
#[derive(Default)]
#[repr(C)]
pub struct Lair {
    pub p: Fin<Ref<Place>>,
    pub b: Fin<Ref<Blueprint>>,
    pub r: Fin<Ref<noise::Rng>>,
    pub N: Fin<Ref<Noise>>,
    pub ox: Fin<i32>,
    pub oz: Fin<i32>,
}
impl rt::Obj for Lair {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 288, name: "hp.Lair", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.b, to);
        rt::cycles::see(&self.r, to);
        rt::cycles::see(&self.N, to);
    }
}
/// What all of `Lair` share.
#[derive(Default)]
pub struct LairStatics { pub BONE: Fin<Arr<i32>>, }
static LAIR_STATICS: rt::shared::Statics<LairStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Lair {
    pub const CELL: i32 = 430;
    #[inline]
    pub fn st() -> &'static LairStatics { LAIR_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static LairStatics) {
        Fin::init(&st.BONE, arr![Blocks::MARBLE, Blocks::MARBLE, Blocks::PLASTER, Blocks::STEMFLESH]);
    }
    pub fn new(p: &Ref<Place>) -> Ref<Lair> {
        let it = Ref::<Lair>::alloc(); it.construct(p); it
    }
    pub fn construct(&self, p: &Ref<Place>) {
        Fin::init(&self.p, p.clone());
        Fin::init(&self.b, p.b.clone());
        Fin::init(&self.r, p.r.clone());
        Fin::init(&self.N, p.g.N.clone());
        Fin::init(&self.ox, p.site.x.get());
        Fin::init(&self.oz, p.site.z.get());
    }
    // ------------------------------------------------------------ where
    pub fn find(g: &Ref<Gen>, gx: i32, gz: i32) -> Ref<place::Site> {
        if g.N.hash(gx, gz, 790) > 0.93 { return Ref::NULL; }
        let r: Ref<noise::Rng> = noise::Rng::new((g.N.hash(gx, gz, 791) * 4e9) as i64 as i32);
        let c: Ref<gen_::Col> = gen_::Col::new();
        let mut best: Ref<place::Site> = Ref::NULL;
        let mut bs: f64 = 1e9;
        let l: List<place::Type> = List::new();
        for i in 0..18 {
            let mut x: i32 = ((gx as f64 + 0.1 + 0.8 * r.next()) * Lair::CELL as f64) as i32;
            let mut z: i32 = ((gz as f64 + 0.1 + 0.8 * r.next()) * Lair::CELL as f64) as i32;
            let roll: f64 = r.next();
            let mut h: f64 = g.column(x as f64 + 0.5, z as f64 + 0.5, &c).h.get();
            let mut coast: bool = false;
            if c.land.get() > 0.15 && c.land.get() < 0.985 {
                // near the sea: the nearest beach
                let mut bx: i32 = x;
                let mut bz: i32 = z;
                {
                    let mut far: i32 = 0;
                    while far <= 160 && !coast {
                        {
                            let mut k: i32 = 0;
                            while k < 8 && !coast {
                                bx = x + (hpcore::exact::cos(k as f64 * 0.7854) * far as f64) as i32;
                                bz = z + (hpcore::exact::sin(k as f64 * 0.7854) * far as f64) as i32;
                                let v: f64 = g.column(bx as f64 + 0.5, bz as f64 + 0.5, &c).h.get();
                                coast = c.land.get() < 0.985 && v > Blocks::SEA as f64 + 0.6 && v < (Blocks::SEA + 5) as f64;
                                k += 1;
                            }
                        }
                        far += 20;
                    }
                }
                if coast {
                    x = bx;
                    z = bz;
                }
                h = g.column(x as f64 + 0.5, z as f64 + 0.5, &c).h.get();
            }
            if h < Blocks::SEA as f64 + (if coast { 0.5 } else { 1.2 }) || x * x + z * z < 170 * 170 || h > (Blocks::SEA + 200) as f64 { continue; }
            let bio: i32 = if coast { 10 } else { c.bio.get() };
            let edge: f64 = c.edge.get();
            l.clear();
            for t in place::Type::values().iter() {
                if !t.lord.get().is_null() {
                    for q in t.bios.iter() {
                        if q == bio && (bio != 10 || coast) { l.add(t); }
                    }
                }
            }
            if l.is_empty() { continue; }
            let t: place::Type = l.get((roll * l.size() as f64) as i32 % l.size());
            if !coast && h < Blocks::SEA as f64 + 3.5 { continue; }
            if !coast && edge < t.reach.get() as f64 * 0.7 + 3. || g.near_site(x as f64, z as f64, (t.reach.get() + 40) as f64) || !g.places_near(x as f64,
                z as f64, 80.).is_empty() || !g.summits_near(x as f64, z as f64, 60.).is_empty() { continue; }
            if Lair::built(g, x, z, t.reach.get() + 14) { continue; }
            let mut lo: f64 = h;
            let mut hi: f64 = h;
            for k in 0..12 {
                {
                    let mut q: f64 = 0.5;
                    while q <= 1. {
                        let v: f64 = g.column(x as f64 + hpcore::exact::cos(k as f64 * 0.5236) * t.reach.get() as f64 * q, z as f64
                            + hpcore::exact::sin(k as f64 * 0.5236) * t.reach.get() as f64 * q, &c).h.get();
                        lo = min(lo, v);
                        hi = max(hi, v);
                        q += 0.5;
                    }
                }
            }
            let rough: f64 = (hi - lo) / (if coast { 6. } else { t.rough.get() });
            if lo < Blocks::SEA as f64 + (if coast { -9. } else { 1.4 }) || rough > 1.9 || !g.doors_near(x as f64, z as f64, (t.reach.get()
                + 26) as f64).is_empty() { continue; }
            let mut near: bool = false;
            for q in g.chasms_near(x as f64, z as f64, (t.reach.get() + 70) as f64).iter() { near |= hypot(q[0] - x as f64, q[1] - z as f64) < q[2]
                + t.reach.get() as f64 + 12.; }
            if near { continue; }
            let score: f64 = rough + i as f64 * 0.06 - (if coast { 0.6 } else { 0. });
            if score >= bs { continue; }
            bs = score;
            let s: Ref<place::Site> = { best = place::Site::new(); best.clone() };
            s.x.set(x);
            s.z.set(z);
            s.type_.set(t);
            s.bio.set(bio);
            s.y.set(((lo + hi) * 0.25 + h * 0.5 - 0.5).floor() as i32);
            if coast { s.y.set(max(s.y.get(), Blocks::SEA)); }
            s.key.set(Chunk::key(x, z));
        }
        if best.is_null() { return Ref::NULL; }
        let s: Ref<place::Site> = best.clone();
        s.seed.set((r.next() * 4e9) as i64 as i32);
        let q: Ref<noise::Rng> = noise::Rng::new(s.seed.get());
        s.state.set(g.S.planet.state(s.x.get() as f64, s.z.get() as f64, &Arr::NULL));
        Place::turn(g, &s, &c);
        s.name.set(s.type_.get().names[q.set_next(s.type_.get().names.len())].clone().replace(&s!("%"),
            &Town::st().FIRST[q.set_next(Town::st().FIRST.len())].clone()));
        s
    }
    /// Somebody built here before there were lairs.
    pub fn built(g: &Ref<Gen>, x: i32, z: i32, far: i32) -> bool {
        let l: Set<i64> = g.S.old.get();
        if l.is_empty() { return false; }
        for i in x - far >> 5..=x + far >> 5 {
            for k in z - far >> 5..=z + far >> 5 {
                if l.contains(&Chunk::key(i, k)) { return true; }
            }
        }
        false
    }
    // ------------------------------------------------------------ the brush
    pub fn cube(id: i32) -> i32 { if id > 0 && id < 30 { id | Blocks::PLACED } else { id } }
    pub fn n(&self, x: f64, y: f64, z: f64, f: f64) -> f64 { self.N.n3((x + self.ox.get() as f64) * f, y * f + 7., (z + self.oz.get() as f64) * f) }
    pub fn h(&self, x: i32, z: i32, s: i32) -> f64 { self.N.hash(self.ox.get() + x, self.oz.get() + z, s) }
    pub fn of(&self, x: i32, y: i32, z: i32, mix: &Arr<i32>) -> i32 {
        Lair::cube(mix[min((mix.len() - 1) as f64, max(0., (self.n(x as f64, y as f64, z as f64, 0.31) * 0.8 + 0.5 + (self.N.hash(self.ox.get() + x + y * 31,
            self.oz.get() + z - y * 17, 792) - 0.5) * 0.16) * mix.len() as f64)) as i32])
    }
    pub fn len(x: f64, z: f64) -> f64 { hypot(x, z) }
    pub fn at(v: &Arr<f64>) -> Arr<f64> { v.clone() }
    pub fn ball(&self, cx: f64, cy: f64, cz: f64, rx: f64, ry: f64, rz: f64, mix: &Arr<i32>) {
        {
            let mut y: i32 = (cy - ry).floor() as i32;
            while y as f64 <= cy + ry + 1. {
                {
                    let mut z: i32 = (cz - rz).floor() as i32;
                    while z as f64 <= cz + rz + 1. {
                        {
                            let mut x: i32 = (cx - rx).floor() as i32;
                            while x as f64 <= cx + rx + 1. {
                                if y >= -3 && ((x as f64 - cx) * (x as f64 - cx) / (rx * rx) + (y as f64 - cy) * (y as f64 - cy) / (ry * ry)
                                    + (z as f64 - cz) * (z as f64 - cz) / (rz * rz)).sqrt() + self.n(x as f64, y as f64, z as f64,
                                    0.4) * 0.06 < 1.02 { self.b.set(x, y, z, if mix[0] == Blocks::AIR { Blocks::AIR } else { self.of(x, y, z, mix) }); }
                                x += 1;
                            }
                        }
                        z += 1;
                    }
                }
                y += 1;
            }
        }
    }
    /// A limb, horn, rib or tail: a smooth line through points that gets thinner.
    pub fn curve(&self, r0: f64, r1: f64, mix: &Arr<i32>, q: &Arr<Arr<f64>>) {
        let n: i32 = 26 * (q.len() - 1);
        for i in 0..=n {
            let mut t: f64 = i as f64 / 26.;
            let k: i32 = min(q.len() - 2, t as i32);
            t -= k as f64;
            let a: Arr<f64> = q[max(0, k - 1)].clone();
            let c: Arr<f64> = q[k].clone();
            let d: Arr<f64> = q[k + 1].clone();
            let e: Arr<f64> = q[min(q.len() - 1, k + 2)].clone();
            let v: Arr<f64> = Arr::<f64>::new(3);
            for j in 0..3 {
                v.set(j, 0.5 * (2. * c[j] + (d[j] - a[j]) * t + (2. * a[j] - 5. * c[j] + 4. * d[j] - e[j]) * t * t + (3. * c[j] - a[j] - 3. * d[j]
                    + e[j]) * t * t * t));
            }
            let w: f64 = r0 + (r1 - r0) * i as f64 / n as f64;
            {
                let mut y: i32 = (v[1] - w).floor() as i32;
                while y as f64 <= v[1] + w + 1. {
                    {
                        let mut z: i32 = (v[2] - w).floor() as i32;
                        while z as f64 <= v[2] + w + 1. {
                            {
                                let mut x: i32 = (v[0] - w).floor() as i32;
                                while x as f64 <= v[0] + w + 1. {
                                    if y >= -3 && ((x as f64 - v[0]) * (x as f64 - v[0]) + (y as f64 - v[1]) * (y as f64 - v[1])
                                        + (z as f64 - v[2]) * (z as f64 - v[2])).sqrt() < w + 0.12 { self.b.set(x, y, z, self.of(x, y, z, mix)); }
                                    x += 1;
                                }
                            }
                            z += 1;
                        }
                    }
                    y += 1;
                }
            }
        }
    }
    /// Ground, round and a little frayed at the edge.
    pub fn ground(&self, R: f64, mix: &Arr<i32>) {
        let n: i32 = R as i32 + 2;
        for z in -n..=n {
            for x in -n..=n {
                if Lair::len(x as f64, z as f64) < R + self.n(x as f64, 0., z as f64, 0.3) * 1.8 { self.b.set(x, -1, z, self.soil(x, z, mix)); }
            }
        }
    }
    /// Soft patches several steps wide, never a chequerboard.
    pub fn soil(&self, x: i32, z: i32, mix: &Arr<i32>) -> i32 {
        let q: f64 = self.n(x as f64, 0., z as f64, 0.13) * 0.9 + self.n(x as f64, 5., z as f64, 0.37) * 0.22 + 0.5 + (self.h(x, z, 830) - 0.5) * 0.07;
        Lair::cube(mix[min((mix.len() - 1) as f64, max(0., q * mix.len() as f64)) as i32])
    }
    pub fn pool(&self, cx: f64, cz: f64, rx: f64, rz: f64, deep: i32, bed: i32) {
        {
            let mut z: i32 = (cz - rz - 2.) as i32;
            while z as f64 <= cz + rz + 2. {
                {
                    let mut x: i32 = (cx - rx - 2.) as i32;
                    while x as f64 <= cx + rx + 2. {
                        'c1: {
                            let d: f64 = ((x as f64 - cx) * (x as f64 - cx) / (rx * rx) + (z as f64 - cz) * (z as f64 - cz) / (rz * rz)).sqrt()
                                + self.n(x as f64, 3., z as f64, 0.3) * 0.12;
                            if d > 1.22 { break 'c1; }
                            let k: i32 = if d < 0.72 { deep } else if d < 1. { 1 } else { 0 };
                            if k == 0 {
                                if self.b.get(x, -1, z) == 0 { self.b.set(x, -1, z, Lair::cube(bed)); }
                                break 'c1;
                            }
                            for y in 1..=k { self.b.set(x, -y, z, Blocks::WATER); }
                            self.b.set(x, -k - 1, z, Lair::cube(bed));
                            self.b.set(x, 0, z, Blocks::AIR);
                        }
                        x += 1;
                    }
                }
                z += 1;
            }
        }
    }
    /// A hollow rock with a mouth to the front.
    pub fn cave(&self, rx: f64, hi: f64, rz: f64, thick: f64, mouth: f64, tall: f64, mix: &Arr<i32>) {
        let X: i32 = rx as i32 + 2;
        let Z: i32 = rz as i32 + 2;
        {
            let mut y: i32 = 0;
            while y as f64 <= hi + 1. {
                for z in -Z..=Z {
                    for x in -X..=X {
                        let e: f64 = ((x * x) as f64 / (rx * rx) + (z * z) as f64 / (rz * rz) + (y * y) as f64 / (hi * hi)).sqrt() + self.n(x as f64, y as f64,
                            z as f64, 0.23) * 0.17;
                        if e > 1. { continue; }
                        let in_: bool = e < 1. - thick || z > 0 && (x as f64 + self.n(0., y as f64, z as f64, 0.4) * 1.2).abs() < mouth
                            && (y as f64) < tall - x.abs() as f64 * 0.4;
                        self.b.set(x, y, z, if in_ { Blocks::AIR } else { self.of(x, y, z, mix) });
                    }
                }
                y += 1;
            }
        }
    }
    /// A needle of rock, ice or root, leaning away from where it stands.
    pub fn needle(&self, cx: f64, cz: f64, q: f64, hi: i32, lx: f64, lz: f64, mix: &Arr<i32>) {
        for y in -1..hi {
            let t: f64 = max(0, y) as f64 / hi as f64;
            let w: f64 = q * (1. - t * t * 0.9) + 0.25;
            let x0: f64 = cx + lx * t * t;
            let z0: f64 = cz + lz * t * t;
            {
                let mut z: i32 = (z0 - w).floor() as i32;
                while z as f64 <= z0 + w + 1. {
                    {
                        let mut x: i32 = (x0 - w).floor() as i32;
                        while x as f64 <= x0 + w + 1. {
                            if Lair::len(x as f64 - x0, z as f64 - z0) < w + self.n(x as f64, y as f64, z as f64, 0.5) * 0.5 { self.b.set(x, y, z, self.of(x,
                                y, z, mix)); }
                            x += 1;
                        }
                    }
                    z += 1;
                }
            }
        }
    }
    /// An arch from one point of the ground to another.
    pub fn arch(&self, ax: f64, az: f64, cx: f64, cz: f64, hi: f64, w0: f64, w1: f64, mix: &Arr<i32>) {
        let n: i32 = (Lair::len(cx - ax, cz - az) + hi * 2.) as i32 * 2;
        for i in 0..=n {
            let t: f64 = i as f64 / n as f64;
            let x: f64 = ax + (cx - ax) * t + self.n(i as f64 * 0.3, 1., 0., 0.4);
            let y: f64 = hpcore::exact::sin(t * PI) * hi - 0.8;
            let z: f64 = az + (cz - az) * t + self.n(0., 1., i as f64 * 0.3, 0.4);
            let w: f64 = w0 + (w1 - w0) * hpcore::exact::sin(t * PI);
            {
                let mut Y: i32 = (y - w).floor() as i32;
                while Y as f64 <= y + w {
                    {
                        let mut Z: i32 = (z - w).floor() as i32;
                        while Z as f64 <= z + w + 1. {
                            {
                                let mut X: i32 = (x - w).floor() as i32;
                                while X as f64 <= x + w + 1. {
                                    if Y >= -1 && ((X as f64 - x) * (X as f64 - x) + (Y as f64 - y) * (Y as f64 - y)
                                        + (Z as f64 - z) * (Z as f64 - z)).sqrt() < w + 0.2 { self.b.set(X, Y, Z, self.of(X, Y, Z, mix)); }
                                    X += 1;
                                }
                            }
                            Z += 1;
                        }
                    }
                    Y += 1;
                }
            }
        }
    }
    pub fn pillar(&self, x: i32, z: i32, hi: i32, id: i32, foot: i32) {
        self.b.set(x, -1, z, Lair::cube(foot));
        for y in 0..hi { self.b.set(x, y, z, if y == 0 { Lair::cube(foot) } else { Blueprint::sh(id, Blocks::S_PILLAR) }); }
    }
    /// A thick broken column, two by two.
    pub fn column(&self, x: i32, z: i32, hi: i32, whole: bool, id: i32, foot: i32) {
        for a in 0..2 {
            for c in 0..2 {
                let top: i32 = if whole { hi } else { max(1, hi - (self.h(x + a, z + c, 793) * 3.) as i32) };
                for y in -1..top {
                    self.b.set(x + a, y, z + c, if y < 1 || whole && y == hi - 1 { Lair::cube(foot) } else { Lair::cube(id) });
                }
            }
        }
    }
    pub fn free(&self, x: i32, z: i32) -> bool {
        let g: i32 = self.b.get(x, -1, z) & 255;
        self.b.get(x, 0, z) == 0 && g != 0 && g != Blocks::WATER && !(x.abs() < 2 && z > 0)
    }
    /// Small things wherever there is room between two circles; the way in stays open.
    pub fn strew(&self, n: i32, r0: f64, r1: f64, ids: &Arr<i32>) {
        {
            let mut i: i32 = 0;
            let mut t: i32 = 0;
            while i < n && t < n * 12 {
                'c2: {
                    let a: f64 = self.r.next() * 6.2832;
                    let d: f64 = r0 + self.r.next() * (r1 - r0);
                    let x: i32 = round(hpcore::exact::cos(a) * d) as i32;
                    let z: i32 = round(hpcore::exact::sin(a) * d) as i32;
                    if !self.free(x, z) { break 'c2; }
                    let id: i32 = ids[self.r.set_next(ids.len())];
                    if Props::is(id) { self.p.prop(x, 0, z, id, self.r.set_next(4)); } else { self.b.set(x, 0, z, Lair::cube(id)); }
                    i += 1;
                }
                t += 1;
            }
        }
    }
    pub fn heap(&self, cx: f64, cz: f64, q: f64, hi: f64, mix: &Arr<i32>) {
        {
            let mut z: i32 = (cz - q - 1.) as i32;
            while z as f64 <= cz + q + 1. {
                {
                    let mut x: i32 = (cx - q - 1.) as i32;
                    while x as f64 <= cx + q + 1. {
                        let d: f64 = Lair::len(x as f64 - cx, z as f64 - cz) / q;
                        let top: i32 = ((1. - d * d) * hi + self.n(x as f64, 9., z as f64, 0.7) * 1.2).floor() as i32;
                        if d < 1. {
                            for y in 0..top { self.b.set(x, y, z, self.of(x, y, z, mix)); }
                        }
                        x += 1;
                    }
                }
                z += 1;
            }
        }
    }
    pub fn hoard(&self, x: i32, y: i32, z: i32) {
        self.b.set(x, y, z, Blocks::CHEST);
        self.p.chest0.set(arr![x, y, z]);
    }
    /// Its relatives around it, and last the one who rules here.
    pub fn home(&self, n: i32, r0: f64, r1: f64, x: f64, y: f64, z: f64) {
        {
            let mut i: i32 = 0;
            let mut t: i32 = 0;
            while i < n && t < 200 {
                'c3: {
                    let a: f64 = self.r.next() * 6.2832;
                    let d: f64 = r0 + self.r.next() * (r1 - r0);
                    let X: i32 = round(hpcore::exact::cos(a) * d) as i32;
                    let Z: i32 = round(hpcore::exact::sin(a) * d) as i32;
                    if self.b.get(X, -1, Z) == 0 || self.b.get(X, 0, Z) != 0 && self.b.get(X, 0, Z) != Blocks::AIR || self.b.get(X, 1, Z) != 0 && self.b.get(X,
                        1, Z) != Blocks::AIR { break 'c3; }
                    self.p.foe(X as f64, 0., Z as f64, self.r.next() * 6.28);
                    i += 1;
                }
                t += 1;
            }
        }
        self.p.foe(x, y, z, 0.);
    }
    pub fn lamp(&self, x: i32, y: i32, z: i32, id: i32) { self.b.set(x, y, z, id); }
    // ------------------------------------------------------------ the places
    pub fn set_draw(p: &Ref<Place>) { Lair::new(p).draw(); }
    pub fn draw(&self) {
        match self.p.site.type_.get() {
            place::Type::HEARTH => { self.hearth(); }
            place::Type::STONE => { self.stone(); }
            place::Type::MAZE => { self.maze(); }
            place::Type::STRONG => { self.strong(); }
            place::Type::HOLLOW => { self.hollow(); }
            place::Type::MIRE => { self.mire(); }
            place::Type::MOUND => { self.mound(); }
            place::Type::GROVE => { self.grove(); }
            place::Type::TOLL => { self.toll(); }
            place::Type::TOMB => { self.tomb(); }
            place::Type::CLOISTER => { self.cloister(); }
            place::Type::CRAG => { self.crag(); }
            place::Type::BELFRY => { self.belfry(); }
            place::Type::BRIAR => { self.briar(); }
            place::Type::WRECK => { self.wreck(); }
            place::Type::RIME => { self.rime(); }
            place::Type::MOONRING => { self.moonring(); }
            place::Type::ACRE => { self.acre(); }
            place::Type::RAGS => { self.rags(); }
            place::Type::CHAPEL => { self.chapel(); }
            _ => {}
        }
    }
    /// Ogres like fire, meat, and walls that say so.
    pub fn hearth(&self) {
        self.ground(11., &arr![Blocks::DIRT, Blocks::PATH, Blocks::DIRT, Blocks::GRASS]);
        for i in 0_i32..46 {
            let a: f64 = i as f64 * 6.2832 / 46.;
            let x: i32 = round(hpcore::exact::sin(a) * 11.) as i32;
            let z: i32 = round(hpcore::exact::cos(a) * 11.) as i32;
            if z > 8 && x.abs() < 4 || self.h(x, z, 794) < 0.12 { continue; }
            self.b.set(x, -1, z, Lair::cube(Blocks::DIRT));
            let t: i32 = 2 + (self.h(x, z, 795) * 2.) as i32;
            for y in 0..t { self.p.prop(x, y, z, Props::PALISADE, 0); }
            self.p.prop(x, t, z, Props::PALISADE_TOP, 0);
        }
        for s in (-1..=1).step_by(2) {
            self.needle(s as f64 * 4.5, 11., 1., 7, -s as f64 * 2.4, 0., &arr![Blocks::MARBLE, Blocks::STEMFLESH]);
            self.p.prop(s * 3, 0, 12, Props::SPIKES, 3);
        }
        for z in -2..=2 {
            for x in -2..=2 {
                let d: f64 = Lair::len(x as f64, z as f64);
                if d > 1.6 && d < 2.7 { self.b.set(x, 0, z, Blueprint::sh(Blocks::COBBLE, Blocks::S_SLAB)); } else if d < 1.6 { self.b.set(x, -1, z,
                    Lair::cube(Blocks::COAL)); }
            }
        }
        self.p.prop(0, 0, 0, Props::BRAZIER, 0);
        self.p.prop(1, 0, 0, Props::LOGPILE, 1);
        self.p.prop(-1, 0, 0, Props::LOGPILE, 0);
        self.p.prop(0, 0, -1, Props::LOGPILE, 2);
        for s in (-1..=1).step_by(2) {
            for z in (-9..=-5).step_by(4) {
                {
                    let mut y: i32 = 0;
                    while y < (if z < -6 { 6 } else { 5 }) {
                        self.b.set(s * 4, y, z, Blocks::LOG_OAK);
                        y += 1;
                    }
                }
            }
        }
        for z in -10..=-4 {
            for x in -5..=5 {
                self.b.set(x, if z < -6 { 6 } else { 5 }, z, if self.h(x, z, 796) < 0.08 { Blocks::AIR } else if z == -6
                    || z == -10 { Blocks::THATCH } else { Blueprint::sh(Blocks::THATCH, Blocks::S_SLAB) });
            }
        }
        for x in -3..=3 {
            for z in -9..=-7 {
                if self.h(x, z, 797) < 0.7 { self.b.set(x, -1, z, Blocks::THATCH); }
            }
        }
        self.hoard(-3, 0, -9);
        self.p.prop(3, 0, -9, Props::SACKS, 3);
        self.p.prop(3, 0, -8, Props::BARREL, 3);
        self.p.prop(5, 0, 2, Props::CAULDRON, 0);
        self.p.prop(-6, 0, 3, Props::FISHRACK, 1);
        self.p.prop(-6, 0, -1, Props::FISHRACK, 1);
        self.strew(12, 3.5, 9.5, &arr![Props::BONEPILE, Props::BONEPILE, Props::LOGPILE, Props::SACKS]);
        self.curve(1.2, 0.8, &Lair::st().BONE, &arr![Lair::at(&arr![0., 6., -14.]), Lair::at(&arr![0., 11., -10.]), Lair::at(&arr![0., 13., -2.]),
            Lair::at(&arr![0., 12.5, 6.]), Lair::at(&arr![0., 11., 11.])]);
        for i in 0_i32..6 {
            let z: f64 = -10. + i as f64 * 3.6;
            let w: f64 = 9.6 - (i as f64 - 2.5).abs() * 0.5;
            for s in (-1..=1).step_by(2) {
                self.curve(0.95, 0.6, &Lair::st().BONE, &arr![Lair::at(&arr![0., 11.5 + (if i > 0 { 1 } else { 0 }) as f64, z]),
                    Lair::at(&arr![s as f64 * w * 0.75, 11., z + 0.4]), Lair::at(&arr![s as f64 * w, 6., z + 1.]), Lair::at(&arr![s as f64 * w * 0.84, -1., z
                    + 2.2])]);
            }
        }
        self.ball(0., 11., 13., 3.6, 3., 3.8, &Lair::st().BONE);
        self.curve(2.2, 1.5, &Lair::st().BONE, &arr![Lair::at(&arr![0., 10., 14.]), Lair::at(&arr![0., 9., 17.]), Lair::at(&arr![0., 8.4, 19.])]);
        for s in (-1..=1).step_by(2) {
            self.ball(s as f64 * 1.8, 11.4, 16.2, 1.1, 1.2, 1.4, &arr![Blocks::AIR]);
            self.b.set(s * 2, 11, 15, Blocks::LAMP);
            self.curve(1.3, 0.3, &Lair::st().BONE, &arr![Lair::at(&arr![(s * 3) as f64, 12.5, 12.]), Lair::at(&arr![(s * 7) as f64, 14., 11.]),
                Lair::at(&arr![s as f64 * 9.5, 17.5, 13.]), Lair::at(&arr![s as f64 * 8.6, 21., 15.])]);
            self.curve(0.5, 0.3, &Lair::st().BONE, &arr![Lair::at(&arr![s as f64 * 1.2, 8., 18.5]), Lair::at(&arr![s as f64 * 1.3, 6.4, 18.8])]);
        }
        self.home(3, 4., 8., 0., 0., -6.);
    }
    /// A slab of the old hills, propped up long ago. Whatever sleeps under it does not like the sun.
    pub fn stone(&self) {
        self.ground(11., &arr![Blocks::MOSS, Blocks::GRASS, Blocks::STONE, Blocks::GRASS]);
        self.cave(9., 9., 8.5, 0.30, 3.2, 6.5, &arr![Blocks::STONE, Blocks::STONE, Blocks::MOSS, Blocks::COBBLE, Blocks::MOSS]);
        for z in -9..=9 {
            for x in -10..=10 {
                for y in (2 + 1..=10).rev() {
                    if self.b.get(x, y, z) & 255 != 0 && self.b.get(x, y, z) & 255 != Blocks::AIR {
                        if self.b.get(x, y + 1, z) == 0 {
                            self.b.set(x, y, z, Lair::cube(Blocks::GRASS));
                            let q: f64 = self.h(x, z, 798);
                            if q < 0.45 { self.b.set(x, y + 1, z, if q < 0.3 { Blocks::TALLGRASS } else { Blocks::FERN }); }
                        }
                        break;
                    }
                }
            }
        }
        self.p.tree(5, -4, Blocks::LOG_PINE, Blocks::L_PINE, 4);
        self.needle(-10., 7., 1.6, 5, 1., 0., &arr![Blocks::STONE, Blocks::MOSS]);
        self.needle(10., 6., 1.4, 4, -1., 1., &arr![Blocks::STONE, Blocks::MOSS]);
        self.hoard(0, 0, -5);
        self.p.prop(2, 0, -5, Props::BONEPILE, 0);
        self.strew(10, 2., 10., &arr![Props::BONEPILE, Blocks::MUSHROOM, Blocks::FERN, Blocks::GLOWCAP]);
        self.lamp(-3, 0, -4, Blocks::GLOWCAP);
        let rock: Arr<i32> = arr![Blocks::STONE, Blocks::STONE, Blocks::MOSS];
        self.curve(1.7, 1.7, &rock, &arr![Lair::at(&arr![-6., 7.4, 6.6]), Lair::at(&arr![-3., 8.4, 8.4]), Lair::at(&arr![0., 7.6, 9.]), Lair::at(&arr![3., 8.4,
            8.4]), Lair::at(&arr![6., 7.4, 6.6])]);
        self.ball(0., 6.6, 10.2, 1.7, 1.9, 1.7, &arr![Blocks::STONE, Blocks::MOSS]);
        for s in (-1..=1).step_by(2) {
            self.ball(s as f64 * 3.4, 6.2, 8.6, 1.3, 1., 1.2, &arr![Blocks::AIR]);
            self.b.set(s * 3, 6, 7, Blocks::LUMINITE | Blocks::PLACED).set(s * 4, 6, 7, Blocks::LUMINITE | Blocks::PLACED);
            self.curve(1., 0.3, &Lair::st().BONE, &arr![Lair::at(&arr![s as f64 * 3.2, -1., 9.]), Lair::at(&arr![s as f64 * 3., 2., 9.8]),
                Lair::at(&arr![s as f64 * 2.6, 4., 10.])]);
            self.curve(2.4, 0.5, &rock, &arr![Lair::at(&arr![(s * 8) as f64, 5., 1.]), Lair::at(&arr![(s * 11) as f64, 8., 1.]),
                Lair::at(&arr![(s * 14) as f64, 11.5, 0.])]);
        }
        self.p.tree(-3, -2, Blocks::LOG_PINE, Blocks::L_PINE, 15);
        self.p.tree(3, 1, Blocks::LOG_PINE, Blocks::L_PINE, 14);
        self.home(2, 3., 9., 0., 0., -1.);
    }
    /// Hedges that were a garden once. Whoever planted them forgot to draw the way out.
    pub fn maze(&self) {
        let R: i32 = 6;
        let w: i32 = R * 4 + 1;
        let o: i32 = w / 2;
        let wall: Arr<Arr<bool>> = grid![bool; w, w];
        for q in wall.slice() { q.fill(true); }
        let way: Deque<Arr<i32>> = Deque::new();
        let seen: Arr<Arr<bool>> = grid![bool; R, R];
        way.add_first(arr![R / 2, R - 1]);
        seen[R / 2].set(R - 1, true);
        while !way.is_empty() {
            let c: Arr<i32> = way.peek();
            for i in 1..4 {
                for k in 1..4 { wall[c[0] * 4 + i].set(c[1] * 4 + k, false); }
            }
            let f: i32 = self.r.set_next(4);
            let mut n: i32 = 0;
            {
                'l5: while n < 4 {
                    'c4: {
                        let d: Arr<i32> = arr![arr![1, 0], arr![0, 1], arr![-1, 0], arr![0, -1]][(f + n) % 4].clone();
                        let a: i32 = c[0] + d[0];
                        let e: i32 = c[1] + d[1];
                        if a < 0 || e < 0 || a >= R || e >= R || seen[a][e] { break 'c4; }
                        seen[a].set(e, true);
                        for i in 1..4 {
                            wall[c[0] * 4 + (if d[0] == 0 { i } else if d[0] > 0 { 4 } else { 0 })].set(c[1] * 4
                                + (if d[1] == 0 { i } else if d[1] > 0 { 4 } else { 0 }), false);
                        }
                        way.add_first(arr![a, e]);
                        break 'l5;
                    }
                    n += 1;
                }
            }
            if n == 4 { way.pop(); }
        }
        for i in 8..17 {
            for k in 8..17 { wall[i].set(k, (i == 8 || i == 16 || k == 8 || k == 16) && wall[i][k]); }
        }
        for i in 1..4 {
            wall[R / 2 * 4 + i].set(w - 1, false);
            wall[12 + i - 2].set(16, false);
        }
        for i in 0..w {
            for k in 0..w {
                let x: i32 = i - o;
                let z: i32 = k - o;
                self.b.set(x, -1, z, self.soil(x, z, &arr![Blocks::GRASS, Blocks::GRASS, Blocks::PATH, Blocks::MOSS]));
                if !wall[i][k] { continue; }
                let t: i32 = if self.h(x, z, 799) < 0.10 { 3 } else { 4 };
                for y in 0..t {
                    self.b.set(x, y, z, if y == 0 && self.h(x, z, 800) < 0.15 { Blocks::BR_MOSSY } else if self.h(x + y, z - y,
                        801) < 0.10 { Blocks::L_CHERRY } else { Blocks::L_OAK });
                }
                if i % 4 == 0 && k % 4 == 0 {
                    self.b.set(x, 0, z, Blocks::BR_MOSSY).set(x, 1, z, Blueprint::sh(Blocks::BR_STONE, Blocks::S_PILLAR));
                    if (i + k) % 16 == 0 { self.b.set(x, 4, z, Blocks::BR_STONE).set(x, 5, z, Blocks::LANTERN); }
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            let x: i32 = R / 2 * 4 + 2 - o + s * 2;
            for y in 0..5 { self.b.set(x, y, o, Blocks::BR_STONE); }
            self.p.prop(x, 5, o, Props::STATUE, 3);
        }
        for s in (-1..=1).step_by(2) {
            for z in (-12..=-8).step_by(4) {
                for y in 0..7 { self.b.set(s * 4, y, z, if y % 3 == 2 { Blocks::BR_MOSSY } else { Blocks::BR_STONE }); }
            }
            self.curve(1.1, 0.3, &Lair::st().BONE, &arr![Lair::at(&arr![(s * 4) as f64, 12., -10.]), Lair::at(&arr![(s * 8) as f64, 12.5, -10.]),
                Lair::at(&arr![s as f64 * 10.5, 15.5, -9.]), Lair::at(&arr![(s * 10) as f64, 19., -8.])]);
        }
        self.ball(0., 10., -10., 5., 4.2, 3.2, &arr![Blocks::L_OAK]);
        self.ball(0., 7.6, -7., 2.8, 2.2, 2.4, &arr![Blocks::L_OAK, Blocks::L_BIRCH]);
        for s in (-1..=1).step_by(2) {
            self.b.set(s * 2, 11, -7, Blocks::LAMP).set(s * 2, 11, -6, Blocks::AIR);
            self.ball(s as f64 * 5.6, 11., -10., 1.4, 1., 1., &arr![Blocks::L_OAK]);
            self.b.set(s, 7, -5, Blocks::LOG_OAK);
        }
        self.p.prop(0, 5, -5, Props::CHAIN, 3);
        self.hoard(0, 0, -3);
        self.p.prop(-2, 0, -3, Props::STATUE, 3);
        self.p.prop(2, 0, -3, Props::STATUE, 3);
        self.strew(16, 2., 12., &arr![Props::BONEPILE, Blocks::FL_WHITE, Blocks::FL_RED, Blocks::TALLGRASS, Blocks::FERN]);
        self.home(0, 5., 11., 0., 0., 0.);
    }
    /// Somebody trusted iron. Then something came that spins it.
    pub fn strong(&self) {
        for z in -9_i32..=9 {
            for x in -9_i32..=9 {
                let e: i32 = max(x.abs(), z.abs());
                let gone: f64 = self.h(x, z, 802);
                let fall: f64 = self.n(x as f64, 0., z as f64, 0.14) + (x + z) as f64 * 0.03;
                let gate: bool = z == 9 && x.abs() < 3;
                self.b.set(x, -1, z, if e == 9 { Blocks::BR_SLATE } else { self.soil(x, z, &arr![Blocks::BR_SLATE, Blocks::COBBLE, Blocks::BR_SLATE]) });
                if e == 9 && !gate {
                    let rib: bool = (x + z) % 6 == 0;
                    let t: i32 = if fall > 0.35 { 2 + (gone * 3.) as i32 } else { 8 };
                    for y in 0_i32..t {
                        self.b.set(x, y, z, if rib { Blocks::M_IRON } else if y == 5 && !rib && (x + z) % 3 == 0 { Props::at(Props::BARS,
                            if z.abs() == 9 { 3 } else { 1 }) } else { Blocks::BR_SLATE });
                    }
                } else if e < 9 && fall < 0.12 { self.b.set(x, 8, z, if x % 6 == 0 || z % 6 == 0 { Blocks::M_IRON } else { Blocks::BR_SLATE }); }
            }
        }
        for s in (-1..=1).step_by(2) {
            for z in (-4..=4).step_by(8) {
                for y in 0..8 { self.b.set(s * 5, y, z, if y == 0 || y == 7 { Blocks::BR_SLATE } else { Blocks::M_IRON }); }
                if self.b.has(s * 5, 8, z) { self.p.prop(s * 4, 7, z, Props::CHAIN, 0); }
                self.p.prop(s * 6, 0, z, Props::WEB, 0);
            }
        }
        for y in 0_i32..5 {
            for x in -3_i32..=3 {
                for z in -8_i32..=-5 {
                    if x.abs() == 3 || z == -5 {
                        let door: bool = z == -5 && x.abs() < 2 && y < 3;
                        self.b.set(x, y, z, if door { Blocks::AIR } else { Props::at(Props::BARS, if z == -5 { 3 } else { 1 }) });
                    }
                }
            }
        }
        for x in -2..=2 {
            self.b.set(x, 0, -8, if x == 0 { Blocks::AIR } else { Blocks::M_GOLD });
            if x == -2 || x == 2 { self.b.set(x, 1, -8, Blocks::M_GOLD); }
        }
        self.hoard(0, 0, -8);
        for i in 0_i32..22 {
            let x: i32 = self.r.set_next(17) - 8;
            let z: i32 = self.r.set_next(17) - 8;
            let y: i32 = self.r.set_next(7);
            if self.b.get(x, y, z) == 0 && (x.abs() > 6 || z.abs() > 6) { self.p.prop(x, y, z, Props::WEB, 0); }
        }
        self.lamp(-8, 3, 8, Blocks::LANTERN);
        self.strew(14, 3., 8., &arr![Props::CRATE, Props::BARREL, Props::WEB, Props::BONEPILE, Props::CHAIN]);
        let iron: Arr<i32> = arr![Blocks::M_IRON, Blocks::M_IRON, Blocks::BR_SLATE];
        self.ball(0., 12.4, -4., 3.6, 2.8, 5., &iron);
        self.ball(0., 11.6, 3., 2.4, 2., 2.4, &iron);
        for s in (-1..=1).step_by(2) {
            for i in 0..4 {
                let z: f64 = 4. - i as f64 * 2.8;
                let far: f64 = 7.5 - (i * 5) as f64;
                self.curve(0.9, 0.45, &iron, &arr![Lair::at(&arr![(s * 2) as f64, 12., z]), Lair::at(&arr![(s * 7) as f64, 17.5, (z + far) * 0.5]),
                    Lair::at(&arr![(s * 11) as f64, 9., far]), Lair::at(&arr![s as f64 * 12.5, -1., far * 1.2])]);
            }
            self.b.set(s, 12, 5, Blocks::RUBY | Blocks::PLACED).set(s * 2, 11, 5, Blocks::RUBY | Blocks::PLACED);
            self.curve(0.6, 0.3, &Lair::st().BONE, &arr![Lair::at(&arr![s as f64, 10.6, 5.]), Lair::at(&arr![s as f64 * 1.2, 8.8, 5.6])]);
        }
        self.home(3, 3., 7., 0., 0., -2.);
    }
    /// Sand that was looked at for too long. So were its visitors.
    pub fn hollow(&self) {
        self.ground(12., &arr![Blocks::SAND, Blocks::SAND, Blocks::SAND]);
        self.cave(9.5, 8., 8.5, 0.22, 3.4, 6., &arr![Blocks::SAND, Blocks::ICE, Blocks::ICE, Blocks::REDROCK, Blocks::CRYSTAL_CYAN]);
        for i in 0..9 {
            let a: f64 = i as f64 * 0.698 + 0.35;
            let d: f64 = 10.5 + self.r.next() * 2.;
            if hpcore::exact::cos(a) > 0.75 { continue; }
            self.needle(hpcore::exact::sin(a) * d, hpcore::exact::cos(a) * d, 0.8 + self.r.next(), 3 + self.r.set_next(5), hpcore::exact::sin(a) * 2.,
                hpcore::exact::cos(a) * 2., &arr![Blocks::ICE, Blocks::CRYSTAL_CYAN, Blocks::ICE]);
        }
        for q in arr![arr![-4., 5.], arr![4., 6.], arr![-6., 9.], arr![6., 10.], arr![-3., -3.], arr![4., -2.], arr![(0 - 5) as f64, 1.]].iter() {
            if self.b.get(q[0] as i32, 0, q[1] as i32) == 0 || self.b.get(q[0] as i32, 0, q[1] as i32) == Blocks::AIR { self.p.prop(q[0] as i32, 0,
                q[1] as i32, Props::STATUE, self.r.set_next(4)); }
        }
        self.lamp(5, 0, -4, Blocks::CRYSTAL_CYAN | Blocks::PLACED);
        self.lamp(-5, 0, -5, Blocks::CRYSTAL_CYAN | Blocks::PLACED);
        self.lamp(-5, 1, -5, Blocks::CRYSTAL_CYAN | Blocks::PLACED);
        self.hoard(0, 0, -6);
        self.strew(8, 3., 11., &arr![Props::BONEPILE, Blocks::DEADBUSH, Props::VASES]);
        let skin: Arr<i32> = arr![Blocks::ICE, Blocks::CRYSTAL_CYAN, Blocks::ICE];
        self.curve(1.9, 1.7, &skin, &arr![Lair::at(&arr![10., -2., 10.]), Lair::at(&arr![13., 3., 1.]), Lair::at(&arr![8., 9., -8.]), Lair::at(&arr![-4., 11.,
            -9.]), Lair::at(&arr![-11., 8., -1.]), Lair::at(&arr![-9.5, 9., 7.]), Lair::at(&arr![-3., 14., 9.]), Lair::at(&arr![0., 14.6, 10.])]);
        self.curve(0.4, 1.7, &skin, &arr![Lair::at(&arr![4., -1., 13.5]), Lair::at(&arr![8., 0., 13.]), Lair::at(&arr![10., -1., 10.])]);
        self.ball(0., 14.6, 12., 2.8, 2., 3.6, &skin);
        for s in (-1..=1).step_by(2) {
            self.b.set(s * 2, 15, 14, Blocks::CRYSTAL_PINK | Blocks::PLACED);
            self.curve(0.5, 0.3, &Lair::st().BONE, &arr![Lair::at(&arr![s as f64, 13., 15.]), Lair::at(&arr![s as f64, 11., 15.4])]);
        }
        self.home(3, 3., 10., 0., 0., -2.);
    }
    /// Warm water, slow bubbles, and one very large opinion in the middle.
    pub fn mire(&self) {
        self.ground(13., &arr![Blocks::MOSS, Blocks::GRASS, Blocks::CLAY, Blocks::MOSS]);
        self.pool(0., 0., 10., 9.5, 2, Blocks::CLAY);
        self.heap(0., 0., 4.2, 1., &arr![Blocks::MOSS, Blocks::GRASS]);
        for z in -4..=4 {
            for x in -4..=4 {
                if Lair::len(x as f64, z as f64) < 4.2 {
                    self.b.set(x, -1, z, Lair::cube(Blocks::MOSS));
                    self.b.set(x, -2, z, Lair::cube(Blocks::CLAY));
                    self.b.set(x, -3, z, Lair::cube(Blocks::CLAY));
                    self.b.set(x, 0, z, Blocks::AIR);
                }
            }
        }
        for z in 4..=11 {
            for x in -1..=1 {
                self.b.set(x, -1, z, if self.h(x, z, 803) < 0.16 { Blocks::WATER } else { Blocks::P_OAK });
                self.b.set(x, -2, z, Lair::cube(Blocks::CLAY));
            }
        }
        for q in arr![arr![-3., -3., 7., 3.6], arr![-9., -8., 6., 3.4], arr![10., -6., 8., 4.], arr![9., 8., 4., 2.6]].iter() {
            let X: i32 = q[0] as i32;
            let Z: i32 = q[1] as i32;
            let t: i32 = q[2] as i32;
            for y in -1..t { self.b.set(X, y, Z, Lair::cube(Blocks::STEMFLESH)); }
            for y in 0..3 {
                for z in -5..=5 {
                    for x in -5..=5 {
                        let d: f64 = ((x * x + z * z) as f64 + (y * y) as f64 * 3.2).sqrt();
                        if d < q[3] && (y == 0 || d > q[3] - 1.5) {
                            self.b.set(X + x, t + y, Z + z, Lair::cube(if self.h(X + x, Z + z + y,
                                804) < 0.13 { Blocks::STEMFLESH } else { Blocks::CAPFLESH }));
                        }
                    }
                }
            }
            self.b.set(X + 1, t - 1, Z, Blocks::BIGGLOW);
        }
        for i in 0_i32..80 {
            let x: i32 = self.r.set_next(23) - 11;
            let z: i32 = self.r.set_next(23) - 11;
            if self.b.get(x, -1, z) & 255 != Blocks::WATER || x.abs() < 2 && z > 0 { continue; }
            self.b.set(x, 0, z, if self.r.next() < 0.6 { Blocks::LILY } else { Blocks::REED });
        }
        self.hoard(-1, 0, -2);
        self.lamp(2, 0, -2, Blocks::GLOWCAP);
        self.strew(22, 10.5, 13., &arr![Blocks::REED, Blocks::REED, Blocks::GLOWCAP, Blocks::MUSHROOM, Blocks::FERN, Props::BONEPILE]);
        {
            let X: i32 = -10;
            let Z: i32 = -9;
            self.curve(2., 1.3, &arr![Blocks::STEMFLESH], &arr![Lair::at(&arr![X as f64, -1., Z as f64]), Lair::at(&arr![(X + 1) as f64, 7., Z as f64]),
                Lair::at(&arr![X as f64 + 0.5, 15., (Z + 1) as f64])]);
            for y in 0..5 {
                for z in -9..=9 {
                    for x in -9..=9 {
                        let d: f64 = ((x * x + z * z) as f64 + (y * y) as f64 * 3.4).sqrt();
                        if d < 8.4 && (y == 0 && d > 2. || d > 6.6) {
                            self.b.set(X + x, 14 + y, Z + z, Lair::cube(if self.h(X + x, Z + z + y,
                                804) < 0.13 { Blocks::STEMFLESH } else { Blocks::CAPFLESH }));
                        }
                    }
                }
            }
            for i in 0..7 {
                self.b.set(X + (hpcore::exact::cos(i as f64) * 5.) as i32, 13, Z + (hpcore::exact::sin(i as f64) * 5.) as i32, Blocks::BIGGLOW);
            }
        }
        self.ball(3., 2.6, -12., 5., 4.2, 3.6, &arr![Blocks::STONE, Blocks::MOSS]);
        self.ball(3., 1., -10., 5.6, 2., 3., &arr![Blocks::MOSS, Blocks::STONE]);
        for s in (-1..=1).step_by(2) {
            self.ball((3 + s * 3) as f64, 7., -11., 1.8, 1.7, 1.6, &arr![Blocks::STONE, Blocks::MOSS]);
            self.b.set(3 + s * 3, 7, -9, Blocks::LUMINITE | Blocks::PLACED);
        }
        for x in 0..=6 { self.b.set(x, 4 - (if x == 0 || x == 6 { 0 } else { 1 }), -8, Blocks::AIR); }
        self.home(4, 10.5, 12.5, 0., 0., 1.);
    }
    /// A king is buried here, with everything he could not do without. The boar came later and stayed.
    pub fn mound(&self) {
        self.ground(13., &arr![Blocks::GRASS, Blocks::GRASS, Blocks::DIRT, Blocks::GRASS]);
        self.cave(9.5, 8., 9.5, 0.34, 3., 6., &arr![Blocks::DIRT, Blocks::DIRT, Blocks::GRASS, Blocks::STONE]);
        for z in -11..=11 {
            for x in -11..=11 {
                for y in (0..=9).rev() {
                    let v: i32 = self.b.get(x, y, z) & 255;
                    if v == 0 || v == Blocks::AIR { continue; }
                    if self.b.get(x, y + 1, z) == 0 {
                        self.b.set(x, y, z, Lair::cube(Blocks::GRASS));
                        let q: f64 = self.h(x, z, 805);
                        if q < 0.5 {
                            self.b.set(x, y + 1, z, if q < 0.36 { Blocks::TALLGRASS } else if q < 0.43 { Blocks::HEATHER } else { Blocks::FL_WHITE });
                        }
                    }
                    break;
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            for z in (5..=9).step_by(2) {
                self.b.set(s * 3, -1, z, Blocks::BR_STONE);
                for y in 0..6 { self.b.set(s * 3, y, z, Blocks::BR_MOSSY); }
            }
        }
        for x in -3..=3 {
            for z in 5..=9 { self.b.set(x, 6, z, if z % 2 == 1 { Blocks::BR_STONE } else { Blocks::BR_MOSSY }); }
        }
        for i in 0..12 {
            let a: f64 = i as f64 * 0.5236 + 0.26;
            if hpcore::exact::cos(a) > 0.9 { continue; }
            let x: i32 = round(hpcore::exact::sin(a) * 13.) as i32;
            let z: i32 = round(hpcore::exact::cos(a) * 13.) as i32;
            let t: i32 = 3 + self.r.set_next(3);
            self.b.set(x, -1, z, Lair::cube(Blocks::STONE));
            for y in 0..t {
                self.b.set(x, y, z, if y == 2 && i % 3 == 0 { Blocks::RUNESTONE } else { Lair::cube(if self.h(x, z + y,
                    806) < 0.4 { Blocks::MOSS } else { Blocks::STONE }) });
            }
        }
        self.p.prop(0, 0, -5, Props::COFFIN, 3);
        self.hoard(2, 0, -5);
        self.p.prop(-2, 0, -5, Props::VASES, 3);
        self.p.prop(-3, 0, -3, Props::CANDLES, 0);
        self.p.prop(3, 0, -3, Props::CANDLES, 0);
        self.strew(8, 2., 6., &arr![Props::BONEPILE, Props::VASES]);
        self.strew(18, 10., 13., &arr![Blocks::HEATHER, Blocks::TALLGRASS, Blocks::FL_YELLOW, Blocks::FERN]);
        for y in 5..24 {
            for x in -1..=1 {
                if y > 6 || x == 0 { self.b.set(x, y, -3, if x == 0 { Blocks::BR_SLATE } else { Blocks::M_IRON }); }
            }
        }
        for x in -5_i32..=5 {
            self.b.set(x, 24 + (if x.abs() == 5 { 1 } else { 0 }), -3, Blocks::M_GOLD);
            if x.abs() < 2 { self.b.set(x, 24, -4, Blocks::M_GOLD).set(x, 24, -2, Blocks::M_GOLD); }
        }
        for y in 25..29 { self.b.set(0, y, -3, if y % 2 == 0 { Blocks::LOG_OAK } else { Blocks::WOOL_RED }); }
        self.ball(0., 30., -3., 1.3, 1.3, 1.3, &arr![Blocks::M_GOLD]);
        self.b.set(0, 30, -2, Blocks::RUBY | Blocks::PLACED);
        self.p.prop(1, 20, -2, Props::IVY, 3);
        self.p.prop(-1, 15, -2, Props::IVY, 3);
        self.p.prop(0, 11, -2, Props::IVY, 3);
        self.home(3, 10., 12., 0., 0., 0.);
    }
    /// Six roots, older than the wood around them, hold hands. The seventh one walks.
    pub fn grove(&self) {
        self.ground(13.5, &arr![Blocks::MOSS, Blocks::GRASS, Blocks::MOSS, Blocks::GRASS]);
        for i in 0..6 {
            let a: f64 = i as f64 * 1.0472 + 0.5236;
            let c: f64 = a + 2.3;
            self.arch(hpcore::exact::sin(a) * 12., hpcore::exact::cos(a) * 12., hpcore::exact::sin(c) * 11., hpcore::exact::cos(c) * 11., 10.
                + self.r.next() * 2., 1.7, 0.8, &arr![Blocks::ANCIENTWOOD, Blocks::ANCIENTWOOD, Blocks::MOSS]);
        }
        for i in 0..90 {
            let a: f64 = self.r.next() * 6.2832;
            let d: f64 = self.r.next() * 11.;
            let x: i32 = round(hpcore::exact::sin(a) * d) as i32;
            let z: i32 = round(hpcore::exact::cos(a) * d) as i32;
            for y in (4 + 1..=13).rev() {
                if self.b.get(x, y, z) & 255 == Blocks::ANCIENTWOOD {
                    if self.b.get(x, y - 1, z) == 0 { self.b.set(x, y - 1, z, if self.r.next() < 0.35 { Blocks::GLOWFRUIT } else { Blocks::L_ANCIENT }); }
                    if self.b.get(x, y + 1, z) == 0 { self.b.set(x, y + 1, z, Blocks::L_ANCIENT); }
                    break;
                }
            }
        }
        self.heap(0., -8., 3.2, 2.2, &arr![Blocks::MOSS, Blocks::STONE, Blocks::LUMINITE]);
        self.hoard(0, 0, -5);
        self.lamp(-3, 0, -5, Blocks::LUMINITE | Blocks::PLACED);
        self.lamp(4, 0, -6, Blocks::LUMINITE | Blocks::PLACED);
        self.strew(46, 2., 13., &arr![Blocks::FERN, Blocks::FERN, Blocks::GLOWCAP, Blocks::FL_BLUE, Blocks::TALLGRASS, Blocks::SAPLING, Blocks::MUSHROOM]);
        let bark: Arr<i32> = arr![Blocks::ANCIENTWOOD, Blocks::ANCIENTWOOD, Blocks::MOSS];
        self.curve(3.2, 1.6, &bark, &arr![Lair::at(&arr![0., 9.5, 0.]), Lair::at(&arr![0.6, 14., 0.]), Lair::at(&arr![-0.4, 20., 0.5])]);
        for i in 0..5 {
            let a: f64 = i as f64 * 1.2566 + 0.4;
            let X: f64 = hpcore::exact::sin(a) * 7.5;
            let Z: f64 = hpcore::exact::cos(a) * 7.5;
            self.curve(1.2, 0.4, &bark, &arr![Lair::at(&arr![0., (15 + i % 2 * 2) as f64, 0.]), Lair::at(&arr![X * 0.6, 18., Z * 0.6]), Lair::at(&arr![X, (19
                + i % 3) as f64, Z])]);
            self.ball(X, (20 + i % 3) as f64, Z, 4.4, 2.8, 4.4, &arr![Blocks::L_ANCIENT]);
            self.b.set(X as i32, 17, Z as i32, Blocks::GLOWFRUIT);
        }
        self.ball(0., 23.5, 0., 6., 3.6, 6., &arr![Blocks::L_ANCIENT]);
        self.home(4, 5., 11., 0., 0., -1.);
    }
    /// The road is long gone. The toll is not.
    pub fn toll(&self) {
        self.ground(12., &arr![Blocks::GRASS, Blocks::PATH, Blocks::GRASS]);
        for x in -13_i32..=13 {
            for z in -5_i32..=5 {
                let e: f64 = z.abs() as f64 + self.n(x as f64, 0., 3., 0.3) * 1.2;
                if x.abs() > 12 && e > 3. { continue; }
                if e < 4.4 && x.abs() < 13 {
                    for y in 1..=2 { self.b.set(x, -y, z, Blocks::WATER); }
                    self.b.set(x, -3, z, Lair::cube(Blocks::CLAY));
                } else { self.b.set(x, -1, z, Lair::cube(Blocks::COBBLE)); }
            }
        }
        for z in -9_i32..=9 {
            let up: i32 = round(max(0., 2.4 - hpcore::exact::pow(z as f64 / 8., 2.) * 2.6)) as i32;
            for x in -3_i32..=3 {
                let rail: bool = x.abs() == 3;
                for y in (if z.abs() > 4 { -1 } else { max(-1, up - 1) })..up {
                    self.b.set(x, y, z, if y == up - 1 { if self.h(x, z, 807) < 0.2 { Blocks::BR_MOSSY } else { Blocks::COBBLE } } else { Blocks::BR_STONE });
                }
                if up == 0 { self.b.set(x, -1, z, Blocks::COBBLE); }
                if rail { self.b.set(x, up, z, Blocks::BR_STONE); }
                if rail && z % 4 == 0 {
                    self.b.set(x, up + 1, z, if z % 8 == 0 { Blocks::LANTERN } else { Blueprint::sh(Blocks::BR_STONE, Blocks::S_SLAB) });
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            for z in -1..=1 {
                for y in 0..9 {
                    for k in 4..=5 {
                        self.b.set(s * k, if y - 3 < -2 { -2 } else { y }, z, if y == 8 && z == 0 { Blueprint::sh(Blocks::BR_SLATE,
                            Blocks::S_SLAB) } else { Blocks::BR_STONE });
                    }
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            for k in 4..=5 {
                for z in -1..=1 {
                    self.b.set(s * k, -1, z, Blocks::BR_STONE).set(s * k, -2, z, Blocks::BR_STONE).set(s * k, -3, z, Blocks::BR_STONE);
                }
            }
        }
        for x in -4..=4 {
            for z in -1..=1 {
                self.b.set(x, 8, z, Blocks::BR_MOSSY).set(x, 9, z, Blueprint::sh(Blocks::BR_SLATE, if z == 0 { Blocks::S_CUBE } else if z < 0 { Blocks::S_SLOPE
                    + 2 } else { Blocks::S_SLOPE + 3 }));
            }
        }
        for x in (-2..=2).step_by(2) { self.p.prop(x, 7, 0, Props::CHAIN, 3); }
        self.p.prop(0, 6, 0, Props::BELL, 3);
        self.hoard(6, 0, -8);
        self.p.prop(5, 0, -8, Props::MAPTABLE, 3);
        self.p.prop(7, 0, -8, Props::SACKS, 3);
        self.p.prop_6(-5, 0, 8, Props::SIGN, 3, 6);
        self.p.prop(5, 0, 9, Props::LAMPPOST, 3);
        self.p.prop(-5, 0, -8, Props::LAMPPOST, 3);
        self.strew(16, 7., 12., &arr![Props::BONEPILE, Blocks::TALLGRASS, Blocks::FL_YELLOW, Props::CRATE, Blocks::FERN]);
        for s in (-1..=1).step_by(2) {
            let X: f64 = s as f64 * 9.5;
            let st: Arr<i32> = arr![Blocks::BR_STONE, Blocks::BR_STONE, Blocks::BR_MOSSY];
            for k in (-1..=1).step_by(2) {
                self.curve(1.3, 1.5, &st, &arr![Lair::at(&arr![X + k as f64 * 1.4, -3., 0.]), Lair::at(&arr![X + k as f64 * 1.3, 3., 0.]), Lair::at(&arr![X
                    + k as f64, 8., 0.])]);
            }
            self.ball(X, 11., 0., 3., 3.6, 2., &st);
            self.ball(X - (s * 3) as f64, 13.6, 0., 1.7, 1.5, 1.6, &arr![Blocks::BR_SLATE]);
            self.ball(X + (s * 3) as f64, 13.6, 0., 1.7, 1.5, 1.6, &arr![Blocks::BR_SLATE]);
            self.ball(X, 16.8, 0., 1.8, 2.3, 1.8, &arr![Blocks::BR_SLATE]);
            self.b.set(X.floor() as i32, 17, 2, Blocks::LUMINITE | Blocks::PLACED).set(X.ceil() as i32, 17, 2, Blocks::LUMINITE | Blocks::PLACED);
            self.curve(1., 0.9, &st, &arr![Lair::at(&arr![X - (s * 3) as f64, 13., 0.]), Lair::at(&arr![X - (s * 4) as f64, 10.5, 2.]),
                Lair::at(&arr![X - s as f64 * 3.4, 12., 4.])]);
            self.curve(1., 0.9, &st, &arr![Lair::at(&arr![X + (s * 3) as f64, 13., 0.]), Lair::at(&arr![X + (s * 4) as f64, 9., 1.]), Lair::at(&arr![X
                + s as f64 * 3.6, 6., 2.])]);
            self.curve(0.9, 0.4, &arr![Blocks::M_IRON], &arr![Lair::at(&arr![X - (s * 2) as f64, 9., 4.]), Lair::at(&arr![X - (s * 7) as f64, 15., 4.]),
                Lair::at(&arr![X - (s * 13) as f64, 22., 4.])]);
            self.curve(0.6, 0.5, &arr![Blocks::M_GOLD], &arr![Lair::at(&arr![X - (s * 5) as f64, 10.4, 4.]), Lair::at(&arr![X - s as f64 * 2.6, 13., 4.])]);
        }
        self.home(3, 7., 11., 0., 2.2, -2.);
    }
    /// The lamps are lit every evening. Nobody has seen by whom.
    pub fn tomb(&self) {
        self.ground(13., &arr![Blocks::GRASS, Blocks::PATH, Blocks::GRASS, Blocks::MOSS]);
        for z in -11_i32..=6 {
            for x in -8_i32..=8 {
                let e: i32 = max(x.abs(), if (z as f64 + 2.5).abs() - 0.5 > 8. { 8 } else { 0 });
                self.b.set(x, -1, z, Blocks::BR_SLATE);
                self.b.set(x, 0, z, if x + z & 1 == 0 { Blocks::MARBLE } else { Blocks::BR_SLATE });
                let wall: bool = x.abs() == 7 && z > -11 && z < 3 || z == -10 && x.abs() < 8 || z == 2 && x.abs() < 8 && x.abs() > 2;
                if wall {
                    for y in 1_i32..8 {
                        self.b.set(x, y, z, if y > 2 && y < 6 && (if x.abs() == 7 { z % 4 == 0 } else { x % 4 == 0 && x != 0 }) { Blueprint::sh(Blocks::GLASS,
                            if x.abs() == 7 { Blocks::S_PANEL_Z } else { Blocks::S_PANEL_X }) } else if y == 7 { Blocks::RUNESTONE } else { Blocks::BR_SLATE });
                    }
                }
                if e < 8 && x.abs() < 7 && z > -10 && z < 2 {
                    for y in 1..8 { self.b.set(x, y, z, Blocks::AIR); }
                }
            }
        }
        for x in -2_i32..=2 {
            for y in 5_i32..8 { self.b.set(x, y, 2, if y == 5 && x.abs() < 2 { Blocks::AIR } else { Blocks::BR_SLATE }); }
            self.b.set(x, -1, 7, Blocks::BR_SLATE);
            self.b.set(x, 0, 7, Blueprint::sh(Blocks::MARBLE, Blocks::S_STAIR + 3));
        }
        for s in (-1..=1).step_by(2) {
            for k in 0..2 {
                let x: i32 = s * (4 + k * 3);
                for y in 1..8 {
                    self.b.set(x, y, 5, Blueprint::sh(Blocks::MARBLE, if y == 1 || y == 7 { Blocks::S_CUBE } else { Blocks::S_PILLAR }));
                }
            }
        }
        Blueprint::hip(&self.b, -8, 8, -11, 6, 8, Blocks::ROOF_BLUE, false);
        for z in -9..=1 {
            for x in -6..=6 {
                if self.b.get(x, 8, z) != 0 && self.b.get(x, 8, z) & 255 == Blocks::AIR && z % 4 == 0 && x == 0 { self.p.prop(x, 8, z, Props::CHAIN, 0); }
            }
        }
        self.p.prop(0, 1, -8, Home::id(&s!("Bone Altar")), 3);
        self.hoard(3, 1, -9);
        for s in (-1..=1).step_by(2) {
            for z in (-8..=-1).step_by(3) {
                if z < -7 && s > 0 { continue; }
                self.p.prop(s * 5, 1, z, Props::COFFIN, if s > 0 { 0 } else { 1 });
                self.p.prop(s * 6, 1, z + 1, Props::CANDLES, 0);
            }
        }
        for x in -5..=-3 { self.b.set(x, 1, -9, Blocks::SHELF).set(x, 2, -9, Blocks::SHELF); }
        self.p.prop(-2, 1, -7, Props::LECTERN, 3);
        self.p.prop_6(0, 1, -3, Props::RUG, 3, 5);
        self.p.prop_6(0, 1, 0, Props::RUG, 3, 5);
        self.lamp(-6, 1, 1, Blocks::LAMP);
        self.lamp(6, 1, 1, Blocks::LAMP);
        for s in (-1..=1).step_by(2) {
            self.p.prop(s * 4, 0, 9, Props::LAMPPOST, 3);
            self.p.prop(s * 3, 0, 11, Props::STATUE, 3);
        }
        self.strew(16, 9.5, 13., &arr![Blocks::HEATHER, Blocks::TALLGRASS, Blocks::FERN, Props::VASES, Blocks::MOONBLOOM]);
        let robe: Arr<i32> = arr![Blocks::BR_SLATE, Blocks::BR_SLATE, Blocks::RUNESTONE];
        self.curve(4.6, 2.9, &robe, &arr![Lair::at(&arr![0., -1., -15.]), Lair::at(&arr![0., 9., -15.5]), Lair::at(&arr![0., 19., -15.])]);
        self.ball(0., 19., -15., 4.2, 2.6, 3., &arr![Blocks::BR_SLATE]);
        self.ball(0., 23., -14.5, 2.9, 3.4, 2.9, &arr![Blocks::BR_SLATE]);
        self.ball(0., 22.6, -12.4, 1.7, 2., 1.5, &arr![Blocks::AIR]);
        self.b.set(-1, 23, -13, Blocks::LUMINITE | Blocks::PLACED).set(1, 23, -13, Blocks::LUMINITE | Blocks::PLACED);
        for s in (-1..=1).step_by(2) {
            self.curve(1.7, 1., &robe, &arr![Lair::at(&arr![s as f64 * 3.6, 19., -14.5]), Lair::at(&arr![(s * 5) as f64, 18.5, -10.]),
                Lair::at(&arr![s as f64 * 1.6, 20.4, -6.5])]);
        }
        self.ball(0., 21.6, -6., 1.7, 1.7, 1.7, &arr![Blocks::GLASS]);
        self.b.set(0, 22, -6, Blocks::LAMP).set(0, 21, -6, Blocks::LAMP);
        self.b.set(0, 24, -6, Blocks::M_GOLD).set(0, 23, -6, Blocks::M_GOLD);
        self.home(3, 9., 12., 0., 1., -5.);
    }
    /// They built it around a spring, and then the spring had other plans.
    pub fn cloister(&self) {
        for z in -13_i32..=13 {
            for x in -13_i32..=13 {
                let e: i32 = max(x.abs(), z.abs());
                if e == 13 && self.h(x, z, 808) < 0.3 { continue; }
                self.b.set(x, -1, z, self.soil(x, z, &arr![Blocks::BR_STONE, Blocks::BR_MOSSY, Blocks::MOSS, Blocks::COBBLE]));
                if e < 9 {
                    let k: i32 = if e < 7 { 3 } else { 1 };
                    let step: bool = z > 6 && x.abs() < 3;
                    for y in 1..=k { self.b.set(x, -y, z, if step { Blocks::BR_MOSSY } else { Blocks::WATER }); }
                    if step {
                        self.b.set(x, -1, z, if z == 8 { Blueprint::sh(Blocks::BR_MOSSY, Blocks::S_SLAB) } else { Blocks::WATER });
                    }
                    self.b.set(x, -k - 1, z, self.of(x, 5, z, &arr![Blocks::BR_MOSSY, Blocks::CLAY, Blocks::COBBLE]));
                }
            }
        }
        for i in (-10_i32..=9).step_by(4) {
            for s in 0_i32..4 {
                if s == 0 && i.abs() < 3 { continue; }
                let x: i32 = if s == 0 || s == 1 { i } else if s == 2 { -11 } else { 10 };
                let z: i32 = if s == 0 { 10 } else if s == 1 { -11 } else { i };
                let whole: bool = self.h(x, z, 809) < 0.55;
                self.column(x, z, if whole { 7 } else { 2 + (self.h(x, z, 810) * 4.) as i32 }, whole, Blocks::BR_STONE, Blocks::BR_MOSSY);
                if whole {
                    self.p.prop(x, 4, z + (if s == 1 { 2 } else { 0 }), Props::IVY, 3);
                    let next: bool = self.h(if s < 2 { x + 4 } else { x }, if s < 2 { z } else { z + 4 }, 809) < 0.55;
                    if next && i < 9 {
                        for k in 2..4 {
                            for q in 0..2 {
                                self.b.set(if s < 2 { x + k } else { x + q }, 6, if s < 2 { z + q } else { z + k }, Blocks::BR_MOSSY);
                            }
                        }
                    }
                }
            }
        }
        for z in -3_i32..=3 {
            for x in -3_i32..=3 {
                let cut: bool = x.abs() + z.abs() > 4;
                if cut { continue; }
                for y in -4..0 { self.b.set(x, y, z, if y == -1 { Blocks::BR_MOSSY } else { Blocks::BR_STONE }); }
            }
        }
        self.hoard(0, 0, -2);
        self.p.prop(-2, 0, -1, Props::STATUE, 3);
        self.lamp(2, 0, -1, Blocks::GLOWCAP);
        for i in 0..40 {
            let x: i32 = self.r.set_next(17) - 8;
            let z: i32 = self.r.set_next(17) - 8;
            if self.b.get(x, -1, z) & 255 == Blocks::WATER && self.b.get(x, 0, z) == 0 { self.b.set(x, 0, z, Blocks::LILY); }
        }
        self.strew(26, 10., 13., &arr![Blocks::FERN, Blocks::MOSS, Blocks::GLOWCAP, Props::BONEPILE, Blocks::TALLGRASS, Blocks::REED]);
        let scale: Arr<i32> = arr![Blocks::ROOF_TEAL, Blocks::BR_MOSSY, Blocks::ROOF_TEAL];
        let neck: Arr<Arr<Arr<f64>>> = arr![arr![arr![0., -3., -7.], arr![0., 6., -10.], arr![0., 13., -9.], arr![0., 15.5, -4.]], arr![arr![-6., -3., -5.],
            arr![-8., 5., -7.], arr![-7., 10., -4.], arr![-4., 10.5, 0.]], arr![arr![6., -3., -5.], arr![8., 6., -6.], arr![7.5, 11., -3.], arr![4., 11.5,
            1.]]];
        for i in 0..3 {
            let q: Arr<Arr<f64>> = neck[i].clone();
            let e: Arr<f64> = q[3].clone();
            self.curve(2., 1.3, &scale, &q);
            self.ball(e[0], e[1], e[2] + 1.4, 2., 1.6, 2.8, &scale);
            self.curve(0.8, 0.5, &scale, &arr![Lair::at(&arr![e[0], e[1] - 1.8, e[2] + 1.]), Lair::at(&arr![e[0], e[1] - 2.8, e[2] + 3.6])]);
            for s in (-1..=1).step_by(2) {
                self.b.set(round(e[0]) as i32 + s * 2, e[1] as i32 + 1, round(e[2]) as i32 + 2, Blocks::LUMINITE | Blocks::PLACED);
                self.curve(0.5, 0.3, &Lair::st().BONE, &arr![Lair::at(&arr![e[0] + s as f64, e[1] + 1.4, e[2]]), Lair::at(&arr![e[0] + s as f64 * 1.6, e[1]
                    + 3.6, e[2] - 1.6])]);
                self.b.set(round(e[0]) as i32 + s, e[1] as i32 - 1, round(e[2]) as i32 + 4, Blocks::MARBLE);
            }
        }
        self.home(3, 10., 12.5, 0., 0., 1.);
    }
    /// A seat with a view, for somebody with wings and no manners.
    pub fn crag(&self) {
        let a: i32 = if self.p.site.bio.get() == 4 { Blocks::SAND } else { Blocks::REDROCK };
        let c: i32 = if self.p.site.bio.get() == 5 { Blocks::STONE } else { Blocks::REDROCK };
        self.ground(12.5, &arr![c, Blocks::DIRT, a, c]);
        self.cave(9., 10., 8., 0.36, 3.6, 6.5, &arr![c, c, a, Blocks::SLATE]);
        self.needle(-8., -5., 3., 15, 1.5, 2., &arr![c, c, Blocks::SLATE]);
        self.needle(7., -7., 3.4, 18, -2., 2.5, &arr![c, a, c]);
        self.needle(10., 2., 2., 9, -1., 0., &arr![c, a]);
        self.needle(-11., 5., 1.6, 6, 1., 0., &arr![c, a]);
        self.needle(0., -9., 3.2, 13, 0., 1., &arr![c, Blocks::SLATE, c]);
        self.hoard(0, 0, -5);
        self.lamp(3, 0, -4, Props::at(Props::BRAZIER, 0));
        self.strew(18, 2., 12., &arr![Props::BONEPILE, Props::BONEPILE, Blocks::DEADBUSH, Props::SACKS]);
        let seg: Arr<Arr<i32>> = arr![arr![Blocks::SLATE], arr![c]];
        let tail: Arr<Arr<f64>> = arr![arr![0., 8., -11.], arr![0., 17., -13.], arr![0., 24., -9.], arr![0., 26., -2.], arr![0., 22., 4.]];
        self.curve(2., 1.1, &seg[0], &tail);
        for i in 0..9 {
            let mut t: f64 = i as f64 / 8. * 4.;
            let k: i32 = min(3, t as i32);
            t -= k as f64;
            self.ball(0., tail[k][1] + (tail[k + 1][1] - tail[k][1]) * t, tail[k][2] + (tail[k + 1][2] - tail[k][2]) * t, 2.7 - i as f64 * 0.12, 1.7, 1.7,
                &arr![c]);
        }
        self.ball(0., 20.5, 5., 2.2, 2.4, 2.2, &arr![c]);
        self.curve(1.1, 0.2, &Lair::st().BONE, &arr![Lair::at(&arr![0., 18.6, 5.6]), Lair::at(&arr![0., 16., 6.4]), Lair::at(&arr![0., 13.4, 5.])]);
        self.home(3, 8., 12., 0., 0., -1.);
    }
    /// It rang for weddings. Now it rings when something lands on it.
    pub fn belfry(&self) {
        self.ground(11.5, &arr![Blocks::GRASS, Blocks::COBBLE, Blocks::GRASS, Blocks::PATH]);
        let R: i32 = 5;
        let z0: i32 = -4;
        for y in -1_i32..24 {
            for z in -R..=R {
                for x in -R..=R {
                    let e: i32 = max(x.abs(), z.abs());
                    let cor: bool = x.abs() == R && z.abs() == R;
                    let top: f64 = 23. - max(0., self.n(x as f64, 2., z as f64, 0.22) * 9. + (x - z) as f64 * 0.55);
                    if y as f64 > top { continue; }
                    if y == -1 {
                        self.b.set(x, y, z + z0, Blocks::BR_STONE);
                        continue;
                    }
                    let lvl: bool = y == 7 || y == 14 || y == 20;
                    if e == R {
                        let gate: bool = z == R && x.abs() < 3 && y < 5 - x.abs() / 2;
                        let win: bool = y % 7 > 2 && y % 7 < 5 && (x == 0 || z == 0) && y > 6 && y < 14;
                        let open: bool = y > 15 && y < 20 && x.abs() < 4 && z.abs() < 4 || y > 15 && y < 20 && (x.abs() < 3 || z.abs() < 3);
                        if gate || win || open {
                            self.b.set(x, y, z + z0, Blocks::AIR);
                            continue;
                        }
                        self.b.set(x, y, z + z0, if cor { Blocks::BR_SLATE } else if lvl { Blueprint::sh(Blocks::BR_SLATE,
                            Blocks::S_CUBE) } else if self.h(x * 7 + y, z * 5 - y, 811) < 0.14 { Blocks::BR_MOSSY } else { Blocks::BR_STONE });
                    } else {
                        self.b.set(x, y, z + z0, if lvl && !(x == -4 && z == -4) && self.h(x + y, z, 812) > 0.10 { Blocks::P_OAK } else { Blocks::AIR });
                    }
                }
            }
        }
        for y in 0..21 { self.b.set(-4, y, z0 - 4, Blocks::LADDER | 1_i32 << 8); }
        for x in -4..=4 { self.b.set(x, 19, z0, Blocks::LOG_OAK); }
        self.p.prop(0, 18, z0, Props::BELL, 3);
        self.p.prop(1, 18, z0, Props::CHAIN, 3);
        for z in 1..=4 {
            for x in 1..=4 {
                if self.h(x, z, 813) < 0.7 { self.b.set(x, 15, z0 + z, Blueprint::sh(Blocks::THATCH, Blocks::S_SLAB)); }
            }
        }
        self.hoard(3, 15, z0 - 3);
        self.b.set(3, 14, z0 - 3, Blocks::P_OAK);
        self.p.prop(2, 0, z0 - 3, Props::HAY, 0);
        self.p.prop(-3, 0, z0 + 3, Props::BARREL, 0);
        self.heap(6.5, 4., 2.6, 1.8, &arr![Blocks::BR_STONE, Blocks::COBBLE, Blocks::BR_MOSSY]);
        self.heap(-7., 2., 2., 1.4, &arr![Blocks::COBBLE, Blocks::BR_STONE]);
        self.strew(18, 6., 11., &arr![Props::BONEPILE, Blocks::COBBLE, Blocks::TALLGRASS, Blocks::FERN, Blocks::FL_YELLOW]);
        for s in (-1..=1).step_by(2) {
            self.curve(1.1, 0.9, &arr![Blocks::BR_STONE, Blocks::BR_MOSSY], &arr![Lair::at(&arr![s as f64 * 10.5, -1., -4.]), Lair::at(&arr![s as f64 * 9.5,
                6., -4.]), Lair::at(&arr![(s * 5) as f64, 12., -4.])]);
            self.curve(1.4, 0.5, &arr![Blocks::BR_SLATE], &arr![Lair::at(&arr![(s * 5) as f64, 16., -7.]), Lair::at(&arr![(s * 10) as f64, 24., -9.]),
                Lair::at(&arr![(s * 15) as f64, 22., -9.])]);
            for k in 1..4 {
                self.curve(0.6, 0.3, &arr![Blocks::BR_SLATE], &arr![Lair::at(&arr![s as f64 * (6. + k as f64 * 2.2), 18. + k as f64 * 1.6, -8.4]),
                    Lair::at(&arr![s as f64 * (6. + k as f64 * 2.6), (14 + k) as f64, -9.]), Lair::at(&arr![s as f64 * (5.6 + k as f64 * 2.8), 11.
                    + k as f64 * 1.5, -9.])]);
            }
        }
        for y in 0..5 {
            for z in -4..=4 {
                for x in -4..=4 {
                    let w: f64 = 3.7 - y as f64 * 0.35 - (if y == 4 { 0.8 } else { 0. });
                    let d: f64 = Lair::len(x as f64, z as f64);
                    if d < w && (d > w - 1.2 || y == 4) && !(x < -1 && z > 0 && y < 3) {
                        self.b.set(7 + x, y, 5 + z, if self.h(x, z + y, 831) < 0.2 { Blocks::M_COPPER } else { Blocks::M_GOLD });
                    }
                }
            }
        }
        self.b.set(7, 5, 5, Blocks::M_GOLD);
        self.home(3, 7., 10.5, 0., 0., 5.);
    }
    /// The hut has legs. It has not used them for a while.
    pub fn briar(&self) {
        self.ground(12., &arr![Blocks::MOSS, Blocks::GRASS, Blocks::DIRT, Blocks::MOSS]);
        let z0: i32 = -4;
        for s in (-1..=1).step_by(2) {
            for k in (-1..=1).step_by(2) {
                self.arch((s * 6) as f64, (z0 + k * 5) as f64, s as f64 * 1., z0 as f64 + k as f64 * 1., 5., 1.1, 0.8, &arr![Blocks::ANCIENTWOOD,
                    Blocks::LOG_OAK, Blocks::MOSS]);
            }
        }
        for z in -4_i32..=4 {
            for x in -4_i32..=4 {
                self.b.set(x, 5, z + z0, Blocks::P_OAK);
                let e: bool = x.abs() == 4 || z.abs() == 4;
                let cor: bool = x.abs() == 4 && z.abs() == 4;
                for y in 6_i32..10 {
                    self.b.set(x, y, z + z0, if e {
                        if cor { Blocks::LOG_OAK } else if z == 4 && x.abs() < 2 && y < 9 { Blocks::AIR } else if y == 7 && (x == 0
                            || z == 0) { Blueprint::sh(Blocks::GLASS, if x.abs() == 4 { Blocks::S_PANEL_Z } else { Blocks::S_PANEL_X }) } else if self.h(x + y,
                            z, 814) < 0.4 { Blocks::P_OAK } else { Blocks::TIMBER }
                    } else { Blocks::AIR });
                }
            }
        }
        for y in 0..15 {
            let w: f64 = if y == 0 { 7.2 } else { 5.6 * hpcore::exact::pow(1. - y as f64 / 15., 0.85) + 0.3 };
            let lean: f64 = hpcore::exact::pow(y as f64 / 15., 2.) * 5.;
            for z in -8..=8 {
                for x in -8..=12 {
                    let d: f64 = Lair::len(x as f64 - lean, z as f64);
                    if d < w && (d > w - 1.6 || y == 0 && d > 3.) {
                        self.b.set(x, 10 + y, z + z0, if y == 2 { Blocks::WOOL_GOLD } else if self.h(x + y, z,
                            832) < 0.22 { Blocks::THATCH } else { Blocks::ROOF_BLUE });
                    } else if d < w { self.b.set(x, 10 + y, z + z0, Blocks::AIR); }
                }
            }
        }
        self.p.prop(5, 23, z0, Props::CHAIN, 3);
        self.b.set(5, 22, z0, Blocks::LANTERN);
        for x in -2..=2 {
            for z in 1..=2 { self.b.set(x, 5, z, Blocks::P_OAK); }
        }
        for y in 0..6 { self.b.set(2, y, 3, Blocks::LADDER | 3_i32 << 8); }
        self.hoard(3, 6, z0 - 3);
        self.p.prop(-3, 6, z0 - 3, Props::BOTTLES, 1);
        self.p.prop(-3, 6, z0, Props::CAULDRON, 1);
        self.b.set(3, 6, z0 + 1, Blocks::BED).set(-3, 6, z0 + 3, Blocks::SHELF);
        self.p.prop_6(0, 6, z0, Props::RUG, 3, 5);
        self.b.set(3, 6, z0 + 3, Blocks::LANTERN);
        self.p.prop(-2, 4, z0 + 5, Props::CHAIN, 3);
        self.p.prop(0, 0, 5, Props::CAULDRON, 3);
        for s in (-1..=1).step_by(2) { self.p.prop(s, 0, 5, Props::LOGPILE, 0); }
        for i in 0..30 {
            let a: f64 = i as f64 * 0.2094;
            let x: i32 = round(hpcore::exact::sin(a) * 11.5) as i32;
            let z: i32 = round(hpcore::exact::cos(a) * 11.5) as i32;
            if hpcore::exact::cos(a) > 0.93 { continue; }
            self.b.set(x, -1, z, Lair::cube(Blocks::DIRT));
            {
                let mut y: i32 = 0;
                while (y as f64) < 1. + self.h(x, z, 815) * 3. {
                    self.b.set(x, y, z, if self.h(x + y, z, 816) < 0.3 { Blocks::L_WILLOW } else { Blocks::L_ELDER });
                    y += 1;
                }
            }
            if i % 5 == 0 { self.p.prop(x, 0, z, Props::SPIKES, 0); }
        }
        for s in (-1..=1).step_by(2) {
            self.b.set(s * 3, 0, 11, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE)).set(s * 3, 1, 11, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE));
            self.p.prop(s * 3, 2, 11, Props::PUMPKIN, 3);
        }
        self.strew(26, 4., 10.5, &arr![Blocks::MUSHROOM, Blocks::GLOWCAP, Props::PUMPKIN, Blocks::FERN, Blocks::MOONBLOOM, Props::BONEPILE]);
        self.home(3, 6., 10., 0., 0., 7.);
    }
    /// She was a good ship. The captain still counts the cargo.
    pub fn wreck(&self) {
        self.ground(12., &arr![Blocks::SAND, Blocks::SAND, Blocks::SAND, Blocks::CLAY]);
        for z in -13_i32..=12 {
            if z > 1 && z < 4 { continue; }
            let t: f64 = (z + 13) as f64 / 26.;
            let wide: f64 = 4.4 * hpcore::exact::pow((min(1., t * 1.08 + 0.14) * PI).sin(), 0.55);
            let tilt: f64 = if z < 2 { 0.28 } else { -0.34 };
            let lift: i32 = if z > 8 { (z - 8) / 2 } else if z < -10 { (-10 - z) / 2 } else { 0 };
            for y in -1_i32..7 {
                for x in -8_i32..=8 {
                    let u: f64 = x as f64 - (y - 1) as f64 * tilt;
                    let v: f64 = (y - lift) as f64 + x as f64 * tilt * 0.7;
                    let w: f64 = wide * min(1., max(0., (v + 1.6) / 3.4)).sqrt();
                    if v < -1.6 || v > 4.6 || u.abs() > w { continue; }
                    let skin: bool = u.abs() > w - 1.15 || v < -0.6;
                    if skin && self.h(x * 3 + y, z, 817) < (if v > 2.4 { 0.30 } else { 0.10 }) { continue; }
                    self.b.set(x, y, z, if skin { if z % 4 == 0 { Blocks::LOG_PINE } else if v > 3.6 { Blocks::P_BIRCH } else { Blocks::P_PINE } } else if (v - 1.2).abs() < 0.5 && z < -5 { Blocks::P_OAK } else { Blocks::AIR });
                }
            }
        }
        for y in 0..13 { self.b.set(round(-y as f64 * 0.30) as i32, y, -4, Blocks::LOG_PINE); }
        for x in -4..=5 { self.b.set(x - 3, 9 + x / 3, -4, Blueprint::sh(Blocks::LOG_PINE, Blocks::S_PILLAR)); }
        for x in -4..=4 {
            for y in 5..9 {
                if self.h(x, y, 818) < 0.62 && self.b.get(x - 3, y, -4) == 0 { self.b.set(x - 3, y, -4, Blueprint::sh(Blocks::WOOL, Blocks::S_PANEL_X)); }
            }
        }
        for i in 0..8 { self.b.set(5 + i, i / 4, 6 + i / 3, Blocks::LOG_PINE); }
        let mut hy: i32 = 1;
        while hy < 5 && self.b.get(0, hy, -10) != 0 && self.b.get(0, hy, -10) & 255 != Blocks::AIR { hy += 1; }
        self.hoard(0, hy, -10);
        self.b.set(0, hy - 1, -10, Blocks::P_OAK);
        self.heap(6., -6., 2.2, 1.6, &arr![Blocks::HOARD, Blocks::SAND]);
        self.p.prop(8, 0, 1, Props::WHEEL, 3);
        self.p.prop(-8, 0, -3, Props::BELL, 3);
        self.lamp(4, 0, 3, Blocks::LANTERN);
        self.strew(26, 4., 11.5, &arr![Props::CRATE, Props::BARREL, Props::SACKS, Props::BONEPILE, Props::CHAIN, Props::GOODS]);
        let arm: Arr<i32> = arr![Blocks::CAPFLESH, Blocks::WOOL_RED, Blocks::WOOL_RED];
        self.curve(2., 0.45, &arm, &arr![Lair::at(&arr![10., -2., -7.]), Lair::at(&arr![11., 8., -8.]), Lair::at(&arr![5., 13., -7.]), Lair::at(&arr![-3., 10.,
            -6.]), Lair::at(&arr![-7., 4., -7.]), Lair::at(&arr![-5., 1., -9.])]);
        self.curve(1.8, 0.4, &arm, &arr![Lair::at(&arr![-10., -2., 8.]), Lair::at(&arr![-12., 8., 8.]), Lair::at(&arr![-6., 13., 8.]), Lair::at(&arr![2., 9.,
            8.]), Lair::at(&arr![5., 4., 9.])]);
        self.curve(1.7, 0.35, &arm, &arr![Lair::at(&arr![11., -2., 9.]), Lair::at(&arr![14., 7., 8.]), Lair::at(&arr![12., 14., 5.]), Lair::at(&arr![8., 17.,
            4.]), Lair::at(&arr![7., 14., 3.])]);
        self.curve(1.4, 0.3, &arm, &arr![Lair::at(&arr![-11., -2., -4.]), Lair::at(&arr![-14., 5., -3.]), Lair::at(&arr![-13., 11., -5.]), Lair::at(&arr![-10.,
            13., -6.]), Lair::at(&arr![-10., 10.5, -6.])]);
        self.home(3, 6., 11., 0., 0., 3.);
    }
    /// The wind lives in the walls and only comes out to hunt.
    pub fn rime(&self) {
        self.ground(12.5, &arr![Blocks::SNOW, Blocks::SNOW, Blocks::ICE, Blocks::SNOW]);
        self.cave(8.5, 8., 8., 0.26, 3., 6., &arr![Blocks::ICE, Blocks::ICE, Blocks::CRYSTAL_CYAN]);
        for i in 0..11 {
            let a: f64 = i as f64 * 0.571 + 0.29;
            let d: f64 = 9. + self.r.next() * 3.;
            if hpcore::exact::cos(a) > 0.8 { continue; }
            self.needle(hpcore::exact::sin(a) * d, hpcore::exact::cos(a) * d, 1.2 + self.r.next() * 1.4, 7 + self.r.set_next(13), hpcore::exact::sin(a) * 4.,
                hpcore::exact::cos(a) * 4., &arr![Blocks::ICE, Blocks::ICE, Blocks::CRYSTAL_CYAN]);
        }
        for z in -6..=6 {
            for x in -7..=7 {
                for y in 2..8 {
                    if self.b.get(x, y, z) & 255 == Blocks::AIR && self.b.get(x, y + 1, z) & 255 == Blocks::ICE && self.h(x, z, 819) < 0.3 { self.b.set(x, y,
                        z, Blocks::STALAC); }
                }
            }
        }
        self.hoard(0, 0, -5);
        self.lamp(3, 0, -4, Blocks::CRYSTAL_CYAN | Blocks::PLACED);
        self.lamp(-4, 0, -3, Blocks::CRYSTAL_CYAN | Blocks::PLACED);
        for z in -4..=-2 {
            for x in -2..=2 { self.b.set(x, -1, z, Blocks::WOOL); }
        }
        self.strew(12, 3., 12., &arr![Props::BONEPILE, Blocks::SNOW, Blocks::ICE]);
        let ice: Arr<i32> = arr![Blocks::ICE, Blocks::ICE, Blocks::CRYSTAL_CYAN];
        for s in (-1..=1).step_by(2) {
            self.curve(2.8, 0.4, &ice, &arr![Lair::at(&arr![(s * 5) as f64, 6., 1.]), Lair::at(&arr![s as f64 * 6.6, 11., 1.4]), Lair::at(&arr![(s * 8) as f64,
                17., 2.])]);
            self.ball(s as f64 * 3.4, 6.6, 7.4, 1.2, 0.9, 1.4, &arr![Blocks::AIR]);
            self.b.set(s * 3, 7, 6, Blocks::LUMINITE | Blocks::PLACED).set(s * 4, 7, 6, Blocks::LUMINITE | Blocks::PLACED);
            self.curve(0.8, 0.2, &arr![Blocks::ICE], &arr![Lair::at(&arr![s as f64 * 1.9, 6.4, 7.6]), Lair::at(&arr![s as f64 * 1.9, 3.4, 8.2])]);
            for k in -1..=1 {
                self.curve(0.4, 0.25, &arr![Blocks::CRYSTAL_CYAN], &arr![Lair::at(&arr![(s * 5) as f64, 4.6 + k as f64, 7.]), Lair::at(&arr![(s * 10) as f64,
                    5. + k as f64 * 1.8, 8.6])]);
            }
        }
        self.ball(0., 6.4, 8.4, 1.5, 1., 1.4, &arr![Blocks::CRYSTAL_PINK]);
        self.home(3, 8., 12., 0., 0., -2.);
    }
    /// When the moon stands in the ring, there are two of them. One is being eaten.
    pub fn moonring(&self) {
        self.ground(13., &arr![Blocks::GRASS, Blocks::MOSS, Blocks::GRASS, Blocks::GRASS]);
        self.pool(0., 2.5, 5.2, 4.4, 2, Blocks::MARBLE);
        for i in 0..90 {
            let a: f64 = i as f64 * 6.2832 / 90.;
            let R: f64 = 7.2;
            {
                let mut w: f64 = -0.6;
                while w <= 0.6 {
                    let x: i32 = round(hpcore::exact::sin(a) * (R + w)) as i32;
                    let y: i32 = round(6.6 + hpcore::exact::cos(a) * (R + w)) as i32;
                    if y >= -1 {
                        for z in -5..=-4 {
                            self.b.set(x, y, z, if i % 15 == 0 && w > -0.5 { Blocks::LUMINITE | Blocks::PLACED } else if self.h(x, y,
                                820) < 0.14 { Blocks::RUNESTONE } else { Blocks::MARBLE });
                        }
                    }
                    w += 0.6;
                }
            }
        }
        for x in -5_i32..=5 {
            for z in -7_i32..=-3 {
                if x.abs() + (z + 5).abs() < 7 {
                    self.b.set(x, -1, z, Blocks::MARBLE);
                    if self.b.get(x, 0, z) == 0 { self.b.set(x, 0, z, Blueprint::sh(Blocks::MARBLE, Blocks::S_SLAB)); }
                }
            }
        }
        for i in 0..9 {
            let a: f64 = i as f64 * 0.698;
            let x: i32 = round(hpcore::exact::sin(a) * 11.5) as i32;
            let z: i32 = round(hpcore::exact::cos(a) * 11.5) as i32;
            if hpcore::exact::cos(a) > 0.9 { continue; }
            let t: i32 = 2 + self.r.set_next(3);
            self.b.set(x, -1, z, Blocks::MARBLE);
            for y in 0..t {
                self.b.set(x, y, z, Blueprint::sh(Blocks::MARBLE, if y == 0 { Blocks::S_CUBE } else { Blocks::S_PILLAR }));
            }
            self.b.set(x, t, z, if i % 2 == 0 { Blocks::LANTERN } else { Blueprint::sh(Blocks::MARBLE, Blocks::S_SLAB) });
        }
        self.p.tree(-9, -8, Blocks::LOG_CHERRY, Blocks::L_CHERRY, 6);
        self.p.tree(9, -8, Blocks::LOG_CHERRY, Blocks::L_CHERRY, 7);
        self.hoard(0, 1, -5);
        self.b.set(0, 0, -5, Blocks::MARBLE);
        self.strew(60, 5., 12.5, &arr![Blocks::MOONBLOOM, Blocks::MOONBLOOM, Blocks::GLOWCAP, Blocks::FL_WHITE, Blocks::FL_BLUE, Blocks::FERN]);
        for i in -30_i32..=30 {
            let q: f64 = i as f64 / 30. * 1.9;
            let w: f64 = 1.7 * (1. - i.abs() as f64 / 31.);
            {
                let mut u: f64 = 0.;
                while u <= w {
                    let x: i32 = round(hpcore::exact::sin(q) * (5.2 - u)) as i32;
                    let y: i32 = round(19. - hpcore::exact::cos(q) * (5.2 - u)) as i32;
                    for z in -5..=-4 { self.b.set(x, y, z, if u < 0.6 { Blocks::LUMINITE | Blocks::PLACED } else { Blocks::MARBLE }); }
                    u += 0.5;
                }
            }
        }
        self.home(4, 7., 11., 0., 0.6, -3.);
    }
    /// Rows and rows, all neat. There is always one place too many.
    pub fn acre(&self) {
        self.ground(13., &arr![Blocks::GRASS, Blocks::GRASS, Blocks::DIRT, Blocks::GRASS]);
        for i in -12_i32..=12 {
            for s in 0_i32..4 {
                let x: i32 = if s < 2 { i } else if s == 2 { -12 } else { 12 };
                let z: i32 = if s == 0 { -12 } else if s == 1 { 12 } else { i };
                if s == 1 && i.abs() < 3 { continue; }
                self.b.set(x, -1, z, Blocks::BR_SLATE);
                let post: bool = i % 4 == 0;
                self.b.set(x, 0, z, if post { Blocks::BR_SLATE } else { Blueprint::sh(Blocks::BR_SLATE, Blocks::S_SLAB) });
                if post {
                    self.b.set(x, 1, z, Blocks::BR_SLATE).set(x, 2, z, Blueprint::sh(Blocks::BR_SLATE, Blocks::S_SLAB));
                } else { self.p.prop(x, 1, z, Props::BARS, if s < 2 { 3 } else { 1 }); }
            }
        }
        for s in (-1..=1).step_by(2) {
            for y in 0..5 { self.b.set(s * 3, y, 12, Blocks::BR_SLATE); }
            self.b.set(s * 3, 5, 12, Blocks::LANTERN);
        }
        for z in 0_i32..4 {
            for x in 0_i32..6 {
                let X: i32 = x * 4 - 10;
                let Z: i32 = z * 5 - 7;
                if X.abs() < 3 || z == 0 && X.abs() < 7 || self.h(X, Z, 821) < 0.08 { continue; }
                let id: i32 = if self.h(X, Z, 822) < 0.4 { Blocks::MARBLE } else if self.h(X, Z, 823) < 0.5 { Blocks::BR_MOSSY } else { Blocks::BR_STONE };
                self.b.set(X, 0, Z, id);
                self.b.set(X, 1, Z, Blueprint::sh(id, if self.h(X, Z, 824) < 0.5 { Blocks::S_SLAB } else { Blocks::S_PANEL_X }));
                let open: bool = self.h(X, Z, 825) < 0.22;
                for k in 1..=2 {
                    if open {
                        self.b.set(X, -1, Z + k, Blocks::AIR).set(X, -2, Z + k, Lair::cube(Blocks::DIRT));
                        self.b.set(X + 1, 0, Z + k, Blueprint::sh(Blocks::DIRT, Blocks::S_SLAB));
                    } else { self.b.set(X, 0, Z + k, Blueprint::sh(Blocks::DIRT, Blocks::S_SLAB)); }
                }
                if !open {
                    self.b.set(X + 1, 0, Z, if self.h(X, Z, 826) < 0.5 { Blocks::FL_WHITE } else { Blocks::MOONBLOOM });
                }
                if open { self.b.set(X, -1, Z + 1, Blocks::AIR); }
            }
        }
        for z in -11_i32..=-6 {
            for x in -4_i32..=4 {
                let e: bool = x.abs() == 4 || z == -11 || z == -6;
                self.b.set(x, -1, z, Blocks::BR_SLATE);
                for y in 0_i32..5 {
                    self.b.set(x, y, z, if !e || z == -6 && x.abs() < 2 && y < 4 { Blocks::AIR } else { Blocks::BR_SLATE });
                }
            }
        }
        Blueprint::gable(&self.b, -4, 4, -11, -7, 5, Blocks::ROOF_BLUE, Blocks::BR_SLATE);
        self.hoard(2, 0, -10);
        self.p.prop(-2, 0, -10, Props::COFFIN, 3);
        self.p.prop(0, 0, -10, Props::CANDLES, 3);
        self.p.prop(-3, 0, -8, Props::BELL, 3);
        for y in 0..6 { self.b.set(9, y, 9, Blocks::LOG_OAK); }
        self.b.set(8, 4, 9, Blocks::LOG_OAK).set(7, 5, 9, Blocks::LOG_OAK).set(10, 5, 9, Blocks::LOG_OAK).set(9, 5, 8, Blocks::LOG_OAK).set(9, 6, 7,
            Blocks::LOG_OAK);
        self.p.prop_6(-3, 0, 10, Props::SIGN, 3, 6);
        self.strew(26, 3., 11.5, &arr![Blocks::TALLGRASS, Blocks::TALLGRASS, Blocks::HEATHER, Blocks::FERN, Blocks::MOONBLOOM]);
        self.curve(0.75, 0.6, &arr![Blocks::LOG_OAK], &arr![Lair::at(&arr![10., -1., -8.]), Lair::at(&arr![8., 11., -9.]), Lair::at(&arr![5., 24., -10.])]);
        for i in 0..=40 {
            let t: f64 = i as f64 / 40.;
            let X: f64 = 5. - t * 15.;
            let Y: f64 = 24. + hpcore::exact::sin(t * 2.4) * 2.6 - t * t * 8.;
            let w: f64 = 2.6 * (1. - t) + 0.4;
            {
                let mut u: f64 = 0.;
                while u < w {
                    self.b.set(round(X) as i32, round(Y - u) as i32, -10, if u + 0.6 > w { Blocks::MARBLE } else { Blocks::M_IRON });
                    u += 0.5;
                }
            }
        }
        self.curve(1.3, 0.5, &arr![Blocks::LOG_OAK], &arr![Lair::at(&arr![-9., -1., 8.]), Lair::at(&arr![-8.4, 6., 8.]), Lair::at(&arr![-9.4, 11., 7.5])]);
        for i in 0..6 {
            let q: f64 = i as f64 * 1.05;
            self.curve(0.6, 0.25, &arr![Blocks::LOG_OAK], &arr![Lair::at(&arr![-8.8, 7. + i as f64 * 0.7, 8.]), Lair::at(&arr![-8.8
                + hpcore::exact::sin(q) * 3., 10. + i as f64 * 0.6, 8. + hpcore::exact::cos(q) * 3.]), Lair::at(&arr![-8.8 + hpcore::exact::sin(q + 0.5) * 5.,
                (11 + i % 3) as f64, 8. + hpcore::exact::cos(q + 0.5) * 4.])]);
        }
        self.home(3, 4., 10., 0., 0., -3.);
    }
    /// Everything in here belonged to somebody else, and most of it still does.
    pub fn rags(&self) {
        self.ground(11.5, &arr![Blocks::DIRT, Blocks::PATH, Blocks::DIRT, Blocks::COBBLE]);
        let dye: Arr<i32> = arr![Blocks::WOOL_RED, Blocks::WOOL_BLUE, Blocks::WOOL_GOLD, Blocks::WOOL];
        self.heap(-7., -5., 4.2, 4., &arr![Blocks::P_OAK, Blocks::COBBLE, Blocks::TIMBER, Blocks::DIRT]);
        self.heap(7., -6., 4.6, 5., &arr![Blocks::COBBLE, Blocks::DIRT, Blocks::P_PINE, Blocks::BR_CLAY]);
        self.heap(0., -10., 4., 5., &arr![Blocks::DIRT, Blocks::TIMBER, Blocks::COBBLE]);
        self.heap(-9., 4., 2.6, 2.6, &arr![Blocks::DIRT, Blocks::P_OAK]);
        self.heap(9., 4., 2.4, 2.2, &arr![Blocks::DIRT, Blocks::COBBLE]);
        let hide: Arr<i32> = arr![Blocks::P_PINE, Blocks::LOG_PINE, Blocks::P_PINE];
        self.ball(0., 1.4, -8., 4.2, 3.4, 6.4, &hide);
        self.curve(4., 4.3, &hide, &arr![Lair::at(&arr![0., 1., -12.]), Lair::at(&arr![0., 8., -12.4]), Lair::at(&arr![0., 14., -12.])]);
        self.ball(0., 9., -12., 2.8, 8., 2.8, &arr![Blocks::AIR]);
        for i in 0..40 {
            let q: f64 = i as f64 * 0.157;
            {
                let mut w: f64 = 4.;
                while w < 5.4 {
                    self.b.set(round(hpcore::exact::sin(q) * w) as i32, 15, round(-12. + hpcore::exact::cos(q) * w) as i32, Blocks::WOOL_GOLD);
                    w += 0.6;
                }
            }
        }
        for y in 0..8 {
            let w: f64 = 5. - y as f64 * 0.62;
            for z in -6..=6 {
                for x in -6..=6 {
                    let d: f64 = Lair::len(x as f64 + y as f64 * 0.25, z as f64);
                    if d < w && d > w - 1.5 { self.b.set(x, 16 + y, -12 + z, Blocks::THATCH); }
                }
            }
        }
        for y in (5..14).step_by(2) { self.b.set(-1, y, -8, Blocks::WOOL).set(1, y, -8, Blocks::WOOL).set(0, y + 1, -8, Blocks::WOOL); }
        self.b.set(-3, 11, -9, Blocks::LANTERN).set(3, 11, -9, Blocks::LANTERN);
        for x in -1..=1 {
            for y in 0..3 {
                for z in -8..=-2 { self.b.set(x, y, z, Blocks::AIR); }
            }
        }
        for x in -4..=4 {
            for z in -13..=-2 {
                if self.b.get(x, 0, z) & 255 == Blocks::P_PINE || self.b.get(x, 0, z) & 255 == Blocks::LOG_PINE { self.b.set(x, -1, z,
                    Lair::cube(Blocks::DIRT)); }
            }
        }
        for s in (-1..=1).step_by(2) {
            for z in (-6..=2).step_by(4) {
                for y in 0..6 { self.b.set(s * 4, y, z, Blocks::LOG_OAK); }
            }
        }
        for z in -7..=3 {
            for x in -5..=5 {
                let sag: f64 = 6.2 - hpcore::exact::cos(x as f64 * 0.55) * 0.9 + (if z % 4 == 2 || z % 4 == -2 { 0. } else { -0.3 });
                if self.h(x, z, 827) > 0.07 {
                    self.b.set(x, sag as i32, z, if sag % 1. < 0.5 { Blueprint::sh(dye[floor_mod(x / 2 + z / 3, 4)],
                        Blocks::S_SLAB) } else { dye[floor_mod(x / 2 + z / 3, 4)] });
                }
            }
        }
        self.hoard(0, 0, -5);
        self.p.prop(1, 0, -5, Props::GOODS, 3);
        self.p.prop(-1, 0, -5, Props::THRONE, 3);
        self.p.prop_6(-2, 0, -2, Props::RUG, 3, 1);
        self.p.prop_6(2, 0, -2, Props::RUG, 3, 9);
        self.lamp(3, 0, -6, Blocks::LANTERN);
        self.lamp(-3, 0, 2, Blocks::LANTERN);
        self.p.prop(0, 0, 6, Props::SPIKES, 3);
        self.strew(34, 3., 11., &arr![Props::CRATE, Props::BARREL, Props::SACKS, Props::GOODS, Props::VASES, Props::CHAIR, Props::BONEPILE, Props::BOTTLES,
            Props::WHEEL]);
        self.home(6, 3., 9., 0., 0., -2.);
    }
    /// One candle for every prayer. Somebody answered all of them at once.
    pub fn chapel(&self) {
        self.ground(12., &arr![Blocks::GRASS, Blocks::PATH, Blocks::GRASS, Blocks::MOSS]);
        for z in -11_i32..=5 {
            for x in -6_i32..=6 {
                let e: bool = x.abs() == 6 || z == -11 || z == 5;
                self.b.set(x, -1, z, if x.abs() < 2 { Blocks::COMB } else { Blocks::BR_CLAY });
                let rib: bool = x.abs() == 6 && z % 4 == 0 || (z == -11 || z == 5) && x.abs() % 4 == 2;
                let t: i32 = (9. - max(0., self.n(x as f64, 1., z as f64, 0.2) * 7. + z as f64 * 0.25)) as i32;
                for y in 0_i32..9 {
                    if !e {
                        self.b.set(x, y, z, Blocks::AIR);
                        continue;
                    }
                    let gate: bool = z == 5 && x.abs() < 3 && y < 6;
                    let win: bool = !rib && y > 2 && y < 7;
                    if gate {
                        self.b.set(x, y, z, Blocks::AIR);
                        continue;
                    }
                    if y > t { continue; }
                    self.b.set(x, y, z, if rib { Blocks::MARBLE } else if win { Blueprint::sh(Blocks::GLASS,
                        if x.abs() == 6 { Blocks::S_PANEL_Z } else { Blocks::S_PANEL_X }) } else if self.h(x + y, z,
                        828) < 0.25 { Blocks::COMB | Blocks::PLACED } else { Blocks::PLASTER });
                }
            }
        }
        for z in -12_i32..=-2 {
            for x in -7_i32..=7 {
                let y: i32 = 9 + (7 - x.abs()) / 2;
                self.b.set(x, y, z, if x == 0 { Blueprint::sh(Blocks::ROOF_RED, Blocks::S_CUBE) } else if x.abs() % 2 == 1 { Blueprint::sh(Blocks::ROOF_RED,
                    Blocks::S_SLAB) } else { Blocks::ROOF_RED });
                if z == -11 {
                    for k in 9..y { self.b.set(x, k, z, Blocks::PLASTER); }
                }
            }
        }
        for x in -5_i32..=5 {
            if x.abs() > 1 {
                for z in (-6..=2).step_by(2) {
                    if self.h(x, z, 829) < 0.8 { self.b.set(x, 0, z, Blueprint::sh(Blocks::P_OAK, Blocks::S_STAIR + 3)); }
                }
            }
        }
        self.p.prop(0, 0, -9, Home::id(&s!("Saint Reliquary")), 3);
        self.hoard(2, 0, -10);
        for i in 0_i32..46 {
            let x: i32 = self.r.set_next(11) - 5;
            let z: i32 = self.r.set_next(15) - 10;
            if self.b.get(x, 0, z) & 255 != Blocks::AIR || x.abs() < 2 && z > -8 { continue; }
            self.p.prop(x, 0, z, Props::CANDLES, self.r.set_next(4));
        }
        for s in (-1..=1).step_by(2) {
            self.heap((s * 5) as f64, -9.5, 1.8, 2.4, &arr![Blocks::COMB]);
            self.p.prop(s * 4, 0, 8, Props::LAMPPOST, 3);
            self.p.prop(s * 3, 0, 7, Props::CANDLES, 3);
        }
        self.p.prop_6(0, 0, -3, Props::RUG, 3, 1);
        self.strew(16, 7.5, 12., &arr![Props::CANDLES, Blocks::TALLGRASS, Blocks::FL_WHITE, Blocks::FERN]);
        let wax: Arr<Arr<f64>> = arr![arr![-10., -8., 15.], arr![10., -9., 19.], arr![0., -14.5, 24.], arr![-9.5, -2., 9.], arr![9.5, 0., 7.]];
        for q in wax.slice() {
            let w: f64 = if q[2] > 12. { 2.3 } else { 1.6 };
            self.curve(w, w * 0.92, &arr![Blocks::COMB, Blocks::PLASTER, Blocks::COMB], &arr![Lair::at(&arr![q[0], -1., q[1]]), Lair::at(&arr![q[0],
                q[2] * 0.5, q[1]]), Lair::at(&arr![q[0], q[2], q[1]])]);
            for i in 0..7 {
                let a: f64 = i as f64 * 0.9;
                self.curve(0.7, 0.35, &arr![Blocks::PLASTER], &arr![Lair::at(&arr![q[0] + hpcore::exact::sin(a) * w, q[2], q[1] + hpcore::exact::cos(a) * w]),
                    Lair::at(&arr![q[0] + hpcore::exact::sin(a) * (w + 0.5), q[2] * (0.55 + 0.3 * self.r.next()), q[1] + hpcore::exact::cos(a) * (w + 0.5)])]);
            }
            let X: i32 = round(q[0]) as i32;
            let Y: i32 = q[2] as i32 + 2;
            let Z: i32 = round(q[1]) as i32;
            self.b.set(X, Y, Z, Blocks::LOG_OAK);
            self.ball(X as f64, (Y + 2) as f64, Z as f64, 1.2, 1.7, 1.2, &arr![Blocks::LAMP]);
            self.b.set(X, Y + 4, Z, Blocks::LAMP);
        }
        self.home(3, 7.5, 11., 0., 0., -6.);
    }
}

