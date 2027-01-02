#[allow(unused_imports)]
use crate::prelude::*;

/// The body underneath everything else: skin with muscles, and underwear that never comes off. Drawn up once in the measures of the hero and fitted to other
/// bodies by moving joints, hips, waist, chest and shoulders to where they have them. The hero has a body from Tripo (res/bodies, see own); what is drawn up
/// here says which part of it is what. Sizes of single muscles are not sculpted here, they come from the flesh bones (see Person.shape).
#[derive(Default)]
#[repr(C)]
pub struct Bare {
    pub f: Fin<Ref<dress::Fit>>,
    pub b: Fin<Ref<Biped>>,
    pub s: Fin<Ref<Sculpt>>,
    pub rig: Fin<Ref<Rig>>,
    pub sh: Fin<f64>,
    pub arm: Fin<f64>,
    pub man: Fin<bool>,
    pub ys: Var<Arr<f64>>,
    pub ws: Var<Arr<f64>>,
    pub ds: Var<Arr<f64>>,
    pub above: Var<Ref<sculpt::Group>>,
}
impl rt::Obj for Bare {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 141, name: "hp.Bare", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.f, to);
        rt::cycles::see(&self.b, to);
        rt::cycles::see(&self.s, to);
        rt::cycles::see(&self.rig, to);
        rt::cycles::see(&self.ys, to);
        rt::cycles::see(&self.ws, to);
        rt::cycles::see(&self.ds, to);
        rt::cycles::see(&self.above, to);
    }
}
/// What all of `Bare` share.
#[derive(Default)]
pub struct BareStatics {
    pub UNDERWEAR: Fin<Arr<Str>>,
    pub COLORS: Fin<Arr<i32>>,
    // ------------------------------------------------------------ from the hero's measures to those of this body
    pub Y: Fin<Arr<f64>>,
}
static BARE_STATICS: rt::shared::Statics<BareStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Bare {
    pub const W: i32 = 0xffffff;
    pub const DIM: i32 = 0xc8c8c8;
    #[inline]
    pub fn st() -> &'static BareStatics { BARE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BareStatics) {
        Fin::init(&st.UNDERWEAR, arr![s!("Shorts and vest"), s!("Trunks"), s!("Long johns"), s!("Linen wraps"), s!("Bathing suit")]);
        Fin::init(&st.COLORS, arr![0xe8e0cc, 0x4a5a70, 0x8a3038, 0x2f7a6a, 0x3a3440, 0xc89a48, 0x7a5a8a, 0xd88a8a]);
        Fin::init(&st.Y, arr![-0.1, 0.02, 0.085, 0.4815, 0.90, 0.985, 1.13, 1.285, 1.385, 1.48, 1.8]);
    }
    pub fn new(f: &Ref<dress::Fit>, female: bool) -> Ref<Bare> {
        let it = Ref::<Bare>::alloc(); it.construct(f, female); it
    }
    pub fn construct(&self, f: &Ref<dress::Fit>, female: bool) {
        Fin::init(&self.f, f.clone());
        Fin::init(&self.b, f.b.clone());
        Fin::init(&self.rig, self.b.rig());
        Fin::init(&self.s, Sculpt::new(&self.rig));
        Fin::init(&self.sh, self.b.leg.get() + self.b.torso.get());
        Fin::init(&self.arm, self.b.arm.get());
        Fin::init(&self.man, !female);
    }
    pub fn done(&self) -> Ref<cast::Model> {
        let m: Ref<cast::Model> = cast::Model::new();
        m.rig.set(self.rig.clone());
        m.s.set(self.s.clone());
        m.height.set(1.74);
        m
    }
    pub fn measure(&self) {
        let h: Ref<dress::Fit> = Dress::st().HERO.clone();
        let foot: f64 = self.f.k;
        let t: f64 = self.f.th / h.th;
        let c: f64 = self.f.ca / h.ca;
        self.ys.set(arr![-0.1, 0.02, 0.085, self.b.leg.get() * 0.535, self.b.leg.get(), self.f.hy, self.f.wy, self.f.cy, self.sh.get(), self.sh.get()
            + self.b.neck.get(), self.sh.get() + self.b.neck.get() + 0.32]);
        self.ws.set(arr![foot, foot, self.f.an / h.an, self.f.kn / h.kn, t, self.f.hx / h.hx, self.f.wx / h.wx, self.f.cx / h.cx,
            self.b.shoulder.get() / 0.165, 1., 1.]);
        self.ds.set(arr![foot, foot, self.f.an / h.an, self.f.kn / h.kn, t, self.f.hz / h.hz, self.f.wz / h.wz, self.f.cz / h.cz, self.f.cz / h.cz, 1., 1.]);
    }
    pub fn at(v: &Arr<f64>, y: f64) -> f64 {
        let mut i: i32 = 0;
        while i < Bare::st().Y.len() - 2 && y > Bare::st().Y[i + 1] { i += 1; }
        let t: f64 = (y - Bare::st().Y[i]) / (Bare::st().Y[i + 1] - Bare::st().Y[i]);
        v[i] + (v[i + 1] - v[i]) * t
    }
    /// Where a point of the hero lies on this body, and how much wider, higher and deeper things are there.
    pub fn map(&self, x: f64, y: f64, z: f64, limb: bool) -> Arr<f64> {
        if self.ys.peek().is_null() { self.measure(); }
        let w: f64 = Bare::at(self.ws.peek(), y);
        let d: f64 = Bare::at(self.ds.peek(), y);
        let mut X: f64 = Default::default();
        if limb {
            let c: f64 = 0.085 + 0.010 * max(0., min(1., (0.90 - y) / 0.42));
            let m: f64 = self.b.hip_w.get() + (c - 0.085);
            X = m + (x.abs() - c) * w;
        } else { X = x.abs() * w; }
        let u: f64 = (Bare::at(self.ys.peek(), y + 0.02) - Bare::at(self.ys.peek(), y - 0.02)) / 0.04;
        arr![X * signum(x), Bare::at(self.ys.peek(), y), z * d, w, u, d]
    }
    pub fn limb(n: &Str) -> bool { n.starts_with(&s!("leg")) || n.starts_with(&s!("shin")) || n.starts_with(&s!("foot")) }
    pub fn ball(&self, n: &Str, x: f64, y: f64, z: f64, rx: f64, ry: f64, rz: f64, k: f64) -> Ref<Bare> {
        let p: Arr<f64> = self.map(x, y, z, Bare::limb(n));
        self.s.ball(n, p[0], p[1], p[2], rx * p[3], ry * p[4], rz * p[5], Bare::W, k);
        me(self)
    }
    pub fn cone(&self, n: &Str, x: f64, y: f64, z: f64, X: f64, Yy: f64, Z: f64, r0: f64, r1: f64, k: f64) -> Ref<Bare> {
        let p: Arr<f64> = self.map(x, y, z, Bare::limb(n));
        let q: Arr<f64> = self.map(X, Yy, Z, Bare::limb(n));
        self.s.cone(n, p[0], p[1], p[2], q[0], q[1], q[2], r0 * (p[3] + p[5]) / 2., r1 * (q[3] + q[5]) / 2., Bare::W, k);
        me(self)
    }
    pub fn both(&self) -> Ref<Bare> {
        self.s.mirror();
        me(self)
    }
    /// Turns the last volume.
    pub fn turn(&self, x: f64, y: f64, z: f64) -> Ref<Bare> {
        self.s.turn(x, y, z);
        me(self)
    }
    /// Something along the arm: t runs from the shoulder (0) over the elbow (1) to the wrist (2), out points away from the body, z forward.
    pub fn limb_9(&self, t0: f64, o0: f64, z0: f64, t1: f64, o1: f64, z1: f64, r0: f64, r1: f64, k: f64) -> Ref<Bare> {
        let g: f64 = if t0 < 1. { self.f.ua / 0.043 } else { self.f.fa / 0.037 };
        let a: f64 = self.arm.get() / 2.;
        let n: Str = if t0 < 1. { s!("armL") } else { s!("foreL") };
        self.s.cone(&n, self.b.shoulder.get() + a * t0 * 0.5 + o0 * g * 0.866, self.sh.get() - a * t0 * 0.866 + o0 * g * 0.5, z0 * g, self.b.shoulder.get()
            + a * t1 * 0.5 + o1 * g * 0.866, self.sh.get() - a * t1 * 0.866 + o1 * g * 0.5, z1 * g, r0 * g, r1 * g, Bare::W, k).mirror();
        me(self)
    }
    /// The bare skin of a hero as a volume, for clothes that have to follow its bones.
    pub fn skin(f: &Ref<dress::Fit>, man: bool) -> Ref<sculpt::Group> {
        let k: Ref<Bare> = Bare::new(f, !man);
        k.s.group_2(0.01, Sculpt::SKIN).blend(0.033).sides();
        k.skin_3(0., 0.085, true);
        k.own(0.);
        k.s.current()
    }
    /// Lays the surface of the finished body, g metres further out, over what was drawn up last. Neck and wrists stay as they are, head and hands grow out of
    /// them.
    pub fn own(&self, g: f64) { self.own_2(g, false); }
    /// trunk: without the arms, for what has no sleeves.
    pub fn own_2(&self, g: f64, trunk: bool) {
        let o: Ref<crate::engine::anim::body::Body> = if self.f == Dress::st().HERO { crate::engine::anim::body::Body::of(&(if self.man.get() { s!("man") } else { s!("woman") })) } else { Ref::NULL };
        if g > 0. {
            let k: Ref<Bare> = Bare::new(&self.f, !self.man.get());
            k.s.group_2(0.01, Sculpt::SKIN).blend(0.033).sides();
            k.skin_3(0., 0.085, true);
            k.own(0.);
            self.s.like(&k.s.current());
        }
        if o.is_null() { return; }
        let ex: f64 = self.arm.get() * 0.5;
        let ey: f64 = -self.arm.get() * 0.866;
        self.s.given(&o, g, &{
            let this = me(self);
            fun!(move |x: f64, y: f64, z: f64| {
                let t: f64 = ((x.abs() - this.b.shoulder.get()) * ex + (y - this.sh.get()) * ey) / (this.arm.get() * this.arm.get());
                let n: f64 = 1. - Bare::ease(1.478, 1.492, y) * (1. - Bare::ease(0.085, 0.125, x.abs()));
                return if trunk { n * (1. - Bare::ease(0.130, 0.157, x.abs()) * Bare::ease(1.16, 1.24, y)) } else { min(n, 1. - Bare::ease(0.80, 0.95,
                    t) * Bare::ease(0.20, 0.26, x.abs())) };
            })
        });
    }
    pub fn ease(a: f64, b: f64, v: f64) -> f64 {
        let t: f64 = max(0., min(1., (v - a) / (b - a)));
        t * t * (3. - 2. * t)
    }
    // ------------------------------------------------------------ skin
    /// The bare body. Skin takes tint 1, the smallest underwear, which is always there, tint 2. head: with head and hands, for whoever has none yet.
    pub fn body(fit: &Ref<dress::Fit>, female: bool, ears: i32, head: bool) -> Ref<cast::Model> {
        let d: Ref<Bare> = Bare::new(fit, female);
        let s: Ref<Sculpt> = d.s.clone();
        let man: bool = d.man.get();
        let hero: bool = *fit == Dress::st().HERO;
        s.stump.set(0xb83a44);
        let cell: f64 = if hero { 0.0058 } else { 0.0088 };
        if head {
            Dress::head_6(&s, ears, 1, 1., 0., man);
            s.group_2(0.0036, Sculpt::SKIN).blend(0.012);
            Fingers::sculpt(&s, &d.b, 1., Bare::W, 0xffd4cc, 0.0238);
            s.every(1, 8);
        }
        // one skin from the shoulders to the toes; under it the same body once more with all of its muscles
        s.group_2(cell, Sculpt::SKIN).blend(0.033).sides();
        d.skin_3(0., 0.085, true);
        if hero {
            s.cone(&s!("chest"), 0., 1.40, -0.014, 0., 1.480, -0.026, 0.044, 0.032, Bare::W, 0.02).tint(1).throat(1.425, 0.080);
        }
        d.own(0.);
        s.fine();
        d.torso_muscles();
        d.arm_muscles();
        d.fore_muscles();
        d.thigh_muscles();
        d.shin_muscles();
        s.group_2(cell, Sculpt::CLOTH).blend(0.033).sides();
        d.brief(0.0045);
        s.every(2, 1);
        if !man {
            s.group_2(cell, Sculpt::CLOTH).blend(0.035);
            d.band(0.0060, 1.232, 1.352);
            s.every(2, 1);
        }
        let m: Ref<cast::Model> = d.done();
        m.set.set(if head { 1 } else { 0 });
        m
    }
    /// The skin of the hero as body() has it, with its muscles as the fine surface: for Sculpt.raised.
    pub fn muscles(female: bool) -> Ref<crate::engine::anim::sculpt::Group> {
        let d: Ref<Bare> = Bare::new(&Dress::st().HERO, female);
        d.s.group_2(0.0058, Sculpt::SKIN).blend(0.033).sides();
        d.skin_3(0., 0.085, true);
        let g = d.s.g.get();
        d.s.fine();
        d.torso_muscles();
        d.arm_muscles();
        d.fore_muscles();
        d.thigh_muscles();
        d.shin_muscles();
        g
    }
    /// The whole body, g thicker than it is, down to a height; every part in its own zone, in tint 1.
    pub fn skin_3(&self, g: f64, low: f64, feet: bool) {
        let mut n: i32 = self.s.count();
        self.trunk(g);
        self.s.every_3(1, 1, n);
        n = self.s.count();
        self.arms(g);
        self.s.every_3(1, 2, n);
        n = self.s.count();
        self.fores(g);
        self.s.every_3(1, 3, n);
        n = self.s.count();
        self.thighs(g);
        self.s.every_3(1, 4, n);
        if low < 0.5 {
            n = self.s.count();
            self.shins(g, low);
            self.s.every_3(1, 5, n);
        }
        if feet {
            n = self.s.count();
            self.feet();
            self.s.every_3(1, 6, n);
        }
    }
    /// Chest, waist and hips, g thicker than the skin.
    pub fn trunk(&self, g: f64) {
        self.ball(&s!("chest"), 0., 1.285, 0., 0.126 + g, 0.112 + g, 0.083 + g, 0.04);
        self.cone(&s!("chest"), 0.05, 1.372, -0.006, 0.140, 1.368, -0.002, 0.038 + g, 0.043 + g, 0.05).both();
        self.cone(&s!("chest"), 0.020, 1.445, -0.018, 0.105, 1.396, -0.012, (if self.man.get() { 0.024 } else { 0.015 }) + g,
            (if self.man.get() { 0.028 } else { 0.018 }) + g, 0.04).both();
        if self.man.get() { self.ball(&s!("chest"), 0.054, 1.300, 0.036, 0.058 + g, 0.048 + g, 0.042 + g, 0.04).both(); }
        self.ball(&s!("spine"), 0., 1.13, 0., 0.098 + g, 0.115 + g, 0.071 + g, 0.07);
        self.ball(&s!("hips"), 0., 0.985, -0.002, 0.112 + g, 0.080 + g, 0.078 + g, 0.07);
        self.ball(&s!("hips"), 0.054, 0.945, -0.030, 0.058 + g, 0.064 + g, 0.052 + g, 0.03).both();
    }
    pub fn arms(&self, g: f64) {
        self.limb_9(0., 0., 0., 1., 0., 0., 0.0420 + g, 0.0335 + g, 0.03);
        self.limb_9(0.03, 0.006, 0., 0.26, 0.005, 0., 0.0480 + g, 0.0420 + g, 0.05);
        self.limb_9(0.40, 0., 0.007, 0.68, 0., 0.006, 0.0375 + g, 0.0350 + g, 0.03);
        self.limb_9(0.34, 0., -0.008, 0.64, 0., -0.007, 0.0390 + g, 0.0345 + g, 0.03);
    }
    pub fn fores(&self, g: f64) {
        self.limb_9(1., 0., 0., 1.98, 0., 0., 0.0335 + g, 0.0235 + g, 0.03);
        self.limb_9(1.14, 0.004, 0.003, 1.44, 0.002, 0.002, 0.0365 + g, 0.0300 + g, 0.04);
    }
    pub fn thighs(&self, g: f64) {
        self.cone(&s!("legL"), 0.080, 0.915, -0.004, 0.094, 0.50, 0.010, 0.070 + g, 0.0420 + g, 0.05).both();
        self.cone(&s!("legL"), 0.090, 0.82, 0.010, 0.096, 0.62, 0.014, 0.061 + g, 0.0480 + g, 0.05).both();
        self.cone(&s!("legL"), 0.086, 0.80, -0.016, 0.093, 0.60, -0.006, 0.052 + g, 0.0410 + g, 0.05).both();
    }
    pub fn shins(&self, g: f64, low: f64) {
        self.ball(&s!("shinL"), 0.094, 0.492, 0.016, 0.0405 + g, 0.046, 0.0400 + g, 0.05).both();
        self.cone(&s!("shinL"), 0.095, 0.47, 0.008, 0.100, 0.10, -0.022, 0.0400 + g, 0.0280 + g, 0.04).both();
        self.ball(&s!("shinL"), 0.098, 0.372, -0.018, 0.0440 + g, 0.088 + g, 0.0400 + g, 0.05).both();
    }
    pub fn feet(&self) {
        self.cone(&s!("footL"), 0.100, 0.062, -0.030, 0.104, 0.034, 0.078, 0.034, 0.028, 0.02).both();
        self.ball(&s!("footL"), 0.106, 0.028, 0.092, 0.036, 0.024, 0.034, 0.02).both();
        for i in 0..5 {
            let x: f64 = 0.083 + i as f64 * 0.0125;
            let z: f64 = 0.120 - (i * i) as f64 * 0.0016;
            let r: f64 = if i == 0 { 0.0118 } else { 0.0088 - i as f64 * 0.0004 };
            self.ball(&s!("footL"), x, 0.017, z, r, r * 0.9, r * 1.35, 0.006).both();
        }
        self.ball(&s!("footL"), 0.101, 0.045, -0.045, 0.029, 0.032, 0.026, 0.02).both();
        self.s.box_(&s!("footL"), 0., -0.03, 0., 1., 0.034, 1., 0.002, Bare::W, 0.).hole();
    }
    // ------------------------------------------------------------ muscles: only the light on them is drawn, as strongly as the body is trained
    pub fn torso_muscles(&self) {
        if self.man.get() {
            self.ball(&s!("chest"), 0.060, 1.306, 0.044, 0.062, 0.047, 0.039, 0.009).turn(0., 0., -0.22).both();
            self.ball(&s!("chest"), 0.094, 1.330, 0.030, 0.044, 0.034, 0.038, 0.012).both();
        }
        self.cone(&s!("chest"), 0.014, 1.392, 0.058, 0.135, 1.398, 0.020, 0.0085, 0.0075, 0.006).both();
        for i in 0..3 {
            self.ball(&(if i == 0 { s!("chest") } else { s!("spine") }), 0.0285, 1.192 - i as f64 * 0.052, 0.050 + (if i == 0 { 0.005 } else { 0.001 }),
                0.0310, 0.0290, 0.0250, 0.010).both();
        }
        self.ball(&s!("spine"), 0.026, 1.026, 0.046, 0.028, 0.050, 0.029, 0.010).both();
        self.ball(&s!("spine"), 0.076, 1.105, 0.024, 0.030, 0.074, 0.046, 0.012).turn(0., 0., 0.18).both();
        for i in 0..3 {
            self.cone(&s!("chest"), 0.112 - i as f64 * 0.004, 1.250 - i as f64 * 0.030, 0.008, 0.088 - i as f64 * 0.002, 1.232 - i as f64 * 0.030, 0.046,
                0.0140, 0.0120, 0.010).both();
        }
        self.ball(&s!("chest"), 0.084, 1.222, -0.040, 0.050, 0.104, 0.046, 0.008).turn(0., 0., 0.16).both();
        self.ball(&s!("chest"), 0.046, 1.338, -0.062, 0.050, 0.056, 0.028, 0.007).both();
        self.ball(&s!("chest"), 0.082, 1.302, -0.058, 0.034, 0.044, 0.028, 0.006).both();
        self.cone(&s!("spine"), 0.025, 1.200, -0.056, 0.023, 1.020, -0.056, 0.024, 0.023, 0.004).both();
        self.ball(&s!("hips"), 0.056, 0.945, -0.040, 0.056, 0.060, 0.050, 0.006).both();
        self.cone(&s!("hips"), 0.108, 1.010, 0.020, 0.070, 0.930, 0.062, 0.012, 0.010, 0.005).both();
    }
    pub fn arm_muscles(&self) {
        self.limb_9(0.02, 0.010, 0.020, 0.40, 0.006, 0.012, 0.036, 0.016, 0.005);
        self.limb_9(0.02, 0.016, -0.002, 0.46, 0.010, 0., 0.040, 0.014, 0.005);
        self.limb_9(0.02, 0.010, -0.022, 0.40, 0.006, -0.014, 0.036, 0.016, 0.010);
        self.limb_9(0.36, -0.004, 0.017, 0.84, -0.002, 0.014, 0.0265, 0.020, 0.005);
        self.limb_9(0.30, 0.010, -0.018, 0.74, 0.009, -0.016, 0.0235, 0.017, 0.005);
        self.limb_9(0.36, -0.010, -0.018, 0.76, -0.008, -0.015, 0.0215, 0.016, 0.005);
    }
    pub fn fore_muscles(&self) {
        self.limb_9(1., 0.012, 0.016, 1.50, 0.006, 0.012, 0.0205, 0.013, 0.004);
        self.limb_9(1.04, -0.010, 0.012, 1.56, -0.006, 0.008, 0.0215, 0.013, 0.004);
        self.limb_9(1.06, 0.008, -0.014, 1.60, 0.004, -0.009, 0.0225, 0.012, 0.004);
    }
    pub fn thigh_muscles(&self) {
        self.cone(&s!("legL"), 0.086, 0.860, 0.034, 0.094, 0.600, 0.034, 0.034, 0.026, 0.006).both();
        self.cone(&s!("legL"), 0.118, 0.800, 0.014, 0.114, 0.570, 0.018, 0.036, 0.024, 0.006).both();
        self.cone(&s!("legL"), 0.064, 0.700, 0.024, 0.076, 0.555, 0.026, 0.026, 0.024, 0.006).both();
        self.cone(&s!("legL"), 0.076, 0.820, -0.032, 0.082, 0.560, -0.022, 0.034, 0.020, 0.006).both();
        self.cone(&s!("legL"), 0.106, 0.810, -0.032, 0.108, 0.560, -0.020, 0.034, 0.020, 0.006).both();
        self.cone(&s!("legL"), 0.048, 0.860, 0.004, 0.070, 0.660, 0.004, 0.036, 0.022, 0.008).both();
        self.ball(&s!("legL"), 0.094, 0.508, 0.044, 0.022, 0.026, 0.014, 0.006).both();
    }
    pub fn shin_muscles(&self) {
        self.ball(&s!("shinL"), 0.080, 0.378, -0.030, 0.025, 0.076, 0.028, 0.005).both();
        self.ball(&s!("shinL"), 0.113, 0.388, -0.028, 0.024, 0.070, 0.026, 0.005).both();
        self.cone(&s!("shinL"), 0.093, 0.450, 0.038, 0.099, 0.170, 0.008, 0.012, 0.009, 0.006).both();
        self.cone(&s!("shinL"), 0.118, 0.420, 0.012, 0.108, 0.200, -0.004, 0.020, 0.012, 0.005).both();
        self.cone(&s!("shinL"), 0.099, 0.260, -0.034, 0.100, 0.105, -0.046, 0.012, 0.009, 0.006).both();
        self.ball(&s!("shinL"), 0.094, 0.490, 0.040, 0.021, 0.024, 0.016, 0.006).both();
    }
    // ------------------------------------------------------------ underwear
    /// The smallest there is: it belongs to the body and cannot be taken off.
    pub fn brief(&self, g: f64) {
        self.ball(&s!("hips"), 0., 0.985, -0.002, 0.112 + g, 0.080 + g, 0.078 + g, 0.06);
        self.ball(&s!("hips"), 0.054, 0.945, -0.030, 0.058 + g, 0.064 + g, 0.052 + g, 0.03).both();
        self.cone(&s!("legL"), 0.080, 0.915, -0.004, 0.083, 0.835, 0., 0.069 + g, 0.066 + g, 0.05).both();
        self.cone(&s!("hips"), 0., 0.915, 0., 0., 0.86, 0., 0.055, 0.040, 0.05);
        self.own(g);
        self.cut(1.030, true);
        self.cut(0.845, false);
    }
    /// A band around the chest from y0 to y1, held by two straps.
    pub fn band(&self, g: f64, y0: f64, y1: f64) {
        self.ball(&s!("chest"), 0., 1.285, 0., 0.126 + g, 0.112 + g, 0.083 + g, 0.04);
        self.cone(&s!("chest"), 0.05, 1.372, -0.006, 0.140, 1.366, -0.002, 0.038 + g, 0.042 + g, 0.05).both();
        self.ball(&s!("spine"), 0., 1.13, 0., 0.098 + g, 0.115 + g, 0.071 + g, 0.07);
        self.own_2(g, true);
        self.cut(y0, false);
        // neck and arms stay free, straps are left over the shoulders
        let n: Arr<f64> = self.map(0., y1 + 0.060, 0., false);
        self.s.ball(&s!("chest"), 0., n[1], 0.02 * n[5], 0.075 * n[3], 0.099 * n[4], 0.18 * n[5], Bare::W, 0.).hole();
        self.sleeves(0.60);
        if self.f == Dress::st().HERO { self.cut(1.418, true); }
    }
    /// Cuts everything above (or below) a height.
    pub fn cut(&self, y: f64, above: bool) {
        let Yy: f64 = self.map(0., y, 0., false)[1];
        self.s.box_(&s!("hips"), 0., Yy + (if above { 1 } else { -1 }) as f64, 0., 2., 1., 2., 0.001, Bare::W, 0.).hole();
    }
    pub fn sleeves(&self, w: f64) {
        if self.f == Dress::st().HERO {
            // one clean cut from the strap down to the armpit
            self.s.box_(&s!("chest"), 0.132_f64 + 0.15, 1.292_f64 + 0.25, 0., 0.15, 0.25, 0.30, 0.012, Bare::W, 0.).hole().mirror();
            // and a rounder bite under the arm, so no flap stays there
            self.s.cone(&s!("chest"), 0.196, 1.350, -0.005, 0.300, 1.130, -0.005, 0.070, 0.064, Bare::W, 0.).hole().mirror();
            return;
        }
        let x: f64 = self.b.shoulder.get() * 1.02;
        let wide: f64 = if self.f == Dress::st().HERO { 0.078 } else { 0.068 };
        self.s.ball(&s!("chest"), x + 0.052, self.sh.get() - 0.010, 0., wide * self.f.k, 0.100, 0.14, Bare::W, 0.).hole().mirror();
    }
    /// Trims everything between two heights of the hero.
    pub fn trim(&self, y0: f64, y1: f64) { self.s.band(self.map(0., y0, 0., false)[1], self.map(0., y1, 0., false)[1], 2); }
    /// Legs of cloth down to a height, wider at the hem by some.
    pub fn trousers(&self, g: f64, low: f64, wide: f64, top: f64, mat: i32, cell: f64) {
        self.s.group_2(cell, mat).blend(0.033).sides();
        self.ball(&s!("hips"), 0., 0.985, -0.002, 0.112 + g, 0.080 + g, 0.078 + g, 0.06);
        self.ball(&s!("spine"), 0., 1.13, 0., 0.098 + g, 0.115 + g, 0.071 + g, 0.07);
        self.ball(&s!("hips"), 0.054, 0.945, -0.030, 0.058 + g, 0.064 + g, 0.052 + g, 0.03).both();
        self.cone(&s!("hips"), 0., 0.930, 0.012, 0., 0.855, 0.008, 0.062 + g * 0.5, 0.050, 0.05);
        self.s.every(1, 1);
        let n: i32 = self.s.count();
        let end: f64 = max(low - 0.02, 0.50);
        let t: f64 = (0.915 - end) / 0.415;
        self.cone(&s!("legL"), 0.080, 0.915, -0.004, 0.080 + t * 0.014, end, -0.004 + t * 0.014, 0.070 + g, 0.070 - t * 0.028 + g + wide, 0.05).both();
        self.cone(&s!("legL"), 0.090, 0.82, 0.010, 0.090 + (0.82 - max(end, 0.62)) * 0.03, max(end, 0.62), 0.012, 0.061 + g, 0.048 + (max(end,
            0.62) - 0.62) * 0.065 + g + wide, 0.05).both();
        self.cone(&s!("legL"), 0.086, 0.80, -0.016, 0.090, max(end, 0.60), -0.010, 0.052 + g, 0.041 + (max(end, 0.60) - 0.60) * 0.055 + g + wide, 0.05).both();
        self.s.every_3(1, 4, n);
        self.own(g);
        self.cut(top, true);
        self.cut(low, false);
        self.above.set(self.s.current());
    }
    pub fn face(&self, y: f64, x: f64) -> f64 { Sculpt::probe(self.above.peek(), x, y, 0., 0., 0., 1., 0.4) }
    /// A shirt without sleeves; deep is how low its neck reaches.
    pub fn vest(&self, g: f64, low: f64, deep: f64, mat: i32, cell: f64) {
        self.s.group_2(cell, mat).blend(0.033).sides();
        self.trunk(g);
        self.own_2(g, true);
        self.cut(low, false);
        let n: Arr<f64> = self.map(0., 1.470, 0., false);
        self.s.ball(&s!("chest"), 0., n[1] + 0.01, 0.018 * n[5], 0.069 * n[3], (1.470 - deep) * n[4], 0.14 * n[5], Bare::W, 0.).hole();
        self.sleeves(0.6);
        if self.f == Dress::st().HERO { self.cut(1.429, true); }
        self.s.every(1, 1);
        self.above.set(self.s.current());
    }
    /// One of five kinds of underwear. Cloth in tint 1, seams and stripes in tint 2.
    pub fn underwear(fit: &Ref<dress::Fit>, female: bool, style: i32) -> Ref<cast::Model> {
        let d: Ref<Bare> = Bare::new(fit, female);
        let s: Ref<Sculpt> = d.s.clone();
        s.stump.set(-1);
        let c: f64 = if *fit == Dress::st().HERO { 0.0058 } else { 0.0090 };
        let thin: f64 = c * 0.62;
        match style {
            0 => {
                d.vest(0.0100, 1.000, 1.345, Sculpt::CLOTH, c);
                d.trousers(0.0120, 0.690, 0.006, 1.045, Sculpt::CLOTH, c);
                d.trim(1.026, 1.060);
                d.trim(0.680, 0.701);
                let x: f64 = 0.014;
                let y: f64 = d.map(0., 1.024, 0., false)[1];
                let z: f64 = d.face(y, x) + 0.003;
                s.group_2(thin, Sculpt::CLOTH).cone(&s!("hips"), x, y, z, x + 0.010, y - 0.045, z + 0.006, 0.0032, 0.0028, Bare::W,
                    0.002).tint(2).zone(1).mirror();
            }
            1 => {
                d.trousers(0.0080, 0.800, 0.001, 1.035, Sculpt::CLOTH, c);
                d.trim(1.010, 1.060);
                d.trim(0.790, 0.809);
                if female {
                    s.group_2(if *fit == Dress::st().HERO { 0.0042 } else { c }, Sculpt::CLOTH).blend(0.033).sides();
                    d.band(0.0090, 1.215, 1.356);
                    s.every(1, 1);
                    d.trim(1.205, 1.232);
                }
            }
            2 => {
                s.group_2(c, Sculpt::KNIT).blend(0.033).sides();
                d.skin_3(0.0100, 0.150, false);
                d.own(0.0100);
                let n: Arr<f64> = d.map(0., 1.470, 0., false);
                s.ball(&s!("chest"), 0., n[1] + 0.03, 0.010 * n[5], 0.056 * n[3], 0.078 * n[4], 0.10 * n[5], Bare::W, 0.).hole();
                d.cut(0.150, false);
                d.trim(1.016, 1.040);
                d.trim(0.140, 0.168);
                s.ball(&s!("foreL"), d.b.shoulder.get() + d.arm.get() * 0.5, d.sh.get() - d.arm.get() * 0.866, 0., 0.046 * d.f.k, 0.046 * d.f.k, 0.046 * d.f.k,
                    Bare::W, 0.).hole().mirror();
                d.above.set(s.current());
                s.group_2(thin, Sculpt::BONE);
                for i in 0..4 {
                    let y: f64 = d.map(0., 1.352 - i as f64 * 0.034, 0., false)[1];
                    s.ball(&s!("chest"), 0., y, d.face(y, 0.) + 0.001, 0.0068, 0.0068, 0.0042, Bare::W, 0.001).tint(2).zone(1);
                }
            }
            3 => {
                d.trousers(0.0080, 0.800, 0.001, 1.030, Sculpt::CLOTH, c);
                s.group_2(c, Sculpt::CLOTH).blend(0.05);
                // a cloth wound around the hips, one end hanging over the other
                d.ball(&s!("hips"), 0., 0.985, -0.002, 0.126, 0.092, 0.094, 0.06);
                d.ball(&s!("spine"), 0., 1.13, 0., 0.112, 0.118, 0.084, 0.07);
                d.ball(&s!("hips"), 0.054, 0.945, -0.034, 0.072, 0.070, 0.064, 0.04).both();
                d.cone(&s!("legL"), 0.080, 0.915, -0.004, 0.092, 0.640, 0.004, 0.088, 0.098, 0.10).both();
                s.every(1, 4);
                let m: i32 = s.count();
                d.cone(&s!("hips"), 0., 0.92, 0., 0., 0.64, 0., 0.086, 0.104, 0.10);
                s.every_3(1, 4, m);
                d.cut(0.655, false);
                d.cut(1.045, true);
                d.trim(1.032, 1.060);
                d.trim(1.000, 1.014);
                d.trim(0.645, 0.668);
                d.above.set(s.current());
                let x: f64 = d.map(0.052, 0., 0., false)[0];
                let y: f64 = d.map(0., 1.018, 0., false)[1];
                let z: f64 = d.face(y, x) + 0.008;
                s.group_2(thin, Sculpt::CLOTH).ball(&s!("hips"), x, y, z, 0.018, 0.015, 0.013, Bare::W, 0.004).tint(2).zone(1).sheet(&s!("legL"), x, y,
                    z - 0.002, x + 0.020, y - 0.150, z + 0.016, 0.012, 0.020, 0.0045, 0.003, Bare::W, 0.003).tint(2).zone(1).sheet(&s!("legL"), x + 0.006, y,
                    z - 0.004, x + 0.046, y - 0.115, z + 0.008, 0.011, 0.018, 0.0045, 0.003, Bare::W, 0.003).tint(2).zone(1);
                if female {
                    s.group_2(c, Sculpt::CLOTH).blend(0.033).sides();
                    d.band(0.0095, 1.205, 1.340);
                    s.every(1, 1);
                    d.trim(1.216, 1.228);
                    d.trim(1.244, 1.256);
                    d.trim(1.272, 1.284);
                } else {
                    s.group_2(thin, Sculpt::CLOTH);
                    d.limb_9(1.52, 0., 0., 1.86, 0., 0., 0.0335, 0.0290, 0.004);
                    s.every(2, 3);
                }
            }
            _ => {
                d.vest(0.0100, 1.000, 1.375, Sculpt::CLOTH, c);
                for i in 0..6 { d.trim(1.316 - i as f64 * 0.058, 1.340 - i as f64 * 0.058); }
                let v: Ref<sculpt::Group> = s.current();
                d.trousers(0.0105, 0.660, 0.003, 1.045, Sculpt::CLOTH, c);
                for i in 0..7 { d.trim(1.026 - i as f64 * 0.058, 1.050 - i as f64 * 0.058); }
                d.above.set(v.clone());
                s.group_2(thin, Sculpt::METAL);
                for i in 0..3 {
                    let y: f64 = d.map(0., 1.362 - i as f64 * 0.029, 0., false)[1];
                    s.ball(&s!("chest"), 0., y, d.face(y, 0.) + 0.001, 0.0060, 0.0060, 0.0040, 0xe0b050, 0.001).zone(1);
                }
            }
        }
        d.done()
    }
}

