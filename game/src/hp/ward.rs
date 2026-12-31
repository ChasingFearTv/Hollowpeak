#[allow(unused_imports)]
use crate::prelude::*;

/// The defences of a town: a fence, a palisade or a real wall with a walkway, towers and gatehouses. How strong they are
/// depends on what lives nearby. The line runs around every house and street, follows the ground, and opens at the
/// gates, where the roads leave. Fields may lie outside.
#[derive(Default)]
#[repr(C)]
pub struct Ward {
    /// 0 a fence, 1 a palisade or low wall, 2 a wall that can be walked on.
    pub level: Fin<i32>,
    pub gates: Fin<List<Ref<Gate>>>,
    /// Where guards stand: x, y, z, side they look to.
    pub posts: Fin<List<Arr<i32>>>,
    /// The way of the patrol along the inside.
    pub ring: Fin<List<Arr<f64>>>,
    pub t: Fin<Ref<Town>>,
    pub f: Fin<Ref<gen_::Feature>>,
    pub draw: Fin<Ref<Houses>>,
    pub r: Fin<Random>,
    pub s: Fin<Ref<houses::Style>>,
    pub need: Fin<Arr<f64>>,
    pub cx: Fin<f64>,
    pub cz: Fin<f64>,
    pub line: Var<List<Ref<P>>>,
    pub cells: Fin<Set<i64>>,
    pub ends: Fin<List<Arr<f64>>>,
    /// Towers, which are stamped over the wall.
    pub late: Fin<List<Ref<town::Lot>>>,
}
impl rt::Obj for Ward {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 425, name: "hp.Ward", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.gates, to);
        rt::cycles::see(&self.posts, to);
        rt::cycles::see(&self.ring, to);
        rt::cycles::see(&self.t, to);
        rt::cycles::see(&self.f, to);
        rt::cycles::see(&self.draw, to);
        rt::cycles::see(&self.r, to);
        rt::cycles::see(&self.s, to);
        rt::cycles::see(&self.need, to);
        rt::cycles::see(&self.line, to);
        rt::cycles::see(&self.cells, to);
        rt::cycles::see(&self.ends, to);
        rt::cycles::see(&self.late, to);
    }
}
/// What all of `Ward` share.
#[derive(Default)]
pub struct WardStatics { pub D: Fin<Arr<Arr<i32>>>, }
static WARD_STATICS: rt::shared::Statics<WardStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Ward {
    pub const DIRS: i32 = 72;
    #[inline]
    pub fn st() -> &'static WardStatics { WARD_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static WardStatics) { Fin::init(&st.D, arr![arr![-1, 0], arr![1, 0], arr![0, -1], arr![0, 1]]); }
    /// One that build/ward.rs has planned.
    pub fn new(t: &Ref<Town>, level: i32, n: &Ref<core::Numbers>) -> Ref<Ward> {
        let it = Ref::<Ward>::alloc(); it.construct(t, level, n); it
    }
    pub fn construct(&self, t: &Ref<Town>, level: i32, n: &Ref<core::Numbers>) {
        Fin::init(&self.gates, List::new());
        Fin::init(&self.posts, List::new());
        Fin::init(&self.ring, List::new());
        Fin::init(&self.need, Arr::<f64>::new(Ward::DIRS));
        self.line.set(List::new());
        Fin::init(&self.cells, Set::new());
        Fin::init(&self.ends, List::new());
        Fin::init(&self.late, List::new());
        Fin::init(&self.t, t.clone());
        Fin::init(&self.level, level);
        Fin::init(&self.f, Ref::NULL);
        Fin::init(&self.draw, Ref::NULL);
        Fin::init(&self.r, Random::NULL);
        Fin::init(&self.s, t.site.style.get());
        Fin::init(&self.cx, t.site.x.get() as f64 + 0.5);
        Fin::init(&self.cz, t.site.z.get() as f64 + 0.5);
        for k in (1..=n.i()).rev() {
            let g: Ref<Gate> = Gate::new();
            g.x.set(n.i());
            g.y.set(n.i());
            g.z.set(n.i());
            g.side.set(n.i());
            for i in (1..=n.i()).rev() { g.bars.add(n.set_i(4)); }
            self.gates.add(g.clone());
        }
        for k in (1..=n.i()).rev() { self.ring.add(n.set_d(3)); }
    }
    /// build/ward.rs does the same: change both.
    pub fn new_5(t: &Ref<Town>, f: &Ref<gen_::Feature>, draw: &Ref<Houses>, r: &Random, level: i32) -> Ref<Ward> {
        let it = Ref::<Ward>::alloc(); it.construct_5(t, f, draw, r, level); it
    }
    pub fn construct_5(&self, t: &Ref<Town>, f: &Ref<gen_::Feature>, draw: &Ref<Houses>, r: &Random, level: i32) {
        Fin::init(&self.gates, List::new());
        Fin::init(&self.posts, List::new());
        Fin::init(&self.ring, List::new());
        Fin::init(&self.need, Arr::<f64>::new(Ward::DIRS));
        self.line.set(List::new());
        Fin::init(&self.cells, Set::new());
        Fin::init(&self.ends, List::new());
        Fin::init(&self.late, List::new());
        Fin::init(&self.t, t.clone());
        Fin::init(&self.f, f.clone());
        Fin::init(&self.draw, draw.clone());
        Fin::init(&self.r, r.clone());
        Fin::init(&self.level, level);
        Fin::init(&self.s, t.site.style.get());
        Fin::init(&self.cx, t.site.x.get() as f64 + 0.5);
        Fin::init(&self.cz, t.site.z.get() as f64 + 0.5);
    }
    // ------------------------------------------------------------ the line
    pub fn include(&self, x: f64, z: f64, margin: f64) {
        let d: f64 = hypot(x - self.cx.get(), z - self.cz.get());
        let a: f64 = (z - self.cz.get()).atan2(x - self.cx.get());
        let w: f64 = (margin * 1.2).atan2(rt::names::max(d, 4.)) + 0.05;
        for i in 0_i32..Ward::DIRS {
            if Ward::turn((i * 2) as f64 * PI / Ward::DIRS as f64 - a).abs() < w { self.need.set(i, rt::names::max(self.need[i], d + margin)); }
        }
    }
    pub fn include_5(&self, x0: i32, z0: i32, x1: i32, z1: i32, m: f64) {
        for i in 0..=2 {
            for k in 0..=2 {
                self.include(x0 as f64 + ((x1 + 1 - x0) * i) as f64 / 2., z0 as f64 + ((z1 + 1 - z0) * k) as f64 / 2., m);
            }
        }
    }
    pub fn turn(a: f64) -> f64 { a - 2. * PI * round(a / (2. * PI)) as f64 }
    pub fn half(&self) -> i32 { if self.level.get() == 2 { 7 } else if self.level.get() == 1 { 5 } else { 3 } }
    /// Finds the line; roads are the main streets, the end of each is a wish for a gate.
    pub fn plan(&self, roads: &List<List<Arr<f64>>>, ways: &List<Arr<f64>>, fields: &List<Arr<i32>>) -> bool {
        let m: f64 = if self.level.get() == 2 { 7.5 } else { 5. };
        for l in self.t.lots.look() { self.include_5(l.x0.get(), l.z0.get(), l.x1.get(), l.z1.get(), m); }
        for p in ways.look() { self.include(p[0], p[1], 5.); }
        let in_: List<Arr<i32>> = List::new();
        let n: i32 = 8 + 2 * self.t.site.size.get();
        let a0: f64 = self.r.next_double() * PI * 2. / n as f64;
        for go in 0_i32..9 {
            let R: Arr<f64> = Arr::<f64>::new(n);
            let step: f64 = 2. * PI / n as f64;
            for i in 0_i32..n {
                let a: f64 = a0 + i as f64 * step;
                for k in 0_i32..Ward::DIRS {
                    let w: f64 = Ward::turn((k * 2) as f64 * PI / Ward::DIRS as f64 - a).abs();
                    if w < step * 0.75 {
                        R.set(i, rt::names::max(R[i], self.need[k] / hpcore::exact::cos(min(w, step * 0.5)) * (if w > step * 0.5 { 0.96 } else { 1. })));
                    }
                }
            }
            for k in 0..2 {
                for i in 0..n { R.set(i, rt::names::max(R[i], 0.80 * rt::names::max(R[(i + 1) % n], R[(i + n - 1) % n]))); }
            }
            let max: f64 = self.t.site.radius.get() + 27.;
            let v: List<Ref<P>> = List::new();
            for i in 0..n {
                let q: f64 = min(R[i], max);
                v.add(P::new(self.cx.get() + hpcore::exact::cos(a0 + i as f64 * step) * q, self.cz.get() + hpcore::exact::sin(a0 + i as f64 * step) * q,
                    false));
            }
            self.line.set(v.clone());
            self.gates.clear();
            let want: i32 = if self.level.get() == 0 && self.t.site.size.get() == 0 { 2 } else { 2 + self.t.site.size.get() };
            for o in roads.look() {
                if self.gates.size() < want {
                    let e: Arr<f64> = o.get(o.size() - 1);
                    self.gate((e[1] - self.cz.get()).atan2(e[0] - self.cx.get()));
                }
            }
            {
                let mut k: i32 = 0;
                while k < 24 && self.gates.is_empty() {
                    self.gate(k as f64 * 0.2618);
                    k += 1;
                }
            }
            if self.gates.is_empty() { return false; }
            // the line must not cut through a house; a field it would cut is taken in
            let mut again: bool = false;
            for l in self.t.lots.look() {
                if self.hits(l.x0.get(), l.z0.get(), l.x1.get(), l.z1.get(), if self.level.get() == 2 { 3. } else { 1.6 }) {
                    self.include_5(l.x0.get(), l.z0.get(), l.x1.get(), l.z1.get(), m + 3. + (go * 2) as f64);
                    again = true;
                }
            }
            for q in fields.iter() {
                if !in_.contains(&q) && self.hits(q[0], q[1], q[2], q[3], if self.level.get() == 2 { 3. } else { 1.6 }) {
                    self.include_5(q[0], q[1], q[2], q[3], m);
                    in_.add(q.clone());
                    again = true;
                } else if in_.contains(&q) && self.hits(q[0], q[1], q[2], q[3], 1.2) {
                    self.include_5(q[0], q[1], q[2], q[3], m + 3. + (go * 2) as f64);
                    again = true;
                }
            }
            if !again { return true; }
        }
        true
    }
    pub fn hits(&self, x0: i32, z0: i32, x1: i32, z1: i32, m: f64) -> bool {
        {
            let mut i: i32 = 0;
            while i < self.line.peek().size() {
                let a: Ref<P> = self.line.peek().get(i);
                let b: Ref<P> = self.line.peek().get((i + 1) % self.line.peek().size());
                let l: f64 = hypot(b.x - a.x, b.z - a.z);
                {
                    let mut d: f64 = 0.;
                    while d < l {
                        let x: f64 = a.x + (b.x - a.x) * d / l;
                        let z: f64 = a.z + (b.z - a.z) * d / l;
                        if x > x0 as f64 - m && x < (x1 + 1) as f64 + m && z > z0 as f64 - m && z < (z1 + 1) as f64 + m { return true; }
                        d += 1.;
                    }
                }
                i += 1;
            }
        }
        false
    }
    /// Opens the line where a direction crosses it, if the ground there is good enough.
    pub fn gate(&self, want: f64) {
        for off in arr![0., 0.09, -0.09, 0.18, -0.18, 0.28, -0.28].iter() {
            let a: f64 = want + off;
            let ux: f64 = hpcore::exact::cos(a);
            let uz: f64 = hpcore::exact::sin(a);
            let mut d: f64 = 0.;
            {
                let mut i: i32 = 0;
                while i < self.line.peek().size() {
                    'c1: {
                        let p: Ref<P> = self.line.peek().get(i);
                        let q: Ref<P> = self.line.peek().get((i + 1) % self.line.peek().size());
                        let ex: f64 = q.x - p.x;
                        let ez: f64 = q.z - p.z;
                        let det: f64 = ux * ez - uz * ex;
                        if det.abs() < 1e-6 { break 'c1; }
                        let k: f64 = ((p.x - self.cx.get()) * ez - (p.z - self.cz.get()) * ex) / det;
                        let w: f64 = ((p.x - self.cx.get()) * uz - (p.z - self.cz.get()) * ux) / det;
                        if k > 0. && w >= 0. && w <= 1. {
                            if p.gate { d = -1.; } else if d == 0. { d = k; }
                        }
                    }
                    i += 1;
                }
            }
            if d <= 0. { continue; }
            let mut near: bool = false;
            for g in self.gates.look() {
                near |= Ward::turn((g.z.get() as f64 + 0.5 - self.cz.get()).atan2(g.x.get() as f64 + 0.5 - self.cx.get()) - a).abs() < 0.85;
            }
            if near { continue; }
            let side: i32 = if ux.abs() > uz.abs() { if ux > 0. { 1 } else { 0 } } else if uz > 0. { 3 } else { 2 };
            let h: i32 = self.half();
            let x: i32 = (self.cx.get() + ux * d).floor() as i32;
            let z: i32 = (self.cz.get() + uz * d).floor() as i32;
            let px: i32 = if side < 2 { 0 } else { 1 };
            let pz: i32 = if side < 2 { 1 } else { 0 };
            let mut lo: f64 = 1e9;
            let mut hi: f64 = -1e9;
            let mut wet: bool = false;
            for i in -1..=1 {
                for k in -1..=2 {
                    let q: Arr<f64> = self.t.at(x + px * i * h + Ward::st().D[side][0] * k * 3, z + pz * i * h + Ward::st().D[side][1] * k * 3);
                    lo = min(lo, q[0]);
                    hi = rt::names::max(hi, q[0]);
                    wet |= q[0] < Blocks::SEA as f64 + 1.2 || q[1] < 4.;
                }
            }
            if wet || hi - lo > (if self.level.get() == 2 { 3.6 } else { 2.8 }) { continue; }
            let g: Ref<Gate> = Gate::new();
            g.x.set(x);
            g.z.set(z);
            g.side.set(side);
            g.y.set(((lo + hi) / 2. * 0.4 + self.t.h(x as f64, z as f64) * 0.6 - 0.5).floor() as i32 + 1);
            self.gates.add(g.clone());
            // a straight piece across the road takes the place of the corners around it
            let R: f64 = d;
            let w: f64 = hpcore::exact::asin(min(0.95, (h + 5) as f64 / R));
            let v: List<Ref<P>> = List::new();
            let mut ax: f64 = x as f64 + 0.5 - (px * h) as f64;
            let mut az: f64 = z as f64 + 0.5 - (pz * h) as f64;
            let mut bx: f64 = x as f64 + 0.5 + (px * h) as f64;
            let mut bz: f64 = z as f64 + 0.5 + (pz * h) as f64;
            let swap: bool = Ward::turn((az - self.cz.get()).atan2(ax - self.cx.get()) - (bz - self.cz.get()).atan2(bx - self.cx.get())) > 0.;
            if swap {
                let mut q: f64 = ax;
                ax = bx;
                bx = q;
                q = az;
                az = bz;
                bz = q;
            }
            for p in self.line.get().iter() {
                if p.gate || self.is_end(&p) || Ward::turn((p.z - self.cz.get()).atan2(p.x - self.cx.get()) - a).abs() > w { v.add(p.clone()); }
            }
            v.add(P::new(ax, az, true));
            v.add(P::new(bx, bz, false));
            self.ends.add(arr![bx, bz]);
            v.sort(|p: &Ref<P>, q: &Ref<P>| compare(Ward::turn((p.z - self.cz.get()).atan2(p.x - self.cx.get())),
                Ward::turn((q.z - self.cz.get()).atan2(q.x - self.cx.get()))));
            self.line.set(v.clone());
            return;
        }
    }
    pub fn is_end(&self, p: &Ref<P>) -> bool {
        for e in self.ends.look() {
            if e[0] == p.x && e[1] == p.z { return true; }
        }
        false
    }
    // ------------------------------------------------------------ building it
    /// Gatehouses first, so that lamps and trees keep away; returns the way out of each gate.
    pub fn gatehouses(&self) -> List<Arr<f64>> {
        let out: List<Arr<f64>> = List::new();
        for g in self.gates.look() {
            let turns: i32 = arr![1, 3, 2, 0][g.side.get()];
            let p: Ref<houses::Plan> = self.draw.gate(self.level.get()).turned(turns);
            let l: Ref<town::Lot> = town::Lot::new();
            l.p.set(p.clone());
            l.x.set(g.x.get());
            l.y.set(g.y.get());
            l.z.set(g.z.get());
            l.x0.set(g.x.get() + p.x0.get());
            l.x1.set(g.x.get() + p.x1.get());
            l.z0.set(g.z.get() + p.z0.get());
            l.z1.set(g.z.get() + p.z1.get());
            self.t.lots.add(l.clone());
            for q in p.bars.iter() { g.bars.add(arr![g.x.get() + q[0], g.y.get() + q[1], g.z.get() + q[2], q[3]]); }
            let dx: i32 = Ward::st().D[g.side.get()][0];
            let dz: i32 = Ward::st().D[g.side.get()][1];
            let off: i32 = 3;
            let front: i32 = if self.level.get() == 2 { 4 } else { 2 };
            for k in 0..2 {
                let o: i32 = if k == 0 { off } else { -off };
                let x: i32 = g.x.get() + dx * front + dz * o;
                let z: i32 = g.z.get() + dz * front + dx * o;
                self.posts.insert(if k == 0 { self.gates.index_of(g) } else { self.posts.size() }, arr![x, self.t.floor(x as f64, z as f64), z, g.side.get()]);
            }
            out.add(arr![g.x.get() as f64 + 0.5 - (dx * 4) as f64, g.z.get() as f64 + 0.5 - (dz * 4) as f64, g.x.get() as f64 + 0.5 + (dx * 22) as f64,
                g.z.get() as f64 + 0.5 + (dz * 22) as f64]);
        }
        out
    }
    pub fn on(&self, x: i32, z: i32) -> bool { self.cells.contains(&Settle::key(x, z)) }
    pub fn stone(&self, a: i32, b: i32, x: i32, y: i32, z: i32) -> i32 {
        let q: f64 = self.t.gen_().N.hash(x * 31 + y * 7, z * 17 + y, 811);
        if q < 0.80 { a } else { b }
    }
    pub fn build(&self) {
        let n: i32 = self.line.peek().size();
        let from: Arr<f64> = Arr::<f64>::new(n + 1);
        for i in 0..n {
            let a: Ref<P> = self.line.peek().get(i);
            let b: Ref<P> = self.line.peek().get((i + 1) % n);
            from.set(i + 1, from[i] + hypot(b.x - a.x, b.z - a.z));
        }
        let len: i32 = from[n].ceil() as i32 + 1;
        let high: i32 = if self.level.get() == 2 { 5 } else if self.level.get() == 1 { 3 } else { 1 };
        let top: Arr<i32> = Arr::<i32>::new(len);
        let ground: Arr<i32> = Arr::<i32>::new(len);
        {
            let mut k: i32 = 0;
            let mut i: i32 = 0;
            while k < len {
                while i < n - 1 && from[i + 1] < k as f64 { i += 1; }
                let a: Ref<P> = self.line.peek().get(i);
                let b: Ref<P> = self.line.peek().get((i + 1) % n);
                let u: f64 = min(1., (k as f64 - from[i]) / rt::names::max(1e-6, from[i + 1] - from[i]));
                ground.set(k, self.t.floor(a.x + (b.x - a.x) * u, a.z + (b.z - a.z) * u));
                k += 1;
            }
        }
        for k in 0..len {
            let mut m: i32 = 0;
            for j in -2..=2 { m = rt::names::max(m, ground[floor_mod(k + j, len)]); }
            top.set(k, m + high);
        }
        if self.level.get() > 0 {
            for q in 0..2 {
                for k in 0..len * 2 { top.set(k % len, rt::names::max(top[k % len], top[floor_mod(k - 1, len)] - 1)); }
                for k in (1..=len * 2).rev() { top.set(k % len, rt::names::max(top[k % len], top[(k + 1) % len] - 1)); }
            }
        }
        let id: Arr<i32> = match self.s.town.as_str() {
            "stone town" => { arr![Blocks::BR_SLATE, Blocks::BR_STONE] }
            "oasis town" => { arr![Blocks::BR_SAND, Blocks::BR_CLAY] }
            "garden town" => { arr![Blocks::PLASTER, Blocks::PLASTER] }
            "reed village" | "elder grove" => { arr![Blocks::BR_MOSSY, Blocks::COBBLE] }
            "camp" => { arr![Blocks::BR_CLAY, Blocks::BR_SAND] }
            "timber hold" => { arr![Blocks::COBBLE, Blocks::BR_SLATE] }
            _ => { arr![Blocks::BR_STONE, Blocks::COBBLE] }
        };
        let garden: bool = self.s == Houses::st().BLOSSOM;
        let masonry: bool = self.level.get() == 2 || garden || self.s == Houses::st().HILL || self.s == Houses::st().DESERT;
        let reeds: bool = self.s == Houses::st().FEN;
        let log: i32 = if self.s == Houses::st().PINE { Blocks::LOG_PINE } else if self.s == Houses::st().GROVE { Blocks::LOG_BIRCH } else if reeds { Blocks::LOG_PALM } else { Blocks::LOG_OAK };
        let wide: f64 = if self.level.get() == 2 && !garden { 1.75 } else { 0.72 };
        let reach: f64 = if self.level.get() == 2 && !garden { 2.75 } else if garden { 1.5 } else if self.level.get() == 1 && !masonry
            && !reeds { 2.3 } else { 0.72 };
        let lit: Set<i32> = Set::new();
        let mut x0: i32 = 1_i32 << 30;
        let mut x1: i32 = -x0;
        let mut z0: i32 = x0;
        let mut z1: i32 = -x0;
        for p in self.line.peek().look() {
            x0 = min(x0, p.x as i32);
            x1 = rt::names::max(x1, p.x as i32);
            z0 = min(z0, p.z as i32);
            z1 = rt::names::max(z1, p.z as i32);
        }
        let body: Map<i64, Arr<i32>> = Map::new();
        let skin: List<Arr<i32>> = List::new();
        for z in z0 - 4..=z1 + 4 {
            for x in x0 - 4..=x1 + 4 {
                let mut best: f64 = 1e9;
                let mut at: f64 = 0.;
                let mut seg: i32 = 0;
                let X: f64 = x as f64 + 0.5;
                let Z: f64 = z as f64 + 0.5;
                for i in 0..n {
                    let a: Ref<P> = self.line.peek().get(i);
                    let b: Ref<P> = self.line.peek().get((i + 1) % n);
                    let ex: f64 = b.x - a.x;
                    let ez: f64 = b.z - a.z;
                    let l: f64 = ex * ex + ez * ez;
                    let u: f64 = if l < 1e-6 { 0. } else { rt::names::max(0., min(1., ((X - a.x) * ex + (Z - a.z) * ez) / l)) };
                    let d: f64 = hypot(a.x + ex * u - X, a.z + ez * u - Z);
                    if d < best {
                        best = d;
                        at = from[i] + u * l.sqrt();
                        seg = i;
                    }
                }
                if best > reach || self.line.peek().at(seg).gate { continue; }
                let a: Ref<P> = self.line.peek().get(seg);
                let b: Ref<P> = self.line.peek().get((seg + 1) % n);
                let ex: f64 = b.x - a.x;
                let ez: f64 = b.z - a.z;
                let out: bool = (ex * (Z - a.z) - ez * (X - a.x)) * (ex * (self.cz.get() - a.z) - ez * (self.cx.get() - a.x)) < 0.;
                let k: i32 = at as i32 % len;
                let T: i32 = top[k];
                let gy: i32 = self.t.floor(X, Z);
                let c: Arr<f64> = self.t.at(x, z);
                if c[0] < Blocks::SEA as f64 + 0.8 || c[1] < 1. { continue; }
                let axis: i32 = if ez.abs() > ex.abs() { 0 } else { 2 };
                let side: i32 = axis + (if ((if axis == 0 { self.cx.get() - X } else { self.cz.get() - Z }) > 0.) == out { 0 } else { 1 });
                // side the outer or inner face looks to
                if best > wide && !masonry {
                    // sharp things before the palisade, so that whoever comes at night has to come to the gate
                    if out && best > 1.5 && k % 13 > 7 && k > 4 && k < len - 5 { self.f.add(x, gy, z, Props::at(Props::SPIKES, side), 0); }
                    continue;
                }
                if best > wide {
                    if garden {
                        self.f.add(x, T, z, Blueprint::sh(Blocks::ROOF_TEAL, Blocks::S_SLAB), 0);
                        continue;
                    }
                    if out && k % 11 < 2 && k > 2 && k < len - 3 {
                        for y in gy - 2..T - 2 { self.f.add(x, y, z, self.stone(id[0], id[1], x, y, z), 0); }
                        self.f.add(x, T - 2, z, Blueprint::sh(id[0], Blocks::S_SLOPE + (side ^ 1)), 0);
                        body.put_quiet(Settle::key(x, z), arr![gy, T - 2]);
                        self.cells.add(Settle::key(x, z));
                    } else { skin.add(arr![x, z, gy, T, k, if out { 1 } else { 0 }]); }
                    continue;
                }
                self.cells.add(Settle::key(x, z));
                body.put_quiet(Settle::key(x, z), arr![gy, T]);
                if masonry {
                    for y in gy - 2..T {
                        self.f.add(x, y, z, if garden { if y < gy + 1 { Blocks::BR_STONE } else { Blocks::PLASTER } } else if y < gy + 1 { self.stone(id[1],
                            id[0], x, y, z) } else { self.stone(id[0], id[1], x, y, z) }, 0);
                    }
                    if garden {
                        self.f.add(x, T, z, Blocks::ROOF_TEAL, 0);
                        self.f.add(x, T + 1, z, Blueprint::sh(Blocks::ROOF_TEAL, Blocks::S_SLAB), 0);
                    } else if self.level.get() == 2 {
                        if out && best > 0.75 {
                            self.f.add(x, T, z, id[0], 0);
                            if k / 2 % 2 == 0 { self.f.add(x, T + 1, z, id[0], 0); }
                        } else {
                            self.f.add(x, T, z, Blocks::AIR, 0);
                            self.f.add(x, T + 1, z, Blocks::AIR, 0);
                        }
                    } else if self.s == Houses::st().DESERT && self.level.get() == 1 {
                        if k / 2 % 2 == 0 { self.f.add(x, T, z, id[0], 0); } else { self.f.add(x, T, z, Blueprint::sh(id[1], Blocks::S_SLAB), 0); }
                    } else { self.f.add(x, T, z, Blueprint::sh(id[1], Blocks::S_SLAB), 0); }
                } else {
                    let post: bool = k % 7 == 0;
                    for y in gy - 2..gy { self.f.add(x, y, z, Blocks::COBBLE, 0); }
                    if self.level.get() == 0 && !reeds {
                        self.f.add(x, gy, z, Blueprint::sh(log, Blocks::S_FENCE), 0);
                        if k % 14 == 7 && lit.add(k / 14) { self.f.add(x, gy + 1, z, Blocks::LANTERN, 0); }
                        continue;
                    }
                    let h: i32 = T + (if self.level.get() > 0 && self.t.gen_().N.hash(x, z, 812) < 0.3 { 1 } else { 0 });
                    for y in gy..h {
                        self.f.add(x, y, z, if post && reeds { Blueprint::sh(log, Blocks::S_PILLAR) } else if reeds { Props::at(Props::REEDWALL,
                            3) } else { Props::at(Props::PALISADE, 3) }, 0);
                    }
                    if !reeds { self.f.add(x, h, z, Props::at(Props::PALISADE_TOP, 3), 0); }
                }
            }
        }
        // lamps on the inside, ivy on the old stones
        for q in skin.iter() {
            for d in 0..4 {
                let w: Arr<i32> = body.get(&Settle::key(q[0] - Ward::st().D[d][0], q[1] - Ward::st().D[d][1]));
                if w.is_null() || body.contains_key(&Settle::key(q[0], q[1])) { continue; }
                let k: i32 = q[4];
                if q[5] == 0 && k % 13 == 6 && lit.add(k / 13) { self.f.add(q[0], q[2] + 2, q[1], Props::at(Props::WALL_LAMP, d),
                    0); } else if self.s != Houses::st().DESERT && self.s != Houses::st().STEPPE {
                    let v: f64 = self.t.gen_().N.n2(q[0] as f64 * 0.11 + 40., q[1] as f64 * 0.11);
                    let h: f64 = (v - (if self.s == Houses::st().GROVE || self.s == Houses::st().FEN { -0.05 } else { 0.22 })) * 9.;
                    {
                        let mut y: i32 = q[2];
                        while (y as f64) < min(q[2] as f64 + h, w[1] as f64) {
                            self.f.add(q[0], y, q[1], Props::at(Props::IVY, d), 0);
                            y += 1;
                        }
                    }
                }
                break;
            }
        }
        // towers and the patrol's way
        for i in 0_i32..n {
            let p: Ref<P> = self.line.peek().get(i);
            let l: f64 = from[i + 1] - from[i];
            if !p.gate {
                {
                    let mut d: f64 = 0.;
                    while d < l {
                        let b: Ref<P> = self.line.peek().get((i + 1) % n);
                        let mut x: f64 = p.x + (b.x - p.x) * d / l;
                        let mut z: f64 = p.z + (b.z - p.z) * d / l;
                        let q: f64 = hypot(x - self.cx.get(), z - self.cz.get());
                        let in_: f64 = (if self.level.get() == 2 { 6 } else { 4 }) as f64;
                        x += (self.cx.get() - x) / q * in_;
                        z += (self.cz.get() - z) / q * in_;
                        if !self.t.overlaps(x.floor() as i32, z.floor() as i32, x.floor() as i32, z.floor() as i32, 0.) && self.t.at(x.floor() as i32,
                            z.floor() as i32)[0] > (Blocks::SEA + 1) as f64 { self.ring.add(arr![x, self.t.h(x, z), z]); }
                        d += 13.;
                    }
                }
            }
            let mut near: bool = p.gate || self.is_end(&p);
            for g in self.gates.look() { near |= hypot(g.x.get() as f64 - p.x, g.z.get() as f64 - p.z) < 14.; }
            if near || self.level.get() == 0 || self.level.get() == 1 && i % 2 == 1 { continue; }
            let x: i32 = p.x.floor() as i32;
            let z: i32 = p.z.floor() as i32;
            let gy: i32 = self.t.floor(x as f64, z as f64);
            if self.t.at(x, z)[0] < Blocks::SEA as f64 + 1.5 || self.t.at(x, z)[1] < 4. || self.t.overlaps(x - 3, z - 3, x + 3, z + 3, 0.) { continue; }
            let mut o: Ref<houses::Plan> = self.draw.turret(self.level.get(), rt::names::max(4, top[from[i] as i32 % len] - gy));
            let in_: i32 = if (self.cx.get() - x as f64).abs() > (self.cz.get() - z as f64).abs() { if self.cx.get() > x as f64 { 3 } else { 1 } } else if self.cz.get() > z as f64 { 0 } else { 2 };
            o = o.turned(in_);
            let q: Ref<town::Lot> = town::Lot::new();
            q.p.set(o.clone());
            q.x.set(x);
            q.y.set(gy);
            q.z.set(z);
            q.x0.set(x - 3);
            q.x1.set(x + 3);
            q.z0.set(z - 3);
            q.z1.set(z + 3);
            self.t.lots.add(q.clone());
            self.late.add(q.clone());
        }
        for k in self.cells.iter() { self.f.busy((k >> 32) as i32 - 3, k as i32 - 3, (k >> 32) as i32 + 3, k as i32 + 3); }
    }
}

