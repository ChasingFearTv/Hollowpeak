#[allow(unused_imports)]
use crate::prelude::*;

/// Finds a walkable way between two places: around walls, through doors, up steps, over the smooth ground, on the road
/// where there is one. The search is done in small portions so that it never holds up a frame.
#[derive(Default)]
#[repr(C)]
pub struct Route {
    /// The cells to walk through, each {x, floor height, z}; null until found.
    pub way: Var<List<Arr<f64>>>,
    pub done: Vol<bool>,
    pub at: Var<i32>,
    pub w: Fin<Ref<World>>,
    pub sx: Fin<i32>,
    pub sz: Fin<i32>,
    pub tx: Fin<i32>,
    pub tz: Fin<i32>,
    pub ty: Fin<f64>,
    pub seen: Fin<Map<i32, i32>>,
    pub n: Var<i32>,
    pub y: Var<Arr<f64>>,
    pub cost: Var<Arr<f64>>,
    pub cx: Var<Arr<i32>>,
    pub cz: Var<Arr<i32>>,
    pub from: Var<Arr<i32>>,
    pub shut: Var<Arr<bool>>,
    pub open: Fin<Ref<Heap<Arr<i64>>>>,
    pub best: Var<i32>,
    pub near: Var<f64>,
}
impl rt::Obj for Route {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 366, name: "hp.Route", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.way, to);
        rt::cycles::see(&self.w, to);
        rt::cycles::see(&self.seen, to);
        rt::cycles::see(&self.y, to);
        rt::cycles::see(&self.cost, to);
        rt::cycles::see(&self.cx, to);
        rt::cycles::see(&self.cz, to);
        rt::cycles::see(&self.from, to);
        rt::cycles::see(&self.shut, to);
        rt::cycles::see(&self.open, to);
    }
}
#[allow(dead_code)]
impl Route {
    pub const MAX: i32 = 16000;
    pub const SPAN: i32 = 250;
    pub fn new(w: &Ref<World>, x: f64, y0: f64, z: f64, to: &Arr<f64>) -> Ref<Route> {
        let it = Ref::<Route>::alloc(); it.construct(w, x, y0, z, to); it
    }
    pub fn construct(&self, w: &Ref<World>, x: f64, y0: f64, z: f64, to: &Arr<f64>) {
        Fin::init(&self.seen, Map::new());
        self.y.set(Arr::<f64>::new(512));
        self.cost.set(Arr::<f64>::new(512));
        self.cx.set(Arr::<i32>::new(512));
        self.cz.set(Arr::<i32>::new(512));
        self.from.set(Arr::<i32>::new(512));
        self.shut.set(Arr::<bool>::new(512));
        Fin::init(&self.open, Ref::new(Heap::by(|a: &Arr<i64>, b: &Arr<i64>| compare_l(a[0], b[0]))));
        self.near.set(1e9);
        Fin::init(&self.w, w.clone());
        Fin::init(&self.sx, x.floor() as i32);
        Fin::init(&self.sz, z.floor() as i32);
        Fin::init(&self.tx, to[0].floor() as i32);
        Fin::init(&self.tz, to[2].floor() as i32);
        Fin::init(&self.ty, to[1]);
        if (self.tx.get() - self.sx.get()).abs() >= Route::SPAN || (self.tz.get() - self.sz.get()).abs() >= Route::SPAN {
            self.done.set(true);
            return;
        }
        self.add(self.sx.get(), self.sz.get(), y0, 0., -1);
    }
    pub fn left(&self, x: i32, z: i32) -> f64 {
        let a: f64 = (x - self.tx.get()).abs() as f64;
        let b: f64 = (z - self.tz.get()).abs() as f64;
        (max(a, b) + 0.41 * min(a, b)) * 1.06
    }
    pub fn add(&self, x: i32, z: i32, h: f64, c: f64, f: i32) {
        let k: i32 = x - self.sx.get() + Route::SPAN | z - self.sz.get() + Route::SPAN << 9 | ((h + 0.3).floor() as i32 & 511) << 18;
        let o: Option<i32> = self.seen.get(&k);
        if !o.is_none() {
            if self.shut.peek()[o.unwrap_or_else(|| rt::shared::null())] || self.cost.peek()[o.unwrap_or_else(|| rt::shared::null())] <= c { return; }
            self.cost.peek().set(o.unwrap_or_else(|| rt::shared::null()), c);
            self.from.peek().set(o.unwrap_or_else(|| rt::shared::null()), f);
            self.y.peek().set(o.unwrap_or_else(|| rt::shared::null()), h);
            self.open.add(arr![((c + self.left(x, z)) * 1000.) as i64, o.unwrap_or_else(|| rt::shared::null()) as i64]);
            return;
        }
        if self.n.get() == self.y.peek().len() {
            let m: i32 = self.n.get() * 2;
            self.y.set(self.y.get().copy_of(m));
            self.cost.set(self.cost.get().copy_of(m));
            self.cx.set(self.cx.get().copy_of(m));
            self.cz.set(self.cz.get().copy_of(m));
            self.from.set(self.from.get().copy_of(m));
            self.shut.set(self.shut.get().copy_of(m));
        }
        self.y.peek().set(self.n.get(), h);
        self.cost.peek().set(self.n.get(), c);
        self.cx.peek().set(self.n.get(), x);
        self.cz.peek().set(self.n.get(), z);
        self.from.peek().set(self.n.get(), f);
        self.seen.put_quiet(k, self.n.get());
        self.open.add(arr![((c + self.left(x, z)) * 1000.) as i64, self.n.get() as i64]);
        let d: f64 = self.left(x, z) + (h - self.ty.get()).abs() * 0.5;
        if d < self.near.get() {
            self.near.set(d);
            self.best.set(self.n.get());
        }
        self.n.add(1);
    }
    pub fn solid(&self, x: f64, y: f64, z: f64) -> bool {
        self.w.solid_at(x, y, z) && (self.w.gates.is_empty() || !self.w.gates.contains(&Game::key(x.floor() as i32, y.floor() as i32, z.floor() as i32)))
    }
    /// Floor height one can step onto from height fy, or NaN.
    pub fn stand(&self, x: f64, z: f64, fy: f64) -> f64 {
        if self.solid(x, fy + 1.05, z) { return f64::NAN; }
        let mut h: f64 = f64::NAN;
        {
            let mut q: f64 = fy + 0.8;
            while q > fy - 1.4 {
                if self.solid(x, q, z) {
                    let mut a: f64 = q;
                    let mut b: f64 = q + 0.25;
                    for i in 0..3 {
                        let m: f64 = (a + b) / 2.;
                        if self.solid(x, m, z) { a = m; } else { b = m; }
                    }
                    h = b;
                    break;
                }
                q -= 0.25;
            }
        }
        if h != h || self.solid(x, h + 0.45, z) || self.solid(x, h + 1., z) || self.solid(x, h + 1.5, z) { return f64::NAN; }
        if self.w.id(x.floor() as i32, (h + 0.1).floor() as i32, z.floor() as i32) == Props::SPIKES { return f64::NAN; }
        let on: i32 = self.w.id(x.floor() as i32, (h - 0.06).floor() as i32, z.floor() as i32);
        if Props::is(on & 255) && h - (h - 0.06).floor() > 0.2 { return f64::NAN; }
        let v: i32 = self.w.get(x.floor() as i32, (h - 0.06).floor() as i32, z.floor() as i32);
        if v >> 8 & 127 == Blocks::S_FENCE && Blocks::st().KIND[v & 255] as i32 == Blocks::K_CUBE as i32 { return f64::NAN; }
        // nobody climbs over furniture or fences
        if Blocks::st().KIND[self.w.id(x.floor() as i32, (h + 0.2).floor() as i32, z.floor() as i32)] as i32 == Blocks::K_FLUID as i32 { f64::NAN } else { h }
    }
    /// Searches to the end; the world may change meanwhile, which at worst spoils this way.
    pub fn run(&self) {
        {
            let end = attempt(|| -> Flow<()> {
                if !self.done.get() && !self.w.S.is_null() && self.n.get() == 1 && self.rust() { return Flow::Return(()); }
                while !self.done.get() { self.step(Route::MAX); }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                Ok(Flow::Return(_)) => { return; }
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Runtime) => {
                    self.way.set(List::NULL);
                    self.done.set(true);
                }
                Err(e) => e.throw(),
            }
        }
    }
    /// The whole search in Rust; route.rs does the same: change both.
    pub fn rust(&self) -> bool {
        let g: Arr<i32> = Arr::<i32>::new(3 * self.w.gates.size() + 48);
        let mut k: i32 = 0;
        for c in self.w.gates.iter() {
            if k == g.len() { break; }
            let p: Arr<i32> = Game::at(c);
            g.set(rt::num::inc(&mut k), p[0]);
            g.set(rt::num::inc(&mut k), p[1]);
            g.set(rt::num::inc(&mut k), p[2]);
        }
        let o: Arr<f64> = self.w.S.route(&arr![self.sx.get() as f64 + 0.5, self.y.peek()[0], self.sz.get() as f64 + 0.5, self.tx.get() as f64 + 0.5,
            self.ty.get(), self.tz.get() as f64 + 0.5], &g.copy_of(k));
        if o.is_null() { return false; }
        if o.len() > 0 {
            let l: List<Arr<f64>> = List::new();
            for i in (0..o.len()).step_by(3) { l.add(arr![o[i], o[i + 1], o[i + 2]]); }
            self.way.set(l.clone());
        }
        self.done.set(true);
        true
    }
    /// Looks at some more cells; returns how many.
    pub fn step(&self, budget: i32) -> i32 {
        let mut used: i32 = 0;
        let h: Arr<f64> = Arr::<f64>::new(4);
        while !self.done.get() && used < budget {
            let t: Arr<i64> = self.open.poll();
            if t.is_null() || self.n.get() > Route::MAX {
                self.finish(self.best.get(), self.near.get() < 2.5);
                break;
            }
            let i: i32 = t[1] as i32;
            if self.shut.peek()[i] { continue; }
            self.shut.peek().set(i, true);
            used += 1;
            if self.cx.peek()[i] == self.tx.get() && self.cz.peek()[i] == self.tz.get() && (self.y.peek()[i] - self.ty.get()).abs() < 1.6 {
                self.finish(i, true);
                break;
            }
            for k in 0_i32..4 {
                let x: i32 = self.cx.peek()[i] + (if k == 0 { 1 } else if k == 1 { -1 } else { 0 });
                let z: i32 = self.cz.peek()[i] + (if k == 2 { 1 } else if k == 3 { -1 } else { 0 });
                h.set(k, if (x - self.sx.get()).abs() >= Route::SPAN || (z - self.sz.get()).abs() >= Route::SPAN || !self.w.ready(x as f64 + 0.5, z as f64
                    + 0.5) { f64::NAN } else { self.stand(x as f64 + 0.5, z as f64 + 0.5, self.y.peek()[i]) });
                if h[k] == h[k] {
                    self.add(x, z, h[k], self.cost.peek()[i] + self.price(x, z, h[k], self.y.peek()[i]) + (if h[k] - self.y.peek()[i] > 0.8
                        && self.solid((self.cx.peek()[i] + x) as f64 * 0.5 + 0.5 + (x - self.cx.peek()[i]) as f64 * 0.1, self.y.peek()[i] + 0.75,
                        (self.cz.peek()[i] + z) as f64 * 0.5 + 0.5 + (z - self.cz.peek()[i]) as f64 * 0.1) { 3 } else { 0 }) as f64, i);
                }
                // a jump, where steps lead up as well
            }
            for k in 0..4 {
                let a: i32 = k & 1;
                let b: i32 = 2 + (k >> 1);
                if h[a] != h[a] || h[b] != h[b] { continue; }
                let x: i32 = self.cx.peek()[i] + (if a == 0 { 1 } else { -1 });
                let z: i32 = self.cz.peek()[i] + (if b == 2 { 1 } else { -1 });
                let q: f64 = self.stand(x as f64 + 0.5, z as f64 + 0.5, self.y.peek()[i]);
                if q == q { self.add(x, z, q, self.cost.peek()[i] + 1.41 * self.price(x, z, q, self.y.peek()[i]), i); }
            }
        }
        used
    }
    /// For tests: why a search ended.
    pub fn note(&self) -> Str {
        cat!(self.n.get(), " cells seen, nearest was ", self.cx.peek()[self.best.get()] as f64 + 0.5, " ",
            round(self.y.peek()[self.best.get()] * 10.) as f64 / 10., " ", self.cz.peek()[self.best.get()] as f64 + 0.5)
    }
    pub fn price(&self, x: i32, z: i32, h: f64, from: f64) -> f64 {
        let v: i32 = self.w.id(x, (h - 0.3).floor() as i32, z);
        (if v == Blocks::PATH || v >= Blocks::P_OAK && v <= Blocks::PLASTER { 0.7 } else if v == Blocks::TILTH { 2. } else { 1.1 }) + (h - from).abs() * 1.4
    }
    pub fn finish(&self, i: i32, ok: bool) {
        if ok {
            let w: List<Arr<f64>> = List::new();
            {
                let mut k: i32 = i;
                while k >= 0 {
                    w.add(arr![self.cx.peek()[k] as f64 + 0.5, self.y.peek()[k], self.cz.peek()[k] as f64 + 0.5]);
                    k = self.from.peek()[k];
                }
            }
            w.reverse();
            self.way.set(w.clone());
        }
        self.open.clear();
        self.seen.clear();
        self.done.set(true);
    }
}

