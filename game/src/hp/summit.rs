#[allow(unused_imports)]
use crate::prelude::*;

/// What waits on the highest mountains, those that reach the roof of the world. Nobody gets up there by accident, so whoever is there
/// has a reason: a dragon that sleeps where no army can follow, a forge that needed the light of the stars, or a sage who wanted quiet.
/// Only the very top of a mountain counts, and each of them holds something that is worth the climb.
#[derive(Default)]
#[repr(C)]
pub struct Summit {
    pub site: Fin<Ref<Site>>,
    pub vol: Fin<Ref<dungeon::Vol>>,
    /// Height of the level place on top.
    pub top: Fin<i32>,
    /// The great chest, the altar of the forge or the seat of the sage, and an old page: x, y, z.
    pub chest: Var<Arr<i32>>,
    pub altar: Var<Arr<i32>>,
    pub book: Var<Arr<i32>>,
    pub bed: Var<Arr<f64>>,
    /// Where watchers stand: x, y, z and the way they look.
    pub posts: Fin<List<Arr<f64>>>,
    pub page: Var<Str>,
    pub g: Fin<Ref<Gen>>,
    pub r: Fin<Ref<noise::Rng>>,
    pub c: Fin<Ref<gen_::Col>>,
    pub R0: Fin<i32>,
    pub T: Var<Arr<f64>>,
    pub W: Var<i32>,
    pub X0: Var<i32>,
    pub Z0: Var<i32>,
    // ------------------------------------------------------------ the plan
    // Preserve identity while this site is in play, even if its weak cache entry ages out.
    pub owner: Fin<Ref<gen_::Feature>>,
}
impl rt::Obj for Summit {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 393, name: "hp.Summit", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.site, to);
        rt::cycles::see(&self.vol, to);
        rt::cycles::see(&self.chest, to);
        rt::cycles::see(&self.altar, to);
        rt::cycles::see(&self.book, to);
        rt::cycles::see(&self.bed, to);
        rt::cycles::see(&self.posts, to);
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.r, to);
        rt::cycles::see(&self.c, to);
        rt::cycles::see(&self.T, to);
        rt::cycles::see(&self.owner, to);
    }
}
#[allow(dead_code)]
impl Summit {
    pub const CELL: i32 = 1400;
    /// A mountain has to be this high. The land is pressed together above 440 m, so little is higher than 470.
    pub const HIGH: f64 = 385.;
    /// The same summit as Rust planned it: Summit.numbers in build/summit.rs.
    pub fn new(g: &Ref<Gen>, f: &Ref<gen_::Feature>, n: &Ref<core::Numbers>) -> Ref<Summit> {
        let it = Ref::<Summit>::alloc(); it.construct(g, f, n); it
    }
    pub fn construct(&self, g: &Ref<Gen>, f: &Ref<gen_::Feature>, n: &Ref<core::Numbers>) {
        Fin::init(&self.posts, List::new());
        self.page.set(s!(""));
        Fin::init(&self.c, gen_::Col::new());
        Fin::init(&self.owner, f.clone());
        Fin::init(&self.g, g.clone());
        f.summit.set(me(self));
        Fin::init(&self.vol, f.vol.get());
        Fin::init(&self.r, Ref::NULL);
        let s: Ref<Site> = { Fin::init(&self.site, Site::new()); self.site.clone() };
        s.x.set(n.i());
        s.y.set(n.i());
        s.z.set(n.i());
        s.seed.set(n.i());
        s.type_.set(Type::values()[n.i()]);
        s.name.set(cat!("Mount ", Town::st().FIRST[n.i()].clone()));
        s.key.set(Chunk::key(s.x.get(), s.z.get()));
        Fin::init(&self.top, s.y.get() + 1);
        Fin::init(&self.R0, if s.type_.get() == Type::LAIR { 13 } else { 12 });
        let who: i32 = n.i();
        if s.type_.get() == Type::FORGE { self.page.set(Summit::words(who)); }
        self.chest.set(n.place());
        self.altar.set(n.place());
        self.book.set(n.place());
        let there: bool = n.i() != 0;
        let q: Arr<f64> = n.set_d(3);
        if there { self.bed.set(q.clone()); }
        for k in (1..=n.i()).rev() { self.posts.add(n.set_d(4)); }
    }
    pub fn new_3(g: &Ref<Gen>, s: &Ref<Site>, f: &Ref<gen_::Feature>) -> Ref<Summit> {
        let it = Ref::<Summit>::alloc(); it.construct_3(g, s, f); it
    }
    pub fn construct_3(&self, g: &Ref<Gen>, s: &Ref<Site>, f: &Ref<gen_::Feature>) {
        Fin::init(&self.posts, List::new());
        self.page.set(s!(""));
        Fin::init(&self.c, gen_::Col::new());
        Fin::init(&self.owner, f.clone());
        Fin::init(&self.g, g.clone());
        Fin::init(&self.site, s.clone());
        Fin::init(&self.r, noise::Rng::new(s.seed.get() * 17 + 3));
        Fin::init(&self.top, s.y.get() + 1);
        Fin::init(&self.R0, if s.type_.get() == Type::LAIR { 13 } else { 12 });
        let R: i32 = self.R0.get() + 11;
        f.x.set(s.x.get());
        f.y.set(s.y.get());
        f.z.set(s.z.get());
        f.keep_clear.set((self.R0.get() + 4) as f64);
        f.summit.set(me(self));
        Fin::init(&self.vol, f.vol.put(dungeon::Vol::new_6(s.x.get() - R, self.top.get() - 22, s.z.get() - R, s.x.get() + R, self.top.get() + 26, s.z.get()
            + R)));
        f.grow(s.x.get() - R, s.z.get() - R);
        f.grow(s.x.get() + R, s.z.get() + R);
        self.shape(R);
        match s.type_.get() {
            Type::LAIR => { self.lair(); }
            Type::FORGE => { self.forge(); }
            Type::SAGE => { self.sage(); }
            _ => {}
        }
        self.T.set(Arr::NULL);
    }
    // ------------------------------------------------------------ where
    /// The highest place of a grid cell if it is high enough, or null.
    pub fn find(g: &Ref<Gen>, gx: i32, gz: i32) -> Ref<Site> {
        let c: Ref<gen_::Col> = gen_::Col::new();
        let n: i32 = 25;
        let st: i32 = Summit::CELL / n;
        let best: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(6);
        let mut have: i32 = 0;
        for j in 0..n {
            for i in 0..n {
                let x: f64 = (gx * Summit::CELL) as f64 + (i as f64 + 0.5) * st as f64;
                let z: f64 = (gz * Summit::CELL) as f64 + (j as f64 + 0.5) * st as f64;
                let h: f64 = g.land(x, z, &c).h.get();
                if h < Summit::HIGH - 170. { continue; }
                let mut at: i32 = -1;
                for k in 0..have {
                    if hypot(best[k][0] - x, best[k][1] - z) < 130. {
                        at = k;
                        break;
                    }
                }
                if at >= 0 {
                    if h > best[at][2] { best.set(at, arr![x, z, h]); }
                    continue;
                }
                let mut q: Arr<f64> = arr![x, z, h];
                for k in 0..6 {
                    if k >= have {
                        best.set(rt::num::inc(&mut have), q.clone());
                        break;
                    } else if best[k][2] < q[2] {
                        let o: Arr<f64> = best[k].clone();
                        best.set(k, q.clone());
                        q = o.clone();
                    }
                }
            }
        }
        let mut top: Arr<f64> = Arr::NULL;
        for k in 0..have {
            let p: Arr<f64> = best[k].clone();
            let mut h: f64 = g.column(p[0], p[1], &c).h.get();
            {
                let mut s: f64 = 24.;
                while s >= 1. {
                    s = if h > ({ h = Summit::step(g, &p, s, h, &c); h }) - 1e-9 { s / 2. } else { s };
                }
            }
            if floor_div(p[0].floor() as i32, Summit::CELL) != gx || floor_div(p[1].floor() as i32, Summit::CELL) != gz || h < Summit::HIGH || !top.is_null()
                && top[2] >= h { continue; }
            top = arr![p[0], p[1], h];
        }
        if top.is_null() { return Ref::NULL; }
        let x: i32 = top[0].floor() as i32;
        let z: i32 = top[1].floor() as i32;
        if g.column(x as f64, z as f64, &c).edge.get() < 26. { return Ref::NULL; }
        for q in g.chasms_near(x as f64, z as f64, 60.).iter() {
            if hypot(q[0] - x as f64, q[1] - z as f64) < q[2] + 40. { return Ref::NULL; }
        }
        let s: Ref<Site> = Site::new();
        s.x.set(x);
        s.z.set(z);
        s.key.set(Chunk::key(x, z));
        s.seed.set((g.N.hash(gx, gz, 760) * 4e9) as i64 as i32);
        let r: Ref<noise::Rng> = noise::Rng::new(s.seed.get());
        let k: f64 = r.next();
        s.type_.set(if k < 0.46 { Type::LAIR } else if k < 0.74 { Type::FORGE } else { Type::SAGE });
        s.name.set(cat!("Mount ", Town::st().FIRST[r.set_next(Town::st().FIRST.len())].clone()));
        let mut sum: f64 = 0.;
        let mut m: i32 = 0;
        for j in (-10..=10).step_by(2) {
            for i in (-10..=10).step_by(2) {
                if i * i + j * j <= 100 {
                    sum += g.column((x + i) as f64 + 0.5, (z + j) as f64 + 0.5, &c).h.get();
                    m += 1;
                }
            }
        }
        s.y.set((sum / m as f64).floor() as i32 - 1);
        s
    }
    /// One step uphill.
    pub fn step(g: &Ref<Gen>, p: &Arr<f64>, s: f64, h: f64, c: &Ref<gen_::Col>) -> f64 {
        let mut bx: f64 = p[0];
        let mut bz: f64 = p[1];
        let mut b: f64 = h;
        for i in 0..8 {
            let x: f64 = p[0] + hpcore::exact::cos(i as f64 * 0.7854) * s;
            let z: f64 = p[1] + hpcore::exact::sin(i as f64 * 0.7854) * s;
            let v: f64 = g.column(x, z, c).h.get();
            if v > b + 1e-6 {
                b = v;
                bx = x;
                bz = z;
            }
        }
        p.set(0, bx);
        p.set(1, bz);
        b
    }
    pub fn words(smith: i32) -> Str {
        let who: Str = Mob::st().NAMES[smith].clone();
        cat!(who, ", smith: A star came down on this mountain. I followed the light up, and it took me eleven years to learn how to hit it.\nThe blade is done. I am too old to carry it down. I have asked the four at the corners to wait with it, and stone is patient.\nIf you bring three pieces of star metal for the fire, the watchers will let you pass, for then you have paid what I paid. If you take without giving, they will ask you why.")
    }
    pub fn target(&self, x: i32, z: i32) -> f64 {
        let i: i32 = x - self.X0.get();
        let j: i32 = z - self.Z0.get();
        if i < 0 || j < 0 || i >= self.W.get() || j >= self.W.get() { self.top.get() as f64 } else { self.T.peek()[i + j * self.W.get()] }
    }
    /// Levels the top and lets it run out into the mountain, with the mountain's own roughness coming back towards the edge.
    pub fn shape(&self, R: i32) {
        self.W.set(R * 2 + 3);
        self.X0.set(self.site.x.get() - R - 1);
        self.Z0.set(self.site.z.get() - R - 1);
        self.T.set(Arr::<f64>::new(self.W.get() * self.W.get()));
        let nat: Arr<f64> = Arr::<f64>::new(self.W.get() * self.W.get());
        let amp: Arr<f64> = Arr::<f64>::new(self.W.get() * self.W.get());
        let N: Ref<Noise> = self.g.N.clone();
        {
            let mut j: i32 = 0;
            while j < self.W.get() {
                {
                    let mut i: i32 = 0;
                    while i < self.W.get() {
                        let x: f64 = (self.X0.get() + i) as f64 + 0.5;
                        let z: f64 = (self.Z0.get() + j) as f64 + 0.5;
                        let d: f64 = hypot(x - self.site.x.get() as f64 - 0.5, z - self.site.z.get() as f64 - 0.5);
                        let h: f64 = self.g.column(x, z, &self.c).h.get();
                        let k: f64 = Noise::ss((self.R0.get() - 1) as f64, self.R0.get() as f64 + 9.5, d + 1.4 * N.n2(x * 0.1, z * 0.1));
                        nat.set(i + j * self.W.get(), h);
                        amp.set(i + j * self.W.get(), self.c.mm.get() * 5.5 * k);
                        let mut t: f64 = self.top.get() as f64 + 0.25 * N.n2(x * 0.15, z * 0.15) + (h - self.top.get() as f64) * k;
                        if self.site.type_.get() == Type::LAIR && d < 7. {
                            let q: f64 = 1. - d / 6.4;
                            if q > 0. { t += min(1.9, q * 3.4) + 0.16 * N.n2(x * 0.5, z * 0.5); }
                        }
                        self.T.peek().set(i + j * self.W.get(), t);
                        i += 1;
                    }
                }
                j += 1;
            }
        }
        {
            let mut j: i32 = 1;
            while j < self.W.get() - 1 {
                {
                    let mut i: i32 = 1;
                    while i < self.W.get() - 1 {
                        'c1: {
                            let k: i32 = i + j * self.W.get();
                            let x: i32 = self.X0.get() + i;
                            let z: i32 = self.Z0.get() + j;
                            let sx: f64 = (self.T.peek()[k + 1] - self.T.peek()[k - 1]) * 0.5;
                            let sz: f64 = (self.T.peek()[k + self.W.get()] - self.T.peek()[k - self.W.get()]) * 0.5;
                            let s2: f64 = sx * sx + sz * sz;
                            let inv: f64 = 1. / (1. + min(36., s2)).sqrt();
                            let t: f64 = self.T.peek()[k];
                            let d: f64 = hypot((x - self.site.x.get()) as f64, (z - self.site.z.get()) as f64);
                            if d > self.R0.get() as f64 + 10.4 { break 'c1; }
                            let sl: f64 = s2.sqrt();
                            let A: f64 = amp[k] + min(1.2, max(0., sl - 0.7)) * 4. * Noise::ss(self.R0.get() as f64, self.R0.get() as f64 + 9.5, d);
                            self.g.column(x as f64 + 0.5, z as f64 + 0.5, &self.c);
                            let lo: i32 = max(self.vol.y0.get() as f64, min(nat[k] - 7., t - 6.)) as i32;
                            let hi: i32 = min((self.vol.y0.get() + self.vol.h.get() - 1) as f64, max(nat[k] + 7., t + 4.)) as i32;
                            let mut up: f64 = -1.;
                            let mut depth: i32 = 0;
                            for y in (lo..=hi).rev() {
                                let v: f64 = (t - y as f64 - 0.5 + A * self.g.over(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5)) * inv;
                                if v <= 0. {
                                    self.vol.rock(x, y, z, Blocks::AIR, v);
                                    up = v;
                                    depth = 0;
                                    continue;
                                }
                                let mut id: i32 = Blocks::STONE;
                                if self.site.type_.get() == Type::LAIR && d < 6.2 && y >= self.top.get() - 1 { id = Blocks::HOARD; } else if depth < 3 {
                                    let cov: i32 = self.g.cover(&self.c, inv, y as f64 + 0.5, x as f64, z as f64);
                                    let n: f64 = N.n2(x as f64 * 0.17 + 40., z as f64 * 0.17);
                                    id = if d < self.R0.get() as f64 + 1.5 {
                                        match self.site.type_.get() {
                                            Type::LAIR => { if n > 0.15 { Blocks::SLATE } else if n < -0.25 { Blocks::DIRT } else { Blocks::STONE } }
                                            Type::SAGE => { if depth == 0 { Blocks::GRASS } else { Blocks::DIRT } }
                                            _ => { if n > 0.2 { Blocks::SLATE } else { Blocks::STONE } }
                                        }
                                    } else if depth < (if cov == Blocks::SNOW { 2 } else { 1 }) { cov } else { Blocks::STONE };
                                }
                                self.vol.rock(x, y, z, id, v);
                                depth += 1;
                            }
                        }
                        i += 1;
                    }
                }
                j += 1;
            }
        }
    }
    pub fn floor(&self, x: i32, z: i32) -> i32 { (self.target(x, z) + 0.5).floor() as i32 }
    pub fn set(&self, x: i32, y: i32, z: i32, v: i32) { self.vol.set(self.site.x.get() + x, y, self.site.z.get() + z, v); }
    /// Something that stands on the natural ground.
    pub fn put(&self, x: i32, z: i32, v: i32) -> Arr<i32> {
        let y: i32 = self.floor(self.site.x.get() + x, self.site.z.get() + z);
        self.set(x, y, z, v);
        arr![self.site.x.get() + x, y, self.site.z.get() + z]
    }
    /// A tapering rod of round stone.
    pub fn rod(&self, x: f64, y: f64, z: f64, mut dx: f64, mut dy: f64, mut dz: f64, len: f64, r0: f64, r1: f64, id: i32) {
        let l: f64 = (dx * dx + dy * dy + dz * dz).sqrt();
        dx /= l;
        dy /= l;
        dz /= l;
        let e: f64 = max(r0, r1) + 1.3;
        let x0: i32 = (min(x, x + dx * len) - e).floor() as i32;
        let x1: i32 = (max(x, x + dx * len) + e).ceil() as i32;
        let y0: i32 = (min(y, y + dy * len) - e).floor() as i32;
        let y1: i32 = (max(y, y + dy * len) + e).ceil() as i32;
        let z0: i32 = (min(z, z + dz * len) - e).floor() as i32;
        let z1: i32 = (max(z, z + dz * len) + e).ceil() as i32;
        for k in z0..=z1 {
            for i in x0..=x1 {
                for j in y0..=y1 {
                    let px: f64 = i as f64 + 0.5 - x;
                    let py: f64 = j as f64 + 0.5 - y;
                    let pz: f64 = k as f64 + 0.5 - z;
                    let t: f64 = max(0., min(len, px * dx + py * dy + pz * dz));
                    let qx: f64 = px - dx * t;
                    let qy: f64 = py - dy * t;
                    let qz: f64 = pz - dz * t;
                    let d: f64 = r0 + (r1 - r0) * t / len - (qx * qx + qy * qy + qz * qz).sqrt() + 0.22 * self.g.N.n3(i as f64 * 0.4, j as f64 * 0.4,
                        k as f64 * 0.4);
                    if d <= -0.9 { continue; }
                    let q: i32 = self.vol.at(i, j, k);
                    if q < 0 { continue; }
                    let was: i32 = self.vol.v[q] as i32 & 0xffff;
                    if if was == Dungeon::NONE { d <= 0. } else { self.vol.r[q] as i32 == 0 || d * 127. <= self.vol.r[q] as f64 } { continue; }
                    self.vol.rock(i, j, k, if d > 0. { id } else { Blocks::AIR }, d);
                }
            }
        }
    }
    // ------------------------------------------------------------ a dragon's bed
    pub fn lair(&self) {
        let gap: f64 = self.r.next() * 6.283;
        for i in 0_i32..15 {
            let a: f64 = i as f64 * 0.4189 + self.r.next() * 0.2;
            let off: f64 = ieee_remainder(a - gap, 6.283).abs();
            if off < 0.52 || (off - 2.7).abs() < 0.24 { continue; }
            let d: f64 = self.R0.get() as f64 - 0.5 + self.r.next() * 2.;
            let x: f64 = self.site.x.get() as f64 + 0.5 + hpcore::exact::cos(a) * d;
            let z: f64 = self.site.z.get() as f64 + 0.5 + hpcore::exact::sin(a) * d;
            self.rod(x, self.target(x as i32, z as i32) - 2., z, hpcore::exact::cos(a) * 0.45, 1., hpcore::exact::sin(a) * 0.45, 6. + self.r.next() * 6., 1.7
                + self.r.next() * 0.6, 0.35, if self.r.next() < 0.4 { Blocks::SLATE } else { Blocks::STONE });
        }
        self.bed.set(arr![self.site.x.get() as f64 + 0.5, self.target(self.site.x.get(), self.site.z.get()) + 0.1, self.site.z.get() as f64 + 0.5]);
        let all: Arr<i32> = arr![Props::BONEPILE, Props::BONEPILE, Props::VASES, Props::RACK, Props::BONEPILE, Props::CRATE, Props::GOODS, Props::STATUE,
            Props::BARREL, Props::BONEPILE, Props::HARP, Props::SACKS];
        for i in 0..all.len() {
            let a: f64 = i as f64 * 0.5236 + self.r.next() * 0.3;
            let d: f64 = if i % 3 == 0 { 6.5 } else { 7.6 + self.r.next() * 3. };
            self.put(round(hpcore::exact::cos(a) * d) as i32, round(hpcore::exact::sin(a) * d) as i32, Props::at_3(all[i], self.r.set_next(4),
                self.r.set_next(16)));
        }
        let a: f64 = gap + PI;
        self.chest.set(self.put(round(hpcore::exact::cos(a) * 5.) as i32, round(hpcore::exact::sin(a) * 5.) as i32, Blocks::CHEST));
        self.put(round(hpcore::exact::cos(a + 0.5) * 5.) as i32, round(hpcore::exact::sin(a + 0.5) * 5.) as i32, Blocks::CHEST);
        self.put(round(hpcore::exact::cos(a - 0.5) * 5.4) as i32, round(hpcore::exact::sin(a - 0.5) * 5.4) as i32, Blocks::M_GOLD);
        self.put(round(hpcore::exact::cos(a - 0.9) * 5.) as i32, round(hpcore::exact::sin(a - 0.9) * 5.) as i32, Blocks::CHEST);
    }
    // ------------------------------------------------------------ the star forge
    pub fn forge(&self) {
        for z in -8_i32..=8 {
            for x in -8_i32..=8 {
                let d: f64 = hypot(x as f64, z as f64);
                if d > 8.3 { continue; }
                let id: i32 = if d < 1.6 { Blocks::RUNESTONE } else if d > 7.2 { Blocks::BR_SLATE } else if d > 3.6
                    && d < 4.6 { Blocks::BR_SLATE } else if (x == 0 || z == 0 || x.abs() == z.abs()) && d > 4. { Blocks::RUNESTONE } else { Blocks::MARBLE };
                for y in 1..=3 { self.set(x, self.top.get() - y, z, if y == 1 { id } else { Blocks::COBBLE }); }
                for y in 0..5 { self.set(x, self.top.get() + y, z, Blocks::AIR); }
            }
        }
        for i in 0..8 {
            let a: f64 = i as f64 * 0.7854 + 0.3927;
            let x: i32 = round(hpcore::exact::cos(a) * 7.6) as i32;
            let z: i32 = round(hpcore::exact::sin(a) * 7.6) as i32;
            let h: i32 = if i % 2 == 0 { 7 } else { 3 + self.r.set_next(3) };
            self.set(x, self.top.get(), z, Blocks::BR_SLATE);
            for y in 1..h { self.set(x, self.top.get() + y, z, Blueprint::sh(Blocks::BR_SLATE, Blocks::S_PILLAR)); }
            if h == 7 {
                self.set(x, self.top.get() + 7, z, Blocks::M_COPPER);
                self.set(x, self.top.get() + 8, z, Blocks::LAMP);
            }
        }
        for z in -1..=1 {
            for x in -1..=1 {
                self.set(x, self.top.get(), z, if x == 0 && z == 0 { Blocks::RUNESTONE } else { Blueprint::sh(Blocks::BR_SLATE, Blocks::S_SLAB) });
            }
        }
        self.set(0, self.top.get() + 1, 0, Props::at(Props::ALTAR, 3));
        self.altar.set(arr![self.site.x.get(), self.top.get() + 1, self.site.z.get()]);
        self.set(4, self.top.get(), 0, Props::at(Props::ANVIL, 0));
        self.set(4, self.top.get(), 2, Props::at(Props::GRINDSTONE, 0));
        self.set(-4, self.top.get(), -2, Blocks::FURNACE);
        self.set(-4, self.top.get(), -1, Props::at(Props::BRAZIER, 1));
        self.set(-4, self.top.get(), 1, Props::at(Props::LECTERN, 1));
        self.book.set(arr![self.site.x.get() - 4, self.top.get(), self.site.z.get() + 1]);
        self.set(0, self.top.get(), -5, Blocks::CHEST);
        self.chest.set(arr![self.site.x.get(), self.top.get(), self.site.z.get() - 5]);
        self.set(1, self.top.get(), -5, Props::at(Props::CRATE, 3));
        self.set(3, self.top.get(), -4, Props::at(Props::RACK, 3));
        for i in 0..4 {
            let x: i32 = if i < 2 { -5 } else { 5 };
            let mut z: i32 = if i % 2 == 0 { -3 } else { 3 };
            if i == 0 { z = -4; }
            self.set(x, self.top.get(), z, Blocks::BR_SLATE);
            self.posts.add(arr![(self.site.x.get() + x) as f64 + 0.5, (self.top.get() + 1) as f64, (self.site.z.get() + z) as f64 + 0.5,
                (-x as f64).atan2(-z as f64)]);
        }
        for i in 0..6 {
            let a: f64 = i as f64 * 1.05 + self.r.next() * 0.5;
            let d: f64 = self.R0.get() as f64 + self.r.next() * 2.;
            let x: f64 = self.site.x.get() as f64 + 0.5 + hpcore::exact::cos(a) * d;
            let z: f64 = self.site.z.get() as f64 + 0.5 + hpcore::exact::sin(a) * d;
            self.rod(x, self.target(x as i32, z as i32) - 1.4, z, hpcore::exact::cos(a) * 0.3, 1., hpcore::exact::sin(a) * 0.3, 2.4 + self.r.next() * 2.4, 1.3,
                0.5, if i % 2 == 0 { Blocks::STARMETAL } else { Blocks::SLATE });
        }
        self.page.set(Summit::words(self.r.set_next(Mob::st().NAMES.len())));
    }
    // ------------------------------------------------------------ the garden of the sage
    pub fn sage(&self) {
        // a pavilion with a floor of cherry wood and a roof whose corners point at the sky
        let bz: i32 = -4;
        for z in -3_i32..=3 {
            for x in -4_i32..=4 {
                self.set(x, self.top.get() - 1, bz + z, Blocks::COBBLE);
                self.set(x, self.top.get() - 2, bz + z, Blocks::COBBLE);
                for y in 0..5 { self.set(x, self.top.get() + y, bz + z, Blocks::AIR); }
                self.set(x, self.top.get(), bz + z, if x.abs() == 4 || z.abs() == 3 { Blueprint::sh(Blocks::BR_STONE,
                    Blocks::S_SLAB) } else { Blueprint::sh(Blocks::P_CHERRY, Blocks::S_SLAB) });
            }
        }
        for s in (-1..=1).step_by(2) {
            for z in (-2..=2).step_by(4) {
                for y in 0..4 {
                    self.set(s * 3, self.top.get() + y, bz + z, if y == 0 { Blocks::BR_STONE } else { Blueprint::sh(Blocks::LOG_CHERRY, Blocks::S_PILLAR) });
                }
            }
        }
        for x in -2_i32..=2 {
            for y in 0_i32..4 {
                self.set(x, self.top.get() + y, bz - 2, if y == 0 { Blocks::BR_STONE } else if y < 3 && x.abs() == 1 { Blueprint::sh(Blocks::GLASS,
                    Blocks::S_PANEL_X) } else if y == 3 { Blocks::LOG_CHERRY } else { Blocks::PLASTER });
            }
        }
        for s in (-1..=1).step_by(2) {
            for z in -1..=1 {
                self.set(s * 3, self.top.get() + 3, bz + z, Blocks::LOG_CHERRY);
                if z == 0 { self.set(s * 3, self.top.get() + 2, bz, Props::at_3(Props::BANNER, if s > 0 { 0 } else { 1 }, 6)); }
            }
        }
        for x in -2..=2 { self.set(x, self.top.get() + 3, bz + 2, Blocks::LOG_CHERRY); }
        let b: Ref<Blueprint> = Blueprint::new(&s!("roof"));
        Blueprint::hip(&b, -4, 4, -3, 3, 0, Blocks::ROOF_TEAL, true);
        for q in b.cells.look() { self.set(q[0], self.top.get() + 4 + q[1], bz + q[2], q[3]); }
        self.set(0, self.top.get() + 1, bz - 1, Props::at_3(Props::RUG, 3, 6));
        self.set(-2, self.top.get() + 1, bz, Props::at(Props::TABLE, 1));
        self.set(-2, self.top.get() + 1, bz - 1, Blocks::SHELF);
        self.set(2, self.top.get() + 1, bz - 1, Blocks::CHEST);
        self.chest.set(arr![self.site.x.get() + 2, self.top.get() + 1, self.site.z.get() + bz - 1]);
        self.set(2, self.top.get() + 2, bz + 2, Blocks::LANTERN);
        self.set(-2, self.top.get() + 2, bz + 2, Blocks::LANTERN);
        for s in (-1..=1).step_by(2) { self.set(s * 2, self.top.get() + 1, bz + 2, Blocks::AIR); }
        self.set(-2, self.top.get() + 2, bz + 2, Blocks::AIR);
        self.set(2, self.top.get() + 2, bz + 2, Blocks::AIR);
        // a place to sit at the edge, a bell for the wind, a path between stones
        self.altar.set(arr![self.site.x.get(), self.top.get(), self.site.z.get() + 8]);
        self.set(0, self.top.get(), 8, Props::at_3(Props::RUG, 3, 1));
        self.set(-5, self.top.get(), 3, Props::at(Props::BELL, 1));
        self.set(4, self.top.get(), 4, Props::at(Props::CAULDRON, 3));
        self.set(5, self.top.get(), 5, Props::at(Props::LOGPILE, 0));
        self.set(-5, self.top.get(), 6, Props::at(Props::LAMPPOST, 3));
        self.set(5, self.top.get(), 1, Props::at(Props::LAMPPOST, 3));
        for z in 0..=7 { self.set(if z & 2 == 0 { 0 } else { 1 }, self.top.get() - 1, z, Blocks::COBBLE); }
        self.posts.add(arr![self.site.x.get() as f64 + 0.5, self.top.get() as f64 + 0.1, self.site.z.get() as f64 + 8.5, 0.]);
        // a cherry tree that has no business blooming at this height
        let tx: i32 = -8;
        let tz: i32 = -1;
        let ty: i32 = self.floor(self.site.x.get() + tx, self.site.z.get() + tz);
        for y in -1..5 { self.set(tx + (if y > 2 { 1 } else { 0 }), ty + y, tz, Blocks::T_CHERRY); }
        for y in 3..=7 {
            for z in -3..=3 {
                for x in -3..=3 {
                    let d: f64 = ((x * x + z * z) as f64 + ((y - 5) * (y - 5)) as f64 * 2.2).sqrt();
                    let i: i32 = self.vol.at(self.site.x.get() + tx + 1 + x, ty + y, self.site.z.get() + tz + z);
                    if d < 3.3 + 0.5 * self.g.N.n3(x as f64 * 0.5, y as f64 * 0.5, z as f64 * 0.5) && i >= 0 && (self.vol.v[i] as i32 == Blocks::AIR
                        || self.vol.v[i] as i32 & 0xffff == Dungeon::NONE) { self.set(tx + 1 + x, ty + y, tz + z, Blocks::L_CHERRY); }
                }
            }
        }
        let grow: Arr<i32> = arr![Blocks::MOONBLOOM, Blocks::FL_BLUE, Blocks::FL_WHITE, Blocks::FERN, Blocks::FL_RED, Blocks::HEATHER, Blocks::TALLGRASS,
            Blocks::TALLGRASS, Blocks::FL_WHITE];
        for i in 0_i32..90 {
            let a: f64 = self.r.next() * 6.283;
            let d: f64 = 2. + self.r.next() * (self.R0.get() - 2) as f64;
            let x: i32 = round(hpcore::exact::cos(a) * d) as i32;
            let z: i32 = round(hpcore::exact::sin(a) * d) as i32;
            let y: i32 = self.floor(self.site.x.get() + x, self.site.z.get() + z);
            if x.abs() < 6 && z < 1 && z > -9 || x.abs() < 2 { continue; }
            let q: i32 = self.vol.at(self.site.x.get() + x, y, self.site.z.get() + z);
            let u: i32 = self.vol.at(self.site.x.get() + x, y - 1, self.site.z.get() + z);
            if q < 0 || u < 0 || self.vol.v[q] as i32 != Blocks::AIR || self.vol.v[u] as i32 != Blocks::GRASS { continue; }
            self.set(x, y, z, grow[self.r.set_next(grow.len())]);
        }
        for s in (-1..=1).step_by(2) {
            for y in 0..5 {
                self.set(s * 4, self.top.get() + y, 8, if y == 4 { Props::at_3(Props::PENNANT, 3,
                    if s < 0 { 1 } else { 3 }) } else { Blueprint::sh(Blocks::LOG_CHERRY, Blocks::S_FENCE) });
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Type(pub i16);
#[derive(Default)]
pub struct TypeData {
    pub label: Fin<Str>,
    pub about: Fin<Str>,
}
rt::kinds!(Type, TypeData, TypeStatics, "hp.Summit.Type", ["LAIR", "FORGE", "SAGE"]);
/// What all of `Type` share.
#[derive(Default)]
pub struct TypeStatics { pub all: rt::shared::Kinds<Type, TypeData>, }
static TYPE_STATICS: rt::shared::Statics<TypeStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Type {
    pub const LAIR: Type = Type(0);
    pub const FORGE: Type = Type(1);
    pub const SAGE: Type = Type(2);
    #[inline]
    pub fn st() -> &'static TypeStatics { TYPE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static TypeStatics) {
        st.all.make(3, Type);
        Type::LAIR.construct(&s!("Dragon's hoard"), &s!("A dragon sleeps on everything it ever took"));
        Type::FORGE.construct(&s!("Star forge"), &s!("Where metal from the sky was made into blades"));
        Type::SAGE.construct(&s!("Hermitage"), &s!("Somebody lives up here, and has put the kettle on"));
    }
    pub fn construct(self, l: &Str, a: &Str) {
        Fin::init(&self.label, l.clone());
        Fin::init(&self.about, a.clone());
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Site {
    pub x: Var<i32>,
    pub y: Var<i32>,
    pub z: Var<i32>,
    pub seed: Var<i32>,
    pub type_: Var<Type>,
    pub name: Var<Str>,
    pub key: Var<i64>,
}
impl rt::Obj for Site {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 395, name: "hp.Summit$Site", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.type_, to); }
}
#[allow(dead_code)]
impl Site {
    pub fn new() -> Ref<Site> {
        let it = Ref::<Site>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

