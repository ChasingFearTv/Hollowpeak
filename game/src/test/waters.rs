//! Waters and materials, always from the same places: lakes, rivers, warm shallows, the shelf, the deep sea and waterfalls, from above and from
//! below, then how long a picture of each takes. Written in Rust from the start.
use super::play::Play;
use crate::prelude::*;

/// A place worth looking at: what it is, where, how deep, and the way the water or the fall points.
struct Spot {
    name: &'static str,
    x: f64,
    z: f64,
    level: f64,
    bed: f64,
    dx: f64,
    dz: f64,
}

/// Waits for the land with quick pictures, then lets the real ones find their light.
fn settle(most: i32) {
    let r = &Play::st().g.peek().R;
    r.sketch.set(true);
    for _ in 0..most {
        if Play::st().g.peek().world.peek().settled() {
            break;
        }
        Play::step(1);
    }
    r.sketch.set(false);
    Play::step(20);
}

pub(super) fn picture(name: &str) {
    let g = Play::st().g.get();
    for _ in 0..24 {
        g.frame(1e-5);
        Play::st().w.peek().swap();
        Play::st().w.peek().poll();
    }
    g.frame(Play::st().DT.get());
    let dir = rt::text::setting_or(&s!("pics"), &s!("dist/pictures/labpbr"));
    g.R.screenshot(&Path::of_parts([&dir, &cat!(rt::text::setting_or(&s!("tag"), &s!("")), name, ".png")]));
    Play::st().w.peek().swap();
    Play::st().w.peek().poll();
}

/// Stands still in the air at a place and looks at another one.
pub(super) fn eye(x: f64, y: f64, z: f64, lx: f64, ly: f64, lz: f64, name: &str) {
    for i in 0..40 {
        Play::stand(x, y - 1.6, z);
        Play::step(1);
        if i % 13 == 5 {
            Play::look(lx, ly, lz);
        }
    }
    Play::stand(x, y - 1.6, z);
    Play::step(1);
    picture(name);
}

/// The nearest place of every kind around the middle of the world.
fn find() -> Vec<Spot> {
    let w = Play::st().g.peek().world.get();
    let gen_ = w.gen_();
    let o = gen_::Col::new();
    let sea = Blocks::SEA as f64;
    let mut out: Vec<Spot> = vec![];
    let want = ["lake", "river", "lagoon", "shelf", "deep", "coldlake"];
    // close by in small steps, then far out for the sea
    'far: for (step, from, to) in [(40, 0, 60i32), (200, 12, 110)] {
    for r in from..to {
        for gz in -r..=r {
            for gx in -r..=r {
                if gx.abs().max(gz.abs()) != r {
                    continue;
                }
                let (x, z) = ((gx * step) as f64, (gz * step) as f64);
                gen_.column(x, z, &o);
                let h = o.h.get();
                // the sea has no level of its own in a column
                let wl = if o.wl.get() < 0. && o.land.get() < 0.5 && h < sea { sea - 0.12 } else { o.wl.get() };
                if wl < sea - 0.5 || o.fall.get() > 0. {
                    continue;
                }
                let (deep, flow, fresh) = (wl - h, o.fx.get().hypot(o.fz.get()), o.land.get() > 0.5 && o.near.get() > 0.);
                let kind = if fresh && flow > 0.45 && deep > 1.2 && o.ww.get() > 3.5 {
                    "river"
                } else if fresh && flow < 0.02 && deep > 2.2 && wl > sea + 1. {
                    if o.T.get() < -0.15 { "coldlake" } else { "lake" }
                } else if !fresh && (wl - sea).abs() < 0.3 && deep > 2. && deep < 5. && o.T.get() > 0.22 {
                    "lagoon"
                } else if !fresh && (wl - sea).abs() < 0.3 && deep > 7. && deep < 14. {
                    "shelf"
                } else if !fresh && (wl - sea).abs() < 0.3 && deep > 24. {
                    "deep"
                } else {
                    continue;
                };
                if !out.iter().any(|s| s.name == kind) {
                    let f = flow.max(1e-6);
                    let (dx, dz) = if flow > 0.02 { (o.fx.get() / f, o.fz.get() / f) } else { (0.8, 0.6) };
                    out.push(Spot { name: kind, x, z, level: wl, bed: h, dx, dz });
                }
                if want.iter().all(|n| out.iter().any(|s| s.name == *n)) {
                    break 'far;
                }
            }
        }
    }
    }
    // three falls: a low, a middle and a tall one
    let mut falls: Vec<[f64; 7]> = vec![];
    for r in 0..90i32 {
        for cz in -r..=r {
            for cx in -r..=r {
                if cx.abs().max(cz.abs()) != r {
                    continue;
                }
                let f = gen_.rivers.falls_near(cx * 32, cz * 32);
                for k in (0..f.len()).step_by(8) {
                    let q: [f64; 7] = std::array::from_fn(|i| f[k + i as i32] as f64);
                    if !falls.iter().any(|p| (p[0] - q[0]).abs() + (p[1] - q[1]).abs() < 1.) {
                        falls.push(q);
                    }
                }
            }
        }
        if r > 24 && falls.len() > 12 {
            break;
        }
    }
    let drop = |q: &[f64; 7]| q[5] - q[6];
    for (name, lo, hi) in [("falllow", 1.5, 5.), ("fallmid", 5., 13.), ("falltall", 13., 400.)] {
        if let Some(q) = falls.iter().find(|q| drop(q) >= lo && drop(q) < hi) {
            out.push(Spot { name, x: q[0], z: q[1], level: q[5], bed: q[6], dx: q[2], dz: q[3] });
        }
    }
    out
}

