#[allow(unused_imports)]
use crate::prelude::*;

/// Four-legged animals of any proportion: skeleton, gaits (walk, trot, gallop), idle life, grazing, attacks and flinches.
#[derive(Default)]
#[repr(C)]
pub struct Quad {
    pub len: Var<f64>,
    pub leg: Var<f64>,
    pub width: Var<f64>,
    pub depth: Var<f64>,
    pub neck_up: Var<f64>,
    pub neck_out: Var<f64>,
    pub head_len: Var<f64>,
    pub head_drop: Var<f64>,
    pub hoof: Var<f64>,
    pub tail: Var<f64>,
    pub tail_up: Var<f64>,
    pub stride: Var<f64>,
}
impl rt::Obj for Quad {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 37, name: "engine.anim.Quad", above: &[] };
}
/// What all of `Quad` share.
#[derive(Default)]
pub struct QuadStatics { pub OFF: Fin<Arr<Arr<f64>>>, }
static QUAD_STATICS: rt::shared::Statics<QuadStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Quad {
    #[inline]
    pub fn st() -> &'static QuadStatics { QUAD_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static QuadStatics) {
        Fin::init(&st.OFF, arr![arr![0., 0.5, 0.25, 0.75], arr![0., 0.5, 0.5, 1.], arr![0., 0.12, 0.48, 0.60]]);
    }
    pub fn new() -> Ref<Quad> {
        let it = Ref::<Quad>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.len.set(0.62);
        self.leg.set(0.56);
        self.width.set(0.10);
        self.depth.set(0.10);
        self.neck_up.set(0.22);
        self.neck_out.set(0.16);
        self.head_len.set(0.22);
        self.head_drop.set(0.05);
        self.hoof.set(0.07);
        self.tail.set(0.22);
        self.tail_up.set(-0.1);
        self.stride.set(1.);
    }
    /// The skeleton for a model that brings its own measures, or the usual one.
    pub fn set_rig(&self, name: &Str) -> Ref<Rig> {
        let m: Map<Str, Any> = Models::size(name);
        if m.is_null() { return self.rig(); }
        self.len.set(Json::num(&m.get(&s!("len")), self.len.get()));
        self.leg.set(Json::num(&m.get(&s!("leg")), self.leg.get()));
        self.depth.set(Json::num(&m.get(&s!("depth")), self.depth.get()));
        self.rig().place(&Models::joints(name))
    }
    pub fn rig(&self) -> Ref<Rig> {
        let b: f64 = self.leg.get() + self.depth.get();
        let f: f64 = self.len.get() / 2.;
        let m: f64 = self.leg.get() * 0.52;
        let r: Ref<Rig> = Rig::new();
        r.bone(&s!("hips"), &Str::NULL, &arr![0., b, -f, 0., b, -0.02, self.depth.get() * 1.1]).bone(&s!("chest"), &s!("hips"), &arr![0., b, 0., 0., b, f,
            self.depth.get() * 1.2]).trunk(&arr![s!("hips"), s!("chest")]);
        r.bone(&s!("neck"), &s!("chest"), &arr![0., b + self.depth.get() * 0.3, f, 0., b + self.neck_up.get(), f + self.neck_out.get(),
            self.depth.get() * 0.7]).cut(self.depth.get() * 0.9).bone(&s!("head"), &s!("neck"), &arr![0., b + self.neck_up.get(), f + self.neck_out.get(), 0.,
            b + self.neck_up.get() - self.head_drop.get(), f + self.neck_out.get() + self.head_len.get(), 0.07]);
        {
            let mut s: i32 = 1;
            while s >= -1 {
                let n: Str = if s > 0 { s!("L") } else { s!("R") };
                r.bone(&cat!("fore", n), &s!("chest"), &arr![s as f64 * self.width.get(), self.leg.get(), f - 0.02, s as f64 * self.width.get(), m, f - 0.01,
                    0.04]).cut(self.depth.get() * 0.62).bone(&cat!("forelo", n), &cat!("fore", n), &arr![s as f64 * self.width.get(), m, f - 0.01,
                    s as f64 * self.width.get(), self.hoof.get(), f - 0.03, 0.035]).cut(self.depth.get() * 0.4).bone(&cat!("foreft", n), &cat!("forelo", n),
                    &arr![s as f64 * self.width.get(), self.hoof.get(), f - 0.03, s as f64 * self.width.get(), 0.02, f + 0.02, 0.03]);
                r.bone(&cat!("hind", n), &s!("hips"), &arr![s as f64 * self.width.get(), self.leg.get(), -f + 0.02, s as f64 * self.width.get(), m, -f - 0.05,
                    0.045]).cut(self.depth.get() * 0.75).bone(&cat!("hindlo", n), &cat!("hind", n), &arr![s as f64 * self.width.get(), m, -f - 0.05,
                    s as f64 * self.width.get(), self.hoof.get(), -f + 0., 0.035]).cut(self.depth.get() * 0.42).bone(&cat!("hindft", n), &cat!("hindlo", n),
                    &arr![s as f64 * self.width.get(), self.hoof.get(), -f, s as f64 * self.width.get(), 0.02, -f + 0.05, 0.03]);
                s -= 2;
            }
        }
        r.bone(&s!("tailA"), &s!("hips"), &arr![0., b + self.depth.get() * 0.4, -f - self.depth.get() * 0.6, 0., b + self.depth.get() * 0.4
            + self.tail.get() * self.tail_up.get(), -f - self.depth.get() * 0.6 - self.tail.get() * 0.5, 0.03]).soft().bone(&s!("tailB"), &s!("tailA"),
            &arr![0., b + self.depth.get() * 0.4 + self.tail.get() * self.tail_up.get(), -f - self.depth.get() * 0.6 - self.tail.get() * 0.5, 0., b
            + self.depth.get() * 0.4 + self.tail.get() * self.tail_up.get() * 2., -f - self.depth.get() * 0.6 - self.tail.get(), 0.03]).soft();
        r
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
    // hind left, hind right, front left, front right for walk, trot and gallop
    pub fn posed(&self, p: &Ref<Pose>, s: &Ref<State>, dt: f64) -> bool {
        let o: Ref<Solver> = Solver::st().core.get();
        let r: Any = if o.is_null() { Any::NULL } else { o.of_1(&p.rig) };
        if r.is_null() { return false; }
        let mut t: Arr<f64> = p.scratch.get();
        if t.is_null() || t.len() != 67 { t = p.scratch.put(Arr::<f64>::new(67)); }
        let v: Arr<f64> = arr![s.phase.get(), s.time.get(), s.seed.get(), s.speed.get(), s.turn.get(), s.buck.get(), s.lean.get(), s.bound.get(),
            s.graze.get(), s.alert.get(), s.look.get(), s.look_up.get(), s.air.get(), s.rest.get(), s.attack.get(), s.hurt.get(), s.kind.get() as f64,
            s.low.get(), s.bob.get(), s.sway.get(), s.carry.get(), s.wind.get(), s.act.get() as f64, s.act_t.get(), s.roll.get(), s.paw.get() as f64,
            s.lift[0], s.lift[1], s.lift[2], s.lift[3]];
        if !o.quad(&r, &arr![self.len.get(), self.leg.get(), self.depth.get(), self.stride.get()], &v, dt, &t) { return false; }
        s.phase.set(v[0]);
        s.time.set(v[1]);
        Solver::give(p, 16, &t);
        t.copy_to(64, &p.root, 0, 3);
        true
    }
    pub fn pose(&self, p: &Ref<Pose>, s: &Ref<State>, dt: f64) {
        if self.posed(p, s, dt) { return; }
        let r: Ref<Rig> = p.rig.clone();
        s.time.add(dt);
        let L: f64 = self.leg.get() / 0.56;
        let v: f64 = s.speed.get() / L.sqrt();
        let run: f64 = Motion::ss(1.6, 2.6, v);
        let gal: f64 = Motion::ss(4., 5.6, v);
        let mut on: f64 = Motion::ss(0.05, 0.5, v);
        let mut cyc: f64 = self.leg.get() * (1.5 + 1. * run + 2.4 * gal) * self.stride.get();
        cyc = max(cyc, s.speed.get() / 3.6);
        // small legs hurry, but nobody's are a blur
        let D: f64 = 0.64 - 0.14 * run - 0.16 * gal;
        let t: f64 = s.time.get() + s.seed.get();
        s.phase.set((s.phase.get() + s.speed.get() / cyc * dt) % 1.);
        let w: f64 = 2. * PI;
        let br: f64 = (t * 1.8).sin();
        let ph: f64 = s.phase.get();
        let step: f64 = min(0.4, 0.30 * self.leg.get());
        let mut tell: f64 = 0.;
        let mut y: f64 = br * 0.006 * L - s.low.get() * self.leg.get();
        let mut z: f64 = 0.;
        let mut pit: f64 = 0.;
        let mut roll: f64 = 0.;
        let mut neck: f64 = (t * 0.5).sin() * 0.05;
        let mut head: f64 = (t * 0.37 + 1.).sin() * 0.06;
        let mut ny: f64 = (t * 0.23).sin() * (t * 0.61).sin() * 0.35 * (1. - on) + s.look.get();
        let mut flex: f64 = 0.;
        let mut fl: f64 = 0.;
        y += (w * (ph * 2. - 0.1)).cos() * 0.022 * s.bob.get() * L * on * (1. - gal) + (w * (ph - 0.55)).cos() * 0.07 * L * gal;
        pit += (w * (ph - 0.30)).sin() * 0.13 * gal;
        flex = (w * (ph + 0.05)).sin() * 0.16 * gal;
        neck += (w * (ph * (if gal > 0.5 { 1 } else { 2 }) as f64 - 0.2)).cos() * 0.07 * on + 0.25 * gal + 0.10 * run;
        head -= 0.12 * gal;
        roll = (w * ph).cos() * 0.03 * s.sway.get() * on * (1. - run);
        neck += s.carry.get() - s.alert.get() * 0.22;
        if s.act.get() == 1 {
            let k: f64 = (min(1., s.act_t.get() / 1.1) * PI).sin();
            let e: f64 = (s.act_t.get() * 34.).sin() * k;
            roll += e * 0.20;
            tell = e * 0.5;
            neck += 0.2 * k;
        } else if s.act.get() == 2 {
            let k: f64 = (min(1., s.act_t.get() / 2.3) * PI).sin();
            pit += 0.26 * k;
            y -= 0.10 * self.leg.get() * k;
            z -= 0.12 * L * k;
            neck -= 0.45 * k;
            head -= 0.2 * k;
        } else if s.act.get() == 3 {
            let k: f64 = (min(1., s.act_t.get() / 2.2) * PI).sin();
            neck += 0.8 * k;
            head += (0.25 + (s.act_t.get() * 19.).sin() * 0.05) * k;
            ny += (s.act_t.get() * 2.6).sin() * 0.4 * k;
        }
        let gz: f64 = s.graze.get() * (1. - on);
        neck += gz * 1.15;
        head += gz * (0.35 + (t * 7.).sin() * 0.06 * Motion::ss(0.7, 1., gz));
        y -= gz * 0.03 * L;
        pit += gz * 0.08;
        ny *= 1. - gz * 0.7;
        if s.rest.get() > 0. {
            let z0: f64 = s.rest.get();
            y -= z0 * self.leg.get() * 0.72;
            neck += z0 * (0.95 + br * 0.02);
            head -= z0 * 0.35;
            ny *= 1. - z0;
        }
        neck -= s.look_up.get() * 0.5;
        head -= s.look_up.get() * 0.4;
        let push: f64 = 0.;
        let mut claw: f64 = -1.;
        if s.attack.get() >= 0. {
            let a: f64 = s.attack.get();
            if s.kind.get() == 0 || s.kind.get() == 5 {
                z = Quad::key(a, &arr![0., 0., 0.18, -0.13, 0.30, 0.26, 0.45, 0.12, 0.75, 0.]) * L;
                y += Quad::key(a, &arr![0., 0., 0.18, -0.10, 0.30, 0.05, 0.45, 0.]) * L;
                pit += Quad::key(a, &arr![0., 0., 0.18, 0.10, 0.30, -0.14, 0.6, 0.]);
                neck += Quad::key(a, &arr![0., 0., 0.18, -0.35, 0.30, 0.42, 0.45, 0.15, 0.75, 0.]);
                head += Quad::key(a, &arr![0., 0., 0.18, -0.35, 0.28, 0.30, 0.5, 0.]);
                if s.kind.get() == 5 {
                    let k: f64 = Quad::key(a, &arr![0.28, 0., 0.34, 1., 0.70, 1., 0.82, 0.]);
                    tell = ((a - 0.28) * 26.).sin() * 0.75 * k;
                    neck += 0.25 * k;
                    z += 0.10 * k * L;
                }
            } else if s.kind.get() == 3 {
                z = Quad::key(a, &arr![0., 0., 0.20, -0.10, 0.32, 0.20, 0.55, 0.08, 0.85, 0.]) * L;
                pit += Quad::key(a, &arr![0., 0., 0.20, -0.30, 0.33, 0.10, 0.7, 0.]);
                roll += s.paw.get() as f64 * Quad::key(a, &arr![0., 0., 0.20, -0.16, 0.33, 0.14, 0.7, 0.]);
                neck += Quad::key(a, &arr![0., 0., 0.20, -0.10, 0.33, 0.15, 0.7, 0.]);
                ny += s.paw.get() as f64 * Quad::key(a, &arr![0., 0., 0.20, 0.25, 0.33, -0.3, 0.7, 0.]);
                claw = a;
            } else if s.kind.get() == 4 {
                y -= Quad::key(a, &arr![0., 0., 0.18, 0.16, 0.50, 0.10, 0.85, 0.]) * self.leg.get();
                roll += Quad::key(a, &arr![0., 0., 0.22, -0.10, 0.42, 0.14, 0.8, 0.]);
                neck += Quad::key(a, &arr![0., 0., 0.2, 0.25, 0.8, 0.]);
                flex += 0.;
            } else if s.kind.get() == 7 {
                pit += Quad::key(a, &arr![0., 0., 0.25, -0.10, 0.75, -0.10, 0.95, 0.]);
                neck += Quad::key(a, &arr![0., 0., 0.12, 0.25, 0.32, -0.75, 0.78, -0.80, 0.95, 0.]);
                head += Quad::key(a, &arr![0., 0., 0.3, -0.45, 0.78, -0.5, 0.95, 0.]) + (a * 60.).sin() * 0.02;
            } else if s.kind.get() == 1 {
                z = Quad::key(a, &arr![0., 0., 0.22, -0.15, 0.36, 0.30, 0.55, 0.10, 0.85, 0.]) * L;
                pit += Quad::key(a, &arr![0., 0., 0.22, 0.12, 0.38, -0.16, 0.7, 0.]);
                neck += Quad::key(a, &arr![0., 0., 0.22, 0.85, 0.36, 0.45, 0.44, -0.45, 0.85, 0.]);
                head += Quad::key(a, &arr![0., 0., 0.22, 0.55, 0.36, 0.3, 0.44, -0.35, 0.85, 0.]);
            } else {
                pit += Quad::key(a, &arr![0., 0., 0.30, -0.75, 0.45, 0.10, 0.8, 0.]);
                y += Quad::key(a, &arr![0., 0., 0.30, 0.20, 0.45, -0.10, 0.8, 0.]) * L;
                fl = Quad::key(a, &arr![0., 0., 0.28, 1., 0.42, 0.]);
            }
        }
        if s.hurt.get() >= 0. {
            let a: f64 = s.hurt.get();
            roll += Quad::key(a, &arr![0., 0., 0.06, 0.18, 0.3, 0.]);
            neck += Quad::key(a, &arr![0., 0., 0.06, -0.4, 0.3, 0.]);
            y -= Quad::key(a, &arr![0., 0., 0.06, 0.05, 0.3, 0.]) * L;
        }
        // Tilt around the centre before solving the legs so planted hooves stay on the ground.
        pit -= 0.42 * s.buck.get() + 0.19 * s.bound.get();
        y += 0.14 * self.leg.get() * s.buck.get();
        fl = max(fl, 0.8 * s.buck.get());
        roll += s.lean.get() * 0.16;
        neck += 0.27 * s.buck.get() - 0.09 * s.bound.get();
        let most: f64 = 0.55 * self.leg.get() / (self.len.get() / 2. + 0.05 * self.leg.get()) * (if s.attack.get() >= 0.
            && s.kind.get() == 2 { 2 } else { 1 }) as f64;
        // no body tips farther than its legs reach
        pit = most * (pit / most).tanh();
        z = 0.55 * self.leg.get() * (z / (0.55 * self.leg.get())).tanh();
        let hl: f64 = (s.lift[0] + s.lift[1]) / 2.;
        let fr: f64 = (s.lift[2] + s.lift[3]) / 2.;
        let slope: f64 = max(-0.6, min(0.6, (fr - hl).atan2(self.len.get())));
        let hips: i32 = r.id(&s!("hips"));
        let chest: i32 = r.id(&s!("chest"));
        let nk: i32 = r.id(&s!("neck"));
        let hd: i32 = r.id(&s!("head"));
        let cy: f64 = max(-step, min(step, (hl + fr) / 2.));
        let side: f64 = (w * ph).sin() * s.wind.get() * on;
        let W: Arr<f64> = Q::euler(pit - slope + flex * 0.5, side, roll - s.turn.get() * 0.05 * on + s.roll.get());
        let mid: Arr<f64> = arr![0., self.leg.get() + self.depth.get() + y + cy, z];
        let hip_o: Arr<f64> = Q::rot(&W, 0., 0., -self.len.get() / 2.);
        p.root.set(0, mid[0] + hip_o[0]);
        p.root.set(1, mid[1] + hip_o[1] - (self.leg.get() + self.depth.get()));
        p.root.set(2, mid[2] + hip_o[2] + self.len.get() / 2.);
        p.q.set(hips, W.clone());
        let C: Arr<f64> = Q::euler(-flex, s.turn.get() * 0.10 * on - side * 1.7, 0.);
        let Wc: Arr<f64> = Q::mul(&W, &C);
        p.q.set(chest, C.clone());
        let Wn: Arr<f64> = Q::mul(&Q::euler(slope * 0.6, s.turn.get() * 0.15, 0.), &Q::mul(&Q::lerp(&Wc, &Q::id(), 0.6), &Q::euler(neck, ny * 0.5, 0.)));
        p.q.set(nk, Q::mul(&Q::inv(&Wc), &Wn));
        let Wh: Arr<f64> = Q::mul(&Q::lerp(&Wn, &Q::euler(neck * 0.3, ny + tell, tell * 0.5), 0.55), &Q::euler(head, ny * 0.25, (t * 0.29).sin() * 0.05));
        p.q.set(hd, Q::mul(&Q::inv(&Wn), &Wh));
        let hp: Arr<f64> = arr![r.bones.at(hips).x.get() + p.root[0], r.bones.at(hips).y.get() + p.root[1], r.bones.at(hips).z.get() + p.root[2]];
        let hb: Ref<rig::Bone> = r.get(hips);
        let cb: Ref<rig::Bone> = r.get(chest);
        let co: Arr<f64> = Q::rot(&W, cb.x.get() - hb.x.get(), cb.y.get() - hb.y.get(), cb.z.get() - hb.z.get());
        let cp: Arr<f64> = arr![hp[0] + co[0], hp[1] + co[1], hp[2] + co[2]];
        let g01: f64 = run;
        let g12: f64 = gal;
        let amp: f64 = cyc * D * (1. - 0.35 * gal);
        for i in 0..4 {
            let front: bool = i > 1;
            let n: Str = if front { s!("fore") } else { s!("hind") };
            let sd: Str = if i % 2 == 0 { s!("L") } else { s!("R") };
            let a: i32 = r.id(&cat!(n, sd));
            let b: i32 = r.id(&cat!(n, "lo", sd));
            let e: i32 = r.id(&cat!(n, "ft", sd));
            let mut off: f64 = Quad::st().OFF[0][i] + (Quad::st().OFF[1][i] - Quad::st().OFF[0][i]) * g01;
            off += (Quad::st().OFF[2][i] - off) * g12;
            let span: f64 = r.bones.at(a).y.get() - r.bones.at(e).y.get();
            let own: f64 = min(1., span / (self.leg.get() * 0.8));
            let wide: f64 = min(amp, 1.15 * span);
            let u: f64 = ((ph + off) % 1. + 1.) % 1.;
            let mut zz: f64 = Default::default();
            let mut up: f64 = Default::default();
            let mut fp: f64 = Default::default();
            if u < D {
                let k: f64 = u / D;
                zz = (0.5 - k) * wide;
                up = 0.;
                fp = if k > 0.7 { (k - 0.7) * 1.6 } else { 0. };
            } else {
                let k: f64 = (u - D) / (1. - D);
                let q: f64 = k * k * (3. - 2. * k);
                zz = (q - 0.5) * wide;
                up = (PI * k).sin() * self.leg.get() * own * (0.16 + 0.14 * run + 0.16 * gal);
                fp = 0.9 * (PI * min(1., k * 1.2)).sin();
            }
            let j: Ref<rig::Bone> = r.get(a);
            let k: Ref<rig::Bone> = r.get(e);
            let par: Ref<rig::Bone> = if front { cb.clone() } else { hb.clone() };
            let Wp: Arr<f64> = if front { Wc.clone() } else { W.clone() };
            let pp: Arr<f64> = if front { cp.clone() } else { hp.clone() };
            let o: Arr<f64> = Q::rot(&Wp, j.x.get() - par.x.get(), j.y.get() - par.y.get(), j.z.get() - par.z.get());
            let jp: Arr<f64> = arr![pp[0] + o[0], pp[1] + o[1], pp[2] + o[2]];
            let tg: Arr<f64> = arr![k.x.get(), k.y.get() + up * on + max(-step, min(step, s.lift[i])), k.z.get() + zz * on];
            if front && fl > 0. {
                tg.add(1, fl * self.leg.get() * 0.75);
                tg.add(2, fl * self.leg.get() * 0.35);
                fp = fl;
                on = max(on, fl);
            }
            if claw >= 0. && front && (if sd.equals(&s!("L")) { 1 } else { -1 }) == s.paw.get() {
                let c: f64 = claw;
                let h: f64 = Quad::key(c, &arr![0., 0., 0.20, 0.72, 0.30, 0.62, 0.46, 0.12, 0.62, 0.]);
                tg.add(1, h * self.leg.get());
                {
                    let was = tg[2]; tg.set(2, was + Quad::key(c, &arr![0., 0., 0.20, 0.62, 0.30, 0.80, 0.46, 0.40, 0.70, 0.]) * self.leg.get());
                };
                {
                    let was = tg[0]; tg.set(0, was + s.paw.get() as f64 * Quad::key(c, &arr![0., 0., 0.20, 0.55, 0.34, -0.45, 0.6, 0.]) * self.leg.get());
                };
                fp = Quad::key(c, &arr![0., 0., 0.18, -0.6, 0.32, 0.9, 0.6, 0.]);
                on = max(on, (if h > 0.02 { 1 } else { 0 }) as f64);
            }
            if s.air.get() > 0. {
                tg.add(1, s.air.get() * self.leg.get() * 0.25);
                tg.add(2, s.air.get() * (if front { 0.15 } else { -0.2 }) * L);
            }
            {
                // a foot never comes up to where its leg begins: a leg may be tucked under, but not turned inside out
                let top: f64 = jp[1] - 0.10 * self.leg.get();
                let room: f64 = 0.28 * self.leg.get();
                if tg[1] > top - room { tg.set(1, top - room * (-(tg[1] - top + room) / room).exp()); }
            }
            let q: Arr<Arr<f64>> = Motion::leg(&r, &jp, a, b, e, &tg, &arr![0., 0., (if front { 1 } else { -1 }) as f64]);
            p.q.set(a, Q::mul(&Q::inv(&Wp), &q[0]));
            p.q.set(b, Q::mul(&Q::inv(&q[0]), &q[1]));
            p.q.set(e, Q::mul(&Q::inv(&q[1]), &Q::axis(1., 0., 0., fp * on)));
        }
    }
}

