#[allow(unused_imports)]
use crate::prelude::*;

/// Small building blocks for making sounds in code: filtered noise, tones, plucked strings, envelopes and echo.
#[derive(Default)]
#[repr(C)]
pub struct Synth { pub r: Fin<Random>, }
impl rt::Obj for Synth {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 69, name: "engine.audio.Synth", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.r, to); }
}
#[allow(dead_code)]
impl Synth {
    pub fn new(seed: i64) -> Ref<Synth> {
        let it = Ref::<Synth>::alloc(); it.construct(seed); it
    }
    pub fn construct(&self, seed: i64) { Fin::init(&self.r, Random::new(seed)); }
    /// Samples a wave for some seconds, fades the last bit and brings the loudest point to peak.
    pub fn render(seconds: f64, peak: f64, w: &Fun<dyn Fn(f64) -> f64>) -> Arr<f32> {
        let n: i32 = (seconds * Audio::RATE as f64) as i32;
        let o: Arr<f32> = Arr::<f32>::new(n);
        let mut m: f64 = 1e-6;
        for i in 0_i32..n {
            let v: f64 = (w)(i as f64 / Audio::RATE as f64);
            o.set(i, v as f32);
            m = max(m, v.abs());
        }
        let fade: i32 = min(n / 4, 600);
        for i in 0..n {
            let mut k: f64 = peak / m;
            if i >= n - fade { k *= (n - i) as f64 / fade as f64; }
            if i < 40 { k *= i as f64 / 40.; }
            o.mul(i, k as f32);
        }
        o
    }
    /// Noise through a resonant filter whose centre can move over time.
    pub fn noise(&self, hz: &Fun<dyn Fn(f64) -> f64>, q: f64, mode: i32) -> Fun<dyn Fn(f64) -> f64> {
        let s: Arr<f64> = Arr::<f64>::new(2);
        let n: Random = Random::new(self.r.next_long());
        {
            let hz = hz.clone();
            let n = n.clone();
            let s = s.clone();
            fun!(move |t: f64| {
                let f: f64 = 2. * (PI * min(0.24, (hz)(t) / Audio::RATE as f64)).sin();
                let in_: f64 = n.next_double() * 2. - 1.;
                s.add(0, f * s[1]);
                let hi: f64 = in_ - s[0] - q * s[1];
                s.add(1, f * hi);
                return if mode == 0 { s[0] } else if mode == 1 { s[1] } else { hi };
            })
        }
    }
    pub fn noise_3(&self, hz: f64, q: f64, mode: i32) -> Fun<dyn Fn(f64) -> f64> { self.noise(&fun!(move |t: f64| hz), q, mode) }
    /// A tone that keeps its phase while its pitch moves. shape: 0 sine, 1 triangle, 2 saw, 3 soft square.
    pub fn tone(hz: &Fun<dyn Fn(f64) -> f64>, shape: i32) -> Fun<dyn Fn(f64) -> f64> {
        let p: Arr<f64> = arr![0.];
        {
            let p = p.clone();
            let hz = hz.clone();
            fun!(move |t: f64| {
                {
                    let was = p[0]; p.set(0, was + (hz)(t) / Audio::RATE as f64);
                };
                let x: f64 = p[0] - p[0].floor();
                return match shape {
                    0 => { (x * 2. * PI).sin() }
                    1 => { 1. - 4. * (x - 0.5).abs() }
                    2 => { 2. * x - 1. }
                    _ => { (4. * (x * 2. * PI).sin()).tanh() }
                };
            })
        }
    }
    pub fn tone_2(hz: f64, shape: i32) -> Fun<dyn Fn(f64) -> f64> { Synth::tone(&fun!(move |t: f64| hz), shape) }
    /// Runs a wave through a resonant band filter, for throat and body sounds.
    pub fn band(in_: &Fun<dyn Fn(f64) -> f64>, hz: f64, q: f64) -> Fun<dyn Fn(f64) -> f64> {
        let s: Arr<f64> = Arr::<f64>::new(2);
        let f: f64 = 2. * (PI * min(0.24, hz / Audio::RATE as f64)).sin();
        {
            let s = s.clone();
            let in_ = in_.clone();
            fun!(move |t: f64| {
                s.add(0, f * s[1]);
                let hi: f64 = (in_)(t) - s[0] - q * s[1];
                s.add(1, f * hi);
                return s[1];
            })
        }
    }
    pub fn low(in_: &Fun<dyn Fn(f64) -> f64>, hz: f64) -> Fun<dyn Fn(f64) -> f64> {
        let s: Arr<f64> = arr![0.];
        let k: f64 = 1. - (-2. * PI * hz / Audio::RATE as f64).exp();
        {
            let s = s.clone();
            let in_ = in_.clone();
            fun!(move |t: f64| {
                let was = s[0]; s.put(0, was + ((in_)(t) - s[0]) * k)
            })
        }
    }
    pub fn fall(t: f64, speed: f64) -> f64 { if t < 0. { 0. } else { (-t * speed).exp() } }
    pub fn hump(t: f64, up: f64, len: f64) -> f64 { if t < 0. || t > len { 0. } else if t < up { t / up } else { 1. - (t - up) / (len - up) } }
    /// Adds a plucked string note to a stereo track.
    pub fn pluck(&self, lr: &Arr<f32>, at: f64, hz: f64, gain: f64, pan: f64, bright: f64, hold: f64) {
        let n: i32 = (Audio::RATE as f64 / hz) as i32;
        let start: i32 = (at * Audio::RATE as f64) as i32;
        let len: i32 = (hold * Audio::RATE as f64) as i32;
        let d: Arr<f64> = Arr::<f64>::new(n);
        let mut lp: f64 = 0.;
        for i in 0..n {
            lp += (self.r.next_double() * 2. - 1. - lp) * bright;
            d.set(i, lp);
        }
        let a: f64 = min(1., 1. - pan) * gain;
        let b: f64 = min(1., 1. + pan) * gain;
        let mut prev: f64 = 0.;
        let total: i32 = lr.len() / 2;
        let keep: f64 = (0.001_f64).powf(1. / (hz * hold));
        for i in 0..len {
            let k: i32 = i % n;
            let v: f64 = d[k];
            d.set(k, (v * 0.5 + prev * 0.5) * keep);
            prev = v;
            let e: f64 = min(1., i as f64 / 60.);
            let o: i32 = (start + i) % total;
            lr.add(o * 2, (v * a * e) as f32);
            lr.add(o * 2 + 1, (v * b * e) as f32);
        }
    }
    /// Adds a soft sustained chord tone.
    pub fn pad(&self, lr: &Arr<f32>, at: f64, len: f64, hz: f64, gain: f64, pan: f64) {
        let start: i32 = (at * Audio::RATE as f64) as i32;
        let n: i32 = (len * Audio::RATE as f64) as i32;
        let total: i32 = lr.len() / 2;
        let p1: f64 = self.r.next_double();
        let p2: f64 = self.r.next_double();
        let a: f64 = min(1., 1. - pan) * gain;
        let b: f64 = min(1., 1. + pan) * gain;
        for i in 0..n {
            let t: f64 = i as f64 / Audio::RATE as f64;
            let mut e: f64 = (PI * i as f64 / n as f64).sin();
            e *= e;
            let v: f64 = (((hz * t + p1) * 2. * PI).sin() + 0.5 * ((hz * 1.003 * t + p2) * 2. * PI).sin() + 0.22 * ((hz * 2.001 * t + p1) * 2. * PI).sin()) * e;
            let o: i32 = (start + i) % total;
            lr.add(o * 2, (v * a) as f32);
            lr.add(o * 2 + 1, (v * b) as f32);
        }
    }
    /// Adds any mono wave to a stereo track.
    pub fn mix(lr: &Arr<f32>, at: f64, len: f64, gain: f64, pan: f64, w: &Fun<dyn Fn(f64) -> f64>) {
        let start: i32 = (at * Audio::RATE as f64) as i32;
        let n: i32 = (len * Audio::RATE as f64) as i32;
        let total: i32 = lr.len() / 2;
        let a: f64 = min(1., 1. - pan) * gain;
        let b: f64 = min(1., 1. + pan) * gain;
        for i in 0..n {
            let v: f64 = (w)(i as f64 / Audio::RATE as f64);
            let o: i32 = (start + i) % total;
            lr.add(o * 2, (v * a) as f32);
            lr.add(o * 2 + 1, (v * b) as f32);
        }
    }
    /// Wraps a warm hall around a looping stereo track, then brings it to peak.
    pub fn hall(lr: &Arr<f32>, amount: f64, peak: f64) {
        let d: Arr<i32> = arr![1557, 1617, 1491, 1422, 1277, 1356, 1188, 1116];
        let n: i32 = lr.len() / 2;
        for ch in 0..2 {
            let wet: Arr<f64> = Arr::<f64>::new(n);
            for c in 0..8 {
                let L: i32 = (d[c] + ch * 23) * 2;
                let line: Arr<f64> = Arr::<f64>::new(L);
                let mut lp: f64 = 0.;
                for i in 0..n * 2 {
                    let k: i32 = i % L;
                    let q: i32 = i % n;
                    let v: f64 = line[k];
                    lp += (v - lp) * 0.35;
                    line.set(k, lr[q * 2 + ch] as f64 + lp * 0.86);
                    if i >= n { wet.add(q, v); }
                }
            }
            for i in 0..n { lr.add(i * 2 + ch, (wet[i] * amount * 0.125) as f32); }
        }
        let mut m: f32 = 1e-6;
        for v in lr.iter() { m = max(m, v.abs()); }
        for i in 0..lr.len() { lr.mul(i, (peak / m as f64) as f32); }
    }
}

pub type Wave = dyn Fn(f64) -> f64;

