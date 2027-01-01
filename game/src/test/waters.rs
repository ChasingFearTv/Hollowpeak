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
    let most = rt::text::setting_or(&s!("settle"), &s!("")).as_str().parse().unwrap_or(most); // less for a quick look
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
    /// The beds and the plants of the waters next to each other, dry and in a basin, and what happens when somebody digs, wades or stands in the rain there.
    pub fn beds() {
        Play::arena();
        let g = Play::st().g.get();
        g.mobs.clear();
        g.creative.set(true);
        g.time.set(0.42);
        let p = g.player.get();
        let f = Play::flat(p.a.m.x(), p.a.m.z());
        Play::put(f[0], f[1]);
        Play::step(10);
        let (x, y, z) = (p.a.m.x().floor() as i32, (p.a.m.y() + 0.05).floor() as i32, p.a.m.z().floor() as i32);
        let w = g.world.get();
        let bed = |m: i32| waterbeds::FIRST + m | Blocks::PLACED;
        let mut odd = 0;
        for id in (waterbeds::FIRST..=waterbeds::LAST).chain(waterbeds::SPRAY_FERN..=waterbeds::CASCADE_MOSS) {
            odd += (!Items::placeable(id) || Items::st().DEF[id].name.is_empty() || waterbeds::is(id) && Blocks::st().FACE[id].is_null()) as i32;
        }
        Play::ok(&s!("all 27 have a name, a picture and can be built with"), odd == 0);
        let kin = |id: i32| Items::drops(id, &Random::new(3), 0)[0][0];
        Play::ok(&s!("dug up they are clay, sand or stone, but what was laid stays what it is"),
            kin(waterbeds::FIRST) == Blocks::SAND && kin(waterbeds::FIRST + 12) == Blocks::CLAY && kin(bed(12)) == waterbeds::FIRST + 12);
        w.begin();
        for i in -15..=15 {
            for k in -13..=13 {
                for j in 0..14 {
                    w.set(x + i, y + j, z + k, 0, 0);
                }
                w.set(x + i, y - 1, z + k, Blocks::BR_STONE, 0);
            }
        }
        // a wall of beds, three blocks wide and high each, a basin in front of it with one plant of each kind
        for m in 0..24 {
            for i in 0..3 {
                for j in 0..3 {
                    w.set(x - 12 + m % 8 * 3 + i, y + m / 8 * 3 + j, z - 9, bed(m), 0);
                }
            }
        }
        for i in -13..=13i32 {
            for k in -7..=3 {
                let rim = i.abs() == 13 || k == -7 || k == 3;
                for j in 0..3 {
                    w.set(x + i, y + j, z + k, if rim { Blocks::GLASS | Blocks::PLACED } else { Blocks::WATER }, 0);
                }
                if !rim {
                    w.set(x + i, y - 1, z + k, bed((i + 12) / 4 + (k + 6) / 3 * 7 % 24), 0);
                }
            }
        }
        for m in 0..24 {
            let (px, pz) = (x - 11 + m % 8 * 3, z - 5 + m / 8 * 3);
            w.set(px, y, pz, Blocks::WATER | m + 1 << 8, 0);
        }
        for m in 0..3 {
            w.set(x - 2 + m * 2, y, z + 6, waterbeds::SPRAY_FERN + m, 0);
        }
        w.end();
        g.hud(false);
        g.fly.set(true);
        p.first.set(true);
        p.bag.clear();
        let r = &g.R;
        r.sketch.set(false);
        let (mut n, t) = (0, std::time::Instant::now());
        while n < 60 || !labpbr::Labs::state().1 && t.elapsed().as_secs() < 30 {
            Play::step(1);
            n += 1;
        }
        let (fx, fy, fz) = (x as f64 + 0.5, y as f64, z as f64 + 0.5);
        eye(fx, fy + 4.6, fz + 0.5, fx, fy + 4.4, fz - 9., "bed_wall");
        eye(fx - 7., fy + 1.3, fz + 2.2, fx - 5., fy + 0.7, fz - 5., "bed_plants1");
        eye(fx + 6., fy + 1.3, fz + 2.2, fx + 7., fy + 0.7, fz - 5., "bed_plants2");
        eye(fx, fy + 6.5, fz + 5., fx, fy, fz - 3., "bed_basin");
        eye(fx, fy + 1.3, fz + 8.6, fx, fy + 0.3, fz + 6., "bed_dry");
        // whoever digs the bed away takes the plant with it, and the water stays
        let (px, pz) = (x - 11, z - 5);
        g.harvest.break_at(px, y - 1, pz, &Ref::NULL, false);
        Play::ok(&s!("digging a bed away takes its plant and leaves the water"), w.get(px, y, pz) == Blocks::WATER);
        // rings
        g.fly.set(false);
        let stir = |on: bool| {
            let mut most = 0;
            for i in 0..50 {
                if on {
                    let a = i as f64 * 0.1;
                    Play::stand(fx + a.cos() * 1.5, fy + 1.9, fz - 2. + a.sin() * 1.5);
                    p.a.m.set_vx(-a.sin() * 2.);
                    p.a.m.set_vz(a.cos() * 2.);
                }
                Play::step(1);
                most = most.max(r.rings.borrow().len());
            }
            most
        };
        let (moving, _) = (stir(true), picture("bed_rings"));
        g.fly.set(true);
        Play::stand(fx, fy + 7., fz + 5.);
        for _ in 0..260 {
            Play::step(1);
        }
        Play::ok(&cat!("somebody wading leaves rings (", moving as i32, "), and the water calms down again"), moving >= 3 && r.rings.borrow().is_empty());
        g.ring(fx - 3., fy + 2.5, fz - 2., 1.);
        g.ring(fx + 2., fy + 2.5, fz - 3., 0.5);
        for _ in 0..14 {
            Play::step(1);
        }
        eye(fx, fy + 6., fz + 2., fx, fy + 2., fz - 3., "bed_calm");
        // the next day with heavy rain at this hour
        let now = g.day.get() as f64 + g.time.get();
        let wet = |k: i32| g.weather.peek().wave((now + k as f64) * 2.3, 1);
        let day = (0..400).max_by(|&a, &b| wet(a).total_cmp(&wet(b))).unwrap_or(0);
        g.day.set(g.day.get() + day);
        for _ in 0..90 {
            Play::step(1);
        }
        Play::ok(&cat!("it rains on the water (", r.rain.get() as f64, ")"), r.rain.get() > 0.2);
        picture("bed_rain");
        g.hud(true);
    }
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
        // the place finder of test copies knows them too
        for k in ["lake", "cold_lake", "river", "waterfall", "lagoon", "kelp_shelf"] {
            let at = finder::Finder::nearest(&Play::st().g.peek().world.peek().gen_(), &Str::from(k), 0., 0.);
            Play::ok(&cat!("the finder knows the way to a ", k), !at.is_null());
            if !at.is_null() {
                println!("        {k}: {:.0} {:.0} {:.0}, {:.0} blocks away", at.x, at.y, at.z, at.far);
            }
        }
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
