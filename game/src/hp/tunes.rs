#[allow(unused_imports)]
use crate::prelude::*;

/// What is heard of the place itself: wind, birds, water and caves, far calls of animals that live there, and now and then music that fits where the hero is.
/// Music never goes round in circles: a piece swells up out of the quiet, is heard once, dies away, and for some minutes there is only the world itself.
#[derive(Default)]
#[repr(C)]
pub struct Tunes {
    pub g: Fin<Ref<Game>>,
    pub t: Var<f64>,
    pub call_t: Var<f64>,
    pub mood_t: Var<f64>,
    pub water: Var<f64>,
    pub beat_t: Var<f64>,
    pub mood: Var<Str>,
    pub next: Var<Str>,
    pub was_dead: Var<bool>,
    /// Seconds of nothing but the world until the next piece.
    pub quiet: Var<f64>,
    pub enough: Var<f64>,
    pub since: Var<f64>,
    pub still: Var<f64>,
    pub drift: Var<f64>,
    pub playing: Var<Str>,
    pub fading: Var<bool>,
}
impl rt::Obj for Tunes {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 417, name: "hp.Tunes", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.g, to); }
}
#[allow(dead_code)]
impl Tunes {
    pub fn new(g: &Ref<Game>) -> Ref<Tunes> {
        let it = Ref::<Tunes>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        self.call_t.set(12.);
        self.mood.set(s!("tune_title"));
        self.next.set(self.mood.get());
        self.quiet.set(2.);
        self.since.set(999.);
        self.still.set(1.);
        Fin::init(&self.g, g.clone());
    }
    /// The piece of music for this moment.
    pub fn mood(&self, night: bool, cave: bool) -> Str {
        if self.g.state.get() == Game::TITLE { return s!("tune_title"); }
        if self.g.battle.get() > 0. {
            for m in self.g.mobs.look() {
                if !m.dead() && m.foe() && m.dist(&self.g.player.peek().a) < 45. && (m.role() == Dungeon::BOSS || m.kind.get() == actor::Kind::DRAGON
                    || m.kind.get() == actor::Kind::QUEEN) { return s!("tune_boss"); }
            }
            return s!("tune_battle");
        }
        if !self.g.delve.inside.peek().is_null() { return s!("tune_dungeon"); }
        if cave { return s!("tune_cave"); }
        if !self.g.world.peek().main.town_at(self.g.player.peek().a.m.x(), self.g.player.peek().a.m.z(),
            6.).is_null() { return if night { s!("tune_inn") } else { s!("tune_town") }; }
        if night { s!("tune_night") } else { s!("tune_day") }
    }
    /// The same moment, but told by music of its own if the player has put some there: the land the hero is in, a siege of a certain monster, the lizards'
    /// halls.
    pub fn own(&self, m: &Str) -> Str {
        if self.g.state.get() != Game::PLAY { return m.clone(); }
        if !self.g.places.here.peek().is_null() && self.g.places.here.peek().site.type_.get() == place::Type::DEEPWELL && !Tunes::fight(m)
            && self.g.sound.knows(&s!("tune_deepwell")) { return s!("tune_deepwell"); }
        let b: i32 = self.g.world.peek().biome(self.g.cam.x.get(), self.g.cam.z.get());
        let open: bool = m.equals(&s!("tune_day")) || m.equals(&s!("tune_night"));
        if open && b >= 0 && b < Gen::st().BIOMES.len() {
            let s: Str = cat!("tune_", Music::key(&Gen::st().BIOMES[b]));
            if m.equals(&s!("tune_night")) && Music::has(&cat!(s, "night")) { return cat!(s, "night"); }
            if Music::has(&s) { return s; }
        }
        if m.equals(&s!("tune_boss")) {
            for q in self.g.mobs.look() {
                if !q.dead() && q.foe() && q.dist(&self.g.player.peek().a) < 45. && Music::has(&cat!("tune_",
                    Music::key(&q.kind.get().model))) { return cat!("tune_", Music::key(&q.kind.get().model)); }
            }
        }
        m.clone()
    }
    pub fn update(&self, dt: f64, cave: f64, under: bool, murmur: f64, roar: f64) {
        let a: Ref<Audio> = self.g.sound.clone();
        let me: Ref<Actor> = self.g.player.peek().a.clone();
        if me.dead() != self.was_dead.get() {
            self.was_dead.set(me.dead());
            if self.was_dead.get() { a.ui(&s!("lost"), 0.8, 1.); }
        }
        let weak: bool = !me.dead() && self.g.state.get() == Game::PLAY && !self.g.creative.get() && me.hp() <= min(5., me.max() * 0.25);
        self.beat_t.sub(dt);
        if weak && self.beat_t.get() < 0. {
            self.beat_t.set(0.55 + me.hp() * 0.09);
            a.ui(&s!("heart"), 0.8, 1.);
        }
        self.t.sub(dt);
        if self.t.get() > 0. || self.g.state.get() == Game::LOADING { return; }
        self.t.set(0.5);
        self.water.add((murmur - self.water.get()) * 0.4);
        let out: f64 = 1. - cave;
        let high: f64 = min(1., max(0., (self.g.cam.y.get() - Blocks::SEA as f64 - 30.) / 150.));
        let night: bool = (self.g.sky.day.get() as f64) < 0.3;
        let morning: bool = self.g.time.get() > 0.19 && self.g.time.get() < 0.30;
        let b: i32 = max(0, self.g.world.peek().biome(self.g.cam.x.get(), self.g.cam.z.get()));
        self.drift.add(0.5);
        let near: f64 = 0.85 + 0.30 * self.still.get();
        let gust: f64 = 0.82 + 0.18 * (self.drift.get() * 0.061).sin() + 0.12 * (self.drift.get() * 0.147 + 2.).sin();
        let song: f64 = 0.80 + 0.20 * (self.drift.get() * 0.043 + 1.).sin() + 0.14 * (self.drift.get() * 0.111).sin();
        let bare: bool = b == 4 || b == 7 || b == 9 || b == 17;
        let inside: bool = !self.g.delve.inside.peek().is_null();
        a.loop_(&s!("wind"), &s!("wind"), if under { 0. } else { out * (0.18 + high * 0.75 + (if bare { 0.15 } else { 0. })) * near * gust * crate::weather_live::wind_bed() }, false);
        a.loop_(&s!("life"), &(if morning { s!("dawn") } else if night { s!("night") } else { s!("birds") }),
            if under { 0. } else { out * (if bare { 0.10 } else { 0.55 }) * (1. - high) * near * song }, false);
        a.loop_(&s!("falls"), &s!("falls"), if under { 0.1 } else { min(1., roar * 1.3) }, false);
        a.loop_(&s!("cave"), &(if inside { s!("dungeon") } else { s!("cave") }), if under { 0. } else { cave * 0.6 * near * gust }, false);
        a.loop_(&s!("water"), &(if under { s!("under") } else if b == 10 { s!("sea") } else { s!("river") }), if under { 0.7 } else { self.water.get() * 0.7 },
            false);
        let m: Str = self.own(&self.mood(night, cave > 0.6));
        if !m.equals(&self.next.get()) {
            self.next.set(m.clone());
            self.mood_t.set(0.);
        }
        self.mood_t.add(0.5);
        // a step across a border is not a change of scene, a fight is
        if !self.next.peek().equals(&self.mood.get()) && (self.mood_t.get() > 4. || self.g.battle.get() > 0.
            || self.g.state.get() == Game::TITLE) { self.mood.set(self.next.get()); }
        self.music(&a, 0.5);
        self.call_t.sub(0.5);
        if self.call_t.get() < 0. && self.g.state.get() == Game::PLAY && out > 0.7 && !under {
            self.call_t.set(16. + self.g.rnd.next_double() * 34.);
            self.call(b, night, morning);
        }
    }
    pub fn some(&self, a: f64, b: f64) -> f64 { a + self.g.rnd.next_double() * (b - a) }
    /// How long the world is heard alone after a piece.
    pub fn pause(&self, m: &Str) -> f64 {
        match m.as_str() {
            "tune_title" => { self.some(7., 14.) }
            "tune_town" | "tune_inn" | "tune_deepwell" => { self.some(70., 170.) }
            "tune_dungeon" => { self.some(60., 150.) }
            "tune_cave" => { self.some(110., 260.) }
            "tune_night" => { self.some(150., 330.) }
            _ => { self.some(110., 280.) }
        }
    }
    pub fn fight(m: &Str) -> bool { m.equals(&s!("tune_battle")) || m.equals(&s!("tune_boss")) }
    pub fn music(&self, a: &Ref<Audio>, dt: f64) {
        let left: f64 = a.left(&s!("music"));
        let on: bool = left > 0.;
        let fight: bool = Tunes::fight(self.mood.peek());
        if self.g.state.get() == Game::PLAY && !fight && self.g.choir.near(&self.g.player.peek().a, 55.) {
            // the village makes its own music
            if on {
                if !self.fading.get() { self.end(a, 4., self.some(30., 70.)); }
            } else { self.quiet.set(max(self.quiet.get(), 25.)); }
            return;
        }
        self.quiet.sub(dt);
        self.since.set(if on { 0. } else { self.since.get() + dt });
        self.still.add(((if on { 0 } else { 1 }) as f64 - self.still.get()) * 0.06);
        if on {
            self.enough.sub(dt);
            if self.playing.peek().equals(&self.mood.get()) || Tunes::fight(self.playing.peek()) && fight || self.playing.peek().equals(&s!("tune_day"))
                && self.mood.peek().equals(&s!("tune_night")) || self.playing.peek().equals(&s!("tune_night")) && self.mood.peek().equals(&s!("tune_day")) {
                if left < 9. || self.enough.get() < 0. {
                    self.end(a, (if fight { 3 } else { 9 }) as f64, if fight { self.some(1., 3.) } else { self.pause(self.mood.peek()) });
                }
            } else {
                self.end(a, if fight { 1.2 } else {
                    (if self.g.state.get() == Game::TITLE || self.playing.peek().equals(&s!("tune_title")) { 3 } else { 7 }) as f64
                }, if fight { 0. } else if Tunes::fight(self.playing.peek()) { self.some(45., 110.) } else { self.some(20., 60.) });
            }
            return;
        }
        if !self.playing.peek().is_null() && !Tunes::fight(self.playing.peek()) && !self.mood.peek().equals(&self.playing.get()) && !fight
            && self.since.get() > 45. && self.quiet.get() > 25. && !self.mood.peek().equals(&s!("tune_day")) && !self.mood.peek().equals(&s!("tune_night")) {
            self.quiet.set(self.some(5., 20.));
            self.playing.set(Str::NULL);
        }
        // a town, a cave or a dungeon greets whoever comes in
        if self.quiet.get() > 0. && !fight { return; }
        if a.track(&s!("music"), &self.land(self.mood.peek()), if fight { 0.85 } else { 0.7 },
            if fight { 1.2 } else if self.g.state.get() == Game::TITLE { 2.5 } else { 8. }) {
            self.playing.set(self.mood.get());
            self.enough.set(if fight { 999. } else { self.some(120., 210.) });
            self.fading.set(false);
        } else { self.quiet.set(5.); }
    }
    /// Pieces that belong to a land, played in turn with the ones for everywhere.
    pub fn land(&self, m: &Str) -> Str {
        if !m.equals(&s!("tune_day")) && !m.equals(&s!("tune_night")) || self.g.state.get() != Game::PLAY { return m.clone(); }
        let b: i32 = self.g.world.peek().biome(self.g.cam.x.get(), self.g.cam.z.get());
        let s: Str = match b {
            7 | 9 => { s!("tune_snow") }
            4 | 17 => { s!("tune_desert") }
            1 | 2 | 3 | 6 | 8 | 16 | 18 => { s!("tune_forest") }
            _ => { Str::NULL }
        };
        if !s.is_null() && !Music::has(m) && self.g.sound.knows(&s) && self.g.rnd.next_int_below(5) < 3 { s.clone() } else { m.clone() }
    }
    pub fn end(&self, a: &Ref<Audio>, seconds: f64, then: f64) {
        if self.fading.get() {
            if Tunes::fight(self.mood.peek()) && !Tunes::fight(self.playing.peek()) { a.fade(&s!("music"), 1.); }
            return;
        }
        self.fading.set(true);
        a.fade(&s!("music"), seconds);
        self.quiet.set(seconds + then);
    }
    /// An animal calls from far away: one that really is there if there is one, else one that lives in this land.
    pub fn call(&self, b: i32, night: bool, morning: bool) {
        for m in self.g.mobs.look() {
            if !m.dead() && m.dist(&self.g.player.peek().a) > 18. {
                if night && m.kind.get() == actor::Kind::WOLF {
                    self.far(&s!("howl"), m.m.x(), m.m.y() + 1., m.m.z());
                    return;
                }
                if morning && m.kind.get() == actor::Kind::HEN {
                    self.far(&s!("rooster"), m.m.x(), m.m.y() + 1., m.m.z());
                    return;
                }
                if !night && m.kind.get() == actor::Kind::DEER && self.g.rnd.next_int_below(3) == 0 {
                    self.far(&s!("elk"), m.m.x(), m.m.y() + 1., m.m.z());
                    return;
                }
            }
        }
        let wood: bool = b == 1 || b == 2 || b == 3 || b == 8 || b == 16;
        let wet: bool = b == 14 || b == 6 || self.water.get() > 0.25;
        let cold: bool = b == 7 || b == 9;
        let s: Str = if night {
            if wood { if self.g.rnd.next_int_below(3) == 0 { s!("howl") } else { s!("owl") } } else if wet { s!("frog") } else if cold { s!("howl") } else { Str::NULL }
        } else if wood || cold || b == 15 || b == 17 { s!("raven") } else { Str::NULL };
        if s.is_null() { return; }
        let w: f64 = self.g.rnd.next_double() * PI * 2.;
        let d: f64 = if s.equals(&s!("howl")) { 55. } else { 24. + self.g.rnd.next_double() * 14. };
        self.far(&s, self.g.cam.x.get() + w.cos() * d, self.g.cam.y.get() + 5., self.g.cam.z.get() + w.sin() * d);
    }
    pub fn far(&self, s: &Str, x: f64, y: f64, z: f64) {
        let dx: f64 = x - self.g.cam.x.get();
        let dz: f64 = z - self.g.cam.z.get();
        let d: f64 = hypot(dx, dz);
        let k: f64 = if d > 40. { 40. / d } else { 1. };
        self.g.sound.at(s, self.g.cam.x.get() + dx * k, y, self.g.cam.z.get() + dz * k, 1., 0.94 + self.g.rnd.next_double() * 0.12);
    }
}

