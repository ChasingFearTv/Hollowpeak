#[allow(unused_imports)]
use crate::prelude::*;

/// Spoken words. Every voice is one long recording with a list of its lines, sorted by what they are for (a greeting, a rumour, a cry for help). A voice is
/// read when it is first needed;
/// until then, and for whatever a voice has no words for, people make the sounds they always made. What somebody says is also written above their head.
#[derive(Default)]
#[repr(C)]
pub struct Voices {
    pub g: Fin<Ref<Game>>,
    pub books: Fin<Map<Str, Ref<Book>>>,
    pub lately: Fin<Map<Str, Deque<i32>>>,
    pub now: Fin<List<Ref<Said>>>,
    pub rnd: Fin<Random>,
    /// How many lines were spoken since the start, for tests.
    pub count: Var<i32>,
    pub last: Var<Str>,
    pub clock: Var<f64>,
    pub cry_at: Var<f64>,
    pub talk_at: Var<f64>,
    pub fight: Var<f64>,
    pub dark: Var<f64>,
    pub lit: Var<f64>,
    pub away: Var<f64>,
    pub idle_at: Var<f64>,
    pub low_was: Var<f64>,
    pub time: Var<f64>,
    pub look: Var<f64>,
    pub next: Fin<Map<Str, f64>>,
    pub known: Fin<Set<Ref<Mob>>>,
    pub sampled: Var<Str>,
    pub taste: Var<i32>,
}
impl rt::Obj for Voices {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 421, name: "hp.Voices", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.books, to);
        rt::cycles::see(&self.lately, to);
        rt::cycles::see(&self.now, to);
        rt::cycles::see(&self.rnd, to);
        rt::cycles::see(&self.next, to);
        rt::cycles::see(&self.known, to);
    }
}
/// What all of `Voices` share.
#[derive(Default)]
pub struct VoicesStatics {
    /// The voices the hero can have, in the order of Person.voiceSet.
    pub HERO: Fin<Arr<Str>>,
}
static VOICES_STATICS: rt::shared::Statics<VoicesStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Voices {
    #[inline]
    pub fn st() -> &'static VoicesStatics { VOICES_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static VoicesStatics) {
        Fin::init(&st.HERO, arr![s!("Classic"), s!("Brave"), s!("Cool"), s!("Noble"), s!("Gruff"), s!("Cheeky")]);
    }
    pub fn new(g: &Ref<Game>) -> Ref<Voices> {
        let it = Ref::<Voices>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.books, Map::new());
        Fin::init(&self.lately, Map::new());
        Fin::init(&self.now, List::new());
        Fin::init(&self.rnd, Random::fresh());
        self.last.set(s!(""));
        self.talk_at.set(14.);
        self.lit.set(99.);
        self.away.set(99.);
        self.idle_at.set(140.);
        self.low_was.set(1.);
        self.time.set(-1.);
        Fin::init(&self.next, Map::new());
        Fin::init(&self.known, Set::new());
        self.taste.set(-1);
        Fin::init(&self.g, g.clone());
    }
    pub fn book(&self, v: &Str) -> Map<Str, Arr<Ref<Line>>> {
        let mut b: Ref<Book> = self.books.get(v);
        if b.is_null() {
            b = Book::new();
            self.books.put_quiet(v.clone(), b.clone());
            let n: Ref<Book> = b.clone();
            self.g.jobs.submit(-50, &{
                let n = n.clone();
                let v = v.clone();
                let this = me(self);
                fun!(move || {
                    {
                        let end = attempt(|| -> Flow<()> {
                            n.lines.set(this.read(&v));
                            #[allow(unreachable_code)] Flow::On
                        });
                        match end {
                            Ok(Flow::On) => {}
                            #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                            Err(e) if e.is(Catch::Exception) => {
                                n.lines.set(Map::linked());
                                Log::info(&cat!("cannot read the voice ", v, ": ", e));
                            }
                            Err(e) => e.throw(),
                        }
                    }
                })
            });
        }
        b.lines.get()
    }
    pub fn read(&self, v: &Str) -> Map<Str, Arr<Ref<Line>>> {
        let d: Path = Gpu::st().res.peek().resolve(&s!("voices"));
        let q: Ref<Qoa> = Qoa::open(&Files::read_all_bytes(&d.resolve(&cat!(v, ".qoa"))));
        let s: Arr<i16> = q.all();
        let m: Map<Str, List<Ref<Line>>> = Map::new();
        let mut i: i32 = 0;
        for l in Files::read_all_lines(&d.resolve(&cat!(v, ".txt"))).iter() {
            let p: Arr<Str> = l.split_most(&s!("\\|"), 4);
            if p.len() < 4 { continue; }
            let a: i32 = parse_int(&p[1].clone());
            let b: i32 = min(s.len(), parse_int(&p[2].clone()));
            if b - a < 400 { continue; }
            let n: Str = cat!("say_", v, rt::num::inc(&mut i));
            self.g.sound.define_3(&n, &s.copy_of_range(a, b), q.rate.get());
            m.compute_if_absent(p[0].clone(), |k: &Str| List::new()).add(Line::new(&n, &p[3], (b - a) as f64 / q.rate.get() as f64));
        }
        let o: Map<Str, Arr<Ref<Line>>> = Map::new();
        m.for_each(|k: &Str, l: &List<Ref<Line>>| { o.put(k.clone(), l.to_arr()); });
        o
    }
    /// The voice of this person, or null for children, robbers and whoever does not use words.
    pub fn of(&self, m: &Ref<Mob>) -> Str {
        if m.kind.get() != actor::Kind::FOLK || m.job() == Job::CHILD || m.outlaw() || !m.road.peek().is_null()
            && m.road.peek().part.get().crook() { return Str::NULL; }
        if m.lizard() >= 0 { return if m.lizard() == 1 || m.lizard() == 3 { s!("l2") } else { s!("l1") }; }
        if m.person.peek().is_null() { return Str::NULL; }
        let old: bool = m.years.get() >= 58;
        if !old && m.job() != Job::GUARD && floor_mod((Dialogue::seed(m) as u32 >> 8) as i32,
            5) < 2 { return if m.person.peek().female.get() { s!("w3") } else { s!("m3") }; }
        if m.person.peek().female.get() { if old { s!("w2") } else { s!("w1") } } else if m.job() == Job::GUARD { s!("g1") } else if old { s!("m2") } else { s!("m1") }
    }
    pub fn hero(&self) -> Str {
        let p: Ref<Person> = if self.g.player.peek().is_null() { Ref::NULL } else { self.g.player.peek().a.person.get() };
        if p.is_null() || p.voice_set.get() <= 0 || p.voice_set.get() >= Voices::st().HERO.len() { Str::NULL } else { cat!("h", p.voice_set.get()) }
    }
    pub fn speaking(&self, a: &Ref<Actor>) -> bool {
        for s in self.now.look() {
            if s.who.get() == *a { return true; }
        }
        false
    }
    pub fn pick(&self, v: &Str, kind: &Str) -> Ref<Line> {
        let b: Map<Str, Arr<Ref<Line>>> = self.book(v);
        let l: Arr<Ref<Line>> = if b.is_null() { Arr::NULL } else { b.get(kind) };
        if l.is_null() { return Ref::NULL; }
        let q: Deque<i32> = self.lately.compute_if_absent(cat!(v, kind), |k: &Str| Deque::new());
        let mut i: i32 = Default::default();
        loop {
            i = self.rnd.next_int_below(l.len());
            if !(q.contains(&i)) { break; }
        }
        q.add(i);
        if q.size() > min(8, l.len() * 2 / 3) { q.poll(); }
        if q.size() >= l.len() { q.poll(); }
        l[i].clone()
    }
    /// Says one line of a kind. Returns how long it takes, or 0 when there are no words for it.
    pub fn speak(&self, a: &Ref<Actor>, v: &Str, kind: &Str, loud: f64, pitch: f64, shown: bool) -> f64 {
        if v.is_null() { return 0.; }
        let l: Ref<Line> = self.pick(v, kind);
        if l.is_null() { return 0.; }
        self.play_line(a, v, kind, &l, loud, pitch, shown)
    }
    pub fn play_line(&self, a: &Ref<Actor>, v: &Str, kind: &Str, l: &Ref<Line>, loud: f64, mut pitch: f64, shown: bool) -> f64 {
        pitch = max(0.86, min(1.16, pitch));
        self.hush(a);
        let s: Ref<Said> = Said::new();
        s.who.set(a.clone());
        s.text.set(l.text.clone());
        s.name.set(l.name.clone());
        s.left.set(s.all.put(l.seconds / pitch));
        s.shown.set(shown);
        self.now.add(s.clone());
        self.count.add(1);
        self.last.set(cat!(v, " ", kind, ": ", l.text));
        self.g.sound.at(&l.name, a.m.x(), a.m.y() + 1.6, a.m.z(), min(1., loud * 1.25) * self.g.opt.voices.get() as f64, pitch);
        a.say(s.left.get() * 0.92);
        s.left.get()
    }
    /// Select once. The menu and the playback callback use the very same line.
    pub fn answer(&self, m: &Ref<Mob>, after: f64) {
        let voice: Str = self.of(m);
        let turn: i32 = m.visits.inc();
        let mood: i32 = Dialogue::mood(m);
        let time: i32 = if self.g.time.get() < 0.23 || self.g.time.get() > 0.80 { 1 } else if self.g.time.get() < 0.42 { 0 } else { -1 };
        let hurt: bool = self.g.player.peek().a.hp() < self.g.player.peek().a.max() * 0.45;
        let regional: bool = s!("m3").equals(&voice) || s!("w3").equals(&voice);
        let kind: Str = if m.trust() < 0. { s!("grumble") } else if hurt && regional { s!("hurt") } else if m.trust() >= 2.
            && regional { s!("friend") } else if mood == 1 && regional { s!("rude") } else if mood == 2
            && regional { s!("haste") } else if time == 0 { s!("morning") } else if time == 1 { s!("evening") } else { s!("hello") };
        let mut selected: Ref<Line> = Ref::NULL;
        if !voice.is_null() && !self.book(&voice).is_null() && (turn % 2 == 0 || regional && turn % 5 == 3) {
            selected = self.pick(&voice, &kind);
            if !selected.is_null() && selected.text.equals(&m.response.get()) { selected = Ref::NULL; }
        }
        let mut text: Str = if selected.is_null() && m.trust() >= 0. && turn % 3 == 1 { m.line() } else { Str::NULL };
        if !selected.is_null() { text = selected.text.clone(); } else if text.is_null() || text.equals(&m.response.get()) {
            text = Dialogue::text(m, m.written.inc(), hurt, time);
            if text.equals(&m.response.get()) { text = Dialogue::text(m, m.written.inc(), hurt, time); }
        }
        m.response.set(text.clone());
        let recorded: Ref<Line> = selected.clone();
        let visit: i32 = m.visits.get();
        self.hush(m.up_to::<Actor>());
        let deliver: Fun<dyn Fn()> = {
            let m = m.clone();
            let recorded = recorded.clone();
            let voice = voice.clone();
            let kind = kind.clone();
            let this = me(self);
            fun!(move || {
                if this.g.talking.get() != m || m.dead() || m.visits.get() != visit { return; }
                if !recorded.is_null() {
                    this.play_line(m.up_to::<Actor>(), &voice, &kind, &recorded, 0.9, 1. + (m.tone() - 1.) * 0.25, false);
                } else {
                    m.say(min(4., 1. + m.response.peek().len() as f64 * 0.045));
                    this.g.sound.at(&cat!("folk", m.sex()), m.m.x(), m.m.y() + 1.2, m.m.z(), 0.45 * this.g.opt.voices.get() as f64, m.tone());
                }
            })
        };
        if after > 0. { self.g.later(after + 0.15, &deliver); } else { (deliver)(); }
    }
    pub fn hush(&self, a: &Ref<Actor>) {
        {
            let i: Walk<Ref<Said>> = Walk::new(&self.now);
            while i.has_next() {
                let s: Ref<Said> = i.next();
                if s.who.get() == *a {
                    if !s.name.peek().is_null() { self.g.sound.stop(s.name.peek()); }
                    i.remove();
                }
            }
        }
    }
    pub fn clear(&self) {
        for s in self.now.look() {
            if !s.name.peek().is_null() { self.g.sound.stop(s.name.peek()); }
        }
        self.now.clear();
    }
    /// A person says something of this kind. Returns false when they have no words for it, so that the caller can fall back to a sound.
    pub fn person(&self, m: &Ref<Mob>, kind: &Str, loud: f64) -> bool {
        let v: Str = self.of(m);
        if v.is_null() { return false; }
        let d: f64 = m.dist(&self.g.player.peek().a);
        if d > 24. { return true; }
        let urgent: bool = kind.equals(&s!("fear")) || kind.equals(&s!("help"));
        let b: Map<Str, Arr<Ref<Line>>> = self.book(&v);
        if b.is_null() || !b.contains_key(kind) { return false; }
        if self.speaking(m.up_to::<Actor>()) && !urgent { return true; }
        let mut others: i32 = 0;
        for s in self.now.look() {
            if !s.who.get().same_as(m) && s.who.get() != self.g.player.peek().a && s.who.peek().dist(m.up_to::<Actor>()) < 14. { others += 1; }
        }
        if others > (if urgent { 1 } else { 2 }) { return true; }
        // not everybody at once
        self.speak(m.up_to::<Actor>(), &v, kind, loud, 1. + (m.tone() - 1.) * 0.35, true) > 0.
    }
    /// Words nobody has recorded: written above the head, and heard as a murmur.
    pub fn write(&self, m: &Ref<Mob>, text: &Str, loud: f64) {
        if m.dist(&self.g.player.peek().a) > 24. { return; }
        self.hush(m.up_to::<Actor>());
        let s: Ref<Said> = Said::new();
        s.who.set(m.up_to::<Actor>().clone());
        s.text.set(text.clone());
        s.left.set(s.all.put(1.2 + text.len() as f64 * 0.055));
        s.shown.set(true);
        self.now.add(s.clone());
        self.count.add(1);
        self.last.set(cat!("written: ", text));
        m.say(s.left.get() * 0.8);
        self.g.sound.at(&cat!("folk", m.sex()), m.m.x(), m.m.y() + 1.2, m.m.z(), loud * self.g.opt.voices.get() as f64, m.tone());
    }
    /// Sings or hums a recorded part, from so many seconds into it. A null name only moves the mouth.
    pub fn sing(&self, m: &Ref<Mob>, sound: &Str, seconds: f64, from: f64, loud: f64, title: &Str, open: bool) {
        self.hush(m.up_to::<Actor>());
        let s: Ref<Said> = Said::new();
        s.who.set(m.up_to::<Actor>().clone());
        s.text.set(if title.is_null() { s!("") } else { title.clone() });
        s.name.set(sound.clone());
        s.left.set(s.all.put(seconds));
        s.shown.set(!title.is_null());
        self.now.add(s.clone());
        if !sound.is_null() {
            self.g.sound.at_7(sound, m.m.x(), m.m.y() + 1.6, m.m.z(), loud * self.g.opt.voices.get() as f64, 1., from);
        }
        if open { m.say(seconds * 0.97); }
    }
    pub fn quiet(&self, a: &Ref<Actor>) { self.hush(a); }
    pub fn left(&self, a: &Ref<Actor>) -> f64 {
        for s in self.now.look() {
            if s.who.get() == *a { return s.left.get(); }
        }
        0.
    }
    /// One beat of a conversation between two people: whoever's turn it is says a line, and then it is the other one's turn to answer. Returns false when
    /// words are not possible here.
    pub fn turn(&self, m: &Ref<Mob>, topic: i32, end: bool) -> bool {
        let o: Ref<Mob> = m.mate();
        if o.is_null() || m.dist(&self.g.player.peek().a) > 18. || self.of(m).is_null() || self.of(&o).is_null() || self.book(&self.of(m)).is_null()
            || self.book(&self.of(&o)).is_null() { return false; }
        if self.speaking(m.up_to::<Actor>()) || self.speaking(o.up_to::<Actor>()) { return true; }
        if !m.teller.get() { return true; }
        let mut kind: Str = Default::default();
        let k: i32 = m.step.get();
        if end {
            kind = if topic == 0 && k > 0 { s!("joke") } else if k > 1 && self.rnd.next_int_below(3) > 0 { s!("bye") } else { Str::NULL };
        } else if topic == 5 { kind = if k % 2 == 0 { s!("care") } else { s!("back") }; } else if topic == 0 {
            kind = if k % 2 == 0 { s!("gossip") } else if self.rnd.next_boolean() { s!("joke") } else { s!("reply") };
        } else { kind = if k % 2 == 0 { s!("gossip") } else { s!("reply") }; }
        if !kind.is_null() {
            let own: Str = if kind.equals(&s!("gossip")) || kind.equals(&s!("care")) { self.g.gossip.tell(m, &o, topic) } else { Str::NULL };
            if !own.is_null() { self.write(m, &own, 0.5); } else if !self.person(m, &kind, 0.62) { self.write(m, &Dialogue::fallback(&kind,
                self.rnd.next_int_below(3)), 0.4); }
        }
        m.teller.set(false);
        o.teller.set(true);
        if !end { o.set_turn_t(self.left(m.up_to::<Actor>()) + 0.15 + self.rnd.next_double() * 0.5); }
        m.step.set(o.step.put(k + 1));
        let stay: f64 = self.left(m.up_to::<Actor>()) + (if end { 0.8 } else { 3.4 });
        m.set_chat(max(m.chat(), stay));
        o.set_chat(max(o.chat(), stay));
        true
    }
    // ------------------------------------------------------------ the hero
    /// A cry of the hero in a fight. Returns false for the classic voice, which has sounds of its own.
    pub fn yell(&self, kind: &Str, loud: f64) -> bool {
        let v: Str = self.hero();
        if v.is_null() { return false; }
        if self.book(&v).is_null() { return false; }
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        if kind.equals(&s!("die")) {
            self.speak(&a, &v, kind, loud, a.pitch(), false);
            return true;
        }
        if self.clock.get() < self.cry_at.get() || self.speaking(&a) && kind.equals(&s!("attack")) { return true; }
        self.cry_at.set(self.clock.get() + (if kind.equals(&s!("attack")) { 1.1 } else { 0.5 }));
        self.speak(&a, &v, kind, loud, a.pitch(), false) > 0.
    }
    pub fn gap(k: &Str) -> f64 {
        match k.as_str() {
            "level" => { 0. }
            "hello" => { 8. }
            "loot" | "low" | "win" => { 45. }
            "heal" => { 35. }
            "boss" => { 60. }
            "idle" => { 150. }
            _ => { 260. }
        }
    }
    /// The hero says something about what is going on, but not too often. Returns how long it takes, 0 when they keep it to themselves.
    pub fn remark(&self, kind: &Str) -> f64 {
        let v: Str = self.hero();
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        if v.is_null() || !self.g.opt.remarks.get() || a.dead() || self.g.state.get() != Game::PLAY || self.speaking(&a) || self.book(&v).is_null()
            || self.clock.get() < self.next.get_or_default(kind, 0.) || self.clock.get() < self.talk_at.get() && !kind.equals(&s!("level"))
            && !kind.equals(&s!("hello")) && !kind.equals(&s!("boss")) { return 0.; }
        let s: f64 = self.speak(&a, &v, kind, 0.75, a.pitch(), true);
        self.next.put_quiet(kind.clone(), self.clock.get() + Voices::gap(kind) * (0.8 + self.rnd.next_double() * 0.5));
        self.talk_at.set(self.clock.get() + s + 12.);
        s
    }
    pub fn update(&self, dt: f64, cave: f64) {
        self.clock.add(dt);
        {
            let i: Walk<Ref<Said>> = Walk::new(&self.now);
            while i.has_next() {
                'c1: {
                    let s: Ref<Said> = i.next();
                    s.left.sub(dt);
                    if s.left.get() <= 0. {
                        i.remove();
                        break 'c1;
                    }
                    if s.who.peek().dead() && s.who.get() != self.g.player.peek().a {
                        if !s.name.peek().is_null() { self.g.sound.stop(s.name.peek()); }
                        i.remove();
                        break 'c1;
                    }
                    if !s.name.peek().is_null() {
                        self.g.sound.move_(s.name.peek(), s.who.peek().m.x(), s.who.peek().m.y() + 1.6, s.who.peek().m.z());
                    }
                }
            }
        }
        self.look.sub(dt);
        if self.look.get() > 0. { return; }
        let el: f64 = 0.5 - self.look.get();
        self.look.set(0.5);
        for m in self.g.mobs.look() {
            if !m.dead() && m.kind.get() == actor::Kind::FOLK && m.dist(&self.g.player.peek().a) < 10. {
                let voice: Str = self.of(m);
                if !voice.is_null() { self.book(&voice); }
            }
        }
        let v: Str = self.hero();
        if v.is_null() { return; }
        self.book(&v);
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        if a.dead() {
            self.fight.set(0.);
            self.low_was.set(1.);
            return;
        }
        let h: f64 = a.hp() / max(1., a.max());
        if h < 0.28 && self.low_was.get() >= 0.28 { self.remark(&s!("low")); }
        self.low_was.set(h);
        if self.g.battle.get() > 0. { self.fight.add(el); } else {
            if self.fight.get() > 7. && h > 0.1 { self.remark(&s!("win")); }
            self.fight.set(0.);
        }
        if cave > 0.7 {
            self.dark.add(el);
            if self.dark.get() > 4. && self.lit.get() > 60. {
                self.remark(&s!("cave"));
                self.lit.set(0.);
            }
        } else {
            self.dark.set(0.);
            self.lit.add(el);
        }
        if !self.g.town.peek().is_null() {
            if self.away.get() > 60. { self.remark(&s!("town")); }
            self.away.set(0.);
        } else { self.away.add(el); }
        if self.time.get() >= 0. {
            if self.time.get() < 0.80 && self.g.time.get() >= 0.80 { self.remark(&s!("night")); }
            if self.time.get() < 0.92 && self.g.time.get() >= 0.92 { self.remark(&s!("tired")); }
        }
        self.time.set(self.g.time.get());
        if self.g.battle.get() > 0. {
            for m in self.g.mobs.iter() {
                if !m.dead() && m.target() == a && m.dist(&a) < 26. && m.max() >= 260. && self.known.add(m.clone()) {
                    self.remark(&s!("boss"));
                    break;
                }
            }
        }
        if self.g.battle.get() <= 0. && !self.g.menu.is_open() { self.idle_at.sub(el); }
        if self.idle_at.get() < 0. {
            self.idle_at.set(150. + self.rnd.next_double() * 200.);
            self.remark(&s!("idle"));
        }
    }
    /// Lets the voice be heard in the character maker. Returns false while it is still being read.
    pub fn sample(&self, set: i32, pitch: f64) -> bool {
        if set <= 0 || set >= Voices::st().HERO.len() { return true; }
        let v: Str = cat!("h", set);
        if self.book(&v).is_null() { return false; }
        if !self.sampled.peek().is_null() { self.g.sound.stop(self.sampled.peek()); }
        let l: Ref<Line> = self.pick(&v, &arr![s!("hello"), s!("idle"), s!("attack"), s!("win"), s!("level"), s!("loot")][self.taste.put((self.taste.get()
            + 1) % 6)].clone());
        if l.is_null() { return true; }
        self.sampled.set(l.name.clone());
        self.g.sound.ui(&l.name, 0.85 * self.g.opt.voices.get() as f64, pitch);
        self.last.set(cat!(v, ": ", l.text));
        self.count.add(1);
        true
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Line {
    pub name: Str,
    pub text: Str,
    pub seconds: f64,
}
impl rt::Obj for Line {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 422, name: "hp.Voices$Line", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.name, &o.name) && rt::Key::same(&self.text, &o.text) && rt::Key::same(&self.seconds, &o.seconds))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.name)), rt::Key::hash(&self.text)), rt::Key::hash(&self.seconds)))
    }
}
#[allow(dead_code)]
impl Line {
    pub fn new(name: &Str, text: &Str, seconds: f64) -> Ref<Line> { Ref::new(Line { name: name.clone(), text: text.clone(), seconds }) }
}

#[derive(Default)]
#[repr(C)]
pub struct Book { pub lines: Vol<Map<Str, Arr<Ref<Line>>>>, }
impl rt::Obj for Book {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 423, name: "hp.Voices$Book", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { self.lines.see(to); }
}
#[allow(dead_code)]
impl Book {
    pub fn new() -> Ref<Book> {
        let it = Ref::<Book>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

/// Somebody is saying something.
#[derive(Default)]
#[repr(C)]
pub struct Said {
    pub who: Var<Ref<Actor>>,
    pub text: Var<Str>,
    pub name: Var<Str>,
    pub left: Var<f64>,
    pub all: Var<f64>,
    pub shown: Var<bool>,
}
impl rt::Obj for Said {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 424, name: "hp.Voices$Said", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.who, to); }
}
#[allow(dead_code)]
impl Said {
    pub fn new() -> Ref<Said> {
        let it = Ref::<Said>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

