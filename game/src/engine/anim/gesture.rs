#[allow(unused_imports)]
use crate::prelude::*;

/// Things people do with their hands and body when they are not fighting, each together with the feeling their face shows.
/// Hand positions (of the wrist) are for a 1.72 m tall body and are fitted to any other body by Motion.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Gesture(pub i16);
#[derive(Default)]
pub struct GestureData {
    /// Every way to do it: recorded ones (res/moves/g_name, g_name2 ...) or the one written here.
    pub ways: Fin<Arr<Ref<motion::Clip>>>,
    pub clip: Fin<Ref<motion::Clip>>,
    pub recorded: Fin<bool>,
    pub feel: Fin<face::Feel>,
    pub seconds: Fin<f64>,
}
rt::kinds!(Gesture, GestureData, GestureStatics, "engine.anim.Gesture", ["WAVE", "GREET", "BOW", "NOD", "SHAKE", "TALK", "EXPLAIN", "POINT", "LAUGH", "GIGGLE",
    "GASP", "RECOIL", "ADMIRE", "SHY", "SHRUG", "THINK", "CRY", "FUME", "CHEER", "CLAP", "STRETCH", "YAWN", "SCRATCH", "WARM", "LOOK", "DRINK", "PICK",
    "DANCE", "HAMMER", "STIR", "KNEAD", "HOE", "PAINT", "WEAVE", "PLAY", "READ", "SHAPE", "INSPECT"]);
