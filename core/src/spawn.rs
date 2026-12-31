//! Where a new hero starts: open country with a long view, near a village when possible. Gen.findSpawn does the same: change both.
use crate::build::plan::About;
use crate::cover::{FIELDS, MOOR};
use crate::exact::{cos, hypot, sin};
use crate::grove::round;
use crate::land::SEA;
use crate::world::{Col, Walker, World};

impl World {
    /// x, z, height and the way to look. north: cold open country will do as well.
    pub fn spawn(&self, m: &mut Walker, north: bool) -> [f64; 4] {
        let (mut o, mut q) = (Col::DRY, Col::DRY);
        self.column(m, 0., 0., &mut o);
        let mut best = [0., 0., o.h, 0.];
        let mut bs = -1e9;
        let mut lack = 0.;
        for r in (0..2200).step_by(60) {
            if bs > 5.2 && r > 300 && (lack == 0. || r > 1500) {
                break;
            }
            let n = (r / 40).max(1);
            for k in 0..n {
                let a = k as f64 / n as f64 * 6.2832 + r as f64;
                let (x, z) = (round(cos(a) * r as f64) as f64, round(sin(a) * r as f64) as f64);
                self.column(m, x, z, &mut o);
                let (h, bio) = (o.h, o.bio);
                let open = matches!(bio, 0 | 3 | FIELDS) || bio == 1 && o.tree < 0.3 || north && matches!(bio, 7 | 8 | MOOR);
                if h < SEA + 4. || h > SEA + 40. || o.mm > 0.01 || o.edge < 6. || !open {
                    continue;
                }
                let mut look = |x: f64, z: f64| {
                    self.column(m, x, z, &mut q);
                    q
                };
                if (look(x + 3., z).h - h).abs() + (look(x, z + 3.).h - h).abs() > 1.8 {
                    continue;
                }
                let (mut seen, mut open, mut view, mut by) = (1u32 << bio, 0, -1., 0.);
                for j in 0..12 {
                    let b = j as f64 / 12. * 6.2832;
                    let (c, s) = (cos(b), sin(b));
                    let (mut near, mut far, mut last) = (0f64, 0f64, 0);
                    for d in [90., 170., 250., 330.] {
                        let q = look(x + c * d, z + s * d);
                        near = near.max((q.h - h) / d);
                        last = q.bio;
                    }
                    seen |= 1 << last;
                    for d in [700., 1100., 1500., 1900.] {
                        let q = look(x + c * d, z + s * d);
                        if q.land > 0.9 {
                            seen |= 1 << q.bio;
                        }
                        far = far.max(q.h - h);
                    }
                    if near < 0.07 {
                        open += 1;
                    }
                    let v = far.min(110.) / 110. - near * 5.;
                    if v > view {
                        (view, by) = (v, b);
                    }
                }
                let mut sc = -r as f64 * 0.0006 + if bio == 0 || bio == FIELDS { 0.3 } else { 0. } + open as f64 * 0.16 + seen.count_ones() as f64 * 0.30 + view * 1.2;
                let cell = |v: f64| (v / self.spacing() as f64).floor() as i32;
                if let Some(t) = self.site(m, (cell(x), cell(z))) {
                    let d = hypot(t.x as f64 - x, t.z as f64 - z);
                    if d < t.radius + 25. {
                        sc -= 2.;
                    } else {
                        sc += 1.3 * (1. - d / 420.).max(0.);
                    }
                }
                let less = if self.style.realms && sc > bs { self.missing(m, x, z) } else { 0. };
                sc -= less * 2.;
                if sc <= bs {
                    continue;
                }
                // the last question, because it plans whatever stands here
                let taken = !self.chasms_near(m, x, z, 30.).is_empty() || self.door(m, x, z, 30.) || self.plans_near(m, x, z, 8., false).iter().any(|p| p.clear > 0. || matches!(p.about, About::Town(_)));
                if !taken {
                    bs = sc;
                    lack = less;
                    best = [x, z, h, by];
                }
            }
        }
        // beside a signpost of a trail that leads to a village, when there is one
        if self.style.realms && let Some(p) = self.wayside(m, best[0], best[1]) {
            return p;
        }
        best
    }
}
