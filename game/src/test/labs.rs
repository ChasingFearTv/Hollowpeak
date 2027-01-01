//! Materials from close by: metals, polished and rough stone, glow, ice against the sun and glass, dry and in the rain, by day and at night.
use super::play::Play;
use super::waters::{eye, picture};
use crate::prelude::*;

impl Play {
    pub fn labpbr() {
        Play::arena();
        let g = Play::st().g.get();
        g.mobs.clear();
        g.creative.set(true);
        g.time.set(0.40);
        let p = g.player.get();
        let f = Play::flat(p.a.m.x(), p.a.m.z());
        Play::put(f[0], f[1]);
        Play::step(10);
        let (x, y, z) = (p.a.m.x().floor() as i32, (p.a.m.y() + 0.05).floor() as i32, p.a.m.z().floor() as i32);
        let w = g.world.get();
        let id = |n: &str| Blocks::form(Library::of(&Str::from(n)), 0);
        let floor = ["lane_cobblestone", "market_herringbone", "midnight_marble", "weathered_oak", "red_badlands_clay", "polished_granite"];
        let wall = ["riveted_steel", "diamond_tread", "oxidized_copper", "gilded_trim", "gold_inlaid_stone", "bronze_grate", "service_panel", "signal_lights", "runic_tiles", "rose_marble", "fieldstone", "blue_glazed_roof"];
        w.begin();
        for i in -14..=14 {
            for k in -12..=12 {
                for j in 0..14 {
                    w.set(x + i, y + j, z + k, 0, 0);
                }
                w.set(x + i, y - 1, z + k, id(floor[((i + 14) / 5).clamp(0, 5) as usize]), 0);
            }
        }
        for (m, n) in wall.iter().enumerate() {
            for i in 0..2 {
                for j in 0..2 {
                    w.set(x - 12 + m as i32 * 2 + i, y + j, z - 6, id(n), 0);
                    w.set(x - 12 + m as i32 * 2 + i, y + j + 2, z - 6, id(wall[(m + 5) % 12]), 0);
                }
            }
        }
        for (m, v) in [id("frostveil_ice"), id("fractured_ice"), id("blue_ice_crystals"), Blocks::ICE, Blocks::SNOW, id("compressed_snow"), id("shelf_fungus")].into_iter().enumerate() {
            for j in 0..2 {
                w.set(x - 9 + m as i32 * 3, y + j, z + 7, if v < 256 { v | Blocks::PLACED } else { v }, 0);
            }
        }
        w.end();
        g.hud(false);
        g.opt.first.set(true);
        p.first.set(true);
        p.bag.clear();
        let r = &g.R;
        r.sketch.set(false);
        let (mut n, t) = (0, std::time::Instant::now());
        while n < 60 || !labpbr::Labs::state().1 && t.elapsed().as_secs() < 40 {
            Play::step(1);
            n += 1;
        }
        Play::ok(&cat!("materials close by are in full size after ", n, " pictures, ", t.elapsed().as_millis() as i64, " ms"), labpbr::Labs::state().1);
        let (fx, fy, fz) = (x as f64 + 0.5, y as f64, z as f64 + 0.5);
        let soak = |v: f32| {
            r.wet.set(v);
            r.puddles.set(v);
        };
        let only = rt::text::setting_or(&s!("only"), &s!("metal,wet,night,ice,grate"));
        let want = |n: &str| only.as_str().split(',').any(|q| q == n);
        if want("metal") {
            eye(fx - 6.5, fy + 1.9, fz - 2.2, fx - 7.5, fy + 1.7, fz - 6., "mat_metal");
            eye(fx + 3.5, fy + 1.9, fz - 2.4, fx + 4.5, fy + 1.6, fz - 6., "mat_stone");
            eye(fx - 2., fy + 1.6, fz + 3., fx - 2.5, fy, fz - 1., "mat_floor");
            let (n, rest) = labpbr::Labs::state();
            Play::ok(&cat!("materials close by are there in full size (", n as i32, ")"), n > 20 && n <= 64);
            Play::ok(&s!("and nothing is left to load"), rest);
        }
        if want("wet") {
            eye(fx - 2., fy + 1.7, fz + 4., fx - 2.5, fy + 0.4, fz - 6., "mat_dry");
            soak(1.);
            picture("mat_wet");
            soak(1.);
            eye(fx + 2., fy + 1.7, fz + 4., fx + 4.5, fy + 0.4, fz - 6., "mat_wet2");
            soak(0.);
        }
        if want("grate") {
            eye(fx - 1., fy + 1.8, fz - 3.6, fx - 1., fy + 1.3, fz - 6., "mat_grate");
        }
        if want("ice") {
            g.time.set(0.30);
            Play::step(20);
            let s = &r.sky.sun;
            let d = ((s[0] * s[0] + s[2] * s[2]) as f64).sqrt().max(0.1);
            eye(fx - s[0] as f64 / d * 3.5, fy + 1.7, fz + 7. - s[2] as f64 / d * 3.5, fx, fy + 1., fz + 7., "mat_ice");
        }
        if want("night") {
            g.time.set(0.92);
            soak(1.);
            Play::step(20);
            soak(1.);
            eye(fx, fy + 1.7, fz + 2.5, fx + 2., fy + 1.0, fz - 6., "mat_night");
            soak(0.);
        }
        g.hud(true);
    }
}
