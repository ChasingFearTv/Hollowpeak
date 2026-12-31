#[allow(unused_imports)]
use crate::prelude::*;

/// The bodies of farm animals, riding animals and big predators, all with the four-legged skeleton of the engine (Quad).
/// y points up, z forward; b is the height of the back bone, f half the length, hx and hz the place of the head.
/// Tint slot 1 is the coat, slot 2 the mane, belly or patches: see Wilds.coat.
pub struct Herd;
#[allow(dead_code)]
impl Herd {
    pub const W: i32 = 0xffffff;
    pub const DARK: i32 = 0x1a1216;
    /// Four legs in the colour of the coat; low is the tint slot of the lower half.
    pub fn legs(s: &Ref<Sculpt>, q: &Ref<Quad>, r0: f64, r1: f64, r2: f64, low: i32, foot: i32, paw: bool) {
        let f: f64 = q.len.get() / 2.;
        let m: f64 = q.leg.get() * 0.52;
        let w: f64 = q.width.get();
        s.cone(&s!("foreL"), w * 0.92, q.leg.get() + q.depth.get() * 0.2, f - 0.02, w, m, f - 0.01, r0, r1, Herd::W, 0.03).tint(1).mirror();
        s.cone(&s!("foreloL"), w, m, f - 0.01, w, q.hoof.get(), f - 0.03, r1, r2, Herd::W, 0.02).tint(low).mirror();
        s.ball(&s!("hindL"), w * 0.85, q.leg.get() + q.depth.get() * 0.1, -f + 0.02, r0 * 1.15, q.depth.get() * 1.15, r0 * 1.7, Herd::W, 0.05).tint(1).mirror();
        s.cone(&s!("hindL"), w, q.leg.get() * 0.85, -f + 0.01, w, m, -f - 0.05, r0 * 0.95, r1, Herd::W, 0.03).tint(1).mirror();
        s.cone(&s!("hindloL"), w, m, -f - 0.05, w, q.hoof.get(), -f, r1, r2, Herd::W, 0.02).tint(low).mirror();
        for k in 0..2 {
            let n: Str = if k == 0 { s!("foreftL") } else { s!("hindftL") };
            let z: f64 = if k == 0 { f - 0.03 } else { -f };
            if paw {
                s.ball(&n, w, q.hoof.get() * 0.5, z + 0.018, r2 * 1.35, q.hoof.get() * 0.6, r2 * 1.8, Herd::W, 0.015).tint(low).mirror();
                if foot != 0 {
                    for c in -1..=1 {
                        s.cone(&n, w + c as f64 * r2 * 0.7, q.hoof.get() * 0.45, z + r2 * 1.5, w + c as f64 * r2 * 0.8, 0.008, z + r2 * 2.5, r2 * 0.24, 0.003,
                            foot, 0.002).mat(Sculpt::BONE).mirror();
                    }
                }
            } else {
                s.cone(&n, w, q.hoof.get(), z, w, 0.014, z + 0.018, r2 * 0.98, r2 * 1.25, foot, 0.004).mat(Sculpt::BONE).mirror();
            }
        }
    }
    pub fn done(r: &Ref<Rig>, s: &Ref<Sculpt>, q: &Ref<Quad>, height: f64) -> Ref<cast::Model> {
        let m: Ref<cast::Model> = Cast::model(r, s, height);
        m.quad.set(q.clone());
        m
    }
    pub fn eyes(s: &Ref<Sculpt>, cell: f64, x: f64, y: f64, z: f64, r: f64) {
        s.group_2(cell, Sculpt::GLOSS).ball(&s!("head"), x, y, z, r * 0.8, r, r, Herd::DARK, 0.001).mirror();
    }
    pub fn cow() -> Ref<cast::Model> {
        let q: Ref<Quad> = Quad::new();
        q.len.set(0.92);
        q.leg.set(0.60);
        q.depth.set(0.23);
        q.width.set(0.165);
        q.neck_up.set(0.10);
        q.neck_out.set(0.26);
        q.head_len.set(0.30);
        q.head_drop.set(0.12);
        q.tail.set(0.30);
        q.tail_up.set(-1.4);
        q.hoof.set(0.08);
        let r: Ref<Rig> = q.set_rig(&s!("cow"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let b: f64 = q.leg.get() + q.depth.get();
        let f: f64 = q.len.get() / 2.;
        let hx: f64 = b + q.neck_up.get();
        let hz: f64 = f + q.neck_out.get();
        s.group_2(0.0120, Sculpt::FUR).blend(0.05);
        s.ball(&s!("chest"), 0., b, 0.22, 0.235, 0.27, 0.30, Herd::W, 0.06).tint(1).ball(&s!("hips"), 0., b, -0.22, 0.24, 0.27, 0.30, Herd::W,
            0.06).tint(1).ball(&s!("hips"), 0., b - 0.09, 0., 0.225, 0.21, 0.36, Herd::W, 0.08).tint(1);
        s.cone(&s!("neck"), 0., b + 0.04, f - 0.05, 0., hx - 0.02, hz - 0.04, 0.170, 0.120, Herd::W, 0.06).tint(1).cone(&s!("neck"), 0., b - 0.10, f + 0.06,
            0., hx - 0.10, hz - 0.02, 0.075, 0.050, Herd::W, 0.05).tint(1);
        s.ball(&s!("head"), 0., hx, hz + 0.03, 0.105, 0.108, 0.120, Herd::W, 0.04).tint(1).cone(&s!("head"), 0., hx - 0.03, hz + 0.09, 0., hx - 0.10, hz
            + 0.25, 0.085, 0.070, Herd::W, 0.04).tint(1);
        s.cone(&s!("head"), 0.09, hx + 0.04, hz - 0.01, 0.245, hx + 0.015, hz - 0.04, 0.040, 0.014, Herd::W, 0.02).tint(1).mirror();
        // patches lie a little proud of the coat, different on each side
        let spots: Arr<Arr<f64>> = arr![arr![0.17, 0.06, 0.16, 0.085, 0.15, 0.17], arr![-0.17, 0.10, 0.30, 0.09, 0.13, 0.13], arr![-0.18, -0.02, -0.20, 0.085,
            0.17, 0.17], arr![0.17, 0.08, -0.30, 0.09, 0.14, 0.14], arr![0.02, 0.22, -0.05, 0.13, 0.07, 0.14]];
        for p in spots.slice() {
            s.ball(&(if p[2] > 0. { s!("chest") } else { s!("hips") }), p[0], b + p[1], p[2], p[3], p[4], p[5], Herd::W, 0.006).tint(2);
        }
        s.ball(&s!("head"), 0.064, hx + 0.03, hz + 0.055, 0.058, 0.072, 0.082, Herd::W, 0.006).tint(2);
        Herd::legs(&s, &q, 0.082, 0.050, 0.042, 1, 0x3a302c, false);
        s.cone(&s!("tailA"), 0., b + 0.09, -f - 0.10, 0., b - 0.33, -f - 0.26, 0.026, 0.018, Herd::W, 0.02).tint(1).cone(&s!("tailB"), 0., b - 0.33, -f - 0.26,
            0., b - 0.58, -f - 0.36, 0.018, 0.016, Herd::W, 0.01).tint(1).ball(&s!("tailB"), 0., b - 0.62, -f - 0.38, 0.036, 0.085, 0.036, Herd::W,
            0.01).tint(2);
        s.group_2(0.0075, Sculpt::SKIN).ball(&s!("head"), 0., hx - 0.115, hz + 0.295, 0.076, 0.056, 0.046, 0xe8a8a0, 0.01).ball(&s!("head"), 0.032, hx - 0.105,
            hz + 0.338, 0.013, 0.015, 0.012, 0xe8a8a0, 0.).hole().ball(&s!("head"), -0.032, hx - 0.105, hz + 0.338, 0.013, 0.015, 0.012, 0xe8a8a0, 0.).hole();
        s.ball(&s!("hips"), 0., b - 0.285, -0.21, 0.095, 0.062, 0.105, 0xf0b4a8, 0.02);
        for i in 0..2 {
            s.cone(&s!("hips"), 0.045, b - 0.33, -0.16 - i as f64 * 0.09, 0.047, b - 0.385, -0.16 - i as f64 * 0.09, 0.014, 0.010, 0xe89c94, 0.006).mirror();
        }
        s.group_2(0.0065, Sculpt::BONE).cone(&s!("head"), 0.062, hx + 0.085, hz, 0.135, hx + 0.140, hz + 0.005, 0.026, 0.020, 0xe8dcc0,
            0.008).mirror().cone(&s!("head"), 0.135, hx + 0.140, hz + 0.005, 0.140, hx + 0.215, hz + 0.055, 0.020, 0.005, 0xd8c8a4, 0.008).mirror();
        Herd::eyes(&s, 0.0060, 0.098, hx + 0.028, hz + 0.082, 0.019);
        Herd::done(&r, &s, &q, 1.35)
    }
    pub fn pig() -> Ref<cast::Model> {
        let q: Ref<Quad> = Quad::new();
        q.len.set(0.50);
        q.leg.set(0.26);
        q.depth.set(0.15);
        q.width.set(0.105);
        q.neck_up.set(0.02);
        q.neck_out.set(0.15);
        q.head_len.set(0.20);
        q.head_drop.set(0.04);
        q.tail.set(0.10);
        q.tail_up.set(0.3);
        q.hoof.set(0.045);
        let r: Ref<Rig> = q.set_rig(&s!("pig"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let b: f64 = q.leg.get() + q.depth.get();
        let f: f64 = q.len.get() / 2.;
        let hx: f64 = b + q.neck_up.get();
        let hz: f64 = f + q.neck_out.get();
        s.group_2(0.0095, Sculpt::SKIN).blend(0.045);
        s.ball(&s!("chest"), 0., b + 0.01, 0.10, 0.165, 0.172, 0.20, Herd::W, 0.05).tint(1).ball(&s!("hips"), 0., b + 0.015, -0.12, 0.172, 0.178, 0.20,
            Herd::W, 0.05).tint(1).ball(&s!("hips"), 0., b - 0.045, 0., 0.155, 0.140, 0.22, Herd::W, 0.06).tint(1);
        s.ball(&s!("neck"), 0., hx + 0.01, hz - 0.10, 0.137, 0.142, 0.125, Herd::W, 0.05).tint(1).ball(&s!("head"), 0., hx + 0.02, hz + 0.01, 0.116, 0.116,
            0.115, Herd::W, 0.04).tint(1).cone(&s!("head"), 0., hx - 0.010, hz + 0.07, 0., hx - 0.030, hz + 0.160, 0.067, 0.056, Herd::W, 0.03).tint(1);
        s.ball(&s!("hips"), 0.11, b + 0.10, -0.14, 0.085, 0.085, 0.105, Herd::W, 0.005).tint(2).ball(&s!("chest"), -0.12, b + 0.07, 0.08, 0.070, 0.095, 0.080,
            Herd::W, 0.005).tint(2);
        Herd::legs(&s, &q, 0.062, 0.044, 0.036, 1, 0x4a3634, false);
        s.group_2(0.0065, Sculpt::SKIN).cone(&s!("head"), 0.062, hx + 0.100, hz - 0.015, 0.100, hx + 0.165, hz + 0.010, 0.046, 0.034, Herd::W,
            0.02).tint(1).mirror().cone(&s!("head"), 0.100, hx + 0.165, hz + 0.010, 0.112, hx + 0.120, hz + 0.075, 0.034, 0.007, Herd::W,
            0.02).tint(1).mirror();
        s.ball(&s!("head"), 0., hx - 0.032, hz + 0.176, 0.060, 0.052, 0.022, 0xe08c80, 0.008).ball(&s!("head"), 0.021, hx - 0.030, hz + 0.197, 0.010, 0.015,
            0.010, 0xe08c80, 0.).hole().ball(&s!("head"), -0.021, hx - 0.030, hz + 0.197, 0.010, 0.015, 0.010, 0xe08c80, 0.).hole();
        s.ring(&s!("tailA"), 0., b + 0.085, -f - 0.105, 0.030, 0.012, 1., Herd::W, 0.004).tint(1).turn(0.3, 0., PI / 2.).cone(&s!("tailB"), 0., b + 0.115,
            -f - 0.110, 0.018, b + 0.130, -f - 0.145, 0.012, 0.006, Herd::W, 0.006).tint(1);
        Herd::eyes(&s, 0.0050, 0.086, hx + 0.052, hz + 0.078, 0.013);
        Herd::done(&r, &s, &q, 0.65)
    }
    pub fn rabbit() -> Ref<cast::Model> {
        let q: Ref<Quad> = Quad::new();
        q.len.set(0.17);
        q.leg.set(0.12);
        q.depth.set(0.065);
        q.width.set(0.045);
        q.neck_up.set(0.055);
        q.neck_out.set(0.045);
        q.head_len.set(0.08);
        q.head_drop.set(0.015);
        q.tail.set(0.04);
        q.tail_up.set(0.3);
        q.hoof.set(0.02);
        q.stride.set(2.2);
        let r: Ref<Rig> = q.set_rig(&s!("rabbit"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let b: f64 = q.leg.get() + q.depth.get();
        let f: f64 = q.len.get() / 2.;
        let hx: f64 = b + q.neck_up.get();
        let hz: f64 = f + q.neck_out.get();
        s.group_2(0.0056, Sculpt::FUR).blend(0.02);
        s.ball(&s!("hips"), 0., b + 0.010, -0.055, 0.075, 0.082, 0.092, Herd::W, 0.03).tint(1).ball(&s!("chest"), 0., b, 0.045, 0.058, 0.066, 0.075, Herd::W,
            0.03).tint(1).ball(&s!("chest"), 0., b - 0.030, 0.070, 0.042, 0.046, 0.050, Herd::W, 0.012).tint(2);
        s.cone(&s!("neck"), 0., b + 0.02, f - 0.02, 0., hx - 0.01, hz - 0.005, 0.050, 0.040, Herd::W, 0.02).tint(1).ball(&s!("head"), 0., hx, hz + 0.015,
            0.047, 0.047, 0.057, Herd::W, 0.015).tint(1).ball(&s!("head"), 0., hx - 0.015, hz + 0.058, 0.029, 0.024, 0.026, Herd::W, 0.008).tint(2);
        s.cone(&s!("head"), 0.020, hx + 0.035, hz - 0.005, 0.030, hx + 0.095, hz - 0.020, 0.015, 0.021, Herd::W, 0.008).tint(1).mirror().cone(&s!("head"),
            0.030, hx + 0.095, hz - 0.020, 0.036, hx + 0.165, hz - 0.042, 0.021, 0.008, Herd::W, 0.006).tint(1).mirror();
        s.ball(&s!("tailA"), 0., b + 0.045, -f - 0.062, 0.029, 0.029, 0.027, Herd::W, 0.006).tint(2).ball(&s!("hindL"), 0.052, b - 0.030, -0.052, 0.031, 0.056,
            0.063, Herd::W, 0.015).tint(1).mirror();
        Herd::legs(&s, &q, 0.021, 0.015, 0.0135, 1, 0, true);
        s.group_2(0.0040, Sculpt::SKIN).cone(&s!("head"), 0.029, hx + 0.060, hz + 0.002, 0.035, hx + 0.145, hz - 0.022, 0.008, 0.006, 0xf0a8a0,
            0.002).mirror().ball(&s!("head"), 0., hx - 0.006, hz + 0.083, 0.009, 0.006, 0.006, 0xe88c8c, 0.002);
        Herd::eyes(&s, 0.0036, 0.039, hx + 0.012, hz + 0.032, 0.011);
        Herd::done(&r, &s, &q, 0.38)
    }
    pub fn gator() -> Ref<cast::Model> {
        let q: Ref<Quad> = Quad::new();
        q.len.set(0.95);
        q.leg.set(0.17);
        q.depth.set(0.10);
        q.width.set(0.215);
        q.neck_up.set(0.);
        q.neck_out.set(0.16);
        q.head_len.set(0.46);
        q.head_drop.set(0.);
        q.tail.set(1.);
        q.tail_up.set(-0.10);
        q.hoof.set(0.03);
        q.stride.set(2.);
        let r: Ref<Rig> = q.set_rig(&s!("alligator"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let c: i32 = 0x5a6c3e;
        let d: i32 = 0x3e4c2e;
        let l: i32 = 0xccc48e;
        let b: f64 = q.leg.get() + q.depth.get();
        let f: f64 = q.len.get() / 2.;
        let hx: f64 = b;
        let hz: f64 = f + q.neck_out.get();
        s.group_2(0.0125, Sculpt::LEATHER).blend(0.05);
        s.ball(&s!("chest"), 0., b, 0.25, 0.215, 0.125, 0.31, c, 0.06).ball(&s!("hips"), 0., b, -0.27, 0.205, 0.120, 0.33, c, 0.06).ball(&s!("hips"), 0.,
            b - 0.055, 0., 0.180, 0.080, 0.50, l, 0.03);
        s.cone(&s!("neck"), 0., b, f - 0.06, 0., hx, hz, 0.155, 0.130, c, 0.06).cone(&s!("neck"), 0., b - 0.045, f, 0., hx - 0.045, hz + 0.03, 0.110, 0.095, l,
            0.03);
        s.ball(&s!("head"), 0., hx + 0.010, hz + 0.045, 0.138, 0.080, 0.130, c, 0.04).ball(&s!("head"), 0., hx, hz + 0.25, 0.094, 0.048, 0.245, c,
            0.04).ball(&s!("head"), 0., hx + 0.022, hz + 0.455, 0.052, 0.036, 0.046, c, 0.02).ball(&s!("head"), 0., hx - 0.058, hz + 0.205, 0.084, 0.028,
            0.255, l, 0.012);
        s.ball(&s!("head"), 0.072, hx + 0.078, hz + 0.028, 0.036, 0.036, 0.046, c, 0.015).mirror();
        s.cone(&s!("tailA"), 0., b, -f - 0.05, 0., b - 0.035, -f - 0.56, 0.130, 0.086, c, 0.06).cone(&s!("tailB"), 0., b - 0.035, -f - 0.56, 0., 0.115,
            -f - 1.06, 0.086, 0.018, c, 0.04);
        q.width.set(0.215);
        let w: f64 = q.width.get();
        let m: f64 = q.leg.get() * 0.52;
        for k in 0..2 {
            let n: Str = if k == 0 { s!("fore") } else { s!("hind") };
            let z: f64 = if k == 0 { f - 0.02 } else { -f + 0.02 };
            let e: f64 = if k == 0 { f - 0.01 } else { -f - 0.05 };
            s.cone(&cat!(n, "L"), w * 0.80, q.leg.get() + 0.03, z, w + 0.02, m, e, 0.074, 0.054, c, 0.03).mirror().cone(&cat!(n, "loL"), w + 0.02, m, e, w
                + 0.02, 0.035, z, 0.054, 0.042, c, 0.02).mirror();
            s.ball(&cat!(n, "ftL"), w + 0.025, 0.020, z + 0.035, 0.062, 0.022, 0.078, d, 0.012).mirror();
            for i in -1..=1 {
                s.cone(&cat!(n, "ftL"), w + 0.025 + i as f64 * 0.032, 0.018, z + 0.095, w + 0.025 + i as f64 * 0.040, 0.008, z + 0.135, 0.011, 0.003, 0x2a261e,
                    0.003).mat(Sculpt::BONE).mirror();
            }
        }
        s.group_2(0.0080, Sculpt::LEATHER);
        for i in 0..17 {
            // plates along the back, a double row that joins on the tail
            let z: f64 = f - 0.06 - i as f64 * 0.115;
            let t: f64 = i as f64 / 16.;
            let x: f64 = if i < 9 { 0.055 } else { 0.030 * (1. - (i - 9) as f64 / 8.) };
            let y: f64 = if z > -f { b + 0.105 } else { b + 0.105 - (-f - z) * 0.20 };
            let n: Str = if z > 0. { s!("chest") } else if z > -f - 0.05 { s!("hips") } else if z > -f - 0.55 { s!("tailA") } else { s!("tailB") };
            s.cone(&n, x, y - 0.01, z, x * 1.1, y + 0.055 - t * 0.018, z - 0.030, 0.034 - t * 0.012, 0.005, d, 0.008).mirror();
        }
        s.group_2(0.0055, Sculpt::BONE);
        for i in 0..8 {
            let z: f64 = 0.10 + i as f64 * 0.047;
            let x: f64 = 0.091 * max(0., 1. - ((z - 0.25) / 0.245).powf(2.)).sqrt();
            s.cone(&s!("head"), x, hx - 0.022, hz + z, x + 0.004, hx - 0.070, hz + z + 0.004, 0.0095, 0.002, 0xf4ecd4, 0.002).mirror();
        }
        s.group_2(0.0050, Sculpt::GLOSS).ball(&s!("head"), 0.088, hx + 0.088, hz + 0.050, 0.017, 0.020, 0.021, 0xf0c838,
            0.001).glow(0.30).mirror().ball(&s!("head"), 0.102, hx + 0.089, hz + 0.056, 0.006, 0.015, 0.006, Herd::DARK, 0.001).mirror();
        Herd::done(&r, &s, &q, 0.50)
    }
    pub fn horse() -> Ref<cast::Model> { Herd::equine(false) }
    pub fn donkey() -> Ref<cast::Model> { Herd::equine(true) }
    pub fn equine(small: bool) -> Ref<cast::Model> {
        let q: Ref<Quad> = Quad::new();
        let k: f64 = if small { 0.74 } else { 1. };
        q.len.set(0.92 * k);
        q.leg.set(0.84 * k);
        q.depth.set(0.19 * k);
        q.width.set(0.125 * k);
        q.neck_up.set((if small { 0.40 } else { 0.46 }) * k);
        q.neck_out.set(0.34 * k);
        q.head_len.set(0.36 * k);
        q.head_drop.set(0.20 * k);
        q.tail.set(0.30 * k);
        q.tail_up.set(-1.25);
        q.hoof.set(0.085 * k);
        let r: Ref<Rig> = q.set_rig(&(if small { s!("donkey") } else { s!("horse") }));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let b: f64 = q.leg.get() + q.depth.get();
        let f: f64 = q.len.get() / 2.;
        let hx: f64 = b + q.neck_up.get();
        let hz: f64 = f + q.neck_out.get();
        s.group_2(0.0118 * (if small { 0.85 } else { 1. }), Sculpt::FUR).blend(0.05 * k);
        s.ball(&s!("chest"), 0., b - 0.01 * k, f - 0.16 * k, 0.188 * k, 0.238 * k, 0.25 * k, Herd::W, 0.06).tint(1).cone(&s!("hips"), 0., b, 0.15 * k, 0., b,
            -0.22 * k, 0.205 * k, 0.205 * k, Herd::W, 0.08).tint(1).ball(&s!("hips"), 0., b + 0.02 * k, -f + 0.10 * k, 0.198 * k, 0.228 * k, 0.24 * k, Herd::W,
            0.06).tint(1);
        s.cone(&s!("neck"), 0., b + 0.06 * k, f - 0.06 * k, 0., b + 0.28 * k, f + 0.17 * k, 0.168 * k, 0.116 * k, Herd::W, 0.06).tint(1).cone(&s!("neck"), 0.,
            b + 0.28 * k, f + 0.17 * k, 0., hx - 0.03 * k, hz - 0.03 * k, 0.116 * k, 0.086 * k, Herd::W, 0.05).tint(1);
        s.ball(&s!("head"), 0., hx, hz + 0.01 * k, 0.080 * k, 0.094 * k, 0.097 * k, Herd::W, 0.04).tint(1).cone(&s!("head"), 0., hx - 0.01 * k, hz + 0.05 * k,
            0., hx - 0.155 * k, hz + 0.25 * k, 0.076 * k, 0.053 * k, Herd::W, 0.03).tint(1);
        if small {
            s.ball(&s!("head"), 0., hx - 0.172 * k, hz + 0.272 * k, 0.057 * k, 0.052 * k, 0.062 * k, 0xe8e0d4, 0.008).ball(&s!("hips"), 0., b - 0.10 * k, 0.,
                0.165 * k, 0.128 * k, 0.30 * k, 0xd8d0c4, 0.02);
        } else {
            s.ball(&s!("head"), 0., hx - 0.172 * k, hz + 0.272 * k, 0.055 * k, 0.050 * k, 0.060 * k, Herd::W, 0.012).tint(2);
        }
        let ear: f64 = if small { 0.215 } else { 0.105 };
        // a donkey is mostly ears
        s.cone(&s!("head"), 0.040 * k, hx + 0.075 * k, hz - 0.02 * k, (if small { 0.068 } else { 0.050 }) * k, hx + (0.075 + ear * 0.55) * k, hz - 0.024 * k,
            0.026 * k, (if small { 0.036 } else { 0.026 }) * k, Herd::W, 0.01).tint(1).mirror().cone(&s!("head"), (if small { 0.068 } else { 0.050 }) * k, hx
            + (0.075 + ear * 0.55) * k, hz - 0.024 * k, (if small { 0.092 } else { 0.054 }) * k, hx + (0.075 + ear * 1.15) * k, hz - 0.012 * k,
            (if small { 0.036 } else { 0.026 }) * k, 0.006, Herd::W, 0.01).tint(1).mirror();
        Herd::legs(&s, &q, 0.078 * k, 0.046 * k, 0.036 * k, if small { 1 } else { 2 }, 0x2e2624, false);
        s.group_2(0.0085, Sculpt::HAIR).blend(0.03);
        for i in 0..11 {
            // the mane: upright on a donkey, falling to one side on a horse
            let t: f64 = i as f64 / 10.;
            let y: f64 = hx + 0.085 * k + (b + 0.20 * k - hx - 0.085 * k) * t;
            let z: f64 = hz - 0.035 * k + (f - 0.06 * k - hz + 0.035 * k) * t;
            let n: Str = if i == 0 { s!("head") } else if i < 9 { s!("neck") } else { s!("chest") };
            if small {
                s.cone(&n, 0., y - 0.02, z, 0., y + 0.055 * k, z - 0.022 * k, 0.026 * k, 0.008, Herd::W, 0.015).tint(2);
            } else {
                s.cone(&n, 0., y, z, 0.060, y - 0.045, z - 0.012, 0.034, 0.028, Herd::W, 0.015).tint(2).cone(&n, 0.060, y - 0.045, z - 0.012, 0.108 + 0.02 * t,
                    y - 0.19, z - 0.022, 0.028, 0.006, Herd::W, 0.012).tint(2);
            }
        }
        if !small {
            s.cone(&s!("head"), 0., hx + 0.085, hz + 0.02, 0.012, hx - 0.045, hz + 0.125, 0.030, 0.006, Herd::W, 0.012).tint(2);
        }
        let y0: f64 = b + 0.076 * k;
        let z0: f64 = -f - 0.114 * k;
        let y1: f64 = y0 - 0.375 * k;
        let z1: f64 = z0 - 0.15 * k;
        let y2: f64 = y1 - 0.375 * k;
        let z2: f64 = z1 - 0.15 * k;
        if small {
            s.cone(&s!("tailA"), 0., y0, z0 + 0.02, 0., y1, z1, 0.020, 0.014, Herd::W, 0.01).tint(1).cone(&s!("tailB"), 0., y1, z1, 0., y1 - 0.12, z1 - 0.04,
                0.014, 0.034, Herd::W, 0.01).tint(2).cone(&s!("tailB"), 0., y1 - 0.12, z1 - 0.04, 0., y2 + 0.02, z2, 0.034, 0.008, Herd::W, 0.01).tint(2);
        } else {
            s.cone(&s!("tailA"), 0., y0, z0 + 0.03, 0., y1, z1, 0.040, 0.076, Herd::W, 0.02).tint(2).cone(&s!("tailB"), 0., y1, z1, 0., y2 - 0.04, z2, 0.076,
                0.014, Herd::W, 0.02).tint(2);
        }
        Herd::eyes(&s, 0.0055, 0.070 * k, hx + 0.012 * k, hz + 0.070 * k, 0.019 * k);
        s.group_2(0.0055, Sculpt::SKIN).ball(&s!("head"), 0.026 * k, hx - 0.165 * k, hz + 0.326 * k, 0.010 * k, 0.013 * k, 0.008 * k, 0x2a2020, 0.002).mirror();
        Herd::done(&r, &s, &q, if small { 1.25 } else { 1.70 })
    }
    pub fn camel() -> Ref<cast::Model> {
        let q: Ref<Quad> = Quad::new();
        q.len.set(0.86);
        q.leg.set(1.02);
        q.depth.set(0.20);
        q.width.set(0.125);
        q.neck_up.set(0.42);
        q.neck_out.set(0.52);
        q.head_len.set(0.30);
        q.head_drop.set(0.06);
        q.tail.set(0.24);
        q.tail_up.set(-1.3);
        q.hoof.set(0.07);
        let r: Ref<Rig> = q.set_rig(&s!("camel"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let b: f64 = q.leg.get() + q.depth.get();
        let f: f64 = q.len.get() / 2.;
        let hx: f64 = b + q.neck_up.get();
        let hz: f64 = f + q.neck_out.get();
        s.group_2(0.0125, Sculpt::FUR).blend(0.05);
        s.ball(&s!("chest"), 0., b, f - 0.14, 0.192, 0.235, 0.24, Herd::W, 0.06).tint(1).cone(&s!("hips"), 0., b + 0.01, 0.14, 0., b + 0.02, -0.20, 0.205,
            0.195, Herd::W, 0.08).tint(1).ball(&s!("hips"), 0., b + 0.01, -f + 0.10, 0.178, 0.205, 0.22, Herd::W, 0.06).tint(1);
        s.ball(&s!("hips"), 0., b + 0.17, -0.02, 0.165, 0.215, 0.250, Herd::W, 0.10).tint(1).ball(&s!("hips"), 0., b + 0.275, -0.045, 0.105, 0.125, 0.150,
            Herd::W, 0.07).tint(1);
        for i in 0_i32..5 {
            s.cone(&s!("hips"), 0., b + 0.385 - (i - 2).abs() as f64 * 0.022, 0.045 - i as f64 * 0.045, 0., b + 0.425 - (i - 2).abs() as f64 * 0.030,
                0.030 - i as f64 * 0.055, 0.040, 0.012, Herd::W, 0.03).tint(2);
        }
        // a round hump with a tuft along its top
        s.cone(&s!("neck"), 0., b - 0.03, f - 0.03, 0., b - 0.05, f + 0.19, 0.130, 0.098, Herd::W, 0.07).tint(1).cone(&s!("neck"), 0., b - 0.05, f + 0.19, 0.,
            b + 0.17, f + 0.40, 0.098, 0.084, Herd::W, 0.06).tint(1).cone(&s!("neck"), 0., b + 0.17, f + 0.40, 0., hx - 0.02, hz - 0.02, 0.084, 0.070, Herd::W,
            0.05).tint(1);
        for i in 0..4 {
            s.cone(&s!("neck"), 0., b - 0.13 + i as f64 * 0.035, f + 0.10 + i as f64 * 0.075, 0., b - 0.20 + i as f64 * 0.040, f + 0.12 + i as f64 * 0.080,
                0.050, 0.010, Herd::W, 0.02).tint(2);
        }
        // the beard under the neck
        s.ball(&s!("head"), 0., hx, hz + 0.02, 0.072, 0.074, 0.088, Herd::W, 0.03).tint(1).cone(&s!("head"), 0., hx - 0.010, hz + 0.07, 0., hx - 0.045, hz
            + 0.240, 0.058, 0.048, Herd::W, 0.03).tint(1).ball(&s!("head"), 0., hx - 0.052, hz + 0.265, 0.048, 0.040, 0.042, Herd::W,
            0.02).tint(1).ball(&s!("head"), 0., hx - 0.092, hz + 0.245, 0.036, 0.022, 0.040, Herd::W, 0.01).tint(1);
        s.cone(&s!("head"), 0.055, hx + 0.050, hz - 0.02, 0.092, hx + 0.090, hz - 0.045, 0.024, 0.008, Herd::W, 0.01).tint(1).mirror().ball(&s!("head"), 0., hx
            + 0.070, hz - 0.01, 0.042, 0.030, 0.050, Herd::W, 0.015).tint(2);
        Herd::legs(&s, &q, 0.088, 0.060, 0.044, 1, 0, true);
        s.ball(&s!("foreloL"), q.width.get(), q.leg.get() * 0.52, f + 0.010, 0.056, 0.050, 0.050, Herd::W, 0.015).tint(2).mirror();
        s.cone(&s!("tailA"), 0., b + 0.06, -f - 0.10, 0., b - 0.24, -f - 0.24, 0.022, 0.015, Herd::W, 0.01).tint(1).cone(&s!("tailB"), 0., b - 0.24, -f - 0.24,
            0., b - 0.50, -f - 0.34, 0.015, 0.030, Herd::W, 0.01).tint(2);
        Herd::eyes(&s, 0.0055, 0.063, hx + 0.020, hz + 0.062, 0.018);
        s.group_2(0.0055, Sculpt::FUR).ball(&s!("head"), 0.064, hx + 0.036, hz + 0.060, 0.018, 0.010, 0.024, Herd::W, 0.003).tint(2).mirror();
        // sleepy lids with long lashes
        s.group_2(0.0050, Sculpt::SKIN).cone(&s!("head"), 0.016, hx - 0.036, hz + 0.305, 0.030, hx - 0.028, hz + 0.292, 0.006, 0.005, 0x2a2020, 0.002).mirror();
        Herd::done(&r, &s, &q, 1.75)
    }
    pub fn bear() -> Ref<cast::Model> {
        let q: Ref<Quad> = Quad::new();
        q.len.set(0.84);
        q.leg.set(0.50);
        q.depth.set(0.26);
        q.width.set(0.175);
        q.neck_up.set(0.06);
        q.neck_out.set(0.26);
        q.head_len.set(0.28);
        q.head_drop.set(0.08);
        q.tail.set(0.08);
        q.tail_up.set(0.);
        q.hoof.set(0.075);
        let r: Ref<Rig> = q.set_rig(&s!("bear"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let b: f64 = q.leg.get() + q.depth.get();
        let f: f64 = q.len.get() / 2.;
        let hx: f64 = b + q.neck_up.get();
        let hz: f64 = f + q.neck_out.get();
        s.group_2(0.0130, Sculpt::FUR).blend(0.06);
        s.ball(&s!("chest"), 0., b + 0.02, 0.20, 0.262, 0.295, 0.30, Herd::W, 0.08).tint(1).ball(&s!("chest"), 0., b + 0.21, 0.20, 0.165, 0.115, 0.19, Herd::W,
            0.10).tint(1).ball(&s!("hips"), 0., b - 0.01, -0.20, 0.268, 0.285, 0.31, Herd::W, 0.08).tint(1).ball(&s!("hips"), 0., b - 0.08, 0., 0.245, 0.235,
            0.34, Herd::W, 0.08).tint(1);
        s.cone(&s!("neck"), 0., b + 0.06, f - 0.08, 0., hx, hz - 0.06, 0.215, 0.165, Herd::W, 0.08).tint(1).ball(&s!("head"), 0., hx + 0.01, hz + 0.02, 0.148,
            0.138, 0.140, Herd::W, 0.05).tint(1).ball(&s!("head"), 0.085, hx - 0.045, hz + 0.03, 0.070, 0.075, 0.080, Herd::W, 0.04).tint(1).mirror();
        s.cone(&s!("head"), 0., hx - 0.025, hz + 0.11, 0., hx - 0.052, hz + 0.235, 0.080, 0.060, Herd::W, 0.02).tint(2).ball(&s!("head"), 0.092, hx + 0.135,
            hz - 0.02, 0.048, 0.050, 0.026, Herd::W, 0.015).tint(1).mirror().ball(&s!("head"), 0.092, hx + 0.132, hz + 0.002, 0.028, 0.030, 0.014, Herd::W,
            0.004).tint(2).mirror();
        s.ball(&s!("hips"), 0., b + 0.10, -f - 0.075, 0.060, 0.060, 0.055, Herd::W, 0.03).tint(1).ball(&s!("chest"), 0., b - 0.10, f + 0.10, 0.120, 0.110,
            0.080, Herd::W, 0.02).tint(2);
        Herd::legs(&s, &q, 0.118, 0.092, 0.080, 1, 0x2a2420, true);
        s.group_2(0.0060, Sculpt::GLOSS).ball(&s!("head"), 0., hx - 0.022, hz + 0.288, 0.034, 0.025, 0.022, 0x1c181c, 0.004).ball(&s!("head"), 0.066, hx
            + 0.040, hz + 0.132, 0.013, 0.015, 0.012, Herd::DARK, 0.001).mirror();
        s.group_2(0.0055, Sculpt::BONE).cone(&s!("head"), 0.030, hx - 0.080, hz + 0.245, 0.032, hx - 0.112, hz + 0.250, 0.009, 0.002, 0xf4ecd8, 0.002).mirror();
        Herd::done(&r, &s, &q, 1.15)
    }
    /// A big cat with fangs that show: lean, low, long tail.
    pub fn cat() -> Ref<cast::Model> {
        let q: Ref<Quad> = Quad::new();
        q.len.set(0.82);
        q.leg.set(0.54);
        q.depth.set(0.14);
        q.width.set(0.110);
        q.neck_up.set(0.14);
        q.neck_out.set(0.20);
        q.head_len.set(0.22);
        q.head_drop.set(0.06);
        q.tail.set(0.66);
        q.tail_up.set(-0.30);
        q.hoof.set(0.065);
        let r: Ref<Rig> = q.set_rig(&s!("mountain cat"));
        let s: Ref<Sculpt> = Sculpt::new(&r);
        let b: f64 = q.leg.get() + q.depth.get();
        let f: f64 = q.len.get() / 2.;
        let hx: f64 = b + q.neck_up.get();
        let hz: f64 = f + q.neck_out.get();
        s.group_2(0.0105, Sculpt::FUR).blend(0.05);
        s.ball(&s!("chest"), 0., b, f - 0.12, 0.148, 0.188, 0.22, Herd::W, 0.06).tint(1).cone(&s!("hips"), 0., b + 0.015, 0.10, 0., b + 0.02, -0.20, 0.140,
            0.128, Herd::W, 0.08).tint(1).ball(&s!("hips"), 0., b + 0.02, -f + 0.08, 0.138, 0.165, 0.19, Herd::W, 0.06).tint(1).ball(&s!("chest"), 0.,
            b - 0.105, f - 0.10, 0.090, 0.080, 0.17, 0xf0e4d0, 0.02);
        s.cone(&s!("neck"), 0., b + 0.04, f - 0.05, 0., hx - 0.02, hz - 0.03, 0.138, 0.102, Herd::W, 0.06).tint(1).ball(&s!("head"), 0., hx, hz + 0.02, 0.100,
            0.094, 0.100, Herd::W, 0.03).tint(1).ball(&s!("head"), 0.034, hx - 0.042, hz + 0.112, 0.042, 0.036, 0.050, 0xf4ead8,
            0.015).mirror().cone(&s!("head"), 0., hx + 0.005, hz + 0.085, 0., hx - 0.018, hz + 0.150, 0.036, 0.026, Herd::W, 0.015).tint(1);
        s.cone(&s!("head"), 0.062, hx + 0.070, hz - 0.005, 0.082, hx + 0.130, hz - 0.020, 0.040, 0.014, Herd::W, 0.012).tint(1).mirror().cone(&s!("head"),
            0.074, hx - 0.055, hz, 0.100, hx - 0.120, hz - 0.03, 0.044, 0.010, 0xf0e4d0, 0.02).mirror();
        let y0: f64 = b + 0.056;
        let z0: f64 = -f - 0.084;
        s.cone(&s!("tailA"), 0., y0, z0 + 0.03, 0., y0 - 0.20, z0 - 0.33, 0.040, 0.034, Herd::W, 0.02).tint(1).cone(&s!("tailB"), 0., y0 - 0.20, z0 - 0.33, 0.,
            y0 - 0.37, z0 - 0.62, 0.034, 0.032, Herd::W, 0.02).tint(1).ball(&s!("tailB"), 0., y0 - 0.395, z0 - 0.66, 0.038, 0.040, 0.052, Herd::W,
            0.01).tint(2);
        for i in 0..7 {
            // stripes over the back, running down both sides
            let z: f64 = f - 0.10 - i as f64 * 0.125;
            let n: Str = if z > 0. { s!("chest") } else { s!("hips") };
            let top: f64 = b + (if i == 0 { 0.185 } else if i > 4 { 0.180 } else { 0.155 });
            let side: f64 = if i == 0 || i > 4 { 0.138 } else { 0.130 };
            s.cone(&n, 0., top, z, side * 0.80, b + 0.085, z - 0.020, 0.013, 0.015, Herd::W, 0.003).tint(2).mirror().cone(&n, side * 0.80, b + 0.085,
                z - 0.020, side + 0.008, b - 0.02, z - 0.005, 0.015, 0.003, Herd::W, 0.003).tint(2).mirror();
        }
        Herd::legs(&s, &q, 0.078, 0.052, 0.043, 1, 0xe8dcc0, true);
        s.group_2(0.0048, Sculpt::GLOSS).ball(&s!("head"), 0., hx - 0.008, hz + 0.172, 0.018, 0.013, 0.011, 0x3a2224, 0.003).ball(&s!("head"), 0.050, hx
            + 0.022, hz + 0.098, 0.015, 0.014, 0.012, 0xf4d040, 0.001).glow(0.35).mirror().ball(&s!("head"), 0.054, hx + 0.022, hz + 0.107, 0.005, 0.011,
            0.005, Herd::DARK, 0.001).mirror();
        s.group_2(0.0048, Sculpt::BONE).cone(&s!("head"), 0.034, hx - 0.050, hz + 0.140, 0.040, hx - 0.165, hz + 0.128, 0.014, 0.002, 0xf8f0dc, 0.003).mirror();
        Herd::done(&r, &s, &q, 0.95)
    }
}

