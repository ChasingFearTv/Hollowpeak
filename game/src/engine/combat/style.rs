#[allow(unused_imports)]
use crate::prelude::*;

/// A way of fighting: how the character stands, guards and moves, and which attacks follow each other. Any weapon kind can list several styles.
/// To add one, copy a block below: write key poses as text and list the attacks. See docs/ENGINE.md for the channel names.
#[derive(Default)]
#[repr(C)]
pub struct Style {
    pub name: Fin<Str>,
    pub about: Fin<Str>,
    pub ready: Fin<Arr<f64>>,
    pub guard: Fin<Arr<f64>>,
    pub light: Var<Arr<Ref<Attack>>>,
    pub heavy: Var<Arr<Ref<Attack>>>,
    pub sprint: Var<Arr<Ref<Attack>>>,
    pub air: Var<Arr<Ref<Attack>>>,
    pub speed: Var<f64>,
    pub evade: Var<f64>,
    pub dual: Var<bool>,
    pub core: Var<Any>,
    pub core_of: Var<Ref<Solver>>,
}
impl rt::Obj for Style {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 80, name: "engine.combat.Style", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.ready, to);
        rt::cycles::see(&self.guard, to);
        rt::cycles::see(&self.light, to);
        rt::cycles::see(&self.heavy, to);
        rt::cycles::see(&self.sprint, to);
        rt::cycles::see(&self.air, to);
        rt::cycles::see(&self.core, to);
        rt::cycles::see(&self.core_of, to);
    }
}
/// What all of `Style` share.
#[derive(Default)]
pub struct StyleStatics {
    pub ALL: Fin<Map<Str, Ref<Style>>>,
    pub ROLL: Fin<Ref<motion::Clip>>,
    pub SIDESTEP: Fin<Ref<motion::Clip>>,
    pub FLINCH: Fin<Ref<motion::Clip>>,
    pub STAGGER: Fin<Ref<motion::Clip>>,
    pub EAT: Fin<Ref<motion::Clip>>,
    pub PULL: Fin<Ref<motion::Clip>>,
    pub PLACE: Fin<Ref<motion::Clip>>,
    pub MINE: Fin<Ref<motion::Clip>>,
    pub CHOP: Fin<Ref<motion::Clip>>,
    pub DIG: Fin<Ref<motion::Clip>>,
    pub CAST: Fin<Ref<motion::Clip>>,
    pub CASTUP: Fin<Ref<motion::Clip>>,
    pub GRAB: Fin<Ref<motion::Clip>>,
}
static STYLE_STATICS: rt::shared::Statics<StyleStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Style {
    #[inline]
    pub fn st() -> &'static StyleStatics { STYLE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static StyleStatics) {
        Fin::init(&st.ALL, Map::linked());
        {
            let mut s: Ref<Style> = Style::add(&Style::new(&s!("Wayfarer"), &s!("Balanced sword work: wide cuts that end in a leaping blow."),
                &s!("hy=-.075 hyaw=-.30 cyaw=-.16 cpit=.07 fl=.02,0,.20 flw=.05 fr=-.05,0,-.20 frw=-.7 r=-.33,1.05,.22 b=.18,.75,.62 l=.27,1.12,.26 o=.2,.4,1 er=.12 el=.1"), &s!("hy=-.13 r=-.14,1.26,.42 b=.92,.42,-.05 l=.13,1.22,.40 cyaw=.05 er=.3")));
            s.light.set(arr![s.m(&s!("Cleaving cut"), 0.15, 0.27, 0.34, &s!("a_cleave")), s.m(&s!("Returning cut"), 0.11, 0.23, 0.30,
                &s!("a_return")).damage(1.05), s.m(&s!("Rising thrust"), 0.15, 0.26, 0.36, &s!("a_third")).damage(1.15).step(4.2).sever(0.6),
                s.m(&s!("Falling star"), 0.30, 0.42, 0.58, &s!("a_star")).damage(1.7).push(1.8).step(3.4).heavy()]);
            s.heavy.set(arr![s.m(&s!("Whirl"), 0.22, 0.50, 0.62, &s!("a_judge")).damage(1.6).push(1.5).step(1.5).heavy()]);
            s.sprint.set(arr![s.m(&s!("Gale slash"), 0.16, 0.30, 0.40, &s!("a_gale")).damage(1.3).step(7.).push(1.4)]);
            s.air.set(arr![s.a(&s!("Plunge"), 0.12, 9., 9., &arr![s!("0:"), s!(".14: cpit=.25 hpit=.15 r=-.08,1.32,.32 b=0,-.98,.18 l=.08,1.40,.30 lon=.6 fl=.06,.30,.05 fr=-.05,.42,-.20 flp=.4 frp=.9"), s!("9: ")]).damage(1.9).push(1.6).step(0.)]);
            s = Style::add(&Style::new(&s!("Duelist"), &s!("Light on the feet: quick thrusts, long lunges, sideways guard."),
                &s!("hy=-.09 hyaw=-.85 cyaw=-.25 nyaw=.05 fl=.02,0,-.18 flw=1.1 fr=.06,0,.24 frw=-.05 r=-.22,1.18,.42 b=.10,.22,.97 l=.30,1.42,-.30 o=.4,.6,-.2 el=.5 er=.05"), &s!("r=-.16,1.20,.40 b=.45,.86,.1 hz=-.06")));
            s.speed.set(1.12);
            s.evade.set(1.2);
            s.light.set(arr![s.a(&s!("Probe"), 0.10, 0.18, 0.24, &arr![s!("0:"), s!(".07: r=-.24,1.18,.20 b=.05,.10,.99"),
                s!(".13: hyaw=-.6 cyaw=.10 r=-.08,1.32,.76 b=.02,.05,1 hz=.12 fr=.05,0,.40"), s!(".22: r=-.08,1.32,.74"),
                s!(".44: end")]).damage(0.75).step(3.).sever(0.4), s.a(&s!("Riposte"), 0.10, 0.19, 0.26, &arr![s!("0:"),
                s!(".07: r=-.10,1.10,.20 b=-.15,.05,.98"), s!(".13: hyaw=-.5 cyaw=.25 r=-.02,1.08,.80 b=.05,-.08,1 hz=.15 hy=-.14 fr=.05,0,.44"),
                s!(".23: r=-.02,1.08,.78"), s!(".46: end")]).damage(0.8).step(3.).sever(0.4), s.a(&s!("Flick cut"), 0.09, 0.18, 0.26, &arr![s!("0:"),
                s!(".07: r=.10,1.38,.30 b=.7,.6,.2 cyaw=.35"), s!(".14: r=-.30,1.28,.62 b=-.45,.10,.88 cyaw=-.35"), s!(".21: r=-.48,1.18,.36 b=-.95,-.1,.2"),
                s!(".46: end")]).damage(0.85), s.a(&s!("Full lunge"), 0.16, 0.30, 0.44, &arr![s!("0:"),
                s!(".12: hy=-.16 hz=-.10 r=-.26,1.16,.12 b=.02,.04,1 l=.28,1.5,-.2"),
                s!(".21: hyaw=-.35 cyaw=.35 hy=-.32 hz=.34 r=-.04,1.22,.98 b=0,.02,1 l=.42,1.12,-.42 fr=.05,0,.74 fl=.03,0,-.42 flp=.35 cpit=.18"),
                s!(".36: r=-.04,1.22,.96"), s!(".74: end")]).damage(1.7).step(7.).push(1.2).sever(0.6)]);
            s.heavy.set(arr![s.a(&s!("Heartseeker"), 0.34, 0.46, 0.64, &arr![s!("0:"),
                s!(".28: hy=-.22 hz=-.16 hyaw=-1.1 r=-.30,1.38,-.12 b=.06,-.05,1 l=.20,1.36,.42 o=0,0,1"),
                s!(".38: hyaw=-.3 cyaw=.45 hy=-.34 hz=.40 r=-.02,1.28,1.0 b=0,-.03,1 l=.4,1.1,-.45 fr=.05,0,.80 fl=.03,0,-.45 flp=.4 cpit=.2"),
                s!(".56: r=-.02,1.28,.98"), s!("1.0: end")]).damage(2.4).step(9.).sever(0.8).heavy()]);
            s.sprint.set(arr![s.light.peek()[3].clone()]);
            s.air.set(Style::get(&s!("Wayfarer")).air.get());
            s = Style::add(&Style::new(&s!("Tempest"), &s!("Two blades and no pauses: crossing cuts and spins."),
                &s!("hy=-.13 hyaw=0 cpit=.16 fl=.07,0,.14 flw=.3 fr=-.07,0,-.10 frw=-.4 r=-.30,1.10,.28 b=.25,.25,.93 l=.30,1.10,.30 o=-.25,.25,.93 er=.25 el=.25"), &s!("r=-.10,1.28,.42 b=.62,.75,.1 l=.10,1.28,.42 o=-.62,.75,.1")));
            s.speed.set(1.25);
            s.evade.set(1.25);
            s.dual.set(true);
            s.light.set(arr![s.a(&s!("Right fang"), 0.07, 0.16, 0.19, &arr![s!("0:"), s!(".06: cyaw=-.55 r=-.42,1.40,.02 b=-.5,.6,-.3"),
                s!(".12: cyaw=.20 r=-.02,1.22,.58 b=.3,0,.95 hz=.05"), s!(".18: cyaw=.55 r=.30,1.02,.34 b=.95,-.25,.1"), s!(".38: end")]).damage(0.62),
                s.a(&s!("Left fang"), 0.07, 0.16, 0.19, &arr![s!("0:"), s!(".06: cyaw=.55 l=.42,1.40,.02 o=.5,.6,-.3"),
                s!(".12: cyaw=-.20 l=.02,1.22,.58 o=-.3,0,.95 hz=.05"), s!(".18: cyaw=-.55 l=-.30,1.02,.34 o=-.95,-.25,.1"),
                s!(".38: end")]).damage(0.62).limb(attack::Limb::OFFHAND), s.a(&s!("Scissor"), 0.10, 0.20, 0.26, &arr![s!("0:"),
                s!(".09: cpit=-.10 r=-.50,1.35,.05 b=-.8,.4,.2 l=.50,1.35,.05 o=.8,.4,.2"),
                s!(".15: cpit=.25 r=-.02,1.20,.52 b=.35,0,.94 l=.02,1.16,.52 o=-.35,0,.94 hz=.10"),
                s!(".23: r=.24,1.08,.30 b=.95,-.1,-.1 l=-.24,1.04,.30 o=-.95,-.1,-.1"), s!(".46: end")]).damage(1.).step(3.), s.m(&s!("Twin cyclone"), 0.08,
                0.42, 0.50, &s!("a_blades")).damage(1.25).twice(0.26, 0.42)]);
            s.heavy.set(arr![s.light.peek()[3].clone()]);
            s.sprint.set(arr![s.light.peek()[2].clone()]);
            s.air.set(Style::get(&s!("Wayfarer")).air.get());
            s = Style::add(&Style::new(&s!("Colossus"), &s!("Great weapons swung with the whole body. Slow, but nothing stays standing."),
                &s!("hy=-.11 hyaw=-.45 cyaw=-.10 cpit=.10 fl=.05,0,.24 flw=.1 fr=-.08,0,-.24 frw=-.8 r=-.20,1.02,.26 b=-.30,.86,-.30 lon=1 el=.1 er=.2"),
                &s!("r=-.16,1.30,.40 b=.95,.25,.1 hy=-.18")));
            s.speed.set(0.82);
            s.evade.set(0.8);
            s.light.set(arr![s.m(&s!("Felling swing"), 0.30, 0.46, 0.62, &s!("a_fell")).damage(1.).push(1.5).step(2.6), s.a(&s!("Backswing"), 0.26, 0.42, 0.58,
                &arr![s!("0: hyaw=.6 cyaw=.8 r=.40,1.08,.12 b=.72,.05,-.70"), s!(".18: hyaw=.75 cyaw=.9 r=.38,1.20,-.02 b=.60,.30,-.74"),
                s!(".30: hyaw=.1 cyaw=0 r=.02,1.16,.56 b=.15,.05,.98 hz=.10 fl=.05,0,.36"), s!(".40: hyaw=-.6 cyaw=-.7 r=-.48,1.20,.26 b=-.95,.12,.20"),
                s!(".56: hyaw=-.7 cyaw=-.8 r=-.46,1.25,.02 b=-.72,.25,-.64"), s!("1.0: end")]).damage(1.1).push(1.6).step(2.6), s.a(&s!("Earthbreaker"), 0.42,
                0.54, 0.78, &arr![s!("0:"), s!(".30: cpit=-.32 hpit=-.06 hyaw=-.1 cyaw=0 r=-.08,1.88,-.10 b=0,.10,-.99 hy=.03 fl=.04,.12,.30 hz=-.05"),
                s!(".40: cpit=.10 r=-.05,1.72,.36 b=0,.75,.65"), s!(".48: cpit=.62 hpit=.10 hy=-.30 r=-.02,.88,.62 b=0,-.42,.90 fl=.05,0,.42 fr=-.08,0,-.30 frp=.4 hz=.14"), s!(".74: r=-.02,.86,.60 b=0,-.44,.89"), s!("1.25: end")]).damage(1.8).push(2.4).step(3.).heavy()]);
            s.heavy.set(arr![s.m(&s!("Avalanche"), 0.34, 0.86, 1.05, &s!("a_axespin")).damage(1.7).push(2.2).step(2.4).heavy().twice(0.62, 0.88)]);
            s.sprint.set(arr![s.light.peek()[2].clone()]);
            s.air.set(arr![s.a(&s!("Meteor"), 0.16, 9., 9., &arr![s!("0:"), s!(".16: cpit=-.25 r=-.05,1.80,.0 b=0,.3,-.95 fl=.05,.3,.05 fr=-.05,.4,-.15 frp=.8"), s!(".30: cpit=.35 r=-.03,1.20,.58 b=0,-.55,.83"), s!("9:")]).damage(2.4).push(2.6).step(0.)]);
            s = Style::add(&Style::new(&s!("Longreach"), &s!("Spears, staves and scythes: keep them at a distance, sweep when they get close."),
                &s!("hy=-.11 hyaw=-.75 cyaw=-.10 nyaw=.05 fl=.05,0,.26 flw=.0 fr=-.06,0,-.24 frw=-1.0 r=-.22,1.06,-.04 b=.12,.06,.99 lon=1 er=.35 el=.05"),
                &s!("r=-.20,1.20,.30 b=.92,.38,.1")));
            s.speed.set(1.);
            s.light.set(arr![s.a(&s!("Jab"), 0.14, 0.24, 0.32, &arr![s!("0:"), s!(".10: r=-.24,1.10,-.26 b=.10,.04,.99 cyaw=-.30 hz=-.05"),
                s!(".18: hyaw=-.35 cyaw=.20 r=-.10,1.16,.44 b=.06,.04,1 hz=.14 fl=.05,0,.42"), s!(".28: r=-.10,1.16,.42"),
                s!(".54: end")]).damage(0.9).step(3.).sever(0.5), s.a(&s!("High jab"), 0.13, 0.23, 0.32, &arr![s!("0:"),
                s!(".10: r=-.24,1.24,-.24 b=.08,.12,.99 cyaw=-.35"), s!(".17: hyaw=-.3 cyaw=.25 r=-.08,1.36,.46 b=.04,.06,1 hz=.16 fl=.05,0,.44"),
                s!(".27: r=-.08,1.36,.44"), s!(".54: end")]).damage(0.95).step(3.).sever(0.5), s.a(&s!("Low sweep"), 0.20, 0.38, 0.48, &arr![s!("0:"),
                s!(".15: hyaw=-1.1 cyaw=-.55 r=-.36,.98,-.05 b=-.75,-.30,.55 hy=-.24"), s!(".27: hyaw=-.1 cyaw=.05 r=-.10,.92,.36 b=0,-.40,.92 hy=-.28"),
                s!(".38: hyaw=.5 cyaw=.5 r=.16,.95,.26 b=.92,-.30,.2"), s!(".76: end")]).damage(1.1).push(1.5).step(1.5)]);
            s.heavy.set(arr![s.a(&s!("Skyfall sweep"), 0.32, 0.56, 0.74, &arr![s!("0:"), s!(".24: hyaw=-.9 cyaw=-.5 r=-.24,1.72,-.10 b=-.55,.25,-.80 hy=-.05"),
                s!(".40: hyaw=.1 cyaw=.1 r=-.06,1.42,.40 b=.0,.15,.99 hy=-.2 fl=.05,0,.44"), s!(".54: hyaw=.7 cyaw=.6 r=.25,.98,.24 b=.9,-.38,.1 hy=-.26"),
                s!("1.1: end")]).damage(1.8).push(1.8).step(3.).heavy()]);
            s.sprint.set(arr![Attack::new(&s!("Charge"), &s.light.peek()[0].clip, 0.12, 0.30, 0.40).damage(1.5).step(8.).push(1.6)]);
            s.air.set(Style::get(&s!("Wayfarer")).air.get());
            s = Style::add(&Style::new(&s!("Ravager"), &s!("One-handed axes and maces: brutal chops with the shield arm out."),
                &s!("hy=-.10 hyaw=-.40 cyaw=-.15 cpit=.12 fl=.05,0,.20 flw=.1 fr=-.07,0,-.22 frw=-.8 r=-.36,1.18,.12 b=.05,.92,.20 l=.24,1.16,.34 o=0,.6,.7 er=.3 el=.3"), &s!("l=.06,1.30,.44 r=-.34,1.10,.10 hy=-.15 cyaw=-.35")));
            s.speed.set(0.95);
            s.light.set(arr![s.m(&s!("Hack"), 0.18, 0.30, 0.38, &s!("a_hack")).damage(1.1).sever(1.4), s.m(&s!("Cross chop"), 0.16, 0.28, 0.36,
                &s!("a_cross")).damage(1.15).sever(1.4), s.a(&s!("Skullsplitter"), 0.30, 0.42, 0.56, &arr![s!("0:"),
                s!(".20: hy=.02 cpit=-.25 r=-.12,1.86,-.10 b=0,.20,-.97 l=.05,1.78,-.02 lon=.8"),
                s!(".34: hy=-.27 cpit=.52 r=-.03,1.0,.62 b=0,-.20,.97 lon=.9 fl=.05,0,.38 frp=.4 hz=.12"), s!(".52: r=-.03,.94,.58"),
                s!(".92: end")]).damage(1.75).push(1.7).sever(1.8).step(3.).heavy()]);
            s.heavy.set(arr![s.light.peek()[2].clone()]);
            s.sprint.set(arr![Attack::new(&s!("Bull rush"), &s.light.peek()[0].clip, 0.14, 0.32, 0.42).damage(1.5).step(7.5).push(2.)]);
            s.air.set(Style::get(&s!("Wayfarer")).air.get());
            s = Style::add(&Style::new(&s!("Brawler"), &s!("Bare fists: jabs, hooks and an uppercut that lifts."),
                &s!("hy=-.10 hyaw=-.45 cyaw=-.10 cpit=.14 fl=.04,0,.18 flw=.0 fr=-.05,0,-.20 frw=-.8 r=-.16,1.34,.24 l=.12,1.38,.36 b=0,.9,.4 o=0,.9,.4 er=.1 el=.1"), &s!("r=-.09,1.50,.24 l=.09,1.50,.26 cpit=.24 hy=-.15")));
            s.speed.set(1.15);
            s.evade.set(1.15);
            s.light.set(arr![s.m(&s!("Jab"), 0.06, 0.13, 0.16, &s!("p_jab")).damage(0.55).limb(attack::Limb::FIST_L), s.m(&s!("Cross"), 0.09, 0.17, 0.22,
                &s!("p_cross")).damage(0.8).limb(attack::Limb::FIST_R).step(3.), s.m(&s!("Hook"), 0.11, 0.20, 0.26,
                &s!("p_hook")).damage(0.95).limb(attack::Limb::FIST_L).push(1.3), s.m(&s!("Uppercut"), 0.16, 0.26, 0.38,
                &s!("p_upper")).damage(1.4).limb(attack::Limb::FIST_R).push(1.4).lift(5.).step(3.)]);
            s.heavy.set(arr![s.a(&s!("Hammer fist"), 0.26, 0.38, 0.54, &arr![s!("0:"), s!(".20: cpit=-.25 r=-.08,1.88,-.05 l=.08,1.88,-.05 hy=.02"),
                s!(".31: cpit=.55 r=-.05,1.02,.56 l=.05,1.02,.56 hy=-.26 hz=.10 fl=.05,0,.34"), s!(".48: r=-.05,.96,.52 l=.05,.96,.52"),
                s!(".84: end")]).damage(1.8).limb(attack::Limb::FIST_R).push(2.).heavy()]);
            s.sprint.set(arr![Attack::new(&s!("Flying cross"), &s.light.peek()[1].clip, 0.08, 0.20,
                0.30).damage(1.4).limb(attack::Limb::FIST_R).step(8.).push(1.8)]);
            s.air.set(arr![s.a(&s!("Drop kick"), 0.10, 9., 9., &arr![s!("0:"), s!(".14: hpit=-.45 cpit=.30 fl=.05,.42,.62 fr=-.05,.20,-.10 flp=-.5 frp=.8 r=-.45,1.2,-.1 l=.45,1.2,-.1"), s!("9:")]).damage(1.4).limb(attack::Limb::FOOT_L).push(1.8).step(0.)]);
            s = Style::add(&Style::new(&s!("Crane"), &s!("Open-handed kicking art: snaps, roundhouses and a spinning heel."),
                &s!("hy=-.06 hyaw=-.60 cyaw=-.05 fl=.03,0,.16 flw=.05 fr=-.04,0,-.18 frw=-1.0 flp=.2 r=-.22,1.22,.20 l=.14,1.36,.42 b=0,.5,.8 o=0,.6,.8 er=.4 el=.2"), &s!("r=-.05,1.36,.34 l=.12,1.24,.42 hz=-.06")));
            s.speed.set(1.1);
            s.evade.set(1.3);
            s.light.set(arr![s.a(&s!("Snap kick"), 0.12, 0.21, 0.27, &arr![s!("0:"), s!(".08: fr=.0,.42,.18 frp=.9 hz=-.03 cpit=-.05"),
                s!(".15: fr=.06,.78,.80 frp=.1 hpit=-.18 cpit=.10 hz=.04 l=.32,1.30,.20 r=-.40,1.10,-.05"), s!(".22: fr=.04,.50,.35 frp=.8"),
                s!(".44: end")]).damage(0.85).limb(attack::Limb::FOOT_R).push(1.2), s.m(&s!("Roundhouse"), 0.15, 0.28, 0.38,
                &s!("k_round")).damage(1.15).limb(attack::Limb::FOOT_R).push(1.6).step(2.4), s.a(&s!("Palm strike"), 0.10, 0.19, 0.25, &arr![s!("0:"),
                s!(".07: cyaw=.35 l=.18,1.25,.12"), s!(".13: hyaw=-.75 cyaw=-.45 l=.02,1.40,.76 o=0,1,.1 hz=.13 fl=.03,0,.34"), s!(".20: l=.02,1.40,.74"),
                s!(".42: end")]).damage(0.9).limb(attack::Limb::FIST_L).push(1.8), s.m(&s!("Spinning heel"), 0.23, 0.40, 0.52,
                &s!("k_spin")).damage(1.7).limb(attack::Limb::FOOT_L).push(2.2).step(3.).lift(2.)]);
            s.heavy.set(arr![s.m(&s!("Axe kick"), 0.18, 0.34, 0.48, &s!("k_high")).damage(1.9).limb(attack::Limb::FOOT_L).push(1.7).heavy()]);
            s.sprint.set(arr![s.m(&s!("Flying side kick"), 0.12, 0.30, 0.44, &s!("k_fly")).damage(1.5).limb(attack::Limb::FOOT_L).step(8.5).push(2.2)]);
            s.air.set(Style::get(&s!("Brawler")).air.get());
            s = Style::add(&Style::new(&s!("Gunslinger"), &s!("One hand on the trigger, feet always moving."),
                &s!("hy=-.05 hyaw=-.55 cyaw=-.05 fl=.02,0,.14 fr=-.04,0,-.16 frw=-.9 r=-.12,1.40,.56 b=0,0,1 l=.26,1.02,.12 er=.1"),
                &s!("r=-.14,1.30,.30 b=.5,.8,.3")));
            s.light.set(Style::get(&s!("Brawler")).light.get());
            s.heavy.set(arr![s.a(&s!("Pistol whip"), 0.14, 0.24, 0.32, &arr![s!("0:"), s!(".10: cyaw=-.5 r=-.36,1.6,.0 b=0,.8,-.5"),
                s!(".18: cyaw=.3 r=.0,1.25,.6 b=.3,.1,.9 hz=.08"), s!(".5: end")]).damage(0.9)]);
            s.sprint.set(s.heavy.get());
            s.air.set(Style::get(&s!("Brawler")).air.get());
            s.evade.set(1.2);
            s = Style::add(&Style::new(&s!("Marksman"), &s!("Stock to the shoulder, both hands steady."),
                &s!("hy=-.07 hyaw=-.70 cyaw=.05 cpit=.06 fl=.04,0,.20 fr=-.05,0,-.20 frw=-1.0 r=-.12,1.34,.24 b=0,0,1 lon=1 er=.45 el=-.05"),
                &s!("r=-.14,1.20,.26 b=.7,.7,.1")));
            s.light.set(Style::get(&s!("Brawler")).light.get());
            s.heavy.set(arr![s.a(&s!("Stock strike"), 0.16, 0.26, 0.36, &arr![s!("0:"), s!(".12: cyaw=-.4 r=-.26,1.26,.05 b=.5,.75,.2"),
                s!(".20: cyaw=.35 r=.02,1.30,.52 b=.85,.45,.0 hz=.10"), s!(".56: end")]).damage(1.).push(1.6)]);
            s.sprint.set(s.heavy.get());
            s.air.set(Style::get(&s!("Brawler")).air.get());
            let great: Ref<Style> = Style::get(&s!("Colossus"));
            let pole: Ref<Style> = Style::get(&s!("Longreach"));
            let axe: Ref<Style> = Style::get(&s!("Ravager"));
            s = Style::school(&s!("Stonehook"), &s!("A compact overhead pick strike and a cross chop."), &axe, 0.98);
            s.light.set(arr![axe.light.peek()[2].clone(), axe.light.peek()[1].clone()]);
            s.heavy.set(arr![great.light.peek()[2].clone()]);
            s = Style::school(&s!("Quake"), &s!("Drive the hammer straight down and brace for the impact."), &great, 0.91);
            let slam: Ref<Attack> = s.a(&s!("Fault line"), 0.32, 0.52, 0.75, &arr![s!("0:"), s!(".18: hy=.02 cpit=-.2 r=-.12,1.76,.15 b=0,.95,-.3"),
                s!(".30: r=-.04,1.87,.02 b=0,.25,-.97 cpit=-.3"), s!(".39: hy=-.12 r=-.02,1.26,.56 b=0,.1,1 cpit=.28"),
                s!(".49: hy=-.32 cpit=.63 r=-.03,.67,.51 b=0,-.54,.84 hz=.16 fl=.06,0,.35"), s!(".67: hy=-.28 cpit=.52 r=-.03,.72,.48 b=0,-.5,.86"),
                s!("1.08: end")]).heavy().damage(2.05).push(2.65).step(2.);
            s.light.set(arr![great.light.peek()[2].clone(), great.light.peek()[1].clone(), slam.clone()]);
            s.heavy.set(arr![slam.clone()]);
            s = Style::school(&s!("Timberfall"), &s!("A diagonal cleave followed by a returning hook."), &great, 0.89);
            s.light.set(arr![great.light.peek()[0].clone(), great.light.peek()[2].clone(), great.light.peek()[1].clone()]);
            s.heavy.set(arr![s.a(&s!("Split oak"), 0.26, 0.51, 0.67, &arr![s!("0:"), s!(".22: hyaw=-.96 r=-.39,1.68,.02 b=-.62,.72,-.3"),
                s!(".36: hyaw=0 cpit=.21 r=-.06,1.17,.53 b=.08,-.20,.97 hz=.13"), s!(".49: hyaw=.83 r=.29,.69,.34 b=.82,-.54,.19 hy=-.23 cpit=.36"),
                s!(".99: end")]).heavy().damage(1.95).sever(2.).push(1.8).step(3.)]);
            s = Style::school(&s!("Iron guard"), &s!("Short rising mace blows and a shield-side counter."), &axe, 0.99);
            let rise: Ref<Attack> = s.a(&s!("Chin breaker"), 0.13, 0.32, 0.45, &arr![s!("0:"), s!(".10: hy=-.23 r=-.4,.77,.18 b=-.3,-.85,.4"),
                s!(".21: r=-.19,1.03,.57 b=.06,.08,1 hz=.1"), s!(".30: r=-.14,1.53,.44 b=.12,.9,.41 cpit=-.19"),
                s!(".68: end")]).damage(1.12).push(1.6).step(2.);
            s.light.set(arr![rise.clone(), axe.light.peek()[1].clone(), axe.light.peek()[0].clone()]);
            s.heavy.set(arr![axe.light.peek()[2].clone()]);
            s = Style::school(&s!("Orbit"), &s!("Wind the flail high and whip the weight across the guard."), &axe, 0.94);
            let whip: Ref<Attack> = s.a(&s!("Roundhouse"), 0.23, 0.47, 0.55, &arr![s!("0:"), s!(".10: r=-.42,1.61,.14 b=-.95,.26,0"),
                s!(".19: r=-.26,1.76,.05 b=.42,.4,-.81 cyaw=-.69"), s!(".28: r=-.52,1.46,.23 b=-.96,.05,.18"), s!(".36: r=-.06,1.22,.54 b=.20,-.28,.94"),
                s!(".46: r=.31,1.07,.37 b=.9,-.38,.2 cyaw=.67"), s!(".83: end")]).damage(1.36).push(1.7).step(2.);
            s.light.set(arr![whip.clone(), axe.light.peek()[1].clone()]);
            s.heavy.set(arr![whip.clone(), axe.light.peek()[2].clone()]);
            s = Style::school(&s!("Spade"), &s!("A low scoop and a short thrust with the flat of the blade."), &pole, 0.97);
            s.light.set(arr![rise.clone(), pole.light.peek()[0].clone()]);
            s.heavy.set(arr![pole.light.peek()[2].clone()]);
            s = Style::school(&s!("Willow"), &s!("Fast staff sweeps, a jab and a rising strike."), &pole, 1.13);
            s.light.set(arr![pole.light.peek()[2].clone(), pole.light.peek()[0].clone(), rise.clone()]);
            s.heavy.set(arr![pole.heavy.peek()[0].clone(), great.light.peek()[1].clone()]);
            s = Style::school(&s!("Reaper"), &s!("Wide scythe hooks pull back across the knees."), &pole, 0.97);
            let reap: Ref<Attack> = s.a(&s!("Harvest"), 0.18, 0.44, 0.55, &arr![s!("0:"), s!(".14: hyaw=1.1 cyaw=.37 r=.26,1.26,.36 b=.88,-.1,.45"),
                s!(".31: hyaw=.08 r=-.02,.94,.52 b=.02,-.39,.91 hy=-.18"), s!(".42: hyaw=-.95 cyaw=-.5 r=-.42,.88,.05 b=-.88,-.3,.4"),
                s!(".88: end")]).sever(1.6).damage(1.24).step(2.);
            s.light.set(arr![reap.clone(), pole.light.peek()[2].clone()]);
            s.heavy.set(arr![great.heavy.peek()[0].clone()]);
            s = Style::school(&s!("Vanguard"), &s!("Halberd thrusts lead into a hooking slash and an overhead chop."), &pole, 0.96);
            s.light.set(arr![pole.light.peek()[1].clone(), reap.clone(), great.light.peek()[2].clone()]);
            s.heavy.set(arr![great.light.peek()[2].clone(), pole.heavy.peek()[0].clone()]);
            s = Style::school(&s!("Breach"), &s!("Brace the scattergun low and shove with the stock."), &Style::get(&s!("Marksman")), 0.95);
            s.ready.set(Motion::RY, 1.15);
            s.ready.set(Motion::HY, -0.14);
            s.heavy.set(arr![s.a(&s!("Door knocker"), 0.14, 0.28, 0.37, &arr![s!("0:"), s!(".11: r=-.23,1.13,.02 b=.94,.3,.15"),
                s!(".21: r=-.12,1.19,.53 b=.97,.15,.14 hz=.16 cpit=.18"), s!(".59: end")]).damage(1.2).push(2.15).step(3.)]);
        }
        Fin::init(&st.ROLL, motion::Clip::new(&Motion::rest(), &arr![s!("0:"), s!(".07: hy=-.34 hpit=.7 cpit=.7 tuck=.7 npit=.4"),
            s!(".20: hy=-.60 hpit=3.0 cpit=.95 tuck=1"), s!(".34: hy=-.56 hpit=5.2 tuck=1"), s!(".45: hy=-.30 hpit=6.283 cpit=.5 tuck=.35"),
            s!(".60: hy=0 hpit=6.283 cpit=0 tuck=0")]));
        Fin::init(&st.SIDESTEP, motion::Clip::new(&Motion::rest(), &arr![s!("0:"), s!(".08: hy=-.16 crol=.25 hrol=.12 fl=.20,.10,0 fr=-.02,.05,0"),
            s!(".18: hy=-.05 fl=.10,.14,0 fr=-.15,.12,0"), s!(".30: hy=-.17 fl=.10,0,.05 fr=-.10,0,-.05 crol=-.1"), s!(".42: end")]));
        Fin::init(&st.FLINCH, Moves::of(&s!("flinch")));
        Fin::init(&st.STAGGER, Moves::of(&s!("stagger")));
        Fin::init(&st.EAT, motion::Clip::new(&Motion::rest(), &arr![s!("0:"), s!(".15: r=-.05,1.45,.20 b=.2,.8,.3 rs=pinch er=.2 npit=.12"),
            s!(".32: r=-.07,1.41,.22"), s!(".48: r=-.05,1.45,.20"), s!(".64: r=-.07,1.41,.22"), s!(".9: end")]));
        Fin::init(&st.PULL, motion::Clip::new(&Motion::rest(), &arr![s!("0: l=.22,1.62,.34 r=-.22,1.62,.34 ls=claw rs=claw el=.25 er=.25 npit=-.3 fl=.08,.30,.18 fr=-.08,.14,.18 flp=-.3 frp=-.3"), s!(".16: l=.23,1.34,.38 r=-.23,1.34,.38 lf=-.1,0,1 rf=.1,0,1 lp=0,-1,0 rp=0,-1,0 ls=open rs=open cpit=.12 npit=-.15 fl=.09,.12,.12 fr=-.09,.34,.20"), s!(".34: l=.25,.86,.30 r=-.25,.86,.30 lf=-.1,0,1 rf=.1,0,1 lp=0,-1,0 rp=0,-1,0 el=.5 er=.5 cpit=.50 hpit=.12 hy=-.08 hz=-.08 npit=-.25 fr=-.12,.42,.34 fl=.09,.02,-.10 flp=.5"), s!(".50: l=.27,.66,.34 r=-.22,.80,.30 lf=-.1,0,1 lp=0,-1,0 ls=open cpit=.46 hpit=.10 hy=-.26 hz=.02 fr=-.10,.0,.26 fl=.10,.22,-.26 flp=.7"), s!(".72: end")]));
        Fin::init(&st.PLACE, motion::Clip::new(&Motion::rest(), &arr![s!("0: rs=hold"), s!(".07: rs=open r=-.10,1.18,.62 b=0,.2,1 cyaw=.25 cpit=.10"),
            s!(".24: end")]));
        Fin::init(&st.MINE, motion::Clip::new(&Motion::rest(), &arr![s!("0: hy=-.05 r=-.22,1.10,.26 b=0,.8,.5 lon=.8 cyaw=-.1"),
            s!(".14: cyaw=-.45 cpit=-.12 r=-.20,1.66,.0 b=-.1,.72,-.68 lon=1 hy=-.02"),
            s!(".27: cyaw=.10 cpit=.30 r=-.06,1.16,.52 b=.05,-.05,1 lon=1 hy=-.10 hz=.04"), s!(".33: r=-.07,1.20,.50 b=.05,.05,1"),
            s!(".52: hy=-.05 cyaw=-.1 cpit=0 r=-.22,1.10,.26 b=0,.8,.5 lon=.8 hz=0")]));
        Fin::init(&st.CHOP, motion::Clip::new(&Motion::rest(), &arr![s!("0: hy=-.07 r=-.20,1.10,.28 b=0,.7,.6 lon=.8 fl=.05,0,.12 fr=-.06,0,-.12"),
            s!(".15: cyaw=-.80 hyaw=-.30 r=-.36,1.32,-.08 b=-.65,.45,-.55 lon=1"), s!(".28: cyaw=.15 hyaw=.10 r=-.05,1.18,.54 b=.10,.0,1 hz=.05 hy=-.12"),
            s!(".34: r=-.07,1.19,.52"), s!(".56: hyaw=0 cyaw=0 r=-.20,1.10,.28 b=0,.7,.6 lon=.8 hz=0 hy=-.07")]));
        Fin::init(&st.DIG, motion::Clip::new(&Motion::rest(), &arr![s!("0: r=-.16,1.05,.20 b=.1,-.7,.7 lon=1 hy=-.06"),
            s!(".14: r=-.18,1.24,.12 b=.1,-.75,.62 hy=-.02"), s!(".26: r=-.12,.80,.38 b=.05,-.85,.5 cpit=.40 hy=-.18"),
            s!(".40: r=-.20,1.10,.30 b=.25,-.15,.95 cpit=.1 cyaw=-.3"), s!(".60: r=-.16,1.05,.20 b=.1,-.7,.7 cyaw=0 cpit=0 hy=-.06")]));
        Fin::init(&st.CAST, Moves::of(&s!("c_push")));
        Fin::init(&st.CASTUP, Moves::of(&s!("c_slam")));
        Fin::init(&st.GRAB, motion::Clip::new(&Motion::rest(), &arr![s!("0:"), s!(".08: rs=open"),
            s!(".16: hy=-.30 cpit=.55 r=-.12,.62,.38 rf=.05,-.75,.65 rp=.35,-.5,-.6 rs=claw"), s!(".22: rs=fist"), s!(".40: end")]));
    }
    pub fn new(n: &Str, a: &Str, ready: &Str, guard: &Str) -> Ref<Style> {
        let it = Ref::<Style>::alloc(); it.construct(n, a, ready, guard); it
    }
    pub fn construct(&self, n: &Str, a: &Str, ready: &Str, guard: &Str) {
        self.speed.set(1.);
        self.evade.set(1.);
        Fin::init(&self.name, n.clone());
        Fin::init(&self.about, a.clone());
        Fin::init(&self.ready, Motion::parse(&Motion::rest(), ready));
        Fin::init(&self.guard, Motion::parse(&self.ready, guard));
    }
    pub fn c(&self, l: &Arr<Str>) -> Ref<motion::Clip> { motion::Clip::new(&self.ready, l) }
    /// A recorded move (see engine.anim.Moves).
    pub fn m(&self, n: &Str, f: f64, t: f64, c: f64, move_: &Str) -> Ref<Attack> { Attack::new(n, &Moves::of(move_), f, t, c) }
    pub fn a(&self, n: &Str, f: f64, t: f64, c: f64, l: &Arr<Str>) -> Ref<Attack> { Attack::new(n, &self.c(l), f, t, c) }
    /// This style as the solver knows it, or null.
    pub fn core(&self, o: &Ref<Solver>) -> Any {
        if self.core_of.get() == *o { return self.core.get(); }
        let sets: Arr<Arr<Ref<Attack>>> = arr![self.light.get(), self.heavy.get(), self.sprint.get(), self.air.get()];
        let many: Arr<i32> = Arr::<i32>::new(4);
        let l: List<Ref<Attack>> = List::new();
        for i in 0..4 {
            if !sets[i].is_null() {
                many.set(i, sets[i].len());
                l.add_all(&List::of_arr(&sets[i].clone()));
            }
        }
        let clips: Arr<Any> = Arr::<Any>::new(l.size());
        let n: Arr<f64> = Arr::<f64>::new(l.size() * 5);
        for i in 0..clips.len() {
            let a: Ref<Attack> = l.get(i);
            clips.set(i, o.of(&a.clip));
            n.set(i * 5, a.to.get());
            n.set(i * 5 + 1, a.cancel.get());
            n.set(i * 5 + 2, a.stamina.get());
            n.set(i * 5 + 3, (if a.heavy.get() { 1 } else { 0 }) as f64);
            n.set(i * 5 + 4, (if a.limb.get() == attack::Limb::FOOT_L || a.limb.get() == attack::Limb::FOOT_R { 1 } else { 0 }) as f64);
        }
        self.core.set(o.style(&self.ready, &self.guard, self.speed.get(), &many, &clips, &n));
        self.core_of.set(o.clone());
        self.core.get()
    }
    pub fn get(n: &Str) -> Ref<Style> {
        let s: Ref<Style> = Style::st().ALL.get(n);
        if s.is_null() { Ex::text(ExKind::IllegalArgument, &cat!("no fighting style ", n)).throw(); }
        s
    }
    pub fn all() -> List<Ref<Style>> { Style::st().ALL.values() }
    pub fn add(s: &Ref<Style>) -> Ref<Style> {
        Style::st().ALL.put_quiet(s.name.clone(), s.clone());
        s.clone()
    }
    /// Whole-body moves every style shares.
    pub fn school(name: &Str, about: &Str, base: &Ref<Style>, speed: f64) -> Ref<Style> {
        let s: Ref<Style> = Style::add(&Style::new(name, about, &s!(""), &s!("")));
        base.ready.copy_to(0, &s.ready, 0, s.ready.len());
        base.guard.copy_to(0, &s.guard, 0, s.guard.len());
        s.light.set(base.light.get());
        s.heavy.set(base.heavy.get());
        s.sprint.set(base.sprint.get());
        s.air.set(base.air.get());
        s.speed.set(speed);
        s.evade.set(base.evade.get());
        s
    }
}

