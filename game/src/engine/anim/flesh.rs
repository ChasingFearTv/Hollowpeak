#[allow(unused_imports)]
use crate::prelude::*;

/// Lets the soft parts of a body move with their own weight. Every flesh bone (see Rig.flesh) carries a little mass on a damped spring:
/// it lags behind when the body starts, swings past when it stops, sinks towards the ground when the body lies down and shakes when it is
/// struck. Muscles also swell when the joint they pull is bent. Call after the pose is solved, for living and limp bodies alike.
#[derive(Default)]
#[repr(C)]
pub struct Flesh {
    pub ids: Fin<Arr<i32>>,
    pub off: Fin<Arr<Arr<f64>>>,
    pub vel: Fin<Arr<Arr<f64>>>,
    pub last: Fin<Arr<Arr<f64>>>,
    pub speed: Fin<Arr<Arr<f64>>>,
    pub bend: Fin<Arr<f64>>,
    pub fresh: Var<bool>,
    /// Per flesh bone, in the order of ids(): how heavy (1 as usual) and how firmly held by clothing (0 free, 1 not moving at all).
    pub heft: Fin<Arr<f64>>,
    pub held: Fin<Arr<f64>>,
    /// From 0 (all soft) to 1 (hard as wood): muscle is firmer than fat.
    pub firm: Var<f64>,
    pub core: Var<Any>,
    pub core_of: Var<Ref<Solver>>,
    pub rig: Var<Ref<Rig>>,
    pub again: Var<bool>,
    pub farthest: Var<f64>,
    pub blow: Fin<Arr<f64>>,
    pub weight: Var<Arr<f64>>,
    pub out: Var<Arr<f64>>,
}
impl rt::Obj for Flesh {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 9, name: "engine.anim.Flesh", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.ids, to);
        rt::cycles::see(&self.off, to);
        rt::cycles::see(&self.vel, to);
        rt::cycles::see(&self.last, to);
        rt::cycles::see(&self.speed, to);
        rt::cycles::see(&self.bend, to);
        rt::cycles::see(&self.heft, to);
        rt::cycles::see(&self.held, to);
        rt::cycles::see(&self.core, to);
        rt::cycles::see(&self.core_of, to);
        rt::cycles::see(&self.rig, to);
        rt::cycles::see(&self.blow, to);
        rt::cycles::see(&self.weight, to);
        rt::cycles::see(&self.out, to);
    }
}
#[allow(dead_code)]
impl Flesh {
    pub fn new(r: &Ref<Rig>) -> Ref<Flesh> {
        let it = Ref::<Flesh>::alloc(); it.construct(r); it
    }
    pub fn construct(&self, r: &Ref<Rig>) {
        self.fresh.set(true);
        self.firm.set(0.4);
        self.farthest.set(-1.);
        Fin::init(&self.blow, Arr::<f64>::new(3));
        let mut n: i32 = 0;
        for b in r.bones.look() {
            if b.flesh.get() { n += 1; }
        }
        Fin::init(&self.ids, Arr::<i32>::new(n));
        Fin::init(&self.off, grid![f64; n, 3]);
        Fin::init(&self.vel, grid![f64; n, 3]);
        Fin::init(&self.last, grid![f64; n, 3]);
        Fin::init(&self.speed, grid![f64; n, 3]);
        Fin::init(&self.bend, Arr::<f64>::new(n));
        Fin::init(&self.heft, Arr::<f64>::new(n));
        Fin::init(&self.held, Arr::<f64>::new(n));
        n = 0;
        for b in r.bones.look() {
            if b.flesh.get() {
                self.heft.set(n, 1.);
                self.ids.set(rt::num::inc(&mut n), b.id.get());
            }
        }
    }
    pub fn any(&self) -> bool { self.ids.len() > 0 }
    pub fn ids(&self) -> Arr<i32> { self.ids.clone() }
    pub fn reset(&self) { self.fresh.set(self.again.put(true)); }
    pub fn moved(&self, p: &Ref<Pose>, s: f64, dt: f64) -> bool {
        let o: Ref<Solver> = Solver::st().core.get();
        let r: Any = if o.is_null() { Any::NULL } else { o.of_1(&p.rig) };
        if r.is_null() {
            self.farthest.set(-1.);
            return false;
        }
        let n: i32 = self.ids.len();
        if self.core_of.get() != o || self.rig.get() != p.rig {
            self.rig.set(p.rig.clone());
            self.core.set(o.flesh(&r));
            self.core_of.set(o.clone());
            self.weight.set(Arr::<f64>::new(n * 2));
            self.out.set(Arr::<f64>::new(n * 4));
        }
        if self.core.peek().is_null() { return false; }
        for i in 0..n {
            self.weight.peek().set(i * 2, self.heft[i]);
            self.weight.peek().set(i * 2 + 1, self.held[i]);
            self.out.peek().set(i * 4 + 3, p.swell.peek()[self.ids[i]]);
        }
        let d: f64 = o.flesh_9(self.core.peek(), &r, &arr![s, dt, self.firm.get(), (if self.again.get() { 1 } else { 0 }) as f64, self.blow[0], self.blow[1],
            self.blow[2]], &p.world_turns(), &p.world_places(), &p.widths(), &p.shapes(), self.weight.peek(), self.out.peek());
        if d < 0. { return false; }
        self.farthest.set(d);
        self.again.set(false);
        self.blow.set(0, self.blow.put(1, self.blow.put(2, 0.)));
        for i in 0..n {
            self.out.get().copy_to(i * 4, &p.sway.peek()[self.ids[i]].clone(), 0, 3);
            p.swell.peek().set(self.ids[i], self.out.peek()[i * 4 + 3]);
        }
        true
    }
    /// How far the parts have moved from where they rest, for tests: the largest distance in metres.
    pub fn most(&self) -> f64 {
        if self.farthest.get() >= 0. { return self.farthest.get(); }
        let mut m: f64 = 0.;
        for o in self.off.slice() { m = max(m, (o[0] * o[0] + o[1] * o[1] + o[2] * o[2]).sqrt()); }
        m
    }
    /// A blow or a hard landing: everything soft is thrown that way.
    pub fn knock(&self, x: f64, y: f64, z: f64) {
        if self.farthest.get() >= 0. {
            self.blow.add(0, x);
            self.blow.add(1, y);
            self.blow.add(2, z);
            return;
        }
        for i in 0..self.ids.len() {
            let k: f64 = 0.6 + 0.4 * (i * 7 % 5) as f64 / 4.;
            self.vel[i].add(0, x * k);
            self.vel[i].add(1, y * k);
            self.vel[i].add(2, z * k);
        }
    }
    pub fn update(&self, p: &Ref<Pose>, s: f64, mut dt: f64) {
        if self.ids.len() == 0 { return; }
        dt = min(dt, 0.05);
        if dt < 1e-5 { return; }
        if p.sway.peek().is_null() {
            p.sway.set(Arr::<Arr<f64>>::new(p.rig.size()));
            p.swell.set(Arr::<f64>::new(p.rig.size()));
            p.swell.get().fill(1.);
            for i in self.ids.iter() { p.sway.get().set(i, Arr::<f64>::new(3)); }
        }
        if self.moved(p, s, dt) { return; }
        let a: Arr<f64> = Arr::<f64>::new(3);
        let f: Arr<f64> = Arr::<f64>::new(3);
        for i in 0_i32..self.ids.len() {
            let b: Ref<rig::Bone> = p.rig.get(self.ids[i]);
            p.anchor(b.id.get(), s, &a);
            let q: Arr<f64> = p.wq[b.parent.get()].clone();
            let l: Arr<f64> = self.last[i].clone();
            let sp: Arr<f64> = self.speed[i].clone();
            let o: Arr<f64> = self.off[i].clone();
            let v: Arr<f64> = self.vel[i].clone();
            let far: f64 = (a[0] - l[0]).abs() + (a[1] - l[1]).abs() + (a[2] - l[2]).abs();
            if self.fresh.get() || !(far < 1.2 * s + 20. * dt) || o[0] != o[0] {
                for k in 0..3 {
                    l.set(k, a[k]);
                    sp.set(k, o.put(k, v.put(k, 0.)));
                }
            }
            // what the body does to it: sudden changes of speed push the other way
            for k in 0..3 {
                let now: f64 = (a[k] - l[k]) / dt;
                let was: f64 = sp[k];
                sp.add(k, (now - was) * min(1., dt * 38.));
                f.set(k, -(sp[k] - was) / dt * 0.32);
                l.set(k, a[k]);
            }
            let push: f64 = (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt();
            let soft: f64 = 1. / (1. + push / 26.);
            for k in 0..3 { f.mul(k, soft); }
            // the harder the push, the less of it is passed on
            let down: Arr<f64> = Q::rot(&q, 0., -9.8, 0.);
            let w: f64 = 2. * PI * b.pitch.get() * (1. + 0.45 * self.firm.get()) / self.heft[i].sqrt();
            let damp: f64 = (0.20 + 0.22 * self.firm.get()) * 2. * w;
            let most: f64 = b.most.get() * s * (0.7 + 0.3 * self.heft[i]) * (1.15 - 0.55 * self.firm.get());
            let g: f64 = 0.55;
            f.add(0, -down[0] * g);
            f.add(1, (-9.8 - down[1]) * g);
            f.add(2, -down[2] * g);
            let n: i32 = max(1, (dt * 140.).ceil() as i32);
            let h: f64 = dt / n as f64;
            for t in 0..n {
                let len: f64 = (o[0] * o[0] + o[1] * o[1] + o[2] * o[2]).sqrt();
                let hard: f64 = 1. + max(0., len / most - 0.6) * 5.;
                for k in 0..3 {
                    // solved backwards in time, so no stiffness can make it explode
                    v.set(k, (v[k] + (f[k] - w * w * hard * o[k]) * h) / (1. + damp * hard * h + w * w * hard * h * h));
                    o.add(k, v[k] * h);
                }
            }
            let len: f64 = (o[0] * o[0] + o[1] * o[1] + o[2] * o[2]).sqrt();
            if len > most {
                for k in 0..3 {
                    o.mul(k, most / len);
                    v.mul(k, 0.5);
                }
            }
            let k: f64 = 1. - self.held[i];
            let out: Arr<f64> = p.sway.peek()[b.id.get()].clone();
            out.set(0, o[0] * k);
            out.set(1, o[1] * k);
            out.set(2, o[2] * k);
            if b.flex.get() >= 0 {
                let x: Arr<f64> = p.wq[p.rig.bones.at(b.flex.get()).parent.get()].clone();
                let y: Arr<f64> = p.wq[b.flex.get()].clone();
                let c: f64 = (x[0] * y[0] + x[1] * y[1] + x[2] * y[2] + x[3] * y[3]).abs();
                let ang: f64 = 2. * min(1., c).acos();
                self.bend.add(i, (min(1., ang / 2.2) - self.bend[i]) * min(1., dt * 14.));
                p.swell.peek().set(b.id.get(), 1. + b.tense.get() * self.bend[i] * (0.5 + self.firm.get()));
            }
        }
        self.fresh.set(false);
    }
}

