#[allow(unused_imports)]
use crate::prelude::*;

/// The grip is the origin and the arrow travels along +Z. All dimensions are in metres.
pub struct Bow;
#[allow(dead_code)]
impl Bow {
    pub const GOLD: i32 = 0xc38b43;
    pub const LIGHT: i32 = 0xf3cc80;
    pub const DARK: i32 = 0x442619;
    pub const YEW: i32 = 0x99502a;
    pub const INLAY: i32 = 0x25666a;
    pub const FRAMES: i32 = 16;
    pub const GRIP: f64 = 0.015;
    pub fn nock(draw: f64) -> f64 { -0.155 - 0.42 * draw }
    pub fn make(s: &Ref<Shape>, draw: f64) {
        // Glued strips of heartwood and sapwood with horn recurves.
        for side in arr![-1, 1].iter() {
            let sections: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(29);
            for i in 0..sections.len() {
                let t: f64 = i as f64 / 28.;
                let y: f64 = side as f64 * (0.08 + t * (0.65 - 0.08 * draw));
                let z: f64 = 0.065 * (t * 5.6).sin() - 0.15 * t * t + 0.115 * t.powf(14.) - 0.18 * draw * t * t;
                let width: f64 = 0.030 - 0.019 * t + 0.008 * (t * PI * 3.).sin() * (1. - t).powf(2.);
                sections.set(i, arr![y, z, width]);
            }
            for i in 1..sections.len() {
                let a: Arr<f64> = sections[i - 1].clone();
                let b: Arr<f64> = sections[i].clone();
                let trim: bool = i == 1 || i == 3 || i == 6 || i == 22 || i == 26 || i == 28;
                let color: i32 = if trim { Bow::GOLD } else if i == 2 || i > 22 { Bow::DARK } else { Bow::YEW };
                s.paint(if trim { Sculpt::METAL } else { Sculpt::WOOD }, color).bar(10, &arr![0., a[0], a[1], a[2], 0., b[0], b[1], b[2]]);
                for j in arr![-1, 1].iter() {
                    let w: f64 = if i < 7 { 0.006 } else { 0.0035 };
                    s.paint(if trim { Sculpt::METAL } else { Sculpt::WOOD }, if trim { Bow::LIGHT } else if i < 7 { Bow::INLAY } else { 0xd79954 }).bar(5,
                        &arr![j as f64 * a[2] * 0.92, a[0], a[1], w, j as f64 * b[2] * 0.92, b[0], b[1], w]);
                }
            }
            for i in arr![1, 3, 6, 22, 26].iter() {
                let p: Arr<f64> = sections[i].clone();
                s.paint(Sculpt::METAL, Bow::LIGHT).bar(10, &arr![0., p[0] - 0.004, p[1], p[2] + 0.003, 0., p[0] + 0.004, p[1], p[2] + 0.003]);
            }
            let end: Arr<f64> = sections[26].clone();
            s.paint(Sculpt::CLOTH, 0xebdec4).bar(5, &arr![0., end[0], end[1], 0.0023, 0.03, 0.067, Bow::nock(draw), 0.0023]);
            // A leaf ornament and inset blue glass on the inside of each limb.
            let mid: Arr<f64> = sections[4].clone();
            s.paint(Sculpt::METAL, Bow::GOLD).bar(8, &arr![0., side as f64 * 0.096, -0.016, 0.006, 0., mid[0], mid[1] - 0.036, 0.026, 0., side as f64 * 0.245,
                mid[1] - 0.024, 0.002]);
            s.paint(Sculpt::GLOSS, 0x3bbdb2).gem(0., mid[0], mid[1] - 0.055, 0.014);
        }
        for i in -6..=6 {
            let y: f64 = i as f64 * 0.012;
            s.paint(Sculpt::LEATHER, if i % 2 == 0 { 0x512c22 } else { 0x704030 }).bar(14, &arr![0., y - 0.007, 0., Bow::GRIP, 0., y + 0.007, 0.,
                Bow::GRIP - 0.001]);
        }
        s.paint(Sculpt::METAL, Bow::GOLD).box_(0.031, 0.05, 0., 0.023, 0.004, 0.017);
    }
    pub fn arrow(s: &Ref<Shape>, tip: i32) {
        let k: i32 = tip - Items::ARROW;
        let trim: i32 = arr![0xc0c7ca, 0xed672f, 0x82e7fc, 0x96cf52][k];
        let shade: i32 = arr![0x495360, 0x8b311a, 0x247796, 0x2a6944][k];
        s.paint(Sculpt::WOOD, 0x9e6034).bar(10, &arr![0., 0., -0.405, 0.009, 0., 0., 0.299, 0.011]);
        for z in arr![-0.394, -0.362, -0.245, 0.243, 0.268, 0.292].iter() {
            s.paint(Sculpt::METAL, if z == 0.268 { trim } else { Bow::GOLD }).bar(10, &arr![0., 0., z - 0.006, 0.012, 0., 0., z + 0.006, 0.012]);
        }
        for sign in arr![-1, 1].iter() {
            s.paint(Sculpt::BONE, 0xe2d9bb).bar(6, &arr![0., 0., -0.39, 0.011, 0., sign as f64 * 0.01, -0.42, 0.005]);
        }
        // Three vanes with alternating feather barbs. Both sides are visible.
        for j in 0..3 {
            let a: f64 = (j * 2) as f64 * PI / 3.;
            for i in 0..9 {
                let t: f64 = i as f64 / 9.;
                let z: f64 = -0.36 + 0.112 * t;
                let r: f64 = 0.038 - 0.023 * t * t;
                let x: f64 = a.cos();
                let y: f64 = a.sin();
                let p: Arr<f64> = arr![x * 0.008, y * 0.008, z];
                let q: Arr<f64> = arr![x * 0.008, y * 0.008, z + 0.014];
                let b: Arr<f64> = arr![x * r, y * r, z - 0.015];
                let c: Arr<f64> = arr![x * r, y * r, z - 0.029];
                s.paint(Sculpt::CLOTH, if i == 2 || i == 6 { 0xffe6b4 } else if i % 2 == 0 { trim } else { shade }).face(&p, &q, &b, &c).face(&c, &b, &q, &p);
            }
        }
        s.paint(Sculpt::METAL, shade).lathe(10, 1., 1., &arr![0.28, 0.014, 0.30, 0.017, 0.365, 0.012, 0.425, 0.]);
        // Different profiles for the flint, forked fire, long ice and barbed poison heads.
        let width: f64 = arr![0.033, 0.041, 0.027, 0.036][k];
        let back: f64 = arr![0.30, 0.26, 0.317, 0.249][k];
        for side in arr![-1, 1].iter() {
            let edge: Arr<f64> = arr![side as f64 * width, 0., back];
            let tip_point: Arr<f64> = arr![0., 0., 0.437];
            let root: Arr<f64> = arr![0., 0., 0.285];
            for face in arr![-1, 1].iter() {
                let ridge: Arr<f64> = arr![0., 0.014 * face as f64, 0.325];
                s.paint(if k == 2 { Sculpt::GLOSS } else { Sculpt::METAL }, if face * side == 1 { trim } else { shade }).face(&root, &edge, &tip_point,
                    &ridge).face(&ridge, &tip_point, &edge, &root);
                s.paint(Sculpt::METAL, 0xe4d6b2).bar(4, &arr![side as f64 * width, 0., back, 0.002, 0., 0., 0.437, 0.0008]);
            }
            if k == 1 || k == 3 {
                s.paint(Sculpt::METAL, trim).bar(5, &arr![0., 0., 0.348, 0.01, 0., side as f64 * 0.022, 0.283, 0.001]);
            }
        }
        if k != 0 { s.paint(Sculpt::GLOSS, trim).glow(0.65).gem(0., 0., 0.278, 0.016); }
    }
    pub fn held(g: &Ref<Game>, p: &Ref<Player>, x: f64, y: f64, z: f64, axis: &Arr<f64>, scale: f64, hurt: f32, fade: f32) {
        let frame: i32 = round(p.draw_time.get() * Bow::FRAMES as f64) as i32;
        let draw: f64 = frame as f64 / Bow::FRAMES as f64;
        g.gear.hold_9(&g.gear.bow(frame), x, y, z, axis, scale, hurt, fade, 0.);
        if frame > 0 {
            let shift: Arr<f64> = Q::rot(axis, 0.03, 0.067, Bow::nock(draw) + 0.42);
            g.gear.hold_9(&g.gear.item(p.arrow.get()), x + shift[0] * scale, y + shift[1] * scale, z + shift[2] * scale, axis, scale, hurt, fade, 0.);
        }
    }
}

