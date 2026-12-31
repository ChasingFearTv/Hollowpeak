#[allow(unused_imports)]
use crate::prelude::*;

/// A living face. Sixteen numbers describe an expression (see res/shaders/face.glsl); feelings, talking, blinking and glances are layered on top of
/// each other and every number follows its goal like a small muscle, so one expression always melts into the next.
/// It also says how the head should turn and nod, which Motion then does together with the body.
#[derive(Default)]
#[repr(C)]
pub struct Face {
    pub now: Fin<Arr<f64>>,
    pub vel: Fin<Arr<f64>>,
    pub goal: Fin<Arr<f64>>,
    pub acts: Fin<List<Ref<Act>>>,
    pub rnd: Fin<Random>,
    pub blink: Var<f64>,
    pub lid: Var<f64>,
    pub talk: Var<f64>,
    pub beat: Var<f64>,
    pub sound: Var<f64>,
    pub shape: Var<f64>,
    pub age: Var<f64>,
    pub dart: Var<f64>,
    pub dart_x: Var<f64>,
    pub dart_y: Var<f64>,
    pub eye_x: Var<f64>,
    pub eye_y: Var<f64>,
    pub to_yaw: Var<f64>,
    pub to_pitch: Var<f64>,
    pub head_yaw: Var<f64>,
    pub head_pitch: Var<f64>,
    pub chew: Var<f64>,
    pub seen: Var<bool>,
    pub twice: Var<bool>,
    pub mood: Var<Feel>,
    pub rest: Var<Feel>,
    /// What the head should do on top of the body's movement, in radians: turn (left is positive), nod (down is positive) and lean.
    pub turn: Var<f64>,
    pub nod: Var<f64>,
    pub lean: Var<f64>,
    /// Quick shaking of the chest while laughing, sobbing or shivering.
    pub shake: Var<f64>,
    // Looks at a point given as angles from straight ahead of the body: left and down are positive. The eyes jump there first and the head follows.
    /// How much of the way the head turns towards what the eyes look at; the eyes do the rest.
    pub follow: Var<f64>,
    /// Looks calmly straight ahead: only blinks.
    pub still: Var<bool>,
}
impl rt::Obj for Face {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 5, name: "engine.anim.Face", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.now, to);
        rt::cycles::see(&self.vel, to);
        rt::cycles::see(&self.goal, to);
        rt::cycles::see(&self.acts, to);
        rt::cycles::see(&self.rnd, to);
        rt::cycles::see(&self.mood, to);
        rt::cycles::see(&self.rest, to);
    }
}
/// What all of `Face` share.
#[derive(Default)]
pub struct FaceStatics {
    pub NAMES: Fin<Map<Str, Arr<i32>>>,
    /// How quickly each number moves (seconds to get half way): lids are fast, a blush takes its time.
    pub HALF: Fin<Arr<f64>>,
}
static FACE_STATICS: rt::shared::Statics<FaceStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Face {
    pub const GX: i32 = 0;
    pub const GY: i32 = 1;
    pub const LIDL: i32 = 2;
    pub const LIDR: i32 = 3;
    pub const LOW: i32 = 4;
    pub const BROWL: i32 = 5;
    pub const BROWR: i32 = 6;
    pub const TILT: i32 = 7;
    pub const SMILE: i32 = 8;
    pub const OPEN: i32 = 9;
    pub const WIDE: i32 = 10;
    pub const TEETH: i32 = 11;
    pub const CHEEK: i32 = 12;
    pub const BLUSH: i32 = 13;
    pub const WET: i32 = 14;
    pub const PUPIL: i32 = 15;
    pub const N: i32 = 16;
    /// Only used inside feelings: how the head nods (down is positive), turns, leans, and how strongly and fast the body shakes with it.
    pub const NOD: i32 = 16;
    pub const TURN: i32 = 17;
    pub const LEAN: i32 = 18;
    pub const SHAKE: i32 = 19;
    pub const RATE: i32 = 20;
    pub const ALL: i32 = 21;
    #[inline]
    pub fn st() -> &'static FaceStatics { FACE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static FaceStatics) {
        Fin::init(&st.NAMES, Map::new());
        {
            let a: Arr<Any> = arr![Any::of(s!("gx")), Any::of(Face::GX), Any::of(s!("gy")), Any::of(Face::GY), Any::of(s!("lidl")), Any::of(Face::LIDL),
                Any::of(s!("lidr")), Any::of(Face::LIDR), Any::of(s!("low")), Any::of(Face::LOW), Any::of(s!("browl")), Any::of(Face::BROWL),
                Any::of(s!("browr")), Any::of(Face::BROWR), Any::of(s!("tilt")), Any::of(Face::TILT), Any::of(s!("smile")), Any::of(Face::SMILE),
                Any::of(s!("open")), Any::of(Face::OPEN), Any::of(s!("wide")), Any::of(Face::WIDE), Any::of(s!("teeth")), Any::of(Face::TEETH),
                Any::of(s!("cheek")), Any::of(Face::CHEEK), Any::of(s!("blush")), Any::of(Face::BLUSH), Any::of(s!("wet")), Any::of(Face::WET),
                Any::of(s!("pupil")), Any::of(Face::PUPIL), Any::of(s!("nod")), Any::of(Face::NOD), Any::of(s!("turn")), Any::of(Face::TURN),
                Any::of(s!("lean")), Any::of(Face::LEAN), Any::of(s!("shake")), Any::of(Face::SHAKE), Any::of(s!("rate")), Any::of(Face::RATE)];
            for i in (0..a.len()).step_by(2) { Face::st().NAMES.put_quiet(a[i].clone().take::<Str>(), arr![a[i + 1].clone().take::<i32>()]); }
            Face::st().NAMES.put_quiet(s!("lid"), arr![Face::LIDL, Face::LIDR]);
            Face::st().NAMES.put_quiet(s!("brow"), arr![Face::BROWL, Face::BROWR]);
        }
        Fin::init(&st.HALF, arr![0.022, 0.022, 0.030, 0.030, 0.055, 0.060, 0.068, 0.065, 0.070, 0.042, 0.050, 0.050, 0.080, 0.70, 0.45, 0.20, 0.10, 0.11, 0.12,
            0.10, 0.10]);
    }
    pub fn new(seed: i64) -> Ref<Face> {
        let it = Ref::<Face>::alloc(); it.construct(seed); it
    }
    pub fn construct(&self, seed: i64) {
        Fin::init(&self.now, Arr::<f64>::new(Face::ALL));
        Fin::init(&self.vel, Arr::<f64>::new(Face::ALL));
        Fin::init(&self.goal, Arr::<f64>::new(Face::ALL));
        Fin::init(&self.acts, List::new());
        self.blink.set(1.5);
        self.lid.set(1.);
        self.sound.set(0.);
        self.mood.set(Feel::CALM);
        self.rest.set(Feel::CALM);
        self.follow.set(0.82);
        Fin::init(&self.rnd, Random::new(seed));
        self.age.set(self.rnd.next_double() * 60.);
        self.blink.set(self.rnd.next_double() * 4.);
        Feel::CALM.v.copy_to(0, &self.now, 0, Face::ALL);
    }
    /// The face this one falls back to when it is calm: everybody has their own.
    pub fn rest(&self, f: Feel) { self.rest.set(f); }
    /// The feeling underneath everything else, until it is changed.
    pub fn set_mood(&self, f: Feel) { self.mood.set(f); }
    pub fn mood(&self) -> Feel { self.mood.get() }
    /// Shows a feeling for some seconds. Asking again for the one that is already showing makes it last longer.
    pub fn feel(&self, f: Feel, seconds: f64) { self.feel_4(f, seconds, 1., 0.10); }
    pub fn feel_4(&self, f: Feel, seconds: f64, power: f64, in_: f64) {
        let mut a: Ref<Act> = Ref::NULL;
        for x in self.acts.look() {
            if x.f.get() == f { a = x.clone(); }
        }
        if a.is_null() {
            a = Act::new();
            a.f.set(f);
            if self.acts.size() > 5 { self.acts.remove_at(0); }
        } else { self.acts.remove(&a); }
        self.acts.add(a.clone());
        a.left.set(max(a.left.get(), seconds));
        a.in_.set(in_);
        a.power.set(power);
    }
    pub fn feels(&self, f: Feel) -> bool {
        for a in self.acts.look() {
            if a.f.get() == f && a.left.get() > 0. { return true; }
        }
        false
    }
    pub fn shows(&self) -> Feel {
        for i in (0..=self.acts.size() - 1).rev() {
            if self.acts.at(i).left.get() > 0. { return self.acts.at(i).f.get(); }
        }
        self.mood.get()
    }
    pub fn calm(&self) {
        for a in self.acts.look() { a.left.set(min(a.left.get(), 0.05)); }
    }
    /// Moves the lips as if speaking for some seconds.
    pub fn say(&self, seconds: f64) { self.talk.set(max(self.talk.get(), seconds)); }
    pub fn talking(&self) -> bool { self.talk.get() > 0. }
    pub fn chew(&self, seconds: f64) {
        self.chew.set(seconds);
        self.feel(Feel::CHEW, seconds);
    }
    pub fn look(&self, yaw: f64, pitch: f64) {
        self.to_yaw.set(yaw);
        self.to_pitch.set(pitch);
        self.seen.set(true);
    }
    /// Lets the eyes wander.
    pub fn wander(&self) { self.seen.set(false); }
    pub fn update(&self, dt: f64) {
        if dt <= 0. { return; }
        self.age.add(dt);
        let g: Arr<f64> = self.goal.clone();
        self.rest.get().v.copy_to(0, &g, 0, Face::ALL);
        if self.mood.get() != Feel::CALM {
            for i in 0..Face::ALL {
                if self.mood.get().own[i] || self.rest.get() == Feel::CALM { g.set(i, self.mood.get().v[i]); }
            }
        }
        for i in (0..=self.acts.size() - 1).rev() {
            let a: Ref<Act> = self.acts.get(i);
            a.left.sub(dt);
            a.w.add(((if a.left.get() > 0. { a.power.get() } else { 0. }) - a.w.get()) * (1. - (-dt / (if a.left.get() > 0. { max(0.02,
                a.in_.get()) } else { 0.22 })).exp()));
            if a.left.get() <= 0. && a.w.get() < 0.02 { self.acts.remove_at(i); }
        }
        for a in self.acts.look() {
            for i in 0..Face::ALL {
                g.add(i, ((if a.f.get().own[i] { a.f.get().v[i] } else if i == Face::SMILE { 0. } else { self.rest.get().v[i] }) - g[i]) * a.w.get());
            }
        }
        // speaking: a new mouth shape about nine times a second, now and then closed for a consonant, with brows and nods on the stressed words
        if self.talk.get() > 0. {
            self.talk.sub(dt);
            self.beat.sub(dt);
            if self.beat.get() <= 0. {
                self.beat.set(0.075 + self.rnd.next_double() * 0.085);
                let k: i32 = self.rnd.next_int_below(10);
                self.sound.set(if k < 2 { 0.02 } else if k < 5 { 0.22 + self.rnd.next_double() * 0.15 } else { 0.40 + self.rnd.next_double() * 0.28 });
                self.shape.set(if k < 2 { 0. } else if k % 3 == 0 { -0.75 } else if k % 3 == 1 { 0.55 } else { 0.05 });
            }
            let e: f64 = min(1., self.talk.get() * 5.);
            let st: f64 = (self.age.get() * 3.1).sin() * (self.age.get() * 1.7 + 1.).sin();
            g.set(Face::OPEN, g[Face::OPEN] * (1. - 0.8 * e) + self.sound.get() * e);
            g.set(Face::WIDE, g[Face::WIDE] * (1. - 0.6 * e) + self.shape.get() * 0.6 * e);
            g.mul(Face::TEETH, 1. - e * 0.7);
            g.add(Face::BROWL, max(0., st) * 0.45 * e);
            g.add(Face::BROWR, max(0., st) * 0.38 * e);
            g.add(Face::NOD, st * 0.07 * e);
            g.add(Face::TURN, (self.age.get() * 1.3).sin() * 0.05 * e);
            g.add(Face::LEAN, (self.age.get() * 0.9 + 2.).sin() * 0.045 * e);
        }
        if self.chew.get() > 0. {
            self.chew.sub(dt);
            let c: f64 = (self.age.get() * 11.).sin();
            g.set(Face::OPEN, max(0., c) * 0.10);
            g.set(Face::CHEEK, -0.45 - 0.35 * (self.age.get() * 5.5).sin());
            g.set(Face::WIDE, -0.1 + c * 0.12);
        }
        let sh: f64 = g[Face::SHAKE];
        let ph: f64 = self.age.get() * g[Face::RATE] * 6.283;
        if sh > 0.01 {
            let s: f64 = ph.sin();
            g.add(Face::OPEN, s * 0.14 * sh * (if g[Face::OPEN] > 0.1 { 1 } else { 0 }) as f64);
            g.add(Face::NOD, s * 0.030 * sh);
            self.shake.set(s * sh);
        } else { self.shake.set(0.); }
        // glances: the eyes jump, then the head follows when the thing is far to the side; small darts keep them alive
        self.dart.sub(dt);
        if self.dart.get() < 0. {
            self.dart.set(0.35 + self.rnd.next_double() * (if self.seen.get() { 1.6 } else { 2.8 }));
            let r: f64 = if self.seen.get() { 0.10 } else { 0.75 };
            self.dart_x.set(self.rnd.next_gaussian() * r * 0.6);
            self.dart_y.set(self.rnd.next_gaussian() * r * 0.30);
            if !self.seen.get() && self.rnd.next_int_below(3) == 0 { self.dart_x.set(self.dart_y.put(0.)); }
            if (self.dart_x.get() - self.eye_x.get()).abs() > 0.7 && self.blink.get() > 0.2 && self.rnd.next_int_below(2) == 0 { self.blink.set(0.); }
        }
        let mut ty: f64 = if self.seen.get() { self.to_yaw.get() } else { 0. };
        let mut tp: f64 = if self.seen.get() { self.to_pitch.get() } else { 0. };
        let far: f64 = max(0., min(1., (2.2 - ty.abs()) / 0.5));
        ty = max(-1.05, min(1.05, ty)) * far;
        tp = max(-0.55, min(0.50, tp)) * far;
        let ease: f64 = 1. - (-dt * 6.5).exp();
        self.head_yaw.add((ty * self.follow.get() - self.head_yaw.get()) * ease);
        self.head_pitch.add((tp * self.follow.get() * 0.95 - self.head_pitch.get()) * ease);
        if self.still.get() {
            self.head_yaw.set(self.head_pitch.put({
                ty = { tp = 0.; tp }; ty
            }));
            self.dart_x.set(self.dart_y.put(0.));
        }
        let ex: f64 = (ty - self.head_yaw.get()) / 0.42 + self.dart_x.get();
        let ey: f64 = -(tp - self.head_pitch.get()) / 0.36 + self.dart_y.get();
        self.eye_x.set(max(-1., min(1., ex)));
        self.eye_y.set(max(-1., min(1., ey)));
        let shy: f64 = if g[Face::GX].abs() + g[Face::GY].abs() > 0.2 { 0.75 } else { 0. };
        g.set(Face::GX, g[Face::GX] * 1. + self.eye_x.get() * (1. - shy));
        g.set(Face::GY, g[Face::GY] * 1. + self.eye_y.get() * (1. - shy));
        // lids follow the eyes up and down
        g.add(Face::LIDL, g[Face::GY] * 0.16);
        g.add(Face::LIDR, g[Face::GY] * 0.16);
        self.blink.sub(dt);
        if self.blink.get() < -0.17 {
            self.blink.set(if self.twice.get() || self.rnd.next_int_below(6) > 0 { 1.4 + self.rnd.next_double() * 4.2 } else { 0.10 });
            self.twice.set(self.blink.get() < 1.);
        }
        self.lid.set(if self.blink.get() > 0. { 1. } else if self.blink.get() > -0.06 { 1. + self.blink.get() / 0.06 } else { min(1.,
            (-self.blink.get() - 0.07) / 0.10) });
        self.lid.set(max(0., self.lid.get()));
        for i in 0..Face::ALL {
            let y: f64 = 1.3862944 / Face::st().HALF[i];
            let j0: f64 = self.now[i] - g[i];
            let j1: f64 = self.vel[i] + j0 * y;
            let e: f64 = (-y * dt).exp();
            self.now.set(i, g[i] + (j0 + j1 * dt) * e);
            self.vel.set(i, e * (self.vel[i] - j1 * y * dt));
        }
        self.turn.set(self.head_yaw.get() + self.now[Face::TURN]);
        self.nod.set(self.head_pitch.get() + self.now[Face::NOD]);
        self.lean.set(self.now[Face::LEAN]);
    }
    /// Jumps straight to a feeling, for pictures.
    pub fn set(&self, f: Feel) -> Ref<Face> {
        self.acts.clear();
        self.mood.set(f);
        f.v.copy_to(0, &self.now, 0, Face::ALL);
        self.vel.fill(0.);
        self.lid.set(1.);
        self.nod.set(self.now[Face::NOD]);
        self.turn.set(self.now[Face::TURN]);
        self.lean.set(self.now[Face::LEAN]);
        me(self)
    }
    pub fn get(&self, i: i32) -> f64 { self.now[i] }
    /// Writes the expression into the first four of the eight numbers a body is drawn with.
    pub fn pack(&self, o: &Arr<i32>) {
        for i in 0..4 {
            let mut w: i32 = 0;
            for k in 0..4 {
                let n: i32 = i * 4 + k;
                let mut v: f64 = self.now[n];
                if n == Face::LIDL || n == Face::LIDR { v = (1. + v) * self.lid.get() - 1.; }
                w |= (round(max(-1., min(1., v)) * 127.) as i32 & 255) << k * 8;
            }
            o.set(i, w);
        }
    }
    /// Writes an appearance into the last four: colours of eyes, brows, lips and painted lids, and from 0 to 15 the size and slant of the eyes, thickness and
    /// arch of the brows,
    /// kind of lashes (0 none, 1 line, 2 full), strength of the lid paint, wrinkles and freckles.
    pub fn look_13(o: &Arr<i32>, iris: i32, size: i32, slant: i32, brow: i32, thick: i32, arch: i32, lip: i32, lash: i32, paint: i32, shade: i32, age: i32,
        dots: i32) {
        o.set(4, iris & 0xffffff | (size & 15 | (slant & 15) << 4) << 24);
        o.set(5, brow & 0xffffff | (thick & 15 | (arch & 15) << 4) << 24);
        o.set(6, lip & 0xffffff | (lash & 15 | (paint & 15) << 4) << 24);
        o.set(7, shade & 0xffffff | (age & 15 | (dots & 15) << 4) << 24);
    }
}

