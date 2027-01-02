#[allow(unused_imports)]
use crate::prelude::*;

/// What a character sees of its own arms. It listens to a Fighter and turns the same moves into poses that read well from between the eyes: every
/// attack of every style works, and work such as digging or reloading has its own clips. On top come breathing, steps, the pull of the weapon when
/// the head turns, landing, recoil and drawing a new item. The result is a list of channels for Motion.solve, seen from EYE in front of the chest.
#[derive(Default)]
#[repr(C)]
pub struct FirstPerson {
    /// How far the arms lag behind the head, in radians.
    pub yaw: Var<f64>,
    pub pitch: Var<f64>,
    pub roll: Var<f64>,
    /// Movement of the eyes themselves: sideways and up in metres, and tilt.
    pub head_x: Var<f64>,
    pub head_y: Var<f64>,
    pub head_roll: Var<f64>,
    pub head_pitch: Var<f64>,
    /// Direction the cutting edge faces.
    pub edge: Var<Arr<f64>>,
    pub flow: Fin<Ref<motion::Flow>>,
    pub v_yaw: Var<f64>,
    pub v_pitch: Var<f64>,
    pub fresh: Var<f64>,
    pub on: Var<f64>,
    pub run: Var<f64>,
    pub guard: Var<f64>,
    pub aim: Var<f64>,
    pub special: Var<f64>,
    pub fall: Var<f64>,
    pub v_fall: Var<f64>,
    pub last_time: Var<f64>,
    pub t: Var<f64>,
    pub push: Fin<Arr<f64>>,
    pub v_push: Fin<Arr<f64>>,
    pub tip: Fin<Arr<f64>>,
    pub over: Fin<Arr<f64>>,
    pub c: Fin<Arr<f64>>,
    pub last_act: Var<Ref<motion::Clip>>,
    pub last_swing: Var<i32>,
    pub hit: Var<bool>,
    pub impact: Var<f64>,
    /// Where the eyes are in the channels, and how far from the fists (right, left) a weapon meets what it strikes. Set before update.
    pub eye: Fin<Arr<f64>>,
    /// How far the shoulders are to the side.
    pub wide: Var<f64>,
    pub long: Fin<Arr<f64>>,
    /// How far the current stroke is turned to the right and down, so that it goes through the middle of the view.
    pub aim_x: Var<f64>,
    pub aim_y: Var<f64>,
    /// When the current stroke meets the middle, in its own time; below 0 without one.
    pub meet: Var<f64>,
    pub stroke_id: Var<i32>,
    /// How far both arms are turned right now, and what of it is left from the stroke before.
    pub bent_x: Var<f64>,
    pub bent_y: Var<f64>,
    pub kept_x: Var<f64>,
    pub kept_y: Var<f64>,
    pub last_work: Var<f64>,
    /// For the checks: strokes go where they were drawn.
    pub loose: Var<bool>,
}
impl rt::Obj for FirstPerson {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 74, name: "engine.combat.FirstPerson", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.edge, to);
        rt::cycles::see(&self.flow, to);
        rt::cycles::see(&self.push, to);
        rt::cycles::see(&self.v_push, to);
        rt::cycles::see(&self.tip, to);
        rt::cycles::see(&self.over, to);
        rt::cycles::see(&self.c, to);
        rt::cycles::see(&self.last_act, to);
    }
}
/// What all of `FirstPerson` share.
#[derive(Default)]
pub struct FirstPersonStatics {
    pub REST: Fin<Arr<f64>>,
    pub IDLE: Fin<Map<weapon::Kind, Arr<f64>>>,
    pub GUARD: Fin<Map<weapon::Kind, Arr<f64>>>,
    pub RUN: Fin<Map<weapon::Kind, Arr<f64>>>,
    pub LOOSE: Fin<Arr<f64>>,
    pub LOOSERUN: Fin<Arr<f64>>,
    pub ITEM: Fin<Arr<f64>>,
    pub BLOCK: Fin<Arr<f64>>,
    /// The same lengths and moments of impact as the clips in Style, so that sounds and sparks fit both views.
    pub SEEN: Fin<Map<Ref<motion::Clip>, Ref<motion::Clip>>>,
    pub HANDGRIP: Fin<Arr<f64>>,
    pub DOWN: Fin<Arr<f64>>,
    pub LEFT: Fin<Arr<f64>>,
}
static FIRST_PERSON_STATICS: rt::shared::Statics<FirstPersonStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl FirstPerson {
    /// Where the eyes are, for a body 1.72 m tall: height, and how far behind the shoulders.
    pub const EYE: f64 = 1.50;
    pub const BACK: f64 = -0.02;
    pub const AHEAD: f64 = 0.11;
    /// From the shoulder to the middle of the fist of a straight arm.
    pub const REACH: f64 = 0.525;
    #[inline]
    pub fn st() -> &'static FirstPersonStatics { FIRST_PERSON_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static FirstPersonStatics) {
        Fin::init(&st.REST, FirstPerson::p(&s!("")));
        Fin::init(&st.IDLE, Map::sorted());
        Fin::init(&st.GUARD, Map::sorted());
        Fin::init(&st.RUN, Map::sorted());
        {
            FirstPerson::put(&s!("r=-.31,1.25,.38 b=.12,.80,.58 l=.30,1.08,.28 er=.15 el=.1"),
                &s!("r=-.25,1.33,.42 b=.90,.42,.10 l=.20,1.24,.40 er=.35 el=.2"), &s!("r=-.28,1.20,.32 b=.62,.66,.30 l=.28,1.14,.30"),
                &arr![weapon::Kind::SWORD]);
            FirstPerson::put(&s!("r=-.27,1.25,.42 b=.12,.42,.90 l=.30,1.08,.26 er=.12"), &s!("r=-.20,1.32,.42 b=.55,.82,.10 l=.24,1.18,.36 er=.3"),
                &s!("r=-.26,1.20,.34 b=.60,.60,.40 l=.28,1.14,.30"), &arr![weapon::Kind::RAPIER]);
            FirstPerson::put(&s!("r=-.30,1.25,.36 b=.12,.88,.42 l=.30,1.08,.28 er=.2"), &s!("r=-.25,1.32,.40 b=.88,.45,.10 l=.16,1.28,.42 er=.35 el=.2"),
                &s!("r=-.28,1.20,.32 b=.55,.74,.25 l=.28,1.14,.30"), &arr![weapon::Kind::AXE, weapon::Kind::MACE, weapon::Kind::FLAIL]);
            FirstPerson::put(&s!("r=-.24,1.27,.38 b=-.16,.84,.48 lon=1 el=.1 er=.2"), &s!("r=-.22,1.35,.42 b=.93,.30,.12 lon=1 er=.35"),
                &s!("r=-.20,1.25,.34 b=.66,.62,.28 lon=1"), &arr![weapon::Kind::GREATSWORD, weapon::Kind::GREATAXE, weapon::Kind::HAMMER]);
            FirstPerson::put(&s!("r=-.25,1.17,.08 b=.10,.22,.97 lon=1 er=.35 el=.05"), &s!("r=-.26,1.26,.30 b=.92,.36,.14 lon=1 er=.35"),
                &s!("r=-.24,1.16,.22 b=.60,.60,.50 lon=1"), &arr![weapon::Kind::SPEAR]);
            FirstPerson::put(&s!("r=-.27,1.12,.26 b=.14,.80,.56 lon=1 er=.3 el=.05"), &s!("r=-.26,1.24,.32 b=.92,.36,.14 lon=1 er=.35"),
                &s!("r=-.24,1.14,.26 b=.58,.68,.42 lon=1"), &arr![weapon::Kind::STAFF, weapon::Kind::SCYTHE, weapon::Kind::HALBERD]);
            FirstPerson::put(&s!("r=-.27,1.25,.36 b=.34,.52,.78 l=.27,1.25,.36 o=-.34,.52,.78 er=.25 el=.25"),
                &s!("r=-.13,1.33,.42 b=.62,.75,.10 l=.13,1.33,.42 o=-.62,.75,.10 er=.3 el=.3"),
                &s!("r=-.27,1.20,.32 b=.50,.50,.60 l=.27,1.20,.32 o=-.50,.50,.60"), &arr![weapon::Kind::DAGGERS]);
            FirstPerson::put(&s!("r=-.21,1.33,.46 b=.03,.05,1 l=.28,1.06,.26 er=.1"), &s!("r=-.16,1.32,.40 b=.55,.75,.30 l=.2,1.2,.36"),
                &s!("r=-.23,1.27,.34 b=.30,.80,.50 l=.28,1.14,.30"), &arr![weapon::Kind::PISTOL]);
            FirstPerson::put(&s!("r=-.17,1.29,.20 b=.07,.05,.99 lon=1 er=.4 el=-.05"), &s!("r=-.17,1.27,.28 b=.75,.62,.15 lon=1 er=.35"),
                &s!("r=-.18,1.22,.20 b=.62,.42,.55 lon=1 er=.35"), &arr![weapon::Kind::RIFLE, weapon::Kind::SHOTGUN]);
            FirstPerson::put(&s!("r=-.18,1.26,.36 l=.16,1.29,.42 b=.12,.62,.70 o=-.12,.62,.70 er=.2 el=.2"),
                &s!("r=-.10,1.38,.34 l=.10,1.38,.36 b=.10,.9,.35 o=-.10,.9,.35 er=.1 el=.1"),
                &s!("r=-.23,1.20,.34 l=.23,1.20,.34 b=.05,.35,.9 o=-.05,.35,.9 er=.2 el=.2"), &arr![weapon::Kind::FISTS]);
        }
        Fin::init(&st.LOOSE, FirstPerson::p(&s!("r=-.27,1.20,.38 b=.10,.42,.88 l=.27,1.08,.32 o=-.10,.30,.92 er=.2 el=.2")));
        Fin::init(&st.LOOSERUN, FirstPerson::p(&s!("r=-.24,1.22,.36 l=.24,1.22,.36 b=.02,.50,.86 o=-.02,.50,.86 er=.25 el=.25")));
        Fin::init(&st.ITEM, FirstPerson::p(&s!("r=-.26,1.23,.42 b=.10,.30,.94 l=.29,1.06,.28 er=.15")));
        Fin::init(&st.BLOCK, FirstPerson::p(&s!("r=-.27,1.17,.42 b=.08,.12,.98 l=.29,1.05,.28 er=.15")));
        Fin::init(&st.SEEN, Map::new());
        {
            let tool: Arr<f64> = FirstPerson::st().IDLE.get(&weapon::Kind::AXE);
            FirstPerson::st().SEEN.put_quiet(Style::st().MINE.clone(), motion::Clip::new(&tool, &arr![s!("0: r=-.27,1.28,.36 b=.10,.86,.45"),
                s!(".14: r=-.28,1.43,.30 b=.10,.97,-.12 er=.3"), s!(".25: r=-.13,1.33,.55 b=.26,.20,.94 er=.1"), s!(".33: r=-.14,1.36,.52 b=.24,.32,.90"),
                s!(".52: r=-.27,1.28,.36 b=.10,.86,.45")]));
            FirstPerson::st().SEEN.put_quiet(Style::st().CHOP.clone(), motion::Clip::new(&tool, &arr![s!("0: r=-.28,1.28,.36 b=.10,.80,.52"),
                s!(".15: r=-.42,1.38,.20 b=-.62,.70,.18 er=.5"), s!(".26: r=-.12,1.29,.54 b=.62,.22,.75 er=.2"), s!(".34: r=-.15,1.30,.51 b=.55,.28,.78"),
                s!(".56: r=-.28,1.28,.36 b=.10,.80,.52")]));
            FirstPerson::st().SEEN.put_quiet(Style::st().DIG.clone(), motion::Clip::new(&tool,
                &arr![s!("0: r=-.22,1.30,.28 b=.14,-.42,.90 l=.02,1.18,.52 lon=1"), s!(".14: r=-.25,1.44,.20 b=.14,-.52,.84 l=.0,1.30,.46"),
                s!(".26: r=-.18,1.22,.42 b=.12,-.62,.77 l=.02,1.08,.62"), s!(".40: r=-.26,1.22,.30 b=.22,-.10,.96 l=.0,1.20,.56"),
                s!(".60: r=-.22,1.30,.28 b=.14,-.42,.90 l=.02,1.18,.52")]));
            FirstPerson::st().SEEN.put_quiet(Style::st().PLACE.clone(), motion::Clip::new(&FirstPerson::st().BLOCK, &arr![s!("0:"),
                s!(".07: r=-.11,1.29,.60 b=.10,-.05,1 er=.05"), s!(".12: r=-.12,1.27,.58 b=.10,-.15,.98"), s!(".24: end")]));
            FirstPerson::st().SEEN.put_quiet(Style::st().EAT.clone(), motion::Clip::new(&FirstPerson::st().ITEM, &arr![s!("0:"),
                s!(".14: r=-.05,1.37,.28 b=.45,.62,.30 er=.4"), s!(".24: r=-.04,1.34,.26 b=.45,.70,.30"), s!(".34: r=-.05,1.38,.28 b=.45,.62,.30"),
                s!(".46: r=-.04,1.34,.26 b=.45,.70,.30"), s!(".58: r=-.05,1.38,.28 b=.45,.62,.30"), s!(".70: r=-.04,1.35,.26 b=.45,.70,.30"), s!(".9: end")]));
            FirstPerson::st().SEEN.put_quiet(Style::st().CAST.clone(), motion::Clip::new(&FirstPerson::st().LOOSE, &arr![s!("0:"),
                s!(".10: ls=claw l=.26,1.22,.20 o=-.2,.75,.5 el=.5 r=-.28,1.20,.34"),
                s!(".19: l=.09,1.33,.52 lf=-.12,1,.10 lp=.05,-.05,1 ls=splay el=.35 r=-.30,1.14,.28"), s!(".26: l=.10,1.32,.49 ls=open"),
                s!(".38: l=.11,1.32,.49"), s!(".56: end")]));
            FirstPerson::st().SEEN.put_quiet(Style::st().CASTUP.clone(), motion::Clip::new(&FirstPerson::st().LOOSE, &arr![s!("0:"),
                s!(".16: l=.17,1.18,.38 r=-.17,1.18,.38 b=.3,.5,.8 o=-.3,.5,.8"),
                s!(".32: l=.24,1.52,.42 r=-.24,1.52,.42 lf=.15,1,.05 rf=-.15,1,.05 lp=-.2,.1,1 rp=.2,.1,1 rs=splay ls=splay er=.4 el=.4"),
                s!(".60: l=.27,1.54,.40 r=-.27,1.54,.40 rs=open ls=open"), s!(".9: end")]));
            FirstPerson::st().SEEN.put_quiet(Style::st().GRAB.clone(), motion::Clip::new(&FirstPerson::st().LOOSE, &arr![s!("0:"), s!(".09: rs=open"),
                s!(".16: r=-.10,1.20,.54 rf=.12,-.10,1 rp=.45,-.85,0 rs=claw"), s!(".23: rs=fist"), s!(".40: end")]));
        }
        Fin::init(&st.HANDGRIP, arr![0.75, 0.05, 0.66]);
        Fin::init(&st.DOWN, arr![0., -1., 0.]);
        Fin::init(&st.LEFT, Arr::<f64>::new(Motion::N));
        {
            for i in arr![Motion::LX, Motion::LY, Motion::LZ, Motion::LON, Motion::EL, Motion::OX, Motion::OY,
                Motion::OZ].iter() { FirstPerson::st().LEFT.set(i, 1.); }
            for i in Motion::GL..Motion::PL + 3 { FirstPerson::st().LEFT.set(i, 1.); }
            for i in Motion::HL..Motion::HL + Fingers::N { FirstPerson::st().LEFT.set(i, 1.); }
            for i in arr![Motion::RX, Motion::RY, Motion::RZ].iter() { FirstPerson::st().LEFT.set(i, 0.5); }
        }
    }
    pub fn new() -> Ref<FirstPerson> {
        let it = Ref::<FirstPerson>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.edge.set(FirstPerson::st().HANDGRIP.copy());
        Fin::init(&self.flow, motion::Flow::new());
        self.last_time.set(-1.);
        Fin::init(&self.push, Arr::<f64>::new(3));
        Fin::init(&self.v_push, Arr::<f64>::new(3));
        Fin::init(&self.tip, Arr::<f64>::new(3));
        Fin::init(&self.over, Arr::<f64>::new(Motion::N));
        Fin::init(&self.eye, arr![0., FirstPerson::EYE, 0.]);
        Fin::init(&self.long, Arr::<f64>::new(2));
        self.meet.set(-1.);
        Fin::init(&self.c, Arr::<f64>::new(Motion::N));
    }
    /// How much farther forward the arms reach than written in the poses, so that the shoulders stay behind the eyes.
    pub fn p(s: &Str) -> Arr<f64> { Motion::parse(&Motion::rest(), s) }
    pub fn put(idle: &Str, guard: &Str, run: &Str, ks: &Arr<weapon::Kind>) {
        for k in ks.iter() {
            FirstPerson::st().IDLE.put_quiet(k, FirstPerson::p(idle));
            FirstPerson::st().GUARD.put_quiet(k, FirstPerson::p(guard));
            FirstPerson::st().RUN.put_quiet(k, FirstPerson::p(run));
        }
    }
    /// Another thing is taken in hand: it comes up from below.
    pub fn draw(&self) {
        self.fresh.set(1.);
        self.flow.change();
    }
    /// A knock from outside, in metres per second: sideways, up, forward.
    pub fn jolt(&self, x: f64, y: f64, z: f64) {
        self.v_push.add(0, x);
        self.v_push.add(1, y);
        self.v_push.add(2, z);
    }
    /// 1 for the moment a tool strikes while digging, then fading.
    pub fn impact(&self) -> f64 { self.impact.get() }
    pub fn seen(a: &Arr<f64>) -> Arr<f64> {
        let o: Arr<f64> = a.copy();
        for h in arr![Motion::RX, Motion::LX].iter() {
            o.set(h, a[h] * 0.80);
            o.set(h + 1, 1.27 + (a[h + 1] - 1.20) * 0.62);
            o.set(h + 2, max(0.14, min(0.60, 0.40 + (a[h + 2] - 0.30) * 0.42)));
        }
        o
    }
    /// Leaves arms and weapon, takes away what the rest of the body does.
    pub fn still(c: &Arr<f64>) {
        for i in 0..=Motion::NPIT { c.set(i, 0.); }
        c.set(Motion::NROL, c.put(Motion::TUCK, 0.));
        for i in Motion::FLX..=Motion::FRW { c.set(i, 0.); }
        c.set(Motion::FLP, c.put(Motion::FRP, 0.));
    }
    pub fn ease(x: f64, to: f64, rate: f64, dt: f64) -> f64 { x + (to - x) * (1. - (-dt * rate).exp()) }
    pub fn turn(c: &Arr<f64>, at: i32, a: f64) {
        let s: f64 = a.sin();
        let k: f64 = a.cos();
        let x: f64 = c[at];
        let z: f64 = c[at + 2];
        c.set(at, x * k + z * s);
        c.set(at + 2, z * k - x * s);
    }
    /// What an attack looks like from between the eyes at a moment of its clip, laid over c.
    pub fn stroke(&self, a: &Ref<motion::Clip>, t: f64, c: &Arr<f64>) {
        a.at(a.length.get(), &self.over);
        let spin: bool = self.over[Motion::HYAW].abs() > 5. || self.over[Motion::NYAW].abs() > 5.;
        a.at(min(t, a.length.get()), &self.over);
        let w: f64 = 1. - Motion::ss(0.70, 1., t / min(a.length.get(), 4.));
        let o: Arr<f64> = FirstPerson::seen(&self.over);
        if spin {
            let q: f64 = self.over[Motion::HYAW];
            for i in arr![Motion::RX, Motion::LX, Motion::BX, Motion::OX].iter() { FirstPerson::turn(&o, i, q); }
            // the blade goes around, not the arm: that would lie across the eyes
            for (i, a, b) in [(Motion::RX, -0.45, 0.02), (Motion::LX, -0.02, 0.45)] {
                o.set(i, max(a, min(b, o[i])));
                o.set(i + 1, min(1.18, o[i + 1]));
                o.set(i + 2, max(0.40, o[i + 2]));
            }
        }
        Motion::mix(c, &o, w, &Arr::NULL);
    }
    /// Where the striking part of these channels is, seen from the eyes: to the left, up and ahead.
    pub fn seen_at(&self, c: &Arr<f64>, left: bool) -> [f64; 3] {
        let (h, b, l) = if left { (Motion::LX, Motion::OX, self.long[1]) } else { (Motion::RX, Motion::BX, self.long[0]) };
        let n: f64 = max(1e-6, (c[b] * c[b] + c[b + 1] * c[b + 1] + c[b + 2] * c[b + 2]).sqrt());
        // a fist gets no farther from its shoulder than the arm is long
        let from: [f64; 3] = [if left { self.wide.get() } else { -self.wide.get() }, 1.385, 0.];
        let d: [f64; 3] = [0, 1, 2].map(|i| c[h + i] - from[i as usize]);
        let k: f64 = min(1., FirstPerson::REACH / max(1e-6, (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()));
        [0, 1, 2].map(|i| from[i as usize] + d[i as usize] * k + c[b + i] / n * l - self.eye[i])
    }
    /// Turns both arms about the eyes: x to the right, y down.
    pub fn bend(&self, c: &Arr<f64>, x: f64, y: f64) {
        for (k, at) in [(Motion::RX, true), (Motion::LX, true), (Motion::BX, false), (Motion::OX, false)] {
            let e = |i: i32| if at { self.eye[i] } else { 0. };
            let (px, py, pz) = (c[k] - e(0), c[k + 1] - e(1), c[k + 2] - e(2));
            let (qx, qz) = (px * x.cos() - pz * x.sin(), px * x.sin() + pz * x.cos());
            c.set(k, qx + e(0));
            c.set(k + 1, py * y.cos() - qz * y.sin() + e(1));
            c.set(k + 2, py * y.sin() + qz * y.cos() + e(2));
        }
    }
    /// Finds the moment between from and to in which a stroke comes nearest to the middle of the view, and what is missing to go right through it.
    /// draw lays the stroke at a moment over the given channels, now is the moment it is in and rate how fast its time runs.
    pub fn meets(&self, now: f64, from: f64, to: f64, rate: f64, left: bool, ahead: f64, grip: bool, base: &Arr<f64>, draw: &dyn Fn(f64, &Arr<f64>), dt: f64, first: bool) {
        if !first && now >= self.meet.get() { return; }
        let y: f64 = 1.3862944 / self.flow.half.get();
        let mut best = (1e9, 0., 0., from);
        let c: Arr<f64> = Arr::<f64>::new(Motion::N);
        let held: Arr<f64> = Arr::<f64>::new(Motion::N);
        // first the whole time, then more closely around the best moment of it
        let mut about: f64 = from;
        for i in 0..33 {
            if i == 17 || i == 25 { about = best.3; }
            let t: f64 = if i < 17 { from + (to - from) * i as f64 / 16. } else { max(from, min(to, about + (to - from) / 16. * if i < 25 { (i - 21) as f64 / 4. } else { (i - 29) as f64 / 16. })) };
            base.copy_to(0, &c, 0, Motion::N);
            draw(t, &c);
            let on: f64 = ahead * (1. - if grip { c[Motion::LON] } else { 0. });
            c.add(Motion::RZ, on);
            c.add(Motion::LZ, on);
            // what is left by then of the pose before, see Flow.step
            let u: f64 = max(0., t - now) / max(0.1, rate);
            let e: f64 = (-y * u).exp();
            for k in 0..Motion::N { c.add(k, e * (self.flow.off[k] + (self.flow.vel[k] + self.flow.off[k] * y) * u)); }
            let p = self.seen_at(&c, left);
            let h: f64 = hypot(p[0], p[2]);
            let (ax, ay) = (p[0].atan2(p[2]), p[1].atan2(h));
            // rather in the middle of the time in which it hurts
            let far: f64 = hypot(ax, ay) + 0.25 * ((t - from) / (to - from) - 0.5).abs();
            if far < best.0 {
                best = (far, ax, ay, t);
                c.copy_to(0, &held, 0, Motion::N);
            }
        }
        // turned, an arm may no longer reach as far as before: see what is still missing then
        for _ in 0..4 {
            held.copy_to(0, &c, 0, Motion::N);
            self.bend(&c, best.1, best.2);
            let p = self.seen_at(&c, left);
            best.1 += p[0].atan2(p[2]);
            best.2 += p[1].atan2(hypot(p[0], p[2]));
        }
        self.meet.set(best.3);
        let most = |v: f64| max(-1.4, min(1.4, v));
        if first { self.aim_x.set(most(best.1)); self.aim_y.set(most(best.2)); } else {
            self.aim_x.set(FirstPerson::ease(self.aim_x.get(), most(best.1), 40., dt));
            self.aim_y.set(FirstPerson::ease(self.aim_y.get(), most(best.2), 40., dt));
        }
    }
    /// turned and nodded are how far the view moved since the last frame, in radians to the left and up.
    pub fn update(&self, dt: f64, f: &Ref<Fighter>, hold: Hold, turned: f64, nodded: f64, sprint: bool) -> Arr<f64> {
        self.t.add(dt);
        if dt <= 0. { return self.flow.out.clone(); }
        let m: Ref<motion::Travel> = f.travel.clone();
        let k: weapon::Kind = f.weapon.peek().kind.get();
        let armed: bool = hold == Hold::WEAPON;
        let fists: bool = !armed && hold == Hold::EMPTY && k == weapon::Kind::FISTS;
        let v: f64 = hypot(m.left.get(), m.forward.get());
        let ph: f64 = m.phase.get() * 2. * PI;
        self.on.set(FirstPerson::ease(self.on.get(), if m.ground.get() && !m.swim.get() && !m.climb.get() { Motion::ss(0.2, 1.6, v) } else { 0. }, 10., dt));
        self.run.set(FirstPerson::ease(self.run.get(), (if sprint && f.attack.peek().is_null() && f.act().is_null()
            && !f.aiming.get() { 1 } else { 0 }) as f64, 9., dt));
        self.guard.set(FirstPerson::ease(self.guard.get(), (if f.guard.get() && f.attack.peek().is_null() { 1 } else { 0 }) as f64, 18., dt));
        self.aim.set(FirstPerson::ease(self.aim.get(), (if f.aiming.get() && f.attack.peek().is_null() && f.dodge.get() < 0. { 1 } else { 0 }) as f64, 15.,
            dt));
        let odd: bool = m.swim.get() || m.climb.get() || m.glide.get();
        self.special.set(FirstPerson::ease(self.special.get(), (if odd { 1 } else { 0 }) as f64, 9., dt));
        let base: Arr<f64> = if armed { FirstPerson::st().IDLE.get(&(if !f.off.peek().is_null() { weapon::Kind::DAGGERS } else { k })) } else if hold == Hold::ITEM { FirstPerson::st().ITEM.clone() } else if hold == Hold::BLOCK { FirstPerson::st().BLOCK.clone() } else if f.ready.get() > 0. && fists { FirstPerson::st().IDLE.get(&weapon::Kind::FISTS) } else { FirstPerson::st().LOOSE.clone() };
        let rest: Arr<f64> = base.clone();
        base.copy_to(0, &self.c, 0, Motion::N);
        if self.run.get() > 0.001 {
            Motion::mix(&self.c, &(if armed { FirstPerson::st().RUN.get(&k) } else { FirstPerson::st().LOOSERUN.clone() }),
                if armed { self.run.get() } else if hold == Hold::EMPTY { self.run.get() } else { self.run.get() * 0.35 }, &Arr::NULL);
        }
        if self.guard.get() > 0.001 { Motion::mix(&self.c, &FirstPerson::st().GUARD.get(&k), self.guard.get(), &Arr::NULL); }
        if f.shield.get() && k.one_hand() && hold != Hold::ITEM && hold != Hold::BLOCK {
            let e: f64 = Motion::ss(0., 1., self.guard.get());
            self.c.set(Motion::LX, 0.37 + (0.13_f64 - 0.37) * e);
            self.c.set(Motion::LY, 0.97 + (1.20_f64 - 0.97) * e - self.run.get() * 0.05);
            self.c.set(Motion::LZ, 0.32 + (0.42_f64 - 0.32) * e);
            self.c.set(Motion::LON, 0.);
            self.c.set(Motion::EL, 0.35);
            if e > 0. {
                self.c.sub(Motion::RX, 0.06 * e);
                self.c.sub(Motion::RY, 0.10 * e);
            }
        }
        if k.gun() && armed {
            if self.aim.get() > 0.001 {
                let a: Arr<f64> = FirstPerson::p(&(if k.two.get() { s!("r=0,1.395,.19 b=0,0,1 lon=1 er=.5 el=-.05") } else { s!("r=0,1.365,.52 b=0,0,1 l=.05,1.30,.47 er=.1 el=.1") }));
                Motion::mix(&self.c, &a, self.aim.get(), &Arr::NULL);
            }
            let q: f64 = f.recoil.get();
            self.c.sub(Motion::RZ, q * (if k.two.get() { 0.055 } else { 0.075 }));
            self.c.add(Motion::BY, q * (if k.two.get() { 0.07 } else { 0.20 }) * (1. - self.aim.get() * 0.5));
            self.c.add(Motion::RY, q * 0.012);
            if !k.two.get() && self.aim.get() > 0.3 { self.c.sub(Motion::LZ, q * 0.07); }
            self.reload(f.weapon.peek().gun.peek(), k);
        }
        // attacks and work
        if !f.attack.peek().is_null() {
            if f.swing.get() != self.last_swing.get() {
                self.last_swing.set(f.swing.get());
                self.flow.change();
                self.hit.set(true);
            }
            self.stroke(&f.attack.peek().clip, f.time.get(), &self.c);
        } else if self.hit.get() {
            self.hit.set(false);
            self.flow.change();
        }
        let act: Ref<motion::Clip> = f.act();
        if act != self.last_act.get() {
            self.last_act.set(act.clone());
            self.last_time.set(-1.);
            self.flow.change();
        }
        self.impact.mul((-dt * 16.).exp());
        if !act.is_null() && f.attack.peek().is_null() {
            let own: Ref<motion::Clip> = FirstPerson::st().SEEN.get(&act);
            let s: f64 = f.play_time();
            let works: bool = act == Style::st().MINE || act == Style::st().CHOP || act == Style::st().DIG;
            if !own.is_null() {
                own.at(min(s, own.length.get()), &self.over);
                let w: f64 = if works { 1. } else { min(1., s * 14.) * min(1., max(0., own.length.get() - s) * 9.) };
                Motion::mix(&self.c, &self.over, w, &(if act == Style::st().CAST { FirstPerson::st().LEFT.clone() } else { Arr::NULL }));
                if act == Style::st().CAST { self.c.mul(Motion::LON, 1. - w); }
                if act == Style::st().CASTUP { self.c.mul(Motion::LON, 1. - w); }
            } else if !f.action.peek().equals(&s!("hurt")) {
                act.at(min(s, act.length.get()), &self.over);
                Motion::mix(&self.c, &FirstPerson::seen(&self.over), min(1., s * 10.) * min(1., (act.length.get() - s) * 6.), &Arr::NULL);
            }
            if works && self.last_time.get() >= 0. && self.last_time.get() < 0.25 && s >= 0.25 {
                self.impact.set(1.);
                self.v_push.sub(2, 0.55);
                self.v_push.add(1, 0.25);
            }
            self.last_time.set(s);
        }
        FirstPerson::still(&self.c);
        if self.special.get() > 0.001 {
            let r: Arr<f64> = Arr::<f64>::new(Motion::N);
            Motion::travel(&m, &FirstPerson::st().REST, &r);
            FirstPerson::still(&r);
            if m.climb.get() {
                r.set(Motion::LX, 0.20);
                r.set(Motion::RX, -0.20);
                r.set(Motion::LY, 1.50 + (r[Motion::LY] - 1.62) * 0.8);
                r.set(Motion::RY, 1.50 + (r[Motion::RY] - 1.62) * 0.8);
                r.set(Motion::LZ, r.put(Motion::RZ, 0.42));
                r.sub(Motion::LY, 0.10);
                r.sub(Motion::RY, 0.10);
            } else if m.glide.get() {
                r.set(Motion::LY, r.put(Motion::RY, 1.74));
                r.set(Motion::LZ, r.put(Motion::RZ, 0.34));
                r.set(Motion::LX, 0.24);
                r.set(Motion::RX, -0.24);
                r.set(Motion::BX, 0.9);
                r.set(Motion::BY, 0.);
                r.set(Motion::BZ, 0.2);
                r.set(Motion::OX, -0.9);
                r.set(Motion::OZ, 0.2);
            } else {
                let s: f64 = ph.sin();
                let q: f64 = ph.cos();
                r.set(Motion::LX, 0.10 + 0.26 * max(0., 0.5 - 0.5 * q));
                r.set(Motion::LY, 1.28 + 0.05 * s);
                r.set(Motion::LZ, 0.40 + 0.16 * q);
                r.set(Motion::RX, -r[Motion::LX]);
                r.set(Motion::RY, r[Motion::LY]);
                r.set(Motion::RZ, r[Motion::LZ]);
                r.set(Motion::BX, 0.3);
                r.set(Motion::BY, -0.1);
                r.set(Motion::BZ, 0.9);
                r.set(Motion::OX, -0.3);
                r.set(Motion::OY, -0.1);
                r.set(Motion::OZ, 0.9);
            }
            r.set(Motion::LON, 0.);
            if odd { Motion::mix(&self.c, &r, self.special.get(), &Arr::NULL); } else { Motion::mix(&self.c, &r, self.special.get() * 0.3, &Arr::NULL); }
        }
        // life: breath, steps, jumping, being knocked about
        let calm: f64 = 1. - self.aim.get() * 0.85;
        let busy: f64 = if !f.attack.peek().is_null() { 0.3 } else { 1. };
        let A: f64 = self.on.get() * (0.0085 + 0.0125 * self.run.get()) * calm * busy;
        let sx: f64 = -ph.sin() * A * 1.25;
        let sy: f64 = (2. * ph + 0.5).cos() * A * 0.85;
        let sw: f64 = ph.cos() * self.on.get() * (if hold == Hold::EMPTY { 0.030 + 0.060 * self.run.get() } else { 0.008
            + 0.012 * self.run.get() }) * calm * busy;
        let br: f64 = (self.t.get() * 1.7).sin() * 0.0045 * calm;
        let dr: f64 = (self.t.get() * 0.83 + 1.).sin() * 0.0035 * calm;
        let air: f64 = if m.ground.get() || odd { 0. } else { max(-0.075, min(0.10, -m.vy.get() * 0.013)) };
        self.v_fall.add(((air - m.landing.get() * 0.06 - self.fall.get()) * 210. - self.v_fall.get() * 17.) * min(dt, 0.03));
        self.fall.add(self.v_fall.get() * min(dt, 0.03));
        for i in 0..3 {
            self.v_push.add(i, (-self.push[i] * 260. - self.v_push[i] * 22.) * min(dt, 0.03));
            self.push.add(i, self.v_push[i] * min(dt, 0.03));
            self.push.set(i, max(-0.16, min(0.16, self.push[i])));
        }
        for s in 0..2 {
            let h: i32 = if s == 0 { Motion::RX } else { Motion::LX };
            let sd: f64 = (if s == 0 { -1 } else { 1 }) as f64;
            self.c.add(h, sx + dr + self.push[0]);
            self.c.add(h + 1, sy + br + self.fall.get() + self.push[1] - m.crouch.get() * 0.015);
            self.c.add(h + 2, sd * sw + self.push[2]);
            if hold == Hold::EMPTY { self.c.add(h + 1, max(0., sd * ph.cos()) * self.on.get() * self.run.get() * 0.05); }
        }
        self.c.add(Motion::BX, sx * 1.6);
        self.c.add(Motion::BY, br * 2. + dr * 2. + self.push[1] * 1.4 - self.fall.get() * 0.8);
        self.c.add(Motion::OY, br * 2.);
        if f.dodge.get() >= 0. {
            let q: f64 = (PI * min(1., f.dodge.get() / (if f.rolling() { 0.56 } else { 0.38 }))).sin();
            self.c.sub(Motion::RY, 0.10 * q);
            self.c.sub(Motion::LY, 0.04 * q);
        }
        self.fresh.set(max(0., self.fresh.get() - dt / 0.40));
        if self.fresh.get() > 0. {
            let x: f64 = 1. - self.fresh.get();
            let b: f64 = 1. + 2.2 * (x - 1.).powf(3.) + 1.2 * (x - 1.).powf(2.);
            let e: f64 = 1. - b;
            self.c.sub(Motion::RY, 0.42 * e);
            self.c.sub(Motion::RZ, 0.10 * e);
            self.c.sub(Motion::BY, 0.9 * e);
            self.c.add(Motion::BX, 0.5 * e);
            if k == weapon::Kind::DAGGERS && armed || hold == Hold::EMPTY {
                self.c.sub(Motion::LY, 0.42 * e);
                self.c.sub(Motion::OY, 0.9 * e);
            }
        }
        // the arms are a little late when the head turns
        let ty: f64 = max(-0.10, min(0.10, -turned / dt * 0.020)) * calm * busy;
        let tp: f64 = max(-0.08, min(0.08, -nodded / dt * 0.018)) * calm * busy;
        let h: f64 = min(dt, 0.03);
        self.v_yaw.add(((ty - self.yaw.get()) * 170. - self.v_yaw.get() * 19.) * h);
        self.yaw.add(self.v_yaw.get() * h);
        self.v_pitch.add(((tp - self.pitch.get()) * 170. - self.v_pitch.get() * 19.) * h);
        self.pitch.add(self.v_pitch.get() * h);
        self.roll.set(FirstPerson::ease(self.roll.get(), self.yaw.get() * 0.7 + max(-1., min(1., m.left.get() / 5.)) * 0.035 * self.on.get(), 10., dt));
        let ahead: f64 = FirstPerson::AHEAD * (1. - (if k.grip.get() > 0. { self.c[Motion::LON] } else { 0. }));
        self.c.add(Motion::RZ, ahead);
        self.c.add(Motion::LZ, ahead);
        let grip: bool = k.grip.get() > 0.;
        let o: Arr<f64> = self.flow.step(&self.c, dt).copy();
        // whatever strikes goes through the middle of the view, where the hero aims
        let mut turn: f64 = 0.;
        let mut id: i32 = -1;
        let at: Ref<Attack> = f.attack.get();
        let own: Ref<motion::Clip> = if at.is_null() && !act.is_null() { FirstPerson::st().SEEN.get(&act) } else { Ref::NULL };
        let works: bool = !own.is_null() && (act == Style::st().MINE || act == Style::st().CHOP || act == Style::st().DIG);
        if !at.is_null() && !matches!(at.limb.get(), attack::Limb::FOOT_L | attack::Limb::FOOT_R | attack::Limb::BODY) {
            let t: f64 = f.time.get();
            let second: bool = at.again.get() >= 0. && t > at.to.get();
            let (from, to) = if second { (at.again.get(), at.again_to.get()) } else { (at.from.get(), at.to.get()) };
            id = f.swing.get() * 2 + second as i32;
            let first: bool = self.meet.get() < 0. || self.stroke_id.get() != id;
            let left: bool = matches!(at.limb.get(), attack::Limb::OFFHAND | attack::Limb::FIST_L);
            let rate: f64 = f.weapon.peek().speed.get() * f.style().speed.get() * f.tempo.get();
            self.meets(t, from, min(to, from + 0.30), rate, left, FirstPerson::AHEAD, grip, &rest, &|t, c| self.stroke(&at.clip, t, c), dt, first);
            turn = if second { 1. } else { Motion::ss(0., at.from.get(), t) };
            let end: f64 = if at.again.get() >= 0. { at.again_to.get() } else { at.to.get() };
            turn *= 1. - Motion::ss(end, end + 0.22, t);
        } else if works && armed {
            let s: f64 = f.play_time();
            id = -2;
            let first: bool = self.meet.get() < 0. || s < self.last_work.get() || self.stroke_id.get() != id;
            self.last_work.set(s);
            self.meets(s, 0.22, 0.27, f.act_speed.get(), false, FirstPerson::AHEAD, grip, &rest, &|t, c| own.at(t, c), dt, first);
            turn = Motion::ss(0., 0.22, s) * (1. - Motion::ss(0.34, 0.50, s));
        } else { self.meet.set(-1.); }
        if self.loose.get() { turn = 0.; }
        let (x, y) = (self.aim_x.get() * turn, self.aim_y.get() * turn);
        // from one stroke into the next, or out of one that was cut short, without a jump
        if id != self.stroke_id.get() {
            self.kept_x.set(self.bent_x.get() - x);
            self.kept_y.set(self.bent_y.get() - y);
            self.stroke_id.set(id);
        }
        self.kept_x.set(FirstPerson::ease(self.kept_x.get(), 0., 24., dt));
        self.kept_y.set(FirstPerson::ease(self.kept_y.get(), 0., 24., dt));
        self.bent_x.set(x + self.kept_x.get());
        self.bent_y.set(y + self.kept_y.get());
        if hypot(self.bent_x.get(), self.bent_y.get()) > 1e-4 { self.bend(&o, self.bent_x.get(), self.bent_y.get()); }
        let n: Arr<f64> = arr![o[Motion::RX] + o[Motion::BX] * 0.7, o[Motion::RY] + o[Motion::BY] * 0.7, o[Motion::RZ] + o[Motion::BZ] * 0.7];
        let mut want: Arr<f64> = if k.gun() && armed || hold == Hold::ITEM || hold == Hold::BLOCK { FirstPerson::st().DOWN.clone() } else { FirstPerson::st().HANDGRIP.clone() };
        let mut sp: f64 = 0.;
        let d: Arr<f64> = Arr::<f64>::new(3);
        for i in 0..3 {
            d.set(i, (n[i] - self.tip[i]) / dt);
            sp += d[i] * d[i];
            self.tip.set(i, n[i]);
        }
        sp = sp.sqrt();
        let cuts: bool = !f.attack.peek().is_null() && armed && sp > 1.2;
        let digs: bool = act == Style::st().MINE || act == Style::st().CHOP;
        if act == Style::st().DIG { want = arr![0., 0.8, 0.5]; } else if act == Style::st().MINE { want = arr![0.30, -0.55,
            0.78]; } else if act == Style::st().CHOP { want = arr![0.86, -0.30, 0.40]; }
        for i in 0..3 {
            self.edge.get().set(i, FirstPerson::ease(self.edge.peek()[i], if cuts && !digs { d[i] / sp } else { want[i] }, (if cuts { 26 } else { 12 }) as f64,
                dt));
        }
        // the eyes ride along
        let B: f64 = self.on.get() * (0.0085 + 0.0145 * self.run.get()) * calm;
        self.head_x.set(FirstPerson::ease(self.head_x.get(), ph.sin() * B * 0.7, 25., dt));
        self.head_y.set(FirstPerson::ease(self.head_y.get(), (2. * ph).cos() * B - m.landing.get() * 0.035, 25., dt));
        let mut lean: f64 = 0.;
        let mut dip: f64 = 0.;
        if f.dodge.get() >= 0. {
            let q: f64 = (PI * min(1., f.dodge.get() / (if f.rolling() { 0.56 } else { 0.38 }))).sin();
            dip = (if f.rolling() { -0.42 } else { -0.08 }) * q;
            lean = 0.06 * q;
        }
        self.head_y.add(dip * min(1., dt * 25.));
        let swing: f64 = if !f.attack.peek().is_null() && f.attack.peek().live(f.time.get()) { max(-0.022, min(0.022, -d[0] * 0.0035)) } else { 0. };
        self.head_roll.set(FirstPerson::ease(self.head_roll.get(), swing + lean + ph.sin() * B * 0.12 - max(-1., min(1.,
            m.left.get() / 5.)) * 0.010 * self.on.get(), 14., dt));
        self.head_pitch.set(FirstPerson::ease(self.head_pitch.get(), (if !f.attack.peek().is_null() && f.attack.peek().live(f.time.get()) { max(-0.02,
            min(0.02, d[1] * 0.003)) } else { 0. }) - self.impact.get() * 0.006, 16., dt));
        o
    }
    /// The gun tips over, the free hand takes out what is empty, brings what is full and works the action.
    pub fn reload(&self, g: &Ref<Gun>, k: weapon::Kind) {
        if g.is_null() || g.reloading.get() < 0. { return; }
        let x: f64 = min(1., g.reloading.get() / g.reload.get());
        let in_: f64 = Motion::ss(0., 0.14, x) * (1. - Motion::ss(0.86, 1., x));
        let away: f64 = Motion::ss(0.18, 0.36, x) * (1. - Motion::ss(0.44, 0.60, x));
        let slap: f64 = max(0., 1. - (x - 0.64).abs() / 0.05);
        let rack: f64 = max(0., 1. - (x - 0.78).abs() / 0.07);
        let two: bool = k.two.get();
        let a: Arr<f64> = FirstPerson::p(&(if two { s!("r=-.20,1.24,.22 b=.34,.36,.86 er=.5 l=.02,1.24,.50 o=-.2,.6,.7 el=.1") } else { s!("r=-.15,1.31,.42 b=.30,.55,.78 er=.35 l=-.06,1.20,.40 o=-.3,.8,.5 el=.2") }));
        a.sub(Motion::LY, 0.34 * away);
        a.add(Motion::LX, 0.20 * away);
        a.sub(Motion::LZ, 0.12 * away);
        a.add(Motion::LY, 0.035 * slap);
        a.add(Motion::RY, 0.022 * slap);
        a.add(Motion::BY, 0.06 * slap);
        let q: f64 = Motion::ss(0.66, 0.73, x);
        if two {
            a.sub(Motion::LX, 0.10 * q);
            a.add(Motion::LY, 0.07 * q);
            a.add(Motion::LZ, (-0.12 * rack + 0.02) * q);
        } else {
            a.sub(Motion::LX, 0.05 * q);
            a.add(Motion::LY, 0.15 * q);
            a.add(Motion::LZ, (0.05 - 0.12 * rack) * q);
        }
        a.add(Motion::RZ, 0.02 * rack);
        Motion::mix(&self.c, &a, in_, &Arr::NULL);
        self.c.mul(Motion::LON, 1. - in_);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Hold(pub i16);
#[derive(Default)]
pub struct HoldData {}
rt::kinds!(Hold, HoldData, HoldStatics, "engine.combat.FirstPerson.Hold", ["EMPTY", "ITEM", "BLOCK", "WEAPON"]);
/// What all of `Hold` share.
#[derive(Default)]
pub struct HoldStatics { pub all: rt::shared::Kinds<Hold, HoldData>, }
static HOLD_STATICS: rt::shared::Statics<HoldStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Hold {
    pub const EMPTY: Hold = Hold(0);
    pub const ITEM: Hold = Hold(1);
    pub const BLOCK: Hold = Hold(2);
    pub const WEAPON: Hold = Hold(3);
    #[inline]
    pub fn st() -> &'static HoldStatics { HOLD_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static HoldStatics) { st.all.make(4, Hold); }
    pub fn construct(self) {}
}

