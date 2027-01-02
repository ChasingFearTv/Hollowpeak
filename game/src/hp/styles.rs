#[allow(unused_imports)]
use crate::prelude::*;

/// The hairstyles and beards of everybody: how the hair is parted, combed, cut and tied. The hair itself is grown by engine.anim.Hair, root by root.
#[derive(Default)]
#[repr(C)]
pub struct Styles {
    pub s: Fin<Ref<Sculpt>>,
    pub h: Fin<Ref<Hair>>,
    pub skull: Fin<Ref<sculpt::Group>>,
    pub man: Fin<bool>,
}
impl rt::Obj for Styles {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 389, name: "hp.Styles", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.s, to);
        rt::cycles::see(&self.h, to);
        rt::cycles::see(&self.skull, to);
    }
}
/// What all of `Styles` share.
#[derive(Default)]
pub struct StylesStatics {
    /// Angle around the head (0 front, 180 back) and height of the hairline: forehead, temple, the point before the ear, above the ear, behind it, nape.
    pub LINE: Fin<Arr<f64>>,
    pub BONES: Fin<Arr<Str>>,
}
static STYLES_STATICS: rt::shared::Statics<StylesStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Styles {
    pub const CROWN: i32 = 7;
    pub const LOCKS: i32 = 9;
    pub const FRINGE: i32 = 10;
    pub const GOLD: i32 = 0xe0a83c;
    pub const RED: i32 = 0xc42a34;
    pub const JADE: i32 = 0x4fb08a;
    #[inline]
    pub fn st() -> &'static StylesStatics { STYLES_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static StylesStatics) {
        Fin::init(&st.LINE, arr![0., 1.6655, 22., 1.6680, 42., 1.6700, 56., 1.6500, 66., 1.6180, 76., 1.5820, 83., 1.5900, 92., 1.6160, 104., 1.6060, 118.,
            1.5680, 138., 1.5320, 180., 1.5150]);
        Fin::init(&st.BONES, arr![s!("head"), s!("hairA"), s!("hairB"), s!("hairC"), s!("hairD"), s!("lockAL"), s!("lockBL"), s!("lockCL"), s!("lockAR"),
            s!("lockBR"), s!("lockCR")]);
    }
    pub fn new(s: &Ref<Sculpt>, man: bool) -> Ref<Styles> {
        let it = Ref::<Styles>::alloc(); it.construct(s, man); it
    }
    pub fn construct(&self, s: &Ref<Sculpt>, man: bool) {
        Fin::init(&self.s, s.clone());
        Fin::init(&self.man, man);
        let k: Ref<Sculpt> = Sculpt::new(&Cast::st().HERO.rig());
        Dress::skull_4(&k, 1.10, -0.162, man);
        Fin::init(&self.skull, k.current());
        Fin::init(&self.h, Hair::new(s, &self.skull, &Styles::st().LINE, &Styles::st().BONES, &fun!(move |a0: f64, a1: f64, a2: f64,
            a3: &Arr<f64>| { Styles::weigh(a0, a1, a2, a3); }), 5));
        if man {
            let w: Ref<Sculpt> = Sculpt::new(&Cast::st().HERO.rig());
            Dress::skull_4(&w, 1.10, -0.162, false);
            self.h.made.set(w.current());
        }
        self.h.zone.set(fun!(move |r: &Ref<hair::Root>| (if r.in_.get() > 0.060 { Styles::CROWN } else if r.angle.get() < 1.05 { Styles::FRINGE } else { Styles::LOCKS }) as f64));
    }
    /// Long hair hangs on bones of its own: down the back, and on each side of the neck. What grows in the middle of the face (beards) stays with the head.
    pub fn weigh(x: f64, y: f64, z: f64, w: &Arr<f64>) {
        let back: f64 = Styles::ss(-0.055, -0.105, z);
        let side: f64 = (1. - back) * Styles::ss(0.046, 0.066, x.abs());
        w.set(1, Styles::ss(1.524, 1.445, y) * back);
        w.set(2, Styles::ss(1.460, 1.385, y) * back);
        w.set(3, Styles::ss(1.406, 1.340, y) * back);
        w.set(4, Styles::ss(1.335, 1.265, y) * back);
        let l: i32 = if x > 0. { 5 } else { 8 };
        for i in 5..11 { w.set(i, 0.); }
        w.set(l, Styles::ss(1.544, 1.443, y) * side);
        w.set(l + 1, Styles::ss(1.453, 1.389, y) * side);
        w.set(l + 2, Styles::ss(1.397, 1.322, y) * side);
        w.set(0, 1. - w[1] - w[l]);
        for i in 1..4 { w.set(i, max(0., w[i] - w[i + 1])); }
        w.sub(l, w[l + 1]);
        w.sub(l + 1, w[l + 2]);
    }
    pub fn ss(a: f64, b: f64, v: f64) -> f64 { Noise::ss(a, b, v) }
    /// The dark ground below the hair. It ends well behind the hairline, so only single hairs reach the edge.
    pub fn under(&self, thick: f64, behind: f64) {
        self.shell(Sculpt::HAIR, thick, behind, 0x8a8a8a);
        self.scalp();
        self.s.group_2(0.0056, Sculpt::HAIR);
    }
    /// Skin darkened by the hair that grows from it; it fades out towards the hairline.
    pub fn scalp(&self) { self.shell(Sculpt::STUBBLE, 0.0029, 0.0004, 0xffffff); }
    /// Follows the head exactly, in two parts: what a hat covers and what it does not.
    pub fn shell(&self, mat: i32, by: f64, behind: f64, col: i32) {
        let k: Ref<Sculpt> = Sculpt::new(&Cast::st().HERO.rig());
        Dress::skull_4(&k, 1., 0., self.man.get());
        let real: Ref<sculpt::Group> = k.current();
        // the scalp fades out towards its limits: for the new body only at the hairline, not where the two parts meet
        let steep: f64 = if self.h.close.get() && mat == Sculpt::STUBBLE { 14. } else { 1. };
        self.s.group_2(0.0048, mat).limit(&{
            let this = me(self);
            fun!(move |x: f64, y: f64, z: f64| (max(behind, 0.045) - this.h.in_(x, y, z)) * steep)
        }).over(&s!("head"), &real, by * 1.1, 0., 1.612, 0., 0.106, 0.124, 0.150, col, 0.).tint(1).zone(7);
        self.s.group_2(0.0048, mat).limit(&{
            let this = me(self);
            fun!(move |x: f64, y: f64, z: f64| max(behind - this.h.in_(x, y, z), (this.h.in_(x, y, z) - 0.083) * steep))
        }).over(&s!("head"), &real, by * 1.1 - 0.00075, 0., 1.612, 0., 0.106, 0.124, 0.150, col, 0.).tint(1).zone(9);
    }
    // ---- ways to comb. Ears stand in the way of falling hair: it goes in front of them or behind.
    pub fn ears(p: &Arr<f64>, r: &Ref<hair::Root>, o: &Arr<f64>) {
        let ax: f64 = p[0].abs();
        if ax > 0.070 && p[1] > 1.545 && p[1] < 1.66 {
            let d: f64 = p[2] + 0.004;
            let k: f64 = Styles::ss(0.034, 0.012, d.abs()) * Styles::ss(1.66, 1.63, p[1]);
            o.add(2, (if r.z.get() > 0.012 { 1 } else { -1 }) as f64 * 2.2 * k);
            o.add(0, signum(p[0]) * 0.3 * k);
        }
    }
    /// Falls to both sides of a parting at x0, a little towards the back.
    pub fn parted(x0: f64, back: f64) -> Fun<dyn Fn(&Arr<f64>, &Arr<f64>, &Ref<hair::Root>, f64, &Arr<f64>)> { Styles::parted_3(x0, back, false) }
    pub fn parted_3(x0: f64, back: f64, tuck: bool) -> Fun<dyn Fn(&Arr<f64>, &Arr<f64>, &Ref<hair::Root>, f64, &Arr<f64>)> {
        fun!(move |p: &Arr<f64>, n: &Arr<f64>, r: &Ref<hair::Root>, gone: f64, o: &Arr<f64>| {
            let sd: f64 = (if r.x.get() + 0.006 * (r.z.get() * 90.).sin() < x0 { -1 } else { 1 }) as f64;
            let up: f64 = Styles::ss(0.45, 0.95, n[1]);
            o.set(0, sd * (0.9 * up + 0.22 * Styles::ss(1.60, 1.66, p[1])));
            o.set(1, -1.);
            o.set(2, -back * (if p[1] > 1.56 { 1. } else { 0.3 }));
            if p[1] < 1.52 {
                o.set(0, -signum(p[0]) * 0.10);
                o.set(2, if p[2] < 0.02 { -0.10 } else { 0.05 });
            }
            if p[2] > 0.030 && p[1] > 1.52 {
                let ax: f64 = p[0].abs();
                let q: f64 = Styles::ss(0.088, 0.076, ax) * Styles::ss(1.700, 1.672, p[1]);
                o.add(0, (sd * (2.3 - 15. * ax) - o[0]) * q);
                o.add(1, (-0.30 - 13. * ax - o[1]) * q);
                o.add(2, (-0.25 - o[2]) * q);
            }
            if tuck {
                let e: f64 = Styles::ss(1.560, 1.590, p[1]) * Styles::ss(1.668, 1.640, p[1]) * Styles::ss(-0.050, -0.020, p[2]);
                o.sub(2, 3.2 * e);
                o.mul(1, 1. - 0.45 * e);
                if p[1] < 1.56 {
                    {
                        let was = o[2]; o.set(2, was - 0.5 * Styles::ss(-0.03, 0.03, p[2]));
                    };
                }
            } else { Styles::ears(p, r, o); }
        })
    }
    /// Drawn together at one place; ends there.
    pub fn tied(x: f64, y: f64, z: f64) -> Fun<dyn Fn(&Arr<f64>, &Arr<f64>, &Ref<hair::Root>, f64, &Arr<f64>)> {
        fun!(move |p: &Arr<f64>, n: &Arr<f64>, r: &Ref<hair::Root>, gone: f64, o: &Arr<f64>| {
            let sx: f64 = if x == 0. { 0. } else { r.side.get() * x };
            let a: f64 = sx - p[0];
            let b: f64 = y - p[1];
            let c: f64 = z - p[2];
            let l: f64 = (a * a + b * b + c * c).sqrt();
            if l < 0.014 { return; }
            o.set(0, a / l);
            o.set(1, b / l + 0.25 * Styles::ss(0.03, 0., r.in_.get()) * Styles::ss(1.2, 0.6, r.angle.get()));
            o.set(2, c / l);
            if r.angle.get() > 1.1 && r.angle.get() < 1.9 && p[1] < 1.63 && gone < 0.03 { o.add(1, 0.5); }
        })
    }
    /// From the crown in all directions, the way short hair lies.
    pub fn whorl(side: f64) -> Fun<dyn Fn(&Arr<f64>, &Arr<f64>, &Ref<hair::Root>, f64, &Arr<f64>)> {
        fun!(move |p: &Arr<f64>, n: &Arr<f64>, r: &Ref<hair::Root>, gone: f64, o: &Arr<f64>| {
            let x: f64 = p[0] - 0.012;
            let z: f64 = p[2] + 0.055;
            let l: f64 = (x * x + z * z).sqrt() + 1e-6;
            let up: f64 = Styles::ss(0.3, 0.95, n[1]);
            o.set(0, x / l * up + side * up * 0.8 + z / l * up * 0.35);
            o.set(1, -0.9);
            o.set(2, z / l * up - x / l * up * 0.35);
            Styles::ears(p, r, o);
        })
    }
    /// Straight to the back and down the neck.
    pub fn back() -> Fun<dyn Fn(&Arr<f64>, &Arr<f64>, &Ref<hair::Root>, f64, &Arr<f64>)> {
        fun!(move |p: &Arr<f64>, n: &Arr<f64>, r: &Ref<hair::Root>, gone: f64, o: &Arr<f64>| {
            let b: f64 = Styles::ss(-0.02, -0.09, p[2]);
            o.set(0, p[0] * 1.5 * (1. - b));
            o.set(1, -0.10 - b);
            o.set(2, -1. + b * 0.8);
            if r.angle.get() > 0.9 && r.angle.get() < 1.7 {
                {
                    let was = o[1]; o.set(1, was + 0.25 * Styles::ss(0.05, 0., gone));
                };
            }
        })
    }
    pub fn front(r: &Ref<hair::Root>, deep: f64) -> bool { r.angle.get() < 0.98 && r.in_.get() < deep + 0.012 * r.a.get() && r.z.get() > 0.02 }
    /// A fringe that falls over the forehead to the side and always ends above the eyes.
    pub fn fringe(&self, n: i32, locks: i32, deep: f64, side: f64, end: f64, clump: f64) {
        self.h.count.set(n);
        self.h.locks.set(locks);
        self.h.width.set(0.0056);
        self.h.base.set(0.0045);
        self.h.depth.set(0.012);
        self.h.bend.set(0.020);
        self.h.lift.set(0.9);
        self.h.clump.set(clump);
        self.h.wave.set(0.);
        self.h.where_.set(fun!(move |r: &Ref<hair::Root>| (if Styles::front(r, deep) { 1 } else { 0 }) as f64));
        self.h.zone.set(fun!(move |r: &Ref<hair::Root>| Styles::FRINGE as f64));
        self.h.length.set(fun!(move |r: &Ref<hair::Root>| 0.125 - 0.15 * max(0., 0.02 - r.in_.get())));
        self.h.comb.set(fun!(move |p: &Arr<f64>, n1: &Arr<f64>, r: &Ref<hair::Root>, gone: f64, o: &Arr<f64>| {
            let low: f64 = end + 0.010 * (r.x.get() * 95. + 1.).sin() + 0.006 * r.b.get()
                + 0.30 * p[0].abs() * (if side == 0. { 0.25 } else { 0.10 }) - (if p[0].abs() > 0.062 { 0.05 } else { 0. });
            if p[1] < low && p[2] > 0.03 { return; }
            o.set(0, side * (0.55 + 0.4 * Styles::ss(1.66, 1.63, p[1])) + p[0] * 5.);
            o.set(1, -1.);
            o.set(2, 0.85 * Styles::ss(1.655, 1.70, p[1]) + 0.10);
        }));
        self.h.cover();
    }
    pub fn plain(&self) {
        self.h.width.set(0.0062);
        self.h.base.set(0.0035);
        self.h.depth.set(0.011);
        self.h.bend.set(0.016);
        self.h.lift.set(0.35);
        self.h.clump.set(0.55);
        self.h.wave.set(0.);
        self.h.curl.set(0.);
        self.h.stray.set(0.06);
        self.h.where_.set(fun!(move |r: &Ref<hair::Root>| 1.));
        self.h.zone.set(fun!(move |r: &Ref<hair::Root>| (if r.in_.get() > 0.060 { Styles::CROWN } else if r.angle.get() < 1.05 { Styles::FRINGE } else { Styles::LOCKS }) as f64));
    }
    pub fn c(x: f64, y: f64, z: f64, r: f64) -> Arr<f64> { arr![x, y, z, r] }
    pub fn flip(a: &Arr<Arr<f64>>) -> Arr<Arr<f64>> {
        let o: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(a.len());
        for i in 0..a.len() {
            o.set(i, a[i].copy());
            o[i].set(0, -o[i][0]);
        }
        o
    }
    pub fn both(&self, a: &Arr<Arr<f64>>, n: f64, wide: f64, twist: f64, zone: i32, shape: bool) {
        self.h.rope(a, n, wide, twist, 0.3, zone, shape);
        self.h.rope(&Styles::flip(a), n, wide, -twist, 0.3, zone, shape);
    }
    /// Two locks that frame the face, in front of the ears.
    pub fn sides(&self, low: f64, r: f64) {
        self.both(&arr![Styles::c(0.060, 1.672, 0.050, r * 0.5), Styles::c(0.079, 1.630, 0.048, r), Styles::c(0.084, 1.575, 0.046, r * 0.95), Styles::c(0.085,
            1.548, 0.049, r * 0.81), Styles::c(0.081, (low + 1.548) / 2., 0.054, r * 0.55), Styles::c(0.077, low, 0.052, 0.)], 4.8, 0.0031, 0.16,
            Styles::LOCKS, false);
    }
    pub fn tie(&self, x: f64, y: f64, z: f64, r: f64, tilt: f64, col: i32) {
        self.s.group_2(0.0034, Sculpt::CLOTH).ring(&s!("head"), x, y, z, r, 0.0052, 1., col, 0.001).turn(tilt, 0., 0.).tint(2).zone(9);
    }
    /// Where a beard grows: from the sideburns along the jaw to the chin, below the lips. deep: how far around from the middle (in degrees).
    pub fn jaw(x: f64, y: f64, z: f64, deep: f64) -> f64 {
        let a: f64 = (x.abs().atan2(z + 0.005) * 57.29577951308232);
        let L: Arr<f64> = arr![0., 1.5305, 10., 1.5335, 20., 1.5440, 36., 1.5530, 50., 1.5700, 62., 1.6020, 80., 1.6260];
        let mut i: i32 = 0;
        while i + 4 < L.len() && a > L[i + 2] { i += 2; }
        let t: f64 = max(0., min(1., (a - L[i]) / (L[i + 2] - L[i])));
        min(min(L[i + 1] + (L[i + 3] - L[i + 1]) * t - y - 0.0012 * (a * 0.9 + x * 40.).sin(), (deep - a) * 0.0015), y - 1.488 - 0.026 * Styles::ss(20., 75.,
            a))
    }
    /// Between the nose and the upper lip, running out past the corners of the mouth.
    pub fn lip(x: f64, y: f64, z: f64) -> f64 {
        let ax: f64 = x.abs();
        let low: f64 = 1.5470 - 5.5 * ax * ax * (if ax > 0.015 { 1.6 } else { 1. });
        let up: f64 = 1.5605 - 7. * ax * ax;
        if z < 0.04 { -1. } else { min(min(y - low, up - y), min(0.030 - ax, ax - 0.0006)) }
    }
    pub fn beard(n: i32, man: bool) -> Ref<cast::Model> {
        let d: Ref<Dress> = Dress::new(&Dress::st().HERO);
        let s: Ref<Sculpt> = d.s.clone();
        s.about(0., 1.48, 0., 1.10, 0., -0.014, 0.);
        let t: Ref<Styles> = Styles::new(&s, man);
        let h: Ref<Hair> = t.h.clone();
        h.zone.set(fun!(move |r: &Ref<hair::Root>| Styles::LOCKS as f64));
        s.group_2(0.0056, Sculpt::HAIR);
        if n != 5 {
            h.region.set(fun!(move |a0: f64, a1: f64, a2: f64| Styles::lip(a0, a1, a2)));
            t.shell(Sculpt::STUBBLE, 0.0017, 0.0004, 0xffffff);
            s.group_2(0.0056, Sculpt::HAIR);
            h.count.set(if n == 2 { 200 } else { 330 });
            h.locks.set(16);
            h.width.set(0.0034);
            h.base.set(0.0030);
            h.low.set(0.0016);
            h.depth.set(0.10);
            h.bend.set(0.012);
            h.lift.set(0.5);
            h.clump.set(if n == 1 { 0.55 } else { 0.35 });
            h.stray.set(0.03);
            h.length.set(fun!(move |r: &Ref<hair::Root>| if n == 2 { 0.010 } else { 0.013 + (if n == 1 { 0.55 } else { 0.30 }) * r.x.get().abs() }));
            h.comb.set(fun!(move |p: &Arr<f64>, m: &Arr<f64>, r: &Ref<hair::Root>, gone: f64, o: &Arr<f64>| {
                o.set(0, r.side.get());
                o.set(1, -0.75 + (if n == 1 && p[0].abs() > 0.030 { 1.6 } else { 0. }));
                o.set(2, if p[0].abs() > 0.024 { -0.4 } else { 0. });
            }));
            h.cover();
        }
        if n >= 2 {
            let deep: f64 = (if n == 5 { 15 } else { 77 }) as f64;
            h.region.set(fun!(move |x: f64, y: f64, z: f64| Styles::jaw(x, y, z, deep)));
            t.shell(Sculpt::STUBBLE, 0.0017, 0.0004, 0xffffff);
            if n == 3 || n == 4 { t.shell(Sculpt::HAIR, 0.0030, 0.006, 0x8a8a8a); }
            s.group_2(0.0056, Sculpt::HAIR);
            h.count.set(if n == 2 { 2600 } else if n == 5 { 260 } else { 1500 });
            h.locks.set(if n == 2 { 200 } else if n == 5 { 14 } else { 80 });
            h.width.set(if n == 2 { 0.0023 } else { 0.0050 });
            h.base.set(0.0026);
            h.low.set(0.0016);
            h.depth.set(if n == 2 { 0.010 } else { 0.060 });
            h.bend.set(0.018);
            h.lift.set(if n == 2 { 0.5 } else { 0.9 });
            h.clump.set(if n == 2 { 0.3 } else { 0.55 });
            h.stray.set(0.05);
            h.wave.set(if n == 3 { 0.0022 } else { 0. });
            h.waves.set(0.035);
            h.length.set(fun!(move |r: &Ref<hair::Root>| {
                let front: f64 = Styles::ss(1.25, 0.15, r.angle.get());
                return if n == 2 { 0.008 + 0.006 * front } else if n == 5 { 0.032 + 0.010 * r.b.get() } else if n == 3 { 0.024 + 0.066 * front * (0.8
                    + 0.4 * r.b.get()) } else { 0.020 + 0.030 * front };
            }));
            h.comb.set(if n == 4 {
                fun!(move |p: &Arr<f64>, m: &Arr<f64>, r: &Ref<hair::Root>, gone: f64, o: &Arr<f64>| {
                    let a: f64 = -p[0];
                    let b: f64 = 1.470 - p[1];
                    let c: f64 = 0.082 - p[2];
                    let l: f64 = (a * a + b * b + c * c).sqrt() + 1e-6;
                    if l < 0.012 { return; }
                    o.set(0, a / l);
                    o.set(1, b / l - 0.8);
                    o.set(2, c / l);
                })
            } else {
                fun!(move |p: &Arr<f64>, m: &Arr<f64>, r: &Ref<hair::Root>, gone: f64, o: &Arr<f64>| {
                    let under: f64 = Styles::ss(1.512, 1.492, p[1]);
                    o.set(0, -p[0] * (if n == 2 { 2 } else { 6 }) as f64);
                    o.set(1, -1.);
                    o.set(2, if r.angle.get() > 0.5 { 0.5 } else { 0.10 * under });
                })
            });
            h.cover();
            if n == 5 {
                h.rope(&arr![Styles::c(0., 1.502, 0.076, 0.010), Styles::c(0., 1.486, 0.083, 0.012), Styles::c(0., 1.466, 0.087, 0.008), Styles::c(0.001,
                    1.446, 0.088, 0.)], 4., 0.0040, 0.1, 0.4, Styles::LOCKS, true);
            }
            if n == 3 {
                h.rope(&arr![Styles::c(0., 1.505, 0.064, 0.020), Styles::c(0., 1.482, 0.076, 0.026), Styles::c(0., 1.450, 0.084, 0.019), Styles::c(0.003,
                    1.412, 0.085, 0.)], 3.4, 0.0052, 0.06, 0.5, Styles::LOCKS, true);
            }
            if n == 4 {
                h.rope(&arr![Styles::c(0., 1.505, 0.064, 0.018), Styles::c(0., 1.484, 0.078, 0.020), Styles::c(0., 1.466, 0.084, 0.013)], 3., 0.0046, 0.05,
                    0.2, Styles::LOCKS, true);
                h.braid(&arr![Styles::c(0., 1.472, 0.083, 0.014), Styles::c(0., 1.440, 0.088, 0.017), Styles::c(0., 1.400, 0.092, 0.015), Styles::c(0., 1.372,
                    0.093, 0.010)], 3, 3.4, 0.0044, Styles::LOCKS).rope(&arr![Styles::c(0., 1.372, 0.093, 0.008), Styles::c(0., 1.356, 0.094, 0.009),
                    Styles::c(0., 1.330, 0.094, 0.)], 4., 0.0040, 0.1, 0.5, Styles::LOCKS, true);
                s.group_2(0.0034, Sculpt::METAL).ring(&s!("head"), 0., 1.371, 0.093, 0.0088, 0.0040, 1., 0xd8a848,
                    0.001).tint(2).zone(Styles::LOCKS).ring(&s!("head"), 0., 1.468, 0.084, 0.0120, 0.0036, 1., 0xd8a848, 0.001).tint(2).zone(Styles::LOCKS);
            }
        }
        s.about(0., 0., 0., 1., 0., 0., 0.);
        d.done(1.74)
    }
    pub fn hair(n: i32, man: bool) -> Ref<cast::Model> { Styles::hair_3(n, man, false) }
    /// close: for the new body, see Hair.close.
    pub fn hair_3(n: i32, man: bool, close: bool) -> Ref<cast::Model> {
        let d: Ref<Dress> = Dress::new(&Dress::st().HERO);
        let s: Ref<Sculpt> = d.s.clone();
        s.about(0., 1.48, 0., 1.10, 0., -0.014, 0.);
        let t: Ref<Styles> = Styles::new(&s, man);
        let h: Ref<Hair> = t.h.clone();
        h.close.set(close);
        let mut flow: Fun<dyn Fn(&Arr<f64>, &Arr<f64>, &Ref<hair::Root>, f64, &Arr<f64>)> = Styles::whorl(0.);
        match n {
            0 => {
                t.under(0.0012, 0.009);
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.24));
                h.comb.set({ flow = Styles::tied(0., 1.640, -0.118); flow.clone() });
                h.where_.set(fun!(move |r: &Ref<hair::Root>| (if Styles::front(r, 0.020) { 0 } else { 1 }) as f64));
                h.count.set(2100);
                h.clump.set(0.30);
                h.cover();
                t.fringe(420, 15, 0.040, 0.75, 1.626, 0.72);
                t.sides(1.500, 0.0125);
                t.tie(0., 1.636, -0.124, 0.0155, 1.15, 0xc89a48);
                h.rope(&arr![Styles::c(0., 1.640, -0.110, 0.013), Styles::c(0., 1.640, -0.140, 0.018), Styles::c(0., 1.590, -0.178, 0.029), Styles::c(0.004,
                    1.500, -0.190, 0.030), Styles::c(0., 1.410, -0.186, 0.019), Styles::c(0.006, 1.335, -0.176, 0.)], 4.5, 0.0062, 0.3, 0.5, Styles::LOCKS,
                    true);
            }
            1 => {
                t.under(0.0012, 0.008);
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.030 + 0.034 * Styles::ss(0.02, 0.11, r.in_.get())));
                h.comb.set({ flow = Styles::whorl(0.25); flow.clone() });
                h.where_.set(fun!(move |r: &Ref<hair::Root>| (if Styles::front(r, 0.018) { 0 } else { 1 }) as f64));
                h.count.set(1500);
                h.locks.set(170);
                h.clump.set(0.62);
                h.lift.set(0.55);
                h.depth.set(0.015);
                h.cover();
                t.fringe(300, 17, 0.034, 0.45, 1.640, 0.78);
            }
            2 => {
                t.under(0.0012, 0.009);
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.36 - 0.04 * r.b.get() - (if r.angle.get() < 1.1 { 0.05 } else { 0. })));
                h.comb.set({ flow = Styles::parted_3(0.016, 0.38, true); flow.clone() });
                h.count.set(2500);
                h.locks.set(130);
                h.width.set(0.0074);
                h.clump.set(0.42);
                h.wave.set(0.0045);
                h.waves.set(0.115);
                h.base.set(0.0045);
                h.depth.set(0.014);
                h.cover();
                h.wave.set(0.);
                t.sides(1.445, 0.0105);
            }
            3 => {
                t.under(0.0012, 0.009);
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.20));
                h.comb.set({ flow = Styles::tied(0.082, 1.545, -0.012); flow.clone() });
                h.count.set(2300);
                h.clump.set(0.30);
                h.cover();
                for e in (-1..=1).step_by(2) {
                    h.braid(&arr![Styles::c(e as f64 * 0.078, 1.560, -0.014, 0.018), Styles::c(e as f64 * 0.092, 1.500, 0.012, 0.021),
                        Styles::c(e as f64 * 0.098, 1.420, 0.050, 0.020), Styles::c(e as f64 * 0.094, 1.345, 0.072, 0.015)], 4, 3.6, 0.0050,
                        Styles::LOCKS).rope(&arr![Styles::c(e as f64 * 0.094, 1.345, 0.072, 0.010), Styles::c(e as f64 * 0.094, 1.325, 0.076, 0.012),
                        Styles::c(e as f64 * 0.094, 1.290, 0.078, 0.)], 4., 0.0045, 0.2, 0.6, Styles::LOCKS, true);
                }
                s.group_2(0.0034, Sculpt::CLOTH);
                for e in (-1..=1).step_by(2) {
                    s.ring(&s!("head"), e as f64 * 0.094, 1.343, 0.072, 0.0110, 0.0046, 1., 0xffffff, 0.001).tint(2).zone(9);
                }
            }
            4 => {
                t.under(0.0012, 0.009);
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.20));
                h.comb.set({ flow = Styles::tied(0., 1.712, -0.050); flow.clone() });
                h.count.set(2300);
                h.clump.set(0.22);
                h.cover();
                t.knot(0., 1.722, -0.054, 0.032, 1.);
                t.sides(1.530, 0.0072);
            }
            5 => {
                t.under(0.0012, 0.008);
                h.count.set(1500);
                h.locks.set(58);
                h.clump.set(0.93);
                h.lift.set(1.3);
                h.bend.set(0.050);
                h.depth.set(0.020);
                h.stray.set(0.03);
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.070 + 0.055 * Styles::ss(0.02, 0.10, r.in_.get())));
                h.where_.set(fun!(move |r: &Ref<hair::Root>| (if Styles::front(r, 0.022) { 0 } else { 1 }) as f64));
                h.comb.set(fun!(move |p: &Arr<f64>, m: &Arr<f64>, r: &Ref<hair::Root>, gone: f64, o: &Arr<f64>| {
                    let q: f64 = max(0., r.in_.get() - 0.02) * 7.;
                    o.set(0, m[0] * 0.9);
                    o.set(1, 0.55 * q * (if r.angle.get() < 2. { 1. } else { 0.4 }) - 0.35 * (1. - q) - gone * 3.);
                    o.set(2, m[2] * 0.4 - 0.95);
                }));
                flow = Styles::whorl(0.);
                h.cover();
                t.fringe(380, 11, 0.040, 0.30, 1.624, 0.92);
            }
            6 => {
                t.under(0.0012, 0.009);
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.30));
                let a: Fun<dyn Fn(&Arr<f64>, &Arr<f64>, &Ref<hair::Root>, f64, &Arr<f64>)> = Styles::parted(-0.020, 0.10);
                flow = a.clone();
                h.comb.set({
                    let a = a.clone();
                    fun!(move |p: &Arr<f64>, m: &Arr<f64>, r: &Ref<hair::Root>, gone: f64, o: &Arr<f64>| {
                        if p[1] < 1.492 + 0.006 * r.b.get() { return; }
                        (a)(p, m, r, gone, o);
                        if p[1] < 1.535 {
                            o.set(0, -signum(p[0]) * 0.8);
                            o.set(2, if p[2] < 0. { 0.5 } else { -0.2 });
                        }
                    })
                });
                h.count.set(1900);
                h.locks.set(85);
                h.clump.set(0.30);
                h.depth.set(0.019);
                h.base.set(0.006);
                h.width.set(0.0070);
                h.cover();
            }
            7 => {
                t.under(0.0012, 0.008);
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.115 + 0.03 * r.b.get()));
                h.comb.set({ flow = Styles::back(); flow.clone() });
                h.count.set(1700);
                h.locks.set(85);
                h.clump.set(0.42);
                h.lift.set(1.);
                h.bend.set(0.026);
                h.depth.set(0.013);
                h.cover();
            }
            8 => {
                t.under(0.0060, 0.012);
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.060 + 0.045 * r.b.get()));
                h.comb.set({ flow = Styles::whorl(0.); flow.clone() });
                h.count.set(1700);
                h.locks.set(200);
                h.clump.set(0.72);
                h.wave.set(0.0085);
                h.waves.set(0.034);
                h.curl.set(1.);
                h.base.set(0.010);
                h.depth.set(0.024);
                h.lift.set(1.4);
                h.bend.set(0.035);
                h.width.set(0.0050);
                h.cover();
            }
            9 => {
                t.under(0.0012, 0.009);
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.24));
                h.comb.set({ flow = Styles::tied(0., 1.600, -0.112); flow.clone() });
                h.where_.set(fun!(move |r: &Ref<hair::Root>| (if Styles::front(r, 0.018) { 0 } else { 1 }) as f64));
                h.count.set(2100);
                h.clump.set(0.28);
                h.cover();
                t.fringe(330, 13, 0.036, -0.70, 1.632, 0.70);
                t.sides(1.520, 0.0095);
                h.braid(&arr![Styles::c(0., 1.612, -0.112, 0.022), Styles::c(0., 1.555, -0.158, 0.030), Styles::c(0., 1.440, -0.182, 0.030), Styles::c(0.,
                    1.320, -0.184, 0.026), Styles::c(0., 1.215, -0.180, 0.018)], 6, 3.6, 0.0058, Styles::LOCKS).rope(&arr![Styles::c(0., 1.215, -0.180, 0.012),
                    Styles::c(0., 1.190, -0.180, 0.016), Styles::c(0., 1.135, -0.176, 0.)], 4., 0.0050, 0.2, 0.7, Styles::LOCKS, true);
                s.group_2(0.0036, Sculpt::CLOTH).ring(&s!("hairD"), 0., 1.213, -0.180, 0.0150, 0.0056, 1., 0xffffff, 0.001).tint(2).zone(9);
            }
            10 => {
                h.count.set(700);
                h.locks.set(26);
                h.where_.set(fun!(move |r: &Ref<hair::Root>| (if r.x.get().abs() < 0.023 && r.in_.get() > 0.002 { 1 } else { 0 }) as f64));
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.085 + 0.030 * Styles::ss(1.2, 0.3, (r.angle.get() - 1.2).abs())));
                h.clump.set(0.80);
                h.lift.set(3.);
                h.bend.set(0.09);
                h.depth.set(0.004);
                h.width.set(0.0066);
                h.comb.set(fun!(move |p: &Arr<f64>, m: &Arr<f64>, r: &Ref<hair::Root>, gone: f64, o: &Arr<f64>| {
                    o.set(0, -p[0] * 9.);
                    o.set(1, if r.y.get() - 1.60 > 0. { 1. } else { 0.1 });
                    o.set(2, -0.55 - gone * 5.);
                }));
                h.cover();
                t.plain();
                h.where_.set(fun!(move |r: &Ref<hair::Root>| (if r.x.get().abs() < 0.021 { 0 } else { 1 }) as f64));
                flow = Styles::whorl(0.);
                t.stubble(900, 0.009, &flow);
            }
            11 => {
                flow = Styles::whorl(0.);
                t.stubble(1100, 0.008, &flow);
            }
            12 => {
                t.under(0.0012, 0.009);
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.20));
                h.comb.set({ flow = Styles::tied(0.052, 1.694, -0.036); flow.clone() });
                h.count.set(2300);
                h.clump.set(0.22);
                h.cover();
                t.fringe(240, 9, 0.020, 0., 1.636, 0.75);
                for e in (-1..=1).step_by(2) {
                    let x: f64 = e as f64 * 0.052;
                    let ring: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(11);
                    for i in 0..11 {
                        let a: f64 = -1.9 + i as f64 * 0.628;
                        ring.set(i, Styles::c(x + e as f64 * (0.010 + 0.010 * a.sin()), 1.734 + a.sin() * 0.036, -0.038 + a.cos() * 0.034, 0.0135));
                    }
                    h.tuft.set(0.06);
                    h.rope(&ring, 4., 0.0048, 0.5, 0.1, Styles::CROWN, true);
                    h.tuft.set(0.15);
                }
                t.sides(1.470, 0.0085);
                s.group_2(0.0036, Sculpt::CLOTH);
                for e in (-1..=1).step_by(2) {
                    s.ring(&s!("head"), e as f64 * 0.054, 1.699, -0.037, 0.0180, 0.0062, 1., Styles::RED, 0.002).turn(0., 0.,
                        -e as f64 * 0.6).zone(7).ball(&s!("head"), e as f64 * 0.070, 1.698, -0.014, 0.013, 0.010, 0.006, Styles::RED,
                        0.003).zone(7).sheet(&s!("head"), e as f64 * 0.074, 1.693, -0.010, e as f64 * 0.114, 1.590, 0.004, 0.006, 0.009, 0.0022, 0.003,
                        Styles::RED, 0.002).zone(7).ball(&s!("head"), e as f64 * 0.070, 1.698, -0.007, 0.0052, 0.0052, 0.0052, Styles::GOLD,
                        0.001).mat(Sculpt::METAL).zone(7);
                }
            }
            13 => {
                t.under(0.0012, 0.009);
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.20));
                h.comb.set({ flow = Styles::tied(0., 1.708, -0.056); flow.clone() });
                h.count.set(2900);
                h.width.set(0.0049);
                h.locks.set(185);
                h.clump.set(0.35);
                h.stray.set(0.028);
                h.cover();
                t.knot(0., 1.722, -0.058, 0.042, 1.);
                t.knot(0.008, 1.768, -0.056, 0.023, 0.8);
                t.sides(1.535, 0.0043);
                s.group_2(0.0034, Sculpt::METAL).ring(&s!("head"), 0., 1.712, -0.056, 0.036, 0.0042, 1., Styles::GOLD, 0.001).zone(7).cone(&s!("head"), -0.090,
                    1.742, -0.050, 0.094, 1.760, -0.056, 0.0030, 0.0030, Styles::GOLD, 0.001).zone(7).ball(&s!("head"), -0.094, 1.742, -0.050, 0.0088, 0.0088,
                    0.0088, Styles::RED, 0.001).mat(Sculpt::GLOSS).zone(7).ball(&s!("head"), 0.098, 1.761, -0.056, 0.0088, 0.0088, 0.0088, Styles::RED,
                    0.001).mat(Sculpt::GLOSS).zone(7);
                for i in 0..6 {
                    s.ball(&s!("head"), -0.094, 1.726 - i as f64 * 0.0125, -0.048, 0.0040, 0.0048, 0.0040,
                        if i % 2 == 0 { Styles::GOLD } else { Styles::JADE }, 0.001).mat(if i % 2 == 0 { Sculpt::METAL } else { Sculpt::GLOSS }).zone(7);
                }
                Dress::flower(&s, 0.058, 1.716, 0.034, 0.7, 0.75, 0.55, 0.021, 0xf2a0b0, Styles::GOLD);
                Dress::flower(&s, 0.078, 1.694, 0.016, 0.9, 0.5, 0.3, 0.014, 0xf8d0d8, Styles::GOLD);
            }
            // smooth and straight, cut level over the brows and beside the cheeks
            15 => {
                t.under(0.0012, 0.009);
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.42 - (if r.angle.get() < 1.1 { 0.05 } else { 0. })));
                h.comb.set({ flow = Styles::parted_3(0., 0.34, true); flow.clone() });
                h.count.set(2700);
                h.locks.set(170);
                h.width.set(0.0070);
                h.clump.set(0.30);
                h.base.set(0.0045);
                h.depth.set(0.012);
                h.stray.set(0.02);
                h.cover();
                t.fringe(560, 46, 0.036, 0., 1.622, 0.30);
                t.sides(1.492, 0.0125);
            }
            // one side long, the other shaved
            16 => {
                t.scalp();
                h.where_.set(fun!(move |r: &Ref<hair::Root>| (if r.x.get() < 0.034 { 1 } else { 0 }) as f64));
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.30 - 0.03 * r.b.get()));
                h.comb.set({ flow = Styles::parted_3(0.036, 0.22, true); flow.clone() });
                h.count.set(2100);
                h.locks.set(110);
                h.width.set(0.0074);
                h.clump.set(0.46);
                h.wave.set(0.0040);
                h.waves.set(0.12);
                h.base.set(0.0050);
                h.depth.set(0.016);
                h.lift.set(0.6);
                h.cover();
                h.where_.set(fun!(move |r: &Ref<hair::Root>| (if r.x.get() >= 0.030 { 1 } else { 0 }) as f64));
                h.count.set(900);
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.007));
                h.lift.set(0.4);
                h.depth.set(0.006);
                h.wave.set(0.);
                h.comb.set(Styles::whorl(0.));
                h.cover();
                h.where_.set(fun!(move |r: &Ref<hair::Root>| 1.));
            }
            // modelled in Tripo
            17 => {
                t.under(0.0012, 0.009);
                flow = Styles::parted(0., 0.30);
                h.laid(&s!("long"));
            }
            18 => {
                t.under(0.0012, 0.008);
                flow = Styles::whorl(0.25);
                h.laid(&s!("short"));
            }
            19 => {
                t.under(0.0012, 0.009);
                flow = Styles::back();
                h.laid(&s!("braid"));
            }
            20 => {
                t.under(0.0012, 0.009);
                flow = Styles::whorl(0.5);
                h.laid(&s!("emo"));
            }
            21 => {
                t.scalp();
                flow = Styles::whorl(0.);
                h.laid(&s!("mullet"));
                h.where_.set(fun!(move |r: &Ref<hair::Root>| (if r.angle.get() > 0.70 && r.angle.get() < 2. && r.in_.get() < 0.075 { 1 } else { 0 }) as f64));
                h.count.set(1500);
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.007));
                h.lift.set(0.4);
                h.depth.set(0.006);
                h.comb.set(flow.clone());
                h.cover();
                h.where_.set(fun!(move |r: &Ref<hair::Root>| 1.));
            }
            22 => {
                t.under(0.0014, 0.010);
                h.comb.set({ flow = Styles::parted_3(-0.019, 0.41, true); flow.clone() });
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.345 - 0.064 * r.b.get() - (if r.angle.get() < 1.16 { 0.066 } else { 0. })));
                h.count.set(3150);
                h.locks.set(104);
                h.width.set(0.0062);
                h.clump.set(0.57);
                h.wave.set(0.009);
                h.waves.set(0.106);
                h.base.set(0.005);
                h.depth.set(0.017);
                h.stray.set(0.035);
                h.lift.set(0.54);
                h.cover();
                h.wave.set(0.);
                t.fringe(540, 31, 0.051, 0.93, 1.637, 0.58);
                t.sides(1.420, 0.006);
            }
            23 => {
                t.under(0.0013, 0.008);
                h.comb.set({ flow = Styles::whorl(0.67); flow.clone() });
                h.length.set(fun!(move |r: &Ref<hair::Root>| 0.026 + 0.098 * Styles::ss(0.025, 0.132, r.in_.get())));
                h.count.set(2650);
                h.locks.set(150);
                h.width.set(0.0056);
                h.clump.set(0.53);
                h.wave.set(0.003);
                h.waves.set(0.080);
                h.depth.set(0.017);
                h.lift.set(0.70);
                h.stray.set(0.034);
                h.cover();
                h.wave.set(0.);
                t.fringe(410, 21, 0.046, 0.82, 1.630, 0.68);
            }
            _ => {
                t.under(0.0012, 0.009);
                let fall: Fun<dyn Fn(&Arr<f64>, &Arr<f64>, &Ref<hair::Root>, f64, &Arr<f64>)> = Styles::parted(0., 0.30);
                let up: Fun<dyn Fn(&Arr<f64>, &Arr<f64>, &Ref<hair::Root>, f64, &Arr<f64>)> = Styles::tied(0., 1.676, -0.088);
                flow = fall.clone();
                h.length.set(fun!(move |r: &Ref<hair::Root>| if r.in_.get() > 0.058 || r.angle.get() < 1. { 0.16 } else { 0.42 - 0.03 * r.b.get() }));
                h.comb.set({
                    flow = {
                        let up = up.clone();
                        let fall = fall.clone();
                        fun!(move |p: &Arr<f64>, m: &Arr<f64>, r: &Ref<hair::Root>, gone: f64, o: &Arr<f64>| {
                            if r.in_.get() > 0.058 || r.angle.get() < 1. { (up)(p, m, r, gone, o); } else { (fall)(p, m, r, gone, o); }
                        })
                    }; flow.clone()
                });
                h.count.set(2300);
                h.locks.set(80);
                h.width.set(0.0072);
                h.clump.set(0.34);
                h.wave.set(0.0030);
                h.waves.set(0.15);
                h.depth.set(0.010);
                h.cover();
                t.knot(0., 1.682, -0.092, 0.027, 1.);
                h.rope(&arr![Styles::c(0., 1.672, -0.104, 0.018), Styles::c(0., 1.610, -0.128, 0.034), Styles::c(0., 1.500, -0.160, 0.040), Styles::c(0.,
                    1.350, -0.170, 0.036), Styles::c(0., 1.200, -0.166, 0.)], 3.2, 0.0072, 0.1, 0.4, Styles::LOCKS, true);
                t.sides(1.360, 0.0100);
                s.group_2(0.0034, Sculpt::METAL);
                for i in -3_i32..=3 {
                    let a: f64 = i as f64 * 0.30;
                    s.cone(&s!("head"), a.sin() * 0.066, 1.722 - i.abs() as f64 * 0.003, -0.030 - a.cos() * 0.008, a.sin() * 0.086,
                        1.760 - i.abs() as f64 * 0.009, -0.034, 0.0040, 0.0022, Styles::GOLD, 0.003).zone(7).ball(&s!("head"), a.sin() * 0.086,
                        1.762 - i.abs() as f64 * 0.009, -0.034, 0.0052, 0.0052, 0.0052, if i % 2 == 0 { Styles::JADE } else { Styles::GOLD },
                        0.001).mat(if i % 2 == 0 { Sculpt::GLOSS } else { Sculpt::METAL }).zone(7);
                }
                for e in (-1..=1).step_by(2) {
                    Dress::flower(&s, e as f64 * 0.080, 1.690, 0.026, e as f64 * 0.85, 0.45, 0.4, 0.018, 0xfff0f0, Styles::GOLD);
                    for i in 0..5 {
                        s.ball(&s!("head"), e as f64 * (0.088 + i as f64 * 0.0012), 1.668 - i as f64 * 0.0125, 0.028, 0.0034, 0.0040, 0.0034,
                            if i % 2 == 0 { Styles::JADE } else { Styles::GOLD }, 0.001).mat(if i % 2 == 0 { Sculpt::GLOSS } else { Sculpt::METAL }).zone(7);
                    }
                }
            }
        }
        if n != 10 && n != 11 && n != 16 && n != 21 {
            t.plain();
            h.comb.set(flow.clone());
            h.width.set(0.0036);
            h.stray.set(0.025);
            h.edge(910, 0.024, 0.019);
        }
        s.about(0., 0., 0., 1., 0., 0., 0.);
        d.done(1.74)
    }
    /// Hair wound into a knot around the place where it is tied.
    pub fn knot(&self, x: f64, y: f64, z: f64, r: f64, flat: f64) {
        let w: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(26);
        for i in 0..26 {
            let t: f64 = i as f64 / 25.;
            let a: f64 = t * 6.283 * 2.6;
            let R: f64 = r * (0.66 - 0.46 * t);
            w.set(i, Styles::c(x + a.cos() * R, y - r * 0.30 * flat + r * 1.05 * flat * t, z + a.sin() * R, r * (0.50 - 0.14 * t)));
        }
        self.h.tuft.set(0.05);
        self.h.rope(&w, 3.6, 0.0050, 1.2, 0.1, Styles::CROWN, true);
        self.h.tuft.set(0.15);
    }
    pub fn stubble(&self, n: i32, len: f64, c: &Fun<dyn Fn(&Arr<f64>, &Arr<f64>, &Ref<hair::Root>, f64, &Arr<f64>)>) {
        // A single cap keeps the stubble fade at the hairline only. Two caps
        // faded into the skin along their internal seam on the shaved style.
        let k: Ref<Sculpt> = Sculpt::new(&Cast::st().HERO.rig());
        Dress::skull_4(&k, 1., 0., self.man.get());
        self.s.group_2(0.0046, Sculpt::STUBBLE).limit(&{
            let this = me(self);
            fun!(move |x: f64, y: f64, z: f64| 0.0004 - this.h.in_(x, y, z))
        }).over(&s!("head"), &k.current(), 0.0035, 0., 1.612, 0., 0.106, 0.124, 0.150, 0xffffff, 0.).tint(1).zone(7);
        self.h.comb.set(c.clone());
        let all: Fun<dyn Fn(&Ref<hair::Root>) -> f64> = self.h.where_.get();
        self.h.zone.set(fun!(move |r: &Ref<hair::Root>| (if r.in_.get() > 0.06 { Styles::CROWN } else { Styles::LOCKS }) as f64));
        self.h.edge(n, len, 9.);
        self.h.where_.set(all.clone());
    }
}

