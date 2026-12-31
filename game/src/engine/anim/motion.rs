#[allow(unused_imports)]
use crate::prelude::*;

/// Motion for two-legged characters. A moment of movement is a list of numbers (channels): where the hips, hands and feet are, how the
/// torso twists and where the weapon points. Clips, walking and aiming all write channels; solve() turns them into bones with
/// inverse kinematics. Because everything blends as positions, moves flow into each other and feet stay planted.
/// Units are metres for a 1.72 m tall body facing +z with its left side at +x; other proportions are adapted automatically.
pub struct Motion;
/// What all of `Motion` share.
#[derive(Default)]
pub struct MotionStatics {
    // Open hands, right and left: how far the hand is turned by the next six numbers and not by what it would hold, where its fingers point and where its palm
    // faces.
    /// Shapes of the right and left hand, see Fingers.
    pub NAMES: Fin<Map<Str, Arr<i32>>>,
    /// Weights for blending only part of the body.
    pub ALL: Fin<Arr<f64>>,
    pub UPPER: Fin<Arr<f64>>,
    pub ARMS: Fin<Arr<f64>>,
    pub RIGHT: Fin<Arr<f64>>,
    pub STEP: Fin<Local<Arr<f64>>>,
    pub STEP2: Fin<Local<Arr<f64>>>,
    pub STANDS: Fin<Arr<Str>>,
    pub IDS: Fin<Map<Ref<Rig>, Ref<Ids>>>,
    /// Ahead and a little outwards: its opposite lies behind the back.
    pub AHEAD: Fin<Arr<Arr<f64>>>,
    pub BELOW: Fin<Arr<f64>>,
}
static MOTION_STATICS: rt::shared::Statics<MotionStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Motion {
    pub const HX: i32 = 0;
    pub const HY: i32 = 1;
    pub const HZ: i32 = 2;
    pub const HYAW: i32 = 3;
    pub const HPIT: i32 = 4;
    pub const HROL: i32 = 5;
    pub const CYAW: i32 = 6;
    pub const CPIT: i32 = 7;
    pub const CROL: i32 = 8;
    pub const NYAW: i32 = 9;
    pub const NPIT: i32 = 10;
    pub const RX: i32 = 11;
    pub const RY: i32 = 12;
    pub const RZ: i32 = 13;
    pub const BX: i32 = 14;
    pub const BY: i32 = 15;
    pub const BZ: i32 = 16;
    pub const LX: i32 = 17;
    pub const LY: i32 = 18;
    pub const LZ: i32 = 19;
    pub const LON: i32 = 20;
    pub const FLX: i32 = 21;
    pub const FLY: i32 = 22;
    pub const FLZ: i32 = 23;
    pub const FLW: i32 = 24;
    pub const FRX: i32 = 25;
    pub const FRY: i32 = 26;
    pub const FRZ: i32 = 27;
    pub const FRW: i32 = 28;
    pub const ER: i32 = 29;
    pub const EL: i32 = 30;
    pub const FLP: i32 = 31;
    pub const FRP: i32 = 32;
    pub const TUCK: i32 = 33;
    pub const OX: i32 = 34;
    pub const OY: i32 = 35;
    pub const OZ: i32 = 36;
    pub const NROL: i32 = 37;
    pub const GR: i32 = 38;
    pub const FR: i32 = 39;
    pub const PR: i32 = 42;
    pub const GL: i32 = 45;
    pub const FL: i32 = 46;
    pub const PL: i32 = 49;
    pub const HR: i32 = 52;
    pub const HL: i32 = 60;
    pub const N: i32 = 68;
    /// How far a wrist bends by itself, and how far at most (radians); how far it turns the forearm.
    pub const EASY: f64 = 0.30;
    pub const BENT: f64 = 1.30;
    pub const TURN: f64 = 1.85;
    #[inline]
    pub fn st() -> &'static MotionStatics { MOTION_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MotionStatics) {
        Fin::init(&st.NAMES, Map::new());
        {
            let a: Arr<Any> = arr![Any::of(s!("h")), Any::of(Motion::HX), Any::of(3), Any::of(s!("hx")), Any::of(Motion::HX), Any::of(1), Any::of(s!("hy")),
                Any::of(Motion::HY), Any::of(1), Any::of(s!("hz")), Any::of(Motion::HZ), Any::of(1), Any::of(s!("hyaw")), Any::of(Motion::HYAW), Any::of(1),
                Any::of(s!("hpit")), Any::of(Motion::HPIT), Any::of(1), Any::of(s!("hrol")), Any::of(Motion::HROL), Any::of(1), Any::of(s!("cyaw")),
                Any::of(Motion::CYAW), Any::of(1), Any::of(s!("cpit")), Any::of(Motion::CPIT), Any::of(1), Any::of(s!("crol")), Any::of(Motion::CROL),
                Any::of(1), Any::of(s!("nyaw")), Any::of(Motion::NYAW), Any::of(1), Any::of(s!("npit")), Any::of(Motion::NPIT), Any::of(1),
                Any::of(s!("nrol")), Any::of(Motion::NROL), Any::of(1), Any::of(s!("r")), Any::of(Motion::RX), Any::of(3), Any::of(s!("b")),
                Any::of(Motion::BX), Any::of(3), Any::of(s!("l")), Any::of(Motion::LX), Any::of(3), Any::of(s!("lon")), Any::of(Motion::LON), Any::of(1),
                Any::of(s!("fl")), Any::of(Motion::FLX), Any::of(3), Any::of(s!("flw")), Any::of(Motion::FLW), Any::of(1), Any::of(s!("fr")),
                Any::of(Motion::FRX), Any::of(3), Any::of(s!("frw")), Any::of(Motion::FRW), Any::of(1), Any::of(s!("er")), Any::of(Motion::ER), Any::of(1),
                Any::of(s!("el")), Any::of(Motion::EL), Any::of(1), Any::of(s!("flp")), Any::of(Motion::FLP), Any::of(1), Any::of(s!("frp")),
                Any::of(Motion::FRP), Any::of(1), Any::of(s!("tuck")), Any::of(Motion::TUCK), Any::of(1), Any::of(s!("o")), Any::of(Motion::OX), Any::of(3),
                Any::of(s!("rw")), Any::of(Motion::GR), Any::of(1), Any::of(s!("rf")), Any::of(Motion::FR), Any::of(3), Any::of(s!("rp")), Any::of(Motion::PR),
                Any::of(3), Any::of(s!("lw")), Any::of(Motion::GL), Any::of(1), Any::of(s!("lf")), Any::of(Motion::FL), Any::of(3), Any::of(s!("lp")),
                Any::of(Motion::PL), Any::of(3), Any::of(s!("rs")), Any::of(Motion::HR), Any::of(Fingers::N), Any::of(s!("ls")), Any::of(Motion::HL),
                Any::of(Fingers::N)];
            for i in (0..a.len()).step_by(3) {
                Motion::st().NAMES.put_quiet(a[i].clone().take::<Str>(), arr![a[i + 1].clone().take::<i32>(), a[i + 2].clone().take::<i32>()]);
            }
        }
        Fin::init(&st.ALL, Motion::mask(1., 1., 1.));
        Fin::init(&st.UPPER, Motion::mask(1., 0.25, 0.));
        Fin::init(&st.ARMS, Motion::mask(1., 0., 0.));
        Fin::init(&st.RIGHT, Motion::mask(1., 0., 0.));
        {
            for i in arr![Motion::LX, Motion::LY, Motion::LZ, Motion::LON, Motion::EL, Motion::OX, Motion::OY, Motion::OZ].iter() { Motion::st().RIGHT.set(i,
                0.); }
            for i in Motion::GL..Motion::PL + 3 { Motion::st().RIGHT.set(i, 0.); }
            for i in Motion::HL..Motion::N { Motion::st().RIGHT.set(i, 0.); }
        }
        Fin::init(&st.STEP, Local::with(fun!(move || Arr::<f64>::new(Motion::N))));
        Fin::init(&st.STEP2, Local::with(fun!(move || Arr::<f64>::new(Motion::N))));
        Fin::init(&st.STANDS, arr![s!("stand1"), s!("stand2"), s!("stand5"), s!("stand3"), s!("stand6"), s!("stand4")]);
        Fin::init(&st.IDS, Map::new());
        Fin::init(&st.AHEAD, arr![arr![0.48, -0.26, 0.84], arr![-0.48, -0.26, 0.84]]);
        Fin::init(&st.BELOW, arr![0., -1., 0.]);
    }
    /// Standing relaxed. b is the direction the main-hand weapon points, o the off-hand one.
    pub fn rest() -> Arr<f64> {
        let c: Arr<f64> = Arr::<f64>::new(Motion::N);
        c.set(Motion::RX, -0.27);
        c.set(Motion::RY, 0.88);
        c.set(Motion::RZ, 0.07);
        c.set(Motion::BX, -0.05);
        c.set(Motion::BY, -0.35);
        c.set(Motion::BZ, 1.);
        c.set(Motion::LX, 0.27);
        c.set(Motion::LY, 0.88);
        c.set(Motion::LZ, 0.07);
        c.set(Motion::OX, 0.05);
        c.set(Motion::OY, -0.35);
        c.set(Motion::OZ, 1.);
        c.set(Motion::FR + 1, c.put(Motion::FL + 1, -1.));
        c.set(Motion::PR, 1.);
        c.set(Motion::PL, -1.);
        Fingers::st().RELAX.copy_to(0, &c, Motion::HR, Fingers::N);
        Fingers::st().RELAX.copy_to(0, &c, Motion::HL, Fingers::N);
        c
    }
    /// Reads "hy=-.1 r=-.3,1.2,.4" into a copy of base. rf and rp (lf and lp) turn an open hand: where the fingers point and the palm faces, until rw=0.
    /// rs=fist (ls) gives it a shape of Fingers.
    pub fn parse(base: &Arr<f64>, s: &Str) -> Arr<f64> {
        let c: Arr<f64> = base.copy();
        for t in s.trim().split(&s!("\\s+")).iter() {
            if t.is_empty() { continue; }
            let e: i32 = t.index_of('=' as u16 as i32);
            let at: Arr<i32> = Motion::st().NAMES.get(&(if e < 0 { t.clone() } else { t.substring_to(0, e) }));
            if at.is_null() { Ex::text(ExKind::IllegalArgument, &cat!("unknown channel in \"", t, "\"")).throw(); }
            if at[1] == Fingers::N && is_letter(t.char_at(e + 1)) {
                Fingers::shape(&t.substring(e + 1)).copy_to(0, &c, at[0], Fingers::N);
                continue;
            }
            if at[0] == Motion::FR || at[0] == Motion::PR { c.set(Motion::GR, 1.); }
            if at[0] == Motion::FL || at[0] == Motion::PL { c.set(Motion::GL, 1.); }
            let v: Arr<Str> = t.substring(e + 1).split(&s!(","));
            if v.len() != at[1] { Ex::text(ExKind::IllegalArgument, &cat!("\"", t, "\" needs ", at[1], " numbers")).throw(); }
            for i in 0..v.len() { c.set(at[0] + i, parse_double(&v[i].clone())); }
        }
        c
    }
    /// Swaps left and right. The main weapon stays in the right hand of the result only if the caller swaps weapons too.
    pub fn mirror(c: &Arr<f64>) -> Arr<f64> {
        let o: Arr<f64> = c.copy();
        for i in arr![Motion::HX, Motion::HYAW, Motion::HROL, Motion::CYAW, Motion::CROL, Motion::NYAW, Motion::NROL].iter() { o.set(i, -c[i]); }
        for i in 0..3 {
            let s: f64 = (if i == 0 { -1 } else { 1 }) as f64;
            o.set(Motion::RX + i, s * c[Motion::LX + i]);
            o.set(Motion::LX + i, s * c[Motion::RX + i]);
            o.set(Motion::BX + i, s * c[Motion::OX + i]);
            o.set(Motion::OX + i, s * c[Motion::BX + i]);
            o.set(Motion::FLX + i, s * c[Motion::FRX + i]);
            o.set(Motion::FRX + i, s * c[Motion::FLX + i]);
            o.set(Motion::FR + i, s * c[Motion::FL + i]);
            o.set(Motion::FL + i, s * c[Motion::FR + i]);
            o.set(Motion::PR + i, s * c[Motion::PL + i]);
            o.set(Motion::PL + i, s * c[Motion::PR + i]);
        }
        o.set(Motion::GR, c[Motion::GL]);
        o.set(Motion::GL, c[Motion::GR]);
        for i in 0..Fingers::N {
            o.set(Motion::HR + i, c[Motion::HL + i]);
            o.set(Motion::HL + i, c[Motion::HR + i]);
        }
        o.set(Motion::FLW, -c[Motion::FRW]);
        o.set(Motion::FRW, -c[Motion::FLW]);
        o.set(Motion::ER, c[Motion::EL]);
        o.set(Motion::EL, c[Motion::ER]);
        o.set(Motion::FLP, c[Motion::FRP]);
        o.set(Motion::FRP, c[Motion::FLP]);
        o
    }
    pub fn mask(up: f64, hip: f64, leg: f64) -> Arr<f64> {
        let m: Arr<f64> = Arr::<f64>::new(Motion::N);
        m.fill(up);
        for i in Motion::HX..=Motion::HROL { m.set(i, hip); }
        for i in Motion::FLX..=Motion::FRW { m.set(i, leg); }
        m.set(Motion::FLP, m.put(Motion::FRP, m.put(Motion::TUCK, leg)));
        if hip == 0. {
            m.set(Motion::CYAW, m.put(Motion::CPIT, m.put(Motion::CROL, m.put(Motion::NYAW, m.put(Motion::NPIT, m.put(Motion::NROL, 0.))))));
        }
        m
    }
    pub fn mix(a: &Arr<f64>, b: &Arr<f64>, w: f64, mask: &Arr<f64>) {
        for i in 0..Motion::N { a.add(i, (b[i] - a[i]) * w * (if mask.is_null() { 1. } else { mask[i] })); }
    }
    pub fn cycle(v: f64) -> f64 { 1.05 + 2. * Motion::ss(0.8, 6., v) }
    pub fn ss(a: f64, b: f64, x: f64) -> f64 {
        let t: f64 = rt::names::max(0., rt::names::min(1., (x - a) / (b - a)));
        t * t * (3. - 2. * t)
    }
    /// Bends down or gives way after a jump: the hands sink with the shoulders and hang below them.
    pub fn sink(s: &Ref<Travel>, c: &Arr<f64>) {
        let y: f64 = s.crouch.get() * 0.30 + s.landing.get() * 0.20;
        let z: f64 = s.crouch.get() * 0.20 + s.landing.get() * 0.10;
        c.sub(Motion::RY, y);
        c.sub(Motion::LY, y);
        c.add(Motion::RZ, z);
        c.add(Motion::LZ, z);
    }
    /// The recordings were made on other bodies, which stood a little lower: here everybody stands up straight, the shoulders low and wide open, the elbows
    /// behind the body and the hands beside the thighs.
    pub fn upright(g: &Arr<f64>) {
        let up: f64 = g[Motion::HY] * 0.72;
        g.sub(Motion::HY, up);
        g.mul(Motion::HZ, 0.45);
        g.mul(Motion::HX, 0.75);
        g.mul(Motion::HPIT, 0.5);
        g.mul(Motion::HROL, 0.8);
        g.set(Motion::CPIT, g[Motion::CPIT] * 0.42 - 0.025);
        g.mul(Motion::CROL, 0.7);
        g.set(Motion::NPIT, g[Motion::NPIT] * 0.45);
        g.set(Motion::FLY, rt::names::max(0., g[Motion::FLY] + 0.022));
        g.set(Motion::FRY, rt::names::max(0., g[Motion::FRY] + 0.022));
        g.mul(Motion::FLW, 0.6);
        g.mul(Motion::FRW, 0.6);
        g.mul(Motion::FLX, 0.6);
        g.mul(Motion::FRX, 0.6);
        for s in 0..2 {
            let o: i32 = if s == 0 { Motion::RX } else { Motion::LX };
            let sg: f64 = (if s == 0 { -1 } else { 1 }) as f64;
            let x: f64 = g[o] * sg;
            let low: f64 = Motion::ss(1.02, 0.92, g[o + 1]);
            g.set(o, sg * (x + (rt::names::max(0.215, 0.215 + (x - 0.24) * 0.55) - x) * low));
            g.sub(o + 1, up * 0.85 + 0.018 * low);
            g.add(o + 2, (g[o + 2] * 0.55 + 0.010 - g[o + 2]) * low);
            let e: i32 = if s == 0 { Motion::ER } else { Motion::EL };
            g.add(e, (rt::names::min(g[e], -0.34) - g[e]) * low);
        }
    }
    /// Standing quite still and the same on both sides, only breathing: for looking at a body and changing it.
    pub fn poise(t: f64) -> Arr<f64> {
        let a: Arr<f64> = Arr::<f64>::new(Motion::N);
        Motion::stand(0, 1.5, &a);
        let b: Arr<f64> = Motion::mirror(&a);
        for i in 0..Motion::N { a.set(i, (a[i] + b[i]) / 2.); }
        a.set(Motion::HX, a.put(Motion::HYAW, a.put(Motion::HROL, a.put(Motion::CYAW, a.put(Motion::CROL, a.put(Motion::NYAW, a.put(Motion::NROL,
            a.put(Motion::NPIT, 0.))))))));
        // In the editor put both soles on the floor, without the idle clip's lifted ankles.
        a.set(Motion::FLY, a.put(Motion::FRY, a.put(Motion::FLP, a.put(Motion::FRP, a.put(Motion::HZ, 0.)))));
        a.set(Motion::FLZ, a.put(Motion::FRZ, -0.014));
        a.set(Motion::HY, -0.002);
        let br: f64 = (t * 1.5).sin() * 0.35;
        a.add(Motion::CPIT, br * 0.012);
        a.add(Motion::RY, br * 0.004);
        a.add(Motion::LY, br * 0.004);
        a
    }
    pub fn stand(k: i32, t: f64, o: &Arr<f64>) {
        let c: Ref<Clip> = Moves::of(&Motion::st().STANDS[floor_mod(k, Motion::st().STANDS.len())]);
        let x: f64 = t % c.length.get();
        c.at(if x < 0. { x + c.length.get() } else { x }, o);
        Motion::upright(o);
    }
    /// Sitting on something: a recorded way to sit, lifted to the height of the seat, with the feet on the floor.
    pub fn sit(s: &Ref<Travel>, t: f64, c: &Arr<f64>) {
        let g: Arr<f64> = Motion::st().STEP.get();
        let g2: Arr<f64> = Motion::st().STEP2.get();
        let k: Ref<Clip> = Moves::of(&(if s.doze.get() { s!("sit3") } else if (s.seed.get() * 7.).abs() as i32 % 2 == 0 { s!("sit1") } else { s!("sit2") }));
        k.at(0., &g2);
        let x: f64 = t % k.length.get();
        k.at(if x < 0. { x + k.length.get() } else { x }, &g);
        let up: f64 = s.seat_y.get() - 0.80 - g2[Motion::HY];
        let on: f64 = -0.28 - g2[Motion::HZ];
        g.add(Motion::HY, up);
        g.add(Motion::RY, up);
        g.add(Motion::LY, up);
        for i in arr![Motion::HZ, Motion::RZ, Motion::LZ, Motion::FLZ, Motion::FRZ].iter() { g.add(i, on); }
        Motion::mix(c, &g, s.seat.get(), &Arr::NULL);
    }
    pub fn travelled(s: &Ref<Travel>, stance: &Arr<f64>, c: &Arr<f64>) -> bool {
        let o: Ref<Solver> = Solver::st().core.get();
        if o.is_null() { return false; }
        let k: Any = o.gaits();
        let t: Arr<f64> = Arr::<f64>::new(Solver::TRAVEL);
        Solver::put(s, &t, 0);
        !k.is_null() && o.travel(&k, &t, stance, c)
    }
    /// Writes the travelling pose. stance is how the character stands when still (relaxed or ready to fight).
    pub fn travel(s: &Ref<Travel>, stance: &Arr<f64>, c: &Arr<f64>) {
        if Motion::travelled(s, stance, c) { return; }
        stance.copy_to(0, c, 0, Motion::N);
        let v: f64 = hypot(s.left.get(), s.forward.get());
        let t: f64 = s.time.get() + s.seed.get();
        let br: f64 = (t * 1.9).sin();
        if s.swim.get() {
            Motion::stroke(s, c);
            return;
        }
        if s.climb.get() {
            Motion::climb(s, c);
            return;
        }
        if s.glide.get() {
            Motion::glide(s, c);
            return;
        }
        if !s.ground.get() && s.air.get() > 0.06 {
            Motion::air(s, c);
            return;
        }
        if s.steady.get() && s.seat.get() == 0. {
            GroundStride::pose(s, c);
            return;
        }
        let still: f64 = 1. - Motion::ss(0.1, 1.1, v);
        let calm: f64 = if stance[Motion::HY] > -0.03 { still } else { 0. };
        if calm > 0.001 {
            // everybody stands in a way of their own, and changes it from time to time
            let g: Arr<f64> = Motion::st().STEP.get();
            let g2: Arr<f64> = Motion::st().STEP2.get();
            let long1: f64 = 34.;
            let w0: f64 = t / long1 + s.seed.get() * 0.37;
            let a: i32 = w0.floor() as i32;
            let e: f64 = Motion::ss(0.94, 1., w0 - a as f64);
            Motion::stand(a, t, &g);
            if e > 0. {
                Motion::stand(a + 1, t, &g2);
                Motion::mix(&g, &g2, e, &Arr::NULL);
            }
            g.mul(Motion::GR, (if s.full.get() { 0 } else { 1 }) as f64);
            if s.full.get() {
                for i in Motion::BX..=Motion::BZ { g.set(i, stance[i]); }
            }
            for i in 0..Motion::N { c.add(i, (g[i] - c[i]) * calm); }
        }
        let sway: f64 = (t * 0.55).sin() + (t * 0.31 + 2.).sin() * 0.7;
        c.add(Motion::CPIT, br * 0.018);
        c.add(Motion::RY, br * 0.007);
        c.add(Motion::LY, br * 0.007);
        c.add(Motion::HY, br * 0.003 - s.crouch.get() * 0.30 - s.landing.get() * 0.20);
        c.add(Motion::CPIT, s.crouch.get() * 0.45 + s.landing.get() * 0.30);
        c.add(Motion::HPIT, s.crouch.get() * 0.20);
        let rest: f64 = still - calm;
        c.add(Motion::HX, sway * 0.012 * rest);
        c.add(Motion::HROL, sway * 0.012 * rest);
        c.sub(Motion::CROL, sway * 0.016 * rest);
        c.add(Motion::NYAW, (t * 0.23).sin() * (t * 0.71).sin() * (0.28 * calm + 0.04 * rest));
        if s.seat.get() > 0. {
            Motion::sit(s, t, c);
            if s.seat.get() > 0.4 { return; }
        }
        if v < 0.1 { return; }
        let run: f64 = Motion::ss(2.4, 6.2, v);
        let on: f64 = 1. - still;
        let dx: f64 = s.left.get() / v;
        let dz: f64 = s.forward.get() / v;
        let L: f64 = Motion::cycle(v);
        let D: f64 = 0.62 - 0.27 * run;
        let w: f64 = 2. * PI;
        let ph: f64 = s.phase.get();
        let back: f64 = (if dz < -0.2 { 1 } else { 0 }) as f64;
        let amp: f64 = rt::names::min(L * D, 0.98 + 0.2 * run) * (1. - 0.25 * dx.abs());
        // recorded steps, as long as the ground needs them
        let g: Arr<f64> = Motion::st().STEP.get();
        let g2: Arr<f64> = Motion::st().STEP2.get();
        Moves::of(&s!("walk")).at((ph * 48. + 2.) / 48., &g);
        if run > 0.001 {
            Moves::of(&s!("run")).at((ph * 48. + 2.) / 48., &g2);
            Motion::mix(&g, &g2, run, &Arr::NULL);
        }
        for f in 0_i32..2 {
            let o: i32 = if f == 0 { Motion::FLX } else { Motion::FRX };
            let a: f64 = g[o + 2] * L * (1. - 0.25 * dx.abs());
            let y: f64 = rt::names::max(0., g[o + 1]);
            let p: f64 = g[if f == 0 { Motion::FLP } else { Motion::FRP }];
            let side: f64 = (if f == 0 { 1 } else { -1 }) as f64;
            let bx: f64 = c[o] * 0.35 - side * 0.035 * run;
            let bz: f64 = c[o + 2] * 0.3;
            c.add(o, (bx + dx * a - c[o]) * on);
            c.add(o + 1, (y - c[o + 1]) * on);
            c.add(o + 2, (bz + dz * a - c[o + 2]) * on);
            let q: i32 = if f == 0 { Motion::FLP } else { Motion::FRP };
            c.set(q, p * on * (if dz < -0.2 { -0.4 } else { 1. }));
            let yw: i32 = if f == 0 { Motion::FLW } else { Motion::FRW };
            c.add(yw, (dx.atan2(rt::names::max(0.35, dz.abs())) * 0.35 * (if back > 0. { -1 } else { 1 }) as f64 - c[yw] * 0.7) * on);
        }
        let bob: f64 = (w * (ph * 2. - 0.06 - run * 0.2)).cos();
        let fw: f64 = rt::names::max(-0.35, dz);
        c.add(Motion::HY, (g[Motion::HY] - 0.012) * on);
        c.add(Motion::HX, g[Motion::HX] * on);
        c.add(Motion::HYAW, (g[Motion::HYAW] * dz + dx * 0.25) * on);
        c.add(Motion::HROL, g[Motion::HROL] * on);
        c.add(Motion::CYAW, (g[Motion::CYAW] * dz - dx * 0.15) * on);
        c.add(Motion::HPIT, g[Motion::HPIT] * fw * on);
        c.add(Motion::CPIT, g[Motion::CPIT] * fw * on);
        c.add(Motion::CROL, (g[Motion::CROL] - s.turn.get() * 0.055 * (0.4 + run)) * on);
        c.add(Motion::NROL, g[Motion::NROL] * on);
        c.sub(Motion::HROL, s.turn.get() * 0.045 * run * on);
        c.add(Motion::NPIT, 0.02 * run - bob * 0.015);
        c.add(Motion::NYAW, s.turn.get() * 0.06);
        let free: f64 = if stance[Motion::HY] > -0.03 { 1. } else { 0.45 };
        let sw: f64 = (0.17 + 0.20 * run) * free * on;
        for h in 0..2 {
            let a: f64 = (w * (ph - 0.05)).cos() * (if h == 0 { -1 } else { 1 }) as f64;
            let side: f64 = (if h == 0 { 1 } else { -1 }) as f64;
            let o: i32 = if h == 0 { Motion::LX } else { Motion::RX };
            if free == 1. {
                for i in 0..3 { c.add(o + i, (g[o + i] - c[o + i]) * on); }
                let e: i32 = if h == 0 { Motion::EL } else { Motion::ER };
                c.add(e, (g[e] - c[e]) * on);
            } else {
                c.add(o + 2, a * sw * 0.35);
                c.add(o + 1, bob * 0.018 * (1. + run) * on);
                c.add(o, side * 0.01 * run);
            }
        }
        if free == 1. {
            c.add(Motion::BY, (-0.15 + 0.25 * run + (w * ph).cos() * 0.2 * run - c[Motion::BY]) * on);
            c.add(Motion::BX, (-0.18 - c[Motion::BX]) * on * run);
            {
                let mut h: i32 = Motion::HR;
                while h <= Motion::HL {
                    for i in 0..Fingers::N { c.add(h + i, (Fingers::st().LOOSE[i] - c[h + i]) * on * run); }
                    h += Motion::HL - Motion::HR;
                }
            }
        }
    }
    pub fn shape(c: &Arr<f64>, at: i32, s: &Arr<f64>, k: f64) {
        for i in 0..Fingers::N { c.add(at + i, (s[i] - c[at + i]) * k); }
    }
    pub fn turn(c: &Arr<f64>, g: i32, fx: f64, fy: f64, fz: f64, px: f64, py: f64, pz: f64) {
        c.set(g, 1.);
        c.set(g + 1, fx);
        c.set(g + 2, fy);
        c.set(g + 3, fz);
        c.set(g + 4, px);
        c.set(g + 5, py);
        c.set(g + 6, pz);
    }
    pub fn air(s: &Ref<Travel>, c: &Arr<f64>) {
        let up: f64 = Motion::ss(-3.5, 3.5, s.vy.get());
        let fall: f64 = Motion::ss(-4., -16., s.vy.get());
        let t: f64 = s.time.get() * 9.;
        let k: f64 = Motion::ss(0.06, 0.2, s.air.get());
        let o: Arr<f64> = c.copy();
        o.set(Motion::HPIT, 0.10 * up - 0.05);
        o.set(Motion::CPIT, 0.08 - 0.1 * fall);
        o.set(Motion::FLX, 0.02);
        o.set(Motion::FLY, 0.30 * up + 0.12);
        o.set(Motion::FLZ, 0.16 * up - 0.05 + t.sin() * 0.10 * fall);
        o.set(Motion::FLP, 0.5);
        o.set(Motion::FRX, -0.02);
        o.set(Motion::FRY, 0.14 * up + 0.20);
        o.set(Motion::FRZ, -0.22 * up - 0.08 - t.sin() * 0.10 * fall);
        o.set(Motion::FRP, 0.7);
        o.set(Motion::LX, 0.42 + 0.16 * fall);
        o.set(Motion::LY, 1.12 + 0.10 * up + 0.36 * fall + t.sin() * 0.07 * fall);
        o.set(Motion::LZ, 0.12 - 0.1 * up);
        o.set(Motion::EL, 0.35);
        Motion::shape(&o, Motion::HL, &Fingers::st().SPLAY, 0.8);
        if c[Motion::LON] < 0.5 {
            Motion::shape(&o, Motion::HR, &Fingers::st().SPLAY, 0.8);
            o.set(Motion::RX, -0.42 - 0.12 * fall);
            o.set(Motion::RY, 1.10 + 0.30 * fall + t.cos() * 0.07 * fall);
            o.set(Motion::RZ, 0.10 + 0.08 * up);
            o.set(Motion::ER, 0.35);
        }
        Motion::mix(c, &o, k, &Arr::NULL);
    }
    /// Recorded strokes: treading water when still, long pulls when going somewhere.
    pub fn stroke(s: &Ref<Travel>, c: &Arr<f64>) {
        let go: f64 = Motion::ss(0.3, 1.5, hypot(s.left.get(), s.forward.get()));
        let still: Ref<Clip> = Moves::look(&s!("float"));
        let on: Ref<Clip> = Moves::look(&s!("swim"));
        if still.is_null() || on.is_null() {
            Motion::swim(s, c);
            return;
        }
        let g: Arr<f64> = Motion::st().STEP.get();
        still.at((s.time.get() + s.seed.get()) % still.length.get(), c);
        c.set(Motion::HZ, 0.);
        c.sub(Motion::HY, 0.10);
        if go > 0. {
            on.at(s.phase.get() * on.length.get(), &g);
            Motion::mix(c, &g, go, &Arr::NULL);
        }
    }
    pub fn swim(s: &Ref<Travel>, c: &Arr<f64>) {
        let w: f64 = 2. * PI;
        let p: f64 = s.phase.get() * w;
        let go: f64 = Motion::ss(0.3, 1.5, hypot(s.left.get(), s.forward.get()));
        let r: Arr<f64> = Motion::rest();
        r.copy_to(0, c, 0, Motion::N);
        c.set(Motion::HPIT, 0.25 + 1. * go);
        c.set(Motion::HY, -0.12 + 0.30 * go * 0. + p.sin() * 0.02);
        c.set(Motion::CPIT, -0.12 * go);
        c.set(Motion::NPIT, -0.25 * go);
        let sr: f64 = p.sin();
        let cr: f64 = p.cos();
        let hy: f64 = 0.92;
        let hz: f64 = go * 0.35;
        c.set(Motion::LX, 0.30 + 0.26 * rt::names::max(0., cr));
        c.set(Motion::LY, 1.10 - 0.05 * go + sr * 0.10);
        c.set(Motion::LZ, 0.30 + 0.40 * go * (0.4 + 0.6 * sr));
        c.set(Motion::RX, -c[Motion::LX]);
        c.set(Motion::RY, c[Motion::LY]);
        c.set(Motion::RZ, c[Motion::LZ]);
        c.set(Motion::FLX, 0.04);
        c.set(Motion::FLY, 0.10 + go * 0.55 + (p * 2.).sin() * 0.09);
        c.set(Motion::FLZ, -0.10 - go * 0.60);
        c.set(Motion::FRX, -0.04);
        c.set(Motion::FRY, 0.10 + go * 0.55 - (p * 2.).sin() * 0.09);
        c.set(Motion::FRZ, -0.10 - go * 0.60);
        c.set(Motion::FLP, c.put(Motion::FRP, 0.5 + go * 0.8));
        c.set(Motion::BY, -0.8);
        c.set(Motion::BZ, -0.3);
        Motion::shape(c, Motion::HR, &Fingers::st().FLAT, 0.8);
        Motion::shape(c, Motion::HL, &Fingers::st().FLAT, 0.8);
        let push: f64 = rt::names::max(0., -p.sin());
        Motion::turn(c, Motion::GL, 0.15, 0.25 * (1. - go), 1., -0.35 - 0.5 * push, -1. + 0.4 * push, -0.55 * push);
        Motion::turn(c, Motion::GR, -0.15, 0.25 * (1. - go), 1., 0.35 + 0.5 * push, -1. + 0.4 * push, -0.55 * push);
    }
    pub fn climb(s: &Ref<Travel>, c: &Arr<f64>) {
        let w: f64 = 2. * PI;
        let p: f64 = s.phase.get() * w;
        let a: f64 = p.sin();
        let sl: f64 = p.cos();
        let r: Arr<f64> = Motion::rest();
        r.copy_to(0, c, 0, Motion::N);
        c.set(Motion::HY, -0.10 + a.abs() * 0.03);
        c.set(Motion::HZ, -0.03);
        c.set(Motion::HPIT, 0.05);
        c.set(Motion::CPIT, -0.04);
        c.set(Motion::NPIT, -0.35);
        c.set(Motion::CROL, a * 0.06);
        c.set(Motion::HX, a * 0.02);
        c.set(Motion::LX, 0.24);
        c.set(Motion::LY, 1.55 + a * 0.22);
        c.set(Motion::LZ, 0.30);
        c.set(Motion::RX, -0.24);
        c.set(Motion::RY, 1.55 - a * 0.22);
        c.set(Motion::RZ, 0.30);
        Motion::turn(c, Motion::GL, -0.10, 1., 0.12, 0., -0.12, 1.);
        Motion::turn(c, Motion::GR, 0.10, 1., 0.12, 0., -0.12, 1.);
        Motion::shape(c, Motion::HL, &Fingers::st().CLAW, 1. - 0.55 * rt::names::max(0., sl));
        Motion::shape(c, Motion::HR, &Fingers::st().CLAW, 1. - 0.55 * rt::names::max(0., -sl));
        c.set(Motion::ER, c.put(Motion::EL, 0.25));
        c.set(Motion::FLX, 0.10);
        c.set(Motion::FLY, 0.34 - a * 0.20);
        c.set(Motion::FLZ, 0.20);
        c.set(Motion::FRX, -0.10);
        c.set(Motion::FRY, 0.34 + a * 0.20);
        c.set(Motion::FRZ, 0.20);
        c.set(Motion::FLP, c.put(Motion::FRP, -0.35));
        c.set(Motion::FLW, 0.35);
        c.set(Motion::FRW, -0.35);
        c.set(Motion::BY, -1.);
        c.set(Motion::BZ, -0.2);
    }
    pub fn glide(s: &Ref<Travel>, c: &Arr<f64>) {
        let t: f64 = s.time.get();
        let a: f64 = (t * 2.1).sin() * 0.04;
        let r: Arr<f64> = Motion::rest();
        r.copy_to(0, c, 0, Motion::N);
        c.set(Motion::HPIT, 0.22 + s.forward.get() * 0.015);
        c.set(Motion::HROL, -s.turn.get() * 0.12 + a * 0.3);
        c.set(Motion::CPIT, 0.05);
        c.set(Motion::NPIT, -0.05);
        c.set(Motion::LX, 0.27);
        c.set(Motion::LY, 1.86);
        c.set(Motion::LZ, 0.16);
        c.set(Motion::RX, -0.27);
        c.set(Motion::RY, 1.86);
        c.set(Motion::RZ, 0.16);
        c.set(Motion::BX, 1.);
        c.set(Motion::BY, 0.);
        c.set(Motion::BZ, 0.15);
        c.set(Motion::OX, -1.);
        c.set(Motion::OY, 0.);
        c.set(Motion::OZ, 0.15);
        Motion::shape(c, Motion::HR, &Fingers::st().GRIP, 1.);
        Motion::shape(c, Motion::HL, &Fingers::st().GRIP, 1.);
        c.set(Motion::ER, c.put(Motion::EL, 0.1));
        c.set(Motion::FLX, 0.02);
        c.set(Motion::FLY, 0.12 + a);
        c.set(Motion::FLZ, -0.22 + a);
        c.set(Motion::FRX, -0.03);
        c.set(Motion::FRY, 0.20 - a);
        c.set(Motion::FRZ, -0.32 - a);
        c.set(Motion::FLP, c.put(Motion::FRP, 0.9));
    }
    pub fn len(r: &Ref<Rig>, a: i32, b: i32) -> f64 {
        let p: Ref<rig::Bone> = r.get(a);
        let q: Ref<rig::Bone> = r.get(b);
        ((p.x.get() - q.x.get()) * (p.x.get() - q.x.get()) + (p.y.get() - q.y.get()) * (p.y.get() - q.y.get())
            + (p.z.get() - q.z.get()) * (p.z.get() - q.z.get())).sqrt()
    }
    /// Bends the pose so hands, feet and weapon end up where the channels say. grip is how far the off hand holds the weapon from the main hand.
    /// lift holds the ground height under the left and right foot relative to the body, or is null. edge is the direction the weapon's cutting edge should
    /// face, or null.
    pub fn solve(p: &Ref<Pose>, c: &Arr<f64>, grip: f64, lift: &Arr<f64>, edge: &Arr<f64>) {
        if Motion::bent(p, c, grip, lift, edge) { return; }
        let r: Ref<Rig> = p.rig.clone();
        let I: Ref<Ids> = Motion::st().IDS.compute_if_absent(r.clone(), |a0: &Ref<Rig>| Ids::new(a0));
        let sc: f64 = I.leg.get();
        let step: f64 = rt::names::min(1., sc);
        let lo: f64 = if lift.is_null() { 0. } else { rt::names::max(-0.45 * step, rt::names::min(0., rt::names::min(lift[0], lift[1]))) };
        p.root.set(0, c[Motion::HX] * sc);
        p.root.set(1, c[Motion::HY] * sc + lo);
        p.root.set(2, c[Motion::HZ] * sc);
        let Wh: Arr<f64> = Q::euler(c[Motion::HPIT], c[Motion::HYAW], c[Motion::HROL]);
        let S: Arr<f64> = Q::euler(c[Motion::CPIT] * 0.45, c[Motion::CYAW] * 0.4, c[Motion::CROL] * 0.5);
        let C: Arr<f64> = Q::euler(c[Motion::CPIT] * 0.55, c[Motion::CYAW] * 0.6, c[Motion::CROL] * 0.5);
        p.q.set(I.hips.get(), Wh.clone());
        p.q.set(I.spine.get(), S.clone());
        p.q.set(I.chest.get(), C.clone());
        let Ws: Arr<f64> = Q::mul(&Wh, &S);
        let Wc: Arr<f64> = Q::mul(&Ws, &C);
        let hp: Arr<f64> = arr![r.bones.at(I.hips.get()).x.get() + p.root[0], r.bones.at(I.hips.get()).y.get() + p.root[1], r.bones.at(I.hips.get()).z.get()
            + p.root[2]];
        let sp: Arr<f64> = Motion::at(&r, &hp, &Wh, I.hips.get(), I.spine.get());
        let cp: Arr<f64> = Motion::at(&r, &sp, &Ws, I.spine.get(), I.chest.get());
        let flip: f64 = (if c[Motion::HPIT].abs() > 1.6 { 0 } else { 1 }) as f64;
        let face: Arr<f64> = Q::euler(c[Motion::NPIT], c[Motion::NYAW], c[Motion::HROL] * 0.3 + c[Motion::CROL] * 0.3 + c[Motion::NROL]);
        let Wn: Arr<f64> = Q::lerp(&Wc, &face, 0.82 * flip * (1. - 0.5 * c[Motion::TUCK]));
        p.q.set(I.head.get(), Q::mul(&Q::inv(&Wc), &Wn));
        for f in 0..2 {
            let o: i32 = if f == 0 { Motion::FLX } else { Motion::FRX };
            let a: i32 = if f == 0 { I.leg_l.get() } else { I.leg_r.get() };
            let b: i32 = if f == 0 { I.shin_l.get() } else { I.shin_r.get() };
            let d: i32 = if f == 0 { I.foot_l.get() } else { I.foot_r.get() };
            let k: Ref<rig::Bone> = r.get(d);
            let j: Arr<f64> = Motion::at(&r, &hp, &Wh, I.hips.get(), a);
            let t: Arr<f64> = arr![k.x.get() + c[o] * sc, k.y.get() + c[o + 1] * sc + (if lift.is_null() { 0. } else { rt::names::max(-0.45 * step,
                rt::names::min(0.5 * step, lift[f])) }), k.z.get() + c[o + 2] * sc];
            if c[Motion::TUCK] > 0. {
                let u: Arr<f64> = Q::rot(&Wh, k.x.get() * 0.9, -0.40 * sc, 0.30 * sc);
                for i in 0..3 { t.add(i, (hp[i] + u[i] - t[i]) * c[Motion::TUCK]); }
            }
            let yaw: f64 = c[if f == 0 { Motion::FLW } else { Motion::FRW }];
            let pit: f64 = c[if f == 0 { Motion::FLP } else { Motion::FRP }];
            let hw: Arr<f64> = Q::lerp(&Q::mul(&Wh, &Q::axis(0., 1., 0., -c[Motion::HYAW])), &Q::id(), 0.4 * (1. - c[Motion::TUCK]));
            let ld: Arr<f64> = Q::rot(&Q::inv(&hw), t[0] - j[0], t[1] - j[1], t[2] - j[2]);
            let mut pole: Arr<f64> = Motion::carry(&Motion::st().BELOW, &arr![yaw.sin() + (if f == 0 { 0.10 } else { -0.10 }), 0., yaw.cos()], &ld);
            pole = Q::rot(&hw, pole[0], pole[1], pole[2]);
            let w: Arr<Arr<f64>> = Motion::limb(&r, &j, a, b, d, &t, &pole);
            p.q.set(a, Q::mul(&Q::inv(&Wh), &w[0]));
            p.q.set(b, Q::mul(&Q::inv(&w[0]), &w[1]));
            let mut ft: Arr<f64> = Q::mul(&Q::axis(0., 1., 0., yaw), &Q::axis(1., 0., 0., pit));
            if c[Motion::TUCK] > 0. { ft = Q::lerp(&ft, &w[1], c[Motion::TUCK]); }
            let reach: f64 = w[2][0];
            if reach > 0. { ft = Q::lerp(&ft, &w[1], rt::names::min(1., reach * 4.)); }
            p.q.set(d, Q::mul(&Q::inv(&w[1]), &ft));
        }
        let as_: f64 = I.arm.get();
        let mid: f64 = 1.385;
        let R: Arr<f64> = Motion::hand(c, Motion::RX, as_, I.shoulder.get(), mid);
        let Lh: Arr<f64> = Motion::hand(c, Motion::LX, as_, I.shoulder.get(), mid);
        let B: Arr<f64> = Motion::unit(c[Motion::BX], c[Motion::BY], c[Motion::BZ]);
        // a body that sinks to reach low ground takes its hands along, or the elbows fold out like wings
        R.add(1, lo);
        Lh.add(1, lo);
        if I.wide.get() > 0. {
            R.add(0, I.wide.get() * rt::names::max(-1., rt::names::min(1., c[Motion::RX] / 0.2)));
            Lh.add(0, I.wide.get() * rt::names::max(-1., rt::names::min(1., c[Motion::LX] / 0.2)));
        }
        if c[Motion::TUCK] > 0. {
            for i in 0..3 {
                let u: Arr<f64> = Q::rot(&Wh, -0.16, 0.10 * sc, 0.30 * sc);
                let v: Arr<f64> = Q::rot(&Wh, 0.16, 0.10 * sc, 0.30 * sc);
                R.add(i, (hp[i] + u[i] - R[i]) * c[Motion::TUCK]);
                Lh.add(i, (hp[i] + v[i] - Lh[i]) * c[Motion::TUCK]);
            }
        }
        let gr: Arr<Arr<f64>> = Motion::arm(p, &r, &Wc, &cp, I.chest.get(), I.arm_r.get(), I.fore_r.get(), I.hand_r.get(), &R, c[Motion::ER], -1, &B, edge, c,
            &Arr::NULL, 0.);
        let mut mid2: Arr<f64> = Arr::NULL;
        if c[Motion::LON] > 0. {
            mid2 = gr[1].clone();
            for i in 0..3 {
                Lh.add(i, (gr[0][i] + B[i] * grip * as_ - Lh[i]) * c[Motion::LON]);
                mid2.add(i, B[i] * grip * as_);
            }
        }
        let mut O: Arr<f64> = Motion::unit(c[Motion::OX], c[Motion::OY], c[Motion::OZ]);
        if c[Motion::LON] > 0.5 { O = B.clone(); }
        Motion::arm(p, &r, &Wc, &cp, I.chest.get(), I.arm_l.get(), I.fore_l.get(), I.hand_l.get(), &Lh, c[Motion::EL], 1, &O,
            &(if c[Motion::LON] > 0.5 { Arr::NULL } else { edge.clone() }), c, &mid2, c[Motion::LON]);
    }
    pub fn bent(p: &Ref<Pose>, c: &Arr<f64>, grip: f64, lift: &Arr<f64>, edge: &Arr<f64>) -> bool {
        let o: Ref<Solver> = Solver::st().core.get();
        let r: Any = if o.is_null() { Any::NULL } else { o.of_1(&p.rig) };
        if r.is_null() { return false; }
        let mut t: Arr<f64> = p.scratch.get();
        if t.is_null() || t.len() != 90 { t = p.scratch.put(Arr::<f64>::new(90)); }
        let hr: i32 = p.rig.core_ids.peek()[9];
        let hl: i32 = p.rig.core_ids.peek()[6];
        let g: Arr<Arr<f64>> = p.girth.get();
        let w: Arr<f64> = arr![grip, (if lift.is_null() { 0 } else { 1 }) as f64, if lift.is_null() { 0. } else { lift[0] },
            if lift.is_null() { 0. } else { lift[1] }, (if edge.is_null() { 0 } else { 1 }) as f64, if edge.is_null() { 0. } else { edge[0] },
            if edge.is_null() { 0. } else { edge[1] }, if edge.is_null() { 0. } else { edge[2] }, if g.is_null() { 1. } else { g[hr][0] },
            if g.is_null() { 1. } else { g[hr][1] }, if g.is_null() { 1. } else { g[hl][0] }, if g.is_null() { 1. } else { g[hl][1] }, p.thick[0], p.thick[1]];
        if !o.bend(&r, c, &w, &t) { return false; }
        Solver::give(p, 16, &t);
        t.copy_to(64, &p.root, 0, 3);
        p.slant.set(0, Solver::four(&t, 67));
        p.slant.set(1, Solver::four(&t, 71));
        true
    }
    pub fn hand(c: &Arr<f64>, o: i32, as_: f64, sh: f64, mid: f64) -> Arr<f64> { arr![c[o] * as_, sh + (c[o + 1] - mid) * as_, c[o + 2] * as_] }
    pub fn unit(x: f64, y: f64, z: f64) -> Arr<f64> {
        let l: f64 = (x * x + y * y + z * z).sqrt();
        if l < 1e-6 { arr![0., 0., 1.] } else { arr![x / l, y / l, z / l] }
    }
    pub fn at(r: &Ref<Rig>, pp: &Arr<f64>, W: &Arr<f64>, parent: i32, child: i32) -> Arr<f64> {
        let a: Ref<rig::Bone> = r.get(parent);
        let b: Ref<rig::Bone> = r.get(child);
        let o: Arr<f64> = Q::rot(W, b.x.get() - a.x.get(), b.y.get() - a.y.get(), b.z.get() - a.z.get());
        arr![pp[0] + o[0], pp[1] + o[1], pp[2] + o[2]]
    }
    // One arm: t is where the wrist goes when the hand holds something that points along B, two the place of the handle for a second hand (weight on), or
    // null. Open hands turn as the channels say.
    // The wrist never bends farther than a wrist can: what is held slants across the palm instead. Returns where the wrist and the middle of the handle are.
    /// Which way an elbow or knee points while the limb reaches along d: the way it points while reaching along d0 is carried over by the shortest turn. The
    /// only direction in which
    /// that is undecided is the one opposite to d0, where no limb ever goes, so nothing can flip over (a fixed pole has two such places, and arms swing right
    /// through them).
    pub fn carry(d0: &Arr<f64>, e0: &Arr<f64>, d: &Arr<f64>) -> Arr<f64> {
        let v: Arr<f64> = Q::rot(&Q::between(d0[0], d0[1], d0[2], d[0], d[1], d[2]), e0[0], e0[1], e0[2]);
        v
    }
    pub fn elbow(half: &Arr<f64>, j: &Arr<f64>, t: &Arr<f64>, side: i32, flare: f64) -> Arr<f64> {
        let h: Arr<f64> = Q::inv(half);
        let mut d: Arr<f64> = Q::rot(&h, t[0] - j[0], t[1] - j[1], t[2] - j[2]);
        let l: f64 = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if l < 1e-6 { d = Motion::st().BELOW.clone(); }
        let e: Arr<f64> = Motion::carry(&Motion::st().AHEAD[if side > 0 { 0 } else { 1 }], &arr![side as f64 * (0.55 + flare * 0.8), -1. + flare * 1.35, 0.],
            &d);
        Q::rot(half, e[0], e[1], e[2])
    }
    pub fn arm(p: &Ref<Pose>, r: &Ref<Rig>, Wc: &Arr<f64>, cp: &Arr<f64>, chest: i32, a: i32, b: i32, h: i32, t: &Arr<f64>, flare: f64, side: i32,
        B: &Arr<f64>, edge: &Arr<f64>, c: &Arr<f64>, two: &Arr<f64>, on: f64) -> Arr<Arr<f64>> {
        let j: Arr<f64> = Motion::at(r, cp, Wc, chest, a);
        let half: Arr<f64> = Q::lerp(Wc, &Q::axis(0., 1., 0., c[Motion::HYAW] + c[Motion::CYAW]), 0.5);
        let mut aim: Arr<f64> = t.copy();
        let mut W: Arr<f64> = Arr::NULL;
        let mut H: Arr<f64> = Arr::NULL;
        let mut w: Arr<Arr<f64>> = Arr::NULL;
        let G: i32 = if side < 0 { Motion::GR } else { Motion::GL };
        let open: f64 = rt::names::max(0., rt::names::min(1., c[G]));
        let k: f64 = r.hand.get();
        let gi: Arr<f64> = if p.girth.peek().is_null() { Arr::NULL } else { p.girth.peek()[h].clone() };
        let kx: f64 = k * (if gi.is_null() { 1. } else { gi[0] });
        let ky: f64 = k * (if gi.is_null() { 1. } else { gi[1] });
        let mut mid: Arr<f64> = Arr::NULL;
        for it in 0..3 {
            w = Motion::limb(r, &j, a, b, h, &aim, &Motion::elbow(&half, &j, &aim, side, flare));
            let g: Arr<f64> = Q::rot(&w[1], 0., 0., 1.);
            W = Q::mul(&Q::between(g[0], g[1], g[2], B[0], B[1], B[2]), &w[1]);
            if !edge.is_null() {
                let e: Arr<f64> = Q::rot(&W, 0., -1., 0.);
                let d: f64 = edge[0] * B[0] + edge[1] * B[1] + edge[2] * B[2];
                let x: f64 = edge[0] - B[0] * d;
                let y: f64 = edge[1] - B[1] * d;
                let z: f64 = edge[2] - B[2] * d;
                let l: f64 = (x * x + y * y + z * z).sqrt();
                if l > 0.2 {
                    W = Q::mul(&Q::lerp(&Q::id(), &Q::between(e[0], e[1], e[2], x, y, z), rt::names::min(1., l * 1.4 - 0.2)), &W);
                }
            }
            H = Motion::wrist(&w[1], &W, side, true);
            if open > 0. {
                let f: Arr<f64> = Motion::unit(c[G + 1], c[G + 2], c[G + 3]);
                let n: Arr<f64> = Motion::unit(c[G + 4], c[G + 5], c[G + 6]);
                let O: Arr<f64> = Q::mul(&Q::frame(&f, &n), &Q::inv(&Q::frame(&arr![0.5 * side as f64, -0.866, 0.], &arr![-0.866 * side as f64, -0.5, 0.])));
                H = Q::lerp(&H, &Motion::wrist(&w[1], &O, side, false), open);
            }
            // the handle stays where it was meant to be, whatever the wrist does
            let was: Arr<f64> = Q::rot(&W, side as f64 * 0.010 * k, -0.053 * k, 0.);
            let is: Arr<f64> = Q::rot(&H, side as f64 * Pose::gx(p.thick[if side < 0 { 0 } else { 1 }]) * kx,
                Pose::gy(p.thick[if side < 0 { 0 } else { 1 }]) * ky, 0.);
            mid = Arr::<f64>::new(3);
            let to: Arr<f64> = Arr::<f64>::new(3);
            for i in 0..3 {
                let mut m: f64 = t[i] + was[i];
                if !two.is_null() { m += (two[i] - m) * on; }
                mid.set(i, m);
                to.set(i, t[i] + (m - is[i] - t[i]) * (1. - open));
            }
            if it == 2 { break; }
            aim = to.clone();
        }
        p.q.set(a, Q::mul(&Q::inv(Wc), &w[0]));
        p.q.set(b, Q::mul(&Q::inv(&w[0]), &w[1]));
        p.q.set(h, Q::mul(&Q::inv(&w[1]), &H));
        p.slant.set(if side < 0 { 0 } else { 1 }, if open > 0.5 { Q::id() } else { Q::mul(&Q::inv(&H), &W) });
        arr![w[3].clone(), mid.clone()]
    }
    /// The nearest turn to W that a hand on this forearm can take. held: part of the way is left to what lies in the hand.
    pub fn wrist(fore: &Arr<f64>, W: &Arr<f64>, side: i32, held: bool) -> Arr<f64> {
        let x: f64 = 0.5 * side as f64;
        let y: f64 = -0.866;
        let r: Arr<f64> = Q::mul(&Q::inv(fore), W);
        if r[3] < 0. {
            for i in 0..4 { r.set(i, -r[i]); }
        }
        let mut a: f64 = 2. * (r[0] * x + r[1] * y).atan2(r[3]);
        if a > PI { a -= 2. * PI; }
        if a < -PI { a += 2. * PI; }
        let mut turn: Arr<f64> = Q::axis(x, y, 0., a);
        let swing: Arr<f64> = Q::mul(&r, &Q::inv(&turn));
        if swing[3] < 0. {
            for i in 0..4 { swing.set(i, -swing[i]); }
        }
        let s: f64 = 2. * rt::names::min(1., swing[3]).acos();
        let mut to: f64 = if held { if s < Motion::EASY { s } else { Motion::EASY + (s - Motion::EASY) * 0.42 } } else { s };
        to = if to < Motion::BENT * 0.8 { to } else { Motion::BENT * (1. - 0.2 * (-(to - Motion::BENT * 0.8) / (Motion::BENT * 0.2)).exp()) };
        if !held && a.abs() > Motion::TURN { turn = Q::axis(x, y, 0., signum(a) * Motion::TURN * (PI - a.abs()) / (PI - Motion::TURN)); }
        // no hand goes all the way round: past its end it comes back, so that it never jumps to the other side
        Q::mul(fore, &Q::mul(&(if s < 1e-6 { Q::id() } else { Motion::part(&swing, to / s) }), &turn))
    }
    pub fn part(q: &Arr<f64>, k: f64) -> Arr<f64> {
        let a: f64 = 2. * rt::names::max(-1., rt::names::min(1., q[3])).acos();
        if a < 1e-6 { Q::id() } else { Q::axis(q[0], q[1], q[2], a * k) }
    }
    /// Two-bone reach: rotations of the upper and lower bone, how far short it fell, and where the end really is.
    pub fn limb(r: &Ref<Rig>, j: &Arr<f64>, a: i32, b: i32, e: i32, t: &Arr<f64>, pole: &Arr<f64>) -> Arr<Arr<f64>> {
        let A: Ref<rig::Bone> = r.get(a);
        let B: Ref<rig::Bone> = r.get(b);
        let E: Ref<rig::Bone> = r.get(e);
        let l1: f64 = Motion::len(r, a, b);
        let l2: f64 = Motion::len(r, b, e);
        let mut dx: f64 = t[0] - j[0];
        let mut dy: f64 = t[1] - j[1];
        let mut dz: f64 = t[2] - j[2];
        let mut d: f64 = (dx * dx + dy * dy + dz * dz).sqrt();
        let max: f64 = (l1 + l2) * 0.995;
        let min: f64 = (l1 - l2).abs() + 0.06 * (l1 + l2);
        let over: f64 = rt::names::max(0., d - max);
        if d < 1e-6 {
            dy = -1.;
            d = 1.;
        }
        dx /= d;
        dy /= d;
        dz /= d;
        // legs slow down before they are quite straight or quite folded: right at the end a hair's breadth would snap the knee
        if !A.name.starts_with(&s!("arm")) {
            let four: bool = !A.name.starts_with(&s!("leg"));
            let all: f64 = l1 + l2;
            let e0: f64 = all * (if four { 0.90 } else { 0.965 });
            let e1: f64 = all * 0.995 - e0;
            let f0: f64 = rt::names::max(all * (if four { 0.52 } else { 0.40 }), min + 0.10 * all);
            let f1: f64 = f0 - rt::names::max(all * (if four { 0.34 } else { 0.22 }), min);
            if d > e0 { d = e0 + e1 * (1. - (-(d - e0) / e1).exp()); } else if d < f0 { d = f0 - f1 * (1. - (-(f0 - d) / f1).exp()); }
        }
        d = rt::names::max(min, rt::names::min(max, d));
        let k: f64 = (l1 * l1 + d * d - l2 * l2) / (2. * d);
        let h: f64 = rt::names::max(0., l1 * l1 - k * k).sqrt();
        let q: f64 = pole[0] * dx + pole[1] * dy + pole[2] * dz;
        let mut px: f64 = pole[0] - dx * q;
        let mut py: f64 = pole[1] - dy * q;
        let mut pz: f64 = pole[2] - dz * q;
        let mut pl: f64 = (px * px + py * py + pz * pz).sqrt();
        if pl < 1e-5 {
            px = 0.;
            py = 0.;
            pz = 1.;
            pl = 1.;
        }
        px /= pl;
        py /= pl;
        pz /= pl;
        let mx: f64 = dx * k + px * h;
        let my: f64 = dy * k + py * h;
        let mz: f64 = dz * k + pz * h;
        let ex: f64 = dx * d;
        let ey: f64 = dy * d;
        let ez: f64 = dz * d;
        // turn each bone onto its new direction, then twist so the rest-pose front keeps facing the bend
        // the front of each bone lies in the plane of the bend, a quarter turn from the bone: it stays there however tightly the limb is folded
        let w: f64 = d - k;
        let W1: Arr<f64> = Motion::aim(B.x.get() - A.x.get(), B.y.get() - A.y.get(), B.z.get() - A.z.get(), mx, my, mz, px * k - dx * h, py * k - dy * h,
            pz * k - dz * h, if E.is_null() { 1. } else { Motion::bend_sign(&A, &B, &E, pole) });
        let W2: Arr<f64> = Motion::aim(E.x.get() - B.x.get(), E.y.get() - B.y.get(), E.z.get() - B.z.get(), ex - mx, ey - my, ez - mz, px * w + dx * h, py * w
            + dy * h, pz * w + dz * h, Motion::bend_sign(&A, &B, &E, pole));
        arr![W1.clone(), W2.clone(), arr![over], arr![j[0] + ex, j[1] + ey, j[2] + ez]]
    }
    /// A leg that bends the way its own body was made: the knee keeps to the side of the leg it lies on at rest, carried along with the leg, and at rest every
    /// bone lies as it was drawn.
    /// way: where the knee points if the leg was made straight. Returns what limb returns.
    pub fn leg(r: &Ref<Rig>, j: &Arr<f64>, a: i32, b: i32, e: i32, t: &Arr<f64>, way: &Arr<f64>) -> Arr<Arr<f64>> {
        let A: Ref<rig::Bone> = r.get(a);
        let B: Ref<rig::Bone> = r.get(b);
        let E: Ref<rig::Bone> = r.get(e);
        let u: Arr<f64> = arr![B.x.get() - A.x.get(), B.y.get() - A.y.get(), B.z.get() - A.z.get()];
        let v: Arr<f64> = arr![E.x.get() - B.x.get(), E.y.get() - B.y.get(), E.z.get() - B.z.get()];
        let D: Arr<f64> = arr![E.x.get() - A.x.get(), E.y.get() - A.y.get(), E.z.get() - A.z.get()];
        let l1: f64 = Motion::size(&u);
        let l2: f64 = Motion::size(&v);
        let all: f64 = l1 + l2;
        let D0: f64 = rt::names::max(1e-6, Motion::size(&D));
        for i in 0..3 { D.div(i, D0); }
        let k0: f64 = Motion::dot(&u, &D);
        let P: Arr<f64> = Arr::<f64>::new(3);
        let mut h0: f64 = 0.;
        for i in 0..3 {
            P.set(i, u[i] - D[i] * k0);
            h0 += P[i] * P[i];
        }
        h0 = h0.sqrt();
        if h0 < 0.05 * all {
            let q: f64 = Motion::dot(way, &D);
            for i in 0..3 { P.set(i, way[i] - D[i] * q); }
            let n: f64 = rt::names::max(1e-6, Motion::size(&P));
            for i in 0..3 { P.div(i, n); }
        } else {
            for i in 0..3 { P.div(i, h0); }
        }
        let mut d: Arr<f64> = arr![t[0] - j[0], t[1] - j[1], t[2] - j[2]];
        let far: f64 = Motion::size(&d);
        let mut n: f64 = far;
        let min: f64 = (l1 - l2).abs() + 0.06 * all;
        let max: f64 = all * 0.995;
        if n < 1e-6 {
            d = D.copy();
            n = 1.;
        }
        for i in 0..3 { d.div(i, n); }
        let was: f64 = rt::names::min(max, D0);
        let e0: f64 = rt::names::max(0.88 * all, rt::names::min(was, 0.97 * all));
        let e1: f64 = max - e0;
        let f0: f64 = rt::names::min(rt::names::max(all * 0.56, min + 0.12 * all), was);
        let f1: f64 = rt::names::max(0.02 * all, f0 - rt::names::max(all * 0.36, min));
        n = if far > e0 { e0 + e1 * (1. - (-(far - e0) / e1).exp()) } else if far < f0 { f0 - f1 * (1. - (-(f0 - far) / f1).exp()) } else { far };
        n = rt::names::max(min, rt::names::min(max, n));
        let p: Arr<f64> = Motion::carry(&D, &P, &d);
        let k: f64 = (l1 * l1 + n * n - l2 * l2) / (2. * n);
        let h: f64 = rt::names::max(0., l1 * l1 - k * k).sqrt();
        let m: Arr<f64> = Arr::<f64>::new(3);
        let s: Arr<f64> = Arr::<f64>::new(3);
        let f: Arr<f64> = Arr::<f64>::new(3);
        let g: Arr<f64> = Arr::<f64>::new(3);
        let F: Arr<f64> = Arr::<f64>::new(3);
        let G: Arr<f64> = Arr::<f64>::new(3);
        let end: Arr<f64> = Arr::<f64>::new(3);
        let K: f64 = if l1 * l1 - h0 * h0 <= 0. { 0. } else { k0 };
        let W: f64 = D0 - k0;
        for i in 0..3 {
            m.set(i, d[i] * k + p[i] * h);
            s.set(i, d[i] * n - m[i]);
            f.set(i, p[i] * k - d[i] * h);
            g.set(i, p[i] * (n - k) + d[i] * h);
            F.set(i, P[i] * K - D[i] * h0);
            G.set(i, P[i] * W + D[i] * h0);
            end.set(i, j[i] + d[i] * n);
        }
        arr![Q::mul(&Motion::axes(&m, &f), &Q::inv(&Motion::axes(&u, &F))), Q::mul(&Motion::axes(&s, &g), &Q::inv(&Motion::axes(&v, &G))),
            arr![rt::names::max(0., far - max)], end.clone()]
    }
    pub fn axes(f: &Arr<f64>, u: &Arr<f64>) -> Arr<f64> { Q::frame(&Motion::unit(f[0], f[1], f[2]), &Motion::unit(u[0], u[1], u[2])) }
    pub fn size(v: &Arr<f64>) -> f64 { Motion::dot(v, v).sqrt() }
    pub fn dot(a: &Arr<f64>, b: &Arr<f64>) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
    /// Knees bend to the front of the bone (+z), elbows to the back (-z).
    pub fn bend_sign(A: &Ref<rig::Bone>, B: &Ref<rig::Bone>, E: &Ref<rig::Bone>, pole: &Arr<f64>) -> f64 {
        (if A.name.starts_with(&s!("arm")) || A.name.starts_with(&s!("hind")) { -1 } else { 1 }) as f64
    }
    pub fn aim(rx: f64, ry: f64, rz: f64, mut x: f64, mut y: f64, mut z: f64, mut fx: f64, mut fy: f64, mut fz: f64, sign: f64) -> Arr<f64> {
        let q: Arr<f64> = Q::between(rx, ry, rz, x, y, z);
        let l: f64 = (x * x + y * y + z * z).sqrt();
        x /= l;
        y /= l;
        z /= l;
        let f: Arr<f64> = Q::rot(&q, 0., 0., sign);
        let mut d: f64 = f[0] * x + f[1] * y + f[2] * z;
        f.sub(0, d * x);
        f.sub(1, d * y);
        f.sub(2, d * z);
        d = fx * x + fy * y + fz * z;
        fx -= d * x;
        fy -= d * y;
        fz -= d * z;
        if fx * fx + fy * fy + fz * fz < 1e-6 { return q; }
        let cx: f64 = f[1] * fz - f[2] * fy;
        let cy: f64 = f[2] * fx - f[0] * fz;
        let cz: f64 = f[0] * fy - f[1] * fx;
        Q::mul(&Q::axis(x, y, z, (cx * x + cy * y + cz * z).atan2(f[0] * fx + f[1] * fy + f[2] * fz)), &q)
    }
}

