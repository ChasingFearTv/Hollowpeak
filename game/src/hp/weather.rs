#[allow(unused_imports)]
use crate::prelude::*;

/// Clouds, haze and mist that change from day to day, spray around waterfalls, and how loud the water nearby is.
#[derive(Default)]
#[repr(C)]
pub struct Weather {
    pub w: Fin<Ref<World>>,
    pub R: Fin<Ref<Renderer>>,
    pub N: Fin<Ref<Noise>>,
    pub ready: Vol<Arr<f32>>,
    /// What the waters hold at the same places.
    pub tints: Vol<Arr<i8>>,
    pub rx: Vol<f64>,
    pub rz: Vol<f64>,
    pub ax: Var<f64>,
    pub az: Var<f64>,
    pub busy: Vol<bool>,
    pub falls: Fin<List<Arr<f32>>>,
    pub fall_t: Var<f64>,
    /// 0 to 1: roar of nearby waterfalls and murmur of nearby rivers and shores.
    pub roar: Var<f64>,
    pub murmur: Var<f64>,
    pub nearest: Var<Arr<f64>>,
    /// A waterfall inside a cavern the hero is in, told like those of a chunk, or null.
    pub deep: Var<Arr<f32>>,
    pub rnd: Fin<Random>,
    pub drop_t: Var<f64>,
}
impl rt::Obj for Weather {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 433, name: "hp.Weather", above: &[] };
    const WATCHED: bool = true;
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.w, to);
        rt::cycles::see(&self.R, to);
        rt::cycles::see(&self.N, to);
        self.ready.see(to);
        self.tints.see(to);
        rt::cycles::see(&self.falls, to);
        rt::cycles::see(&self.nearest, to);
        rt::cycles::see(&self.deep, to);
        rt::cycles::see(&self.rnd, to);
    }
}
#[allow(dead_code)]
impl Weather {
    pub const STEP: f64 = 24.;
    pub const SIZE: f64 = Renderer::MIST as f64 * Weather::STEP;
    pub fn new(w: &Ref<World>, R: &Ref<Renderer>) -> Ref<Weather> {
        let it = Ref::<Weather>::alloc(); it.construct(w, R); it
    }
    pub fn construct(&self, w: &Ref<World>, R: &Ref<Renderer>) {
        self.ax.set(1e9);
        Fin::init(&self.falls, List::new());
        Fin::init(&self.rnd, Random::new(3));
        Fin::init(&self.w, w.clone());
        Fin::init(&self.R, R.clone());
        Fin::init(&self.N, w.main.N.clone());
    }
    pub fn wave(&self, t: f64, s: i32) -> f64 { self.N.n2(t, s as f64 * 17.3) * 1.5 }
    /// days: days since the world began, with the time of day as fraction.
    pub fn update(&self, days: f64, dt: f64) {
        let s: Ref<Sky> = self.R.sky.clone();
        let c: Ref<Camera> = self.R.cam.clone();
        let L: Lands = self.w.shared.style.get();
        let time: f64 = days - days.floor();
        let a: f64 = self.wave(days * 2.3, 1);
        let b: f64 = self.wave(days * 1.1, 2);
        let dawn: f64 = (-Weather::sq((time - 0.275) / 0.055)).exp();
        let dusk: f64 = (-Weather::sq((time - 0.775) / 0.05)).exp();
        let night: f64 = 1. - Noise::ss(0.10, 0.24, min(time, 1. - time));
        let foggy: f64 = Noise::clamp(0.75 + b * 1.1, 0.15, 1.7);
        s.cloud_cover.set(Noise::clamp(0.45 + L.cloud.get() + a * 0.30, 0.08, 0.88) as f32);
        s.cirrus.set(Noise::clamp(0.45 + self.wave(days * 1.7, 3) * 0.7, 0., 0.9) as f32);
        s.haze.set((3.2e-5 * L.haze.get() * Noise::clamp(1. + 0.5 * self.wave(days * 1.3, 4) + dawn * 0.5 + dusk * 0.3, 0.5, 2.2)) as f32);
        s.mist.set((0.0011 + L.mist.get() * foggy * (0.030 * dawn + 0.008 * dusk + 0.010 * night)) as f32);
        s.mist_height.set((6. + 7. * dawn + 3. * night) as f32);
        s.rays.set((3.6e-4 * (1. + 1.6 * dawn + 1.2 * dusk)) as f32);
        self.mist_map(c.x.get(), c.z.get());
        self.spray(&c, dt);
    }
    pub fn sq(x: f64) -> f64 { x * x }
    /// Works out in the background where the valley floors are and how damp each place is.
    pub fn mist_map(&self, x: f64, z: f64) {
        let m: Arr<f32> = self.ready.get();
        if !m.is_null() {
            self.ready.set(Arr::NULL);
            self.R.mist(&m, &self.tints.get(), self.rx.get(), self.rz.get(), Weather::SIZE);
        }
        if self.busy.get() || (x - self.ax.get()).abs() < 380. && (z - self.az.get()).abs() < 380. { return; }
        self.busy.set(true);
        self.ax.set(x);
        self.az.set(z);
        let X: f64 = (x / Weather::STEP).floor() * Weather::STEP - Weather::SIZE / 2.;
        let Z: f64 = (z / Weather::STEP).floor() * Weather::STEP - Weather::SIZE / 2.;
        self.w.jobs.submit(30, &{
            let this = me(self);
            fun!(move || {
                {
                    let end = attempt(|| -> Flow<()> {
                        let n: i32 = Renderer::MIST;
                        let g: Ref<Gen> = this.w.gen_();
                        let o: Ref<gen_::Col> = gen_::Col::new();
                        let h: Arr<f32> = Arr::<f32>::new(n * n);
                        let mut wet: Arr<f32> = Arr::<f32>::new(n * n);
                        let out: Arr<f32> = Arr::<f32>::new(n * n * 2);
                        let tint: Arr<i8> = Arr::<i8>::new(n * n * 4);
                        for j in 0..n {
                            for i in 0..n {
                                g.column(X + (i as f64 + 0.5) * Weather::STEP, Z + (j as f64 + 0.5) * Weather::STEP, &o);
                                let k: i32 = i + j * n;
                                for (c, v) in (0..).zip(Weather::holds(&o)) { tint.set(k * 4 + c, (v.clamp(0., 1.) * 255.) as i32 as i8); }
                                h.set(k, max(o.h.get(), Blocks::SEA as f64) as f32);
                                let mut q: f64 = if !o.habitat.peek().is_null() { o.habitat.peek().mist } else {
                                    match o.bio.get() {
                                        Gen::MARSH => { 1.6 }
                                        Gen::ELDER | 6 => { 0.9 }
                                        Gen::GLADE => { 0.95 }
                                        Gen::MOOR | 8 => { 0.7 }
                                        4 | Gen::BADLANDS => { 0.04 }
                                        5 => { 0.2 }
                                        7 => { 0.45 }
                                        _ => { 0.5 }
                                    }
                                };
                                if o.edge.get() < 40. { q += 0.5 * (1. - o.edge.get() / 40.); }
                                if o.h.get() < Blocks::SEA as f64 { q = 0.35; }
                                wet.set(k, (q * (1. - 0.85 * o.mm.get())) as f32);
                            }
                        }
                        let low: Arr<f32> = Weather::blur(&Weather::least(&h, n, 2), n, 3);
                        let high: Arr<f32> = Weather::blur(&h, n, 5);
                        wet = Weather::blur(&wet, n, 1);
                        for k in 0..n * n {
                            let valley: f64 = Noise::clamp(((high[k] - low[k]) / 14.) as f64, 0., 1.);
                            out.set(k * 2, min(h[k], low[k] + 3.));
                            out.set(k * 2 + 1, (wet[k] as f64 * (0.55 + 0.8 * valley)) as f32);
                        }
                        this.rx.set(X);
                        this.rz.set(Z);
                        this.tints.set(tint.clone());
                        this.ready.set(out.clone());
                        #[allow(unreachable_code)] Flow::On
                    });
                    this.busy.set(false);
                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                }
            })
        });
    }
    /// What the water of a place holds: nothing but light in a warm shallow sea, brown from peat and leaves, flour that glaciers ground.
    pub fn holds(o: &Ref<gen_::Col>) -> [f64; 3] {
        let sea = 1. - Noise::ss(0.4, 1., o.land.get());
        let warm = Noise::ss(0.05, 0.35, o.T.get());
        let cold = Noise::ss(-0.15, -0.45, o.T.get()).max(Noise::ss(0.15, 0.4, o.mm.get()));
        let brown = if o.bio.get() == Gen::MARSH { 1. } else { 0.42 * Noise::ss(0.1, 0.6, o.Hu.get()) };
        [sea * warm + (1. - sea) * warm * 0.15, (1. - sea) * (1. - cold) * brown, (1. - sea) * cold * 0.75]
    }
    pub fn least(a: &Arr<f32>, n: i32, r: i32) -> Arr<f32> {
        let o: Arr<f32> = Arr::<f32>::new(a.len());
        for j in 0..n {
            for i in 0..n {
                let mut m: f32 = 1e9;
                {
                    let mut y: i32 = max(0, j - r);
                    while y <= min(n - 1, j + r) {
                        {
                            let mut x: i32 = max(0, i - r);
                            while x <= min(n - 1, i + r) {
                                m = min(m, a[x + y * n]);
                                x += 1;
                            }
                        }
                        y += 1;
                    }
                }
                o.set(i + j * n, m);
            }
        }
        o
    }
    pub fn blur(a: &Arr<f32>, n: i32, r: i32) -> Arr<f32> {
        let mut a = a.clone();
        for pass in 0..2 {
            let o: Arr<f32> = Arr::<f32>::new(a.len());
            for j in 0..n {
                for i in 0..n {
                    let mut s: f32 = 0.;
                    let mut c: i32 = 0;
                    for q in -r..=r {
                        let x: i32 = if pass == 0 { i + q } else { i };
                        let y: i32 = if pass == 0 { j } else { j + q };
                        if x < 0 || y < 0 || x >= n || y >= n { continue; }
                        s += a[x + y * n];
                        c += 1;
                    }
                    o.set(i + j * n, s / c as f32);
                }
            }
            a = o.clone();
        }
        a.clone()
    }
    pub fn spray(&self, c: &Ref<Camera>, dt: f64) {
        self.fall_t.sub(dt);
        if self.fall_t.get() <= 0. {
            // which falls are near
            self.fall_t.set(0.4);
            self.falls.clear();
            let seen: Set<i64> = Set::new();
            let cx: i32 = c.x.get().floor() as i32 >> 5;
            let cz: i32 = c.z.get().floor() as i32 >> 5;
            for z in -9..=9 {
                for x in -9..=9 {
                    let k: Ref<Chunk> = self.w.chunk(cx + x, cz + z);
                    if k.is_null() || k.state.get() != Chunk::READY { continue; }
                    let f: Arr<f32> = k.falls.get();
                    {
                        let mut i: i32 = 0;
                        while i < f.len() {
                            if seen.add((round_f(f[i] * 4.) as i64) << 32 ^ round_f(f[i + 1] * 4.) as i64 ^ (round_f(f[i
                                + 6]) as i64) << 20) { self.falls.add(f.copy_of_range(i, i + Chunk::FALL)); }
                            i += Chunk::FALL;
                        }
                    }
                }
            }
            if !self.deep.peek().is_null() { self.falls.add(self.deep.get()); }
            self.falls.sort(rt::list::by_double(|f: &Arr<f32>| Weather::worth(f, c)));
            self.roar.set(0.);
            self.nearest.set(Arr::NULL);
            for f in self.falls.look() {
                let d: f64 = Weather::dist(f, c);
                let size: f64 = (((f[5] - f[6]) * f[4]) as f64).sqrt();
                let v: f64 = min(1., size * 0.16) * (-d / (9. + size * 7.)).exp();
                if v > self.roar.get() {
                    self.roar.set(v);
                    self.nearest.set(arr![f[0] as f64 + f[2] as f64 * 1.5, (f[6] + 1.) as f64, f[1] as f64 + f[3] as f64 * 1.5]);
                }
            }
            let mut n: i32 = 0;
            for i in 0_i32..16 {
                let a: f64 = i as f64 * 2.4;
                let r: f64 = 1.5 + i as f64 * 0.8;
                let x: i32 = (c.x.get() + a.sin() * r).floor() as i32;
                let z: i32 = (c.z.get() + a.cos() * r).floor() as i32;
                let l: f32 = self.w.level(x, z);
                if l > 0. && (l as f64 - c.y.get()).abs() < 9. { n += 1; }
            }
            self.murmur.add((min(1., n as f64 / 9.) - self.murmur.get()) * 0.4);
        }
        let s: Ref<Sky> = self.R.sky.clone();
        s.sprays.set(min(8, self.falls.size()));
        {
            let mut i: i32 = 0;
            while i < s.sprays.get() {
                let f: Arr<f32> = self.falls.get(i);
                let H0: f64 = (f[5] - f[6]) as f64;
                s.spray.set(i * 4, (f[0] as f64 + f[2] as f64 * (1.6 + H0 * 0.02) - c.x.get()) as f32);
                s.spray.set(i * 4 + 1, (f[6] as f64 + 0.4 - c.y.get()) as f32);
                s.spray.set(i * 4 + 2, (f[1] as f64 + f[3] as f64 * (1.6 + H0 * 0.02) - c.z.get()) as f32);
                s.spray.set(i * 4 + 3, (f[4] as f64 * 1.3 + 1.5 + H0 * 0.24) as f32);
                s.spray_density.set(i, min(0.16, 0.020 + H0 * 0.0028) as f32);
                i += 1;
            }
        }
        self.drop_t.add(dt);
        if self.drop_t.get() < 0.03 { return; }
        self.drop_t.set(0.);
        let painted: bool = self.R.water_pictures.get()[0] != 0;
        {
            let mut i: i32 = 0;
            while i < min(4, self.falls.size()) {
                'c1: {
                    let f: Arr<f32> = self.falls.get(i);
                    let d: f64 = Weather::dist(&f, c);
                    if d > 70. { break 'c1; }
                    let H0: f64 = (f[5] - f[6]) as f64;
                    let n: i32 = 1 + min(5., f[4] as f64 * (0.5 + H0 * 0.03)) as i32;
                    if painted && d < 45. {
                        // a handful of drops thrown up where it lands, and rings that run from there
                        let q: f64 = (self.rnd.next_double() * 2. - 1.) * f[4] as f64;
                        let out: f64 = 1. + self.rnd.next_double() * 0.8;
                        let at = [f[0] as f64 + f[2] as f64 * out - f[3] as f64 * q, f[1] as f64 + f[3] as f64 * out + f[2] as f64 * q];
                        self.R.fx.add(Fx::DROPS, at[0], f[6] as f64 + 0.25, at[1], f[2] as f64 * 0.7, 1.1 + H0 * 0.05, f[3] as f64 * 0.7, 0.35 + self.rnd.next_double() * 0.35
                            + H0 * 0.012, 0.5, 0xb0f2faff_u32 as i32, 0., 5., 0.4);
                        if self.rnd.next_int_below(9) == 0 { self.R.ripple(at[0] + f[2] as f64, f[6] as f64, at[1] + f[3] as f64, 0.9); }
                    }
                    for k in 0..n {
                        let q: f64 = (self.rnd.next_double() * 2. - 1.) * f[4] as f64;
                        let out: f64 = 1.2 + self.rnd.next_double();
                        let v: f64 = min(5.5, 1.4 + H0 * 0.09);
                        self.R.fx.add(if k % 3 == 0 { if painted { Fx::SPRAY } else { self.R.fx.or(&s!("Mist"), Fx::PUFF) } } else { Fx::SPARK }, f[0] as f64
                            + f[2] as f64 * out - f[3] as f64 * q, f[6] as f64 + 0.15, f[1] as f64 + f[3] as f64 * out + f[2] as f64 * q, f[2] as f64 * v * 0.5
                            + (self.rnd.next_double() - 0.5) * v, (0.4 + self.rnd.next_double()) * v * 0.8, f[3] as f64 * v * 0.5
                            + (self.rnd.next_double() - 0.5) * v, if k % 3 == 0 { 0.5 + self.rnd.next_double() * 0.7 + H0 * 0.02 } else { 0.05
                            + self.rnd.next_double() * 0.05 }, if k % 3 == 0 { 1.4 } else { 0.7 }, if k % 3 == 0 { 0x38f2faff } else { 0xd0eefaff_u32 as i32 },
                            0., if k % 3 == 0 { 0.4 } else { 9. }, if k % 3 == 0 { 1.4 } else { 0.2 });
                    }
                }
                i += 1;
            }
        }
    }
    pub fn dist(f: &Arr<f32>, c: &Ref<Camera>) -> f64 {
        let y: f64 = max(f[6] as f64, min(f[5] as f64, c.y.get()));
        (Weather::sq(f[0] as f64 - c.x.get()) + Weather::sq(y - c.y.get()) + Weather::sq(f[1] as f64 - c.z.get())).sqrt()
    }
    pub fn worth(f: &Arr<f32>, c: &Ref<Camera>) -> f64 { Weather::dist(f, c) / (3. + (((f[5] - f[6]) * f[4]) as f64).sqrt()) }
}