/// An opening for a road. side is the way out (0 -x, 1 +x, 2 -z, 3 +z); bars are the cells that close it at night.
#[derive(Default)]
#[repr(C)]
pub struct Gate {
    pub x: Var<i32>,
    pub y: Var<i32>,
    pub z: Var<i32>,
    pub side: Var<i32>,
    pub bars: Fin<List<Arr<i32>>>,
}
impl rt::Obj for Gate {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 426, name: "hp.Ward$Gate", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.bars, to); }
}
#[allow(dead_code)]
impl Gate {
    pub fn new() -> Ref<Gate> {
        let it = Ref::<Gate>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { Fin::init(&self.bars, List::new()); }
}

#[derive(Default)]
#[repr(C)]
pub struct P {
    pub x: f64,
    pub z: f64,
    pub gate: bool,
}
impl rt::Obj for P {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 427, name: "hp.Ward$P", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.x, &o.x) && rt::Key::same(&self.z, &o.z) && rt::Key::same(&self.gate, &o.gate))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.x)), rt::Key::hash(&self.z)), rt::Key::hash(&self.gate)))
    }
}
#[allow(dead_code)]
impl P { pub fn new(x: f64, z: f64, gate: bool) -> Ref<P> { Ref::new(P { x, z, gate }) } }