/// Key poses over time, joined by smooth curves.
#[derive(Default)]
#[repr(C)]
pub struct Clip {
    pub length: Fin<f64>,
    pub t: Fin<Arr<f64>>,
    pub k: Fin<Arr<Arr<f64>>>,
    pub m: Fin<Arr<Arr<f64>>>,
    /// What the solver keeps of it, see Solver.of.
    pub core: Var<Any>,
    pub core_of: Var<Ref<Solver>>,
}
impl rt::Obj for Clip {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 28, name: "engine.anim.Motion$Clip", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.t, to);
        rt::cycles::see(&self.k, to);
        rt::cycles::see(&self.m, to);
        rt::cycles::see(&self.core, to);
        rt::cycles::see(&self.core_of, to);
    }
}
#[allow(dead_code)]
impl Clip {
    /// Each line is "time: channels". Channels keep their value from the line before; "end" in a line returns to the base pose.
    pub fn new(base: &Arr<f64>, lines: &Arr<Str>) -> Ref<Clip> {
        let it = Ref::<Clip>::alloc(); it.construct(base, lines); it
    }
    pub fn construct(&self, base: &Arr<f64>, lines: &Arr<Str>) {
        Fin::init(&self.t, Arr::<f64>::new(lines.len()));
        Fin::init(&self.k, Arr::<Arr<f64>>::new(lines.len()));
        let mut p: Arr<f64> = base.clone();
        for i in 0..lines.len() {
            let c: i32 = lines[i].index_of(':' as u16 as i32);
            self.t.set(i, parse_double(&lines[i].substring_to(0, c).trim()));
            let mut s: Str = lines[i].substring(c + 1).trim();
            if s.starts_with(&s!("end")) {
                p = base.clone();
                s = s.substring(3);
            }
            self.k.set(i, { p = Motion::parse(&p, &s); p.clone() });
        }
        Fin::init(&self.length, self.t[self.t.len() - 1]);
        Fin::init(&self.m, self.tangents());
    }
    pub fn new_2(t: &Arr<f64>, k: &Arr<Arr<f64>>) -> Ref<Clip> {
        let it = Ref::<Clip>::alloc(); it.construct_2(t, k); it
    }
    pub fn construct_2(&self, t: &Arr<f64>, k: &Arr<Arr<f64>>) {
        Fin::init(&self.t, t.clone());
        Fin::init(&self.k, k.clone());
        Fin::init(&self.length, t[t.len() - 1]);
        Fin::init(&self.m, self.tangents());
    }
    pub fn handed(&self, s: &Ref<Solver>) -> Any { s.clip(&self.t, &Solver::flat(&self.k, Motion::N, &Arr::NULL, &Arr::<f64>::new(0))) }
    pub fn tangents(&self) -> Arr<Arr<f64>> {
        let n: i32 = self.t.len();
        let m: Arr<Arr<f64>> = grid![f64; n, Motion::N];
        for i in 0..n {
            for c in 0..Motion::N {
                if i == 0 || i == n - 1 { continue; }
                let a: f64 = (self.k[i][c] - self.k[i - 1][c]) / rt::names::max(1e-4, self.t[i] - self.t[i - 1]);
                let b: f64 = (self.k[i + 1][c] - self.k[i][c]) / rt::names::max(1e-4, self.t[i + 1] - self.t[i]);
                m[i].set(c, if a * b <= 0. { 0. } else { 2. * a * b / (a + b) });
            }
        }
        m
    }
    pub fn at(&self, x: f64, o: &Arr<f64>) {
        let s: Ref<Solver> = Solver::st().core.get();
        if !s.is_null() && s.at_3(&s.of(&me(self)), x, o) { return; }
        let n: i32 = self.t.len();
        if x <= self.t[0] {
            self.k[0].clone().copy_to(0, o, 0, Motion::N);
            return;
        }
        if x >= self.length.get() {
            self.k[n - 1].clone().copy_to(0, o, 0, Motion::N);
            return;
        }
        let mut i: i32 = if n < 9 { 0 } else { rt::names::min(n - 2, (x / self.length.get() * (n - 1) as f64) as i32) };
        while i > 0 && x < self.t[i] { i -= 1; }
        while x > self.t[i + 1] { i += 1; }
        let d: f64 = self.t[i + 1] - self.t[i];
        let u: f64 = (x - self.t[i]) / d;
        let u2: f64 = u * u;
        let u3: f64 = u2 * u;
        let a: f64 = 2. * u3 - 3. * u2 + 1.;
        let b: f64 = u3 - 2. * u2 + u;
        let c: f64 = -2. * u3 + 3. * u2;
        let e: f64 = u3 - u2;
        for q in 0..Motion::N {
            o.set(q, a * self.k[i][q] + b * d * self.m[i][q] + c * self.k[i + 1][q] + e * d * self.m[i + 1][q]);
        }
    }
    pub fn mirrored(&self) -> Ref<Clip> {
        let q: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(self.k.len());
        for i in 0..q.len() { q.set(i, Motion::mirror(&self.k[i])); }
        Clip::new_2(&self.t, &q)
    }
}

