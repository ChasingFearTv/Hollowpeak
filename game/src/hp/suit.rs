#[allow(unused_imports)]
use crate::prelude::*;

/// Plate armor made of the painted panels in res/gear (tools/art/suit.py cuts them out of pictures): every panel is bent around the body it is made for, with
/// the inside dark and
/// a real edge, over a padded undergarment that Dress sews. Eight sets; metals without a set of their own wear the shape of a similar one in their own colour
/// (tint 1).
#[derive(Default)]
#[repr(C)]
pub struct Suit {
    pub d: Fin<Ref<Dress>>,
    pub f: Fin<Ref<dress::Fit>>,
    pub s: Fin<Ref<Sculpt>>,
    pub b: Fin<Ref<Biped>>,
    pub set: Fin<Str>,
    pub k: Fin<i32>,
    pub q: Fin<i32>,
    pub tint: Fin<i32>,
    pub own: Fin<bool>,
    pub S: Fin<f64>,
    pub sh: Fin<f64>,
    pub nk: Fin<f64>,
    pub A: Fin<f64>,
    pub n: Fin<f64>,
    /// Bends a panel: the shape for the left side of the body, and its mirror image on the right. in is a place inside, so that the plate knows its outer side.
    pub roomy: Var<f64>,
}
impl rt::Obj for Suit {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 390, name: "hp.Suit", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.d, to);
        rt::cycles::see(&self.f, to);
        rt::cycles::see(&self.s, to);
        rt::cycles::see(&self.b, to);
    }
}
/// What all of `Suit` share.
#[derive(Default)]
pub struct SuitStatics {
    /// What is worn below the plates, and the colour of plain parts of a set: gloves, horns, small fittings.
    pub UNDER: Fin<Arr<i32>>,
    pub TONE: Fin<Arr<i32>>,
}
static SUIT_STATICS: rt::shared::Statics<SuitStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Suit {
    pub const PI: f64 = PI;
    #[inline]
    pub fn st() -> &'static SuitStatics { SUIT_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static SuitStatics) {
        Fin::init(&st.UNDER, arr![0x4a5a30, 0x5c4634, 0x44454c, 0x6e2430, 0x8c8e9a, 0x231d30, 0x3a6a92, 0x34221e]);
        Fin::init(&st.TONE, arr![0xa87848, 0xa8a8a0, 0xd0d4dc, 0xf0c468, 0xe4ecf6, 0x585468, 0xb4e2fa, 0x6a5a56]);
    }
    pub fn new(d: &Ref<Dress>, f: &Ref<dress::Fit>, kind: i32, own: bool, q: i32) -> Ref<Suit> {
        let it = Ref::<Suit>::alloc(); it.construct(d, f, kind, own, q); it
    }
    pub fn construct(&self, d: &Ref<Dress>, f: &Ref<dress::Fit>, kind: i32, own: bool, q: i32) {
        self.roomy.set(0.014);
        Fin::init(&self.d, d.clone());
        Fin::init(&self.f, f.clone());
        Fin::init(&self.s, d.s.clone());
        Fin::init(&self.b, f.b.clone());
        Fin::init(&self.k, kind);
        Fin::init(&self.set, Arms::st().SETS[kind].clone());
        Fin::init(&self.own, own);
        Fin::init(&self.tint, if own { 0 } else { 1 });
        Fin::init(&self.q, q);
        Fin::init(&self.S, self.b.shoulder.get());
        Fin::init(&self.sh, self.b.leg.get() + self.b.torso.get());
        Fin::init(&self.nk, self.sh.get() + self.b.neck.get());
        Fin::init(&self.A, self.b.arm.get());
        Fin::init(&self.n, self.b.neck.get() / 0.095);
    }
    pub fn ready() -> bool { !Relief::panel(&s!("iron_chest")).is_null() }
    pub fn tone(&self) -> i32 { if self.own.get() { Suit::st().TONE[self.k.get()] } else { 0xffffff } }
    /// Plates stay clear of the body they are made for.
    pub fn clear(&self, o: &Arr<f64>) {
        if self.d.hull.peek().is_null() { return; }
        for i in 0..3 {
            let e: f64 = self.roomy.get() - self.d.hull.peek().at(o[0], o[1], o[2]);
            let h: f64 = 0.004;
            if e <= 0. { return; }
            let x: f64 = self.d.hull.peek().at(o[0] + h, o[1], o[2]) - self.d.hull.peek().at(o[0] - h, o[1], o[2]);
            let y: f64 = self.d.hull.peek().at(o[0], o[1] + h, o[2]) - self.d.hull.peek().at(o[0], o[1] - h, o[2]);
            let z: f64 = self.d.hull.peek().at(o[0], o[1], o[2] + h) - self.d.hull.peek().at(o[0], o[1], o[2] - h);
            let l: f64 = (x * x + y * y + z * z).sqrt();
            if l < 1e-6 { return; }
            o.add(0, x / l * e);
            o.add(1, y / l * e);
            o.add(2, z / l * e);
        }
    }
    pub fn bend(&self, panel: &Str, nu: i32, nv: i32, in_: &Arr<f64>, thick: f64, bones: &Arr<Str>, w: &Fun<dyn Fn(f64, f64, f64) -> Arr<f64>>, both: bool,
        a: &Fun<dyn Fn(f64, f64, &Arr<f64>)>) {
        let p: Ref<relief::Panel> = Relief::panel(&cat!(self.set, "_", panel));
        if p.is_null() { return; }
        let g: Arr<Arr<f64>> = Arr::<Arr<f64>>::new((nu + 1) * (nv + 1));
        let ws: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(g.len());
        let o: Arr<f64> = Arr::<f64>::new(5);
        for j in 0..=nv {
            for i in 0..=nu {
                (a)(i as f64 / nu as f64, j as f64 / nv as f64, &o);
                self.clear(&o);
                g.set(i + j * (nu + 1), arr![o[0], o[1], o[2], p.u + max(0., min(1., o[3])) * p.w, p.v + max(0., min(1., o[4])) * p.h]);
                ws.set(i + j * (nu + 1), (w)(o[0], o[1], j as f64 / nv as f64));
            }
        }
        self.s.patch_9(nu, nv, &g, in_, p.sheet, self.tint.get(), thick, bones, &ws);
        if !both { return; }
        let m: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(g.len());
        for i in 0..m.len() {
            m.set(i, g[i].copy());
            m[i].set(0, -m[i][0]);
        }
        let other: Arr<Str> = Arr::<Str>::new(bones.len());
        for i in 0..other.len() {
            let e: Str = bones[i].clone();
            other.set(i, if e.ends_with(&s!("L")) { cat!(e.substring_to(0, e.len() - 1), "R") } else if e.ends_with(&s!("R")) { cat!(e.substring_to(0,
                e.len() - 1), "L") } else { e.clone() });
        }
        self.s.patch_9(nu, nv, &m, &arr![-in_[0], in_[1], in_[2]], p.sheet, self.tint.get(), thick, &other, &ws);
    }
    /// A smooth line through rows of numbers; the first number of each row says where it lies.
    pub fn row(r: &Arr<Arr<f64>>, v: f64) -> Arr<f64> {
        let mut i: i32 = 0;
        while i < r.len() - 2 && v > r[i + 1][0] { i += 1; }
        let h: f64 = r[i + 1][0] - r[i][0];
        let t: f64 = max(0., min(1., (v - r[i][0]) / h));
        let o: Arr<f64> = Arr::<f64>::new(r[0].len());
        for c in 1..o.len() {
            let p: f64 = r[i][c];
            let e: f64 = r[i + 1][c];
            let s: f64 = (e - p) / h;
            let a: f64 = if i == 0 { s } else { Suit::slope((p - r[i - 1][c]) / (r[i][0] - r[i - 1][0]), s) };
            let z: f64 = if i == r.len() - 2 { s } else { Suit::slope(s, (r[i + 2][c] - e) / (r[i + 2][0] - r[i + 1][0])) };
            let t2: f64 = t * t;
            let t3: f64 = t2 * t;
            o.set(c, p * (2. * t3 - 3. * t2 + 1.) + a * h * (t3 - 2. * t2 + t) + e * (3. * t2 - 2. * t3) + z * h * (t3 - t2));
        }
        o
    }
    pub fn slope(a: f64, b: f64) -> f64 { if a * b <= 0. { 0. } else { 2. * a * b / (a + b) } }
    pub fn ss(a: f64, b: f64, mut v: f64) -> f64 {
        v = max(0., min(1., (v - a) / (b - a)));
        v * v * (3. - 2. * v)
    }
    pub fn pw(v: f64, e: f64) -> f64 { signum(v) * v.abs().powf(e) }
    pub fn one(w: &Arr<f64>) -> Fun<dyn Fn(f64, f64, f64) -> Arr<f64>> {
        {
            let w = w.clone();
            fun!(move |x: f64, y: f64, v: f64| w.clone())
        }
    }
    // ------------------------------------------------------------------ breast and back, shoulders, arms, skirt
    pub fn chest(&self) {
        let un: i32 = Suit::st().UNDER[self.k.get()];
        self.s.group_2(0.0095, if self.k.get() == 0 || self.k.get() == 3 || self.k.get() == 5 { Sculpt::CLOTH } else if self.k.get() == 1 { Sculpt::LEATHER } else { Sculpt::KNIT });
        let m: i32 = if self.k.get() == 0 || self.k.get() == 3 || self.k.get() == 5 { Sculpt::CLOTH } else if self.k.get() == 1 { Sculpt::LEATHER } else { Sculpt::KNIT };
        self.d.under(un, m, self.q.get() > 0);
        // breastplate and back
        let G: f64 = 0.020 * self.f.k;
        let r: Arr<Arr<f64>> = arr![arr![0., self.sh.get() + 0.044 * self.n.get(), 0.070, 0.064, -0.004], arr![0.07, self.sh.get() + 0.024 * self.n.get(),
            0.084, 0.078, -0.002], arr![0.16, self.sh.get() - 0.004, self.S.get() - 0.056, self.f.cz + 0.004, 0.], arr![0.28, self.sh.get() - 0.042,
            self.S.get() - 0.030, self.f.cz + G * 0.9, 0.002], arr![0.46, self.f.cy - 0.010, self.f.cx + G + 0.004, self.f.cz + G * 1.25, 0.004], arr![0.66,
            self.f.cy * 0.45 + self.f.wy * 0.55, max(self.f.wx + G, self.f.cx + G * 0.7) - 0.002, max(self.f.wz, self.f.cz * 0.97) + G * 1.05, 0.004],
            arr![0.86, self.f.wy - 0.004, self.f.wx + G * 0.95, self.f.wz + G * 0.95, 0.003], arr![1., self.f.wy - 0.050, self.f.wx + G + 0.010, self.f.wz + G
            + 0.008, 0.003]];
        let fold: f64 = self.f.wy - 0.02;
        let up: f64 = self.f.cy - 0.02;
        let trunk: Fun<dyn Fn(f64, f64, f64) -> Arr<f64>> = {
            let this = me(self);
            fun!(move |x: f64, y: f64, v: f64| {
                let c: f64 = Suit::ss(this.f.wy - 0.01, this.f.cy - 0.03, y);
                let h: f64 = 1. - Suit::ss(this.f.hy, this.f.wy + 0.02, y);
                return arr![c, (1. - c) * (1. - h), (1. - c) * h];
            })
        };
        let tb: Arr<Str> = arr![s!("chest"), s!("spine"), s!("hips")];
        let mid: Arr<f64> = arr![0., self.f.cy, 0.];
        let whole: bool = Relief::panel(&cat!(self.set, "_chest")).kind as i32 == 'F' as u16 as i32;
        if whole {
            self.bend(&s!("chest"), 32, 26, &mid, 0.008, &tb, &trunk, false, &{
                let r = r.clone();
                fun!(move |u: f64, v: f64, o: &Arr<f64>| {
                    let a: f64 = (u - 0.5) * Suit::PI * 1.02;
                    Suit::torso(&r, v, a, o);
                    o.set(3, u);
                    o.set(4, v);
                })
            });
        } else {
            self.bend(&s!("chest"), 18, 26, &mid, 0.008, &tb, &trunk, true, &{
                let r = r.clone();
                fun!(move |u: f64, v: f64, o: &Arr<f64>| {
                    Suit::torso(&r, v, u * Suit::PI * 0.51, o);
                    o.set(3, u);
                    o.set(4, v);
                })
            });
        }
        self.bend(&s!("back"), 16, 22, &mid, 0.008, &tb, &trunk, true, &{
            let r = r.clone();
            fun!(move |u: f64, v: f64, o: &Arr<f64>| {
                Suit::torso(&r, v, Suit::PI - u * Suit::PI * 0.50, o);
                o.sub(2, 0.002);
                o.set(3, u);
                o.set(4, v);
            })
        });
        // collar, one ring of plate
        if self.q.get() > 0 {
            self.bend(&s!("plate"), 28, 4, &arr![0., self.sh.get(), 0.], 0.005, &arr![s!("chest")], &Suit::one(&arr![1.]), false, &{
                let this = me(self);
                fun!(move |u: f64, v: f64, o: &Arr<f64>| {
                    let a: f64 = (u - 0.5) * 2. * Suit::PI;
                    let R: f64 = 0.073 - 0.008 * (1. - v) + 0.012 * v * v;
                    o.set(0, a.sin() * R);
                    o.set(1, this.sh.get() + (0.070 - 0.050 * v) * this.n.get() - 0.006 * a.cos() * this.n.get());
                    o.set(2, a.cos() * R * 0.94 - 0.004);
                    o.set(3, (u * 4. % 2. - 1.).abs());
                    o.set(4, v);
                })
            });
        }
        self.pads();
        if self.q.get() > 0 {
            self.skirt();
            self.arms();
        }
        if self.q.get() >= 2 {
            self.rondel(self.S.get() - 0.052 * self.f.k, self.sh.get() - 0.044 * self.f.k, self.f.cz + G + 0.008, 0.55, 0.034 * self.f.k);
        }
        if self.q.get() >= 3 || self.k.get() >= 3 && self.q.get() >= 1 { self.shoulders(); }
        if self.q.get() >= 3 {
            self.s.group_2(0.0050, Sculpt::GLOW).ball(&s!("chest"), 0., self.sh.get() - 0.012, self.f.cz + G * 0.4 + 0.006, 0.013, 0.017, 0.009, 0xffffff,
                0.003).tint(3).glow(1.);
            self.s.group_2(0.0052, Sculpt::METAL).ring(&s!("chest"), 0., self.sh.get() - 0.012, self.f.cz + G * 0.4 + 0.003, 0.019, 0.0045, 1., 0xffffff,
                0.002).tint(2).turn(Suit::PI / 2., 0., 0.);
        }
    }
    pub fn torso(r: &Arr<Arr<f64>>, v: f64, a: f64, o: &Arr<f64>) {
        let c: Arr<f64> = Suit::row(r, v);
        let sn: f64 = a.sin();
        let cs: f64 = a.cos();
        let keel: f64 = 0.010 * (-a * a * 9.).exp() * Suit::ss(0.18, 0.40, v) * (1. - Suit::ss(0.70, 0.95, v));
        o.set(0, c[2] * Suit::pw(sn, 0.94));
        o.set(1, c[1] - (if v < 0.12 { 0.010 * max(0., cs) * (1. - v / 0.12) } else { 0. }));
        o.set(2, c[4] + c[3] * Suit::pw(cs, 0.86) + keel);
    }
    /// Points around the upper arm: from the top of the shoulder over the outside and down the arm in overlapping plates.
    pub fn pads(&self) {
        let B: f64 = (self.f.ua + 0.030 * self.f.k) * (0.98 + 0.035 * self.q.get() as f64);
        let len: f64 = if self.q.get() == 0 { 0.52 } else { 1. };
        let in_: Arr<f64> = arr![self.S.get(), self.sh.get(), 0.];
        self.roomy.set(0.020);
        self.bend(&s!("pad"), 20, if self.q.get() == 0 { 10 } else { 22 }, &in_, 0.006, &arr![s!("armL"), s!("chest")], &fun!(move |x: f64, y: f64, v: f64| {
            let c: f64 = 0.55 * (1. - Suit::ss(0., 0.42, v * len));
            return arr![1. - c, c];
        }), true, &{
            let this = me(self);
            fun!(move |u: f64, mut v: f64, o: &Arr<f64>| {
                v *= len;
                let t: f64 = if v < 0.5 { 0. } else { (v - 0.5) * 2. };
                let ph: f64 = if v < 0.5 { 2.10 + (0.60_f64 - 2.10) * Suit::ss(0., 1., v * 2.) * 0.75
                    + (0.60_f64 - 2.10) * v * 2. * 0.25 } else { 0.60 - 0.07 * t };
                let th: f64 = (u - 0.5) * 2. * (1.15 + 0.72 * Suit::ss(0., 0.4, v));
                let saw: f64 = if v < 0.5 { 0.10 * Suit::ss(0.30, 0.5, v) } else { 0.035 + 0.085 * (t * 2.999 % 1.) };
                let R: f64 = B * (1. + saw - 0.10 * t) * (if v < 0.08 { 0.93 + 0.07 * v / 0.08 } else { 1. });
                let at: f64 = t * 0.30 * this.A.get();
                let ox: f64 = ph.cos();
                let oy: f64 = ph.sin();
                let cx: f64 = this.S.get() + 0.5 * at + 0.004;
                let cy: f64 = this.sh.get() - 0.866 * at - 0.002;
                let c: f64 = th.cos();
                let z: f64 = th.sin();
                o.set(0, cx + ox * R * c);
                o.set(1, cy + oy * R * c - (if v < 0.5 { 0.012 * z * z } else { 0. }));
                o.set(2, R * 1.04 * z);
                o.set(3, 1. - (u - 0.5).abs() * 2.);
                o.set(4, v);
            })
        });
    }
    /// Once around the arm at t (0 shoulder, 1 wrist), a = 0 on the outside, forward for a above 0.
    pub fn around(&self, t: f64, R: f64, a: f64, o: &Arr<f64>) {
        let cx: f64 = self.S.get() + 0.5 * self.A.get() * t;
        let cy: f64 = self.sh.get() - 0.866 * self.A.get() * t;
        let c: f64 = a.cos() * R;
        o.set(0, cx + 0.866 * c);
        o.set(1, cy + 0.5 * c);
        o.set(2, a.sin() * R);
    }
    pub fn arms(&self) {
        let in_: Arr<f64> = arr![self.S.get() + 0.5 * self.A.get() * 0.78, self.sh.get() - 0.866 * self.A.get() * 0.78, 0.];
        let el: Arr<f64> = arr![self.S.get() + 0.25 * self.A.get(), self.sh.get() - 0.433 * self.A.get(), 0.];
        let ha: Arr<f64> = arr![self.S.get() + 0.5 * self.A.get() * 1.08, self.sh.get() - 0.866 * self.A.get() * 1.08, 0.];
        let fa: f64 = self.f.fa;
        let wr: f64 = self.f.wr;
        self.bend(&s!("bracer"), 24, 10, &in_, 0.005, &arr![s!("foreL")], &Suit::one(&arr![1.]), true, &{
            let this = me(self);
            fun!(move |u: f64, v: f64, o: &Arr<f64>| {
                let a: f64 = (u - 0.5) * 2. * Suit::PI;
                let R: f64 = fa + 0.016 + (wr + 0.013 - fa - 0.016) * v + 0.011 * (1. - Suit::ss(0., 0.28, v)) + 0.006 * Suit::ss(0.85, 1., v);
                this.around(0.60 + 0.355 * v, R, a, o);
                o.set(3, 1. - (u - 0.5).abs() * 2.);
                o.set(4, v);
            })
        });
        if self.q.get() >= 2 {
            self.bend(&s!("elbow"), 18, 10, &el, 0.005, &arr![s!("foreL"), s!("armL")], &fun!(move |x: f64, y: f64, v: f64| arr![v, 1. - v]), true, &{
                let this = me(self);
                fun!(move |u: f64, v: f64, o: &Arr<f64>| {
                    let a: f64 = (u - 0.5) * 2. * 1.95;
                    let w: f64 = (v * Suit::PI).sin();
                    let R: f64 = fa + 0.010 + 0.024 * w.powf(0.7) * (0.70 + 0.30 * a.cos());
                    this.around(0.5 + (v - 0.5) * 0.24, R, a, o);
                    o.set(3, 1. - (u - 0.5).abs() * 2.);
                    o.set(4, v);
                })
            });
            self.s.group_2(0.0044, if self.k.get() == 0 || self.k.get() == 1 { Sculpt::LEATHER } else { Sculpt::METAL });
            let from: i32 = self.s.count();
            let kf: f64 = 1.13 * self.b.hand.get();
            Fingers::sculpt(&self.s, &self.b, 1.22, if self.k.get() == 0 { 0x5a4028 } else if self.k.get() == 1 { 0x5c4a38 } else if self.own.get() { Dress::mixed(Suit::st().TONE[self.k.get()], 0x202028, 0.45) } else { 0x8c8f98 }, -1, 0.0285 * self.b.hand.get());
            self.s.every_3(if self.k.get() < 2 { 0 } else { self.tint.get() }, 0, from);
            self.bend(&s!("hand"), 14, 8, &ha, 0.004, &arr![s!("handL")], &Suit::one(&arr![1.]), true, &{
                let this = me(self);
                fun!(move |u: f64, v: f64, o: &Arr<f64>| {
                    let a: f64 = (u - 0.5) * 2. * 1.65;
                    let R: f64 = (0.037 + 0.006 * (v * Suit::PI).sin() - 0.008 * v * v) * kf;
                    this.around(0.985 + 0.165 * v * kf, R, a, o);
                    o.mul(2, 1.12);
                    o.set(3, 1. - (u - 0.5).abs() * 2.);
                    o.set(4, v);
                })
            });
        }
    }
    pub fn skirt(&self) {
        let G: f64 = 0.020 * self.f.k;
        let y0: f64 = self.f.wy - 0.042;
        let hem: f64 = self.b.leg.get() * (if self.b == Cast::st().HERO { 0.70 } else { 0.62 });
        let out: f64 = self.b.hip_w.get() + self.f.th;
        let sx: f64 = max(self.f.hx + G, out + 0.012);
        let r: Arr<Arr<f64>> = arr![arr![0., y0, self.f.wx + G + 0.006, self.f.wz + G + 0.004], arr![0.10, y0 - 0.035, max(self.f.hx, self.f.wx) + G + 0.004,
            max(self.f.hz, self.f.wz) + G + 0.002], arr![0.20, y0 - 0.062, sx + 0.004, max(self.f.hz, self.f.wz) + G + 0.006], arr![0.55, y0
            + (hem - y0) * 0.52, sx + 0.022, self.f.th + 0.050], arr![1., hem, sx + 0.044, self.f.th + 0.072]];
        let in_: Arr<f64> = arr![0., y0, 0.];
        let w: Fun<dyn Fn(f64, f64, f64) -> Arr<f64>> = fun!(move |x: f64, y: f64, v: f64| {
            let l: f64 = Suit::ss(0.12, 1., v) * 0.66;
            let e: f64 = max(-1., min(1., x / 0.07));
            return arr![1. - l, l * (0.5 + 0.5 * e), l * (0.5 - 0.5 * e)];
        });
        let bn: Arr<Str> = arr![s!("hips"), s!("legL"), s!("legR")];
        for side in 0..2 {
            let back: bool = side == 1;
            self.bend(&s!("skirt"), 16, 18, &in_, 0.006, &bn, &w, true, &{
                let r = r.clone();
                fun!(move |u: f64, v: f64, o: &Arr<f64>| {
                    let a: f64 = if back { Suit::PI - u * Suit::PI * 0.5 } else { u * Suit::PI * 0.505 };
                    let c: Arr<f64> = Suit::row(&r, v);
                    let saw: f64 = if v > 0.2 { 0.006 * ((v - 0.2) * 5. % 1.) } else { 0. };
                    o.set(0, (c[2] + saw) * Suit::pw(a.sin(), 0.86));
                    o.set(1, c[1] + (if v > 0.9 { 0.010 * (v - 0.9) * 10. * a.sin() } else { 0. }));
                    o.set(2, (c[3] + saw) * Suit::pw(a.cos(), 0.80) + 0.002);
                    o.set(3, if back { 0.34 + 0.66 * u } else { u });
                    o.set(4, v);
                })
            });
        }
    }
    /// A round disc in front of the armpit.
    pub fn rondel(&self, x: f64, y: f64, z: f64, turn: f64, R: f64) {
        let c: f64 = turn.cos();
        let e: f64 = turn.sin();
        self.bend(&s!("disc"), 20, 4, &arr![x - e * 0.05, y, z - c * 0.05], 0.004, &arr![s!("chest")], &Suit::one(&arr![1.]), true, &fun!(move |u: f64, v: f64,
            o: &Arr<f64>| {
            let a: f64 = u * 2. * Suit::PI;
            let r: f64 = R * v;
            let px: f64 = a.cos() * r;
            let h: f64 = 0.010 * (1. - v * v);
            o.set(0, x + px * c + h * e);
            o.set(1, y + a.sin() * r);
            o.set(2, z - px * e + h * c);
            o.set(3, 0.5 + 0.5 * a.cos() * v);
            o.set(4, 0.5 - 0.5 * a.sin() * v);
        }));
    }
    /// What stands on the shoulders: wings of the golden set, spikes, flames, icicles, branches.
    pub fn shoulders(&self) {
        let x: f64 = self.S.get() + 0.040 * self.f.k;
        let y: f64 = self.sh.get() + 0.058 * self.f.k;
        let t: i32 = self.tone();
        let W: i32 = 0xffffff;
        match self.k.get() {
            0 => {
                self.s.group_2(0.0058, Sculpt::WOOD);
                for i in 0..2 {
                    self.limb(&s!("armL"), 0x7a5836, x + 0.01 + i as f64 * 0.022, y - 0.010 - i as f64 * 0.022, -0.012 - i as f64 * 0.02, 0.030
                        + 0.012 * i as f64, 0.070 - 0.02 * i as f64, -0.030, 0.010, 0.002);
                }
                self.s.group_2(0.0060, Sculpt::CLOTH);
                for i in 0..4 {
                    self.s.ball(&s!("armL"), x + 0.030 + 0.010 * i as f64, y + 0.045 - 0.018 * i as f64, -0.030 - 0.006 * i as f64, 0.014, 0.004, 0.009,
                        0x6c9040, 0.002).turn(0.4 * i as f64, 0.5, 0.6).mirror();
                }
            }
            1 => {
                self.s.group_2(0.0058, Sculpt::STONE);
                for i in 0..3 {
                    self.limb(&s!("armL"), if self.own.get() { 0x8c8c84 } else { W }, x + i as f64 * 0.024, y - 0.004 - i as f64 * 0.020, -0.004, 0.012
                        + 0.012 * i as f64, 0.046 - 0.008 * i as f64, -0.006, 0.016, 0.003);
                }
            }
            2 => {}
            3 => {
                self.d.wing(&s!("armL"), self.S.get() + 0.070 * self.f.k, self.sh.get() + 0.034 * self.f.k, -0.012, 0.55, 0.10, 1.10, 5, 0.135
                    + 0.02 * self.q.get() as f64, 0.0125, Sculpt::METAL, if self.own.get() { 0 } else { 2 }, Suit::st().TONE[3]);
            }
            4 => {
                self.s.group_2(0.0056, Sculpt::GLOSS);
                for i in 0..3 {
                    self.limb(&s!("armL"), if self.own.get() { 0xe8f0fa } else { W }, x - 0.008 + i as f64 * 0.028, y - 0.002 - i as f64 * 0.026, -0.010
                        + 0.012 * (i % 2) as f64, 0.010 + 0.020 * i as f64, 0.058 - 0.010 * i as f64, -0.012, 0.014, 0.002);
                }
            }
            5 => {
                for i in 0..4 {
                    self.s.group_2(0.0056, Sculpt::METAL);
                    self.limb(&s!("armL"), if self.own.get() { 0x8a8698 } else { W }, x - 0.016 + i as f64 * 0.026, y - 0.002 - (i * i) as f64 * 0.009,
                        if i % 2 == 0 { 0.022 } else { -0.026 }, 0.010 + 0.020 * i as f64, 0.054 - 0.008 * i as f64, if i % 2 == 0 { 0.012 } else { -0.016 },
                        0.013, 0.0018);
                }
            }
            6 => {
                self.s.group_2(0.0056, Sculpt::GLOSS);
                for i in 0..5 {
                    self.limb(&s!("armL"), if i % 2 == 0 { 0xc8ecff } else { 0x8ccaf0 }, x - 0.020 + i as f64 * 0.021, y + 0.002 - (i * i) as f64 * 0.006,
                        if i % 2 == 0 { 0.016 } else { -0.022 }, 0.004 + 0.018 * i as f64, 0.075 - 0.010 * i as f64 - 0.012 * (i % 2) as f64, -0.012, 0.012,
                        0.0014);
                }
            }
            _ => {
                self.s.group_2(0.0058, Sculpt::GLOW);
                for i in 0..4 {
                    let h: f64 = 0.100 - 0.016 * i as f64;
                    self.flame(&s!("armL"), x - 0.014 + i as f64 * 0.028, y - 0.006 - (i * i) as f64 * 0.008, -0.008 + 0.014 * (i % 2) as f64, 0.014
                        + 0.016 * i as f64, h);
                }
            }
        }
    }
    pub fn limb(&self, bone: &Str, col: i32, x: f64, y: f64, z: f64, dx: f64, dy: f64, dz: f64, r0: f64, r1: f64) {
        self.s.cone(bone, x - dx * 0.15, y - dy * 0.15, z - dz * 0.15, x + dx * 0.5, y + dy * 0.55, z + dz * 0.4, r0, (r0 + r1) * 0.5, col,
            r0 * 0.4).tint(self.tint.get()).mirror().cone(bone, x + dx * 0.5, y + dy * 0.55, z + dz * 0.4, x + dx, y + dy, z + dz, (r0 + r1) * 0.5, r1, col,
            r0 * 0.4).tint(self.tint.get()).mirror();
    }
    /// A tongue of fire: yellow at the root, red at the tip.
    pub fn flame(&self, bone: &Str, x: f64, y: f64, z: f64, dx: f64, h: f64) {
        let p: Arr<Arr<f64>> = arr![arr![0., -0.012, 0.014], arr![dx * 0.1 + 0.006, h * 0.30, 0.017], arr![dx * 0.6 - 0.004, h * 0.66, 0.010], arr![dx + 0.004,
            h, 0.0015]];
        let c: Arr<i32> = arr![0xffd860, 0xffa030, 0xff6a1c];
        for i in 0..3 {
            self.s.cone(bone, x + p[i][0], y + p[i][1], z - i as f64 * 0.006, x + p[i + 1][0], y + p[i + 1][1], z - (i + 1) as f64 * 0.006, p[i][2], p[i
                + 1][2], c[i], 0.006).glow(0.9 - 0.15 * i as f64).mirror();
        }
    }
    // ------------------------------------------------------------------ legs and feet
    pub fn knee(&self) -> f64 { self.b.leg.get() * 0.535 }
    /// A spot in front of the leg (a = 0), a above 0 towards the outside; y from hip to ankle.
    pub fn leg(&self, y: f64, R: f64, a: f64, o: &Arr<f64>) {
        let ky: f64 = self.knee() + 0.02;
        let mut x: f64 = Default::default();
        let mut z: f64 = Default::default();
        if y > ky {
            let t: f64 = (self.b.leg.get() + 0.005 - y) / (self.b.leg.get() + 0.005 - ky);
            x = self.b.hip_w.get() - 0.003 + 0.013 * t;
            z = 0.012 * t;
        } else {
            let t: f64 = (ky - y) / (ky - 0.115);
            x = self.b.hip_w.get() + 0.010 + 0.004 * t;
            z = 0.012 - 0.030 * t;
        }
        o.set(0, x + a.sin() * R);
        o.set(1, y);
        o.set(2, z + a.cos() * R);
    }
    /// Once around with half a panel or a whole one, whose picture runs back again behind the leg.
    pub fn turn(&self, panel: &Str, a: f64) -> f64 {
        let mut u: f64 = a.abs() / (Suit::PI / 2.);
        if u > 1. { u = 2. - u; }
        if Relief::panel(&cat!(self.set, "_", panel)).kind as i32 == 'F' as u16 as i32 { 0.5 + 0.5 * u * signum(a) } else { u }
    }
    // Raised rolled edges and chased ribs on the front of the plate.
    pub fn fluting(angle: f64, v: f64, depth: f64) -> f64 {
        let edge: f64 = min(v, 1. - v);
        let roll: f64 = (-((edge - 0.047) / 0.032).powf(2.)).exp();
        let crest: f64 = max(0., angle.cos()).powf(3.);
        depth * (1.35 * roll + crest * Suit::ss(0.065, 0.18, edge) * (0.45 + 0.55 * (9. * angle).cos()))
    }
    pub fn legs(&self) {
        let ky: f64 = self.knee();
        let kn: f64 = self.f.kn;
        let th: f64 = self.f.th;
        let in_: Arr<f64> = arr![self.b.hip_w.get() + 0.01, ky, 0.01];
        let sn: Arr<f64> = arr![self.b.hip_w.get() + 0.012, ky * 0.55, 0.];
        self.bend(&s!("knee"), if self.q.get() >= 2 { 32 } else { 16 }, if self.q.get() >= 2 { 24 } else { 14 }, &in_, 0.006, &arr![s!("shinL"), s!("legL")],
            &fun!(move |x: f64, y: f64, v: f64| arr![Suit::ss(0.2, 0.75, v), 1. - Suit::ss(0.2, 0.75, v)]), true, &{
            let this = me(self);
            fun!(move |u: f64, v: f64, o: &Arr<f64>| {
                let a: f64 = (u - 0.5) * 2. * 1.80;
                let w: f64 = (min(1., v * 1.05) * Suit::PI).sin();
                let R: f64 = kn + 0.014 + 0.020 * max(0., w).powf(0.8) * (0.45 + 0.55 * max(0., a.cos()));
                this.leg(ky + 0.090 - 0.175 * v, R, a, o);
                o.set(3, u);
                o.set(4, v);
            })
        });
        if self.q.get() == 0 { return; }
        self.bend(&s!("greave"), if self.q.get() >= 2 { 40 } else { 24 }, if self.q.get() >= 2 { 28 } else { 14 }, &sn, 0.005, &arr![s!("shinL")],
            &Suit::one(&arr![1.]), true, &{
            let this = me(self);
            fun!(move |u: f64, v: f64, o: &Arr<f64>| {
                let a: f64 = (u - 0.5) * 2. * Suit::PI;
                let y: f64 = ky - 0.056 + (0.128 - ky + 0.056) * v;
                let mut R: f64 = this.f.ca + 0.024 + (this.f.an + 0.022 - this.f.ca - 0.024) * Suit::ss(0.1, 1., v) + 0.008 * (1. - Suit::ss(0., 0.15, v))
                    + 0.007 * Suit::ss(0.9, 1., v);
                if this.q.get() >= 2 { R += Suit::fluting(a, v, 0.0034); }
                this.leg(y, R, a, o);
                o.add(2, if a.cos() > 0. { 0.006 * a.cos().powf(6.) } else { -0.006 * (v * Suit::PI).sin() * a.cos().abs() });
                o.set(3, this.turn(&s!("greave"), a));
                o.set(4, v);
            })
        });
        self.bend(&s!("thigh"), if self.q.get() >= 2 { 48 } else { 28 }, if self.q.get() >= 2 { 24 } else { 10 }, &arr![self.b.hip_w.get(),
            self.b.leg.get() * 0.8, 0.], 0.005, &arr![s!("legL")], &Suit::one(&arr![1.]), true, &{
            let this = me(self);
            fun!(move |u: f64, v: f64, o: &Arr<f64>| {
                let a: f64 = (u - 0.5) * 2. * Suit::PI;
                let y: f64 = this.b.leg.get() * 0.87 - 0.020 * max(0., -((u - 0.5) * 2. * Suit::PI).cos()) * (1. - v) + (ky
                    + 0.072 - this.b.leg.get() * 0.87) * v;
                let mut R: f64 = th + 0.018 + (kn + 0.018 - th - 0.018) * v + 0.006 * Suit::ss(0.85, 1., v);
                if this.q.get() >= 2 { R += Suit::fluting(a, v, 0.003); }
                this.leg(y, R, a, o);
                o.set(3, this.turn(&s!("thigh"), a));
                o.set(4, v);
            })
        });
        if self.q.get() >= 3 || self.k.get() >= 5 && self.q.get() >= 1 { self.knees(); }
        if self.q.get() >= 3 {
            self.s.group_2(0.0050, Sculpt::GLOW).ball(&s!("shinL"), self.b.hip_w.get() + 0.010, ky + 0.016, 0.012 + kn + 0.034, 0.011, 0.015, 0.008, 0xffffff,
                0.003).tint(3).glow(0.9).mirror();
        }
    }
    pub fn knees(&self) {
        let ky: f64 = self.knee();
        let x: f64 = self.b.hip_w.get() + 0.012 + self.f.kn + 0.020;
        match self.k.get() {
            3 => {
                self.d.wing(&s!("shinL"), x - 0.004, ky + 0.020, 0.004, 0.6, 0.25, 1.15, 3, 0.075, 0.0085, Sculpt::METAL, if self.own.get() { 0 } else { 2 },
                    Suit::st().TONE[3]);
            }
            5 => {
                self.s.group_2(0.0052, Sculpt::METAL);
                self.limb(&s!("shinL"), if self.own.get() { 0x8a8698 } else { 0xffffff }, x, ky + 0.02, 0.010, 0.030, 0.040, 0., 0.010, 0.0016);
            }
            6 => {
                self.s.group_2(0.0052, Sculpt::GLOSS);
                self.limb(&s!("shinL"), 0xb4e2fa, x, ky + 0.02, 0.010, 0.022, 0.055, -0.004, 0.010, 0.0014);
                self.limb(&s!("shinL"), 0xe0f6ff, x, ky - 0.005, 0.006, 0.030, 0.030, -0.004, 0.008, 0.0014);
            }
            7 => {
                self.s.group_2(0.0054, Sculpt::GLOW);
                self.flame(&s!("shinL"), x - 0.002, ky + 0.010, 0.008, 0.016, 0.062);
            }
            _ => {}
        }
    }
    pub fn feet(&self) {
        let big: bool = self.b == Cast::st().FOLK;
        let F: f64 = if big { 1.32 } else { 1. };
        let x: f64 = self.b.hip_w.get() + 0.015;
        let r: Arr<Arr<f64>> = arr![arr![0., 0.148, 0.046, 0.004], arr![0.18, 0.124, 0.048, 0.018], arr![0.42, 0.100, 0.051, 0.052], arr![0.70, 0.080, 0.050,
            0.100], arr![0.90, 0.062, 0.042, 0.138], arr![1., 0.022, 0.026, 0.158]];
        let sole: i32 = if self.k.get() < 2 { 0x3c2c20 } else { 0x2a2628 };
        self.s.group_2(0.0076, Sculpt::LEATHER).cone(&s!("shinL"), x - 0.003, self.b.leg.get() * 0.20, 0.002, x, 0.11, -0.022, self.f.an + 0.010, self.f.an
            + 0.004, sole, 0.02).mirror().cone(&s!("footL"), x, 0.062 * F, -0.034, x + 0.003, 0.044 * F, 0.078 * F, 0.036 * F, 0.030 * F, sole,
            0.03).mirror().cone(&s!("footL"), x, 0.016, -0.045 * F, x + 0.004, 0.014, 0.112 * F, 0.036 * F, 0.036 * F, sole, 0.008).mirror();
        self.s.box_(&s!("footL"), x, -0.03, 0.04, 0.12, 0.03, 0.26, 0.004, 0xffffff, 0.).hole().mirror();
        self.bend(&s!("boot"), 16, 14, &arr![x, 0.02, 0.05], 0.005, &arr![s!("footL"), s!("shinL")], &fun!(move |px: f64, y: f64, v: f64| {
            let e: f64 = 0.45 * (1. - Suit::ss(0., 0.3, v));
            return arr![1. - e, e];
        }), true, &{
            let r = r.clone();
            fun!(move |u: f64, v: f64, o: &Arr<f64>| {
                let a: f64 = (u - 0.5) * 2. * 1.60;
                let c: Arr<f64> = Suit::row(&r, v);
                let cs: f64 = max(0., a.cos());
                let top: f64 = c[1] * (if v < 0.25 { 1. } else { F });
                o.set(0, x + 0.003 + a.sin() * (c[2] + 0.004) * F);
                o.set(1, 0.012 + (top - 0.012) * cs.powf(0.62));
                o.set(2, c[3] * F - 0.040 * F * (1. - cs) * (1. - v * 0.6));
                o.set(3, u);
                o.set(4, v);
            })
        });
        if self.q.get() >= 3 {
            self.s.group_2(0.0050, Sculpt::METAL);
            if self.k.get() == 3 || self.k.get() == 4 {
                self.d.wing(&s!("shinL"), x + self.f.an + 0.018, 0.130, -0.030, 1.1, 0.35, 1.25, 3 + self.q.get() - 3, 0.090, 0.0085, Sculpt::METAL,
                    if self.own.get() { 0 } else { 2 }, Suit::st().TONE[self.k.get()]);
            } else if self.k.get() == 7 {
                self.s.group_2(0.0054, Sculpt::GLOW);
                self.flame(&s!("shinL"), x + self.f.an + 0.016, 0.118, -0.026, 0.012, 0.060);
            } else if self.k.get() >= 5 {
                self.limb(&s!("shinL"), self.tone(), x + self.f.an + 0.012, 0.120, -0.030, 0.034, 0.040, -0.020, 0.009, 0.0014);
            }
        }
    }
    // ------------------------------------------------------------------ the helmet
    pub fn head(&self) {
        let Y1: f64 = self.f.hd_y + self.f.h_y + 0.030 * self.f.k;
        let Y0: f64 = self.f.hd_y - self.f.h_y * 1.10;
        let yc: f64 = self.f.hd_y + 0.012;
        let X: f64 = self.f.h_x + 0.020;
        let Z: f64 = self.f.h_z + 0.024;
        let z: f64 = self.f.hd_z;
        let in_: Arr<f64> = arr![0., self.f.hd_y, z];
        let hb: Arr<Str> = arr![s!("head")];
        let shell: Fun<dyn Fn(f64, f64, &Arr<f64>)> = fun!(move |a: f64, v: f64, o: &Arr<f64>| {
            let y: f64 = Y1 + (Y0 - Y1) * v;
            let e: f64 = if y > yc { max(0., 1. - ((y - yc) / (Y1 - yc)).powf(2.)).sqrt() } else { 1. };
            let low: f64 = Suit::ss(0., 1., (yc - y) / (yc - Y0));
            let cs: f64 = a.cos();
            let sn: f64 = a.sin();
            let rx: f64 = X * (if y > yc { e } else { 1. - 0.13 * low });
            let rz: f64 = Z * (if y > yc { e } else { 1. });
            let nose: f64 = if cs > 0. { 0.013 * cs.powf(10.) * Suit::ss(0.15, 0.45, v) * (1. - 0.3 * low) } else { 0.024 * (-cs).powf(2.) * Suit::ss(0.72, 1.,
                v) };
            o.set(0, rx * Suit::pw(sn, 0.96));
            o.set(1, y - (if cs > 0. { 0.012 * cs.powf(4.) * low } else { 0.014 * low * -cs }));
            o.set(2, z + Suit::pw(cs, 0.94) * (rz + nose) - (if cs > 0. { 0.010 * low * (1. - cs) } else { 0. }));
        });
        self.bend(&s!("helm"), 22, 30, &in_, 0.007, &hb, &Suit::one(&arr![1.]), true, &{
            let shell = shell.clone();
            fun!(move |u: f64, w: f64, o: &Arr<f64>| {
                let v: f64 = 0.004 + 0.996 * (w * 0.55 + w * w * 0.45);
                (shell)(u * Suit::PI * 0.52, v, o);
                o.set(3, u);
                o.set(4, v);
            })
        });
        self.bend(&s!("nape"), 14, 24, &in_, 0.007, &hb, &Suit::one(&arr![1.]), true, &{
            let shell = shell.clone();
            fun!(move |u: f64, w: f64, o: &Arr<f64>| {
                let v: f64 = 0.004 + 0.996 * (w * 0.55 + w * w * 0.45);
                (shell)(Suit::PI - u * Suit::PI * 0.49, v, o);
                o.mul(0, 0.996);
                o.set(3, u);
                o.set(4, v);
            })
        });
        // mail between helmet and collar, so that no bare neck shows
        let lo: f64 = self.sh.get() + 0.030 * self.n.get();
        let hi: f64 = self.f.hd_y - self.f.h_y * 0.62;
        let bk: f64 = self.f.hd_z * 0.5;
        self.bend(&s!("mail"), 28, 8, &arr![0., self.nk.get(), bk], 0.004, &arr![s!("head"), s!("chest")], &fun!(move |x: f64, y: f64, v: f64| {
            let c: f64 = Suit::ss(0.15, 0.90, v);
            return arr![1. - c, c];
        }), false, &{
            let this = me(self);
            fun!(move |u: f64, v: f64, o: &Arr<f64>| {
                let a: f64 = (u - 0.5) * 2. * Suit::PI;
                let R: f64 = (0.078 - 0.018 * Suit::ss(0., 0.6, v)) * max(1., this.f.h_x / 0.098 * 0.9);
                o.set(0, a.sin() * R);
                o.set(1, hi + (lo - hi) * v);
                o.set(2, a.cos() * R * 0.96 + bk);
                o.set(3, (u * 6. % 2. - 1.).abs());
                o.set(4, 0.1 + 0.8 * v);
            })
        });
        if self.q.get() >= 1 { self.crest(Y1, yc, X, Z, z); }
        if self.q.get() >= 3 {
            self.s.group_2(0.0048, Sculpt::GLOW).ball(&s!("head"), 0., self.f.hd_y + self.f.h_y * 0.50, z + Z + 0.008, 0.011, 0.016, 0.008, 0xffffff,
                0.002).tint(3).glow(1.);
        }
    }
    pub fn horn(&self, mat: i32, col: i32, tip: i32, glow: f64, p: &Arr<f64>) {
        // x, y, z, radius of every joint
        self.s.group_2(0.0062, mat);
        let c: i32 = p.len() / 4 - 1;
        for i in 0..c {
            let t: f64 = i as f64 / max(1, c - 1) as f64;
            self.s.cone(&s!("head"), p[i * 4], p[i * 4 + 1], p[i * 4 + 2], p[i * 4 + 4], p[i * 4 + 5], p[i * 4 + 6], p[i * 4 + 3], p[i * 4 + 7],
                Dress::mixed(col, tip, t), 0.008).tint(if self.own.get() { 0 } else { 1 });
            if t > 0.55 && glow > 0. { self.s.mat(Sculpt::GLOW).glow(glow * t); }
            self.s.mirror();
        }
    }
    pub fn crest(&self, top: f64, yc: f64, X: f64, Z: f64, z: f64) {
        let m: f64 = self.f.k * self.f.h_x / 0.098;
        let g: f64 = 0.85 + 0.08 * self.q.get() as f64;
        let x: f64 = X * 0.84;
        let y: f64 = yc + (top - yc) * 0.42;
        match self.k.get() {
            0 => {
                let p: Arr<Arr<f64>> = arr![arr![0., 0., 0., 0.050, 0.085, -0.020, 0.013, 0.011], arr![0.050, 0.085, -0.020, 0.105, 0.150, -0.020, 0.011,
                    0.008], arr![0.105, 0.150, -0.020, 0.110, 0.235, 0.000, 0.008, 0.002], arr![0.050, 0.085, -0.020, 0.035, 0.165, 0.010, 0.008, 0.002],
                    arr![0.105, 0.150, -0.020, 0.175, 0.190, -0.040, 0.007, 0.002], arr![0.078, 0.118, -0.020, 0.130, 0.115, 0.020, 0.007, 0.002]];
                self.s.group_2(0.0056, Sculpt::WOOD);
                for a in p.slice() {
                    self.s.cone(&s!("head"), x * 0.86 + a[0] * m * g, y + a[1] * m * g, z + a[2] * m * g, x * 0.86 + a[3] * m * g, y + a[4] * m * g, z
                        + a[5] * m * g, a[6] * m, a[7] * m, if self.own.get() { 0x9a7448 } else { 0xffffff }, 0.006).tint(self.tint.get()).mirror();
                }
            }
            1 => {
                self.horn(Sculpt::STONE, if self.own.get() { 0x9c9c94 } else { 0xffffff }, if self.own.get() { 0xc4c0b0 } else { 0xffffff }, 0.,
                    &arr![x * 0.92, y - 0.02, z + 0.050, 0.017 * m, x * 1.20, y + 0.005, z + 0.060, 0.014 * m, x * 1.28, y + 0.055 * g, z + 0.050, 0.009 * m,
                    x * 1.16, y + 0.100 * g, z + 0.040, 0.002]);
            }
            2 => {
                if self.q.get() >= 2 { self.plume(if self.own.get() { 0x8a2430 } else { 0xffffff }, top, z); }
            }
            3 => {
                self.s.group_2(0.0052, Sculpt::METAL);
                self.d.wing(&s!("head"), X + 0.004, y - 0.010, z + 0.010, 0.70, 0.75, 1.40, 4, 0.105 * m * g, 0.0115, Sculpt::METAL,
                    if self.own.get() { 0 } else { 2 }, Suit::st().TONE[3]);
                if self.q.get() >= 2 { self.plume(if self.own.get() { 0xa02436 } else { 0xffffff }, top, z); }
                if self.q.get() >= 3 { self.crown(top, z, 0.040 * m); }
            }
            4 => {
                self.s.group_2(0.0054, Sculpt::GLOSS);
                let c: i32 = if self.own.get() { 0xf0f6ff } else { 0xffffff };
                for i in 0..3 {
                    self.s.cone(&s!("head"), X * (0.98 - 0.02 * i as f64), y - 0.012 + 0.020 * i as f64, z + 0.012 - 0.026 * i as f64, X
                        + 0.040 * m * g - 0.008 * i as f64, y + (0.060 + 0.022 * i as f64) * m * g, z - 0.030 - 0.034 * i as f64, 0.013 * m, 0.0016, c,
                        0.004).tint(self.tint.get()).mirror();
                }
                self.s.cone(&s!("head"), 0., top - 0.010, z + 0.02, 0., top + 0.040 * g, z - 0.012, 0.016 * m, 0.002, c, 0.006).tint(self.tint.get());
            }
            5 => {
                self.horn(Sculpt::METAL, if self.own.get() { 0x4a4458 } else { 0xffffff }, if self.own.get() { 0x9a6ae0 } else { 0xffffff },
                    if self.own.get() { 0.75 } else { 0. }, &arr![x * 0.84, y, z + 0.020, 0.022 * m, x * 1.36, y + 0.012, z + 0.016, 0.020 * m, x * 1.86, y
                    + 0.055 * g, z + 0.010, 0.016 * m, x * 1.92, y + 0.115 * g, z + 0.012, 0.010 * m, x * 1.66, y + 0.175 * g, z + 0.020, 0.002]);
            }
            6 => {
                self.s.group_2(0.0054, Sculpt::GLOSS);
                for i in 0..7 {
                    let a: f64 = -1.35 + i as f64 * 0.45;
                    let h: f64 = (if i == 3 { 0.105 } else if i % 2 == 0 { 0.070 } else { 0.048 }) * g;
                    self.s.cone(&s!("head"), a.sin() * X * 0.74, y + 0.012, z + a.cos() * Z * 0.74, a.sin() * X * 0.96, y + 0.012 + h * m, z
                        + a.cos() * Z * 0.90, 0.012 * m, 0.0014, if i % 2 == 0 { 0xc8ecff } else { 0x8ccaf0 }, 0.004).tint(self.tint.get());
                    if self.q.get() >= 3 { self.s.glow(0.25); }
                }
            }
            _ => {
                self.horn(Sculpt::STONE, if self.own.get() { 0x40302c } else { 0xffffff }, if self.own.get() { 0xff8a28 } else { 0xffffff },
                    (if self.own.get() { 1 } else { 0 }) as f64, &arr![x * 0.84, y, z + 0.020, 0.022 * m, x * 1.40, y + 0.005, z + 0.016, 0.020 * m, x * 1.84,
                    y + 0.055 * g, z + 0.010, 0.016 * m, x * 1.86, y + 0.125 * g, z + 0.010, 0.009 * m, x * 1.62, y + 0.185 * g, z + 0.016, 0.002]);
                if self.q.get() >= 2 {
                    self.s.group_2(0.0056, Sculpt::GLOW);
                    for i in 0..4 {
                        let zz: f64 = z + 0.045 - i as f64 * 0.035;
                        let h: f64 = (0.050 + 0.012 * (i % 2) as f64) * g;
                        self.s.cone(&s!("head"), 0., top - 0.020 - (i * i) as f64 * 0.003, zz, 0., top + h * 0.5, zz - 0.010, 0.015, 0.012, 0xffc850,
                            0.006).glow(0.9).cone(&s!("head"), 0., top + h * 0.5, zz - 0.010, 0., top + h, zz - 0.026, 0.012, 0.0016, 0xff7a20,
                            0.006).glow(0.8);
                    }
                }
            }
        }
    }
    pub fn plume(&self, col: i32, top: f64, z: f64) {
        self.s.group_2(0.0066, Sculpt::HAIR);
        for i in 0..10 {
            let t: f64 = i as f64 / 9.;
            let a: f64 = -0.35 + t * 2.;
            let R: f64 = 0.118 * self.f.k;
            let y: f64 = top - 0.118 * self.f.k;
            self.s.cone(&s!("head"), 0., y + a.cos() * R, z - a.sin() * R, 0., y + (a + 0.10).cos() * (R + 0.055 - 0.012 * t), z - (a + 0.16).sin() * (R
                + 0.060), 0.015, 0.010, col, 0.010).tint(if self.own.get() { 0 } else { 3 }).cone(&s!("head"), 0., y + (a + 0.10).cos() * (R
                + 0.055 - 0.012 * t), z - (a + 0.16).sin() * (R + 0.060), 0., y + (a + 0.42).cos() * (R + 0.060 - 0.02 * t), z - (a + 0.42).sin() * (R
                + 0.080), 0.010, 0.002, col, 0.010).tint(if self.own.get() { 0 } else { 3 });
        }
    }
    pub fn crown(&self, top: f64, z: f64, R: f64) {
        self.s.group_2(0.0050, Sculpt::METAL).ring(&s!("head"), 0., top - 0.006, z, R, 0.006, 1., self.tone(), 0.002).tint(if self.own.get() { 0 } else { 2 });
        for i in 0..7 {
            let a: f64 = (i * 2) as f64 * Suit::PI / 7.;
            self.s.cone(&s!("head"), a.sin() * R, top - 0.004, z + a.cos() * R, a.sin() * R * 1.18, top + 0.034, z + a.cos() * R * 1.18, 0.0075, 0.003,
                self.tone(), 0.002).tint(if self.own.get() { 0 } else { 2 }).ball(&s!("head"), a.sin() * R * 1.18, top + 0.036, z + a.cos() * R * 1.18, 0.0052,
                0.0052, 0.0052, 0xffffff, 0.001).mat(Sculpt::GLOW).tint(3).glow(0.7);
        }
    }
}

/// Where a spot of the panel lies: u and v from 0 to 1 give x, y, z and the place in the panel.
pub type At = dyn Fn(f64, f64, &Arr<f64>);

pub type Pull = dyn Fn(f64, f64, f64) -> Arr<f64>;

