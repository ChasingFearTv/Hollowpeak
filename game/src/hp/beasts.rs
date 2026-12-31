#[allow(unused_imports)]
use crate::prelude::*;

/// The bodies of the great monsters: ogre, troll, minotaur, gargoyle, wraith, mimic, giant spider, hive insects and
/// their queen, and the dragon. y points up, z forward. Tint slot 1 is the colour of skin or scales, slot 2 the belly.
pub struct Beasts;
/// What all of `Beasts` share.
#[derive(Default)]
pub struct BeastsStatics {
    pub OGRE: Fin<Ref<Biped>>,
    pub TROLL: Fin<Ref<Biped>>,
    pub BULL: Fin<Ref<Biped>>,
    pub STONER: Fin<Ref<Biped>>,
    pub SHADE: Fin<Ref<Biped>>,
    pub ROOTED: Fin<Ref<Biped>>,
    pub TOLLER: Fin<Ref<Biped>>,
    pub LICH: Fin<Ref<Biped>>,
    pub HAGGARD: Fin<Ref<Biped>>,
    pub SEXTON: Fin<Ref<Biped>>,
    pub GUTTER: Fin<Ref<Biped>>,
    pub WAX: Fin<Ref<Biped>>,
    pub SALT: Fin<Ref<Biped>>,
    pub DRAKE: Fin<Ref<Biped>>,
}
static BEASTS_STATICS: rt::shared::Statics<BeastsStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Beasts {
    pub const W: i32 = 0xffffff;
    pub const BONEC: i32 = 0xe8dcc0;
    pub const DARK: i32 = 0x1a1216;
    #[inline]
    pub fn st() -> &'static BeastsStatics { BEASTS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BeastsStatics) {
        Fin::init(&st.OGRE, Biped::new());
        Fin::init(&st.TROLL, Biped::new());
        Fin::init(&st.BULL, Biped::new());
        Fin::init(&st.STONER, Biped::new());
        Fin::init(&st.SHADE, Biped::new());
        Fin::init(&st.ROOTED, Biped::new());
        Fin::init(&st.TOLLER, Biped::new());
        Fin::init(&st.LICH, Biped::new());
        Fin::init(&st.HAGGARD, Biped::new());
        Fin::init(&st.SEXTON, Biped::new());
        Fin::init(&st.GUTTER, Biped::new());
        Fin::init(&st.WAX, Biped::new());
        Fin::init(&st.SALT, Biped::new());
        Fin::init(&st.DRAKE, Biped::new());
        {
            Beasts::st().OGRE.hand.set(2.9);
            Beasts::st().TROLL.hand.set(2.45);
            Beasts::st().BULL.hand.set(2.05);
            Beasts::st().STONER.hand.set(1.65);
            Beasts::st().SHADE.hand.set(1.);
        }
        {
            Beasts::set(&Beasts::st().OGRE, 0.74, 0.95, 0.40, 1.12, 0.04, 0.34, 0.20, 0.30);
            Beasts::set(&Beasts::st().TROLL, 0.86, 0.84, 0.33, 1.34, 0.08, 0.34, 0.16, 0.30);
            Beasts::set(&Beasts::st().BULL, 0.92, 0.80, 0.34, 1.00, 0.06, 0.36, 0.15, 0.16);
            Beasts::set(&Beasts::st().STONER, 0.74, 0.66, 0.24, 0.84, 0.06, 0.28, 0.13, 0.20);
            Beasts::set(&Beasts::st().SHADE, 0.86, 0.52, 0.19, 0.66, 0.09, 0.25, 0.09, 0.14);
            Beasts::st().SHADE.cape.set(true);
            Beasts::st().OGRE.flesh(0.43, 0.31, 0.42, 0.36, 0.30, 0.20, 0.15, 0.17, 0.13);
            Beasts::st().TROLL.flesh(0.34, 0.27, 0.24, 0.25, 0.21, 0.14, 0.11, 0.105, 0.082);
            Beasts::st().BULL.flesh(0.35, 0.24, 0.185, 0.235, 0.19, 0.155, 0.10, 0.125, 0.095);
        }
    }
    pub fn set(b: &Ref<Biped>, leg: f64, torso: f64, shoulder: f64, arm: f64, neck: f64, head: f64, hip: f64, foot: f64) {
        b.leg.set(leg);
        b.torso.set(torso);
        b.shoulder.set(shoulder);
        b.arm.set(arm);
        b.neck.set(neck);
        b.head.set(head);
        b.hip_w.set(hip);
        b.foot.set(foot);
        b.cape.set(b.tail.put(false));
    }
    /// Both legs down to the ankle: r0 at the hip, r1 at the knee, r2 above the foot.
    pub fn legs(s: &Ref<Sculpt>, b: &Ref<Biped>, r0: f64, r1: f64, r2: f64, col: i32, tint: i32, k: f64) {
        let x: f64 = b.hip_w.get();
        let kn: f64 = b.leg.get() * 0.535;
        s.cone(&s!("legL"), x, b.leg.get() - 0.02, 0., x + 0.01, kn, 0.012, r0, r1, col, k).tint(tint).mirror();
        s.cone(&s!("shinL"), x + 0.01, kn, 0.012, x + 0.015, 0.10, -0.02, r1, r2, col, k).tint(tint).mirror();
    }
    /// Both arms: r0 at the shoulder, r1 at the elbow, r2 at the wrist.
    pub fn arms(s: &Ref<Sculpt>, b: &Ref<Biped>, r0: f64, r1: f64, r2: f64, col: i32, tint: i32, k: f64) {
        let x: f64 = b.shoulder.get();
        let y: f64 = b.leg.get() + b.torso.get();
        let a: f64 = b.arm.get();
        s.cone(&s!("armL"), x, y, 0., x + a * 0.25, y - a * 0.433, 0., r0, r1, col, k).tint(tint).mirror();
        s.cone(&s!("foreL"), x + a * 0.25, y - a * 0.433, 0., x + a * 0.475, y - a * 0.823, 0., r1, r2, col, k).tint(tint).mirror();
    }
    // ------------------------------------------------------------ those who walk on two legs
    pub fn ogre() -> Ref<cast::Model> {
        let b: Ref<Biped> = Beasts::st().OGRE.clone();
        let r: Ref<Rig> = b.rig();
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.stump.set(0xb0484a);
        let h: f64 = b.leg.get();
        let sh: f64 = h + b.torso.get();
        let belly: i32 = 0xf4e2bc;
        let lea: i32 = 0x5e3f2c;
        s.group_2(0.0165, Sculpt::SKIN).blend(0.06);
        s.ball(&s!("chest"), 0., sh - 0.17, -0.03, 0.43, 0.33, 0.31, Beasts::W, 0.10).tint(1).ball(&s!("armL"), 0.43, sh - 0.01, 0., 0.19, 0.17, 0.19,
            Beasts::W, 0.08).tint(1).mirror();
        s.ball(&s!("spine"), 0., h + 0.36, 0.09, 0.43, 0.39, 0.38, belly, 0.14).tint(1).ball(&s!("spine"), 0., h + 0.30, 0.46, 0.035, 0.035, 0.02, 0xc8b48c,
            0.).tint(1).hole();
        s.ball(&s!("hips"), 0., h + 0.06, 0.02, 0.36, 0.22, 0.30, Beasts::W, 0.10).tint(1).cone(&s!("chest"), 0., sh - 0.02, -0.08, 0., sh + 0.12, 0.02, 0.25,
            0.18, Beasts::W, 0.08).tint(1);
        s.ball(&s!("chest"), 0.17, sh - 0.20, 0.22, 0.17, 0.13, 0.11, Beasts::W, 0.06).tint(1).mirror();
        Beasts::arms(&s, &b, 0.165, 0.125, 0.082, Beasts::W, 1, 0.06);
        s.group_2(0.0090, Sculpt::SKIN).blend(0.02);
        Fingers::sculpt(&s, &b, 1., Beasts::W, 0x8a7a58, 0.082);
        s.every(1, 0);
        Beasts::legs(&s, &b, 0.19, 0.135, 0.110, Beasts::W, 1, 0.06);
        s.ball(&s!("footL"), b.hip_w.get() + 0.02, 0.065, 0.085, 0.125, 0.065, 0.20, Beasts::W, 0.04).tint(1).mirror();
        s.group_2(0.0115, Sculpt::SKIN);
        s.ball(&s!("head"), 0., sh + 0.235, 0.08, 0.175, 0.175, 0.175, Beasts::W, 0.05).tint(1).ball(&s!("head"), 0., sh + 0.135, 0.165, 0.160, 0.095, 0.135,
            Beasts::W, 0.06).tint(1);
        s.box_(&s!("head"), 0., sh + 0.290, 0.205, 0.135, 0.026, 0.045, 0.022, Beasts::W, 0.03).tint(1).turn(0.15, 0., 0.).ball(&s!("head"), 0., sh + 0.215,
            0.268, 0.055, 0.048, 0.050, 0xe8b8a0, 0.03).tint(1);
        s.cone(&s!("head"), 0.15, sh + 0.22, 0.05, 0.29, sh + 0.27, 0., 0.050, 0.014, Beasts::W, 0.03).tint(1).mirror().ball(&s!("head"), 0., sh + 0.115,
            0.285, 0.085, 0.016, 0.020, 0x5a2a2a, 0.01);
        s.ball(&s!("head"), 0.10, sh + 0.36, 0.02, 0.022, 0.018, 0.022, 0xc8a878, 0.01).tint(1).ball(&s!("chest"), -0.26, sh - 0.06, 0.20, 0.03, 0.025, 0.02,
            0xc8a878, 0.01).tint(1);
        s.group_2(0.0085, Sculpt::BONE).cone(&s!("head"), 0.070, sh + 0.110, 0.270, 0.088, sh + 0.235, 0.302, 0.020, 0.004, Beasts::BONEC,
            0.004).mirror().cone(&s!("head"), 0.135, sh + 0.30, 0.10, 0.17, sh + 0.385, 0.115, 0.026, 0.005, Beasts::BONEC, 0.006).mirror();
        for i in -1..=1 {
            s.cone(&s!("footL"), b.hip_w.get() + 0.02 + i as f64 * 0.062, 0.055, 0.25, b.hip_w.get() + 0.02 + i as f64 * 0.066, 0.03, 0.305, 0.026, 0.012,
                0x4a3a2c, 0.006).mirror();
        }
        s.group_2(0.0070, Sculpt::GLOSS).ball(&s!("head"), 0.064, sh + 0.255, 0.232, 0.022, 0.019, 0.016, 0xffd040, 0.002).mirror().ball(&s!("head"), 0.062, sh
            + 0.254, 0.246, 0.008, 0.012, 0.005, Beasts::DARK, 0.001).mirror();
        s.group_2(0.0150, Sculpt::HAIR).ball(&s!("head"), 0., sh + 0.395, -0.02, 0.06, 0.05, 0.07, 0x3a2620, 0.02).cone(&s!("head"), 0., sh + 0.42, -0.04, 0.,
            sh + 0.55, -0.15, 0.045, 0.012, 0x3a2620, 0.02);
        s.group_2(0.0150, Sculpt::LEATHER).ring(&s!("hips"), 0., h + 0.16, 0.03, 0.375, 0.042, 0.92, lea, 0.006).ring(&s!("chest"), 0., sh - 0.20, -0.01, 0.42,
            0.030, 0.80, lea, 0.006).turn(0., 0., -0.72);
        s.group_2(0.0170, Sculpt::FUR).cone(&s!("hips"), 0., h + 0.14, 0.24, 0., h - 0.22, 0.27, 0.20, 0.15, 0x7a5a3a, 0.04).cone(&s!("hips"), 0., h + 0.14,
            -0.20, 0., h - 0.20, -0.24, 0.22, 0.17, 0x7a5a3a, 0.04).cone(&s!("hips"), 0.28, h + 0.12, 0.02, 0.31, h - 0.10, 0.02, 0.13, 0.10, 0x7a5a3a,
            0.04).mirror().ball(&s!("armL"), 0.47, sh + 0.07, -0.02, 0.21, 0.10, 0.21, 0x6a4c34, 0.03).turn(0., 0., -0.45).mirror();
        s.group_2(0.0110, Sculpt::BONE).ball(&s!("hips"), 0., h + 0.15, 0.425, 0.062, 0.070, 0.048, Beasts::BONEC, 0.01).ball(&s!("hips"), 0.024, h + 0.16,
            0.468, 0.016, 0.018, 0.014, Beasts::BONEC, 0.).hole().ball(&s!("hips"), -0.024, h + 0.16, 0.468, 0.016, 0.018, 0.014, Beasts::BONEC, 0.).hole();
        for i in -3_i32..=3 {
            s.cone(&s!("chest"), i as f64 * 0.062, sh - 0.015 - i.abs() as f64 * -0.012, 0.235 - i.abs() as f64 * 0.012, i as f64 * 0.066, sh - 0.115
                + i.abs() as f64 * 0.014, 0.285 - i.abs() as f64 * 0.012, 0.018, 0.005, Beasts::BONEC, 0.003);
        }
        Cast::model(&r, &s, 2.1)
    }
    pub fn troll() -> Ref<cast::Model> {
        let b: Ref<Biped> = Beasts::st().TROLL.clone();
        let r: Ref<Rig> = b.rig();
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.stump.set(0x4a7a5a);
        let h: f64 = b.leg.get();
        let sh: f64 = h + b.torso.get();
        let moss: i32 = 0x6a8a3a;
        let belly: i32 = 0xd8e8d0;
        s.group_2(0.0155, Sculpt::SKIN).blend(0.06);
        s.ball(&s!("chest"), 0., sh - 0.15, -0.05, 0.34, 0.29, 0.27, Beasts::W, 0.10).tint(1).ball(&s!("chest"), 0., sh - 0.02, -0.16, 0.26, 0.20, 0.18,
            Beasts::W, 0.08).tint(1).ball(&s!("spine"), 0., h + 0.30, 0.03, 0.25, 0.28, 0.23, belly, 0.12).tint(1).ball(&s!("hips"), 0., h + 0.05, 0., 0.25,
            0.18, 0.21, Beasts::W, 0.10).tint(1);
        s.cone(&s!("chest"), 0., sh - 0.02, -0.08, 0., sh + 0.13, 0.10, 0.16, 0.115, Beasts::W, 0.07).tint(1).ball(&s!("armL"), 0.34, sh, 0., 0.13, 0.12, 0.13,
            Beasts::W, 0.06).tint(1).mirror();
        Beasts::arms(&s, &b, 0.105, 0.082, 0.069, Beasts::W, 1, 0.05);
        s.group_2(0.0080, Sculpt::SKIN).blend(0.02);
        Fingers::sculpt(&s, &b, 1., Beasts::W, 0x3e4a44, 0.069);
        s.every(1, 0);
        Beasts::legs(&s, &b, 0.13, 0.090, 0.070, Beasts::W, 1, 0.05);
        s.ball(&s!("footL"), b.hip_w.get() + 0.02, 0.055, 0.10, 0.095, 0.055, 0.21, Beasts::W, 0.04).tint(1).mirror();
        s.group_2(0.0105, Sculpt::SKIN).blend(0.03);
        s.ball(&s!("head"), 0., sh + 0.24, 0.08, 0.130, 0.155, 0.145, Beasts::W, 0.05).tint(1).ball(&s!("head"), 0., sh + 0.125, 0.155, 0.115, 0.075, 0.110,
            Beasts::W, 0.05).tint(1).box_(&s!("head"), 0., sh + 0.285, 0.180, 0.110, 0.022, 0.040, 0.018, Beasts::W, 0.03).tint(1).turn(0.2, 0., 0.);
        s.cone(&s!("head"), 0., sh + 0.25, 0.19, 0., sh + 0.16, 0.345, 0.038, 0.056, Beasts::W, 0.03).tint(1).cone(&s!("head"), 0., sh + 0.16, 0.345, 0., sh
            + 0.115, 0.355, 0.054, 0.032, Beasts::W, 0.02).tint(1);
        s.cone(&s!("head"), 0.12, sh + 0.22, 0.05, 0.33, sh + 0.30, -0.05, 0.042, 0.010, Beasts::W, 0.03).tint(1).mirror().ball(&s!("head"), 0., sh + 0.095,
            0.262, 0.075, 0.013, 0.016, 0x2a3a34, 0.01);
        s.group_2(0.0075, Sculpt::BONE).cone(&s!("head"), 0.055, sh + 0.085, 0.240, 0.062, sh + 0.165, 0.262, 0.014, 0.004, 0xd8d0a0, 0.004).mirror();
        for f in -1..=1 {
            s.cone(&s!("footL"), b.hip_w.get() + 0.02 + f as f64 * 0.05, 0.045, 0.28, b.hip_w.get() + 0.02 + f as f64 * 0.055, 0.02, 0.335, 0.020, 0.006,
                0x3a4438, 0.006).mirror();
        }
        s.group_2(0.0065, Sculpt::GLOW).ball(&s!("head"), 0.056, sh + 0.250, 0.200, 0.017, 0.015, 0.013, 0xffb03a, 0.002).glow(0.9).mirror();
        s.group_2(0.0140, Sculpt::HAIR).ball(&s!("chest"), 0., sh + 0.02, -0.26, 0.25, 0.20, 0.12, moss, 0.05).ball(&s!("head"), 0., sh + 0.345, -0.01, 0.125,
            0.075, 0.135, moss, 0.03).cone(&s!("head"), 0., sh + 0.33, -0.10, 0., sh + 0.10, -0.20, 0.10, 0.05, moss, 0.04).ball(&s!("armL"), 0.37, sh + 0.07,
            -0.03, 0.13, 0.06, 0.13, moss, 0.03).turn(0., 0., -0.4).mirror();
        s.group_2(0.0140, Sculpt::STONE).ball(&s!("chest"), 0.17, sh + 0.10, -0.27, 0.085, 0.075, 0.070, 0x7c7f7c, 0.02).ball(&s!("chest"), -0.12, sh - 0.10,
            -0.33, 0.095, 0.085, 0.065, 0x72766f, 0.02).ball(&s!("armL"), 0.43, sh + 0.05, 0.05, 0.055, 0.045, 0.055, 0x7c7f7c, 0.02).mirror();
        s.group_2(0.0085, Sculpt::SKIN).ball(&s!("chest"), -0.05, sh + 0.20, -0.24, 0.012, 0.05, 0.012, 0xf0e4cc, 0.01).ball(&s!("chest"), -0.05, sh + 0.255,
            -0.24, 0.045, 0.022, 0.045, 0xd0503c, 0.01).ball(&s!("chest"), 0.03, sh + 0.16, -0.30, 0.010, 0.04, 0.010, 0xf0e4cc, 0.01).ball(&s!("chest"), 0.03,
            sh + 0.205, -0.30, 0.034, 0.018, 0.034, 0xd0503c, 0.01);
        s.group_2(0.0140, Sculpt::CLOTH).ring(&s!("hips"), 0., h + 0.10, 0.01, 0.225, 0.026, 0.88, 0x5a4a34, 0.006).mat(Sculpt::LEATHER).cone(&s!("hips"), 0.,
            h + 0.08, 0.15, 0., h - 0.26, 0.18, 0.11, 0.08, 0x4e4636, 0.03).cone(&s!("hips"), 0., h + 0.08, -0.14, 0., h - 0.24, -0.17, 0.12, 0.09, 0x4e4636,
            0.03);
        Cast::model(&r, &s, 2.05)
    }
    pub fn bull() -> Ref<cast::Model> {
        let b: Ref<Biped> = Beasts::st().BULL.clone();
        let r: Ref<Rig> = b.rig();
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let h: f64 = b.leg.get();
        let sh: f64 = h + b.torso.get();
        s.group_2(0.0150, Sculpt::FUR).blend(0.05);
        s.ball(&s!("chest"), 0., sh - 0.15, -0.01, 0.35, 0.27, 0.24, Beasts::W, 0.09).tint(1).ball(&s!("chest"), 0.15, sh - 0.14, 0.14, 0.16, 0.12, 0.10,
            Beasts::W, 0.06).tint(1).mirror().ball(&s!("spine"), 0., h + 0.28, 0., 0.235, 0.25, 0.185, Beasts::W, 0.10).tint(1).ball(&s!("hips"), 0., h + 0.05,
            0., 0.235, 0.17, 0.19, Beasts::W, 0.08).tint(1);
        s.ball(&s!("armL"), 0.35, sh, 0., 0.15, 0.14, 0.15, Beasts::W, 0.06).tint(1).mirror();
        Beasts::arms(&s, &b, 0.125, 0.095, 0.057, Beasts::W, 1, 0.05);
        s.group_2(0.0068, Sculpt::SKIN).blend(0.02);
        Fingers::sculpt(&s, &b, 1., Beasts::W, 0x3a2c24, 0.057);
        s.every(1, 0);
        s.cone(&s!("legL"), b.hip_w.get(), h - 0.02, 0., b.hip_w.get() + 0.02, h * 0.55, 0.05, 0.155, 0.110, Beasts::W,
            0.06).tint(1).mirror().cone(&s!("shinL"), b.hip_w.get() + 0.02, h * 0.55, 0.05, b.hip_w.get() + 0.015, h * 0.26, -0.06, 0.100, 0.058, Beasts::W,
            0.05).tint(1).mirror().cone(&s!("shinL"), b.hip_w.get() + 0.015, h * 0.26, -0.06, b.hip_w.get() + 0.015, 0.12, -0.01, 0.058, 0.062, Beasts::W,
            0.03).tint(1).mirror();
        s.group_2(0.0140, Sculpt::HAIR).ball(&s!("chest"), 0., sh + 0.05, -0.10, 0.22, 0.17, 0.17, Beasts::W, 0.06).tint(2).ball(&s!("head"), 0., sh + 0.30,
            0., 0.11, 0.10, 0.12, Beasts::W, 0.04).tint(2).cone(&s!("chest"), 0., sh - 0.02, 0.14, 0., sh - 0.24, 0.20, 0.10, 0.03, Beasts::W,
            0.04).tint(2).cone(&s!("shinL"), b.hip_w.get() + 0.015, 0.20, -0.03, b.hip_w.get() + 0.015, 0.09, 0., 0.075, 0.095, Beasts::W,
            0.03).tint(2).mirror();
        s.group_2(0.0105, Sculpt::FUR).blend(0.03);
        s.ball(&s!("head"), 0., sh + 0.20, 0.08, 0.135, 0.135, 0.150, Beasts::W, 0.05).tint(1).cone(&s!("head"), 0., sh + 0.175, 0.14, 0., sh + 0.105, 0.300,
            0.105, 0.080, Beasts::W, 0.04).tint(1).cone(&s!("head"), 0.13, sh + 0.235, 0.02, 0.29, sh + 0.20, -0.03, 0.042, 0.018, Beasts::W,
            0.02).tint(1).mirror();
        s.group_2(0.0085, Sculpt::SKIN).ball(&s!("head"), 0., sh + 0.100, 0.345, 0.078, 0.058, 0.045, 0xc88a7c, 0.02).ball(&s!("head"), 0.034, sh + 0.108,
            0.386, 0.015, 0.015, 0.012, 0xc88a7c, 0.).hole().ball(&s!("head"), -0.034, sh + 0.108, 0.386, 0.015, 0.015, 0.012, 0xc88a7c, 0.).hole();
        s.group_2(0.0095, Sculpt::BONE).cone(&s!("head"), 0.105, sh + 0.285, 0.02, 0.270, sh + 0.335, 0.03, 0.046, 0.038, 0xdccba4,
            0.01).mirror().cone(&s!("head"), 0.270, sh + 0.335, 0.03, 0.375, sh + 0.455, 0.09, 0.038, 0.022, 0xd0bc92, 0.01).mirror().cone(&s!("head"), 0.375,
            sh + 0.455, 0.09, 0.365, sh + 0.580, 0.155, 0.022, 0.005, 0x4a3a2c, 0.01).mirror();
        s.cone(&s!("footL"), b.hip_w.get() + 0.015, 0.13, 0., b.hip_w.get() + 0.02, 0.02, 0.035, 0.072, 0.092, 0x2c2220, 0.006).mirror();
        s.group_2(0.0060, Sculpt::GLOSS).ball(&s!("head"), 0.092, sh + 0.225, 0.190, 0.017, 0.018, 0.015, 0xff5a30, 0.001).mirror();
        s.group_2(0.0060, Sculpt::METAL).ring(&s!("head"), 0., sh + 0.070, 0.385, 0.034, 0.007, 1., 0xe0b04a, 0.001).turn(1.35, 0., 0.);
        s.group_2(0.0120, Sculpt::LEATHER).ring(&s!("hips"), 0., h + 0.12, 0., 0.235, 0.034, 0.84, 0x5a3826, 0.005).ball(&s!("hips"), 0., h + 0.12, 0.205,
            0.055, 0.050, 0.020, 0xd8a848, 0.004).mat(Sculpt::METAL).ring(&s!("foreL"), 0.34 + b.arm.get() * 0.44, sh - b.arm.get() * 0.75, 0., 0.082, 0.034,
            1., 0x5a3826, 0.005).turn(0., 0., PI / 6.).mirror();
        s.group_2(0.0125, Sculpt::CLOTH).cone(&s!("hips"), 0., h + 0.10, 0.13, 0., h - 0.30, 0.17, 0.10, 0.09, 0x8a2c26, 0.03).cone(&s!("hips"), 0., h + 0.10,
            -0.12, 0., h - 0.30, -0.16, 0.12, 0.10, 0x8a2c26, 0.03).cone(&s!("hips"), 0.17, h + 0.10, 0., 0.19, h - 0.08, 0., 0.10, 0.08, 0x5a3826,
            0.03).mat(Sculpt::LEATHER).mirror();
        s.group_2(0.0120, Sculpt::METAL).ball(&s!("armR"), -0.40, sh + 0.06, 0., 0.155, 0.10, 0.155, 0x8c8478, 0.02).turn(0., 0., 0.45).cone(&s!("armR"),
            -0.42, sh + 0.14, 0., -0.46, sh + 0.26, 0., 0.030, 0.004, 0xb8b0a0, 0.006);
        Cast::model(&r, &s, 2.05)
    }
    pub fn gargoyle() -> Ref<cast::Model> {
        if !Models::size(&s!("gargoyle")).is_null() {
            // the one from art/models crouches on all fours, the way it sits on roofs
            let q: Ref<Quad> = Quad::new();
            q.tail.set(0.2);
            q.hoof.set(0.07);
            let r: Ref<Rig> = q.set_rig(&s!("gargoyle"));
            let w: Ref<Wings> = Wings::new(0.17, 1.08, -0.22, 2.2);
            w.bones(&r, &s!("chest"));
            r.place(&Models::joints(&s!("gargoyle")));
            w.perch.set(arr![arr![-0.4591, -0.5487, 0.3703, 0.5924], arr![-0.114, 0.7652, 0.1086, 0.6242], arr![0.0076, 0.4415, 0.0091, 0.8972]]);
            let m: Ref<cast::Model> = Cast::model(&r, &Sculpt::new(&r), 1.75);
            m.quad.set(q.clone());
            m.wings.set(w.clone());
            return m;
        }
        let b: Ref<Biped> = Beasts::st().STONER.clone();
        let r: Ref<Rig> = b.rig();
        let h: f64 = b.leg.get();
        let sh: f64 = h + b.torso.get();
        let w: Ref<Wings> = Wings::new(0.10, sh - 0.06, -0.13, 1.35);
        w.bones(&r, &s!("chest"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.stump.set(0x9a968e);
        s.group_2(0.0130, Sculpt::STONE).blend(0.04);
        s.ball(&s!("chest"), 0., sh - 0.12, 0., 0.235, 0.20, 0.17, Beasts::W, 0.06).tint(1).ball(&s!("spine"), 0., h + 0.22, 0., 0.165, 0.19, 0.135, Beasts::W,
            0.08).tint(1).ball(&s!("hips"), 0., h + 0.04, 0., 0.170, 0.13, 0.145, Beasts::W, 0.06).tint(1).ball(&s!("armL"), 0.24, sh, 0., 0.10, 0.095, 0.10,
            Beasts::W, 0.04).tint(1).mirror();
        Beasts::arms(&s, &b, 0.080, 0.062, 0.046, Beasts::W, 1, 0.03);
        s.group_2(0.0056, Sculpt::SKIN).blend(0.02);
        Fingers::sculpt(&s, &b, 1., Beasts::W, 0x5a5c64, 0.046);
        s.every(1, 0);
        s.cone(&s!("legL"), b.hip_w.get(), h - 0.02, 0., b.hip_w.get() + 0.02, h * 0.55, 0.06, 0.100, 0.072, Beasts::W,
            0.04).tint(1).mirror().cone(&s!("shinL"), b.hip_w.get() + 0.02, h * 0.55, 0.06, b.hip_w.get() + 0.015, 0.22, -0.07, 0.068, 0.046, Beasts::W,
            0.03).tint(1).mirror().cone(&s!("shinL"), b.hip_w.get() + 0.015, 0.22, -0.07, b.hip_w.get() + 0.015, 0.07, 0., 0.046, 0.050, Beasts::W,
            0.03).tint(1).mirror().ball(&s!("footL"), b.hip_w.get() + 0.015, 0.045, 0.06, 0.062, 0.042, 0.105, Beasts::W, 0.03).tint(1).mirror();
        s.group_2(0.0095, Sculpt::STONE).blend(0.03).cone(&s!("chest"), 0., sh, -0.02, 0., sh + 0.09, 0.04, 0.085, 0.075, Beasts::W,
            0.04).tint(1).ball(&s!("head"), 0., sh + 0.17, 0.05, 0.105, 0.105, 0.115, Beasts::W, 0.03).tint(1).cone(&s!("head"), 0., sh + 0.135, 0.11, 0., sh
            + 0.10, 0.205, 0.075, 0.055, Beasts::W, 0.03).tint(1).box_(&s!("head"), 0., sh + 0.205, 0.135, 0.085, 0.016, 0.030, 0.012, Beasts::W,
            0.015).tint(1).turn(0.3, 0., 0.).cone(&s!("head"), 0.09, sh + 0.18, 0.02, 0.215, sh + 0.24, -0.05, 0.032, 0.006, Beasts::W, 0.02).tint(1).mirror();
        s.cone(&s!("head"), 0.055, sh + 0.245, 0.02, 0.095, sh + 0.36, -0.04, 0.030, 0.018, 0x5c5e66, 0.01).mirror().cone(&s!("head"), 0.095, sh + 0.36, -0.04,
            0.075, sh + 0.46, -0.10, 0.018, 0.004, 0x5c5e66, 0.01).mirror().cone(&s!("head"), 0.036, sh + 0.080, 0.200, 0.040, sh + 0.135, 0.218, 0.010, 0.003,
            0xd0ccc0, 0.003).mirror();
        for i in -1..=1 {
            s.cone(&s!("footL"), b.hip_w.get() + 0.015 + i as f64 * 0.034, 0.035, 0.15, b.hip_w.get() + 0.015 + i as f64 * 0.038, 0.012, 0.20, 0.016, 0.004,
                0x4a4c54, 0.004).mirror();
        }
        for i in 0..4 {
            s.cone(&(if i < 2 { s!("chest") } else { s!("spine") }), 0., sh + 0.02 - i as f64 * 0.13, -0.145, 0., sh + 0.05 - i as f64 * 0.13, -0.215, 0.030,
                0.005, 0x5c5e66, 0.01);
        }
        s.cone(&s!("hips"), 0., h + 0.02, -0.12, 0., h - 0.16, -0.34, 0.050, 0.034, Beasts::W, 0.03).tint(1).cone(&s!("hips"), 0., h - 0.16, -0.34, 0.04,
            h - 0.14, -0.58, 0.034, 0.016, Beasts::W, 0.02).tint(1).cone(&s!("hips"), 0.04, h - 0.14, -0.58, 0.05, h - 0.06, -0.70, 0.040, 0.004, 0x5c5e66,
            0.01);
        s.group_2(0.0060, Sculpt::GLOW).ball(&s!("head"), 0.042, sh + 0.180, 0.152, 0.016, 0.013, 0.012, 0xffb040, 0.001).glow(1.).mirror();
        w.sculpt(&s, 0.0125, 0.038, 0.0105, 0x8a8c94, 0x767a86, Sculpt::STONE);
        let m: Ref<cast::Model> = Cast::model(&r, &s, 1.72);
        w.hang.set(1.);
        m.wings.set(w.clone());
        m
    }
    pub fn wraith() -> Ref<cast::Model> {
        let b: Ref<Biped> = Beasts::st().SHADE.clone();
        let r: Ref<Rig> = b.rig();
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.stump.set(0x203040);
        let h: f64 = b.leg.get();
        let sh: f64 = h + b.torso.get();
        let nk: f64 = sh + b.neck.get();
        s.group_2(0.0105, Sculpt::CLOTH).blend(0.06);
        s.ball(&s!("chest"), 0., sh - 0.10, 0., 0.195, 0.17, 0.135, Beasts::W, 0.06).tint(1).ball(&s!("spine"), 0., h + 0.20, 0., 0.165, 0.20, 0.125,
            Beasts::W, 0.08).tint(1).cone(&s!("hips"), 0., h + 0.06, 0., 0., h * 0.42, -0.01, 0.165, 0.215, Beasts::W, 0.06).tint(1).cone(&s!("hips"), 0.,
            h * 0.42, -0.01, 0., 0.12, -0.05, 0.215, 0.245, Beasts::W, 0.06).tint(1).box_(&s!("hips"), 0., -0.02, 0., 0.5, 0.11, 0.5, 0.002, Beasts::W,
            0.).hole();
        for i in 0..9 {
            let a: f64 = i as f64 * 0.698;
            let x: f64 = a.sin() * 0.215;
            let z: f64 = a.cos() * 0.19 - 0.04;
            s.cone(&s!("hips"), x * 0.96, 0.22, z * 0.96, x * 1.18, 0.015 + (i % 3) as f64 * 0.035, z * 1.18, 0.060, 0.008, Beasts::W, 0.04).tint(1);
        }
        s.cone(&s!("armL"), b.shoulder.get(), sh, 0., b.shoulder.get() + b.arm.get() * 0.25, sh - b.arm.get() * 0.433, 0., 0.085, 0.078, Beasts::W,
            0.05).tint(1).mirror().cone(&s!("foreL"), b.shoulder.get() + b.arm.get() * 0.25, sh - b.arm.get() * 0.433, 0., b.shoulder.get()
            + b.arm.get() * 0.46, sh - b.arm.get() * 0.80, 0., 0.074, 0.125, Beasts::W, 0.04).tint(1).mirror().ball(&s!("foreL"), b.shoulder.get()
            + b.arm.get() * 0.49, sh - b.arm.get() * 0.86, 0., 0.100, 0.055, 0.100, Beasts::W, 0.).hole().ball(&s!("foreR"),
            -b.shoulder.get() - b.arm.get() * 0.49, sh - b.arm.get() * 0.86, 0., 0.100, 0.055, 0.100, Beasts::W, 0.).hole();
        s.ball(&s!("head"), 0., nk + 0.14, -0.02, 0.148, 0.165, 0.160, Beasts::W, 0.04).tint(1).cone(&s!("head"), 0., nk + 0.25, -0.08, 0., nk + 0.30, -0.24,
            0.080, 0.012, Beasts::W, 0.06).tint(1).cone(&s!("chest"), 0., sh - 0.02, -0.02, 0., nk + 0.04, -0.01, 0.165, 0.125, Beasts::W,
            0.06).tint(1).ball(&s!("head"), 0., nk + 0.115, 0.125, 0.098, 0.130, 0.120, Beasts::W, 0.).hole();
        s.group_2(0.0095, Sculpt::GLOSS).ball(&s!("head"), 0., nk + 0.12, 0.035, 0.088, 0.108, 0.070, 0x06070c, 0.01);
        s.group_2(0.0060, Sculpt::GLOW).ball(&s!("head"), 0.036, nk + 0.135, 0.100, 0.017, 0.012, 0.010, 0x9adcff, 0.001).glow(1.).turn(0., 0.,
            0.25).mirror().ball(&s!("chest"), 0., sh - 0.06, 0.130, 0.028, 0.034, 0.014, 0x9adcff, 0.001).glow(0.7);
        s.group_2(0.0038, Sculpt::BONE).blend(0.010);
        Fingers::sculpt(&s, &b, 0.86, 0x9a98a4, -1, 0.019);
        s.group_2(0.0100, Sculpt::METAL).ring(&s!("hips"), 0., h + 0.10, 0., 0.168, 0.013, 0.80, 0x6c7484, 0.003).cone(&s!("hips"), 0.06, h + 0.09, 0.13, 0.09,
            h - 0.20, 0.17, 0.013, 0.011, 0x6c7484, 0.003).ring(&s!("chest"), 0., sh + 0.015, -0.01, 0.145, 0.014, 0.82, 0x6c7484, 0.003);
        s.group_2(0.0095, Sculpt::CLOTH).blend(0.05).sheet(&s!("capeA"), 0., sh + 0.02, -0.09, 0., sh - 0.22, -0.165, 0.15, 0.19, 0.012, 0.006, Beasts::W,
            0.02).tint(2).sheet(&s!("capeB"), 0., sh - 0.22, -0.165, 0., sh - 0.46, -0.19, 0.19, 0.21, 0.012, 0.010, Beasts::W,
            0.02).tint(2).sheet(&s!("capeC"), -0.09, sh - 0.46, -0.19, -0.12, sh - 0.72, -0.21, 0.09, 0.02, 0.011, 0.008, Beasts::W,
            0.02).tint(2).sheet(&s!("capeC"), 0.09, sh - 0.46, -0.19, 0.13, sh - 0.66, -0.21, 0.09, 0.02, 0.011, 0.008, Beasts::W, 0.02).tint(2);
        Cast::model(&r, &s, 1.75)
    }
    // ------------------------------------------------------------ the hungry chest
    pub fn mimic() -> Ref<cast::Model> {
        let r: Ref<Rig> = Rig::new();
        r.bone(&s!("hips"), &Str::NULL, &arr![0., 0.36, 0., 0., 0.55, 0., 0.34]).trunk(&arr![s!("hips")]).bone(&s!("lid"), &s!("hips"), &arr![0., 0.70, -0.38,
            0., 0.86, 0.36, 0.26]).cut(0.20);
        r.bone(&s!("tongueA"), &s!("hips"), &arr![0., 0.58, 0.06, 0., 0.64, 0.42, 0.06]).bone(&s!("tongueB"), &s!("tongueA"), &arr![0., 0.64, 0.42, 0., 0.50,
            0.72, 0.05]).bone(&s!("tongueC"), &s!("tongueB"), &arr![0., 0.50, 0.72, 0., 0.40, 1., 0.04]);
        for i in 0..2 {
            {
                let mut k: i32 = 1;
                while k >= -1 {
                    r.bone(&cat!(if i == 0 { s!("fore") } else { s!("hind") }, if k > 0 { s!("L") } else { s!("R") }), &s!("hips"), &arr![k as f64 * 0.30,
                        0.26, if i == 0 { 0.26 } else { -0.26 }, k as f64 * 0.36, 0.02, if i == 0 { 0.34 } else { -0.32 }, 0.06]).cut(0.06);
                    k -= 2;
                }
            }
        }
        r.place(&Models::joints(&s!("mimic")));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.stump.set(0x8a3a4a);
        let wood: i32 = 0x9a6a3c;
        let iron: i32 = 0x7c7468;
        let flesh: i32 = 0xc8485c;
        s.group_2(0.0125, Sculpt::WOOD).box_(&s!("hips"), 0., 0.46, 0., 0.44, 0.235, 0.40, 0.03, wood, 0.01).box_(&s!("hips"), 0., 0.62, 0.02, 0.36, 0.20,
            0.32, 0.05, 0x3a1420, 0.).hole().box_(&s!("lid"), 0., 0.83, 0., 0.45, 0.125, 0.41, 0.085, wood, 0.01).box_(&s!("lid"), 0., 0.72, 0.02, 0.37, 0.070,
            0.33, 0.05, 0x3a1420, 0.).hole();
        s.group_2(0.0110, Sculpt::METAL);
        for k in -1..=1 {
            s.box_(&s!("hips"), k as f64 * 0.30, 0.455, 0., 0.035, 0.245, 0.415, 0.012, iron, 0.004).box_(&s!("hips"), k as f64 * 0.30, 0.62, 0.02, 0.06, 0.20,
                0.32, 0.01, iron, 0.).hole().box_(&s!("lid"), k as f64 * 0.30, 0.835, 0., 0.035, 0.135, 0.425, 0.090, iron, 0.004).box_(&s!("lid"),
                k as f64 * 0.30, 0.72, 0.02, 0.06, 0.075, 0.33, 0.01, iron, 0.).hole();
        }
        s.box_(&s!("hips"), 0., 0.60, 0.41, 0.075, 0.065, 0.028, 0.015, 0xd8a848, 0.004).ball(&s!("hips"), 0., 0.60, 0.44, 0.018, 0.026, 0.02, Beasts::DARK,
            0.).hole();
        s.group_2(0.0100, Sculpt::SKIN).box_(&s!("hips"), 0., 0.33, 0.02, 0.37, 0.05, 0.33, 0.03, flesh, 0.02).cone(&s!("tongueA"), 0., 0.50, 0.06, 0., 0.66,
            0.42, 0.095, 0.085, 0xe0647a, 0.03).cone(&s!("tongueB"), 0., 0.66, 0.42, 0., 0.50, 0.72, 0.085, 0.065, 0xe0647a, 0.03).cone(&s!("tongueC"), 0.,
            0.50, 0.72, 0., 0.42, 1., 0.065, 0.030, 0xe0647a, 0.03);
        s.group_2(0.0085, Sculpt::BONE);
        for i in -3..=3 {
            let x: f64 = i as f64 * 0.115;
            let l: f64 = if i % 2 == 0 { 0.135 } else { 0.095 };
            s.cone(&s!("hips"), x, 0.68, 0.375, x, 0.68 + l, 0.385, 0.032, 0.004, 0xf4ead0, 0.004).cone(&s!("lid"), x + 0.055, 0.735, 0.385, x + 0.055,
                0.735 - l, 0.395, 0.032, 0.004, 0xf4ead0, 0.004);
        }
        for i in -2..=2 {
            for k in 0..2 {
                s.cone(&s!("hips"), 0.41, 0.68, i as f64 * 0.13, 0.41, 0.68_f64 + 0.10, i as f64 * 0.13, 0.028, 0.004, 0xf4ead0, 0.004).mirror();
            }
        }
        s.group_2(0.0085, Sculpt::GLOW).ball(&s!("lid"), 0.20, 0.80, 0.405, 0.055, 0.042, 0.022, 0xffd23a, 0.004).glow(0.8).mirror().ball(&s!("lid"), 0.20,
            0.80, 0.424, 0.012, 0.034, 0.010, Beasts::DARK, 0.002).mat(Sculpt::GLOSS).glow(0.).mirror();
        for i in 0..2 {
            let n: Str = if i == 0 { s!("foreL") } else { s!("hindL") };
            let z: f64 = if i == 0 { 0.26 } else { -0.26 };
            let e: f64 = if i == 0 { 0.34 } else { -0.32 };
            s.group_2(0.0095, Sculpt::SKIN).cone(&n, 0.30, 0.30, z, 0.38, 0.15, (z + e) / 2., 0.080, 0.055, 0x8a4a5a, 0.03).mirror().cone(&n, 0.38, 0.15, (z
                + e) / 2., 0.36, 0.04, e, 0.055, 0.050, 0x8a4a5a, 0.03).mirror();
            s.group_2(0.0075, Sculpt::BONE);
            for c in -1..=1 {
                s.cone(&n, 0.36 + c as f64 * 0.032, 0.035, e + 0.02, 0.36 + c as f64 * 0.044, 0.012, e + 0.085, 0.018, 0.004, 0xe8dcc0, 0.004).mirror();
            }
        }
        Cast::model(&r, &s, 1.)
    }
    // ------------------------------------------------------------ many legs
    /// Three or four pairs of thin legs with a thicker thigh, and feet like thorns.
    pub fn manylegs(s: &Ref<Sculpt>, c: &Ref<Crawler>, r0: f64, r1: f64, r2: f64, mat: i32, tint: i32, tip: i32) {
        {
            let mut i: i32 = 0;
            while i < c.pairs.get() {
                let h: Arr<f64> = c.hip(i);
                let k: Arr<f64> = c.knee_at(i);
                let f: Arr<f64> = c.foot(i);
                s.cone(&cat!("leg", i, "L"), h[0], h[1], h[2], k[0], k[1], k[2], r0, r1, Beasts::W, r1).mat(mat).tint(tint).mirror();
                s.ball(&cat!("low", i, "L"), k[0], k[1], k[2], r1 * 1.25, r1 * 1.15, r1 * 1.25, Beasts::W, r1).mat(mat).tint(tint).mirror();
                let mx: f64 = k[0] + (f[0] - k[0]) * 0.72;
                let my: f64 = k[1] + (f[1] - k[1]) * 0.72;
                let mz: f64 = k[2] + (f[2] - k[2]) * 0.72;
                s.cone(&cat!("low", i, "L"), k[0], k[1], k[2], mx, my, mz, r1, r2, Beasts::W, r1).mat(mat).tint(tint).mirror().cone(&cat!("low", i, "L"), mx,
                    my, mz, f[0], 0.005, f[2], r2, 0.004, tip, 0.004).mat(Sculpt::BONE).mirror();
                i += 1;
            }
        }
    }
    pub fn weaver() -> Ref<cast::Model> {
        let c: Ref<Crawler> = Crawler::new();
        c.pairs.set(4);
        c.high.set(0.46);
        c.len.set(0.46);
        c.width.set(0.15);
        c.reach.set(0.98);
        c.knee.set(0.40);
        c.fan.set(0.74);
        c.head.set(0.24);
        c.belly.set(0.66);
        c.belly_up.set(0.16);
        c.neck.set(-0.02);
        let r: Ref<Rig> = c.set_rig(&s!("weaver"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.stump.set(0x9aa83a);
        let b: f64 = c.high.get();
        let f: f64 = c.len.get() / 2.;
        s.group_2(0.0130, Sculpt::FUR).blend(0.04).ball(&s!("hips"), 0., b, 0., 0.20, 0.15, 0.26, Beasts::W, 0.05).tint(1).ball(&s!("belly"), 0., b + 0.14,
            -f - 0.36, 0.31, 0.28, 0.40, Beasts::W, 0.06).tint(1).cone(&s!("hips"), 0., b + 0.02, -f + 0.04, 0., b + 0.06, -f - 0.06, 0.09, 0.10, Beasts::W,
            0.04).tint(1);
        s.ball(&s!("belly"), 0., b + 0.30, -f - 0.34, 0.075, 0.16, 0.21, Beasts::W, 0.01).tint(2).ball(&s!("belly"), 0.12, b + 0.28, -f - 0.52, 0.045, 0.12,
            0.07, Beasts::W, 0.01).tint(2).mirror().ball(&s!("belly"), 0.13, b + 0.30, -f - 0.20, 0.045, 0.12, 0.07, Beasts::W,
            0.01).tint(2).mirror().ball(&s!("belly"), 0., b + 0.06, -f - 0.75, 0.060, 0.055, 0.060, Beasts::W, 0.04).tint(1);
        s.group_2(0.0100, Sculpt::FUR).ball(&s!("head"), 0., b + 0.01, f + 0.09, 0.135, 0.115, 0.125, Beasts::W, 0.04).tint(1);
        s.group_2(0.0080, Sculpt::SKIN).ball(&s!("jawL"), 0.055, b - 0.055, f + 0.19, 0.045, 0.060, 0.050, Beasts::W, 0.02).tint(1).mirror();
        s.group_2(0.0070, Sculpt::BONE).cone(&s!("jawL"), 0.052, b - 0.09, f + 0.215, 0.035, b - 0.20, f + 0.225, 0.024, 0.004, 0x2a1c20, 0.006).mirror();
        let eyes: Arr<Arr<f64>> = arr![arr![0.040, 0.055, 0.195, 0.030], arr![0.092, 0.062, 0.165, 0.020], arr![0.050, 0.105, 0.160, 0.017], arr![0.105, 0.105,
            0.115, 0.015]];
        s.group_2(0.0060, Sculpt::GLOSS);
        for e in eyes.slice() {
            s.ball(&s!("head"), e[0], b + e[1], f + e[2], e[3], e[3], e[3], 0x7a1420, 0.001).glow(0.35).mirror();
        }
        s.group_2(0.0105, Sculpt::FUR);
        Beasts::manylegs(&s, &c, 0.052, 0.036, 0.024, Sculpt::FUR, 1, Beasts::DARK);
        let m: Ref<cast::Model> = Cast::model(&r, &s, 1.);
        m.crawl.set(c.clone());
        m
    }
    pub fn skitter() -> Ref<cast::Model> {
        let c: Ref<Crawler> = Crawler::new();
        c.pairs.set(3);
        c.high.set(0.27);
        c.len.set(0.28);
        c.width.set(0.085);
        c.reach.set(0.46);
        c.knee.set(0.19);
        c.fan.set(0.36);
        c.head.set(0.17);
        c.belly.set(0.40);
        c.belly_up.set(0.10);
        let r: Ref<Rig> = c.set_rig(&s!("skitter"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.stump.set(0xd8b04a);
        let b: f64 = c.high.get();
        let f: f64 = c.len.get() / 2.;
        s.group_2(0.0085, Sculpt::LEATHER).blend(0.025).ball(&s!("hips"), 0., b, 0., 0.105, 0.090, 0.160, Beasts::W, 0.02).tint(1).ball(&s!("hips"), 0., b
            + 0.055, -0.01, 0.085, 0.060, 0.130, 0xd0c8c0, 0.01).tint(1);
        for i in 0..4 {
            s.ball(&s!("belly"), 0., b + 0.035 + i as f64 * 0.022, -f - 0.08 - i as f64 * 0.085, 0.120 - i as f64 * 0.018, 0.110 - i as f64 * 0.016, 0.070,
                if i % 2 == 0 { Beasts::W } else { 0x9a8878 }, 0.012).tint(if i % 2 == 0 { 1 } else { 2 });
        }
        s.cone(&s!("belly"), 0., b + 0.10, -f - 0.40, 0., b + 0.07, -f - 0.50, 0.026, 0.004, Beasts::DARK, 0.01);
        s.ball(&s!("head"), 0., b + 0.005, f + 0.07, 0.085, 0.070, 0.090, Beasts::W, 0.02).tint(1);
        s.group_2(0.0065, Sculpt::BONE).cone(&s!("jawL"), 0.042, b - 0.02, f + 0.135, 0.062, b - 0.03, f + 0.205, 0.018, 0.013, 0x3a2620,
            0.006).mirror().cone(&s!("jawL"), 0.062, b - 0.03, f + 0.205, 0.016, b - 0.035, f + 0.265, 0.013, 0.004, 0x3a2620, 0.006).mirror();
        s.group_2(0.0060, Sculpt::GLOSS).ball(&s!("head"), 0.058, b + 0.030, f + 0.100, 0.030, 0.028, 0.036, 0x2a1840, 0.001).mirror();
        s.group_2(0.0055, Sculpt::LEATHER).cone(&s!("head"), 0.025, b + 0.055, f + 0.115, 0.060, b + 0.185, f + 0.175, 0.009, 0.006, 0x4a3428,
            0.003).mirror().cone(&s!("head"), 0.060, b + 0.185, f + 0.175, 0.090, b + 0.175, f + 0.285, 0.006, 0.004, 0x4a3428, 0.003).mirror();
        s.group_2(0.0080, Sculpt::LEATHER);
        Beasts::manylegs(&s, &c, 0.030, 0.021, 0.014, Sculpt::LEATHER, 1, 0x3a2620);
        let m: Ref<cast::Model> = Cast::model(&r, &s, 0.7);
        m.crawl.set(c.clone());
        m
    }
    pub fn queen() -> Ref<cast::Model> {
        let c: Ref<Crawler> = Crawler::new();
        c.pairs.set(3);
        c.high.set(0.74);
        c.len.set(0.70);
        c.width.set(0.22);
        c.reach.set(1.20);
        c.knee.set(0.52);
        c.fan.set(0.92);
        c.head.set(0.36);
        c.belly.set(1.50);
        c.belly_up.set(0.20);
        c.neck.set(0.10);
        let r: Ref<Rig> = c.set_rig(&s!("queen"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.stump.set(0xd8b04a);
        let b: f64 = c.high.get();
        let f: f64 = c.len.get() / 2.;
        s.group_2(0.0190, Sculpt::LEATHER).blend(0.05).ball(&s!("hips"), 0., b, 0.02, 0.27, 0.23, 0.40, Beasts::W, 0.04).tint(1).ball(&s!("hips"), 0., b
            + 0.15, 0.02, 0.22, 0.14, 0.33, 0xe0d4c4, 0.02).tint(1);
        for i in 0..6 {
            let u: f64 = i as f64 / 5.;
            let R: f64 = 0.30 + 0.17 * (0.5 + u * 2.3).sin();
            s.ball(&s!("belly"), 0., b + 0.06 + (u * 2.4).sin() * 0.16, -f - 0.14 - i as f64 * 0.245, R, R * 0.92, 0.185,
                if i % 2 == 0 { 0xf4e6c8 } else { 0xe0c890 }, 0.05).mat(Sculpt::SKIN).tint(if i % 2 == 0 { 0 } else { 2 });
            s.ball(&s!("belly"), 0., b + 0.06 + (u * 2.4).sin() * 0.16 + R * 0.70, -f - 0.14 - i as f64 * 0.245, R * 0.62, R * 0.36, 0.135, Beasts::W,
                0.02).tint(1);
        }
        s.group_2(0.0130, Sculpt::LEATHER).ball(&s!("head"), 0., b + 0.11, f + 0.14, 0.175, 0.150, 0.195, Beasts::W, 0.04).tint(1).cone(&s!("hips"), 0., b
            + 0.04, f - 0.06, 0., b + 0.10, f + 0.06, 0.16, 0.13, Beasts::W, 0.05).tint(1);
        s.group_2(0.0095, Sculpt::BONE);
        let crown: Arr<Arr<f64>> = arr![arr![0., 0.22, 0.10, 0.34], arr![0.09, 0.20, 0.08, 0.30], arr![0.155, 0.15, 0.04, 0.22]];
        for k in crown.slice() {
            s.cone(&s!("head"), k[0], b + k[1], f + k[2], k[0] * 1.8, b + k[1] + k[3], f + k[2] - 0.12, 0.034, 0.005, 0xf0c050, 0.01).mat(Sculpt::METAL);
            if k[0] > 0. { s.mirror(); }
        }
        s.cone(&s!("jawL"), 0.09, b + 0.03, f + 0.29, 0.165, b + 0., f + 0.45, 0.040, 0.030, 0x3a2620, 0.01).mirror().cone(&s!("jawL"), 0.165, b + 0., f
            + 0.45, 0.035, b - 0.02, f + 0.62, 0.030, 0.006, 0x3a2620, 0.01).mirror();
        s.group_2(0.0080, Sculpt::GLOSS).ball(&s!("head"), 0.125, b + 0.155, f + 0.22, 0.060, 0.055, 0.080, 0x5a1a50, 0.001).glow(0.25).mirror();
        s.group_2(0.0085, Sculpt::LEATHER).cone(&s!("head"), 0.05, b + 0.22, f + 0.24, 0.16, b + 0.50, f + 0.38, 0.016, 0.011, 0x4a3428,
            0.004).mirror().cone(&s!("head"), 0.16, b + 0.50, f + 0.38, 0.24, b + 0.46, f + 0.64, 0.011, 0.006, 0x4a3428, 0.004).mirror();
        s.group_2(0.0150, Sculpt::LEATHER);
        Beasts::manylegs(&s, &c, 0.075, 0.052, 0.034, Sculpt::LEATHER, 1, 0x3a2620);
        let m: Ref<cast::Model> = Cast::model(&r, &s, 1.5);
        m.crawl.set(c.clone());
        m
    }
    // ------------------------------------------------------------ the dragon
    pub fn dragon() -> Ref<cast::Model> {
        let q: Ref<Quad> = Quad::new();
        q.len.set(1.40);
        q.leg.set(0.82);
        q.depth.set(0.34);
        q.width.set(0.31);
        q.neck_up.set(0.78);
        q.neck_out.set(0.70);
        q.head_len.set(0.50);
        q.head_drop.set(0.06);
        q.tail.set(2.1);
        q.tail_up.set(-0.13);
        q.hoof.set(0.10);
        q.stride.set(0.9);
        let r: Ref<Rig> = q.set_rig(&s!("dragon"));
        r.get(r.id(&s!("tailA"))).soft.set(false);
        r.get(r.id(&s!("tailB"))).soft.set(false);
        let b: f64 = q.leg.get() + q.depth.get();
        let f: f64 = q.len.get() / 2.;
        let hx: f64 = b + q.neck_up.get();
        let hz: f64 = f + q.neck_out.get();
        let ty: f64 = b + q.depth.get() * 0.4;
        let tz: f64 = -f - q.depth.get() * 0.6;
        let dy: f64 = q.tail.get() * q.tail_up.get();
        r.bone(&s!("tailC"), &s!("tailB"), &arr![0., ty + dy * 2., tz - q.tail.get(), 0., ty + dy * 2.2, tz - q.tail.get() * 1.55, 0.05]);
        r.bone(&s!("jaw"), &s!("head"), &arr![0., hx - 0.06, hz + 0.02, 0., hx - 0.12, hz + 0.46, 0.05]);
        let w: Ref<Wings> = Wings::new(0.20, b + 0.30, f * 0.42, 3.1);
        w.bones(&r, &s!("chest"));
        r.place(&Models::joints(&s!("dragon")));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.stump.set(0x9a3038);
        s.group_2(0.0270, Sculpt::LEATHER).blend(0.09);
        s.ball(&s!("chest"), 0., b + 0.02, 0.34, 0.37, 0.43, 0.52, Beasts::W, 0.12).tint(1).ball(&s!("hips"), 0., b - 0.03, -0.38, 0.34, 0.37, 0.52, Beasts::W,
            0.12).tint(1).ball(&s!("hips"), 0., b - 0.20, -0.02, 0.28, 0.26, 0.66, Beasts::W, 0.06).tint(2).ball(&s!("chest"), 0., b - 0.10, 0.62, 0.25, 0.34,
            0.26, Beasts::W, 0.08).tint(2);
        let n: Arr<Arr<f64>> = arr![arr![b + 0.10, f - 0.06, 0.30], arr![b + 0.36, f + 0.26, 0.215], arr![b + 0.60, f + 0.42, 0.170], arr![hx - 0.02,
            hz - 0.10, 0.150]];
        for i in 0..3 {
            s.cone(&s!("neck"), 0., n[i][0], n[i][1], 0., n[i + 1][0], n[i + 1][1], n[i][2], n[i + 1][2], Beasts::W, 0.08).tint(1);
        }
        for i in 0..3 {
            let ox: f64 = 0.075;
            s.cone(&s!("neck"), 0., n[i][0] - ox, n[i][1] + ox, 0., n[i + 1][0] - ox * 0.7, n[i + 1][1] + ox * 0.7, n[i][2] * 0.72, n[i + 1][2] * 0.72,
                Beasts::W, 0.02).tint(2);
        }
        s.cone(&s!("tailA"), 0., ty - 0.06, tz + 0.30, 0., ty + dy, tz - q.tail.get() * 0.5, 0.27, 0.160, Beasts::W, 0.10).tint(1).cone(&s!("tailB"), 0., ty
            + dy, tz - q.tail.get() * 0.5, 0., ty + dy * 2., tz - q.tail.get(), 0.160, 0.085, Beasts::W, 0.06).tint(1).cone(&s!("tailC"), 0., ty + dy * 2.,
            tz - q.tail.get(), 0., ty + dy * 2.2, tz - q.tail.get() * 1.5, 0.085, 0.030, Beasts::W, 0.04).tint(1);
        for k in 0..2 {
            let fr: bool = k == 0;
            let m: f64 = q.leg.get() * 0.52;
            let wd: f64 = q.width.get();
            if fr {
                s.ball(&s!("foreL"), wd * 0.85, q.leg.get() + 0.10, f - 0.04, 0.15, 0.28, 0.20, Beasts::W, 0.07).tint(1).mirror().cone(&s!("foreL"), wd,
                    q.leg.get(), f - 0.02, wd, m, f - 0.01, 0.135, 0.092, Beasts::W, 0.06).tint(1).mirror().cone(&s!("foreloL"), wd, m, f - 0.01, wd,
                    q.hoof.get(), f - 0.03, 0.092, 0.070, Beasts::W, 0.05).tint(1).mirror();
            } else {
                s.ball(&s!("hindL"), wd * 0.82, q.leg.get() + 0.02, -f + 0.04, 0.17, 0.34, 0.29, Beasts::W, 0.08).tint(1).mirror().cone(&s!("hindL"), wd,
                    q.leg.get() * 0.85, -f + 0.01, wd, m, -f - 0.05, 0.150, 0.095, Beasts::W, 0.06).tint(1).mirror().cone(&s!("hindloL"), wd, m, -f - 0.05, wd,
                    q.hoof.get(), -f, 0.092, 0.072, Beasts::W, 0.05).tint(1).mirror();
            }
            s.ball(&(if fr { s!("foreftL") } else { s!("hindftL") }), wd, 0.06, (if fr { f - 0.03 } else { -f }) + 0.06, 0.115, 0.062, 0.165, Beasts::W,
                0.04).tint(1).mirror();
        }
        s.group_2(0.0170, Sculpt::LEATHER).blend(0.05).ball(&s!("head"), 0., hx + 0.02, hz + 0.05, 0.165, 0.150, 0.215, Beasts::W,
            0.06).tint(1).cone(&s!("head"), 0., hx + 0.005, hz + 0.15, 0., hx - 0.035, hz + 0.47, 0.115, 0.082, Beasts::W, 0.05).tint(1).ball(&s!("head"), 0.,
            hx + 0.005, hz + 0.505, 0.080, 0.058, 0.060, Beasts::W, 0.04).tint(1).cone(&s!("head"), 0.085, hx + 0.115, hz + 0.01, 0.070, hx + 0.070, hz + 0.28,
            0.050, 0.026, Beasts::W, 0.03).tint(1).mirror().ball(&s!("head"), 0.040, hx + 0.045, hz + 0.535, 0.026, 0.022, 0.026, Beasts::W,
            0.015).tint(1).mirror();
        s.cone(&s!("jaw"), 0., hx - 0.085, hz + 0.06, 0., hx - 0.115, hz + 0.45, 0.088, 0.056, Beasts::W, 0.04).tint(2);
        s.group_2(0.0120, Sculpt::SKIN).cone(&s!("jaw"), 0., hx - 0.065, hz + 0.12, 0., hx - 0.080, hz + 0.40, 0.045, 0.028, 0xb83a48, 0.02);
        s.group_2(0.0120, Sculpt::BONE);
        let horn: i32 = 0x4a3c38;
        let tooth: i32 = 0xf0e6cc;
        s.cone(&s!("head"), 0.095, hx + 0.110, hz - 0.02, 0.155, hx + 0.230, hz - 0.24, 0.055, 0.038, horn, 0.02).mirror().cone(&s!("head"), 0.155, hx + 0.230,
            hz - 0.24, 0.170, hx + 0.270, hz - 0.50, 0.038, 0.007, horn, 0.02).mirror().cone(&s!("head"), 0.150, hx - 0.01, hz - 0.02, 0.240, hx - 0.03,
            hz - 0.20, 0.036, 0.005, horn, 0.02).mirror().cone(&s!("head"), 0.140, hx - 0.08, hz + 0.02, 0.200, hx - 0.14, hz - 0.12, 0.028, 0.004, horn,
            0.02).mirror().cone(&s!("head"), 0., hx + 0.050, hz + 0.47, 0., hx + 0.125, hz + 0.45, 0.022, 0.004, horn, 0.01);
        for i in 0..5 {
            let z: f64 = hz + 0.22 + i as f64 * 0.062;
            let u: f64 = 0.062 + (4 - i) as f64 * 0.008;
            s.cone(&s!("head"), u, hx - 0.055, z, u, hx - 0.115, z + 0.012, 0.016, 0.003, tooth, 0.003).mirror();
            if i < 4 {
                s.cone(&s!("jaw"), u * 0.9, hx - 0.085, z + 0.02, u * 0.92, hx - 0.035, z + 0.025, 0.014, 0.003, tooth, 0.003).mirror();
            }
        }
        for i in 0..22 {
            let u: f64 = i as f64 / 21.;
            let mut bn: Str = Default::default();
            let mut y: f64 = Default::default();
            let mut z: f64 = Default::default();
            if u < 0.30 {
                let mut v: f64 = u / 0.30 * 2.999;
                let k: i32 = v as i32;
                v -= k as f64;
                bn = s!("neck");
                y = n[3 - k][0] + (n[2 - k][0] - n[3 - k][0]) * v;
                z = n[3 - k][1] + (n[2 - k][1] - n[3 - k][1]) * v;
                let R: f64 = n[3 - k][2] + (n[2 - k][2] - n[3 - k][2]) * v;
                y += R * 0.80;
                z -= R * 0.55;
            } else if u < 0.58 {
                let v: f64 = (u - 0.30) / 0.28;
                bn = if v < 0.5 { s!("chest") } else { s!("hips") };
                y = b + 0.40 - v * 0.08;
                z = f * 0.62 - v * 1.45;
            } else {
                let v: f64 = (u - 0.58) / 0.42 * 1.45;
                let k: f64 = min(2., v * 2.);
                bn = if v < 0.5 { s!("tailA") } else if v < 1. { s!("tailB") } else { s!("tailC") };
                y = ty + dy * min(k, 2.1) + 0.235 - v * 0.155;
                z = tz + 0.12 - q.tail.get() * v;
            }
            let g: f64 = (0.10 + 0.12 * (min(1., u * 1.6) * PI * 0.8).sin()) * (if u > 0.85 { 0.7 } else { 1. });
            s.cone(&bn, 0., y - 0.04, z, 0., y + g, z - 0.10 - g * 0.35, 0.046, 0.006, horn, 0.01);
        }
        for k in 0..2 {
            for c in -1..=1 {
                let z: f64 = if k == 0 { f - 0.03 } else { -f };
                s.cone(&(if k == 0 { s!("foreftL") } else { s!("hindftL") }), q.width.get() + c as f64 * 0.068, 0.06, z + 0.19, q.width.get()
                    + c as f64 * 0.080, 0.012, z + 0.30, 0.030, 0.005, horn, 0.006).mirror();
            }
        }
        s.group_2(0.0150, Sculpt::LEATHER).fin(&s!("tailC"), 0., ty + dy * 2.18, tz - q.tail.get() * 1.36, 0.20, ty + dy * 2.2, tz - q.tail.get() * 1.52, 0.,
            ty + dy * 2.25, tz - q.tail.get() * 1.72, 0.013, Beasts::W, 0.01).tint(1).mirror();
        s.group_2(0.0090, Sculpt::GLOW).ball(&s!("head"), 0.128, hx + 0.058, hz + 0.150, 0.022, 0.028, 0.034, 0xffc030,
            0.001).glow(1.).mirror().ball(&s!("head"), 0.146, hx + 0.058, hz + 0.156, 0.006, 0.026, 0.008, Beasts::DARK,
            0.001).mat(Sculpt::GLOSS).glow(0.).mirror();
        w.bone_tint.set(1);
        w.skin_tint.set(2);
        w.skin_tint.set(1);
        w.sculpt(&s, 0.0240, 0.085, 0.0165, Beasts::W, 0xc8b4b0, Sculpt::SKIN);
        s.group_2(0.03, Sculpt::LEATHER);
        let m: Ref<cast::Model> = Cast::model(&r, &s, 2.2);
        m.quad.set(q.clone());
        m.wings.set(w.clone());
        m
    }
    /// Creatures that only exist as models in art/models: this is the plain shape shown when the file is missing.
    pub fn beast(name: &Str, height: f64) -> Ref<cast::Model> {
        let q: Ref<Quad> = Quad::new();
        q.len.set(0.8);
        q.leg.set(0.55);
        q.depth.set(0.2);
        q.width.set(0.15);
        q.neck_up.set(0.12);
        q.neck_out.set(0.2);
        q.head_len.set(0.26);
        q.head_drop.set(0.06);
        q.tail.set(0.4);
        q.tail_up.set(-0.2);
        q.hoof.set(0.07);
        let r: Ref<Rig> = q.set_rig(name);
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let b: f64 = q.leg.get() + q.depth.get();
        s.group_2(0.02, Sculpt::FUR).ball(&s!("chest"), 0., b, q.len.get() * 0.3, q.width.get() + 0.06, q.depth.get(), 0.3, 0x6a6058, 0.1).ball(&s!("hips"),
            0., b, -q.len.get() * 0.3, q.width.get() + 0.05, q.depth.get(), 0.3, 0x6a6058, 0.1).ball(&s!("head"), 0., b + q.neck_up.get(), q.len.get() / 2.
            + q.neck_out.get() + 0.1, 0.13, 0.13, 0.2, 0x6a6058, 0.05).cone(&s!("foreL"), q.width.get(), b, q.len.get() / 2., q.width.get(), 0.05,
            q.len.get() / 2., 0.08, 0.05, 0x5a5048, 0.03).mirror().cone(&s!("hindL"), q.width.get(), b, -q.len.get() / 2., q.width.get(), 0.05,
            -q.len.get() / 2., 0.08, 0.05, 0x5a5048, 0.03).mirror();
        let m: Ref<cast::Model> = Cast::model(&r, &s, height);
        m.quad.set(q.clone());
        m
    }
    /// The iron widow: longer legs than a weaver, and a body like a lantern.
    pub fn widow() -> Ref<cast::Model> {
        let c: Ref<Crawler> = Crawler::new();
        c.pairs.set(4);
        c.high.set(0.84);
        c.len.set(0.21);
        c.width.set(0.195);
        c.reach.set(0.735);
        c.knee.set(0.5);
        c.fan.set(0.645);
        c.head.set(0.2);
        c.belly.set(0.5);
        let r: Ref<Rig> = c.set_rig(&s!("iron widow"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.group_2(0.02, Sculpt::METAL).ball(&s!("hips"), 0., c.high.get(), 0., 0.2, 0.2, 0.2, 0x4a4e58, 0.05);
        Beasts::manylegs(&s, &c, 0.04, 0.03, 0.02, Sculpt::METAL, 0, 0x2c3038);
        let m: Ref<cast::Model> = Cast::model(&r, &s, 1.6);
        m.crawl.set(c.clone());
        m
    }
    /// A walker on two legs with wings.
    pub fn flier(b: &Ref<Biped>, height: f64) -> Ref<cast::Model> {
        let r: Ref<Rig> = b.rig();
        let w: Ref<Wings> = Wings::new(0.13, 1.386, -0.08, 2.4);
        w.bones(&r, &s!("chest"));
        r.place(&Models::joints(&s!("belfry drake")));
        w.hang.set(1.);
        w.perch.set(arr![arr![-0.7066, -0.1973, 0.0275, 0.679], arr![0.1285, -0.3543, 0.0474, 0.925], arr![0.1184, 0.8075, 0.0346, 0.5769]]);
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.group_2(0.03, Sculpt::LEATHER).ball(&s!("chest"), 0., b.leg.get() + b.torso.get() - 0.1, 0., b.shoulder.get(), 0.3, 0.2, 0x7a4038,
            0.1).ball(&s!("head"), 0., b.leg.get() + b.torso.get() + b.neck.get() + b.head.get() / 2., 0., b.head.get() * 0.4, b.head.get() / 2.,
            b.head.get() * 0.5, 0x7a4038, 0.02);
        let m: Ref<cast::Model> = Cast::model(&r, &s, height);
        m.wings.set(w.clone());
        m
    }
    pub fn manticore() -> Ref<cast::Model> {
        let q: Ref<Quad> = Quad::new();
        q.tail.set(0.9);
        q.tail_up.set(0.4);
        q.hoof.set(0.07);
        let r: Ref<Rig> = q.set_rig(&s!("cave manticore"));
        r.get(r.id(&s!("tailA"))).soft.set(false);
        r.get(r.id(&s!("tailB"))).soft.set(false);
        let w: Ref<Wings> = Wings::new(0.17, 1.07, 0.2, 2.1);
        w.bones(&r, &s!("chest"));
        r.place(&Models::joints(&s!("cave manticore")));
        w.perch.set(arr![arr![-0.4353, -0.7555, 0.189, 0.4517], arr![-0.02, 0.3391, 0.1342, 0.9309], arr![0.2853, 0.7606, -0.018, 0.5829]]);
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.group_2(0.03, Sculpt::FUR).ball(&s!("chest"), 0., q.leg.get() + q.depth.get(), 0.3, 0.25, 0.3, 0.4, 0x8a4a34, 0.1);
        let m: Ref<cast::Model> = Cast::model(&r, &s, 2.);
        m.quad.set(q.clone());
        m.wings.set(w.clone());
        m
    }
    /// Three heads: the middle one is the usual neck and head, the others grow beside it.
    pub fn hydra() -> Ref<cast::Model> {
        let q: Ref<Quad> = Quad::new();
        q.tail.set(1.3);
        q.hoof.set(0.07);
        q.width.set(0.5);
        let r: Ref<Rig> = q.set_rig(&s!("catacomb hydra"));
        r.get(r.id(&s!("tailA"))).soft.set(false);
        r.get(r.id(&s!("tailB"))).soft.set(false);
        {
            let mut i: i32 = 1;
            while i >= -1 {
                let n: Str = if i > 0 { s!("L") } else { s!("R") };
                r.bone(&cat!("side", n), &s!("chest"), &arr![i as f64 * 0.3, 1.1, 0.7, i as f64 * 0.7, 1.9, 0.5, 0.12]).cut(0.16).bone(&cat!("snout", n),
                    &cat!("side", n), &arr![i as f64 * 0.7, 1.9, 0.5, i as f64 * 1.1, 1.7, 0.6, 0.09]);
                i -= 2;
            }
        }
        r.place(&Models::joints(&s!("catacomb hydra")));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.group_2(0.03, Sculpt::LEATHER).ball(&s!("chest"), 0., q.leg.get() + q.depth.get(), 0.3, 0.4, 0.4, 0.5, 0x4a6a5a, 0.1);
        let m: Ref<cast::Model> = Cast::model(&r, &s, 2.45);
        m.quad.set(q.clone());
        m
    }
    /// A moth: a body, a head and four wings.
    pub fn moth(name: &Str, height: f64) -> Ref<cast::Model> {
        let r: Ref<Rig> = Rig::new();
        r.bone(&s!("hips"), &Str::NULL, &arr![0., height * 0.55, 0., 0., height * 0.2, 0., 0.10]).bone(&s!("head"), &s!("hips"), &arr![0., height * 0.66, 0.,
            0., height * 0.8, 0., 0.08]);
        {
            let mut i: i32 = 1;
            while i >= -1 {
                let n: Str = if i > 0 { s!("L") } else { s!("R") };
                r.bone(&cat!("flap", n), &s!("hips"), &arr![i as f64 * 0.08, height * 0.66, 0., i as f64 * height * 0.48, height * 0.84, 0.,
                    0.04]).cut(0.05).bone(&cat!("low", n), &s!("hips"), &arr![i as f64 * 0.1, height * 0.52, 0., i as f64 * height * 0.38, height * 0.3, 0.,
                    0.04]).cut(0.05);
                i -= 2;
            }
        }
        r.place(&Models::joints(name));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.group_2(0.02, Sculpt::FUR).ball(&s!("hips"), 0., height * 0.45, 0., 0.12, 0.3, 0.12, 0xb8a8c8, 0.05);
        Cast::model(&r, &s, height)
    }
    /// Small relatives and companions: everything about them comes from their model.
    pub fn wings(n: &Str) -> Ref<Wings> {
        let j: Map<Str, Arr<f64>> = Models::joints(n);
        let a: Arr<f64> = j.get(&s!("wingAL"));
        let c: Arr<f64> = j.get(&s!("wingCL"));
        let w: Ref<Wings> = Wings::new(a[0], a[1], a[2], hypot(c[3] - a[0], c[4] - a[1]));
        let p: Arr<f64> = j.get(&s!("perchA"));
        let q: Arr<f64> = j.get(&s!("perchB"));
        let r: Arr<f64> = j.get(&s!("perchC"));
        if !p.is_null() { w.perch.set(arr![p.copy_of(4), q.copy_of(4), r.copy_of(4)]); }
        w
    }
    pub fn stiff(r: &Ref<Rig>) -> Ref<Rig> {
        r.get(r.id(&s!("tailA"))).soft.set(false);
        r.get(r.id(&s!("tailB"))).soft.set(false);
        r.clone()
    }
    pub fn flier_3(n: &Str, b: &Ref<Biped>, height: f64) -> Ref<cast::Model> {
        let r: Ref<Rig> = b.rig();
        let w: Ref<Wings> = Beasts::wings(n);
        w.bones(&r, &s!("chest"));
        r.place(&Models::joints(n));
        w.hang.set(1.);
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.group_2(0.03, Sculpt::LEATHER).ball(&s!("chest"), 0., b.leg.get() + b.torso.get() * 0.8, 0., b.shoulder.get(), b.torso.get() * 0.5, 0.1, 0x7a4038,
            0.1);
        let m: Ref<cast::Model> = Cast::model(&r, &s, height);
        m.wings.set(w.clone());
        m
    }
    /// Two legs and small wings, like a hen.
    pub fn bird(n: &Str, height: f64) -> Ref<cast::Model> {
        let r: Ref<Rig> = Cast::hen_rig().place(&Models::joints(n));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.group_2(0.02, Sculpt::FUR).ball(&s!("hips"), 0., height * 0.5, 0., height * 0.2, height * 0.2, height * 0.25, 0xc8a878, 0.05);
        Cast::model(&r, &s, height)
    }
    pub fn winged(n: &Str, height: f64) -> Ref<cast::Model> {
        let q: Ref<Quad> = Quad::new();
        q.hoof.set(0.07);
        let r: Ref<Rig> = Beasts::stiff(&q.set_rig(n));
        let w: Ref<Wings> = Beasts::wings(n);
        w.bones(&r, &s!("chest"));
        r.place(&Models::joints(n));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.group_2(0.03, Sculpt::FUR).ball(&s!("chest"), 0., q.leg.get() + q.depth.get(), 0., 0.1, 0.1, 0.2, 0x8a4a34, 0.1);
        let m: Ref<cast::Model> = Cast::model(&r, &s, height);
        m.quad.set(q.clone());
        m.wings.set(w.clone());
        m
    }
    pub fn heads(n: &Str, height: f64) -> Ref<cast::Model> {
        let q: Ref<Quad> = Quad::new();
        q.hoof.set(0.07);
        let r: Ref<Rig> = Beasts::stiff(&q.set_rig(n));
        let j: Map<Str, Arr<f64>> = Models::joints(n);
        {
            let mut i: i32 = 1;
            while i >= -1 {
                let k: Str = if i > 0 { s!("L") } else { s!("R") };
                if j.contains_key(&cat!("side", k)) {
                    r.bone(&cat!("side", k), &s!("chest"), &arr![i as f64 * 0.1, 0.4, 0.3, i as f64 * 0.2, 0.7, 0.2, 0.06]).cut(0.08).bone(&cat!("snout", k),
                        &cat!("side", k), &arr![i as f64 * 0.2, 0.7, 0.2, i as f64 * 0.3, 0.6, 0.3, 0.05]);
                }
                i -= 2;
            }
        }
        r.place(&j);
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.group_2(0.03, Sculpt::LEATHER).ball(&s!("chest"), 0., q.leg.get() + q.depth.get(), 0., 0.1, 0.1, 0.2, 0x4a6a5a, 0.1);
        let m: Ref<cast::Model> = Cast::model(&r, &s, height);
        m.quad.set(q.clone());
        m
    }
    pub fn crawler(n: &Str, height: f64) -> Ref<cast::Model> {
        let c: Ref<Crawler> = Crawler::new();
        c.pairs.set(0);
        let j: Map<Str, Arr<f64>> = Models::joints(n);
        while j.contains_key(&cat!("leg", c.pairs.get(), "L")) { c.pairs.add(1); }
        let k: f64 = height / 1.6;
        c.high.set(0.84 * k);
        c.knee.set(0.5 * k);
        c.head.set(0.2 * k);
        c.belly.set(0.5 * k);
        let r: Ref<Rig> = c.set_rig(n);
        let s: Ref<Sculpt> = Sculpt::new(&r);
        s.group_2(0.02, Sculpt::METAL).ball(&s!("hips"), 0., c.high.get(), 0., 0.1 * k, 0.1 * k, 0.1 * k, 0x4a4e58, 0.05);
        let m: Ref<cast::Model> = Cast::model(&r, &s, height);
        m.crawl.set(c.clone());
        m
    }
    pub fn walker(b: &Ref<Biped>, height: f64) -> Ref<cast::Model> {
        let r: Ref<Rig> = b.rig();
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let sh: f64 = b.leg.get() + b.torso.get();
        s.group_2(0.03, Sculpt::CLOTH).ball(&s!("chest"), 0., sh - 0.15, 0., b.shoulder.get(), 0.3, 0.2, 0x5a5048, 0.1).ball(&s!("hips"), 0., b.leg.get(), 0.,
            b.shoulder.get() * 0.8, 0.25, 0.18, 0x5a5048, 0.1).ball(&s!("head"), 0., sh + b.neck.get() + b.head.get() / 2., 0., b.head.get() * 0.4,
            b.head.get() / 2., b.head.get() * 0.4, 0x8a8078, 0.02);
        Cast::model(&r, &s, height)
    }
}