/// Keeps momentum when the movement being played changes: the difference fades out like a damped spring instead of jumping.
#[derive(Default)]
#[repr(C)]
pub struct Flow {
    pub out: Fin<Arr<f64>>,
    pub off: Fin<Arr<f64>>,
    pub vel: Fin<Arr<f64>>,
    pub prev: Fin<Arr<f64>>,
    pub cut: Var<bool>,
    pub half: Var<f64>,
}
impl rt::Obj for Flow {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 29, name: "engine.anim.Motion$Flow", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.out, to);
        rt::cycles::see(&self.off, to);
        rt::cycles::see(&self.vel, to);
        rt::cycles::see(&self.prev, to);
    }
}
#[allow(dead_code)]
impl Flow {
    pub fn new() -> Ref<Flow> {
        let it = Ref::<Flow>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.out, Motion::rest());
        Fin::init(&self.off, Arr::<f64>::new(Motion::N));
        Fin::init(&self.vel, Arr::<f64>::new(Motion::N));
        Fin::init(&self.prev, Motion::rest());
        self.half.set(0.075);
    }
    pub fn change(&self) { self.cut.set(true); }
    /// For the solver: how it moves, and back again.
    pub fn numbers(&self) -> Arr<f64> {
        let o: Arr<f64> = Arr::<f64>::new(3 * Motion::N + 2);
        self.off.copy_to(0, &o, 0, Motion::N);
        self.vel.copy_to(0, &o, Motion::N, Motion::N);
        self.prev.copy_to(0, &o, 2 * Motion::N, Motion::N);
        o.set(3 * Motion::N, (if self.cut.get() { 1 } else { 0 }) as f64);
        o.set(3 * Motion::N + 1, self.half.get());
        o
    }
    pub fn set_numbers(&self, o: &Arr<f64>) {
        o.copy_to(0, &self.off, 0, Motion::N);
        o.copy_to(Motion::N, &self.vel, 0, Motion::N);
        o.copy_to(2 * Motion::N, &self.prev, 0, Motion::N);
        self.cut.set(o[3 * Motion::N] != 0.);
    }
    pub fn step(&self, target: &Arr<f64>, dt: f64) -> Arr<f64> {
        if dt > 0. {
            if self.cut.get() {
                for i in 0..Motion::N {
                    let v: f64 = (self.out[i] - self.prev[i]) / dt;
                    self.off.set(i, self.out[i] - target[i]);
                    if i == Motion::HYAW || i == Motion::NYAW || i == Motion::HPIT { self.off.sub(i, rint(self.off[i] / 6.283185307) * 6.283185307); }
                    self.vel.set(i, rt::names::max(-14., rt::names::min(14., v)));
                }
                self.cut.set(false);
            }
            let y: f64 = 1.3862944 / self.half.get();
            let e: f64 = (-y * dt).exp();
            for i in 0..Motion::N {
                let j: f64 = self.vel[i] + self.off[i] * y;
                self.off.set(i, e * (self.off[i] + j * dt));
                self.vel.set(i, e * (self.vel[i] - j * y * dt));
            }
        }
        self.out.copy_to(0, &self.prev, 0, Motion::N);
        for i in 0..Motion::N { self.out.set(i, target[i] + self.off[i]); }
        self.out.clone()
    }
    pub fn reset(&self, c: &Arr<f64>) {
        c.copy_to(0, &self.out, 0, Motion::N);
        c.copy_to(0, &self.prev, 0, Motion::N);
        self.off.fill(0.);
        self.vel.fill(0.);
        self.cut.set(false);
    }
}

