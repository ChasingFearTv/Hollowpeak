#[allow(unused_imports)]
use crate::prelude::*;

/// The ball of a flail on its chain: it hangs, lags behind, whirls round and swings out, wherever the hand goes.
#[derive(Default)]
#[repr(C)]
pub struct Flail {
    pub p: Fin<Arr<f64>>,
    pub v: Fin<Arr<f64>>,
    pub a: Fin<Arr<f64>>,
    pub on: Var<bool>,
}
impl rt::Obj for Flail {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 221, name: "hp.Flail", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.v, to);
        rt::cycles::see(&self.a, to);
    }
}
#[allow(dead_code)]
impl Flail {
    /// Length of chain and distance from the ring of the ball to its middle, in metres.
    pub const CHAIN: f64 = 0.34;
    pub const BALL: f64 = 0.145;
    pub fn new() -> Ref<Flail> {
        let it = Ref::<Flail>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.p, Arr::<f64>::new(3));
        Fin::init(&self.v, Arr::<f64>::new(3));
        Fin::init(&self.a, Arr::<f64>::new(3));
    }
    /// at: end of the grip; k: how large everything is; down: which way things fall.
    pub fn step(&self, at: &Arr<f64>, k: f64, dt: f64, down: &Arr<f64>) {
        let L: f64 = (Flail::CHAIN + Flail::BALL) * k;
        if !self.on.get() || Flail::d(at, &self.a) > 3. * k {
            self.on.set(true);
            for i in 0..3 {
                self.p.set(i, at[i] + down[i] * L);
                self.v.set(i, 0.);
            }
        }
        at.copy_to(0, &self.a, 0, 3);
        if dt <= 0. { return; }
        let n: i32 = max(1, (dt / 0.006).ceil() as i32);
        let h: f64 = dt / n as f64;
        let drag: f64 = (-h * 1.5).exp();
        for s in 0..n {
            let q: Arr<f64> = self.p.copy();
            for i in 0..3 {
                self.v.set(i, self.v[i] * drag + down[i] * 13. * k * h);
                self.p.add(i, self.v[i] * h);
            }
            let l: f64 = Flail::d(&self.p, at);
            if l > L {
                for i in 0..3 { self.p.set(i, at[i] + (self.p[i] - at[i]) * L / l); }
            } else if l < L * 0.45 && l > 1e-6 {
                for i in 0..3 { self.p.set(i, at[i] + (self.p[i] - at[i]) * L * 0.45 / l); }
            }
            for i in 0..3 { self.v.set(i, max(-26. * k, min(26. * k, (self.p[i] - q[i]) / h))); }
        }
    }
    pub fn d(a: &Arr<f64>, b: &Arr<f64>) -> f64 {
        ((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1]) + (a[2] - b[2]) * (a[2] - b[2])).sqrt()
    }
    pub fn ball(&self) -> Arr<f64> { self.p.clone() }
    /// Draws ball and chain; o is taken off every place.
    pub fn draw(&self, g: &Ref<Gear>, ball: &Ref<gear::Look>, link: &Ref<gear::Look>, o: &Arr<f64>, k: f64, hurt: f32, gone: f32, glow: f32) {
        if !self.on.get() { return; }
        let e: Arr<f64> = Arr::<f64>::new(3);
        let u: Arr<f64> = Arr::<f64>::new(3);
        let l: f64 = Flail::d(&self.p, &self.a);
        if l < 1e-6 { return; }
        for i in 0..3 {
            u.set(i, (self.a[i] - self.p[i]) / l);
            e.set(i, self.p[i] + u[i] * Flail::BALL * k);
        }
        let q: Arr<f64> = Q::between(0., 0., 1., u[0], u[1], u[2]);
        g.hold_9(ball, self.p[0] - o[0], self.p[1] - o[1], self.p[2] - o[2], &q, k, hurt, gone, glow);
        let n: i32 = 9;
        let c: f64 = Flail::d(&e, &self.a);
        let slack: f64 = max(0., Flail::CHAIN * k - c) * 0.5;
        for i in 0..n {
            let t: f64 = (i as f64 + 0.5) / n as f64;
            let s: f64 = (PI * t).sin() * slack;
            g.hold_9(link, e[0] + (self.a[0] - e[0]) * t - o[0], e[1] + (self.a[1] - e[1]) * t - s - o[1], e[2] + (self.a[2] - e[2]) * t - o[2], &Q::mul(&q,
                &Q::axis(0., 0., 1., (i % 2) as f64 * PI / 2.)), k, hurt, gone, glow);
        }
    }
}