/// What one animal is doing. Set the inputs each frame, then call pose().
#[derive(Default)]
#[repr(C)]
pub struct State {
    pub buck: Var<f64>,
    pub lean: Var<f64>,
    pub bound: Var<f64>,
    pub speed: Var<f64>,
    pub turn: Var<f64>,
    pub phase: Var<f64>,
    pub time: Var<f64>,
    pub seed: Var<f64>,
    pub graze: Var<f64>,
    pub alert: Var<f64>,
    pub look: Var<f64>,
    pub look_up: Var<f64>,
    pub air: Var<f64>,
    /// 0 to 1: lies down with its head on the ground.
    pub rest: Var<f64>,
    /// Seconds into an attack (or -1), its style: 0 bite, 1 headbutt, 2 stomp.
    pub attack: Var<f64>,
    pub hurt: Var<f64>,
    pub kind: Var<i32>,
    /// Its carriage: how low it goes (share of the leg), bounce, sway, how low the head hangs, winding of the spine.
    pub low: Var<f64>,
    pub bob: Var<f64>,
    pub sway: Var<f64>,
    pub carry: Var<f64>,
    pub wind: Var<f64>,
    /// A small habit: 1 shakes itself, 2 stretches, 3 sniffs; and for how long.
    pub act: Var<i32>,
    pub act_t: Var<f64>,
    /// Whole turns of the body in a blow with the tail or a roll, and the paw that strikes (1 left, -1 right).
    pub spin: Var<f64>,
    pub roll: Var<f64>,
    pub paw: Var<i32>,
    pub lift: Fin<Arr<f64>>,
}
impl rt::Obj for State {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 38, name: "engine.anim.Quad$State", above: &[] };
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
        self.bob.set(1.);
        self.sway.set(1.);
        self.paw.set(1);
        Fin::init(&self.lift, Arr::<f64>::new(4));
    }
}

