#[allow(unused_imports)]
use crate::prelude::*;

/// The village of the lizard folk, deep under gentle land. A stone arch and a long stair lead down to a balcony high in the wall of a
/// great cavern; from there a road winds along the wall to the homes, the market, the workshops and the spring that everything is built
/// around. y = 0 is the first free layer of the lowest floor, and the way in comes from +z.
#[derive(Default)]
#[repr(C)]
pub struct Deepwell {
    // Half the width of the cavern.
    // The ledge of the homes, the upper homes and the balcony.
    // From the lowest floor to the grass, at least.
    /// How far the way in may reach.
    pub p: Fin<Ref<Place>>,
    pub b: Fin<Ref<Blueprint>>,
    pub r: Fin<Ref<noise::Rng>>,
    pub N: Fin<Ref<Noise>>,
    pub ox: Fin<i32>,
    pub oz: Fin<i32>,
    pub stands: Fin<Map<Job, Arr<i32>>>,
}
impl rt::Obj for Deepwell {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 183, name: "hp.Deepwell", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.b, to);
        rt::cycles::see(&self.r, to);
        rt::cycles::see(&self.N, to);
        rt::cycles::see(&self.stands, to);
    }
}
/// What all of `Deepwell` share.
#[derive(Default)]
pub struct DeepwellStatics {
    // ------------------------------------------------------------ the brush
    pub ROCK: Fin<Arr<i32>>,
    pub WALL: Fin<Arr<i32>>,
}
static DEEPWELL_STATICS: rt::shared::Statics<DeepwellStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Deepwell {
    pub const CELL: i32 = 1150;
    pub const R: i32 = 30;
    pub const LEDGE: i32 = 4;
    pub const HIGH: i32 = 11;
    pub const DOOR_Y: i32 = 13;
    pub const DEEP: i32 = 37;
    pub const FAR: i32 = 92;
    pub const CREAM: i32 = Blocks::MARBLE;
    pub const CX: f64 = 0.;
    pub const CZ: f64 = -14.;
    pub const CR: f64 = 7.4;
    #[inline]
    pub fn st() -> &'static DeepwellStatics { DEEPWELL_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static DeepwellStatics) {
        Fin::init(&st.ROCK, arr![Blocks::SLATE, Blocks::SLATE, Blocks::STONE, Blocks::SLATE]);
        Fin::init(&st.WALL, arr![Blocks::BR_SLATE, Blocks::BR_SLATE, Blocks::SLATE, Blocks::BR_SLATE, Blocks::BR_SLATE]);
    }
    pub fn new(p: &Ref<Place>) -> Ref<Deepwell> {
        let it = Ref::<Deepwell>::alloc(); it.construct(p); it
    }
    pub fn construct(&self, p: &Ref<Place>) {
        Fin::init(&self.stands, Map::sorted());
        Fin::init(&self.p, p.clone());
        Fin::init(&self.b, p.b.clone());
        Fin::init(&self.r, p.r.clone());
        Fin::init(&self.N, p.g.N.clone());
        Fin::init(&self.ox, p.site.x.get());
        Fin::init(&self.oz, p.site.z.get());
    }
    // ------------------------------------------------------------ where
    pub fn find(g: &Ref<Gen>, gx: i32, gz: i32) -> Ref<place::Site> {
        let r: Ref<noise::Rng> = noise::Rng::new((g.N.hash(gx, gz, 860) * 4e9) as i64 as i32);
        let c: Ref<gen_::Col> = gen_::Col::new();
        let mut best: Ref<place::Site> = Ref::NULL;
        let mut bs: f64 = 1e9;
        for i in 0..26 {
            let x: i32 = ((gx as f64 + 0.1 + 0.8 * r.next()) * Deepwell::CELL as f64) as i32;
            let z: i32 = ((gz as f64 + 0.1 + 0.8 * r.next()) * Deepwell::CELL as f64) as i32;
            let h: f64 = g.column(x as f64 + 0.5, z as f64 + 0.5, &c).h.get();
            if h < (Blocks::SEA + 5) as f64 || h > (Blocks::SEA + 150) as f64 || c.mm.get() > 0.35 || c.edge.get() < (Deepwell::R + 14) as f64 || x * x
                + z * z < 200 * 200 { continue; }
            let bio: i32 = c.bio.get();
            if g.near_site(x as f64, z as f64, (Deepwell::R + 46) as f64) || !g.standing(x as f64, z as f64, (Deepwell::R + 60) as f64).is_empty()
                || !g.summits_near(x as f64, z as f64, 90.).is_empty() || !g.deep_near(x as f64, z as f64, (Deepwell::R + 74) as f64).is_empty() { continue; }
            let mut near: bool = false;
            for q in g.chasms_near(x as f64, z as f64, (Deepwell::R + 120) as f64).iter() { near |= hypot(q[0] - x as f64, q[1] - z as f64) < q[2]
                + Deepwell::R as f64 + 34.; }
            if near { continue; }
            let mut lo: f64 = h;
            let mut hi: f64 = h;
            for k in 0..16 {
                {
                    let mut q: f64 = 0.5;
                    while q <= 1.05 {
                        let v: f64 = g.column(x as f64 + hpcore::exact::cos(k as f64 * 0.3927) * Deepwell::R as f64 * q, z as f64
                            + hpcore::exact::sin(k as f64 * 0.3927) * Deepwell::R as f64 * q, &c).h.get();
                        lo = min(lo, v);
                        hi = max(hi, v);
                        q += 0.5;
                    }
                }
            }
            if lo < (Blocks::SEA + 3) as f64 || hi - lo > 26. { continue; }
            // the arch stands where the land is driest and flattest
            for t in 0..4 {
                let d: Arr<i32> = Deepwell::way(t);
                let mut low: f64 = 1e9;
                let mut high: f64 = -1e9;
                let mut wet: bool = false;
                for k in (Deepwell::R + 14..=74).step_by(6) {
                    for s in (-5..=5).step_by(5) {
                        let v: f64 = g.column((x + d[0] * k + d[1] * s) as f64, (z + d[1] * k + d[0] * s) as f64, &c).h.get();
                        low = min(low, v);
                        high = max(high, v);
                        wet |= v < Blocks::SEA as f64 + 2.5 || c.edge.get() < 8.;
                    }
                }
                if wet || high - low > 16. { continue; }
                let e: Arr<i32> = arr![x + d[0] * 58, z + d[1] * 58];
                if !g.doors_near(e[0] as f64, e[1] as f64, 40.).is_empty() || !g.standing(e[0] as f64, e[1] as f64, 44.).is_empty() { continue; }
                let score: f64 = (hi - lo) * 0.06 + (high - low) * 0.16 + i as f64 * 0.05 + r.next() * 0.3;
                if score >= bs || Deepwell::built(g, x, z, Deepwell::R + 6) || Deepwell::built(g, e[0], e[1], 22) { continue; }
                bs = score;
                let s: Ref<place::Site> = { best = place::Site::new(); best.clone() };
                s.x.set(x);
                s.z.set(z);
                s.type_.set(place::Type::DEEPWELL);
                s.bio.set(bio);
                s.y.set(min(lo, h).floor() as i32 - Deepwell::DEEP);
                s.turns.set(t);
                s.key.set(Chunk::key(x, z));
            }
        }
        if best.is_null() { return Ref::NULL; }
        let s: Ref<place::Site> = best.clone();
        s.seed.set((r.next() * 4e9) as i64 as i32);
        let q: Ref<noise::Rng> = noise::Rng::new(s.seed.get());
        s.state.set(g.S.planet.state(s.x.get() as f64, s.z.get() as f64, &Arr::NULL));
        s.name.set(s.type_.get().names[q.set_next(s.type_.get().names.len())].clone().replace(&s!("%"),
            &Town::st().FIRST[q.set_next(Town::st().FIRST.len())].clone()));
        s
    }
    /// Where +z looks after so many turns.
    pub fn way(turns: i32) -> Arr<i32> {
        let mut x: i32 = 0;
        let mut z: i32 = 1;
        for i in 0..turns {
            let n: i32 = -z;
            z = x;
            x = n;
        }
        arr![x, z]
    }
    /// Somebody built here before the lizard folk came.
    pub fn built(g: &Ref<Gen>, x: i32, z: i32, far: i32) -> bool {
        for l in List::of([g.S.old.get(), g.S.older.get()]).iter() {
            if !l.is_empty() {
                for i in x - far >> 5..=x + far >> 5 {
                    for k in z - far >> 5..=z + far >> 5 {
                        if l.contains(&Chunk::key(i, k)) { return true; }
                    }
                }
            }
        }
        false
    }
    pub fn cube(id: i32) -> i32 { if id > 0 && id < 30 { id | Blocks::PLACED } else { id } }
    pub fn n(&self, x: f64, y: f64, z: f64, f: f64) -> f64 { self.N.n3((x + self.ox.get() as f64) * f, y * f + 7., (z + self.oz.get() as f64) * f) }
    pub fn h(&self, x: i32, z: i32, s: i32) -> f64 { self.N.hash(self.ox.get() + x, self.oz.get() + z, s) }
    pub fn of(&self, x: i32, y: i32, z: i32, mix: &Arr<i32>) -> i32 {
        Deepwell::cube(mix[min((mix.len() - 1) as f64, max(0., (self.n(x as f64, y as f64, z as f64, 0.23) * 0.8 + 0.5 + (self.N.hash(self.ox.get() + x
            + y * 31, self.oz.get() + z - y * 17, 861) - 0.5) * 0.12) * mix.len() as f64)) as i32])
    }
    pub fn len(x: f64, z: f64) -> f64 { hypot(x, z) }
    pub fn air(&self, x: i32, y: i32, z: i32) -> bool {
        let v: i32 = self.b.get(x, y, z);
        v == 0 && self.b.has(x, y, z) || v & 255 == Blocks::AIR && self.b.has(x, y, z)
    }
    pub fn firm(&self, x: i32, y: i32, z: i32) -> bool {
        let v: i32 = self.b.get(x, y, z) & 255;
        v != Blocks::AIR && v != Blocks::WATER && Blocks::st().FOP[self.b.get(x, y, z) & 0xffff]
    }
    pub fn prop(&self, x: i32, y: i32, z: i32, id: i32, side: i32) { self.p.prop(x, y, z, id, side); }
    /// A piece of the lizard folk's own furniture; until it has a model, something of the game's stands in for it.
    pub fn own(&self, x: i32, y: i32, z: i32, d: Den, side: i32) {
        if d.ready() { self.b.set(x, y, z, d.voxel(side)); } else if d.instead.get() > 0 {
            if Props::is(d.instead.get()) { self.prop(x, y, z, d.instead.get(), side); } else { self.b.set(x, y, z, Deepwell::cube(d.instead.get())); }
        }
    }
    // ------------------------------------------------------------ the cavern
    /// Where a point lies between the middle (0) and the wall (1).
    pub fn out(&self, x: f64, z: f64) -> f64 { Deepwell::len(x, z) / (Deepwell::R as f64 + self.n(x, 40., z, 0.07) * 3.4) }
    pub fn ceiling(d: f64) -> f64 { 12.5 + 13. * max(0., 1. - hpcore::exact::pow(d, 2.5)).sqrt() }
    /// The road from the balcony along the east wall down to the ledge: its height at a place, or -99. a: 90 at the balcony, 0 at its end.
    pub fn road(x: f64, z: f64) -> f64 {
        let q: f64 = Deepwell::len(x, z);
        let a: f64 = (z.atan2(x) * 57.29577951308232);
        if q < 22. || q > 27.4 || a < 0. || a > 82. { return -99.; }
        Deepwell::LEDGE as f64 + (Deepwell::DOOR_Y - Deepwell::LEDGE) as f64 * min(1., max(0., (a - 4.) / 72.))
    }
    /// Floor of the cavern: the free layer above it.
    pub fn floor(&self, x: i32, z: i32) -> i32 {
        let q: f64 = Deepwell::len(x as f64, z as f64);
        let a: f64 = ((z as f64).atan2(x as f64) * 57.29577951308232);
        if z > 22 && x.abs() < 6 || q > 21.5 && a > 80. && a < 100. { return Deepwell::DOOR_Y; }
        let w: f64 = Deepwell::road(x as f64, z as f64);
        if w > -50. { return (w + 0.001).floor() as i32; }
        if a > 100. && a < 128. && q > 21. { return if q > 24. { Deepwell::HIGH - 2 } else { 0 }; }
        if a < 0. && a > -52. && q > 19. || a.abs() > 128. && q > 19. { return Deepwell::LEDGE; }
        if a <= -52. && a >= -128. && (z as f64) < -21.5 { return 3; }
        0
    }
    pub fn hollow(&self) {
        let e: i32 = Deepwell::R + 7;
        for z in -e..=e {
            for x in -e..=e {
                let d: f64 = self.out(x as f64 + 0., z as f64);
                if d > 1.22 { continue; }
                let f: i32 = self.floor(x, z);
                let top: f64 = Deepwell::ceiling(min(1., d)) + self.n(x as f64, 60., z as f64, 0.16) * 3.;
                let in_: bool = d < 1.;
                for y in -5..=31 {
                    let m: f64 = self.n(x as f64, y as f64, z as f64, 0.14) * 0.07;
                    let open: bool = in_ && d + m < 1. && y >= f && (y as f64) < top;
                    if open { self.b.set(x, y, z, Blocks::AIR); } else if d < 1.12 || y < 29 {
                        let shell: bool = d + m < 1.13 && (y as f64) < top + 3.5;
                        if shell {
                            self.b.set(x, y, z, if y < f && in_ { self.ground(x, y, z, f) } else { self.of(x, y, z, &Deepwell::st().ROCK) });
                        }
                    }
                }
            }
        }
        // half steps, so that the road is easy on tired feet
        for z in 0..=28 {
            for x in 0..=28 {
                let w: f64 = Deepwell::road(x as f64, z as f64);
                if w < 0. { continue; }
                let f: i32 = (w + 0.001).floor() as i32;
                if !self.air(x, f, z) { continue; }
                self.b.set(x, f - 1, z, Deepwell::cube(if Deepwell::edge(x as f64, z as f64) { Deepwell::CREAM } else { Blocks::COBBLE }));
                if w - f as f64 >= 0.5 {
                    self.b.set(x, f, z, Blueprint::sh(if Deepwell::edge(x as f64, z as f64) { Blocks::BR_SAND } else { Blocks::BR_SLATE }, Blocks::S_SLAB));
                }
            }
        }
        for z in -e..=e {
            for x in -e..=e {
                // parapets where a floor ends high above another
                let f: i32 = self.floor(x, z);
                if f < 3 || !self.air(x, f, z) && Deepwell::road(x as f64, z as f64) < 0. { continue; }
                let mut brink: bool = false;
                for k in 0..4 {
                    let X: i32 = x + (if k == 0 { 1 } else if k == 1 { -1 } else { 0 });
                    let Z: i32 = z + (if k == 2 { 1 } else if k == 3 { -1 } else { 0 });
                    brink |= self.floor(X, Z) < f - 2 && self.air(X, f, Z);
                }
                if !brink { continue; }
                let w: f64 = Deepwell::road(x as f64, z as f64);
                let y: i32 = f + (if w - f as f64 >= 0.5 { 1 } else { 0 });
                self.b.set(x, f - 1, z, Blocks::BR_SLATE);
                if y > f { self.b.set(x, f, z, Blocks::BR_SLATE); }
                self.b.set(x, y, z, Blueprint::sh(Blocks::BR_SLATE, Blocks::S_CUBE));
                if floor_mod(x * 2 + z * 3, 5) == 0 { self.b.set(x, y + 1, z, Blocks::LANTERN); } else { self.b.set(x, y + 1, z, Blueprint::sh(Deepwell::CREAM,
                    Blocks::S_SLAB)); }
            }
        }
    }
    pub fn edge(x: f64, z: f64) -> bool {
        let q: f64 = Deepwell::len(x, z);
        q > 26. || q < 23.
    }
    pub fn ground(&self, x: i32, y: i32, z: i32, f: i32) -> i32 {
        if y < f - 1 { return self.of(x, y, z, &Deepwell::st().ROCK); }
        if f == 0 {
            let c: f64 = Deepwell::len(x as f64 - Deepwell::CX, z as f64 - Deepwell::CZ);
            // one line of pale stone from the arch to the water, and a ring around the well
            if (x + round(hpcore::exact::sin(z as f64 * 0.55) * 1.3) as i32).abs() < 1 && z > -6 && z < 17 { return Deepwell::CREAM; }
            if c > 9.2 && c < 10.3 { return Deepwell::CREAM; }
            let q: f64 = self.n(x as f64, 0., z as f64, 0.11);
            return if q > 0.28 && Deepwell::len(x as f64, z as f64) > 12. { Deepwell::cube(Blocks::MOSS) } else if self.h(x, z,
                862) < 0.16 { Blocks::COBBLE } else if self.h(x, z, 862) < 0.24 { Deepwell::cube(Blocks::SLATE) } else { Blocks::BR_SLATE };
        }
        if self.h(x, z, 863) < 0.2 { Blocks::BR_MOSSY } else if self.n(x as f64, 3., z as f64,
            0.15) > 0.22 { Deepwell::cube(Blocks::MOSS) } else { Blocks::COBBLE }
    }
    // ------------------------------------------------------------ the way down
    pub fn way_in(&self) {
        let c: Ref<gen_::Col> = gen_::Col::new();
        let d: Arr<i32> = Deepwell::way(self.p.site.turns.get());
        let mut y: i32 = Deepwell::DOOR_Y;
        let mut z: i32 = Deepwell::R - 3;
        let mut flat: i32 = 5;
        let mut done: bool = false;
        let steps: Arr<Arr<i32>> = Arr::<Arr<i32>>::new(80);
        let mut k: i32 = 0;
        while z < Deepwell::FAR - 8 && !done {
            steps.set(rt::num::inc(&mut k), arr![z, y, if flat > 0 { 0 } else { 1 }]);
            let land: f64 = self.p.g.column((self.ox.get() + d[0] * z) as f64 + 0.5, (self.oz.get() + d[1] * z) as f64 + 0.5, &c).h.get();
            if flat <= 0 {
                y += 1;
                if (k - 5) % 9 == 0 { flat = 3; }
            } else { flat -= 1; }
            done = (self.p.top.get() + y) as f64 >= (land + 0.5).floor() && z > Deepwell::R + 8;
            z += 1;
        }
        let end: i32 = k;
        for i in 0_i32..end {
            let Z: i32 = steps[i][0];
            let Y: i32 = steps[i][1];
            let stair: bool = steps[i][2] == 1;
            let land: f64 = self.p.g.column((self.ox.get() + d[0] * Z) as f64 + 0.5, (self.oz.get() + d[1] * Z) as f64 + 0.5,
                &c).h.get() - self.p.top.get() as f64;
            let open: bool = (Y + 5) as f64 > land;
            for x in -4_i32..=4 {
                for q in Y - 2..=Y + 6 {
                    let ax: i32 = x.abs();
                    let in_: bool = q >= Y && ax < 3 && q < Y + (if ax == 2 { 4 } else { 5 });
                    if in_ { self.b.set(x, q, Z, Blocks::AIR); } else if Z < Deepwell::R && self.out(x as f64, Z as f64) < 1.
                        && q >= Y { continue; } else if q < Y {
                        self.b.set(x, q, Z, if ax == 3 { Blocks::BR_SLATE } else { self.of(x, q, Z, &arr![Blocks::COBBLE, Blocks::BR_SLATE]) });
                    } else if q as f64 > land + (if open { 1 } else { 0 }) as f64 && ax != 3 { continue; } else if q as f64 > land
                        + 1. { continue; } else if ax == 3 || q == Y + 4 || q == Y + 5 {
                        self.b.set(x, q, Z, if q == Y + 2 && (Z + x) % 4 & 3 < 2 || q == Y + 1 && floor_mod(Z, 4) == 1 { Deepwell::CREAM } else { self.of(x, q,
                            Z, &Deepwell::st().WALL) });
                    } else if ax == 4 { self.b.set(x, q, Z, self.of(x, q, Z, &Deepwell::st().ROCK)); }
                }
            }
            if stair {
                for x in -2..=2 {
                    self.b.set(x, Y, Z, Blueprint::sh(if x == 0 { Deepwell::CREAM } else { Blocks::BR_SLATE }, Blocks::S_STAIR + 2));
                }
            }
            if i % 6 == 3 {
                for s in (-1..=1).step_by(2) {
                    if ((Y + 2) as f64) < land + 1. { self.b.set(s * 3, Y + 2, Z, Blocks::LAMP); }
                }
            }
        }
        // the arch of the five stones
        let Z: i32 = steps[end - 1][0] + 2;
        let mut Y: i32 = steps[end - 1][1] + steps[end - 1][2];
        let b: Ref<Blueprint> = self.p.arch.get();
        self.p.arch_y.set(Y);
        let Y0: i32 = Y;
        Y = 0;
        let stones: Arr<i32> = arr![Blocks::M_COPPER, Blocks::CAPFLESH, Blocks::SAPPHIRE, Blocks::AMBER, Blocks::RUNESTONE];
        for q in Z - 1..=Z + 4 {
            for x in -4_i32..=4 {
                b.set(x, Y - 1, q, if x.abs() == 0 { Deepwell::CREAM } else if self.h(x, q, 864) < 0.3 { Blocks::BR_MOSSY } else { Blocks::COBBLE });
                for up in 0..6 { b.set(x, Y + up, q, Blocks::AIR); }
            }
        }
        for x in -4..=4 {
            for q in 0..8 {
                let e: f64 = Deepwell::len(x as f64, max(0., q as f64 - 2.4) * 0.95);
                if e < 3.1 || e > 4.6 { continue; }
                for t in 0..2 {
                    b.set(x, Y + q, Z + t, if e > 4.1 { Blocks::BR_SLATE } else if x + q & 1 == 0 && q > 0 { Deepwell::CREAM } else { Blocks::BR_SLATE });
                }
            }
        }
        for i in 0..5 { b.set(i - 2, Y + (if i == 0 || i == 4 { 5 } else { 6 }), Z + 1, Deepwell::cube(stones[i])); }
        for s in (-1..=1).step_by(2) {
            b.set(s * 4, Y, Z + 3, Blocks::BR_SLATE).set(s * 4, Y + 1, Z + 3, Blocks::LANTERN);
            b.set(s * 5, Y, Z + 2, Props::at(Props::SHRUB, 3));
            b.set(s * 5, Y - 1, Z + 2, Blocks::BR_MOSSY);
        }
        // a short way leads from the forecourt onto the land, up or down as the land wants it
        let mut L: i32 = 0;
        let mut q1: i32 = Z + 5;
        let mut calm: i32 = 0;
        {
            while q1 < Z + 24 && calm < 3 {
                let mut sum: f64 = 0.;
                for x in -2..=2 {
                    sum += self.p.g.column((self.ox.get() + d[0] * q1 + d[1] * x) as f64 + 0.5, (self.oz.get() + d[1] * q1 + d[0] * x) as f64 + 0.5,
                        &c).h.get();
                }
                let H: i32 = (sum / 5.).floor() as i32 - self.p.top.get() - Y0;
                let to: i32 = if calm == 0 && (q1 - Z) % 2 == 1 { (H - L).signum() } else { 0 };
                calm = if H == L && to == 0 { calm + 1 } else { 0 };
                for x in -3_i32..=3 {
                    let rim: bool = x.abs() == 3;
                    let land: i32 = self.p.g.column((self.ox.get() + d[0] * q1 + d[1] * x) as f64 + 0.5, (self.oz.get() + d[1] * q1 + d[0] * x) as f64 + 0.5,
                        &c).h.get().floor() as i32 - self.p.top.get() - Y0;
                    let base: i32 = if to > 0 { L } else { L + to };
                    if rim {
                        if land < base {
                            for v in land..base { b.set(x, v, q1, Blocks::BR_SLATE); }
                        } else {
                            for v in base + 1..base + 6 { b.set(x, v, q1, Blocks::AIR); }
                        }
                        if land > base { b.set(x, base, q1, Blueprint::sh(Blocks::BR_SLATE, Blocks::S_SLAB)); }
                        continue;
                    }
                    for v in min(land, base - 1)..base - 1 { b.set(x, v, q1, Blocks::COBBLE); }
                    b.set(x, base - 1, q1, if x == 0 { Deepwell::CREAM } else if self.h(x, q1, 864) < 0.3
                        + calm as f64 * 0.2 { Blocks::BR_MOSSY } else { Blocks::COBBLE });
                    for v in base..base + 6 { b.set(x, v, q1, Blocks::AIR); }
                    if to != 0 {
                        b.set(x, base, q1, Blueprint::sh(if x == 0 { Deepwell::CREAM } else { Blocks::BR_SLATE }, Blocks::S_STAIR
                            + (if to > 0 { 2 } else { 3 })));
                    }
                }
                L += to;
                q1 += 1;
            }
        }
        self.p.gate0.set(arr![0, Y0 + L, q1]);
    }
    // ------------------------------------------------------------ houses
    /// A round house of black stone with a stepped band of cream. The door looks along dx, dz.
    pub fn dome(&self, cx: i32, cy: i32, cz: i32, q: f64, dx: i32, dz: i32, dye: i32) {
        let e: i32 = q as i32 + 1;
        {
            let mut y: i32 = -1;
            while y as f64 <= q + 1. {
                for z in -e..=e {
                    for x in -e..=e {
                        let up: f64 = max(0, y - 2) as f64 * 1.15;
                        let d: f64 = ((x * x + z * z) as f64 + up * up).sqrt();
                        if d > q + 0.35 { continue; }
                        let X: i32 = cx + x;
                        let Y: i32 = cy + y;
                        let Z: i32 = cz + z;
                        if y < 0 {
                            self.b.set(X, Y, Z, if Deepwell::len(x as f64, z as f64) < 1.6 { Deepwell::CREAM } else { Blocks::P_PINE });
                            continue;
                        }
                        let wall: bool = d > q - 0.75;
                        let side: i32 = if dx != 0 { z } else { x };
                        let front: i32 = x * dx + z * dz;
                        if front > 0 && side.abs() <= 1 && y < (if side == 0 { 4 } else { 3 }) {
                            self.b.set(X, Y, Z, Blocks::AIR);
                            continue;
                        }
                        if !wall {
                            self.b.set(X, Y, Z, Blocks::AIR);
                            continue;
                        }
                        let win: bool = y == 1 && (side.abs() - (q * 0.72) as i32).abs() < 1 && front > 0;
                        let a: i32 = round((z as f64).atan2(x as f64) * q) as i32;
                        self.b.set(X, Y, Z, if win { Blocks::LAMP } else if y == 2 + (if floor_mod(a, 6) < 2 { 1 } else if floor_mod(a,
                            6) < 4 { 0 } else { 1 }) { Deepwell::CREAM } else if y as f64 > q - 1. { Blocks::BR_SLATE } else { self.of(X, Y, Z,
                            &Deepwell::st().WALL) });
                    }
                }
                y += 1;
            }
        }
        let fx: i32 = cx + dx * (q as i32 + 1);
        let fz: i32 = cz + dz * (q as i32 + 1);
        self.b.set(fx, cy - 1, fz, Deepwell::CREAM);
        for s in (-1..=1).step_by(2) {
            let X: i32 = fx + (if dx != 0 { 0 } else { s * 2 });
            let Z: i32 = fz + (if dx != 0 { s * 2 } else { 0 });
            if self.b.has(X, cy, Z) && self.air(X, cy, Z) && self.floor(X + dx * 3, Z + dz * 3) == cy {
                self.prop(X, cy, Z, Props::VASES, if dx > 0 { 1 } else if dx < 0 { 0 } else if dz > 0 { 3 } else { 2 });
            }
        }
        let side: i32 = if dx > 0 { 1 } else if dx < 0 { 0 } else if dz > 0 { 3 } else { 2 };
        self.b.set(cx, cy + q as i32 - 1, cz, Props::at(Props::CHAIN, side));
        self.b.set(cx, cy + q as i32 - 2, cz, Blocks::LANTERN);
        self.b.set(cx, cy, cz, Props::at_3(Props::RUG, side, dye));
    }
    /// Furnishes a round house for two: beds at the back, shelves beside the door. l: their trades.
    pub fn home(&self, cx: i32, cy: i32, cz: i32, dx: i32, dz: i32, dye: i32, work: &Arr<Arr<i32>>, l: &Arr<Job>) {
        self.dome(cx, cy, cz, 4.4, dx, dz, dye);
        let side: i32 = if dx > 0 { 1 } else if dx < 0 { 0 } else if dz > 0 { 3 } else { 2 };
        for i in 0..2 {
            let s: i32 = if i == 0 { 1 } else { -1 };
            let bx: i32 = cx - dx * 2 + (if dx != 0 { 0 } else { s * 2 });
            let bz: i32 = cz - dz * 2 + (if dx != 0 { s * 2 } else { 0 });
            if Den::BED.ready() { self.b.set(bx, cy, bz, Den::BED.voxel(side)); } else { self.b.set(bx, cy, bz, Blocks::BED); }
            let sx: i32 = cx - dx * 1 + (if dx != 0 { 0 } else { s });
            let sz: i32 = cz - dz * 1 + (if dx != 0 { s } else { 0 });
            if i < l.len() {
                let w: Arr<i32> = work[i].clone();
                self.p.lives(l[i], sx, cy, sz, w[0], w[1], w[2], w[3]);
            }
        }
        let X: i32 = cx - dx * 3;
        let Z: i32 = cz - dz * 3;
        self.own(X, cy, Z, Den::CHEST, side);
        let ax: i32 = cx + dx * 2 + (if dx != 0 { 0 } else { 2 });
        let az: i32 = cz + dz * 2 + (if dx != 0 { 2 } else { 0 });
        self.own(ax, cy, az, Den::PANTRY, side);
        self.own(cx + dx * 2 - (if dx != 0 { 0 } else { 2 }), cy, cz + dz * 2 - (if dx != 0 { 2 } else { 0 }), Den::CHAIR, side ^ 1);
    }
    /// Steps between two floors, w wide on either side of the line, going up along dx, dz.
    pub fn steps(&self, x: i32, z: i32, y0: i32, y1: i32, dx: i32, dz: i32, w: i32) {
        for i in 0_i32..y1 - y0 {
            for s in -w..=w {
                let X: i32 = x + dx * i + (if dx != 0 { 0 } else { s });
                let Z: i32 = z + dz * i + (if dx != 0 { s } else { 0 });
                let y: i32 = y0 + i;
                for q in y0 - 1..y { self.b.set(X, q, Z, Blocks::BR_SLATE); }
                self.b.set(X, y, Z, Blueprint::sh(if s.abs() == w { Deepwell::CREAM } else { Blocks::BR_SLATE }, Blocks::S_STAIR
                    + (if dx > 0 { 0 } else if dx < 0 { 1 } else if dz > 0 { 2 } else { 3 })));
                for q in 1..5 { self.b.set(X, y + q, Z, Blocks::AIR); }
            }
        }
    }
    /// A floor at the height of the ledge with nothing standing on it, as far out as far.
    pub fn deck(&self, x0: i32, x1: i32, z0: i32, z1: i32, far: f64) {
        for z in z0..=z1 {
            for x in x0..=x1 {
                if Deepwell::len(x as f64, z as f64) < far {
                    self.b.set(x, Deepwell::LEDGE - 1, z, if x + z & 3 == 0 { Deepwell::CREAM } else { Blocks::BR_SLATE });
                    for y in 0..5 { self.b.set(x, Deepwell::LEDGE + y, z, Blocks::AIR); }
                }
            }
        }
    }
    /// A parapet at the edge of a deck.
    pub fn rail(&self, x: i32, z: i32) {
        self.b.set(x, Deepwell::LEDGE - 1, z, Blocks::BR_SLATE).set(x, Deepwell::LEDGE, z, Blueprint::sh(Blocks::BR_SLATE, Blocks::S_CUBE));
        self.b.set(x, Deepwell::LEDGE + 1, z, if floor_mod(x * 2 + z * 3, 5) == 0 { Blocks::LANTERN } else { Blueprint::sh(Deepwell::CREAM, Blocks::S_SLAB) });
    }
    // ------------------------------------------------------------ the spring
    pub fn spring(&self) {
        for z in -24..=-4 {
            for x in -11..=11 {
                let d: f64 = Deepwell::len(x as f64 - Deepwell::CX, z as f64 - Deepwell::CZ);
                if d > Deepwell::CR + 1.1 { continue; }
                if d > Deepwell::CR {
                    self.b.set(x, -1, z, Blocks::BR_SLATE);
                    let a: i32 = round((z as f64 - Deepwell::CZ).atan2(x as f64 - Deepwell::CX) * Deepwell::CR) as i32;
                    self.b.set(x, 0, z, if floor_mod(a, 4) == 1 { Blocks::SAPPHIRE | Blocks::PLACED } else if floor_mod(a,
                        2) == 0 { Deepwell::CREAM } else { Blocks::BR_SLATE });
                    self.b.set(x, 1, z, Blueprint::sh(if floor_mod(a, 3) == 0 { Blocks::BR_SLATE } else { Deepwell::CREAM }, Blocks::S_SLAB));
                    if !self.air(x, 2, z) {
                        for y in 2..6 { self.b.set(x, y, z, Blocks::AIR); }
                    }
                    continue;
                }
                for y in -3..=0 {
                    self.b.set(x, y, z, if y == -3 { if d < 3. { Deepwell::cube(Blocks::LUMINITE) } else { Blocks::BR_SLATE } } else { Blocks::WATER });
                }
                for y in 1..8 { self.b.set(x, y, z, Blocks::AIR); }
            }
        }
        // the fall: out of the rock high above, over two ledges, into the well
        let top: i32 = 17;
        for y in 1_i32..=top {
            let back: i32 = if y > 11 { -26 } else if y > 6 { -24 } else { -22 };
            for x in -4_i32..=4 {
                for z in -30_i32..=back + 2 {
                    let ax: i32 = x.abs();
                    if z <= back - 1 { self.b.set(x, y, z, self.of(x, y, z, &Deepwell::st().ROCK)); } else if z == back {
                        self.b.set(x, y, z, if ax < 3 { Blocks::WATER } else { self.of(x, y, z, &arr![Blocks::SLATE, Blocks::MOSS, Blocks::SLATE]) });
                    } else if ax < 4 && y > 1 { self.b.set(x, y, z, Blocks::AIR); }
                }
            }
            if y == 11 || y == 6 {
                for x in -2..=2 {
                    self.b.set(x, y, back - 1, Blocks::WATER);
                    self.b.set(x, y, back - 2, self.of(x, y, back, &Deepwell::st().ROCK));
                }
            }
        }
        for x in -2..=2 {
            for z in -21..=-20 { self.b.set(x, 0, z, Blocks::WATER); }
        }
        for y in (2..=top).step_by(3) {
            for s in (-1..=1).step_by(2) {
                let back: i32 = if y > 11 { -26 } else if y > 6 { -24 } else { -22 };
                self.b.set(s * 3, y, back, Deepwell::cube(Blocks::LUMINITE));
                self.b.set(s, y, back - 1, Deepwell::cube(Blocks::LUMINITE));
            }
        }
        for s in (-1..=1).step_by(2) {
            self.b.set(s * 4, 1, -21, Blocks::CRYSTAL_CYAN);
            self.b.set(s * 5, 0, -21, Blocks::CRYSTAL_CYAN);
        }
        self.p.fall0.set(arr![0., 1., -21., 0.]);
        // a runnel leads what the well does not need to the warm pool
        for i in 0..=14 {
            let x: i32 = -7 - i / 2;
            let z: i32 = -11 + i;
            self.b.set(x, -1, z, Blocks::WATER);
            self.b.set(x, -2, z, Blocks::BR_SLATE);
            self.b.set(x + 1, -1, z, if i % 5 == 2 { Blueprint::sh(Blocks::BR_SLATE, Blocks::S_SLAB_TOP) } else { Blocks::WATER });
            self.b.set(x + 1, -2, z, Blocks::BR_SLATE);
            self.b.set(x, 0, z, Blocks::AIR);
            self.b.set(x + 1, 0, z, Blocks::AIR);
        }
        for z in 1..=11 {
            for x in -18..=-8 {
                let d: f64 = Deepwell::len((x + 13) as f64 / 4.6, (z - 6) as f64 / 3.9) + self.n(x as f64, 5., z as f64, 0.3) * 0.12;
                if d > 1.24 { continue; }
                self.b.set(x, 0, z, Blocks::AIR);
                if d > 1. {
                    self.b.set(x, -1, z, if x + z & 1 == 0 { Deepwell::CREAM } else { Blocks::BR_SLATE });
                    continue;
                }
                let k: i32 = if d < 0.7 { 2 } else { 1 };
                for y in 1..=k { self.b.set(x, -y, z, Blocks::WATER); }
                self.b.set(x, -k - 1, z, if d < 0.4 { Deepwell::cube(Blocks::LUMINITE) } else { Blocks::COBBLE });
            }
        }
        // copper pipes along the wall
        for s in (-1..=1).step_by(2) {
            for x in 5..=12 { self.pipe(s * x, 8, -23 + max(0, x - 8), 1); }
            for y in 1..8 { self.pipe(s * 5, y, -23, 0); }
        }
    }
    pub fn pipe(&self, x: i32, y: i32, z: i32, way: i32) {
        if self.firm(x, y, z) && y > 1 {
            // sunk into the rock
            return;
        }
        self.b.set(x, y, z, Blueprint::sh(Blocks::M_COPPER, Blocks::S_ROUND + way));
    }
    // ------------------------------------------------------------ the places of the village
    pub fn market(&self) {
        self.stall(-7, 16, 1, 4, Job::TENDER);
        self.stall(8, 15, 0, 7, Job::KEEPER);
        // the sitting room of the village: open to all sides, one step up
        for z in -4..=6 {
            for x in 8..=18 {
                let d: f64 = Deepwell::len((x - 13) as f64, (z - 1) as f64);
                if d > 5.4 { continue; }
                self.b.set(x, 0, z, if d > 4.5 { Blueprint::sh(Deepwell::CREAM, Blocks::S_SLAB) } else { Blueprint::sh(Blocks::BR_SLATE, Blocks::S_SLAB) });
            }
        }
        // furniture stands on half steps: the floor under it is whole
        for z in -3_i32..=5 {
            for x in 9_i32..=17 {
                if Deepwell::len((x - 13) as f64, (z - 1) as f64) <= 4.4 {
                    self.b.set(x, 0, z, if ((x - 13).abs() + (z - 1).abs()) % 3 == 0 { Deepwell::CREAM } else { Blocks::P_PINE });
                }
            }
        }
        self.own(13, 1, 1, Den::TABLE, 3);
        for k in 0..4 {
            let dx: i32 = if k == 0 { 1 } else if k == 1 { -1 } else { 0 };
            let dz: i32 = if k == 2 { 1 } else if k == 3 { -1 } else { 0 };
            self.own(13 + dx * 2, 1, 1 + dz * 2, Den::CHAIR, k ^ 1);
        }
        for q in arr![arr![10, 4], arr![16, 4], arr![16, -2], arr![10, -2]].iter() {
            self.b.set(q[0], 1, q[1], Blueprint::sh(Blocks::BR_SLATE, Blocks::S_PILLAR)).set(q[0], 2, q[1], Blueprint::sh(Blocks::BR_SLATE,
                Blocks::S_PILLAR)).set(q[0], 3, q[1], Blocks::LANTERN);
        }
        self.prop(13, 1, 4, Props::SHRUB, 3);
    }
    /// A stall with an awning; side: where its front looks (0 to -x, 1 to +x).
    pub fn stall(&self, x: i32, z: i32, side: i32, dye: i32, who: Job) {
        let f: i32 = if side == 1 { 1 } else { -1 };
        for q in -2_i32..=2 {
            self.b.set(x + f, 0, z + q, if q == 2 { Blocks::P_PINE } else if q.abs() == 2 { Blocks::P_PINE } else { Blueprint::sh(Blocks::P_PINE,
                Blocks::S_SLAB_TOP) });
            for k in -1..=2 {
                let X: i32 = x + f * k;
                let cloth: i32 = if q & 1 == 0 { if dye == 4 { Blocks::ROOF_TEAL } else { Blocks::WOOL_RED } } else { Blocks::WOOL };
                self.b.set(X, if k == 2 { 3 } else { 4 }, z + q, Blueprint::sh(cloth, if k == 2 { Blocks::S_SLAB_TOP } else { Blocks::S_SLAB }));
            }
        }
        for s in (-2..=2).step_by(4) {
            for y in 0..4 {
                self.b.set(x - f, y, z + s, Blueprint::sh(Blocks::LOG_PINE, Blocks::S_FENCE));
                if y > 0 { self.b.set(x + f, y, z + s, Blueprint::sh(Blocks::LOG_PINE, Blocks::S_FENCE)); }
            }
        }
        self.prop(x + f, 1, z - 1, if dye == 4 { Props::GOODS } else { Props::VASES }, side);
        self.prop(x + f, 1, z + 1, if dye == 4 { Props::BREAD } else { Props::CANDLES }, side);
        if dye == 4 { self.b.set(x + f, 1, z, Blocks::GLOWCAP); } else { self.b.set(x + f, 1, z, Blocks::LANTERN); }
        self.own(x - f, 0, z + 1, if dye == 4 { Den::STALL } else { Den::BEADS }, side);
        self.prop(x - f, 0, z - 1, Props::CRATE, side);
        self.stands.put_quiet(who, arr![x, 0, z, side]);
    }
    /// Under the balcony: the mason at the block, the potter at the kiln, and air for both.
    pub fn workshop(&self) {
        for z in 17_i32..=28 {
            for x in -10_i32..=10 {
                let q: f64 = x.abs() as f64 / 9.6;
                let up: f64 = 7. - q * q * 3.2 + self.n(x as f64, 2., z as f64, 0.3) * 0.8;
                if q > 1. || z as f64 > 27.5 - q * 3. { continue; }
                {
                    let mut y: i32 = 0;
                    while (y as f64) < up {
                        self.b.set(x, y, z, Blocks::AIR);
                        y += 1;
                    }
                }
                self.b.set(x, -1, z, if self.h(x, z, 865) < 0.3 { Blocks::BR_CLAY } else { Blocks::COBBLE });
            }
        }
        for x in -9..=9 {
            for y in 0..9 {
                let e: f64 = Deepwell::len(x as f64 / 9., max(0., y as f64 - 1.5) / 6.4);
                if e > 0.98 && e < 1.25 && y < Deepwell::DOOR_Y - 2 {
                    self.b.set(x, y, 20, if x + y & 3 < 2 { Deepwell::CREAM } else { Blocks::BR_SLATE });
                    self.b.set(x, y, 21, Blocks::BR_SLATE);
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            self.b.set(s * 3, 0, 21, Blueprint::sh(Blocks::BR_SLATE, Blocks::S_PILLAR));
            for y in 1..7 {
                if self.air(s * 3, y, 21) { self.b.set(s * 3, y, 21, Blueprint::sh(Blocks::BR_SLATE, Blocks::S_PILLAR)); }
            }
        }
        self.own(-5, 0, 25, Den::BLOCK, 2);
        self.prop(-7, 0, 24, Props::GRINDSTONE, 1);
        self.b.set(-8, 0, 23, Deepwell::cube(Blocks::SLATE)).set(-8, 1, 23, Blueprint::sh(Blocks::SLATE, Blocks::S_SLAB)).set(-7, 0, 26, Blocks::COBBLE);
        self.prop(-3, 0, 26, Props::RACK, 2);
        self.stands.put_quiet(Job::HEWER, arr![-5, 0, 23, 3]);
        for y in 0..3 {
            for z in 25..=27 {
                for x in 4..=6 {
                    let in_: bool = x == 5 && z < 27 && y < 2;
                    if !Den::KILN.ready() {
                        self.b.set(x, y, z, if in_ { if z == 25 { Blocks::AIR } else { Deepwell::cube(Blocks::EMBERITE) } } else if y == 2 && (x != 5
                            || z != 26) { Blueprint::sh(Blocks::BR_CLAY, Blocks::S_SLAB) } else { Blocks::BR_CLAY });
                    }
                }
            }
        }
        if Den::KILN.ready() { self.own(5, 0, 26, Den::KILN, 2); } else { self.b.set(5, 1, 26, Blocks::FURNACE); }
        self.own(5, if Den::KILN.ready() { 2 } else { 3 }, 26, Den::VENT, 2);
        self.prop(7, 0, 23, Props::WHEEL, 0);
        self.prop(3, 0, 27, Props::VASES, 2);
        self.prop(8, 0, 22, Props::VASES, 0);
        self.own(1, 0, 26, Den::BASIN, 2);
        self.stands.put_quiet(Job::KILNER, arr![5, 0, 23, 3]);
        self.b.set(0, 5, 24, Props::at(Props::CHAIN, 3)).set(0, 4, 24, Blocks::LANTERN);
        self.own(-1, 6, 21, Den::CHIMES, 2);
        for s in (-1..=1).step_by(2) {
            self.own(s * 6, 4, 23, Den::LAMP, 2);
            {
                let mut y: i32 = 5;
                while y < 8 && self.air(s * 6, y, 23) {
                    self.b.set(s * 6, y, 23, Props::at(Props::CHAIN, 3));
                    y += 1;
                }
            }
        }
    }
    /// The damp alcove under the road, where the light is grown.
    pub fn nursery(&self) {
        for z in 6_i32..=21 {
            for x in 12_i32..=27 {
                let q: f64 = Deepwell::len(x as f64, z as f64);
                let a: f64 = ((z as f64).atan2(x as f64) * 57.29577951308232);
                if q < 17.5 || q > 26.5 || a < 22. || a > 58. { continue; }
                let w: f64 = Deepwell::road(x as f64, z as f64);
                let up: f64 = min(5.2, (if w > -50. { w } else { 9. }) - 2.4) - (a - 40.).abs() * 0.08 + self.n(x as f64, 8., z as f64, 0.3) * 0.7;
                {
                    let mut y: i32 = 0;
                    while (y as f64) < up {
                        self.b.set(x, y, z, Blocks::AIR);
                        y += 1;
                    }
                }
                if q > 19. {
                    self.b.set(x, -1, z, if self.h(x, z, 866) < 0.5 { Deepwell::cube(Blocks::MOSS) } else { Deepwell::cube(Blocks::DIRT) });
                    if self.b.get(x, 0, z) == 0 || self.air(x, 0, z) {
                        let k: f64 = self.h(x, z, 867);
                        if k < 0.06 { self.b.set(x, 0, z, Blocks::BIGGLOW); } else if k < 0.22 { self.b.set(x, 0, z,
                            Blocks::GLOWCAP); } else if k < 0.30 { self.b.set(x, 0, z, Blocks::MUSHROOM); } else if k < 0.42 { self.b.set(x, 0, z,
                            Blocks::FERN); }
                    }
                }
            }
        }
        self.own(17, 0, 14, Den::NURSERY, 0);
        self.stands.put_quiet(Job::TENDER, arr![16, 0, 13, 1]);
    }
    /// Across the water: a seat on steps for the one who remembers, and room for everybody who listens.
    pub fn council(&self) {
        let cx: i32 = 19;
        let cy: i32 = Deepwell::LEDGE;
        let cz: i32 = -13;
        for y in -1_i32..=8 {
            for z in -8_i32..=8 {
                for x in -8_i32..=8 {
                    let up: f64 = max(0, y - 2) as f64;
                    let d: f64 = ((x * x + z * z) as f64 + up * up * 1.5).sqrt();
                    if d > 7.6 { continue; }
                    let X: i32 = cx + x;
                    let Y: i32 = cy + y;
                    let Z: i32 = cz + z;
                    if y < 0 {
                        if d < 7.2 {
                            self.b.set(X, Y, Z, if (Deepwell::len(x as f64, z as f64) + 0.5) as i32 % 3 == 0 { Deepwell::CREAM } else { Blocks::P_PINE });
                            {
                                let mut q: i32 = Y - 1;
                                while q > -2 && (self.air(X, q, Z) || !self.b.has(X, q, Z)) {
                                    self.b.set(X, q, Z, self.of(X, q, Z, &Deepwell::st().WALL));
                                    q -= 1;
                                }
                            }
                        }
                        continue;
                    }
                    let wall: bool = d > 6.7;
                    let front: bool = x < -2 && z.abs() < 4 && y < 5;
                    if front || !wall { self.b.set(X, Y, Z, Blocks::AIR); } else {
                        self.b.set(X, Y, Z, if y == 3 && round((z as f64).atan2(x as f64) * 7.) as i32 & 1 == 0 { Deepwell::CREAM } else { self.of(X, Y, Z,
                            &Deepwell::st().WALL) });
                    }
                }
            }
        }
        for z in -2..=2 {
            for x in 3..=5 {
                self.b.set(cx + x, cy, cz + z, if x == 3 { Blueprint::sh(Deepwell::CREAM, Blocks::S_STAIR) } else { Blocks::BR_SLATE });
            }
        }
        self.own(cx + 4, cy + 1, cz, Den::SEAT, 0);
        for s in (-1..=1).step_by(2) {
            self.b.set(cx + 4, cy + 1, cz + s * 2, Blocks::LANTERN);
            self.own(cx - 1, cy, cz + s * 3, Den::BENCH, if s > 0 { 2 } else { 3 });
            self.own(cx + 1, cy, cz + s * 4, Den::SCONCE, 0);
        }
        self.b.set(cx, cy, cz, Props::at_3(Props::RUG, 0, 5));
        self.prop(cx + 2, cy, cz - 5, Props::LECTERN, 0);
        self.stands.put_quiet(Job::ECHO, arr![cx + 2, cy, cz, 0]);
        self.p.book0.set(arr![cx + 2, cy, cz - 5]);
        self.p.seat0.set(arr![cx as f64 + 2.5, cy as f64, cz as f64 + 0.5, -PI / 2.]);
        // from the ring around the well up to the council
        self.steps(9, -9, 0, Deepwell::LEDGE, 1, 0, 1);
    }
    /// Life on every bare piece of rock: mushrooms, crystals, hanging green and stone teeth.
    pub fn grow(&self) {
        for z in -Deepwell::R..=Deepwell::R {
            for x in -Deepwell::R..=Deepwell::R {
                let d: f64 = self.out(x as f64, z as f64);
                let q: f64 = self.h(x, z, 868);
                if d > 1. { continue; }
                let mut top: i32 = -1;
                for y in (8 + 1..=28).rev() {
                    if self.air(x, y, z) {
                        if self.firm(x, y + 1, z) { top = y; }
                        break;
                    }
                }
                if top > 12 && q < 0.055 {
                    let l: i32 = 1 + (self.h(x, z, 869) * (if q < 0.012 { 6 } else { 3 }) as f64) as i32;
                    {
                        let mut k: i32 = 0;
                        while k < l && self.air(x, top - k, z) {
                            self.b.set(x, top - k, z, if k == l - 1 { Blocks::STALAC } else { self.of(x, top - k, z, &Deepwell::st().ROCK) });
                            k += 1;
                        }
                    }
                } else if top > 10 && q > 0.985 { self.b.set(x, top, z, Deepwell::cube(Blocks::LUMINITE)); } else if top > 10 && q > 0.965 { self.b.set(x, top,
                    z, Deepwell::cube(Blocks::CRYSTAL_CYAN)); }
                for y in 1..22 {
                    if !self.air(x, y, z) { continue; }
                    let k: f64 = self.N.hash(self.ox.get() + x + y * 57, self.oz.get() + z - y * 23, 870);
                    let side: bool = self.natural(x + 1, y, z) || self.natural(x - 1, y, z) || self.natural(x, y, z + 1) || self.natural(x, y, z - 1);
                    if self.natural(x, y - 1, z) && y > 4 && k < 0.30 {
                        self.b.set(x, y, z, if k < 0.10 { Blocks::BIGGLOW } else if k < 0.20 { Blocks::GLOWCAP } else { Blocks::FERN });
                    } else if side && k > 0.975 {
                        self.b.set(x, y, z, Props::at(Props::IVY, if self.natural(x + 1, y, z) { 0 } else if self.natural(x - 1, y,
                            z) { 1 } else if self.natural(x, y, z + 1) { 2 } else { 3 }));
                    }
                }
            }
        }
        for q in arr![arr![0, 0, 11], arr![-9, 3, 12], arr![9, 6, 10], arr![4, -8, 13], arr![-7, -9, 12], arr![13, 1, 8], arr![-3, 12, 10], arr![18, -12, 14],
            arr![-18, 6, 13], arr![-19, -8, 13], arr![7, 17, 9]].iter() {
            let mut y: i32 = 30;
            while y > q[2] && !self.air(q[0], y, q[1]) { y -= 1; }
            if y <= q[2] + 1 { continue; }
            {
                let mut k: i32 = y;
                while k > q[2] {
                    self.b.set(q[0], k, q[1], Props::at(Props::CHAIN, 3));
                    k -= 1;
                }
            }
            self.b.set(q[0], q[2], q[1], Blocks::LANTERN);
        }
        for x in -Deepwell::R..=Deepwell::R {
            for z in -Deepwell::R..=Deepwell::R {
                let f: i32 = self.floor(x, z);
                if f != Deepwell::LEDGE && f != 0 || self.out(x as f64, z as f64) > 0.97 || !self.air(x, f, z) || !self.air(x, f + 2, z) { continue; }
                let wall: bool = self.natural(x + 1, f + 1, z) || self.natural(x - 1, f + 1, z) || self.natural(x, f + 1, z + 1) || self.natural(x, f + 1,
                    z - 1);
                let k: f64 = self.h(x, z, 871);
                if wall && k < 0.11 { self.b.set(x, f, z, if k < 0.06 { Blocks::BIGGLOW } else { Blocks::GLOWCAP }); }
            }
        }
        let pots: Arr<Arr<i32>> = arr![arr![-3, 12], arr![4, 12], arr![-4, 4], arr![5, -4], arr![6, 9], arr![-6, 12]];
        for q in pots.slice() {
            if self.air(q[0], 0, q[1]) { self.prop(q[0], 0, q[1], if q[0] % 2 == 0 { Props::SHRUB } else { Props::VASES }, 3); }
        }
        let lamps: Arr<Arr<i32>> = arr![arr![-4, 9], arr![4, 7], arr![-5, -3], arr![5, 1], arr![-3, 16], arr![3, 16]];
        for q in lamps.slice() {
            if self.air(q[0], 0, q[1]) && self.air(q[0], 2, q[1]) {
                if Den::BEACON.ready() { self.own(q[0], 0, q[1], Den::BEACON, 3); } else {
                    self.b.set(q[0], 0, q[1], Blocks::BR_SLATE).set(q[0], 1, q[1], Blueprint::sh(Blocks::BR_SLATE, Blocks::S_PILLAR)).set(q[0], 2, q[1],
                        Blocks::LANTERN);
                }
            }
        }
    }
    /// Rock that nobody has worked.
    pub fn natural(&self, x: i32, y: i32, z: i32) -> bool {
        let v: i32 = self.b.get(x, y, z) & 255;
        v == Blocks::SLATE || v == Blocks::STONE || v == Blocks::MOSS
    }
    // ------------------------------------------------------------ flags, carpets and pictures
    /// Hangs something on a wall that looks along side, where there is one.
    pub fn hang(&self, d: Den, x: i32, y: i32, z: i32, side: i32) {
        if d.ready() { self.b.set(x, y, z, d.voxel(side)); } else if d.instead.get() > 0 { self.prop(x, y, z, d.instead.get(), side); }
    }
    pub fn colours(&self) {
        for s in (-1..=1).step_by(2) { self.hang(if s < 0 { Den::QUARRY_FLAG } else { Den::KILN_FLAG }, s * 6, 7, 19, 2); }
        self.hang(Den::COMMONS_FLAG, 0, Deepwell::DOOR_Y - 3, 21, 2);
        for s in (-1..=1).step_by(2) { self.hang(Den::SPRING_FLAG, s * 4, 5, -21, 3); }
        self.hang(Den::COUNCIL_FLAG, 25, Deepwell::LEDGE + 2, -10, 0);
        self.hang(Den::COMMONS_PIC, 25, Deepwell::LEDGE + 3, -13, 0);
        self.hang(Den::COUNCIL_FLAG, 25, Deepwell::LEDGE + 2, -16, 0);
    }
    pub fn set_draw(p: &Ref<Place>) { Deepwell::new(p).draw(); }
    pub fn draw(&self) {
        self.hollow();
        self.spring();
        self.workshop();
        self.nursery();
        self.council();
        self.market();
        self.steps(-15, -3, 0, Deepwell::LEDGE, -1, 0, 1);
        self.deck(-20, -19, -4, -2, 99.);
        let l: Arr<Job> = arr![Job::KEEPER, Job::TENDER, Job::HEWER, Job::KILNER];
        self.stands.put_quiet(Job::KEEPER, arr![8, 0, 15, 0]);
        let well: Arr<i32> = arr![-3, 0, -5, 2];
        let stall_a: Arr<i32> = arr![-7, 0, 16, 1];
        let bench: Arr<i32> = self.stands.get(&Job::HEWER);
        let kiln: Arr<i32> = self.stands.get(&Job::KILNER);
        let bed: Arr<i32> = self.stands.get(&Job::TENDER);
        let beads: Arr<i32> = arr![8, 0, 15, 0];
        let seat: Arr<i32> = self.stands.get(&Job::ECHO);
        // the ledge in the west, four round houses that look over the water; a higher one for the oldest
        self.home(-25, Deepwell::LEDGE, -10, 1, 0, 2, &arr![well.clone(), beads.clone()], &arr![Job::KEEPER, Job::MERCHANT]);
        self.home(-26, Deepwell::LEDGE, 2, 1, 0, 4, &arr![bed.clone(), stall_a.clone()], &arr![Job::TENDER, Job::TENDER]);
        self.home(-23, Deepwell::LEDGE, 13, 1, 0, 7, &arr![kiln.clone(), arr![7, 0, 24, 1]], &arr![Job::KILNER, Job::KILNER]);
        self.home(24, Deepwell::LEDGE, -3, -1, 0, 9, &arr![bench.clone(), arr![-6, 0, 22, 0]], &arr![Job::HEWER, Job::HEWER]);
        self.home(12, Deepwell::LEDGE, -24, 0, 1, 5, &arr![seat.clone(), arr![-1, 0, 8, 3]], &arr![Job::ECHO, Job::BARD]);
        // what joins the terraces: a gallery from the council past the masons' door to the road, and a stair to the house over the well
        self.deck(17, 19, -7, 1, 99.);
        self.deck(17, 23, 2, 4, 23.6);
        for z in -4..=4 { self.rail(17, z); }
        for k in 18..=21 { self.rail(k, 5); }
        for z in (-4..=4).step_by(4) {
            for y in 0..Deepwell::LEDGE - 1 { self.b.set(17, y, z, Blueprint::sh(Blocks::BR_SLATE, Blocks::S_PILLAR)); }
        }
        for y in 0..Deepwell::LEDGE - 1 { self.b.set(21, y, 5, Blueprint::sh(Blocks::BR_SLATE, Blocks::S_PILLAR)); }
        self.deck(13, 13, -10, -8, 99.);
        self.steps(10, -14, 0, Deepwell::LEDGE, 0, -1, 1);
        self.deck(9, 13, -19, -18, 99.);
        for k in 9..=13 {
            for z in -19..=-18 {
                for y in 0..Deepwell::LEDGE - 1 { self.b.set(k, y, z, Blocks::BR_SLATE); }
            }
        }
        self.rail(12, -17);
        self.rail(13, -17);
        for z in -19..=-18 {
            self.rail(14, z);
            self.rail(8, z);
        }
        self.way_in();
        self.grow();
        self.colours();
        self.p.chest0.set(arr![24, Deepwell::LEDGE, -17]);
        self.b.set(24, Deepwell::LEDGE, -17, Blocks::CHEST);
        for q in arr![arr![0, 3], arr![-2, 10], arr![3, 10], arr![-5, 13], arr![5, 14], arr![0, -4], arr![7, -6], arr![-7, -5], arr![9, 6], arr![13, 6],
            arr![-8, 9], arr![-12, 11], arr![0, 17], arr![-16, 3]].iter() { self.p.spots0.add(arr![q[0] as f64, 0., q[1] as f64, 0.]); }
        for q in arr![arr![-20, -6], arr![-20, 7], arr![20, 1]].iter() { self.p.spots0.add(arr![q[0] as f64, Deepwell::LEDGE as f64, q[1] as f64, 0.]); }
        self.p.spots0.add(arr![0., Deepwell::DOOR_Y as f64, 25., 0.]);
        self.p.words(&Arr::<i32>::new(0));
    }
}

