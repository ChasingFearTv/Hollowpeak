//! Where a new hero starts: open country with a long view, near a village when possible. Gen.findSpawn does the same: change both.
use crate::build::plan::About;
use crate::cover::{FIELDS, MOOR};
use crate::exact::{cos, hypot, sin};
use crate::grove::round;
use crate::land::SEA;
use crate::realm::region;
use crate::world::{Col, Walker, World};
use std::sync::atomic::{AtomicUsize, Ordering};

impl World {
    /// What a place to start is worth on its own: x, z, height, worth and the way to look. None when nobody can start there.
    fn start_at(&self, m: &mut Walker, r: i32, k: i32, north: bool) -> Option<[f64; 5]> {
        let (mut o, mut q) = (Col::DRY, Col::DRY);
        let n = (r / 40).max(1);
        let a = k as f64 / n as f64 * 6.2832 + r as f64;
        let (x, z) = (round(cos(a) * r as f64) as f64, round(sin(a) * r as f64) as f64);
        self.column(m, x, z, &mut o);
        let (h, bio) = (o.h, o.bio);
        let open = matches!(bio, 0 | 3 | FIELDS) || bio == 1 && o.tree < 0.3 || north && matches!(bio, 7 | 8 | MOOR);
        if h < SEA + 4. || h > SEA + 40. || o.mm > 0.01 || o.edge < 6. || !open {
            return None;
        }
        let mut look = |x: f64, z: f64| {
            self.column(m, x, z, &mut q);
            q
        };
        if (look(x + 3., z).h - h).abs() + (look(x, z + 3.).h - h).abs() > 1.8 {
            return None;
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
        Some([x, z, h, sc, by])
    }
    /// Asks the same of many things at once and gives the answers in their order. They do not depend on who finds them.
    fn together<T: Copy + Sync, R: Clone + Send>(&self, of: &[T], ask: impl Fn(&mut Walker, T) -> R + Sync) -> Vec<R> {
        let next = AtomicUsize::new(0);
        let hands = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 12);
        let mut all = vec![None; of.len()];
        std::thread::scope(|s| {
            let work = || {
                self.walk(|m| {
                    let mut l = vec![];
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(&k) = of.get(i) else { return l };
                        l.push((i, ask(m, k)));
                    }
                })
            };
            for h in (0..hands).map(|_| s.spawn(work)).collect::<Vec<_>>() {
                for (i, a) in h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)) {
                    all[i] = Some(a);
                }
            }
        });
        all.into_iter().flatten().collect()
    }
    /// Works out what the search is going to ask for: where settlements, ruins, deep places and trails lie, then farms, lairs and wells.
    fn survey(&self) {
        let square = |r: i32| (-r..r).flat_map(move |a| (-r..r).map(move |b| (a, b)));
        self.together(&square(5).collect::<Vec<_>>(), |m, k| drop(self.site(m, k)));
        let ruins = square(2).map(|k| (0, k));
        let deep = square(3).flat_map(|k| [(1, k), (2, k)]);
        self.together(&ruins.chain(deep).collect::<Vec<_>>(), |m, (t, k)| if t == 0 { drop(self.ruin(m, k)) } else { drop(self.den(m, region::DUNGEONS + t - 1, k)) });
        self.together(&square(3).flat_map(|k| [(k, 0), (k, 1)]).collect::<Vec<_>>(), |m, (k, d)| drop(self.trail(m, k, d)));
        for t in [8, 9, 10] {
            let r = 1200 / self.cell(t) + 1;
            self.together(&square(r).collect::<Vec<_>>(), |m, k| drop(self.plan(m, t, k)));
        }
    }
    /// x, z, height and the way to look. north: cold open country will do as well.
    pub fn spawn(&self, m: &mut Walker, north: bool) -> [f64; 4] {
        if self.style.realms {
            self.survey();
        }
        let mut o = Col::DRY;
        self.column(m, 0., 0., &mut o);
        let mut best = [0., 0., o.h, 0.];
        let mut bs = -1e9;
        let mut lack = 0.;
        let (mut known, mut upto) = (std::collections::VecDeque::new(), 0);
        // open country may be several times as far away where regions are broad
        let reach = if self.style.vast { 6600 } else { 2200 };
        for r in (0..reach).step_by(60) {
            if bs > 5.2 && r > 300 && (lack == 0. || r > 1500) {
                break;
            }
            if r >= upto {
                upto = r + if r == 0 { 360 } else { 240 };
                let of: Vec<(i32, i32)> = (r..upto.min(reach)).step_by(60).flat_map(|r| (0..(r / 40).max(1)).map(move |k| (r, k))).collect();
                known.extend(self.together(&of, |m, (r, k)| self.start_at(m, r, k, north)));
            }
            for _ in 0..(r / 40).max(1) {
                let Some([x, z, h, mut sc, by]) = known.pop_front().flatten() else { continue };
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
