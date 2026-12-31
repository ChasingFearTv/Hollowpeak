#[allow(unused_imports)]
use crate::prelude::*;

/// What drifts through the air around the hero: seeds and butterflies by day, petals under blossom trees, fireflies at night, snow in the cold and showers
/// under a heavy sky. Only with the painted effects that are there.
#[derive(Default)]
#[repr(C)]
pub struct Air {
    pub g: Fin<Ref<Game>>,
    pub r: Fin<Random>,
    pub due: Var<f64>,
    pub ring: Var<f64>,
    pub bio: Var<i32>,
    /// How hard it rains, 0 to 1.
    pub rain: Var<f64>,
}
impl rt::Obj for Air {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 130, name: "hp.Air", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.r, to);
    }
}
#[allow(dead_code)]
impl Air {
    pub fn new(g: &Ref<Game>) -> Ref<Air> {
        let it = Ref::<Air>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.r, Random::new(11));
        Fin::init(&self.g, g.clone());
    }
    pub fn update(&self, dt: f64, cave: f64) {
        let c: Ref<Camera> = self.g.cam.clone();
        let f: Ref<Fx> = self.g.fx.clone();
        if self.g.R.sky.underwater.get() {
            self.rain.set(0.);
            if f.has(&s!("Bubbles")) {
                self.many(dt * 5., &{
                    let f = f.clone();
                    let this = me(self);
                    fun!(move || {
                        let p: Arr<f64> = this.at(6., 0.5);
                        if this.g.space.peek().medium(p[0], p[1], p[2]) == 1 {
                            f.add(f.or(&s!("Bubbles"), Fx::STAR), p[0], p[1], p[2], this.r.next_gaussian() * 0.1, 0.7, this.r.next_gaussian() * 0.1, 0.05, 1.6,
                                0xb0e0f4ff_u32 as i32, 0.6, 0., 0.);
                        }
                    })
                });
            }
            return;
        }
        if cave > 0.4 {
            self.rain.set(0.);
            return;
        }
        let t: f64 = self.g.time.get() - self.g.time.get().floor();
        let night: bool = t < 0.23 || t > 0.79;
        if self.due.put(self.due.get() - dt) <= 0. {
            self.due.set(1.);
            self.bio.set(self.g.world.peek().biome(c.x.get(), c.z.get()));
        }
        let cold: bool = self.bio.get() == 7 || self.bio.get() == 9 || c.y.get() > 330.;
        let dry: bool = self.bio.get() == 4 || self.bio.get() == 5 || self.bio.get() == 17;
        let heavy: f64 = max(0., min(1., (self.g.R.sky.cloud_cover.get() as f64 - 0.70) / 0.12));
        self.rain.set(if cold || dry { 0. } else { heavy });
        if cold {
            if f.has(&s!("Snowflake")) {
                self.many(dt * (20. + 70. * heavy), &{
                    let this = me(self);
                    fun!(move || {
                        this.drop_(&s!("Snowflake"), 13., 9., -1.1, 0.05 + this.r.next_double() * 0.05, 6., 0xd8ffffff_u32 as i32, 0.3);
                    })
                });
            }
            return;
        }
        if self.rain.get() > 0.02 && f.has(&s!("Raindrop")) {
            self.many(dt * 260. * self.rain.get(), &{
                let f = f.clone();
                let this = me(self);
                fun!(move || {
                    let p: Arr<f64> = this.at(11., 8.);
                    if this.open(&p) {
                        f.upright(&s!("Raindrop"), p[0], p[1], p[2], 0.30, 0.55, 0x90c8dcec_u32 as i32, 0.3);
                        f.push(this.g.R.sky.wind.get() as f64 * 0.8, -15., 0.4);
                    }
                })
            });
        }
        if self.rain.get() > 0.02 && f.has(&s!("Rain Ring")) {
            self.many(dt * 40. * self.rain.get(), &{
                let c = c.clone();
                let f = f.clone();
                let this = me(self);
                fun!(move || {
                    let p: Arr<f64> = this.at(8., 0.);
                    let x: i32 = p[0].floor() as i32;
                    let z: i32 = p[2].floor() as i32;
                    let l: f32 = this.g.world.peek().level(x, z);
                    if l > 0. && (l as f64 - c.y.get()).abs() < 14. {
                        f.floor(&s!("Rain Ring"), p[0], l as f64 + 0.03, p[2], 0.22, this.r.next_double() * 6., 0.5, 0x90ffffff_u32 as i32, 0.3);
                    }
                })
            });
        }
        if self.rain.get() > 0.3 { return; }
        if night {
            if !dry && f.has(&s!("Firefly")) {
                self.many(dt * 5., &{
                    let this = me(self);
                    fun!(move || { this.drop_(&s!("Firefly"), 14., 1.4, 0.05, 0.05, 4.5, 0xffd8f070_u32 as i32, 6.); })
                });
            }
            return;
        }
        if self.bio.get() == 3 || self.bio.get() == 19 {
            if f.has(&s!("Petals")) {
                self.many(dt * 9., &{
                    let this = me(self);
                    fun!(move || { this.drop_(&s!("Petals"), 13., 5., -0.55, 0.07, 7., 0xffffffff_u32 as i32, 0.2); })
                });
            }
        }
        if (self.bio.get() == 1 || self.bio.get() == 2 || self.bio.get() == 6 || self.bio.get() == 8 || self.bio.get() == 16) && f.has(&s!("Sun Ray")) {
            self.many(dt * 0.5, &{
                let f = f.clone();
                let this = me(self);
                fun!(move || {
                    let p: Arr<f64> = this.at(16., 0.);
                    if this.g.space.peek().medium(p[0], p[1] + 1., p[2]) == 0 {
                        f.between(&s!("Sun Ray"), &arr![p[0] + 1.2, p[1] - 0.5, p[2]], &arr![p[0] - 1.2, p[1] + 7., p[2] + 0.6], 0.32, 6., 0x30fff0c8, 1.);
                    }
                })
            });
        }
        if !dry && f.has(&s!("Pollen")) {
            self.many(dt * 3., &{
                let this = me(self);
                fun!(move || { this.drop_(&s!("Pollen"), 13., 3., 0.03, 0.05, 7., 0xc0ffffff_u32 as i32, 0.5); })
            });
        }
        if !dry && f.has(&s!("Butterfly")) {
            self.many(dt * 0.5, &{
                let f = f.clone();
                let this = me(self);
                fun!(move || {
                    let p: Arr<f64> = this.at(12., 1.2);
                    if this.open(&p) {
                        f.add(f.or(&s!("Butterfly"), Fx::LEAF), p[0], p[1], p[2], this.r.next_gaussian() * 0.7, 0.12, this.r.next_gaussian() * 0.7, 0.11, 7.,
                            0xffffffff_u32 as i32, 0.2, 0., 0.);
                        f.flutter();
                    }
                })
            });
        }
    }
    pub fn many(&self, n: f64, a: &Fun<dyn Fn()>) {
        let k: i32 = n as i32 + (if self.r.next_double() < n - n.floor() { 1 } else { 0 });
        for i in 0..k { (a)(); }
    }
    pub fn at(&self, wide: f64, high: f64) -> Arr<f64> {
        let a: f64 = self.r.next_double() * 6.283;
        let d: f64 = 1.5 + self.r.next_double().sqrt() * wide;
        let c: Ref<Camera> = self.g.cam.clone();
        arr![c.x.get() + a.sin() * d, c.y.get() - 1. + self.r.next_double() * high, c.z.get() + a.cos() * d]
    }
    /// Nothing falls through a roof: the way straight up has to be free.
    pub fn open(&self, p: &Arr<f64>) -> bool {
        for i in 0..9 {
            if self.g.space.peek().medium(p[0], p[1] + i as f64 * 1.5, p[2]) != 0 { return false; }
        }
        true
    }
    pub fn drop_(&self, name: &Str, wide: f64, high: f64, fall: f64, size: f64, life: f64, c: i32, glow: f64) {
        let p: Arr<f64> = self.at(wide, high);
        if self.open(&p) {
            self.g.fx.add(self.g.fx.or(name, Fx::STAR), p[0], p[1], p[2], self.g.fx.wind_x.get() * 0.4 + self.r.next_gaussian() * 0.3, fall,
                self.g.fx.wind_z.get() * 0.4 + self.r.next_gaussian() * 0.3, size, life, c, glow, 0., 0.);
        }
    }
}