/// Every feeling a face can show. Numbers left out are taken from CALM.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Feel(pub i16);
#[derive(Default)]
pub struct FeelData {
    pub v: Fin<Arr<f64>>,
    pub own: Fin<Arr<bool>>,
}
rt::kinds!(Feel, FeelData, FeelStatics, "engine.anim.Face.Feel", ["CALM", "BRIGHT", "SWEET", "SERENE", "COOL", "SLY", "STERN", "DREAMY", "GLAD", "JOY",
    "LAUGH", "GIGGLE", "FOND", "SMIRK", "WINK", "PROUD", "FIERCE", "EFFORT", "SHOUT", "ANGRY", "DISGUST", "HURT", "PAIN", "TIRED", "STARTLED", "AWE", "FEAR",
    "WORRY", "SAD", "CRY", "SLEEPY", "ASLEEP", "YAWN", "THINK", "CURIOUS", "CHEW", "HOLD", "COLD", "ASHEN"]);
/// What all of `Feel` share.
#[derive(Default)]
pub struct FeelStatics { pub all: rt::shared::Kinds<Feel, FeelData>, }
static FEEL_STATICS: rt::shared::Statics<FeelStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Feel {
    pub const CALM: Feel = Feel(0);
    // other faces at rest, see rest()
    pub const BRIGHT: Feel = Feel(1);
    pub const SWEET: Feel = Feel(2);
    pub const SERENE: Feel = Feel(3);
    pub const COOL: Feel = Feel(4);
    pub const SLY: Feel = Feel(5);
    pub const STERN: Feel = Feel(6);
    pub const DREAMY: Feel = Feel(7);
    pub const GLAD: Feel = Feel(8);
    pub const JOY: Feel = Feel(9);
    pub const LAUGH: Feel = Feel(10);
    pub const GIGGLE: Feel = Feel(11);
    pub const FOND: Feel = Feel(12);
    pub const SMIRK: Feel = Feel(13);
    pub const WINK: Feel = Feel(14);
    pub const PROUD: Feel = Feel(15);
    pub const FIERCE: Feel = Feel(16);
    pub const EFFORT: Feel = Feel(17);
    pub const SHOUT: Feel = Feel(18);
    pub const ANGRY: Feel = Feel(19);
    pub const DISGUST: Feel = Feel(20);
    pub const HURT: Feel = Feel(21);
    pub const PAIN: Feel = Feel(22);
    pub const TIRED: Feel = Feel(23);
    pub const STARTLED: Feel = Feel(24);
    pub const AWE: Feel = Feel(25);
    pub const FEAR: Feel = Feel(26);
    pub const WORRY: Feel = Feel(27);
    pub const SAD: Feel = Feel(28);
    pub const CRY: Feel = Feel(29);
    pub const SLEEPY: Feel = Feel(30);
    pub const ASLEEP: Feel = Feel(31);
    pub const YAWN: Feel = Feel(32);
    pub const THINK: Feel = Feel(33);
    pub const CURIOUS: Feel = Feel(34);
    pub const CHEW: Feel = Feel(35);
    pub const HOLD: Feel = Feel(36);
    pub const COLD: Feel = Feel(37);
    pub const ASHEN: Feel = Feel(38);
    #[inline]
    pub fn st() -> &'static FeelStatics { FEEL_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static FeelStatics) {
        st.all.make(39, Feel);
        Feel::CALM.construct(&s!("smile=.24 lid=-.10"));
        Feel::BRIGHT.construct(&s!("smile=.46 lid=.16 brow=.24 cheek=.18"));
        Feel::SWEET.construct(&s!("smile=.44 lid=-.04 brow=.16 tilt=-.24 cheek=.30 blush=.30 low=.12"));
        Feel::SERENE.construct(&s!("smile=.06 lid=-.18"));
        Feel::COOL.construct(&s!("smile=-.02 lid=-.47 low=.10 brow=-.10 tilt=.06 blush=-.10"));
        Feel::SLY.construct(&s!("smile=.34 lid=-.34 low=.24 browl=.34 browr=-.10 tilt=.16"));
        Feel::STERN.construct(&s!("smile=-.22 lid=-.18 brow=-.24 tilt=.42"));
        Feel::DREAMY.construct(&s!("smile=.16 lid=-.38 brow=.22 tilt=-.18 pupil=.4"));
        Feel::GLAD.construct(&s!("smile=.70 cheek=.45 low=.28 brow=.18 blush=.18"));
        Feel::JOY.construct(&s!("smile=1 open=.52 wide=.30 cheek=.85 low=1 lid=-1 brow=.45 blush=.35 teeth=.15 nod=-.07"));
        Feel::LAUGH.construct(&s!("smile=1 open=.72 wide=.40 cheek=1 low=1 lid=-1 brow=.50 blush=.45 teeth=.15 nod=-.16 shake=1 rate=5.2"));
        Feel::GIGGLE.construct(&s!("smile=.85 open=.16 wide=-.10 cheek=.8 low=1 lid=-.95 brow=.35 blush=.6 nod=.12 lean=.08 shake=.6 rate=6.4"));
        Feel::FOND.construct(&s!("smile=.50 blush=1 low=.35 lid=-.25 brow=.30 tilt=-.35 gx=.45 gy=-.55 lean=.12 nod=.12 wide=-.15"));
        Feel::SMIRK.construct(&s!("smile=.48 browl=.65 browr=-.25 lidr=-.25 low=.25 tilt=.25 lean=-.06 cheek=.2"));
        Feel::WINK.construct(&s!("smile=.75 lidl=-1 low=.55 browr=.5 browl=-.2 cheek=.6 lean=.10"));
        Feel::PROUD.construct(&s!("smile=.62 lid=-.36 low=.30 brow=.35 nod=-.12 cheek=.35"));
        Feel::FIERCE.construct(&s!("tilt=.80 brow=-.45 lid=-.20 low=.28 smile=-.22 pupil=-.3"));
        Feel::EFFORT.construct(&s!("tilt=1 brow=-.55 lid=-.34 low=.45 open=.36 wide=.50 teeth=1 smile=-.10 cheek=.30 pupil=-.3"));
        Feel::SHOUT.construct(&s!("tilt=.85 brow=-.20 lid=.15 open=.88 wide=.30 teeth=.25 smile=-.10 pupil=-.4"));
        Feel::ANGRY.construct(&s!("tilt=1 brow=-.50 lid=.10 smile=-.62 blush=.45 nod=.05"));
        Feel::DISGUST.construct(&s!("tilt=.50 brow=-.30 low=.60 smile=-.62 wide=.30 cheek=.40 lid=-.25 turn=.18 nod=-.05"));
        Feel::HURT.construct(&s!("tilt=.50 brow=-.35 lidl=-.55 lidr=-1 low=.75 open=.34 wide=.52 teeth=1 smile=-.42 cheek=.55 nod=.08 lean=.10"));
        Feel::PAIN.construct(&s!("tilt=-.60 brow=.05 lid=-.32 open=.20 smile=-.35 low=.2 wet=-.7 blush=.2 nod=.08"));
        Feel::TIRED.construct(&s!("tilt=-.35 brow=.20 lid=-.30 open=.38 wide=-.12 blush=.55 wet=-.8 nod=.05 shake=.35 rate=2.1"));
        Feel::STARTLED.construct(&s!("lid=1 brow=1 open=.46 wide=-.50 pupil=-.9 nod=-.13 smile=-.05"));
        Feel::AWE.construct(&s!("lid=.75 brow=.75 open=.34 wide=-.25 smile=.35 pupil=.9 blush=.30 nod=-.04"));
        Feel::FEAR.construct(&s!("tilt=-1 brow=.65 lid=.85 open=.32 wide=.40 teeth=.9 smile=-.45 pupil=-1 wet=-.7 blush=-.5 nod=-.06 shake=.3 rate=11"));
        Feel::WORRY.construct(&s!("tilt=-.90 brow=.25 smile=-.40 lid=.10 wide=-.20"));
        Feel::SAD.construct(&s!("tilt=-1 brow=.10 lid=-.42 smile=-.70 low=.15 gy=-.55 nod=.20 wide=-.15"));
        Feel::CRY.construct(&s!("tilt=-1 brow=.15 lid=-.82 low=.55 smile=-.95 open=.40 wide=.25 wet=1 blush=.55 nod=.16 shake=.7 rate=2.8"));
        Feel::SLEEPY.construct(&s!("lid=-.62 brow=-.10 smile=.08 nod=.10"));
        Feel::ASLEEP.construct(&s!("lid=-1 smile=.18 open=.05 nod=.26 lean=.10"));
        Feel::YAWN.construct(&s!("lid=-.94 low=.30 open=1 wide=-.45 smile=0 brow=.65 tilt=-.35 wet=.20 nod=-.18"));
        Feel::THINK.construct(&s!("browl=.60 browr=-.25 tilt=.20 gx=.65 gy=.65 smile=-.06 wide=-.35 lean=.10 nod=-.03"));
        Feel::CURIOUS.construct(&s!("browl=.70 browr=.25 lid=.25 smile=.15 pupil=.5 lean=.14 wide=-.15"));
        Feel::CHEW.construct(&s!("cheek=-.55 smile=.35 low=.35 lid=-.22 brow=.15"));
        Feel::HOLD.construct(&s!("cheek=-1 wide=-.55 lid=.20 brow=.20"));
        Feel::COLD.construct(&s!("tilt=-.55 brow=.05 low=.45 lid=-.15 open=.20 wide=.45 teeth=1 blush=.60 shake=.35 rate=12"));
        Feel::ASHEN.construct(&s!("lid=-.94 brow=.10 tilt=-.30 smile=-.15 open=.16 blush=-1 nod=0"));
    }
    pub fn construct(self, s: &Str) {
        Fin::init(&self.v, Arr::<f64>::new(Face::ALL));
        Fin::init(&self.own, Arr::<bool>::new(Face::ALL));
        for t in s.split(&s!(" ")).iter() {
            let e: i32 = t.index_of('=' as u16 as i32);
            let at: Arr<i32> = Feel::NAMES_().get(&t.substring_to(0, e));
            if at.is_null() { Ex::text(ExKind::IllegalArgument, &t).throw(); }
            for i in at.iter() {
                self.v.set(i, parse_double(&t.substring(e + 1)));
                self.own.set(i, true);
            }
        }
    }
    pub fn NAMES_() -> Map<Str, Arr<i32>> { Face::st().NAMES.clone() }
}

#[derive(Default)]
#[repr(C)]
pub struct Act {
    pub f: Var<Feel>,
    pub w: Var<f64>,
    pub left: Var<f64>,
    pub in_: Var<f64>,
    pub power: Var<f64>,
    pub ground: Var<bool>,
}
impl rt::Obj for Act {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 7, name: "engine.anim.Face$Act", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.f, to); }
}
#[allow(dead_code)]
impl Act {
    pub fn new() -> Ref<Act> {
        let it = Ref::<Act>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

