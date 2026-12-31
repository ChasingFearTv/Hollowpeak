#[allow(unused_imports)]
use crate::prelude::*;

/// A pair of bat-like wings for any skeleton: three bones on each side, the skin between the fingers,
/// and the way they fold, spread, beat and glide. Add them to the rig, sculpt them, then call pose() every frame.
#[derive(Default)]
#[repr(C)]
pub struct Wings {
    /// Where the left wing grows out of the body, and how far it reaches from there.
    pub x: Fin<f64>,
    pub y: Fin<f64>,
    pub z: Fin<f64>,
    pub span: Fin<f64>,
    /// 0 folded, 1 spread.
    pub open: Var<f64>,
    /// How far folded wings hang down: 0 lies along the back of an animal, 1 behind the shoulders of somebody who stands upright.
    pub hang: Var<f64>,
    /// Which of a creature's own colours the arms and the skin take, 0 for none.
    pub bone_tint: Var<i32>,
    pub skin_tint: Var<i32>,
    /// How the three bones of the left wing turn when folded, for wings that do not close the usual way; or null.
    pub perch: Var<Arr<Arr<f64>>>,
    pub phase: Var<f64>,
    pub beat: Var<f64>,
}
impl rt::Obj for Wings {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 64, name: "engine.anim.Wings", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.perch, to); }
}
#[allow(dead_code)]
impl Wings {
    pub fn new(x: f64, y: f64, z: f64, span: f64) -> Ref<Wings> {
        let it = Ref::<Wings>::alloc(); it.construct(x, y, z, span); it
    }
    pub fn construct(&self, x: f64, y: f64, z: f64, span: f64) {
        Fin::init(&self.x, x);
        Fin::init(&self.y, y);
        Fin::init(&self.z, z);
        Fin::init(&self.span, span);
    }
    /// The same wings for another body, with a movement of its own.
    pub fn copy(&self) -> Ref<Wings> {
        let w: Ref<Wings> = Wings::new(self.x.get(), self.y.get(), self.z.get(), self.span.get());
        w.hang.set(self.hang.get());
        w.perch.set(self.perch.get());
        w
    }
    /// Points of the left wing: elbow, wrist, tip, two finger ends and the place where the skin meets the back.
    pub fn at(&self, a: f64, b: f64, c: f64) -> Arr<f64> {
        arr![self.x.get() + a * self.span.get(), self.y.get() + b * self.span.get(), self.z.get() + c * self.span.get()]
    }
    pub fn elbow(&self) -> Arr<f64> { self.at(0.24, 0.10, -0.08) }
    pub fn wrist(&self) -> Arr<f64> { self.at(0.52, 0.12, 0.06) }
    pub fn tip(&self) -> Arr<f64> { self.at(1., 0., -0.20) }
    pub fn bones(&self, r: &Ref<Rig>, parent: &Str) {
        let e: Arr<f64> = self.elbow();
        let w: Arr<f64> = self.wrist();
        let t: Arr<f64> = self.tip();
        let k: f64 = self.span.get();
        {
            let mut s: i32 = 1;
            while s >= -1 {
                let n: Str = if s > 0 { s!("L") } else { s!("R") };
                r.bone(&cat!("wingA", n), parent, &arr![s as f64 * self.x.get(), self.y.get(), self.z.get(), s as f64 * e[0], e[1], e[2],
                    0.030 * k]).cut(0.045 * k);
                r.bone(&cat!("wingB", n), &cat!("wingA", n), &arr![s as f64 * e[0], e[1], e[2], s as f64 * w[0], w[1], w[2], 0.025 * k]);
                r.bone(&cat!("wingC", n), &cat!("wingB", n), &arr![s as f64 * w[0], w[1], w[2], s as f64 * t[0], t[1], t[2], 0.020 * k]);
                s -= 2;
            }
        }
    }
    /// Arms and fingers of the wings with skin between them. thick is half the thickness of the skin, r the arm at the shoulder.
    pub fn sculpt(&self, s: &Ref<Sculpt>, cell: f64, r: f64, thick: f64, bone: i32, skin: i32, skin_material: i32) {
        let e: Arr<f64> = self.elbow();
        let w: Arr<f64> = self.wrist();
        let t: Arr<f64> = self.tip();
        let f: Arr<f64> = self.at(0.80, -0.02, -0.52);
        let g: Arr<f64> = self.at(0.46, -0.03, -0.60);
        let h: Arr<f64> = self.at(0.14, -0.04, -0.52);
        s.group_2(cell, skin_material).blend(cell * 3.);
        self.skin(s, &s!("wingCL"), &w, &t, &f, 0.16, thick, skin);
        self.skin(s, &s!("wingCL"), &w, &f, &g, 0.20, thick, skin);
        s.fin(&s!("wingBL"), e[0], e[1], e[2], w[0], w[1], w[2], g[0], g[1], g[2], thick, skin, 0.).tint(self.skin_tint.get()).mirror();
        self.skin(s, &s!("wingBL"), &e, &g, &h, 0.22, thick, skin);
        s.fin(&s!("wingAL"), self.x.get(), self.y.get(), self.z.get(), e[0], e[1], e[2], h[0], h[1], h[2], thick, skin, 0.).tint(self.skin_tint.get()).mirror();
        self.skin(s, &s!("wingAL"), &arr![self.x.get(), self.y.get(), self.z.get()], &h, &arr![self.x.get() * 0.8, self.y.get() - 0.02 * self.span.get(),
            self.z.get() - 0.34 * self.span.get()], 0.12, thick, skin);
        s.group_2(cell, Sculpt::SKIN).blend(cell * 3.);
        s.cone(&s!("wingAL"), self.x.get(), self.y.get(), self.z.get(), e[0], e[1], e[2], r, r * 0.72, bone, r * 0.4).tint(self.bone_tint.get()).mirror();
        s.cone(&s!("wingBL"), e[0], e[1], e[2], w[0], w[1], w[2], r * 0.72, r * 0.52, bone, r * 0.4).tint(self.bone_tint.get()).mirror();
        s.cone(&s!("wingCL"), w[0], w[1], w[2], t[0], t[1], t[2], r * 0.50, r * 0.18, bone, r * 0.3).tint(self.bone_tint.get()).mirror();
        s.cone(&s!("wingCL"), w[0], w[1], w[2], f[0], f[1], f[2], r * 0.40, r * 0.16, bone, r * 0.3).tint(self.bone_tint.get()).mirror();
        s.cone(&s!("wingBL"), w[0], w[1], w[2], g[0], g[1], g[2], r * 0.40, r * 0.16, bone, r * 0.3).tint(self.bone_tint.get()).mirror();
        s.cone(&s!("wingBL"), w[0], w[1], w[2], w[0] + 0.01 * self.span.get(), w[1] + 0.07 * self.span.get(), w[2] + 0.05 * self.span.get(), r * 0.34,
            r * 0.06, 0xe8dcc0, r * 0.1).mat(Sculpt::BONE).mirror();
    }
    /// Skin between two fingers a and b that meet at o, with an edge that swings inwards.
    pub fn skin(&self, s: &Ref<Sculpt>, bone: &Str, o: &Arr<f64>, a: &Arr<f64>, b: &Arr<f64>, deep: f64, thick: f64, col: i32) {
        let m: Arr<f64> = Arr::<f64>::new(3);
        for i in 0..3 {
            let c: f64 = (a[i] + b[i]) / 2.;
            m.set(i, c + (o[i] - c) * deep);
        }
        s.fin(bone, o[0], o[1], o[2], a[0], a[1], a[2], m[0], m[1], m[2], thick, col, 0.).tint(self.skin_tint.get()).mirror();
        s.fin(bone, o[0], o[1], o[2], m[0], m[1], m[2], b[0], b[1], b[2], thick, col, 0.).tint(self.skin_tint.get()).mirror();
    }
    /// want 0 to 1 spreads the wings, power 0 to 1 is how hard they beat (0 glides).
    pub fn pose(&self, p: &Ref<Pose>, want: f64, power: f64, dt: f64) {
        self.open.add((want - self.open.get()) * min(1., dt * 4.));
        self.beat.add((power - self.beat.get()) * min(1., dt * 3.));
        self.phase.add(dt * (5.2 + 2.2 * self.beat.get()));
        let shut: f64 = 1. - self.open.get();
        let a: f64 = self.phase.get().sin();
        let late: f64 = (self.phase.get() - 0.8).sin();
        let last: f64 = (self.phase.get() - 1.4).sin();
        let rest: f64 = (self.phase.get() * 0.24).sin() * 0.03;
        let lift: f64 = self.open.get() * (0.10 + (a * 0.62 + 0.12) * self.beat.get()) + rest;
        let back: f64 = 1. - self.hang.get();
        if !self.perch.peek().is_null() {
            let flap: f64 = self.open.get() * self.open.get();
            Wings::turn(p, &s!("wingA"), &Q::lerp(&self.perch.peek()[0], &Q::axis(0., 0., 1., 0.10 + (a * 0.62 + 0.12) * self.beat.get()), flap));
            Wings::turn(p, &s!("wingB"), &Q::lerp(&self.perch.peek()[1], &Q::euler(0., 0., late * 0.42 * self.beat.get()), flap));
            Wings::turn(p, &s!("wingC"), &Q::lerp(&self.perch.peek()[2], &Q::euler(0., 0., last * 0.50 * self.beat.get()), flap));
            return;
        }
        Wings::turn(p, &s!("wingA"), &Q::mul(&Q::euler(-self.hang.get() * shut * 1.35, 0., 0.), &Q::mul(&Q::axis(0., 0., 1., lift + shut * (0.95 * back
            + 0.10 * self.hang.get())), &Q::axis(0., 1., 0., shut * (1.28 * back + 1.05 * self.hang.get()) - self.open.get() * self.beat.get() * self.phase.get().cos() * 0.12))));
        Wings::turn_5(p, &s!("wingB"), 0., -shut * (0.40 * back + 2.15 * self.hang.get()), self.open.get() * late * 0.42 * self.beat.get() - shut * 0.10);
        Wings::turn_5(p, &s!("wingC"), 0., shut * (0.62 * back + 2.35 * self.hang.get()), self.open.get() * last * 0.50 * self.beat.get());
        if back > 0.5 {
            // the skin of folded wings closes like an umbrella
            if p.stretch.peek().is_null() {
                p.stretch.set(Arr::<Arr<f64>>::new(p.q.len()));
                {
                    let mut i: i32 = 0;
                    while i < p.stretch.peek().len() {
                        p.stretch.get().set(i, arr![1., 1., 1.]);
                        i += 1;
                    }
                }
            }
            for n in arr![s!("wingAL"), s!("wingAR"), s!("wingBL"), s!("wingBR"), s!("wingCL"), s!("wingCR")].iter() {
                let s: Arr<f64> = p.stretch.get()[p.rig.id(&n)].clone();
                s.set(2, 1. - 0.62 * shut);
                s.set(1, 1. + 0.3 * shut);
            }
        }
    }
    pub fn turn_5(p: &Ref<Pose>, n: &Str, x: f64, y: f64, z: f64) { Wings::turn(p, n, &Q::euler(x, y, z)); }
    pub fn turn(p: &Ref<Pose>, n: &Str, q: &Arr<f64>) {
        let l: i32 = p.rig.find(&cat!(n, "L"));
        let r: i32 = p.rig.find(&cat!(n, "R"));
        if l < 0 { return; }
        p.q.set(l, q.clone());
        p.q.set(r, arr![q[0], -q[1], -q[2], q[3]]);
    }
}

