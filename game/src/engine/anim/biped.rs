#[allow(unused_imports)]
use crate::prelude::*;

/// The standard two-legged skeleton. Any proportions work with every clip and fighting style.
#[derive(Default)]
#[repr(C)]
pub struct Biped {
    /// Height of the knee as a share of the leg, and of the ankle.
    pub knee: Var<f64>,
    pub ankle: Var<f64>,
    pub leg: Var<f64>,
    pub hip_w: Var<f64>,
    pub torso: Var<f64>,
    pub shoulder: Var<f64>,
    pub arm: Var<f64>,
    pub neck: Var<f64>,
    pub head: Var<f64>,
    pub foot: Var<f64>,
    /// Size of the hands, and whether they have fingers.
    pub hand: Var<f64>,
    pub cape: Var<bool>,
    pub tail: Var<bool>,
    pub fingers: Var<bool>,
    /// Soft parts of the body, see flesh().
    pub flesh: Var<bool>,
    /// Thickness of the body, for its soft parts: half width and depth of the chest, depth of the belly, half width and depth of the hips; then radii of
    /// thigh, calf, upper arm and forearm.
    pub chest_x: Var<f64>,
    pub chest_z: Var<f64>,
    pub waist_z: Var<f64>,
    pub hip_x: Var<f64>,
    pub hip_z: Var<f64>,
    pub thigh: Var<f64>,
    pub calf: Var<f64>,
    pub upper: Var<f64>,
    pub fore: Var<f64>,
}
impl rt::Obj for Biped {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 1, name: "engine.anim.Biped", above: &[] };
}
#[allow(dead_code)]
impl Biped {
    pub fn new() -> Ref<Biped> {
        let it = Ref::<Biped>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.knee.set(0.535);
        self.ankle.set(0.085);
        self.leg.set(0.90);
        self.hip_w.set(0.085);
        self.torso.set(0.485);
        self.shoulder.set(0.165);
        self.arm.set(0.525);
        self.neck.set(0.095);
        self.head.set(0.24);
        self.foot.set(0.15);
        self.hand.set(1.);
        self.cape.set(true);
        self.tail.set(true);
        self.fingers.set(true);
        self.chest_x.set(0.130);
        self.chest_z.set(0.086);
        self.waist_z.set(0.076);
        self.hip_x.set(0.114);
        self.hip_z.set(0.085);
        self.thigh.set(0.070);
        self.calf.set(0.050);
        self.upper.set(0.043);
        self.fore.set(0.037);
    }
    pub fn flesh(&self, cx: f64, cz: f64, wz: f64, hx: f64, hz: f64, th: f64, ca: f64, ua: f64, fa: f64) -> Ref<Biped> {
        self.flesh.set(true);
        self.chest_x.set(cx);
        self.chest_z.set(cz);
        self.waist_z.set(wz);
        self.hip_x.set(hx);
        self.hip_z.set(hz);
        self.thigh.set(th);
        self.calf.set(ca);
        self.upper.set(ua);
        self.fore.set(fa);
        me(self)
    }
    /// Muscles and soft parts, left and right. Their names are used by whoever shapes a body: breast, belly, lat, delt, biceps, triceps, forearm, butt, thigh,
    /// calf.
    pub fn soft(&self, r: &Ref<Rig>) {
        let sh: f64 = self.leg.get() + self.torso.get();
        let a: f64 = self.arm.get() / 2.;
        let k: f64 = self.torso.get() / 0.485;
        r.bone(&s!("belly"), &s!("spine"), &arr![0., self.leg.get() + self.torso.get() * 0.44, self.waist_z.get() * 0.55, 0., self.leg.get()
            + self.torso.get() * 0.40, self.waist_z.get() * 0.60]).flesh(self.chest_x.get() * 0.92, 3.4, 0.016 * k);
        {
            let mut s: i32 = 1;
            while s >= -1 {
                let n: Str = if s > 0 { s!("L") } else { s!("R") };
                r.bone(&cat!("breast", n), &s!("chest"), &arr![s as f64 * self.chest_x.get() * 0.41, sh - self.torso.get() * 0.185, self.chest_z.get() * 0.60,
                    s as f64 * self.chest_x.get() * 0.43, sh - self.torso.get() * 0.195, self.chest_z.get() * 0.72]).flesh(self.chest_x.get() * 0.66, 3.,
                    0.019 * k);
                r.bone(&cat!("lat", n), &s!("chest"), &arr![s as f64 * self.chest_x.get() * 0.72, sh - self.torso.get() * 0.24, -self.chest_z.get() * 0.28,
                    s as f64 * self.chest_x.get() * 0.52, sh - self.torso.get() * 0.44, -self.chest_z.get() * 0.28]).flesh(self.chest_x.get() * 0.66, 6.,
                    0.004 * k);
                let u: Arr<f64> = arr![0.5 * s as f64, -0.866];
                let sx: Arr<f64> = arr![s as f64 * self.shoulder.get(), sh];
                r.bone(&cat!("delt", n), &cat!("arm", n), &arr![sx[0] - u[0] * a * 0.02, sx[1] - u[1] * a * 0.02, 0., sx[0] + u[0] * a * 0.24, sx[1]
                    + u[1] * a * 0.24, 0.]).flesh(self.upper.get() * 1.75, 6.5, 0.004 * k);
                r.bone(&cat!("biceps", n), &cat!("arm", n), &arr![sx[0] + u[0] * a * 0.42, sx[1] + u[1] * a * 0.42, self.upper.get() * 0.55, sx[0]
                    + u[0] * a * 0.72, sx[1] + u[1] * a * 0.72, self.upper.get() * 0.55]).flesh(self.upper.get() * 1.35, 6., 0.005 * k).flexes(&cat!("fore",
                    n), 0.16);
                r.bone(&cat!("triceps", n), &cat!("arm", n), &arr![sx[0] + u[0] * a * 0.36, sx[1] + u[1] * a * 0.36, -self.upper.get() * 0.55, sx[0]
                    + u[0] * a * 0.70, sx[1] + u[1] * a * 0.70, -self.upper.get() * 0.50]).flesh(self.upper.get() * 1.35, 5.4, 0.007 * k);
                r.bone(&cat!("forearm", n), &cat!("fore", n), &arr![sx[0] + u[0] * a * 1.14, sx[1] + u[1] * a * 1.14, 0., sx[0] + u[0] * a * 1.42, sx[1]
                    + u[1] * a * 1.42, 0.]).flesh(self.fore.get() * 1.75, 7., 0.003 * k);
                s -= 2;
            }
        }
        {
            let mut s: i32 = 1;
            while s >= -1 {
                let n: Str = if s > 0 { s!("L") } else { s!("R") };
                let kx: f64 = self.hip_w.get() + 0.01;
                let ky: f64 = self.leg.get() * self.knee.get();
                let L: f64 = self.leg.get() - ky;
                r.bone(&cat!("butt", n), &s!("hips"), &arr![s as f64 * self.hip_x.get() * 0.50, self.leg.get() + self.torso.get() * 0.085,
                    -self.hip_z.get() * 0.62, s as f64 * self.hip_x.get() * 0.50, self.leg.get() + self.torso.get() * 0.06,
                    -self.hip_z.get() * 0.66]).flesh(self.hip_x.get() * 0.76, 3.6, 0.013 * k);
                r.bone(&cat!("thigh", n), &cat!("leg", n), &arr![s as f64 * self.hip_w.get(), self.leg.get() - L * 0.16, 0., s as f64 * kx,
                    self.leg.get() - L * 0.60, 0.006]).flesh(self.thigh.get() * 1.40, 4.6, 0.009 * k).flexes(&cat!("shin", n), 0.03);
                r.bone(&cat!("calf", n), &cat!("shin", n), &arr![s as f64 * kx, ky - L * 0.20, -self.calf.get() * 0.42, s as f64 * kx, ky - L * 0.46,
                    -self.calf.get() * 0.46]).flesh(self.calf.get() * 1.35, 6., 0.005 * k).flexes(&cat!("foot", n), 0.07);
                s -= 2;
            }
        }
    }
    /// Long hair: four pieces down the back and three on each side of the neck.
    pub fn hair(&self, r: &Ref<Rig>, nk: f64) {
        let k: f64 = self.head.get() / 0.24;
        let d: f64 = self.torso.get() / 0.485;
        let b: Arr<Arr<f64>> = arr![arr![nk + 0.120 * k, -0.135], arr![nk + 0.020 * k, -0.180], arr![nk - 0.080 * d, -0.188], arr![nk - 0.180 * d, -0.186],
            arr![nk - 0.300 * d, -0.178]];
        for i in 0..4 {
            r.bone(&cat!("hair", s!("ABCD").char_at(i)), &(if i == 0 { s!("head") } else { cat!("hair", s!("ABCD").char_at(i - 1)) }), &arr![0., b[i][0],
                b[i][1] * k, 0., b[i + 1][0], b[i + 1][1] * k, 0.03]).hangs(0.5, 0.85);
        }
        let c: Arr<Arr<f64>> = arr![arr![0.080, nk + 0.090 * k, 0.020], arr![0.090, nk - 0.010 * k, 0.034], arr![0.095, nk - 0.110 * d, 0.058], arr![0.094,
            nk - 0.220 * d, 0.066]];
        {
            let mut s: i32 = 1;
            while s >= -1 {
                for i in 0..3 {
                    let n: Str = if s > 0 { s!("L") } else { s!("R") };
                    r.bone(&cat!("lock", s!("ABC").char_at(i), n), &(if i == 0 { s!("head") } else { cat!("lock", s!("ABC").char_at(i - 1), n) }),
                        &arr![s as f64 * c[i][0] * k, c[i][1], c[i][2] * k, s as f64 * c[i + 1][0] * k, c[i + 1][1], c[i + 1][2] * k, 0.03]).hangs(0.5, 1.);
                }
                s -= 2;
            }
        }
    }
    /// Bones with left and right variants end in L (at +x) and R. Severable parts: 1 head, 2/3 left arm, 4/5 right arm, 6/7 left leg, 8/9 right leg.
    pub fn rig(&self) -> Ref<Rig> {
        let r: Ref<Rig> = Rig::new();
        let h: f64 = self.leg.get() + 0.02;
        let sp: f64 = h + 0.10;
        let ch: f64 = self.leg.get() + self.torso.get() * 0.56;
        let sh: f64 = self.leg.get() + self.torso.get();
        let nk: f64 = sh + self.neck.get();
        let a: f64 = self.arm.get() / 2.;
        r.bone(&s!("hips"), &Str::NULL, &arr![0., h, 0., 0., sp, 0., 0.11]).bone(&s!("spine"), &s!("hips"), &arr![0., sp, 0., 0., ch, 0.,
            0.11]).bone(&s!("chest"), &s!("spine"), &arr![0., ch, 0., 0., nk, 0., 0.12]).trunk(&arr![s!("hips"), s!("spine"), s!("chest")]);
        r.bone(&s!("head"), &s!("chest"), &arr![0., nk, 0., 0., nk + self.head.get(), 0.01, 0.11]).cut(0.075);
        {
            let mut s: i32 = 1;
            while s >= -1 {
                let n: Str = if s > 0 { s!("L") } else { s!("R") };
                let cx: f64 = 0.5;
                let cy: f64 = 0.866;
                r.bone(&cat!("arm", n), &s!("chest"), &arr![s as f64 * self.shoulder.get(), sh, 0., s as f64 * (self.shoulder.get() + a * cx), sh - a * cy, 0.,
                    0.055]).cut(0.075).bone(&cat!("fore", n), &cat!("arm", n), &arr![s as f64 * (self.shoulder.get() + a * cx), sh - a * cy, 0.,
                    s as f64 * (self.shoulder.get() + 2. * a * cx), sh - 2. * a * cy, 0., 0.045]).cut(0.052).bone(&cat!("hand", n), &cat!("fore", n),
                    &arr![s as f64 * (self.shoulder.get() + 2. * a * cx), sh - 2. * a * cy, 0., s as f64 * (self.shoulder.get() + (2. * a + 0.09) * cx),
                    sh - (2. * a + 0.09) * cy, 0., 0.04]);
                s -= 2;
            }
        }
        {
            let mut s: i32 = 1;
            while s >= -1 {
                let n: Str = if s > 0 { s!("L") } else { s!("R") };
                r.bone(&cat!("leg", n), &s!("hips"), &arr![s as f64 * self.hip_w.get(), self.leg.get(), 0., s as f64 * (self.hip_w.get() + 0.01),
                    self.leg.get() * self.knee.get(), 0.012, 0.075]).cut(0.095).bone(&cat!("shin", n), &cat!("leg", n), &arr![s as f64 * (self.hip_w.get()
                    + 0.01), self.leg.get() * self.knee.get(), 0.012, s as f64 * (self.hip_w.get() + 0.015), self.ankle.get(), -0.02,
                    0.055]).cut(0.068).bone(&cat!("foot", n), &cat!("shin", n), &arr![s as f64 * (self.hip_w.get() + 0.015), self.ankle.get(), -0.02,
                    s as f64 * (self.hip_w.get() + 0.02), 0.035, self.foot.get() - 0.02, 0.04]);
                s -= 2;
            }
        }
        if self.cape.get() {
            r.bone(&s!("capeA"), &s!("chest"), &arr![0., sh + 0.01, -0.10, 0., sh - 0.24, -0.16, 0.05]).hangs(1., 1.9).bone(&s!("capeB"), &s!("capeA"),
                &arr![0., sh - 0.24, -0.16, 0., sh - 0.48, -0.19, 0.05]).hangs(1., 1.9).bone(&s!("capeC"), &s!("capeB"), &arr![0., sh - 0.48, -0.19, 0.,
                sh - 0.70, -0.21, 0.05]).hangs(1., 1.9);
        }
        if self.tail.get() { self.hair(&r, nk); }
        r.hand.set(self.hand.get());
        if self.fingers.get() { Fingers::bones(&r, &me(self)); }
        {
            let mut s: i32 = 1;
            while s >= -1 {
                for i in 1..3 {
                    let n: Str = if s > 0 { s!("L") } else { s!("R") };
                    let f: Ref<rig::Bone> = r.get(r.id(&cat!("fore", n)));
                    r.bone(&cat!(if i == 1 { s!("foreHalf") } else { s!("foreFull") }, n), &cat!("fore", n), &arr![f.x.get(), f.y.get(), f.z.get(), f.tx.get(),
                        f.ty.get(), f.tz.get(), 0.04]).twist(i as f64 * 0.5);
                }
                s -= 2;
            }
        }
        if self.flesh.get() { self.soft(&r); }
        r
    }
}

