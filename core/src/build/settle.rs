//! Brings the ground around a building to its floor: Settle.java, as far as new land needs it.
use super::facts::Facts;
use super::ids::*;
use crate::grove::round;
use crate::land::clamp;

const LAP: f64 = 0.05;
const DOWN: i32 = 14;
const UP: i32 = 9;
/// Up to how much a gap under a house is filled, and how much of a slope is dug away.
const FILL: f64 = 2.2;
const CUT: f64 = 2.4;

/// The height a column should have at distance d from a building whose floor is at height base. house: the wider reach of a building.
pub fn target(h: f64, base: f64, d: f64) -> f64 {
    let ease = |a: f64, b: f64, x: f64| {
        let t = clamp((x - a) / (b - a), 0., 1.);
        t * t * (3. - 2. * t)
    };
    let (t, u) = (base + LAP, (d - 1.).max(0.));
    let (low, high) = (t - (0.10 * u + 0.16 * u * u), t + 0.12 * u + 0.20 * u * u);
    if h < low {
        let f = low - h;
        return h + f * (1. - ease(FILL, FILL * 1.9, f));
    }
    if h > high {
        let f = h - high;
        return h - f * (1. - ease(CUT, CUT * 1.9, f));
    }
    h
}

/// One column of a chunk that is being filled.
pub struct Soil<'a> {
    pub f: &'a Facts,
    pub t: &'a mut [u16],
    pub d: &'a mut [i8],
}

impl Soil<'_> {
    fn get(&self, y: i32) -> i32 {
        if y < 0 { BEDROCK } else { self.t.get(y as usize).map_or(AIR, |&v| v as i32) }
    }
    fn raw(&self, y: i32) -> f64 {
        if y < 0 { 0. } else { self.d.get(y as usize).map_or(0., |&v| v as f64) }
    }
    /// Height of the smooth ground near height y, or None where there is water, a block or a hole.
    pub fn surface(&self, y: i32) -> Option<f64> {
        let mut q = y + UP;
        if self.f.smooth(self.get(q)) {
            return None;
        }
        while q > y - DOWN && q > 1 {
            let v = self.get(q - 1);
            if self.f.smooth(v) {
                let (a, b) = (self.raw(q - 1).max(1.), self.raw(q).clamp(-127., -1.));
                return Some(q as f64 - 0.5 + a / (a - b));
            }
            if !matches!(self.f.kind(v) as i32, K_AIR | K_PLANT | K_LEAF) {
                return None;
            }
            q -= 1;
        }
        None
    }
    /// Brings the column to height h.
    pub fn bring(&mut self, base: i32, h: f64) {
        let Some(old) = self.surface(base) else { return };
        if (h - old).abs() < 0.02 {
            return;
        }
        let (y0, y1, top) = (h.min(old).floor() as i32 - 1, h.max(old).floor() as i32 + 1, (old - 0.5).floor() as i32);
        if (y0..=y1).any(|y| !matches!(self.f.kind(self.get(y)) as i32, K_SMOOTH | K_AIR | K_PLANT)) {
            return;
        }
        let skin = self.get(top);
        if !self.f.smooth(skin) {
            return;
        }
        let under = self.get(top - 1);
        let soil = if self.f.smooth(under) { under } else { skin };
        let crest = (h - 0.5).floor() as i32;
        for y in y0..=y1 {
            let was = self.get(y);
            let inside = y <= crest;
            let mut d = round(clamp(h - y as f64 - 0.5, -1., 1.) * 110.);
            if d == 0 {
                d = if inside { 1 } else { -1 };
            }
            let mut v = if !inside {
                if self.f.smooth(was) { AIR } else { was }
            } else if y == crest {
                skin
            } else if self.f.smooth(was) && y < top {
                was
            } else {
                soil
            };
            if !inside && self.f.kind(was) as i32 == K_PLANT && y != crest + 1 {
                v = AIR;
            }
            self.t[y as usize] = v as u16;
            self.d[y as usize] = d as i8;
        }
    }
}