// ------------------------------------------------------------ walking, running and the rest of getting around
/// Everything the travel animation needs to know. Speeds are in the body's own frame, divided by its size.
#[derive(Default)]
#[repr(C)]
pub struct Travel {
    /// Balanced ground gait for a controlled character, and weight of the ready stance.
    pub steady: Var<bool>,
    pub ready: Var<f64>,
    pub left: Var<f64>,
    pub forward: Var<f64>,
    pub turn: Var<f64>,
    pub vy: Var<f64>,
    pub phase: Var<f64>,
    pub time: Var<f64>,
    pub seed: Var<f64>,
    pub crouch: Var<f64>,
    pub landing: Var<f64>,
    /// Something is in the right hand.
    pub full: Var<bool>,
    /// How far somebody sits (0 to 1), how high the seat is for this body, and whether they doze.
    pub seat: Var<f64>,
    pub seat_y: Var<f64>,
    pub doze: Var<bool>,
    pub ground: Var<bool>,
    pub swim: Var<bool>,
    pub climb: Var<bool>,
    pub glide: Var<bool>,
    pub air: Var<f64>,
}
impl rt::Obj for Travel {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 30, name: "engine.anim.Motion$Travel", above: &[] };
}
#[allow(dead_code)]
impl Travel {
    pub fn new() -> Ref<Travel> {
        let it = Ref::<Travel>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { self.ground.set(true); }
    /// Advances the step cycle; returns 1 or 2 when the left or right foot lands.
    pub fn step(&self, dt: f64) -> i32 {
        self.time.add(dt);
        let mut v: f64 = hypot(self.left.get(), self.forward.get());
        if self.climb.get() { v = rt::names::max(self.vy.get().abs() * 1.4, self.left.get().abs()); }
        if self.swim.get() { v = rt::names::max(v * 0.55, 0.5); }
        let p: f64 = self.phase.get();
        let length: f64 = if self.steady.get() && !self.climb.get() && !self.swim.get()
            && !self.glide.get() { GroundStride::length(v) } else { Motion::cycle(v) };
        self.phase.set((self.phase.get() + v / length * dt) % 1.);
        self.landing.set(rt::names::max(0., self.landing.get() - dt * 3.5));
        self.air.set(if self.ground.get() || self.swim.get() || self.climb.get() { 0. } else { self.air.get() + dt });
        if !self.ground.get() || v < 0.3 { return 0; }
        if p > self.phase.get() { 1 } else if p < 0.5 && self.phase.get() >= 0.5 { 2 } else { 0 }
    }
}

// ------------------------------------------------------------ channels to bones
/// Bone numbers of the standard two-legged skeleton (see Biped.rig).
#[derive(Default)]
#[repr(C)]
pub struct Ids {
    pub hips: Fin<i32>,
    pub spine: Fin<i32>,
    pub chest: Fin<i32>,
    pub head: Fin<i32>,
    pub arm_l: Fin<i32>,
    pub fore_l: Fin<i32>,
    pub hand_l: Fin<i32>,
    pub arm_r: Fin<i32>,
    pub fore_r: Fin<i32>,
    pub hand_r: Fin<i32>,
    pub leg_l: Fin<i32>,
    pub shin_l: Fin<i32>,
    pub foot_l: Fin<i32>,
    pub leg_r: Fin<i32>,
    pub shin_r: Fin<i32>,
    pub foot_r: Fin<i32>,
    pub arm: Fin<f64>,
    pub shoulder: Fin<f64>,
    pub leg: Fin<f64>,
    /// How much broader the shoulders are than those of a person with such arms.
    pub wide: Fin<f64>,
}
impl rt::Obj for Ids {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 31, name: "engine.anim.Motion$Ids", above: &[] };
}
#[allow(dead_code)]
impl Ids {
    pub fn new(r: &Ref<Rig>) -> Ref<Ids> {
        let it = Ref::<Ids>::alloc(); it.construct(r); it
    }
    pub fn construct(&self, r: &Ref<Rig>) {
        Fin::init(&self.hips, r.id(&s!("hips")));
        Fin::init(&self.spine, r.id(&s!("spine")));
        Fin::init(&self.chest, r.id(&s!("chest")));
        Fin::init(&self.head, r.id(&s!("head")));
        Fin::init(&self.arm_l, r.id(&s!("armL")));
        Fin::init(&self.fore_l, r.id(&s!("foreL")));
        Fin::init(&self.hand_l, r.id(&s!("handL")));
        Fin::init(&self.arm_r, r.id(&s!("armR")));
        Fin::init(&self.fore_r, r.id(&s!("foreR")));
        Fin::init(&self.hand_r, r.id(&s!("handR")));
        Fin::init(&self.leg_l, r.id(&s!("legL")));
        Fin::init(&self.shin_l, r.id(&s!("shinL")));
        Fin::init(&self.foot_l, r.id(&s!("footL")));
        Fin::init(&self.leg_r, r.id(&s!("legR")));
        Fin::init(&self.shin_r, r.id(&s!("shinR")));
        Fin::init(&self.foot_r, r.id(&s!("footR")));
        Fin::init(&self.arm, (Motion::len(r, self.arm_l.get(), self.fore_l.get()) + Motion::len(r, self.fore_l.get(), self.hand_l.get())) / 0.525);
        Fin::init(&self.shoulder, r.bones.at(self.arm_l.get()).y.get());
        Fin::init(&self.leg, r.bones.at(self.leg_l.get()).y.get() / 0.90);
        Fin::init(&self.wide, rt::names::max(0., r.bones.at(self.arm_l.get()).x.get().abs() - 0.165 * self.arm.get() - 0.04));
    }
}

