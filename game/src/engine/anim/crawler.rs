#[allow(unused_imports)]
use crate::prelude::*;

/// Spiders and insects of any proportion: skeleton, a gait for any number of legs, threats, bites and flinches.
#[derive(Default)]
#[repr(C)]
pub struct Crawler {
    /// Pairs of legs; height of the back, length of the middle body, where the legs begin, how far the feet stand to the side, height of the knees above the
    /// back.
    pub pairs: Var<i32>,
    pub high: Var<f64>,
    pub len: Var<f64>,
    pub width: Var<f64>,
    pub reach: Var<f64>,
    pub knee: Var<f64>,
    pub fan: Var<f64>,
    pub head: Var<f64>,
    pub belly: Var<f64>,
    pub belly_up: Var<f64>,
    pub neck: Var<f64>,
}
impl rt::Obj for Crawler {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 3, name: "engine.anim.Crawler", above: &[] };
}
#[allow(dead_code)]
impl Crawler {
    pub fn new() -> Ref<Crawler> {
        let it = Ref::<Crawler>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.pairs.set(4);
        self.high.set(0.42);
        self.len.set(0.40);
        self.width.set(0.13);
        self.reach.set(0.80);
        self.knee.set(0.34);
        self.fan.set(0.62);
        self.head.set(0.22);
        self.belly.set(0.52);
        self.belly_up.set(0.10);
        self.neck.set(0.);
    }
    /// The skeleton for a model that brings its own measures, or the usual one.
    pub fn set_rig(&self, name: &Str) -> Ref<Rig> {
        let m: Map<Str, Any> = Models::size(name);
        if m.is_null() || !m.contains_key(&s!("high")) { return self.rig(); }
        self.high.set(Json::num(&m.get(&s!("high")), self.high.get()));
        self.len.set(Json::num(&m.get(&s!("len")), self.len.get()));
        self.width.set(Json::num(&m.get(&s!("width")), self.width.get()));
        self.reach.set(Json::num(&m.get(&s!("reach")), self.reach.get()));
        self.fan.set(Json::num(&m.get(&s!("fan")), self.fan.get()));
        self.rig().place(&Models::joints(name))
    }
    pub fn rig(&self) -> Ref<Rig> {
        let b: f64 = self.high.get();
        let f: f64 = self.len.get() / 2.;
        let r: Ref<Rig> = Rig::new();
        r.bone(&s!("hips"), &Str::NULL, &arr![0., b, -f, 0., b, f, self.belly.get() * 0.30]).trunk(&arr![s!("hips")]);
        r.bone(&s!("belly"), &s!("hips"), &arr![0., b, -f, 0., b + self.belly_up.get(), -f - self.belly.get(),
            self.belly.get() * 0.34]).cut(self.belly.get() * 0.16);
        r.bone(&s!("head"), &s!("hips"), &arr![0., b + self.neck.get() * 0.4, f, 0., b + self.neck.get(), f + self.head.get(),
            self.head.get() * 0.4]).cut(self.head.get() * 0.32);
        r.bone(&s!("jawL"), &s!("head"), &arr![self.head.get() * 0.18, b + self.neck.get(), f + self.head.get() * 0.8, self.head.get() * 0.14, b
            + self.neck.get() - self.head.get() * 0.5, f + self.head.get() * 1.1, 0.03]).bone(&s!("jawR"), &s!("head"), &arr![-self.head.get() * 0.18, b
            + self.neck.get(), f + self.head.get() * 0.8, -self.head.get() * 0.14, b + self.neck.get() - self.head.get() * 0.5, f + self.head.get() * 1.1,
            0.03]);
        {
            let mut i: i32 = 0;
            while i < self.pairs.get() {
                {
                    let mut s: i32 = 1;
                    while s >= -1 {
                        let n: Str = cat!(i, if s > 0 { s!("L") } else { s!("R") });
                        let h: Arr<f64> = self.hip(i);
                        let k: Arr<f64> = self.knee_at(i);
                        let e: Arr<f64> = self.foot(i);
                        r.bone(&cat!("leg", n), &s!("hips"), &arr![s as f64 * h[0], h[1], h[2], s as f64 * k[0], k[1], k[2], 0.03]).cut(0.05);
                        r.bone(&cat!("low", n), &cat!("leg", n), &arr![s as f64 * k[0], k[1], k[2], s as f64 * e[0], e[1], e[2], 0.02]);
                        r.bone(&cat!("tip", n), &cat!("low", n), &arr![s as f64 * e[0], e[1], e[2], s as f64 * (e[0] + 0.02), 0., e[2], 0.02]);
                        s -= 2;
                    }
                }
                i += 1;
            }
        }
        r
    }
    /// From front to back: 1 to -1.
    pub fn row(&self, i: i32) -> f64 {
        if self.pairs.get() == 1 { 0. } else { 1. - 2. * i as f64 / (self.pairs.get() - 1) as f64 }
    }
    pub fn hip(&self, i: i32) -> Arr<f64> { arr![self.width.get(), self.high.get(), self.row(i) * self.len.get() * 0.42] }
    pub fn foot(&self, i: i32) -> Arr<f64> {
        let a: f64 = self.row(i);
        arr![self.reach.get() * (1. - 0.22 * a.abs()), 0.03, a * self.fan.get() + self.len.get() * 0.1]
    }
    pub fn knee_at(&self, i: i32) -> Arr<f64> {
        let h: Arr<f64> = self.hip(i);
        let f: Arr<f64> = self.foot(i);
        arr![h[0] + (f[0] - h[0]) * 0.46, self.high.get() + self.knee.get(), h[2] + (f[2] - h[2]) * 0.46]
    }
    pub fn key(t: f64, k: &Arr<f64>) -> f64 {
        if t <= k[0] { return k[1]; }
        for i in (2..k.len()).step_by(2) {
            if t <= k[i] {
                let u: f64 = (t - k[i - 2]) / (k[i] - k[i - 2]);
                return k[i - 1] + (k[i + 1] - k[i - 1]) * u * u * (3. - 2. * u);
            }
        }
        k[k.len() - 1]
    }
    pub fn posed(&self, p: &Ref<Pose>, s: &Ref<State>, dt: f64) -> bool {
        let o: Ref<Solver> = Solver::st().core.get();
        let r: Any = if o.is_null() { Any::NULL } else { o.of_1(&p.rig) };
        let n: i32 = 5 + 6 * self.pairs.get();
        if r.is_null() || p.rig.core_ids.peek().len() != n { return false; }
        let mut t: Arr<f64> = p.scratch.get();
        if t.is_null() || t.len() != n * 4 + 4 { t = p.scratch.put(Arr::<f64>::new(n * 4 + 4)); }
        let v: Arr<f64> = Arr::<f64>::new(23);
        v.set(0, s.phase.get());
        v.set(1, s.time.get());
        v.set(2, s.seed.get());
        v.set(3, s.speed.get());
        v.set(4, s.turn.get());
        v.set(5, s.look.get());
        v.set(6, s.rear.get());
        v.set(7, s.attack.get());
        v.set(8, s.hurt.get());
        v.set(9, s.fold.get());
        v.set(10, s.kind.get() as f64);
        s.lift.copy_to(0, &v, 11, 12);
        if !o.crawl(&r, &arr![self.high.get(), self.len.get(), self.reach.get(), self.fan.get()], &v, dt, &t) { return false; }
        s.phase.set(v[0]);
        s.time.set(v[1]);
        Solver::give(p, n, &t);
        t.copy_to(n * 4, &p.root, 0, 3);
        true
    }
    pub fn pose(&self, p: &Ref<Pose>, s: &Ref<State>, dt: f64) {
        if self.posed(p, s, dt) { return; }
        let r: Ref<Rig> = p.rig.clone();
        s.time.add(dt);
        let t: f64 = s.time.get() + s.seed.get();
        let on: f64 = Motion::ss(0.05, 0.5, s.speed.get() / self.high.get());
        let cyc: f64 = self.reach.get() * 0.95;
        let D: f64 = 0.62;
        s.phase.set((s.phase.get() + (s.speed.get() + s.turn.get().abs() * self.reach.get() * 0.4) / cyc * dt) % 1.);
        let mut y: f64 = (t * 2.1).sin() * 0.012 * self.high.get() + (s.phase.get() * 4. * PI).sin().abs() * 0.03 * self.high.get() * on;
        let mut z: f64 = 0.;
        let mut pit: f64 = -s.rear.get() * 0.42;
        let mut roll: f64 = (s.phase.get() * 2. * PI).sin() * 0.03 * on;
        let mut jaw: f64 = (t * 1.3).sin() * 0.12;
        let mut hd: f64 = 0.;
        let mut bl: f64 = (t * 1.7).sin() * 0.05;
        y += s.rear.get() * self.high.get() * 0.16;
        if s.attack.get() >= 0. {
            let a: f64 = s.attack.get();
            if s.kind.get() == 0 {
                z = Crawler::key(a, &arr![0., 0., 0.20, -0.22, 0.32, 0.50, 0.50, 0.20, 0.8, 0.]) * self.reach.get();
                pit += Crawler::key(a, &arr![0., 0., 0.20, -0.42, 0.32, 0.22, 0.8, 0.]);
                jaw += Crawler::key(a, &arr![0., 0., 0.20, -0.8, 0.33, 0.5, 0.6, 0.]);
                hd = Crawler::key(a, &arr![0., 0., 0.20, -0.3, 0.32, 0.3, 0.6, 0.]);
            } else {
                pit += Crawler::key(a, &arr![0., 0., 0.30, 0.35, 0.45, -0.15, 0.8, 0.]);
                bl += Crawler::key(a, &arr![0., 0., 0.30, 1.25, 0.5, 1.1, 0.85, 0.]);
            }
            // the belly comes forward to throw silk
        }
        if s.hurt.get() >= 0. {
            roll += Crawler::key(s.hurt.get(), &arr![0., 0., 0.06, 0.25, 0.3, 0.]);
            y -= Crawler::key(s.hurt.get(), &arr![0., 0., 0.06, 0.12, 0.3, 0.]) * self.high.get();
        }
        let mut fl: f64 = 0.;
        let mut bk: f64 = 0.;
        let mut lf: f64 = 0.;
        let mut rt: f64 = 0.;
        {
            let mut i: i32 = 0;
            while i < self.pairs.get() {
                for k in 0..2 {
                    let v: f64 = s.lift[i * 2 + k];
                    let a: f64 = self.row(i);
                    if a > 0.2 { fl += v; } else if a < -0.2 { bk += v; }
                    if k == 0 { lf += v; } else { rt += v; }
                }
                i += 1;
            }
        }
        let n: f64 = max(1, self.pairs.get()) as f64;
        let slope: f64 = max(-0.6, min(0.6, ((fl - bk) / max(1., n - n % 2.)).atan2(self.fan.get() * 1.4)));
        let bank: f64 = max(-0.5, min(0.5, ((lf - rt) / n).atan2(self.reach.get() * 1.6)));
        y += max(-0.5, min(0.5, (lf + rt) / (2. * n))) - s.fold.get() * self.high.get() * 0.55;
        let hips: i32 = r.id(&s!("hips"));
        let hb: Ref<rig::Bone> = r.get(hips);
        let W: Arr<f64> = Q::euler(pit - slope, 0., roll + bank);
        let o: Arr<f64> = Q::rot(&W, 0., 0., -self.len.get() / 2.);
        p.root.set(0, o[0]);
        p.root.set(1, y + o[1]);
        p.root.set(2, z + o[2] + self.len.get() / 2.);
        p.q.set(hips, W.clone());
        p.set(&s!("belly"), -bl, 0., 0.);
        p.set(&s!("head"), hd - pit * 0.5, s.look.get() * 0.7, 0.);
        p.set(&s!("jawL"), 0., 0., -jaw);
        p.set(&s!("jawR"), 0., 0., jaw);
        let hp: Arr<f64> = arr![hb.x.get() + p.root[0], hb.y.get() + p.root[1], hb.z.get() + p.root[2]];
        {
            let mut i: i32 = 0;
            while i < self.pairs.get() {
                for k in 0..2 {
                    let nm: Str = cat!(i, if k == 0 { s!("L") } else { s!("R") });
                    let a: i32 = r.id(&cat!("leg", nm));
                    let b: i32 = r.id(&cat!("low", nm));
                    let e: i32 = r.id(&cat!("tip", nm));
                    let sg: i32 = if k == 0 { 1 } else { -1 };
                    let u: f64 = ((s.phase.get() + ((i + k) % 2) as f64 * 0.5 + i as f64 * 0.07) % 1. + 1.) % 1.;
                    let mut zz: f64 = Default::default();
                    let mut up: f64 = Default::default();
                    if u < D {
                        zz = 0.5 - u / D;
                        up = 0.;
                    } else {
                        let q: f64 = (u - D) / (1. - D);
                        zz = q * q * (3. - 2. * q) - 0.5;
                        up = (PI * q).sin();
                    }
                    let j: Ref<rig::Bone> = r.get(a);
                    let g: Ref<rig::Bone> = r.get(e);
                    let q0: Arr<f64> = Q::rot(&W, j.x.get() - hb.x.get(), j.y.get() - hb.y.get(), j.z.get() - hb.z.get());
                    let jp: Arr<f64> = arr![hp[0] + q0[0], hp[1] + q0[1], hp[2] + q0[2]];
                    let amp: f64 = cyc * D * on;
                    let mut th: f64 = if i == 0 { s.rear.get() } else { 0. };
                    if i == 0 && s.attack.get() >= 0. && s.kind.get() == 0 { th = max(th, Crawler::key(s.attack.get(), &arr![0., 0., 0.18, 1., 0.32, 0.2, 0.5,
                        0.])); }
                    let tg: Arr<f64> = arr![g.x.get() * (1. - s.fold.get() * 0.45) - sg as f64 * th * self.reach.get() * 0.30, g.y.get()
                        + up * on * self.high.get() * 0.38 + s.lift[i * 2 + k] + th * self.high.get() * (1.5 + 0.2 * (t * 9. + k as f64).sin()), g.z.get()
                        + zz * amp + th * self.fan.get() * 0.55 + z * 0.35 - sg as f64 * zz * s.turn.get() * self.reach.get() * 0.5];
                    let q: Arr<Arr<f64>> = Motion::limb(&r, &jp, a, b, e, &tg, &arr![sg as f64 * 0.25, 1., 0.]);
                    p.q.set(a, Q::mul(&Q::inv(&W), &q[0]));
                    p.q.set(b, Q::mul(&Q::inv(&q[0]), &q[1]));
                    p.q.set(e, Q::id());
                }
                i += 1;
            }
        }
    }
}

/// What one creature is doing. attack counts seconds into a bite or spit, or is -1; rear 0 to 1 lifts the front as a threat.
#[derive(Default)]
#[repr(C)]
pub struct State {
    pub speed: Var<f64>,
    pub turn: Var<f64>,
    pub phase: Var<f64>,
    pub time: Var<f64>,
    pub seed: Var<f64>,
    pub look: Var<f64>,
    pub rear: Var<f64>,
    pub attack: Var<f64>,
    pub hurt: Var<f64>,
    pub fold: Var<f64>,
    pub kind: Var<i32>,
    pub lift: Fin<Arr<f64>>,
}
impl rt::Obj for State {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 4, name: "engine.anim.Crawler$State", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.lift, to); }
}
#[allow(dead_code)]
impl State {
    pub fn new() -> Ref<State> {
        let it = Ref::<State>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.attack.set(-1.);
        self.hurt.set(-1.);
        Fin::init(&self.lift, Arr::<f64>::new(12));
    }
}

