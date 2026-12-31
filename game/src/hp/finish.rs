#[allow(unused_imports)]
use crate::prelude::*;

/// Warm exposed edges and cool occluded creases, evaluated on the wrapping height field at bake time.
/// Alpha is never written here. Some layers use it for coverage or biome blending instead of height.
pub struct Finish;
#[allow(dead_code)]
impl Finish {
    pub fn clamp(f: f32, lo: f32, hi: f32) -> f32 { max(lo, min(hi, f)) }
    pub fn channel(f: f32) -> i8 { Finish::clamp(f + 0.5, 0., 255.) as i32 as i8 }
    pub fn block(l: i32, rgba: &Arr<i8>, n: i32) {
        if l == Blocks::X_NONE || l == 58 || l == 59 { return; }
        let cut: bool = Art::holes(l);
        let wood: bool = l >= Blocks::X_BARK_OAK && l <= Blocks::X_LOGTOP || l >= Blocks::X_P_OAK && l <= Blocks::X_P_CHERRY || l == Blocks::X_CHEST_TOP
            || l == Blocks::X_CHEST_SIDE || l == Blocks::X_DOOR_HI || l == Blocks::X_DOOR_LO || l == Blocks::X_SHELF;
        let soft: bool = l == Blocks::X_SNOW || l == Blocks::X_SAND || l == Blocks::X_ICE || l == Blocks::X_MARBLE || l == Blocks::X_GLASS;
        let neutral: bool = l == Blocks::X_TURF_TOP || l == Blocks::X_TURF_SIDE || l == Blocks::X_CRYSTAL || l == Blocks::X_WOOL || l == Blocks::X_ROOF
            || l == Blocks::X_METAL || l == Blocks::X_LEAF || l == Blocks::X_NEEDLE || l == Blocks::X_TALLGRASS || l == Blocks::X_FERN || l == Blocks::X_FROND
            || l == Blocks::X_LEAFB || l == Blocks::X_NEEDLEB;
        let h: Arr<f32> = Arr::<f32>::new(n * n);
        for i in 0..h.len() {
            let j: i32 = 4 * i;
            h.set(i, if cut || l == Blocks::X_TURF_SIDE { (rgba[j + 1] as i32 & 255) as f32 / 255. } else { (rgba[j + 3] as i32 & 255) as f32 / 255. });
        }
        let strength: f32 = if soft { 0.42 } else if cut { 0.68 } else if wood { 0.82 } else { 1. };
        for y in 0..n {
            for x in 0..n {
                let i: i32 = x + y * n;
                let j: i32 = i * 4;
                if cut && rgba[j + 3] as i32 & 255 < 4 { continue; }
                let relief: f32 = Finish::curve(&h, x, y, n);
                let wash: f32 = Paint::fbm2((x as f32 + 0.5) / n as f32, (y as f32 + 0.5) / n as f32, if wood { 3 } else { 7 }, if wood { 13 } else { 6 }, 3, l
                    + 452);
                let mut value: f32 = strength * (0.30 * relief + 0.18 * wash);
                if cut && l != Blocks::X_LEAFB && l != Blocks::X_NEEDLEB && l != Blocks::X_BLOSSOMB && l != Blocks::X_GLASS
                    && l != Blocks::X_LADDER { value += 0.13 * (0.48 - y as f32 / n as f32); }
                let pigment: f32 = if neutral { 0. } else { strength * (0.20 * relief + 0.14 * wash) };
                rgba.set(j, Finish::channel((rgba[j] as i32 & 255) as f32 * (1. + value + pigment)));
                rgba.set(j + 1, Finish::channel((rgba[j + 1] as i32 & 255) as f32 * (1. + value)));
                rgba.set(j + 2, Finish::channel((rgba[j + 2] as i32 & 255) as f32 * (1. + value - pigment)));
            }
        }
    }
    // The two radii pick out both the lips of the cuts and the broader planes between them.
    pub fn curve(h: &Arr<f32>, x: i32, y: i32, n: i32) -> f32 {
        let row: i32 = y * n;
        let mask: i32 = n - 1;
        let mut sum: f32 = 0.;
        for r in (3..=15).step_by(12) {
            sum += h[row + (x - r & mask)] + h[row + (x + r & mask)] + h[x + (y - r & mask) * n] + h[x + (y + r & mask) * n];
        }
        Finish::clamp(h[row + x] - sum * 0.125, -0.48, 0.40)
    }
    pub fn ground(l: i32, red: &Arr<f32>, green: &Arr<f32>, blue: &Arr<f32>, h: &Arr<f32>, n: i32) {
        let strength: f32 = match l {
            Grounds::SNOW | Grounds::ICE | Grounds::SAND => { 0.42 }
            Grounds::LITTER | Grounds::COINS | Grounds::COMBS | Grounds::GRAVEL => { 0.55 }
            _ => { 1. }
        };
        for y in 0..n {
            for x in 0..n {
                let i: i32 = y * n + x;
                let d: f32 = Finish::curve(h, x, y, n);
                let tint: f32 = Paint::fbm2((x as f32 + 0.5) / n as f32, (y as f32 + 0.5) / n as f32, 5, 5, 3, 643 + l);
                let v: f32 = strength * (0.39 * d + 0.13 * tint);
                let p: f32 = strength * (0.23 * d + 0.19 * tint);
                red.mul(i, 1. + v + p);
                green.mul(i, 1. + v);
                blue.mul(i, 1. + v - p);
            }
        }
    }
}