impl Play {
    pub fn waters() {
        let g = Play::st().g.get();
        g.opt.difficulty.set(0);
        g.peaceful.set(true);
        g.hud(false);
        g.R.sketch.set(false); // the real picture, not the quick one of other tests
        g.player.peek().bag.clear();
        g.fly.set(true);
        g.creative.set(true);
        g.player.peek().first.set(true);
        let only = rt::text::setting_or(&s!("only"), &s!(""));
        let fast = rt::text::setting_is(&s!("quick"));
        let spots = find();
        for s in &spots {
            println!("        {}: {:.0} {:.0}, level {:.1}, {:.1} deep, towards {:.2} {:.2}", s.name, s.x, s.z, s.level, s.level - s.bed, s.dx, s.dz);
        }
        Play::ok(&cat!("water of ", spots.len() as i32, " kinds is near"), spots.len() >= 6);
        for s in &spots {
            if !only.is_empty() && !only.split(&s!(",")).iter().any(|o| o.equals(&s!(s.name))) {
                continue;
            }
            g.time.set(0.42);
            let fall = s.name.starts_with("fall");
            Play::put(s.x, s.z);
            settle(2500);
            let y = s.level;
            let (x, z, dx, dz) = (s.x, s.z, s.dx, s.dz);
            if fall {
                let h = s.level - s.bed;
                let back = 7. + h * 0.9;
                eye(x + dx * back - dz * 3., s.bed + 2.5 + h * 0.35, z + dz * back + dx * 3., x, s.bed + h * 0.5, z, &format!("{}_front", s.name));
                eye(x - dx * 3.5 - dz * 2., y + 2.2, z - dz * 3.5 + dx * 2., x + dx * 2., y - 1., z + dz * 2., &format!("{}_lip", s.name));
                eye(x + dx * 6., s.bed - 0.8, z + dz * 6., x, s.bed - 0.2, z, &format!("{}_pool", s.name));
            } else {
                eye(x - dx * 6., y + 3.2, z - dz * 6., x + dx * 8., y - 2., z + dz * 8., &format!("{}_above", s.name));
                eye(x, y + 9., z, x + dx * 2., s.bed, z + dz * 2., &format!("{}_down", s.name));
                let mid = (y - 0.9).max(s.bed + 1.2);
                eye(x - dx * 3., mid, z - dz * 3., x + dx * 6., s.bed + 0.4, z + dz * 6., &format!("{}_below", s.name));
                if s.name == "lake" && !fast {
                    g.time.set(0.742);
                    eye(x - dx * 6., y + 3.2, z - dz * 6., x + dx * 8., y - 0.4, z + dz * 8., "lake_sunset");
                    g.time.set(0.97);
                    eye(x - dx * 6., y + 3.2, z - dz * 6., x + dx * 8., y - 0.4, z + dz * 8., "lake_night");
                    g.time.set(0.42);
                }
            }
            if !rt::text::setting_is(&s!("nopace")) {
                Play::watched(s.name, x, y, z, dx, dz);
            }
        }
    }
    /// How long pictures take with this water in view.
    fn watched(name: &str, x: f64, y: f64, z: f64, dx: f64, dz: f64) {
        for (way, h, down) in [("above", 3.2, -2.), ("below", -1.1, -1.8)] {
            for i in 0..30 {
                Play::stand(x - dx * 6., y + h - 1.6, z - dz * 6.);
                Play::step(1);
                if i == 10 {
                    Play::look(x + dx * 8., y + down, z + dz * 8.);
                }
            }
            let n = 360;
            let mut t: Vec<f64> = vec![];
            let mut gpu = 0.;
            let parts: Map<Str, f64> = Map::sorted();
            for _ in 0..n {
                Play::stand(x - dx * 6., y + h - 1.6, z - dz * 6.);
                let a = nano_time();
                Play::step(1);
                t.push((nano_time() - a) as f64 / 1e6);
                gpu += Play::st().g.peek().R.gpu_ms.get() / n as f64;
                for e in Gpu::timings().entries().iter() {
                    parts.merge(e.get_key(), e.get_value() / n as f64, |&p: &f64, &q: &f64| p + q);
                }
            }
            t.sort_by(f64::total_cmp);
            let mean = t.iter().sum::<f64>() / n as f64;
            let mut each = String::new();
            for e in parts.entries().iter() {
                each += &format!("{} {:.2}  ", e.get_key().as_str(), e.get_value());
            }
            println!("        PACE {name} {way}: {:.0} fps, mean {mean:.2} ms, 99% {:.2} ms, graphics {gpu:.2} ms: {each}", 1000. / mean, t[n * 99 / 100]);
        }
    }
}