/// What all of `Gesture` share.
#[derive(Default)]
pub struct GestureStatics { pub all: rt::shared::Kinds<Gesture, GestureData>, }
static GESTURE_STATICS: rt::shared::Statics<GestureStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Gesture {
    pub const WAVE: Gesture = Gesture(0);
    /// Both hands meet before the chest and the head bows over them.
    pub const GREET: Gesture = Gesture(1);
    pub const BOW: Gesture = Gesture(2);
    pub const NOD: Gesture = Gesture(3);
    pub const SHAKE: Gesture = Gesture(4);
    pub const TALK: Gesture = Gesture(5);
    pub const EXPLAIN: Gesture = Gesture(6);
    /// Points ahead.
    pub const POINT: Gesture = Gesture(7);
    pub const LAUGH: Gesture = Gesture(8);
    /// A hand before the mouth to hide a laugh.
    pub const GIGGLE: Gesture = Gesture(9);
    pub const GASP: Gesture = Gesture(10);
    pub const RECOIL: Gesture = Gesture(11);
    pub const ADMIRE: Gesture = Gesture(12);
    pub const SHY: Gesture = Gesture(13);
    pub const SHRUG: Gesture = Gesture(14);
    pub const THINK: Gesture = Gesture(15);
    pub const CRY: Gesture = Gesture(16);
    pub const FUME: Gesture = Gesture(17);
    pub const CHEER: Gesture = Gesture(18);
    pub const CLAP: Gesture = Gesture(19);
    pub const STRETCH: Gesture = Gesture(20);
    pub const YAWN: Gesture = Gesture(21);
    pub const SCRATCH: Gesture = Gesture(22);
    pub const WARM: Gesture = Gesture(23);
    /// Looks about.
    pub const LOOK: Gesture = Gesture(24);
    pub const DRINK: Gesture = Gesture(25);
    pub const PICK: Gesture = Gesture(26);
    pub const DANCE: Gesture = Gesture(27);
    // work
    pub const HAMMER: Gesture = Gesture(28);
    pub const STIR: Gesture = Gesture(29);
    pub const KNEAD: Gesture = Gesture(30);
    pub const HOE: Gesture = Gesture(31);
    pub const PAINT: Gesture = Gesture(32);
    pub const WEAVE: Gesture = Gesture(33);
    /// Plucks strings.
    pub const PLAY: Gesture = Gesture(34);
    pub const READ: Gesture = Gesture(35);
    /// Hands around turning clay.
    pub const SHAPE: Gesture = Gesture(36);
    /// Holds something small up to the light.
    pub const INSPECT: Gesture = Gesture(37);
    #[inline]
    pub fn st() -> &'static GestureStatics { GESTURE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static GestureStatics) {
        st.all.make(38, Gesture);
        Gesture::WAVE.construct(face::Feel::GLAD, 1.9, &arr![s!("0:"), s!(".26: r=-.36,1.70,.13 er=.42 nrol=.08 crol=.03 rf=.22,1,.06 rp=.05,-.02,1 rs=open"),
            s!(".50: r=-.27,1.72,.14 rf=.40,1,.08 rp=.08,0,1"), s!(".74: r=-.39,1.70,.13 rf=-.34,1,.05 rp=-.08,0,1"),
            s!(".98: r=-.27,1.72,.14 rf=.40,1,.08 rp=.08,0,1"), s!("1.22: r=-.38,1.70,.13 rf=-.32,1,.05 rp=-.08,0,1"),
            s!("1.42: r=-.30,1.68,.15 rf=.16,1,.08 rp=0,0,1"), s!("1.85: end")]);
        Gesture::GREET.construct(face::Feel::GLAD, 1.9, &arr![s!("0:"), s!(".30: r=-.024,1.24,.27 l=.024,1.24,.27 rf=.06,.96,.28 lf=-.06,.96,.28 rp=1,0,0 lp=-1,0,0 rs=flat ls=flat er=.30 el=.30"), s!(".62: r=-.024,1.12,.35 l=.024,1.12,.35 rf=.05,.80,.60 lf=-.05,.80,.60 cpit=.36 hpit=.12 hz=-.05 npit=.42"), s!("1.05: cpit=.38 npit=.44"), s!("1.35: r=-.024,1.24,.27 l=.024,1.24,.27 rf=.06,.96,.28 lf=-.06,.96,.28 cpit=.02 hpit=0 hz=0 npit=0"), s!("1.75: end")]);
        Gesture::BOW.construct(face::Feel::GLAD, 1.7, &arr![s!("0:"), s!(".40: r=-.12,.90,.19 l=.12,.90,.19 rf=.16,-1,.10 lf=-.16,-1,.10 rp=.25,0,-1 lp=-.25,0,-1 rs=flat ls=flat cpit=.42 hpit=.16 hz=-.06 npit=.50"), s!(".95: cpit=.45 npit=.55"), s!("1.5: end")]);
        Gesture::NOD.construct(face::Feel::GLAD, 0.9, &arr![s!("0:"), s!(".14: npit=.26 cpit=.04"), s!(".30: npit=-.05"), s!(".46: npit=.24"),
            s!(".62: npit=0"), s!(".8: end")]);
        Gesture::SHAKE.construct(face::Feel::WORRY, 1.1, &arr![s!("0:"), s!(".14: nyaw=.32"), s!(".34: nyaw=-.32"), s!(".54: nyaw=.26"), s!(".74: nyaw=-.18"),
            s!("1.0: end")]);
        Gesture::TALK.construct(face::Feel::CALM, 1.4, &arr![s!("0:"), s!(".3: r=-.28,1.12,.32 rf=.10,.30,.95 rp=.40,.90,-.20 rs=cup npit=.05"),
            s!(".7: r=-.22,1.18,.34 rf=-.15,.55,.80 rp=.55,.70,-.10 rs=open l=.26,1.08,.30 lf=-.10,.25,.95 lp=-.45,.90,-.15 ls=cup nyaw=.08"),
            s!("1.1: r=-.32,1.10,.30 rf=-.35,.20,.90 rp=.10,1,-.10 rs=open l=.30,1.03,.27 lf=.20,.10,1 lp=-.20,1,0 ls=open npit=-.03"), s!("1.6: end")]);
        Gesture::EXPLAIN.construct(face::Feel::CURIOUS, 1.6, &arr![s!("0:"), s!(".28: l=.20,1.20,.34 lf=-.10,.55,.85 lp=-.60,.75,-.25 ls=pinch el=.2 crol=.04"), s!(".55: l=.33,1.12,.32 lf=.30,.30,.90 lp=-.10,1,-.10 ls=open nyaw=.12"), s!(".85: r=-.20,1.16,.34 l=.22,1.18,.34 rf=.10,.55,.85 rp=.80,.50,-.20 lf=-.10,.55,.85 lp=-.80,.50,-.20 rs=cup ls=cup cpit=.05"), s!("1.15: r=-.35,1.10,.28 l=.35,1.10,.28 rf=-.40,.25,.85 rp=.05,1,0 lf=.40,.25,.85 lp=-.05,1,0 rs=open ls=open"), s!("1.7: end")]);
        Gesture::POINT.construct(face::Feel::CURIOUS, 1.5, &arr![s!("0:"), s!(".24: r=-.24,1.42,.50 rf=.02,.06,1 rp=.55,-.85,.02 rs=point cyaw=.18 hyaw=.08"),
            s!(".60: r=-.24,1.43,.49 rf=.02,.12,1"), s!("1.1: r=-.23,1.43,.52 rf=.02,.05,1"), s!("1.5: end")]);
        Gesture::LAUGH.construct(face::Feel::LAUGH, 1.9, &arr![s!("0:"), s!(".22: r=-.13,1.10,.19 rf=1,.10,.12 rp=.10,0,-1 rs=relax l=.20,.98,.14 lf=-.45,-.70,.45 lp=-.65,.1,-.75 ls=relax cpit=-.16 er=.35 hy=-.01"), s!(".42: cpit=.10 hy=-.04"), s!(".62: cpit=-.12 hy=-.01"), s!(".82: cpit=.12 hy=-.045"), s!("1.02: cpit=-.08"), s!("1.25: cpit=.10 hy=-.03"), s!("1.9: end")]);
        Gesture::GIGGLE.construct(face::Feel::GIGGLE, 1.6, &arr![s!("0:"), s!(".24: l=.115,1.43,.190 lf=-.72,.70,-.02 lp=-.02,-.10,-1 ls=cup el=.10 r=-.10,1.08,.20 rf=.80,.10,.30 rp=.30,.1,-1 cpit=.10 crol=.06 hy=-.01"), s!(".45: hy=-.03 cpit=.13"), s!(".65: hy=-.01 cpit=.09"), s!(".85: hy=-.03 cpit=.13"), s!("1.2: hy=-.01"), s!("1.65: end")]);
        Gesture::GASP.construct(face::Feel::STARTLED, 1.1, &arr![s!("0:"), s!(".14: r=-.145,1.42,.17 l=.145,1.42,.17 rf=.14,1,-.10 lf=-.14,1,-.10 rp=.85,-.05,-.50 lp=-.85,-.05,-.50 rs=open ls=open cpit=-.18 hz=-.06 hy=-.03"), s!(".9: cpit=-.08 hz=-.03"), s!("1.3: end")]);
        Gesture::RECOIL.construct(face::Feel::FEAR, 1.2, &arr![s!("0:"), s!(".12: r=-.24,1.34,.34 l=.24,1.32,.34 rf=.05,1,-.05 lf=-.05,1,-.05 rp=.1,.1,1 lp=-.1,.1,1 rs=splay ls=splay cpit=-.24 hz=-.10 hy=-.08 crol=.08 fr=0,.02,-.12"), s!(".8: cpit=-.16"), s!("1.2: end")]);
        Gesture::ADMIRE.construct(face::Feel::AWE, 2., &arr![s!("0:"), s!(".30: r=-.024,1.31,.185 l=.024,1.31,.19 rf=.22,.95,.15 lf=-.22,.95,.15 rp=1,-.2,0 lp=-1,-.2,0 rs=cup ls=cup er=.12 el=.12 crol=.05 cpit=-.03"), s!(".9: crol=-.05 hx=.015"), s!("1.5: crol=.05 hx=-.01"), s!("2.0: end")]);
        Gesture::SHY.construct(face::Feel::FOND, 2.2, &arr![s!("0:"), s!(".30: r=-.075,.96,.19 l=.075,.96,.19 rf=.60,-.75,.25 lf=-.60,-.75,.25 rp=.25,-.10,-1 lp=-.25,-.10,-1 rs=relax ls=relax crol=.06 cyaw=.10"), s!(".9: hx=.025 crol=-.05 cyaw=-.10 rs=loose"), s!("1.5: hx=-.02 crol=.05 cyaw=.10 rs=relax"), s!("2.2: end")]);
        Gesture::SHRUG.construct(face::Feel::WORRY, 1.1, &arr![s!("0:"), s!(".22: r=-.33,1.20,.23 l=.33,1.20,.23 rf=-.80,.10,.55 lf=.80,.10,.55 rp=.12,1,.10 lp=-.12,1,.10 rs=open ls=open er=.15 el=.15 crol=.05 nrol=.12"), s!(".75: r=-.34,1.18,.23 l=.34,1.18,.23"), s!("1.15: end")]);
        Gesture::THINK.construct(face::Feel::THINK, 2.8, &arr![s!("0:"), s!(".38: r=-.085,1.385,.160 rf=.36,.92,-.05 rp=.30,.05,-1 rs=chin er=.05 l=.06,1.12,.20 lf=-1,.05,.10 lp=0,.15,-1 ls=relax crol=.04"), s!(".90: rs=cup"), s!("1.4: crol=.02 cyaw=.05 rs=chin"), s!("2.5: crol=.04 cyaw=0"), s!("3.0: end")]);
        Gesture::CRY.construct(face::Feel::CRY, 2.8, &arr![s!("0:"), s!(".30: r=-.105,1.45,.185 l=.105,1.45,.185 rf=.38,.92,-.08 lf=-.38,.92,-.08 rp=.20,.05,-1 lp=-.20,.05,-1 rs=cup ls=cup cpit=.26 hy=-.04"), s!(".9: cpit=.32 hy=-.06"), s!("1.5: cpit=.26 hy=-.04"), s!("2.1: cpit=.32 hy=-.06"), s!("2.8: end")]);
        Gesture::FUME.construct(face::Feel::ANGRY, 1.5, &arr![s!("0:"), s!(".16: r=-.26,1.44,.26 l=.26,1.20,.10 b=.1,1,.1 rs=fist ls=fist cpit=.10 hz=.03"),
            s!(".32: r=-.24,1.32,.32"), s!(".48: r=-.26,1.46,.24"), s!(".64: r=-.24,1.32,.32"), s!(".80: r=-.26,1.44,.26"), s!("1.05: r=-.26,1.36,.28"),
            s!("1.5: end")]);
        Gesture::CHEER.construct(face::Feel::JOY, 1.6, &arr![s!("0:"), s!(".2: hy=-.12 cpit=.15 rs=fist ls=fist"),
            s!(".38: hy=.06 r=-.30,1.88,.06 l=.30,1.88,.06 rf=-.12,1,0 lf=.12,1,0 rp=.10,0,1 lp=-.10,0,1 rs=splay ls=splay cpit=-.14 npit=-.2"),
            s!(".55: hy=-.05 r=-.32,1.82,.08 l=.32,1.82,.08"), s!(".72: hy=.05 r=-.30,1.90,.06 l=.30,1.90,.06"), s!(".95: hy=-.03"), s!("1.4: end")]);
        Gesture::CLAP.construct(face::Feel::JOY, 1.5, &arr![s!("0:"), s!(".20: r=-.16,1.26,.24 l=.16,1.28,.24 rf=.10,.72,.70 lf=-.05,.62,.78 rp=1,-.05,-.10 lp=-1,-.05,-.10 rs=flat ls=flat"), s!(".30: r=-.026,1.26,.27 l=.026,1.28,.27"), s!(".42: r=-.14,1.26,.25 l=.14,1.28,.25"), s!(".52: r=-.026,1.26,.27 l=.026,1.28,.27"), s!(".64: r=-.14,1.26,.25 l=.14,1.28,.25"), s!(".74: r=-.026,1.26,.27 l=.026,1.28,.27"), s!(".86: r=-.14,1.26,.25 l=.14,1.28,.25"), s!(".96: r=-.026,1.26,.27 l=.026,1.28,.27"), s!("1.4: end")]);
        Gesture::STRETCH.construct(face::Feel::SLEEPY, 2.4, &arr![s!("0:"), s!(".6: r=-.12,1.94,.02 l=.12,1.94,.02 cpit=-.14 npit=-.25 er=.4 el=.4 rs=fist ls=fist"), s!("1.3: r=-.10,1.96,.0 l=.10,1.96,.0 rf=-.10,1,-.10 lf=.10,1,-.10 rp=.2,0,1 lp=-.2,0,1 rs=splay ls=splay crol=.10"), s!("1.9: crol=-.12 rs=relax ls=relax"), s!("2.6: end")]);
        Gesture::YAWN.construct(face::Feel::YAWN, 1.8, &arr![s!("0:"), s!(".40: r=-.115,1.43,.200 rf=.72,.70,-.02 rp=.02,-.10,-1 rs=cup er=.10 cpit=-.10"),
            s!("1.3: cpit=-.16 l=.34,1.30,-.04 ls=fist"), s!("1.9: cpit=0 ls=splay"), s!("2.3: end")]);
        Gesture::SCRATCH.construct(face::Feel::THINK, 1.3, &arr![s!("0:"), s!(".4: l=.19,1.60,-.05 lf=-.45,.85,-.12 lp=-.90,-.35,-.10 ls=claw el=.8 npit=.10 nyaw=-.12 crol=-.05"), s!(".6: l=.18,1.62,-.05 ls=relax"), s!(".8: l=.19,1.60,-.05 ls=claw"), s!("1.0: l=.18,1.62,-.05 ls=relax"), s!("1.5: end")]);
        Gesture::WARM.construct(face::Feel::COLD, 2., &arr![s!("0:"), s!(".25: r=-.025,1.15,.22 l=.025,1.17,.23 rf=.10,.75,.65 lf=-.10,.75,.65 rp=1,0,0 lp=-1,0,0 rs=flat ls=flat cpit=.12 hy=-.03"), s!(".40: r=-.025,1.19,.22 l=.025,1.14,.23"), s!(".55: r=-.025,1.14,.22 l=.025,1.19,.23"), s!(".70: r=-.025,1.19,.22 l=.025,1.14,.23"), s!(".85: r=-.025,1.14,.22 l=.025,1.19,.23"), s!("1.0: r=-.025,1.19,.22 l=.025,1.14,.23"), s!("1.3: r=-.055,1.38,.20 l=.055,1.38,.20 rf=.25,.95,.05 lf=-.25,.95,.05 rp=.9,.1,-.4 lp=-.9,.1,-.4 rs=cup ls=cup"), s!("1.8: r=-.055,1.38,.20 l=.055,1.38,.20"), s!("2.2: end")]);
        Gesture::LOOK.construct(face::Feel::CURIOUS, 3., &Arr::<Str>::new(0));
        Gesture::DRINK.construct(face::Feel::CALM, 3., &Arr::<Str>::new(0));
        Gesture::PICK.construct(face::Feel::CALM, 1.7, &Arr::<Str>::new(0));
        Gesture::DANCE.construct(face::Feel::JOY, 5., &Arr::<Str>::new(0));
        Gesture::HAMMER.construct(face::Feel::EFFORT, 0.95, &arr![s!("0: rs=grip"),
            s!(".20: ls=grip r=-.30,1.66,.02 b=.2,1,-.2 l=.20,1.02,.34 cyaw=-.18 cpit=-.05"), s!(".34: r=-.29,1.70,-.02"),
            s!(".44: r=-.09,1.00,.46 b=0,.2,1 cyaw=.14 cpit=.24 hy=-.04"), s!(".56: r=-.10,1.04,.45"), s!("1.0: end")]);
        Gesture::STIR.construct(face::Feel::CALM, 1.7, &arr![s!("0:"), s!(".25: rs=grip ls=grip r=-.02,1.10,.42 l=.06,1.20,.36 b=.1,-.8,.5 o=-.1,-.8,.5 cpit=.16"), s!(".50: r=.10,1.10,.36 l=.14,1.20,.32 crol=.04"), s!(".75: r=.02,1.10,.28 l=.08,1.20,.26 crol=0"), s!("1.0: r=-.10,1.10,.36 l=.00,1.20,.32 crol=-.04"), s!("1.25: r=-.02,1.10,.43 l=.06,1.20,.37"), s!("1.75: end")]);
        Gesture::KNEAD.construct(face::Feel::CALM, 1.4, &arr![s!("0:"), s!(".25: r=-.09,1.04,.26 l=.09,1.04,.26 rf=.15,.05,1 lf=-.15,.05,1 rp=0,-1,.1 lp=0,-1,.1 rs=claw ls=claw cpit=.14"), s!(".45: r=-.08,.98,.38 l=.08,.98,.38 cpit=.28 hy=-.02 rs=flat ls=flat"), s!(".65: r=-.10,1.06,.26 l=.10,1.06,.26 cpit=.12 rs=claw ls=claw"), s!(".85: r=-.08,.98,.38 l=.08,.98,.38 cpit=.28 hy=-.02 rs=flat ls=flat"), s!("1.05: r=-.10,1.06,.26 l=.10,1.06,.26 cpit=.12 rs=claw ls=claw"), s!("1.45: end")]);
        Gesture::HOE.construct(face::Feel::EFFORT, 1.5, &arr![s!("0:"), s!(".30: rs=grip ls=grip r=-.16,1.50,.22 l=.02,1.30,.30 cpit=-.06 cyaw=-.12"),
            s!(".48: r=-.06,.82,.52 l=.06,.98,.40 cpit=.36 hy=-.05 hz=-.04"), s!(".80: r=-.10,.86,.36 l=.06,1.00,.28 cpit=.30"), s!("1.5: end")]);
        Gesture::PAINT.construct(face::Feel::THINK, 2.2, &arr![s!("0:"), s!(".30: rs=pinch ls=hold r=-.08,1.36,.46 l=.20,1.12,.26 crol=.05 nrol=.10"),
            s!(".55: r=.06,1.42,.46"), s!(".80: r=-.10,1.28,.47"), s!("1.05: r=.04,1.26,.46"), s!("1.35: r=-.20,1.20,.30 cpit=-.08 nrol=-.12"),
            s!("2.0: nrol=.08"), s!("2.3: end")]);
        Gesture::WEAVE.construct(face::Feel::CALM, 1.5, &arr![s!("0:"), s!(".25: rs=pinch ls=relax r=-.26,1.14,.36 l=.10,1.18,.38 cpit=.08"),
            s!(".55: r=-.08,1.18,.38 l=.26,1.14,.36 cyaw=.10 rs=relax ls=pinch"), s!(".85: r=-.26,1.14,.36 l=.10,1.18,.38 cyaw=-.10 rs=pinch ls=relax"),
            s!("1.5: end")]);
        Gesture::PLAY.construct(face::Feel::JOY, 2., &arr![s!("0:"), s!(".25: r=-.10,1.20,.36 l=.10,1.32,.32 crol=.07 nrol=.12 rs=pinch ls=claw"),
            s!(".50: r=-.10,1.28,.40 rs=relax ls=pinch"), s!(".75: r=-.10,1.18,.35 crol=-.07 nrol=-.12 rs=pinch ls=claw"),
            s!("1.0: r=-.10,1.30,.40 l=.10,1.24,.34 rs=relax ls=cup"), s!("1.25: r=-.10,1.20,.36 crol=.07 nrol=.12 rs=pinch ls=claw"),
            s!("1.5: r=-.10,1.28,.40 l=.10,1.34,.32"), s!("2.0: end")]);
        Gesture::READ.construct(face::Feel::THINK, 2.6, &arr![s!("0:"), s!(".35: r=-.13,1.12,.27 l=.13,1.12,.27 rf=.45,.35,.85 lf=-.45,.35,.85 rp=.35,.85,-.40 lp=-.35,.85,-.40 rs=cup ls=cup npit=.30"), s!("1.2: npit=.34 nyaw=.10"), s!("1.5: r=.02,1.20,.30 rs=pinch nyaw=-.10"), s!("1.8: r=-.13,1.12,.27 rs=cup"), s!("2.7: end")]);
        Gesture::SHAPE.construct(face::Feel::CALM, 2., &arr![s!("0:"), s!(".30: r=-.09,1.00,.32 l=.09,1.00,.32 rf=.15,.10,1 lf=-.15,.10,1 rp=1,0,-.15 lp=-1,0,-.15 rs=cup ls=cup cpit=.26 npit=.12"), s!(".8: r=-.07,1.10,.32 l=.07,1.10,.32 rs=relax ls=flat"), s!("1.3: r=-.10,.98,.32 l=.10,.98,.32 rs=cup ls=cup"), s!("1.7: r=-.07,1.08,.32 l=.07,1.08,.32 rs=flat ls=relax"), s!("2.1: end")]);
        Gesture::INSPECT.construct(face::Feel::CURIOUS, 2.2, &arr![s!("0:"), s!(".35: r=-.09,1.42,.30 rf=.25,.95,.05 rp=.85,-.1,-.45 rs=pinch l=.12,1.16,.26 lf=-.6,.2,.6 lp=-.2,1,-.1 ls=cup npit=-.10 nrol=.08"), s!("1.0: r=-.08,1.45,.29 rf=.10,.98,.15 rp=.98,0,0 nrol=-.08"), s!("1.7: r=-.09,1.41,.30 rf=.25,.95,.05 rp=.85,-.1,-.45 nrol=.05"), s!("2.2: end")]);
    }
    pub fn construct(self, f: face::Feel, s: f64, l: &Arr<Str>) {
        Fin::init(&self.feel, f);
        let w: List<Ref<motion::Clip>> = List::new();
        let n: Str = cat!("g_", self.name().to_lower_case());
        for i in 1..9 {
            let c: Ref<motion::Clip> = Moves::look(&(if i == 1 { n.clone() } else { cat!(n, i) }));
            if c.is_null() { break; }
            w.add(c.clone());
        }
        Fin::init(&self.recorded, !w.is_empty());
        if !self.recorded.get() {
            w.add(motion::Clip::new(&Motion::rest(), &(if l.len() == 0 { arr![s!("0:"), s!("1: end")] } else { l.clone() })));
        }
        Fin::init(&self.ways, w.to_arr());
        Fin::init(&self.clip, self.ways[0].clone());
        let mut q: f64 = 0.;
        for c in self.ways.slice() { q += c.length.get() / self.ways.len() as f64; }
        Fin::init(&self.seconds, if self.recorded.get() { q } else { s });
    }
    pub fn any(self, r: &Random) -> Ref<motion::Clip> { self.ways[r.next_int_below(self.ways.len())].clone() }
}

