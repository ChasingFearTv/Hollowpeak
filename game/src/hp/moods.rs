#[allow(unused_imports)]
use crate::prelude::*;

/// What people feel, where they look and how they react to what happens around them.
pub struct Moods;
/// What all of `Moods` share.
#[derive(Default)]
pub struct MoodsStatics {
    /// Below zero: how bare the hero stands in the cold.
    pub chill: Var<f64>,
    pub chill_at: Var<f64>,
    /// What two villagers talk about: a joke, gossip, bad news, business, a quarrel, or something sweet. Each line: what the teller does, what the listener
    /// does, how both end it.
    pub TOPICS: Fin<Arr<Arr<Arr<Gesture>>>>,
    pub TONES: Fin<Arr<Arr<face::Feel>>>,
    pub KINDS: Fin<i32>,
}
static MOODS_STATICS: rt::shared::Statics<MoodsStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Moods {
    #[inline]
    pub fn st() -> &'static MoodsStatics { MOODS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MoodsStatics) {
        Fin::init(&st.TOPICS, arr![arr![arr![Gesture::TALK, Gesture::EXPLAIN, Gesture::GIGGLE], arr![Gesture::NOD, Gesture::GIGGLE, Gesture::LAUGH],
            arr![Gesture::LAUGH, Gesture::LAUGH]], arr![arr![Gesture::EXPLAIN, Gesture::TALK, Gesture::GIGGLE], arr![Gesture::GASP, Gesture::NOD,
            Gesture::GIGGLE], arr![Gesture::GIGGLE, Gesture::GASP]], arr![arr![Gesture::SHAKE, Gesture::TALK, Gesture::SHRUG], arr![Gesture::SHAKE,
            Gesture::NOD, Gesture::GASP], arr![Gesture::CRY, Gesture::SHAKE]], arr![arr![Gesture::POINT, Gesture::EXPLAIN, Gesture::TALK], arr![Gesture::THINK,
            Gesture::NOD, Gesture::SCRATCH], arr![Gesture::GREET, Gesture::GREET]], arr![arr![Gesture::FUME, Gesture::POINT, Gesture::TALK],
            arr![Gesture::SHAKE, Gesture::FUME, Gesture::SHRUG], arr![Gesture::FUME, Gesture::SHRUG]], arr![arr![Gesture::SHY, Gesture::TALK, Gesture::GIGGLE],
            arr![Gesture::SHY, Gesture::NOD, Gesture::GIGGLE], arr![Gesture::SHY, Gesture::ADMIRE]], arr![arr![Gesture::TALK, Gesture::POINT,
            Gesture::EXPLAIN], arr![Gesture::NOD, Gesture::THINK, Gesture::CLAP], arr![Gesture::CLAP, Gesture::WAVE]]]);
        Fin::init(&st.TONES, arr![arr![face::Feel::GLAD, face::Feel::GLAD], arr![face::Feel::CURIOUS, face::Feel::AWE], arr![face::Feel::SAD,
            face::Feel::WORRY], arr![face::Feel::CURIOUS, face::Feel::THINK], arr![face::Feel::ANGRY, face::Feel::DISGUST], arr![face::Feel::FOND,
            face::Feel::FOND], arr![face::Feel::GLAD, face::Feel::CURIOUS]]);
        Fin::init(&st.KINDS, Moods::st().TOPICS.len());
    }
    pub fn hero(g: &Ref<Game>, a: &Ref<Actor>, dt: f64) {
        let f: Ref<Face> = a.face.get();
        let p: Ref<Player> = g.player.get();
        let mut foe: Ref<Actor> = if p.locked_foe() { p.lock.get() } else { Ref::NULL };
        let mut best: f64 = 16.;
        if foe.is_null() || foe.dead() {
            foe = Ref::NULL;
            for m in g.mobs.look() {
                if !m.dead() && m.foe() && m.target() == *a && m.dist(a) < best {
                    best = m.dist(a);
                    foe = m.up_to::<Actor>().clone();
                }
            }
        }
        let e: Arr<f64> = a.eye();
        let v: f64 = hypot(a.m.vx(), a.m.vz());
        let fight: bool = !foe.is_null() || p.combat.get() > 2.;
        let under: bool = g.space.peek().medium(e[0], e[1], e[2]) == 1;
        Moods::st().chill_at.sub(dt);
        if Moods::st().chill_at.get() < 0. {
            Moods::st().chill_at.set(2.);
            let mut n: i32 = 0;
            for w in a.worn.slice() {
                if !w.is_null() { n += 1; }
            }
            Moods::st().chill.set((if g.warmth(a.m.x(), a.m.z()) < -0.55 && g.space.peek().medium(a.m.x(), a.m.y(), a.m.z()) != 2 { 3 - n } else { 0 }) as f64);
        }
        f.set_mood(if a.hp() < a.max() * 0.28 { face::Feel::PAIN } else if under { face::Feel::HOLD } else if a.burning() > 0. { face::Feel::FEAR } else if a.f.peek().tired.get() > 0. || a.f.peek().stamina.get() < a.f.peek().max_stamina.get() * 0.16 { face::Feel::TIRED } else if a.frozen() > 0. || Moods::st().chill.get() > 0. && !fight { face::Feel::COLD } else if fight { face::Feel::FIERCE } else if a.bleeding() > 0. { face::Feel::PAIN } else { face::Feel::CALM });
        if !a.f.peek().attack.peek().is_null() && a.swing_seen.get() != a.f.peek().swing.get() {
            a.swing_seen.set(a.f.peek().swing.get());
            f.feel_4(if a.f.peek().attack.peek().heavy.get() { face::Feel::SHOUT } else { face::Feel::EFFORT },
                if a.f.peek().attack.peek().heavy.get() { 0.45 } else { 0.22 }, 1., 0.04);
        }
        if a.f.peek().guard.get() { f.feel_4(face::Feel::EFFORT, 0.1, 0.7, 0.08); }
        if !a.m.ground() && a.m.vy() < -12. && !p.gliding.get() && !under { f.feel(face::Feel::FEAR, 0.25); }
        if p.gliding.get() { f.feel_4(if a.age() % 9. < 5. { face::Feel::JOY } else { face::Feel::GLAD }, 0.2, 0.8, 0.3); }
        if p.climbing.get() && v < 3. { f.feel_4(face::Feel::EFFORT, 0.15, 0.45, 0.3); }
        let cx: f64 = p.yaw.get().sin() * p.pitch.get().cos();
        let cy: f64 = p.pitch.get().sin();
        let cz: f64 = -p.yaw.get().cos() * p.pitch.get().cos();
        let front: f64 = a.yaw().sin() * cx + a.yaw().cos() * cz;
        let mut gem: Ref<game::Drop> = Ref::NULL;
        if foe.is_null() && g.talking.peek().is_null() {
            for d in g.drops.look() {
                if Rarity::of_stack(d.s.peek()).ordinal() >= 2 && (d.x() - a.m.x()).abs() + (d.z() - a.m.z()).abs() < 5. { gem = d.clone(); }
            }
        }
        let seen: bool = front < -0.35 && !p.first.get() && v < 0.5;
        if !g.talking.peek().is_null() { a.watch(g.talking.peek().up_to::<Actor>()); } else if !foe.is_null() { a.watch(&foe); } else if !gem.is_null()
            && front > -0.3 {
            a.watch_3(gem.x(), gem.y() + 0.2, gem.z());
            if Rarity::of_stack(gem.s.peek()).ordinal() >= 3 { f.feel(face::Feel::AWE, 0.4); }
        } else if seen { a.watch_3(g.cam.x.get(), g.cam.y.get(), g.cam.z.get()); } else if front > 0.1 { a.watch_3(e[0] + cx * 20., e[1] + cy * 14., e[2]
            + cz * 20.); } else { a.watch(&Ref::NULL); }
        // Let quiet breathing carry the idle. Keep the facial reaction and cold-weather exception.
        let still: bool = v < 0.2 && a.m.ground() && !fight && !a.f.peek().busy() && !a.f.peek().guard.get() && !a.f.peek().aiming.get() && !g.build.on.get()
            && g.talking.peek().is_null() && !under && p.boat.peek().is_null() && !a.sitting();
        if !still && a.f.peek().playing(&Gesture::WARM.name()) { a.f.peek().stop_play(); }
        a.idle.set(if still { a.idle.get() + dt } else { 0. });
        if a.idle.get() > a.idle_at.get() && a.f.peek().act().is_null() {
            a.idle.set(0.);
            a.idle_at.set(22. + a.rnd.next_double() * 16.);
            if Moods::st().chill.get() > 0. { a.act(Gesture::WARM); } else if seen { f.feel(if a.rnd.next_boolean() { face::Feel::GLAD } else { face::Feel::CURIOUS }, 1.6); }
        }
    }
    pub fn folk(g: &Ref<Game>, m: &Ref<Mob>, dt: f64) {
        let f: Ref<Face> = m.face.get();
        let p: Ref<Actor> = g.player.peek().a.clone();
        let d: f64 = m.dist(&p);
        let night: bool = g.time.get() < 0.23 || g.time.get() > 0.80;
        f.set_mood(if m.flee() > 0. { face::Feel::FEAR } else if m.hp() < m.max() * 0.35 { face::Feel::PAIN } else if m.trust() < 0. { face::Feel::ANGRY } else if night { face::Feel::SLEEPY } else { m.nature.get() });
        let mut foe: Ref<Actor> = Ref::NULL;
        if m.flee() > 0. {
            for o in g.mobs.look() {
                if o.foe() && !o.dead() && o.dist(m.up_to::<Actor>()) < 13. {
                    foe = o.up_to::<Actor>().clone();
                    break;
                }
            }
        }
        if m.flee() > 0. && foe.is_null() && d < 13. { foe = p.clone(); }
        if !foe.is_null() {
            if (m.age() * 1.9).sin() > 0.2 { m.watch(&foe); } else { m.watch(&Ref::NULL); }
        } else if g.talking.get() == *m { m.watch(&p); } else if !m.mate().is_null() && m.chatting() {
            if (m.age() * 0.8 + m.hx()).sin() > -0.75 { m.watch(m.mate().up_to::<Actor>()); } else { m.watch(&Ref::NULL); }
        } else if d < 6.5 && !p.dead() && (m.age() * 0.55 + m.hz()).sin() > -0.45 { m.watch(&p); } else { m.watch(&Ref::NULL); }
        m.idle.sub(dt);
        if m.idle.get() > 0. || d > 14. { return; }
        m.idle.set(0.5);
        if m.flee() > 0. || !m.f.peek().act().is_null() || p.dead() { return; }
        for o in g.mobs.look() {
            if o.dead() && o.die_age() < 8. && o.dist(m.up_to::<Actor>()) < 8. && !m.mourned.get().same_as(o) {
                m.mourned.set(o.up_to::<Actor>().clone());
                if o.kind.get() == actor::Kind::FOLK {
                    m.cry(&s!("sob"), 1.);
                    m.act(Gesture::CRY);
                } else if o.foe() {
                    m.cry(&s!("gasp"), 0.8);
                    m.act(Gesture::GASP);
                }
                return;
            }
        }
        if d < 6. && g.talking.get() != *m && m.trust() >= 0. {
            let mut best: i32 = if g.player.peek().tool().is_null() { 0 } else { g.player.peek().tool().rarity.get().ordinal() };
            for w in p.worn.slice() {
                if !w.is_null() { best = max(best, w.rarity.get().ordinal()); }
            }
            if best >= 3 && g.clock.get() > m.amazed.get() {
                m.amazed.set(g.clock.get() + 70. + m.rnd.next_double() * 60.);
                m.tell(&s!("awe"), &s!("gasp"), 0.8);
                m.act(if best == 4 { Gesture::ADMIRE } else { Gesture::GASP });
                if best == 3 { f.feel(face::Feel::AWE, 2.5); }
            } else if p.hp() < p.max() * 0.4 {
                f.feel(face::Feel::WORRY, 1.5);
                if g.clock.get() > m.amazed.get() {
                    m.amazed.set(g.clock.get() + 60.);
                    m.tell(&s!("warn"), &Str::NULL, 0.9);
                }
            }
        }
    }
    /// One beat of a conversation: speaking or listening, and laughing or parting at the end.
    pub fn chat(m: &Ref<Mob>, speaks: bool, topic: i32, end: bool) -> bool {
        let t: Arr<Arr<Gesture>> = Moods::st().TOPICS[topic].clone();
        let k: Gesture = if end { t[2][if speaks { 0 } else { 1 }] } else { t[if speaks { 0 } else { 1 }].clone()[m.rnd.next_int_below(3)] };
        m.act(k);
        if Moods::g(m).voices.turn(m, topic, end) {
            m.face.peek().feel(Moods::st().TONES[topic][if speaks { 0 } else { 1 }], k.seconds.get() * 0.8);
            return true;
        }
        if speaks && !end {
            m.say(k.seconds.get() * 0.9);
            m.face.peek().feel(Moods::st().TONES[topic][0], k.seconds.get());
            m.cry(&s!("folk"), 0.5);
        } else if !end { m.face.peek().feel(Moods::st().TONES[topic][1], k.seconds.get() * 0.8); }
        if k == Gesture::LAUGH || k == Gesture::GIGGLE { m.cry(&s!("laugh"), if k == Gesture::LAUGH { 0.7 } else { 0.35 }); }
        if k == Gesture::CRY { m.cry(&s!("sob"), 0.6); }
        if k == Gesture::GASP { m.cry(&s!("gasp"), 0.5); }
        false
    }
    pub fn g(m: &Ref<Mob>) -> Ref<Game> { m.g.clone() }
}

