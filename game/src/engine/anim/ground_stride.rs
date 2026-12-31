#[allow(unused_imports)]
use crate::prelude::*;

/// A quiet idle and a balanced ground stride for a directly controlled biped.
/// The walk and run are the Meshy clips converted by tools/moves.py.
pub struct GroundStride;
/// What all of `GroundStride` share.
#[derive(Default)]
pub struct GroundStrideStatics { pub SAMPLES: Fin<Local<Ref<Samples>>>, }
static GROUND_STRIDE_STATICS: rt::shared::Statics<GroundStrideStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl GroundStride {
    #[inline]
    pub fn st() -> &'static GroundStrideStatics { GROUND_STRIDE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static GroundStrideStatics) { Fin::init(&st.SAMPLES, Local::with(fun!(move || Samples::new()))); }
    /// Metres per pair of steps. Grow the stride before increasing cadence.
    pub fn length(speed: f64) -> f64 {
        1.04 + 0.52 * Motion::ss(0.3, 1.9, speed) + 1.45 * Motion::ss(1.6, 4.9, speed) + 0.74 * Motion::ss(4.4, 7.1, speed) + max(0., speed - 7.1) * 0.45
    }
    pub fn pose(s: &Ref<motion::Travel>, c: &Arr<f64>) {
        let samples: Ref<Samples> = GroundStride::st().SAMPLES.get();
        let v: f64 = hypot(s.forward.get(), s.left.get());
        let move_: f64 = Motion::ss(0.08, 1.55, v);
        let free: f64 = 1. - s.ready.get();
        let idle: f64 = (1. - move_) * free;
        let time: f64 = s.time.get() + s.seed.get();
        let breath: f64 = (time * 1.52).sin();
        if idle > 0. {
            let a: Arr<f64> = samples.left.clone();
            let clip: Ref<motion::Clip> = Moves::of(&s!("stand1"));
            clip.at(time * 0.76 % clip.length.get(), &a);
            // Keep the subtle shift of weight. Feet stay put and gaze belongs to the player.
            c.add(Motion::HX, a[Motion::HX] * 0.34 * idle);
            c.add(Motion::HY, (-0.012 + 0.0025 * breath) * idle);
            c.add(Motion::HYAW, a[Motion::HYAW] * 0.44 * idle);
            c.add(Motion::HROL, a[Motion::HROL] * 0.38 * idle);
            c.add(Motion::CYAW, a[Motion::CYAW] * 0.36 * idle);
            c.add(Motion::CPIT, (0.012 + 0.009 * breath) * idle);
            c.sub(Motion::CROL, a[Motion::HROL] * 0.32 * idle);
            c.add(Motion::FLW, 0.11 * idle);
            c.sub(Motion::FRW, 0.11 * idle);
            c.add(Motion::FLZ, 0.035 * idle);
            c.sub(Motion::FRZ, 0.035 * idle);
            {
                let mut arm: i32 = Motion::RX;
                while arm <= Motion::LX {
                    let sign: f64 = (if arm == Motion::LX { 1 } else { -1 }) as f64;
                    c.add(arm, (0.245 * sign + 0.22 * (a[arm] - sign * 0.31) - c[arm]) * idle);
                    c.add(arm + 1, (0.881 + 0.004 * breath + 0.18 * (a[arm + 1] - 0.86) - c[arm + 1]) * idle);
                    c.add(arm + 2, (0.062 + 0.24 * (a[arm + 2] - 0.14) - c[arm + 2]) * idle);
                    c.sub(if arm == Motion::LX { Motion::EL } else { Motion::ER }, 0.29 * idle);
                    arm += Motion::LX - Motion::RX;
                }
            }
        }
        c.sub(Motion::HY, s.crouch.get() * 0.30 + s.landing.get() * 0.20);
        c.add(Motion::HPIT, s.crouch.get() * 0.20);
        c.add(Motion::CPIT, s.crouch.get() * 0.45 + s.landing.get() * 0.30);
        if move_ == 0. {
            Motion::sink(s, c);
            return;
        }
        let run: f64 = Motion::ss(1.7, 4.9, v);
        let sprint: f64 = Motion::ss(4., 7., v);
        let dx: f64 = s.left.get() / v;
        let dz: f64 = s.forward.get() / v;
        let a: Arr<f64> = samples.left.clone();
        let b: Arr<f64> = samples.right.clone();
        samples.sample(s.phase.get(), run, &a);
        samples.sample(s.phase.get() + 0.5, run, &b);
        // Pair opposite half-strides so the character doesn't list to one side.
        let bob: f64 = (a[Motion::HY] + b[Motion::HY]) * 0.5;
        c.add(Motion::HY, (bob * (0.78 + 0.14 * sprint) - 0.018) * move_);
        c.add(Motion::HX, (a[Motion::HX] - b[Motion::HX]) * 0.30 * move_);
        c.add(Motion::HYAW, ((a[Motion::HYAW] - b[Motion::HYAW]) * 0.39 * dz + dx * 0.15) * move_);
        c.add(Motion::CYAW, ((a[Motion::CYAW] - b[Motion::CYAW]) * 0.40 * dz - dx * 0.13) * move_);
        c.add(Motion::HROL, ((a[Motion::HROL] - b[Motion::HROL]) * 0.24 - s.turn.get() * 0.043 * run) * move_);
        c.add(Motion::CROL, ((a[Motion::CROL] - b[Motion::CROL]) * 0.22 - s.turn.get() * 0.053 * run) * move_);
        let lean: f64 = (0.055 + 0.105 * run + 0.105 * sprint) * max(-0.28, dz) * move_;
        c.add(Motion::HPIT, lean * 0.39);
        c.add(Motion::CPIT, lean * 0.61 + ((a[Motion::CPIT] + b[Motion::CPIT]) * 0.5 - 0.39 - 0.18 * run) * 0.29 * move_);
        c.add(Motion::NYAW, s.turn.get() * 0.055 * move_);
        c.sub(Motion::NPIT, lean * 0.15);
        let stride: f64 = GroundStride::length(v);
        let turn: f64 = dx.atan2(max(0.35, dz.abs())) * 0.32;
        for i in 0_i32..2 {
            let q: Arr<f64> = if i == 0 { a.clone() } else { b.clone() };
            let r: Arr<f64> = if i == 0 { b.clone() } else { a.clone() };
            let foot: i32 = if i == 0 { Motion::FLX } else { Motion::FRX };
            let pitch: i32 = if i == 0 { Motion::FLP } else { Motion::FRP };
            let side: f64 = (if i == 0 { 1 } else { -1 }) as f64;
            let along: f64 = ((q[Motion::FLZ] + r[Motion::FRZ]) * 0.5 - 0.055 * (1. - run) - 0.038 * run) * stride;
            // Limit reach in a strafe so the shins don't cross.
            let mut lateral: f64 = dx * along;
            if side * lateral < 0. { lateral = side * max(-0.062, side * lateral); }
            c.add(foot, (lateral - side * 0.019 * run * dz * dz - c[foot] * 0.7) * move_);
            c.add(foot + 1, (max(0., (q[Motion::FLY] + r[Motion::FRY]) * 0.5) * (0.84 + 0.13 * sprint) - c[foot + 1]) * move_);
            c.add(foot + 2, (along * dz + side * 0.09 * dx.abs() - c[foot + 2] * 0.72) * move_);
            c.add(foot + 3, (turn * max(-1., min(1., dz * 4.)) - c[foot + 3] * 0.7) * move_);
            c.add(pitch, ((q[Motion::FLP] + r[Motion::FRP]) * 0.5 * (0.86 + 0.1 * sprint) * max(-0.4, dz) - c[pitch]) * move_);
            // The source run reaches forward from a deeply bent torso. Recenter
            // the wrist arc around the upright shoulders and drive the elbows back.
            let arm: i32 = if i == 0 { Motion::LX } else { Motion::RX };
            let elbow: i32 = if i == 0 { Motion::EL } else { Motion::ER };
            let swing: f64 = (q[Motion::LZ] + r[Motion::RZ]) * 0.5 - (0.091 + 0.344 * run);
            let weight: f64 = free * move_;
            let lift: f64 = (q[Motion::LY] + r[Motion::RY]) * 0.5 - (0.865 + 0.125 * run);
            c.add(arm, (side * (0.25 - swing * 0.17) - c[arm]) * weight);
            c.add(arm + 1, (0.865 + run * 0.142 + sprint * 0.035 + lift * (1. + 0.2 * run) - c[arm + 1]) * weight);
            c.add(arm + 2, (0.065 + run * 0.112 + swing * (1.06 + 0.21 * sprint) * dz - c[arm + 2]) * weight);
            c.add(elbow, (-0.24 + 0.13 * run - c[elbow]) * weight);
            c.add(arm + 1, bob * 0.24 * s.ready.get() * move_);
            c.add(arm + 2, swing * dz * 0.12 * s.ready.get() * move_);
        }
        c.add(Motion::BY, (-0.25 + 0.28 * run + 0.16 * (2. * PI * s.phase.get()).cos() - c[Motion::BY]) * free * move_);
        c.add(Motion::BX, (-0.15 - c[Motion::BX]) * free * move_);
        {
            let mut h: i32 = Motion::HR;
            while h <= Motion::HL {
                for i in 0..Fingers::N { c.add(h + i, (Fingers::st().LOOSE[i] - c[h + i]) * run * free * move_); }
                h += Motion::HL - Motion::HR;
            }
        }
        Motion::sink(s, c);
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Samples {
    pub left: Fin<Arr<f64>>,
    pub right: Fin<Arr<f64>>,
    pub temp: Fin<Arr<f64>>,
}
impl rt::Obj for Samples {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 12, name: "engine.anim.GroundStride$Samples", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.left, to);
        rt::cycles::see(&self.right, to);
        rt::cycles::see(&self.temp, to);
    }
}
#[allow(dead_code)]
impl Samples {
    pub fn new() -> Ref<Samples> {
        let it = Ref::<Samples>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.left, Arr::<f64>::new(Motion::N));
        Fin::init(&self.right, Arr::<f64>::new(Motion::N));
        Fin::init(&self.temp, Arr::<f64>::new(Motion::N));
    }
    // The converter pads each 48-frame loop by two frames. Align the planted foot
    // with the footstep event, not the earlier instant of maximum reach.
    pub fn sample(&self, phase: f64, run: f64, out: &Arr<f64>) {
        if run < 1. { Moves::of(&s!("walk")).at((phase + 2_f64 / 48.) % 1. + 2_f64 / 48., out); }
        if run > 0. {
            Moves::of(&s!("run")).at((phase + 5_f64 / 48.) % 1. + 2_f64 / 48., &(if run == 1. { out.clone() } else { self.temp.clone() }));
            if run < 1. { Motion::mix(out, &self.temp, run, &Arr::NULL); }
        }
    }
}

