//! Places where a star came down: Craters.java. A scorched bowl with a lump of starmetal in the middle.
use crate::blocks::STARMETAL;
use crate::exact::{cos, hypot, pow, sin};
use crate::grove::Put;
use crate::land::SEA;
use crate::noise::ss;
use crate::world::{Cell, Col, Walker, World};

const CELL: f64 = 720.;

#[derive(Clone, Copy)]
pub struct Crater {
    x: f64,
    z: f64,
    r: f64,
    h: f64,
}

impl World {
    fn crater(&self, m: &mut Walker, k: Cell) -> Option<Crater> {
        if let Some(c) = self.craters.get(k) {
            return c;
        }
        let n = &self.n;
        let (gx, gz) = k;
        let mut found = None;
        if n.hash(gx, gz, 501) < 0.62 {
            let mut c = Col::DRY;
            for t in 0..5 {
                let r = 6. + 5. * n.hash(gx, gz, 502);
                let x = (gx as f64 + 0.1 + 0.8 * n.hash(gx, gz, 503 + t * 2)) * CELL;
                let z = (gz as f64 + 0.1 + 0.8 * n.hash(gx, gz, 504 + t * 2)) * CELL;
                if hypot(x, z) < 220. {
                    continue;
                }
                self.column(m, x, z, &mut c);
                if c.h < SEA + 5. || c.mm > 0.3 || c.edge < r * 2. + 8. {
                    continue;
                }
                let (h, mut lo, mut hi) = (c.h, c.h, c.h);
                for i in 0..8 {
                    let a = i as f64 * 0.785;
                    self.column(m, x + cos(a) * r * 1.4, z + sin(a) * r * 1.4, &mut c);
                    lo = lo.min(c.h);
                    hi = hi.max(c.h);
                }
                if hi - lo > 3.2 || !self.clear(m, x, z, r * 2. + 6.) || self.in_pool(m, x, z) {
                    continue;
                }
                found = Some(Crater { x, z, r, h });
                break;
            }
        }
        self.craters.put(k, found, usize::MAX)
    }

    /// The crater whose rim reaches a point.
    pub fn crater_near(&self, m: &mut Walker, x: f64, z: f64, rad: f64) -> Option<Crater> {
        let span = |v: f64| ((v - rad - 24.) / CELL).floor() as i32..=((v + rad + 24.) / CELL).floor() as i32;
        for i in span(x) {
            for j in span(z) {
                if let Some(q) = self.crater(m, (i, j))
                    && hypot(q.x - x, q.z - z) < rad + q.r * 1.8
                {
                    return Some(q);
                }
            }
        }
        None
    }
}

impl Crater {
    pub fn shape(&self, w: &World, x: f64, z: f64, o: &mut Col) {
        let n = &w.n;
        let d = hypot(x - self.x, z - self.z) / (self.r * (1. + 0.12 * n.n2(x * 0.2, z * 0.2)));
        if d > 1.8 || o.wl >= 0. {
            return;
        }
        let e = 1. - d * d;
        o.scar = 1. - ss(0.75, 1.7, d + 0.2 * n.n2(x * 0.35, z * 0.35));
        o.h += if d < 1. { -self.r * 0.36 * e + 1.1 * ss(0.7, 1., d) } else { 1.1 * (1. - ss(1., 1.75, d)) };
    }

    pub fn dress(&self, w: &World, p: &mut impl Put) {
        let y = self.h - self.r * 0.36 + 0.3;
        let r = 1.2 + self.r * 0.09;
        for i in -3..=3 {
            for j in -2..=3 {
                for k in -3..=3 {
                    let (x, y1, z) = (self.x.floor() as i32 + i, y.floor() as i32 + j, self.z.floor() as i32 + k);
                    let square = |v: i32, at: f64| pow(v as f64 + 0.5 - at, 2.);
                    let d = r + 0.35 * w.n.n3(x as f64 * 0.9, y1 as f64 * 0.9, z as f64 * 0.9) - (square(x, self.x) + square(y1, y) + square(z, self.z)).sqrt();
                    if d > -0.9 {
                        p.dens(x, y1, z, STARMETAL, d);
                    }
                }
            }
        }
    }
}
