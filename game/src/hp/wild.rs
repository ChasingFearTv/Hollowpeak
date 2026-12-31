#[allow(unused_imports)]
use crate::prelude::*;

/// What makes every species move, sound and fight like itself: jaws that open for bites, cries, yawns and meals; heads that follow what
/// the creature is interested in; its own stance and gait; small habits while nothing happens; and blows and powers of its own.
pub struct Wild;
/// What all of `Wild` share.
#[derive(Default)]
pub struct WildStatics {
    pub PLAIN: Fin<Ref<Gait>>,
    pub RAKE: Fin<Ref<motion::Clip>>,
    pub BUTT: Fin<Ref<motion::Clip>>,
    pub STAMP: Fin<Ref<motion::Clip>>,
    pub SLAM: Fin<Ref<motion::Clip>>,
    pub LUNGE: Fin<Ref<motion::Clip>>,
    pub WHIP: Fin<Ref<motion::Clip>>,
    pub BUFFET: Fin<Ref<motion::Clip>>,
    pub ROAR: Fin<Ref<motion::Clip>>,
}
static WILD_STATICS: rt::shared::Statics<WildStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Wild {
    pub const BITE: i32 = 0;
    pub const RAM: i32 = 1;
    pub const STOMP: i32 = 2;
    pub const CLAW: i32 = 3;
    pub const TAIL: i32 = 4;
    pub const SHAKE: i32 = 5;
    pub const CALL: i32 = 7;
    pub const FANGS: i32 = 8;
    #[inline]
    pub fn st() -> &'static WildStatics { WILD_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static WildStatics) {
        Fin::init(&st.PLAIN, Gait::new(0., 1., 1., 0., 0.));
        Fin::init(&st.RAKE, Wild::clip(&arr![s!("0:"), s!(".24: cyaw=-.75 cpit=-.12 r=-.50,1.62,-.10 l=.25,1.15,.35 hyaw=-.3 hz=-.05"),
            s!(".34: cyaw=.55 cpit=.35 r=.16,.95,.62 hyaw=.25 hz=.16"), s!(".46: cyaw=.75 cpit=.02 l=.50,1.62,-.05 r=-.05,.95,.35"),
            s!(".56: cyaw=-.55 cpit=.38 l=-.16,.92,.62 hyaw=-.25 hz=.22"), s!(".90: end")]));
        Fin::init(&st.BUTT, Wild::clip(&arr![s!("0:"), s!(".28: cpit=-.38 npit=-.45 hz=-.14 r=-.42,1.05,-.22 l=.42,1.05,-.22"),
            s!(".38: cpit=.72 npit=.35 hz=.30 hy=-.08"), s!(".50: cpit=.40 npit=-.1 hz=.20"), s!(".85: end")]));
        Fin::init(&st.STAMP, Wild::clip(&arr![s!("0:"), s!(".34: fr=-.14,.62,.22 cpit=-.16 r=-.62,1.35,.02 l=.62,1.35,.02 hrol=.08"),
            s!(".44: fr=-.14,0,.24 cpit=.38 hy=-.16 r=-.48,.8,.2 l=.48,.8,.2 hrol=0"), s!(".58: hy=-.10"), s!(".95: end")]));
        Fin::init(&st.SLAM, Wild::clip(&arr![s!("0:"), s!(".36: cpit=-.35 npit=-.2 r=-.16,1.98,-.04 l=.16,1.98,-.04 hy=.02"),
            s!(".47: cpit=.80 npit=-.3 r=-.15,.42,.62 l=.15,.42,.62 hy=-.24 hz=.12"), s!(".62: hy=-.22"), s!("1.0: end")]));
        Fin::init(&st.LUNGE, Wild::clip(&arr![s!("0:"), s!(".24: cpit=-.20 npit=-.35 hy=-.14 hz=-.12 r=-.40,1.15,.05 l=.40,1.15,.05"),
            s!(".34: cpit=.62 npit=-.45 hz=.36 hy=-.10 r=-.26,1.2,.5 l=.26,1.2,.5"), s!(".44: cpit=.45 npit=-.15 nyaw=.35"), s!(".54: nyaw=-.35"),
            s!(".64: nyaw=.2"), s!(".92: end")]));
        Fin::init(&st.WHIP, Wild::clip(&arr![s!("0:"), s!(".16: hy=-.10 cyaw=-.40 cpit=.10 r=-.46,1.15,.16 l=.46,1.15,.16"),
            s!(".38: hy=-.13 cpit=.24 cyaw=.25 npit=-.15 r=-.60,1.22,.02 l=.60,1.22,.02"), s!(".60: hy=-.06 cpit=.10 cyaw=.08"), s!(".88: end")]));
        Fin::init(&st.BUFFET, Wild::clip(&arr![s!("0:"), s!(".30: cpit=-.25 r=-.62,1.62,-.30 l=.62,1.62,-.30 hy=-.08"),
            s!(".42: cpit=.35 r=-.18,1.15,.62 l=.18,1.15,.62 hz=.10"), s!(".90: end")]));
        Fin::init(&st.ROAR, Wild::clip(&arr![s!("0:"), s!(".25: cpit=.25 hy=-.10 r=-.30,.9,.2 l=.30,.9,.2 npit=.2"),
            s!(".50: cpit=-.28 npit=-.45 r=-.66,1.15,-.10 l=.66,1.15,-.10 hy=0"), s!("1.15: cpit=-.25 npit=-.40"), s!("1.5: end")]));
    }
    pub fn gait(k: actor::Kind) -> Ref<Gait> {
        match k {
            actor::Kind::CAT => { Gait::new(0.05, 0.55, 1.2, 0.16, 0.10) }
            actor::Kind::LYNX => { Gait::new(0.04, 0.6, 1.1, 0.12, 0.08) }
            actor::Kind::WOLF => { Gait::new(0.02, 1.2, 1., 0.20, 0.03) }
            actor::Kind::HOUND => { Gait::new(0.05, 1.5, 1.4, 0.26, 0.04) }
            actor::Kind::BEAR => { Gait::new(0., 1.1, 3.4, 0.16, 0.05) }
            actor::Kind::BOAR | actor::Kind::BARROW => { Gait::new(0., 1.7, 1.2, 0.16, 0.) }
            actor::Kind::GATOR => { Gait::new(0.10, 0.2, 1.6, -0.05, 0.26) }
            actor::Kind::BASILISK => { Gait::new(0.08, 0.3, 1.8, 0., 0.24) }
            actor::Kind::TOAD => { Gait::new(0.08, 5., 0.6, -0.05, 0.) }
            actor::Kind::HYDRA => { Gait::new(0., 0.8, 2.2, 0., 0.12) }
            actor::Kind::MANTICORE => { Gait::new(0.03, 0.7, 1.5, 0.08, 0.08) }
            actor::Kind::COW => { Gait::new(0., 0.8, 2.2, 0.10, 0.) }
            actor::Kind::DEER => { Gait::new(0., 1.6, 0.7, -0.16, 0.) }
            actor::Kind::HORSE => { Gait::new(0., 1.3, 0.8, -0.08, 0.) }
            actor::Kind::CAMEL => { Gait::new(0., 1.2, 3., -0.05, 0.) }
            actor::Kind::DONKEY => { Gait::new(0., 1.3, 1., 0.10, 0.) }
            actor::Kind::PIG => { Gait::new(0., 1.4, 1.8, 0.10, 0.) }
            actor::Kind::SHEEP => { Gait::new(0., 1.6, 1., 0., 0.) }
            actor::Kind::RABBIT => { Gait::new(0.02, 3., 0.4, 0., 0.) }
            actor::Kind::DRAGON => { Gait::new(0., 0.7, 1.6, 0., 0.05) }
            actor::Kind::GARGOYLE => { Gait::new(0.10, 0.8, 2., 0.1, 0.03) }
            _ => { Wild::st().PLAIN.clone() }
        }
    }
    // ------------------------------------------------------------ alive every moment
    /// After the walk has been worked out: jaws, eyes and head, breath.
    pub fn live(a: &Ref<Actor>, dt: f64) {
        let mut z: Ref<Mob> = Default::default();
        if a.bind_to(&mut z) && z.lizard() >= 0 { Lizard::live(&z, dt); }
        let mut z: Ref<Mob> = Default::default();
        let scaly: bool = a.bind_to(&mut z) && z.lizard() >= 0;
        if a.kind.get() == actor::Kind::HERO || a.kind.get() == actor::Kind::FOLK && !scaly { return; }
        let r: Ref<Rig> = a.model.peek().rig.get();
        let mut z: Ref<Fiend> = Default::default();
        let mut s: Ref<Mob> = Default::default();
        let nap: bool = a.bind_to(&mut z) && (z.asleep.get() || z.stone.get()) || a.bind_to(&mut s) && s.sunk() > 0.5;
        let mut x: Ref<Mob> = Default::default();
        let b: Ref<Mob> = if a.bind_to(&mut x) { x.clone() } else { Ref::NULL };
        let t: f64 = a.age() + a.phase();
        // the head turns to what matters
        let mut want: f64 = 0.;
        let mut up: f64 = 0.;
        let mut o: Ref<Actor> = if b.is_null() || nap { Ref::NULL } else { b.target() };
        if o.is_null() && !nap && !b.is_null() && a.dist(&a.g.player.peek().a) < 9. && !a.g.player.peek().a.dead()
            && (t * 0.37).sin() > -0.35 { o = a.g.player.peek().a.clone(); }
        if !o.is_null() && o != *a {
            let e: Arr<f64> = o.eye();
            let dx: f64 = e[0] - a.m.x();
            let dz: f64 = e[2] - a.m.z();
            let l: f64 = hypot(dx, dz);
            let y: f64 = Actor::wrap(dx.atan2(dz) - a.yaw());
            if y.abs() < 2.1 {
                want = max(-0.95, min(0.95, y));
                up = max(-0.6, min(0.7, (e[1] - a.m.y() - a.m.h() * 0.85).atan2(max(0.6, l))));
            }
        }
        let k: f64 = min(1., dt * (if !o.is_null() && b.target() == o { 9 } else { 4 }) as f64);
        a.look_yaw.add((want - a.look_yaw.get()) * k);
        a.look_up.add((up - a.look_up.get()) * k);
        let hd: i32 = r.find(&s!("head"));
        if !a.q.peek().is_null() {
            a.q.peek().look.set(a.look_yaw.get());
            a.q.peek().look_up.set(max(-0.5, a.look_up.get()));
        } else if hd >= 0 && a.kind.get() != actor::Kind::MOON {
            let nk: i32 = r.find(&s!("neck"));
            let s: f64 = if nk >= 0 { 0.5 } else { 1. };
            if nk >= 0 {
                a.pose.peek().q.set(nk, Q::mul(&a.pose.peek().q[nk].clone(), &Q::euler(-a.look_up.get() * 0.4, a.look_yaw.get() * 0.5, 0.)));
            }
            a.pose.peek().q.set(hd, Q::mul(&a.pose.peek().q[hd].clone(), &Q::euler(-a.look_up.get() * 0.6 * (if nk >= 0 { 0.6 } else { 1. }),
                a.look_yaw.get() * s * 0.85, 0.)));
        }
        // the mouth
        let j: i32 = r.find(&s!("jaw"));
        if j < 0 || a.kind.get() == actor::Kind::DRAGON { return; }
        let mut w: f64 = 0.;
        a.cry.sub(dt);
        a.yawn.sub(dt);
        let at: f64 = if !a.q.peek().is_null() { a.q.peek().attack.get() } else if !a.c.peek().is_null() { a.c.peek().attack.get() } else { -1. };
        let way: i32 = if !a.q.peek().is_null() { a.q.peek().kind.get() } else { 0 };
        if nap { w = 0.05 + 0.05 * (t * 1.6).sin(); } else {
            if !o.is_null() && b.target() == o { w = 0.16 + 0.05 * (t * 7.).sin(); } else if hypot(a.m.vx(), a.m.vz()) > a.kind.get().run.get() * 0.7 {
                // shows its teeth
                w = 0.22 + 0.12 * (t * 12.).sin();
            }
            // pants
            if !a.q.peek().is_null() && a.q.peek().graze.get() > 0.4 { w = 0.16 + 0.16 * (t * 8.5).sin(); }
            if a.yawn.get() > 0. { w = (min(1., a.yawn.get() / 1.9) * PI).sin(); } else if a.yawn.get() < -16. - a.phase() % 1. * 30. && (b.is_null()
                || b.target().is_null()) { a.yawn.set(1.9); }
            if scaly && a.g.voices.speaking(a) { w = 0.30 + 0.26 * (t * 15.).sin() * (t * 6.1 + 1.).sin(); }
            if a.cry.get() > 0. { w = max(w, min(1., a.cry.get() * 5.) * (0.62 + 0.30 * (t * a.trill()).sin())); }
            if a.hurt_by() < 0.28 { w = max(w, 0.7); }
            if at >= 0. {
                if way == Wild::BITE {
                    w = if at < 0.16 { 0.3 + at * 4.4 } else if at < 0.27 { 1. } else if at < 0.32 { 1. - (at - 0.27) * 20. } else { 0.1 };
                } else if way == Wild::SHAKE {
                    w = if at < 0.24 { 0.4 + at * 2.5 } else if at < 0.3 { 1. - (at - 0.24) * 14. } else if at < 0.72 { 0.16 } else { 0.1 };
                } else if way == Wild::CALL { w = (min(1., at / 0.95) * PI).sin() * 0.95; } else { w = max(w, 0.6); }
            }
            if !a.f.peek().is_null() && !a.f.peek().attack.peek().is_null() {
                w = max(w, (min(1., a.f.peek().time.get() / max(0.1, a.f.peek().attack.peek().cancel.get())) * PI).sin() * 0.9);
            }
            if !a.f.peek().is_null() && a.f.get().playing(&s!("lunge")) {
                let p: f64 = a.f.get().play_time();
                w = if p < 0.26 { p * 3.8 } else if p < 0.36 { 1. } else if p < 0.42 { 1. - (p - 0.36) * 16. } else { 0.05 };
            }
            if !a.f.peek().is_null() && a.f.get().playing(&s!("roar")) { w = 1.; }
            let mut z: Ref<Fiend> = Default::default();
            if a.bind_to(&mut z) { w = max(w, z.gape()); }
        }
        a.jaw.add((w - a.jaw.get()) * min(1., dt * (if w < a.jaw.get() { 26 } else { 15 }) as f64));
        a.pose.peek().q.set(j, Q::euler(a.jaw.get() * a.model.peek().gape.get(), 0., if !a.q.peek().is_null()
            && a.q.peek().graze.get() > 0.4 { (t * 8.5).sin() * 0.05 } else { 0. }));
        if a.breath.get() < 0. && !nap && a.dist(&a.g.player.peek().a) < 14. && a.g.warmth(a.m.x(), a.m.z()) < -0.35 {
            a.breath.set(1.7 + a.phase() % 1.);
            let e: Arr<f64> = a.eye();
            let fx: f64 = (a.yaw() + a.look_yaw.get()).sin();
            let fz: f64 = (a.yaw() + a.look_yaw.get()).cos();
            a.g.fx.add(Fx::PUFF, e[0] + fx * a.m.w() * 0.8, e[1] - 0.05, e[2] + fz * a.m.w() * 0.8, fx * 0.5, 0.15, fz * 0.5, 0.10 + a.m.w() * 0.15, 0.9,
                0x50e8f0f8, 0., -0.05, 1.);
        }
        a.breath.sub(dt);
    }
    /// Carriage and small habits of an animal on four legs, before it is posed.
    pub fn bear(a: &Ref<Actor>, q: &Ref<quad::State>, dt: f64) {
        let z: Ref<Gait> = Wild::gait(a.kind.get());
        let mut b: Ref<Mob> = Default::default();
        let hunts: bool = a.bind_to(&mut b) && !b.target().is_null() && !b.dead();
        let creep: f64 = if (a.kind.get() == actor::Kind::CAT || a.kind.get() == actor::Kind::LYNX) && hunts && q.attack.get() < 0. && hypot(a.m.vx(),
            a.m.vz()) < 3.2 { 0.16 } else if hunts && a.kind.get() != actor::Kind::BEAR { 0.04 } else { 0. };
        let k: f64 = min(1., dt * 5.);
        q.low.add((z.low + creep - q.low.get()) * k);
        q.bob.set(z.bob);
        q.sway.set(z.sway);
        q.wind.set(z.wind);
        q.carry.add((z.carry * (if hunts { 1.6 } else { 1. }) - q.carry.get()) * k);
        q.paw.set(if a.phase() > 3. { 1 } else { -1 });
        if q.act.get() > 0 {
            q.act_t.add(dt);
            if q.act_t.get() > 2.4 || hunts || q.attack.get() >= 0. || hypot(a.m.vx(), a.m.vz()) > 0.4 { q.act.set(0); }
        } else if !hunts && q.rest.get() < 0.1 && q.attack.get() < 0. && q.graze.get() < 0.2 && hypot(a.m.vx(), a.m.vz()) < 0.1
            && a.rnd.next_double() < dt * 0.11 {
            q.act.set(1 + a.rnd.next_int_below(3));
            q.act_t.set(0.);
        }
        q.spin.set(if q.attack.get() >= 0. && q.kind.get() == Wild::TAIL { 6.2832 * Wild::ease((q.attack.get() - 0.20) / 0.42) } else { 0. });
        q.roll.set(if q.attack.get() >= 0. && q.kind.get() == Wild::SHAKE && a.kind.get() == actor::Kind::GATOR { 6.2832 * Wild::ease((q.attack.get() - 0.30) / 0.45) } else { 0. });
    }
    pub fn ease(mut x: f64) -> f64 {
        x = max(0., min(1., x));
        x * x * (3. - 2. * x)
    }
    /// How those on two legs hold themselves, by kind; people by their years, their work and their mood.
    pub fn stand(a: &Ref<Actor>, c: &Arr<f64>) -> Arr<f64> {
        let mut c = c.clone();
        if a.kind.get() == actor::Kind::HERO { return c.clone(); }
        let mut hunch: f64 = 0.;
        let mut sway: f64 = 0.;
        let mut crouch: f64 = 0.;
        let mut arms: f64 = 0.;
        let mut head: f64 = 0.;
        let mut bounce: f64 = 0.;
        let go: f64 = min(1., hypot(a.m.vx(), a.m.vz()) / 1.5);
        let ph: f64 = a.f.peek().travel.phase.get() * 6.2832;
        let t: f64 = a.age() + a.phase();
        let mut z: Ref<Mob> = Default::default();
        if a.bind_to(&mut z) && z.lizard() >= 0 {
            if !a.f.peek().attack.peek().is_null() { return c.clone(); }
            let old: bool = z.job() == Job::ECHO;
            hunch = if old { 0.16 } else { 0.06 };
            head = if old { -0.12 } else { -0.05 };
            sway = 0.07;
            crouch = 0.02;
            arms = 0.05;
        } else if a.kind.get() == actor::Kind::FOLK {
            let mut b: Ref<Mob> = Default::default();
            if !a.bind_to(&mut b) || a.person.peek().is_null() { return c.clone(); }
            let old: f64 = if b.job() == Job::ELDER { 1. } else { max(0., (a.person.peek().age.get() - 7) as f64 / 8.) };
            hunch = 0.20 * old;
            head = -0.10 * old;
            sway = 0.03 + 0.03 * old;
            match b.job() {
                Job::GUARD => {
                    hunch -= 0.07;
                    sway = 0.01;
                }
                Job::FARMER | Job::MINER | Job::MASON => {
                    hunch += 0.05;
                    sway += 0.03;
                    arms = 0.03;
                }
                Job::SMITH => {
                    hunch -= 0.02;
                    arms = 0.05;
                }
                Job::BARD | Job::INNKEEPER => {
                    bounce = 0.016;
                    sway += 0.02;
                }
                Job::SCRIBE | Job::STARGAZER | Job::ENCHANTER => {
                    hunch += 0.06;
                    head -= 0.05;
                }
                Job::CHILD => {
                    bounce = 0.03;
                    sway += 0.05;
                    hunch = 0.;
                }
                _ => {}
            }
            if b.nature.get() == face::Feel::PROUD {
                hunch -= 0.06;
                head -= 0.05;
            }
            if b.nature.get() == face::Feel::SAD {
                hunch += 0.09;
                head += 0.10;
            }
            if !a.f.peek().attack.peek().is_null() { return c.clone(); }
        } else {
            match a.kind.get() {
                actor::Kind::GRUK => {
                    hunch = 0.20;
                    crouch = 0.05;
                    sway = 0.10;
                    bounce = 0.02;
                    head = -0.18;
                }
                actor::Kind::GUTTER => {
                    hunch = 0.38;
                    crouch = 0.10;
                    sway = 0.05;
                    bounce = 0.025;
                    head = -0.34;
                }
                actor::Kind::TROLL => {
                    hunch = 0.30;
                    sway = 0.14;
                    arms = 0.07;
                    head = -0.24;
                    crouch = 0.04;
                }
                actor::Kind::OGRE => {
                    hunch = 0.10;
                    sway = 0.13;
                    arms = 0.09;
                    head = -0.06;
                }
                actor::Kind::BULL => {
                    hunch = 0.20;
                    sway = 0.08;
                    arms = 0.08;
                    head = 0.02;
                }
                actor::Kind::GARGOYLE => {
                    hunch = 0.30;
                    crouch = 0.10;
                    arms = 0.05;
                    head = -0.26;
                }
                actor::Kind::DRAKE => {
                    hunch = 0.16;
                    crouch = 0.05;
                    sway = 0.05;
                    head = -0.14;
                }
                actor::Kind::GOLEM => {
                    sway = 0.11;
                    arms = 0.08;
                }
                actor::Kind::COLOSSUS => {
                    sway = 0.09;
                    arms = 0.10;
                    hunch = 0.08;
                }
                actor::Kind::HAG => {
                    hunch = 0.36;
                    sway = 0.06;
                    head = -0.30;
                    arms = 0.02;
                }
                actor::Kind::SEXTON => {
                    hunch = 0.20;
                    head = 0.04;
                    sway = 0.03;
                }
                actor::Kind::WAX => {
                    sway = 0.12;
                    hunch = 0.06;
                    bounce = -0.01;
                }
                actor::Kind::SALT => {
                    hunch = 0.16;
                    sway = 0.11;
                    head = 0.10;
                }
                actor::Kind::BONELING => {
                    sway = 0.08;
                    bounce = 0.012;
                }
                actor::Kind::TOLLKEEPER => { sway = 0.10; }
                actor::Kind::LICH => {
                    hunch = -0.05;
                    head = 0.06;
                }
                _ => {}
            }
        }
        c = c.copy();
        let s: f64 = ph.sin() * go;
        c.add(Motion::CPIT, hunch + (t * 1.3).sin() * 0.012);
        c.add(Motion::NPIT, head);
        c.sub(Motion::HY, crouch * 0.9 - ph.sin().abs() * bounce * go);
        c.add(Motion::HROL, s * sway * 0.6);
        c.add(Motion::CROL, s * sway * 0.7);
        c.sub(Motion::NROL, s * sway * 0.6);
        if a.f.peek().attack.peek().is_null() && a.f.get().act().is_null() {
            c.sub(Motion::RX, arms);
            c.add(Motion::LX, arms);
        }
        c.clone()
    }
    // ------------------------------------------------------------ blows
    /// Which blow an animal chooses.
    pub fn blow(m: &Ref<Mob>, gap: f64) -> i32 {
        let r: i32 = m.rnd.next_int_below(10);
        match m.kind.get() {
            actor::Kind::BOAR | actor::Kind::BARROW => { if r < 8 { Wild::RAM } else { Wild::BITE } }
            actor::Kind::DONKEY | actor::Kind::CAMEL => { if r < 7 { Wild::STOMP } else { Wild::BITE } }
            actor::Kind::COW | actor::Kind::SHEEP | actor::Kind::DEER => { Wild::RAM }
            actor::Kind::HORSE => { Wild::STOMP }
            actor::Kind::BEAR => { if r < 6 { Wild::CLAW } else if r < 8 { Wild::STOMP } else { Wild::BITE } }
            actor::Kind::CAT | actor::Kind::LYNX => { if r < 6 { Wild::CLAW } else if r < 8 { Wild::SHAKE } else { Wild::BITE } }
            actor::Kind::WOLF | actor::Kind::HOUND => { if r < 3 { Wild::SHAKE } else if r < 5 { Wild::CLAW } else { Wild::BITE } }
            actor::Kind::GATOR => { if r < 4 { Wild::SHAKE } else if r < 7 { Wild::TAIL } else { Wild::BITE } }
            actor::Kind::BASILISK => { if r < 5 { Wild::TAIL } else { Wild::BITE } }
            actor::Kind::HYDRA => { if r < 4 { Wild::TAIL } else if r < 6 { Wild::STOMP } else { Wild::BITE } }
            actor::Kind::MANTICORE => { if r < 4 { Wild::STOMP } else if r < 8 { Wild::CLAW } else { Wild::BITE } }
            actor::Kind::TOAD => { if r < 3 { Wild::STOMP } else { Wild::BITE } }
            actor::Kind::GARGOYLE => { if r < 5 { Wild::CLAW } else if r < 7 { Wild::STOMP } else { Wild::BITE } }
            _ => { Wild::BITE }
        }
    }
    /// When it lands.
    pub fn lands(blow: i32) -> f64 {
        match blow {
            Wild::RAM => { 0.36 }
            Wild::STOMP => { 0.42 }
            Wild::CLAW => { 0.30 }
            Wild::TAIL => { 0.38 }
            _ => { 0.29 }
        }
    }
    /// The sound and the traces of a blow that lands.
    pub fn struck(m: &Ref<Mob>, o: &Ref<Actor>, blow: i32, ux: f64, uz: f64) {
        let g: Ref<Game> = m.g.clone();
        let x: f64 = m.m.x() + ux * (m.m.w() + 0.5);
        let z: f64 = m.m.z() + uz * (m.m.w() + 0.5);
        let y: f64 = m.m.y() + m.m.h() * 0.7;
        let safe: bool = !o.f.peek().is_null() && o.f.peek().safe.get() > 0.;
        match blow {
            Wild::CLAW => {
                g.sound.at(&s!("claw"), x, y, z, 0.8, 0.9 + m.rnd.next_double() * 0.3);
                for i in -1..=1 {
                    for j in 0..9 {
                        let t: f64 = j as f64 / 8. - 0.5;
                        let s: f64 = (t * 1.1 + i as f64 * 0.13) * m.q.peek().paw.get() as f64;
                        g.fx.add(Fx::STAR, x + uz * s, y + 0.5 * (0.25 - t * t) * 2. - t * 0.5 + i as f64 * 0.10, z - ux * s, ux * 0.6, -0.3, uz * 0.6, 0.055,
                            0.20 + 0.01 * j as f64, 0xffffe8d0_u32 as i32, 3.4, 0., 0.);
                    }
                }
                if !safe { o.set_bleeding(max(o.bleeding(), 2.4)); }
            }
            Wild::TAIL => {
                g.sound.at(&s!("whip"), m.m.x(), m.m.y() + 0.5, m.m.z(), 0.9, 1.1 - m.m.w() * 0.5);
                for i in 0..26 {
                    let a: f64 = i as f64 * 0.2417;
                    g.fx.add(Fx::PUFF, m.m.x() + a.sin() * (m.m.w() + 0.5), m.m.y() + 0.12, m.m.z() + a.cos() * (m.m.w() + 0.5), (a + 0.9).sin() * 3., 0.5, (a
                        + 0.9).cos() * 3., 0.22, 0.5, 0x60d8ccb0, 0., 0., 2.);
                }
            }
            Wild::SHAKE | Wild::BITE => {
                g.sound.at(&s!("chomp"), x, y, z, 0.75, 1.25 - m.m.w() * 0.6);
                if blow == Wild::SHAKE && !safe {
                    o.set_webbed(max(o.webbed(), 0.5));
                    o.splash(x, y, z, ux, uz * 0.3, uz, 5);
                }
            }
            Wild::STOMP => {
                g.sound.at(&s!("thud"), x, m.m.y(), z, 0.8, 0.8);
                g.fx.burst(Fx::PUFF, 9, x, m.m.y() + 0.1, z, 0.4, 2.4, 0.25, 0.5, 0x70d8ccb0, 0., 0.);
            }
            _ => {}
        }
    }
    /// Something only this species does. True if it is busy with it.
    pub fn power(m: &Ref<Mob>, o: &Ref<Actor>, gap: f64, ux: f64, uz: f64) -> bool {
        if m.power() > 0. || m.stun() > 0. || !m.m.ground() || m.q.peek().is_null() || m.q.peek().attack.get() >= 0. { return false; }
        let g: Ref<Game> = m.g.clone();
        match m.kind.get() {
            actor::Kind::WOLF | actor::Kind::HOUND => {
                // calls the pack, and all of them run faster for a while
                if gap < 5. || gap > 22. || !m.sees(o, 24.) { return false; }
                let mut n: i32 = 0;
                for b in g.mobs.iter() {
                    if b != *m && b.kind.get() == m.kind.get() && !b.dead() && b.slumber() <= 0.
                        && Tame::own(b.up_to::<Actor>()) == Tame::own(m.up_to::<Actor>()) && b.dist(m.up_to::<Actor>()) < 26. { n += 1; }
                }
                if n == 0 && m.rnd.next_int_below(3) > 0 {
                    m.set_power(6.);
                    return false;
                }
                Wild::call(m, &s!("howling"), 2.2, if m.kind.get() == actor::Kind::HOUND { 0xff9ad8ff_u32 as i32 } else { 0xfff0e8d0_u32 as i32 });
                m.set_power(16. + m.rnd.next_double() * 8.);
                g.later(0.7, &{
                    let m = m.clone();
                    let g = g.clone();
                    let o = o.clone();
                    fun!(move || {
                        if m.dead() { return; }
                        for b in g.mobs.iter() {
                            if b.kind.get() == m.kind.get() && !b.dead() && b.slumber() <= 0. && Tame::own(b.up_to::<Actor>()) == Tame::own(m.up_to::<Actor>())
                                && b.dist(m.up_to::<Actor>()) < 26. {
                                b.set_haste(7.);
                                if b.target().is_null() && !Tame::own(b.up_to::<Actor>()) { b.set_target(&o); }
                                if b != m {
                                    b.cry.set(0.8);
                                    if b.dist(&g.player.peek().a) < 40. { g.sound.at(&s!("bark"), b.m.x(), b.m.y() + 0.8, b.m.z(), 0.7, 0.8
                                        + b.rnd.next_double() * 0.3); }
                                }
                            }
                        }
                    })
                });
                return true;
            }
            actor::Kind::BEAR => {
                // rears up, roars, and comes down hard
                if gap > 3. || m.hp() > m.max() * 0.8 { return false; }
                m.set_power(9. + m.rnd.next_double() * 4.);
                m.q.peek().kind.set(Wild::STOMP);
                m.q.peek().attack.set(0.);
                m.spent();
                m.cry.set(0.5);
                g.sound.at(&s!("bear"), m.m.x(), m.m.y() + 1.4, m.m.z(), 1., 0.8);
                g.later(0.45, &{
                    let m = m.clone();
                    fun!(move || { Wild::quake(&m, 4.6, 5.); })
                });
                return true;
            }
            actor::Kind::GARGOYLE => {
                // comes down like a falling rock
                let mut z: Ref<Fiend> = Default::default();
                if gap > 2.2 || m.bind_to(&mut z) && z.aloft.get() { return false; }
                m.set_power(8. + m.rnd.next_double() * 4.);
                m.q.peek().kind.set(Wild::STOMP);
                m.q.peek().attack.set(0.);
                m.spent();
                m.cry.set(0.6);
                g.sound.at(&s!("flap"), m.m.x(), m.m.y() + 1.2, m.m.z(), 1., 0.7);
                g.later(0.42, &{
                    let m = m.clone();
                    fun!(move || { Wild::quake(&m, 3.8, 4.); })
                });
                return true;
            }
            actor::Kind::LYNX => {
                // breathes winter
                if gap < 1.6 || gap > 6.5 || !m.sees(o, 9.) { return false; }
                m.set_power(8. + m.rnd.next_double() * 4.);
                m.q.peek().kind.set(Wild::CALL);
                m.q.peek().attack.set(0.);
                m.spent();
                m.cry.set(0.9);
                g.sound.at(&s!("hiss"), m.m.x(), m.m.y() + 1., m.m.z(), 1., 0.7);
                for w in 0..6 {
                    g.later(0.25 + w as f64 * 0.07, &{
                        let m = m.clone();
                        let g = g.clone();
                        fun!(move || {
                            if m.dead() { return; }
                            let e: Arr<f64> = m.eye();
                            let a: f64 = m.yaw();
                            for i in 0..9 {
                                let b: f64 = a + m.rnd.next_gaussian() * 0.22;
                                let s: f64 = 7. + m.rnd.next_double() * 4.;
                                g.fx.add(if i % 3 == 0 { Fx::PUFF } else { Fx::STAR }, e[0] + a.sin() * 0.5, e[1] - 0.05, e[2] + a.cos() * 0.5, b.sin() * s,
                                    m.rnd.next_gaussian() * 0.8 - 0.6, b.cos() * s, if i % 3 == 0 { 0.3 } else { 0.12 }, 0.6,
                                    if i % 3 == 0 { 0x60d0ecff } else { 0xffb8e8ff_u32 as i32 }, (if i % 3 == 0 { 0 } else { 4 }) as f64, 0., 1.4);
                            }
                        })
                    });
                }
                g.later(0.5, &{
                    let m = m.clone();
                    let o = o.clone();
                    let g = g.clone();
                    fun!(move || {
                        if !m.dead() && !o.dead() && m.dist(&o) < 7.5 && Actor::wrap(m.yaw_to(o.m.x(), o.m.z()) - m.yaw()).cos() > 0.8 {
                            if !o.f.peek().is_null() && o.f.peek().safe.get() > 0. { g.dodged(&o, m.up_to::<Actor>()); } else {
                                m.bump(&o, m.yaw().sin(), m.yaw().cos(), 2.);
                                o.set_frozen(max(o.frozen(), 2.8));
                            }
                        }
                    })
                });
                return true;
            }
            actor::Kind::TOAD | actor::Kind::BASILISK => {
                // a cloud of bad air for whoever stands too close
                if gap > 1.8 { return false; }
                m.set_power(10. + m.rnd.next_double() * 5.);
                m.q.peek().kind.set(Wild::CALL);
                m.q.peek().attack.set(0.);
                m.spent();
                m.cry.set(1.);
                let toad: bool = m.kind.get() == actor::Kind::TOAD;
                g.sound.at(&(if toad { s!("croak") } else { s!("hiss") }), m.m.x(), m.m.y() + 0.7, m.m.z(), 1., 0.7);
                let col: i32 = if toad { 0x2690b048 } else { 0x2664ccbc };
                for w in 0..4 {
                    let at: i32 = w;
                    g.later(0.35 + w as f64 * 0.5, &{
                        let m = m.clone();
                        let g = g.clone();
                        let o = o.clone();
                        fun!(move || {
                            if m.dead() { return; }
                            if at == 0 {
                                for i in 0..46 {
                                    let a: f64 = m.rnd.next_double() * 6.283;
                                    let s: f64 = 1.2 + m.rnd.next_double() * 2.4;
                                    g.fx.add(Fx::PUFF, m.m.x(), m.m.y() + m.m.h() * 0.6, m.m.z(), a.sin() * s, 0.2 + m.rnd.next_double() * 0.5, a.cos() * s,
                                        0.34 + m.rnd.next_double() * 0.4, 2., col, 0., -0.02, 1.6);
                                }
                            }
                            if at == 0 {
                                for i in 0..26 {
                                    let a: f64 = m.rnd.next_double() * 6.283;
                                    let s: f64 = 0.8 + m.rnd.next_double() * 2.6;
                                    g.fx.add(Fx::STAR, m.m.x(), m.m.y() + m.m.h() * 0.6, m.m.z(), a.sin() * s, 0.3 + m.rnd.next_double() * 0.7, a.cos() * s,
                                        0.06, 1.8, if toad { 0xffb8e060_u32 as i32 } else { 0xff9af0e0_u32 as i32 }, 3., -0.05, 1.4);
                                }
                            }
                            if !o.dead() && o.reachable_from(m.up_to::<Actor>()) && m.dist(&o) < 3.2 && !(!o.f.peek().is_null() && o.f.peek().safe.get() > 0.) {
                                if toad && o.reachable_from(m.up_to::<Actor>()) { o.venom(m.up_to::<Actor>(), 4.); } else { o.set_frozen(max(o.frozen(),
                                    1.4)); }
                            }
                        })
                    });
                }
                return true;
            }
            actor::Kind::MANTICORE => {
                // a volley of spines from the tail
                if gap < 4. || gap > 15. || !m.sees(o, 18.) { return false; }
                m.set_power(8. + m.rnd.next_double() * 4.);
                m.q.peek().kind.set(Wild::STOMP);
                m.q.peek().attack.set(0.);
                m.spent();
                m.cry.set(0.7);
                g.sound.at(&s!("cat"), m.m.x(), m.m.y() + 1.2, m.m.z(), 1., 0.7);
                for i in 0..5 {
                    let off: f64 = (i - 2) as f64 * 0.11;
                    g.later(0.40 + i as f64 * 0.05, &{
                        let m = m.clone();
                        let o = o.clone();
                        let g = g.clone();
                        fun!(move || {
                            if m.dead() || o.dead() { return; }
                            let d: f64 = max(2., m.dist(&o));
                            let a: f64 = (o.m.x() + o.m.vx() * d / 20. - m.m.x()).atan2(o.m.z() + o.m.vz() * d / 20. - m.m.z()) + off;
                            let y: f64 = m.m.y() + m.m.h() * 1.25;
                            g.sound.at(&s!("whip"), m.m.x(), y, m.m.z(), 0.4, 1.5);
                            g.rock(m.up_to::<Actor>(), m.m.x(), y, m.m.z(), a.sin() * 20., (o.m.y() + 1. - y) / (d / 20.) + 9.8 * d / 40., a.cos() * 20.);
                        })
                    });
                }
                return true;
            }
            _ => { return false; }
        }
    }
    pub fn call(m: &Ref<Mob>, sound: &Str, secs: f64, col: i32) {
        m.q.peek().kind.set(Wild::CALL);
        m.q.peek().attack.set(0.);
        m.spent();
        m.cry.set(secs);
        m.g.sound.at(sound, m.m.x(), m.m.y() + 1., m.m.z(), 1., 0.9 + m.rnd.next_double() * 0.2);
        for w in 0..3 {
            m.g.later(0.2 + w as f64 * 0.22, &{
                let m = m.clone();
                fun!(move || {
                    if m.dead() { return; }
                    let e: Arr<f64> = m.eye();
                    for i in 0..22 {
                        let a: f64 = i as f64 * 0.2856;
                        m.g.fx.add(Fx::STAR, e[0], e[1] + 0.1, e[2], a.sin() * 4.4, 0.5, a.cos() * 4.4, 0.07, 0.7, col, 3., 0., 0.6);
                    }
                })
            });
        }
    }
    /// The ground jumps around it.
    pub fn quake(m: &Ref<Mob>, r: f64, hurts: f64) {
        if m.dead() { return; }
        let g: Ref<Game> = m.g.clone();
        let fx: f64 = m.yaw().sin();
        let fz: f64 = m.yaw().cos();
        let x: f64 = m.m.x() + fx * m.m.w();
        let z: f64 = m.m.z() + fz * m.m.w();
        g.sound.at(&s!("smash"), x, m.m.y(), z, 1., 0.6);
        g.shake(0.6 * max(0., 1. - m.dist(&g.player.peek().a) / 20.));
        for w in 0..3 {
            let R: f64 = r * (w + 1) as f64 / 3.;
            g.later(w as f64 * 0.06, &{
                let g = g.clone();
                let m = m.clone();
                fun!(move || {
                    for i in 0..34 {
                        let a: f64 = i as f64 * 0.1848;
                        g.fx.add(if i % 3 == 0 { Fx::CHUNK } else { Fx::PUFF }, x + a.sin() * R, m.m.y() + 0.1, z + a.cos() * R, a.sin() * 1.4,
                            if i % 3 == 0 { 3. } else { 0.9 }, a.cos() * 1.4, if i % 3 == 0 { 0.07 } else { 0.34 }, 0.7,
                            if i % 3 == 0 { 0xff7a6a54_u32 as i32 } else { 0x80d0c4a8_u32 as i32 }, 0., (if i % 3 == 0 { 9 } else { 0 }) as f64, 1.);
                    }
                })
            });
        }
        let all: List<Ref<Actor>> = List::copy_all(g.mobs.up_to::<Actor>());
        all.add(g.player.peek().a.clone());
        for o in all.iter() {
            if !o.same_as(m) && !o.dead() && hypot(o.m.x() - x, o.m.z() - z) < r + o.m.w() && (o.m.y() - m.m.y()).abs() < 2.5 && g.hostile(m.up_to::<Actor>(),
                &o) && o.m.ground() && !(!o.f.peek().is_null() && o.f.peek().safe.get() > 0.) {
                let dx: f64 = o.m.x() - x;
                let dz: f64 = o.m.z() - z;
                let l: f64 = hypot(dx, dz) + 1e-6;
                let b: Ref<actor::Blow> = actor::Blow::new();
                b.by.set(m.up_to::<Actor>().clone());
                b.damage.set(hurts * m.force());
                b.dx.set(dx / l);
                b.dz.set(dz / l);
                b.dy.set(0.3);
                b.push.set(5.);
                b.lift.set(4.);
                b.heavy.set(true);
                o.take(&b);
            }
        }
    }
    // ------------------------------------------------------------ those on two legs
    pub fn clip(l: &Arr<Str>) -> Ref<motion::Clip> { motion::Clip::new(&Motion::rest(), l) }
    /// A blow of its own besides the weapon: claws, horns, teeth, feet, wings. True if it starts one.
    pub fn feat(m: &Ref<Mob>, o: &Ref<Actor>, gap: f64, ux: f64, uz: f64) -> bool {
        let mut z: Ref<Fiend> = Default::default();
        if m.feat() > 0. || m.stun() > 0. || !m.f.peek().attack.peek().is_null() || !m.f.get().act().is_null() || !m.m.ground() && !(m.bind_to(&mut z)
            && z.aloft.get()) { return false; }
        let bare: bool = m.tool.peek().is_null();
        let r: i32 = m.rnd.next_int_below(10);
        let s: f64 = m.size();
        match m.kind.get() {
            actor::Kind::FOLK => {
                // the lizard folk: between two blows of their weapon they whirl round and strike with the tail, or bite, and the bite is poisonous
                if m.lizard() < 0 { return false; }
                let mut near: i32 = 0;
                for x in m.g.mobs.iter() {
                    if x != *m && !x.dead() && x.dist(m.up_to::<Actor>()) < 3.2 && (x.same_as(o) || m.g.hostile(m.up_to::<Actor>(),
                        x.up_to::<Actor>())) { near += 1; }
                }
                if gap > 2. || r < 4 {
                    m.set_feat(if gap > 2. { 0.4 } else { 1. });
                    return false;
                }
                if r < (if near > 1 { 5 } else { 7 }) {
                    Wild::go(m, o, &s!("lunge"), &Wild::st().LUNGE, 0.34, 0., 1.6, 1., 3., Wild::FANGS);
                    let v: f64 = 1.4 + max(0., gap - 0.7) * 3.2;
                    m.m.set_vx(m.m.vx() + ux * v);
                    m.m.set_vz(m.m.vz() + uz * v);
                    return true;
                }
                m.set_feat(3. + m.rnd.next_double() * 3.);
                m.spent();
                m.f.get().play(&s!("whip"), &Wild::st().WHIP, &Motion::st().ALL, 1.);
                m.cry.set(0.4);
                m.g.sound.at(&m.voice(false), m.m.x(), m.m.y() + m.m.h() * 0.8, m.m.z(), 0.8, 0.9);
                m.g.later(0.22, &{
                    let m = m.clone();
                    fun!(move || { m.g.sound.at(&s!("swing"), m.m.x(), m.m.y() + 0.8, m.m.z(), 0.9, 0.55); })
                });
                m.g.later(0.36, &{
                    let m = m.clone();
                    let o = o.clone();
                    fun!(move || { Wild::whip(&m, &o); })
                });
            }
            actor::Kind::TROLL => {
                if gap > 1.5 { return false; }
                if r < 6 { Wild::go(m, o, &s!("rake"), &Wild::st().RAKE, 0.32, 0.53, 1.7, 0.8, 4., Wild::CLAW); } else { Wild::go(m, o, &s!("lunge"),
                    &Wild::st().LUNGE, 0.34, 0., 1.6, 1.2, 4., Wild::BITE); }
            }
            actor::Kind::BULL => {
                if gap > 1.7 { return false; }
                if r < 5 { Wild::go(m, o, &s!("butt"), &Wild::st().BUTT, 0.38, 0., 1.8, 1.2, 10., Wild::RAM); } else { Wild::stamp(m, &Wild::st().STAMP, 0.44,
                    3.4, 4.); }
            }
            actor::Kind::OGRE => {
                if gap > 3. || r < 5 {
                    if gap > 5. && gap < 14. && r < 2 {
                        Wild::roar(m, &s!("ogre"));
                        return true;
                    }
                    m.set_feat(1.5);
                    return false;
                }
                Wild::stamp(m, &(if r < 8 { Wild::st().STAMP.clone() } else { Wild::st().SLAM.clone() }), if r < 8 { 0.44 } else { 0.47 }, 4., 5.);
            }
            actor::Kind::GRUK => {
                if gap > 1.3 || r < 5 {
                    m.set_feat(1.);
                    return false;
                }
                Wild::go(m, o, &(if r < 8 { s!("butt") } else { s!("lunge") }), &(if r < 8 { Wild::st().BUTT.clone() } else { Wild::st().LUNGE.clone() }),
                    0.37, 0., 1.3, 0.9, 6., if r < 8 { Wild::RAM } else { Wild::BITE });
            }
            actor::Kind::DRAKE => {
                let mut z: Ref<Fiend> = Default::default();
                if gap > 2. || m.bind_to(&mut z) && z.aloft.get() { return false; }
                if r < 5 { Wild::go(m, o, &s!("rake"), &Wild::st().RAKE, 0.32, 0.53, 1.6, 0.7, 4., Wild::CLAW); } else {
                    Wild::go(m, o, &s!("buffet"), &Wild::st().BUFFET, 0.40, 0., 2.6, 0.5, 11., Wild::RAM);
                    m.g.sound.at(&s!("flap"), m.m.x(), m.m.y() + 1.4, m.m.z(), 1., 0.8);
                    m.g.later(0.36, &{
                        let m = m.clone();
                        fun!(move || {
                            if m.dead() { return; }
                            let a: f64 = m.yaw();
                            for i in 0..24 {
                                let b: f64 = a + m.rnd.next_gaussian() * 0.5;
                                let v: f64 = 5. + m.rnd.next_double() * 4.;
                                m.g.fx.add(Fx::PUFF, m.m.x() + a.sin() * 0.7, m.m.y() + 0.3 + m.rnd.next_double() * 1.2, m.m.z() + a.cos() * 0.7, b.sin() * v,
                                    0.4, b.cos() * v, 0.28, 0.5, 0x58e0d8c8, 0., 0., 2.2);
                            }
                        })
                    });
                }
            }
            actor::Kind::GUTTER => {
                if gap > 1.8 || r < 4 {
                    m.set_feat(0.8);
                    return false;
                }
                Wild::go(m, o, &s!("lunge"), &Wild::st().LUNGE, 0.33, 0., 1.4, 0.8, 3., Wild::BITE);
                m.m.set_vx(m.m.vx() + ux * 2.6);
                m.m.set_vz(m.m.vz() + uz * 2.6);
            }
            actor::Kind::GOLEM => {
                if gap > 2.4 { return false; }
                Wild::stamp(m, &Wild::st().SLAM, 0.47, 4.4, 5.);
            }
            actor::Kind::HAG => {
                if gap > 1.5 { return false; }
                Wild::go(m, o, &s!("rake"), &Wild::st().RAKE, 0.32, 0.53, 1.5, 0.7, 3., Wild::CLAW);
            }
            actor::Kind::BONELING | actor::Kind::SEXTON | actor::Kind::SALT => {
                if gap > 1.1 || r < 6 {
                    m.set_feat(1.4);
                    return false;
                }
                Wild::go(m, o, &s!("butt"), &Wild::st().BUTT, 0.38, 0., 1.3, 0.7, 5., Wild::RAM);
            }
            actor::Kind::WAX | actor::Kind::TOLLKEEPER => {
                if gap > 3. || r < 6 {
                    m.set_feat(2.);
                    return false;
                }
                Wild::stamp(m, &Wild::st().SLAM, 0.47, 3.6, 4.);
            }
            _ => { return false; }
        }
        true
    }
    /// One of these movements by its name, for tests.
    pub fn way(n: &Str) -> Ref<motion::Clip> {
        match n.as_str() {
            "rake" => { Wild::st().RAKE.clone() }
            "butt" => { Wild::st().BUTT.clone() }
            "stamp" => { Wild::st().STAMP.clone() }
            "slam" => { Wild::st().SLAM.clone() }
            "lunge" => { Wild::st().LUNGE.clone() }
            "buffet" => { Wild::st().BUFFET.clone() }
            "whip" => { Wild::st().WHIP.clone() }
            _ => { Wild::st().ROAR.clone() }
        }
    }
    pub fn roar(m: &Ref<Mob>, sound: &Str) {
        m.set_feat(12.);
        m.f.get().play(&s!("roar"), &Wild::st().ROAR, &Motion::st().ALL, 1.);
        m.cry.set(1.2);
        m.set_haste(5.);
        m.set_pause(1.1);
        m.g.sound.at(sound, m.m.x(), m.m.y() + m.m.h(), m.m.z(), 1., 0.8);
        m.g.later(0.45, &{
            let m = m.clone();
            fun!(move || { m.g.shake(0.3 * max(0., 1. - m.dist(&m.g.player.peek().a) / 18.)); })
        });
    }
    pub fn stamp(m: &Ref<Mob>, c: &Ref<motion::Clip>, at: f64, r: f64, hurts: f64) {
        m.set_feat(6. + m.rnd.next_double() * 4.);
        m.spent();
        m.f.get().play(&s!("stamp"), c, &Motion::st().ALL, 1.);
        m.cry.set(0.5);
        m.g.sound.at(&m.voice(false), m.m.x(), m.m.y() + m.m.h() * 0.8, m.m.z(), 0.9, 0.85);
        m.g.later(at, &{
            let m = m.clone();
            fun!(move || {
                if m.stun() <= 0. { Wild::quake(&m, r, hurts); }
            })
        });
    }
    pub fn go(m: &Ref<Mob>, o: &Ref<Actor>, name: &Str, c: &Ref<motion::Clip>, first: f64, second: f64, reach: f64, part: f64, push: f64, kind: i32) {
        m.set_feat(3. + m.rnd.next_double() * 3.);
        m.spent();
        m.f.get().play(name, c, &Motion::st().ALL, 1.);
        m.g.sound.at(&m.voice(false), m.m.x(), m.m.y() + m.m.h() * 0.8, m.m.z(), 0.85, 1.05);
        m.g.sound.at(&s!("swing"), m.m.x(), m.m.y() + 1., m.m.z(), 0.5, 0.8);
        for t in (if second > 0. { arr![first, second] } else { arr![first] }).iter() {
            m.g.later(t, &{
                let m = m.clone();
                let o = o.clone();
                let name = name.clone();
                fun!(move || {
                    if m.dead() || m.stun() > 0. || o.dead() || !m.f.get().playing(&name) { return; }
                    let dx: f64 = o.m.x() - m.m.x();
                    let dz: f64 = o.m.z() - m.m.z();
                    let d: f64 = hypot(dx, dz) + 1e-6;
                    if d - o.m.w() - m.m.w() > reach || (o.m.y() - m.m.y()).abs() > m.m.h() || Actor::wrap(m.yaw_to(o.m.x(),
                        o.m.z()) - m.yaw()).cos() < 0.35 { return; }
                    Wild::blow2(&m, &o, dx / d, dz / d, part, push, kind);
                })
            });
        }
    }
    /// The tail comes round and sweeps away whoever stands near and means harm.
    pub fn whip(m: &Ref<Mob>, o: &Ref<Actor>) {
        if m.dead() || m.stun() > 0. || !m.f.get().playing(&s!("whip")) { return; }
        let l: List<Ref<Actor>> = List::copy_all(m.g.mobs.up_to::<Actor>());
        l.add(m.g.player.peek().a.clone());
        for x in l.iter() {
            if x.same_as(m) || x.dead() || x != *o && !m.g.hostile(m.up_to::<Actor>(), &x) { continue; }
            let dx: f64 = x.m.x() - m.m.x();
            let dz: f64 = x.m.z() - m.m.z();
            let d: f64 = hypot(dx, dz) + 1e-6;
            if d - x.m.w() - m.m.w() > 1.9 || (x.m.y() - m.m.y()).abs() > 1.4 { continue; }
            Wild::blow2(m, &x, dx / d, dz / d, 0.85, 9., Wild::RAM);
        }
        for i in 0..22 {
            let a: f64 = m.yaw() + i as f64 * 0.2856;
            let d: f64 = 1.1 + m.rnd.next_double() * 0.9;
            m.g.fx.add(Fx::PUFF, m.m.x() + a.sin() * d, m.m.y() + 0.12, m.m.z() + a.cos() * d, a.cos() * 2.2, 0.5, -a.sin() * 2.2, 0.16, 0.45, 0x60d8ccb8, 0.,
                0., 1.8);
        }
    }
    pub fn blow2(m: &Ref<Mob>, o: &Ref<Actor>, ux: f64, uz: f64, part: f64, push: f64, kind: i32) {
        if !o.reachable_from(m.up_to::<Actor>()) { return; }
        if !o.f.peek().is_null() && o.f.peek().safe.get() > 0. {
            m.g.dodged(o, m.up_to::<Actor>());
            return;
        }
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.by.set(m.up_to::<Actor>().clone());
        b.dx.set(ux);
        b.dz.set(uz);
        b.dy.set(0.2);
        b.push.set(push);
        b.lift.set((if push > 6. { 3 } else { 0 }) as f64);
        b.damage.set((if m.lizard() >= 0 { 6. } else { m.kind.get().dmg.get() }) * m.force() * part);
        o.take(&b);
        if o.kind.get() == actor::Kind::HERO { m.g.shake(0.35); }
        if kind == Wild::FANGS && !Wild::bloodless(o) {
            if o.poison() < 1. {
                for i in 0..10 {
                    m.g.fx.add(m.g.fx.or(&s!("Poison"), Fx::STAR), o.m.x(), o.m.y() + o.m.h() * 0.7, o.m.z(), m.rnd.next_gaussian(), 0.8,
                        m.rnd.next_gaussian(), 0.10, 0.6, 0xffa0e050_u32 as i32, 1., 2., 1.);
                }
            }
            o.venom(m.up_to::<Actor>(), 6.);
        }
        if kind == Wild::CLAW || kind == Wild::BITE || kind == Wild::FANGS {
            if kind == Wild::CLAW { Wild::claws(m, ux, uz); } else { m.g.sound.at(&s!("chomp"), o.m.x(), o.m.y() + 1., o.m.z(), 0.8, 0.9); }
            if kind == Wild::CLAW { o.set_bleeding(max(o.bleeding(), 2.)); }
        } else { m.g.sound.at(&s!("punch"), o.m.x(), o.m.y() + 1., o.m.z(), 1., 0.7); }
    }
    /// Nothing in them that could be poisoned.
    pub fn bloodless(o: &Ref<Actor>) -> bool {
        match o.kind.get() {
            actor::Kind::GOLEM | actor::Kind::BONELING | actor::Kind::GARGOYLE | actor::Kind::WRAITH | actor::Kind::SEXTON | actor::Kind::WAX | actor::Kind::TOLLKEEPER => { true }
            _ => { false }
        }
    }
    pub fn claws(m: &Ref<Mob>, ux: f64, uz: f64) {
        let x: f64 = m.m.x() + ux * (m.m.w() + 0.55);
        let z: f64 = m.m.z() + uz * (m.m.w() + 0.55);
        let y: f64 = m.m.y() + m.m.h() * 0.6;
        let side: i32 = if m.rnd.next_boolean() { 1 } else { -1 };
        m.g.sound.at(&s!("claw"), x, y, z, 0.8, 0.8);
        for i in -1..=1 {
            for j in 0..10 {
                let t: f64 = j as f64 / 9. - 0.5;
                let s: f64 = (t * 1.3 + i as f64 * 0.15) * side as f64;
                m.g.fx.add(Fx::STAR, x + uz * s, y - t * 0.8 + i as f64 * 0.12, z - ux * s, ux * 0.5, -0.3, uz * 0.5, 0.06, 0.2 + 0.01 * j as f64,
                    0xffffe8d0_u32 as i32, 3.4, 0., 0.);
            }
        }
    }
}

/// Carriage of a species: how low it goes, how much it bounces, how it sways, how low the head hangs, how much the spine winds from side to side.
#[derive(Default)]
#[repr(C)]
pub struct Gait {
    pub low: f64,
    pub bob: f64,
    pub sway: f64,
    pub carry: f64,
    pub wind: f64,
}
impl rt::Obj for Gait {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 435, name: "hp.Wild$Gait", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.low, &o.low) && rt::Key::same(&self.bob, &o.bob) && rt::Key::same(&self.sway, &o.sway) && rt::Key::same(&self.carry, &o.carry)
            && rt::Key::same(&self.wind, &o.wind))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.low)), rt::Key::hash(&self.bob)),
            rt::Key::hash(&self.sway)), rt::Key::hash(&self.carry)), rt::Key::hash(&self.wind)))
    }
}
#[allow(dead_code)]
impl Gait {
    pub fn new(low: f64, bob: f64, sway: f64, carry: f64, wind: f64) -> Ref<Gait> { Ref::new(Gait { low, bob, sway, carry, wind }) }
}

