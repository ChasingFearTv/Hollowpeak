// Find six real biome centers and record natural forecasts without using a state override.
// Only the clock and observer location are scripted. Search the same weather samples seen by the renderer.
pub fn survey(g: &Ref<Game>) {
    use crate::test::play::Play;
    let w = g.world.get();
    let p = g.player.get();
    let seed = g.seed.get() as u32 as u64;
    for (bio, channel, tag) in [
        (4, 5, "desert"),
        (25, 6, "cinders"),
        (18, 7, "glade"),
        (7, 2, "tundra"),
        (6, 2, "jungle"),
        (10, 2, "shore"),
    ] {
        let a = Play::land(bio);
        if a.is_null() {
            println!("SURVEY missing {tag}");
            continue;
        }
        let (x, z) = (a[0], a[1]);
        Play::put(x, z);
        let y = p.a.m.y() + if bio == 10 { 4. } else { 7. };
        p.yaw.set(1.25);
        p.pitch.set(-0.19);
        let mut pick = (0., 0., x, z);
        // Stay close to the land fixture. Select the best local forecast for the requested effect.
        LOCAL.with_borrow_mut(|s| {
            s.point = [x, y, z];
            for dx in [-22., 0., 22.] {
                for dz in [-22., 0., 22.] {
                    let (ax, az) = (x + dx, z + dz);
                    for k in 2..120 {
                        let t = k as f64 * 420. + 175. + ax / 12. + az / 40. - meander(ax, az);
                        let day = (t / 1200.).fract();
                        if !(0.26..0.74).contains(&day) {
                            continue;
                        }
                        let f = s.local(&w, ax, az, t).0;
                        if f.v[channel] > pick.0 {
                            pick = (f.v[channel], t, ax, az)
                        }
                    }
                }
            }
        });
        let (_, t, x, z) = pick;
        // the best forecast can be 22 blocks from where the height was taken: stand on the ground there, above what is near, and look where the land is lowest
        Play::put(x, z);
        let height = |x: f64, z: f64| {
            let c = gen_::Col::new();
            w.main.column(x, z, &c);
            c.h.get()
        };
        let near = (0..49).map(|i| height(x + (i % 7 - 3) as f64 * 2., z + (i / 7 - 3) as f64 * 2.)).fold(p.a.m.y(), f64::max);
        let y = near + if bio == 10 { 9. } else { 7. };
        let rise = |k: i32| (1..12).map(|n| height(x + (k as f64 * 0.5236).sin() * n as f64 * 9., z - (k as f64 * 0.5236).cos() * n as f64 * 9.)).sum::<f64>();
        let out = (0..12).min_by(|&a, &b| rise(a).total_cmp(&rise(b))).unwrap() as f64 * 0.5236;
        let show = |t: f64, label: &str, yaw: f64| {
            p.yaw.set(yaw);
            for _ in 0..80 {
                Play::stand(x, y, z);
                g.day.set(1 + (t / 1200.).floor() as i32);
                g.time.set((t / 1200.).fract());
                g.frame(1. / 60.);
                g.win.swap();
                g.win.poll();
            }
            LOCAL.with_borrow(|s| {
                assert!(s.mode.is_none());
                println!(
                    "SURVEY {label} seed {seed} biome {} climate {} channel {:.3} {}",
                    w.biome(x, z),
                    CLIMATES[s.focus],
                    s.channels[channel],
                    s.diagnostics(g).join(" / ")
                );
            });
            Play::shot(&Str::from(format!("front_{label}").as_str()));
        };
        if bio == 10 {
            show(t - 131., "approach", out);
            show(t - 87., "arriving", out);
            show(t - 1., "overhead", out);
            show((t / 1200.).floor() * 1200. + 18., "night", out);
            show((t / 1200.).floor() * 1200. + 315., "sunrise", 1.57);
        } else {
            show(t, tag, out);
        }
    }
}
/// A real storm from afar: finds a moment of this world's own forecast at which it is dry here and pours some 600 blocks
/// away, and follows it from the same spot until it is overhead and gone.
pub fn oncoming(g: &Ref<Game>) {
    use crate::test::play::Play;
    let (w, p) = (g.world.get(), g.player.get());
    let height = |x: f64, z: f64| {
        let c = gen_::Col::new();
        w.main.column(x, z, &c);
        c.h.get().max(114.)
    };
    let (sx, sz) = (p.spawn_x.get(), p.spawn_z.get());
    // places with an open view: the land ahead stays below the eye
    let mut views = vec![];
    for i in 0..169 {
        let (x, z) = (sx + (i % 13 - 6) as f64 * 350., sz + (i / 13 - 6) as f64 * 350.);
        let y = height(x, z) + 14.;
        for k in 0..12 {
            let an = k as f64 * std::f64::consts::TAU / 12.;
            if y < 165. && (1..12).all(|n| height(x + an.sin() * n as f64 * 80., z - an.cos() * n as f64 * 80.) < y - 4. + n as f64 * 2.) {
                views.push((x, y, z, an));
            }
        }
    }
    let found = LOCAL.with_borrow_mut(|s| {
        let mut best = (0., 0., 0., (0., 0., 0.));
        for &(x, y, z, an) in &views {
            s.point = [x, y, z];
            for k in 20..700 {
                let t = k as f64 * 25.;
                if !(0.30..0.68).contains(&(t / 1200.).fract()) {
                    continue;
                }
                let here = s.local(&w, x, z, t).0.v;
                if here[2] > 0.02 || here[0] > 0.75 {
                    continue;
                }
                let rain = |s: &mut Weather, far: f64| s.local(&w, x + an.sin() * far, z - an.cos() * far, t).0.v[2];
                let v = rain(s, 640.) + 0.5 * rain(s, 960.) - 0.6 * here[0];
                // and it has to come here
                if v > best.0 && (1..12).any(|m| s.local(&w, x, z, t + m as f64 * 15.).0.v[2] > 0.5) {
                    best = (v, t, an, (x, y, z));
                }
            }
        }
        best
    });
    let (v, t, yaw, (x, y, z)) = found;
    println!("STORM strength {v:.2} at second {t} seen from {x:.0} {y:.0} {z:.0}, direction {yaw:.2}");
    assert!(v > 0.3, "no storm can be seen coming from {} places", views.len());
    Play::put(x, z);
    // HP_KEEP=<new folder>: no pictures, the world is saved at this moment with a lookout to stand on, so that a person can watch the storm come
    if std::env::var_os("HP_KEEP").is_some() {
        let ((bx, bz), by) = ((x.floor() as i32, z.floor() as i32), y.floor() as i32);
        g.creative.set(true);
        for n in 0..240 {
            if n == 180 {
                for i in 0..49 {
                    w.set(bx + i % 7 - 3, by - 1, bz + i / 7 - 3, Blocks::COBBLE | Blocks::PLACED, 127);
                }
            }
            Play::stand(bx as f64 + 0.5, by as f64 + 0.05, bz as f64 + 0.5);
            p.yaw.set(yaw);
            p.pitch.set(0.06);
            g.day.set(1 + (t / 1200.).floor() as i32);
            g.time.set((t / 1200.).fract());
            g.frame(1. / 60.);
            g.win.swap();
            g.win.poll();
        }
        g.save();
        // the test removes its own worlds at the end
        let to = std::path::PathBuf::from(std::env::var_os("HP_KEEP").unwrap());
        copied(&g.saves().real().join(g.name.get().as_str()), &to);
        println!("STORM world saved");
        Play::shot(&Str::from("storm_world"));
        return;
    }
    for (after, label) in [(0., "far"), (30., "nearer"), (60., "near"), (100., "here"), (150., "over"), (330., "after")] {
        let t = t + after;
        p.yaw.set(yaw);
        p.pitch.set(0.06);
        for _ in 0..90 {
            Play::stand(x, y, z);
            g.day.set(1 + (t / 1200.).floor() as i32);
            g.time.set((t / 1200.).fract());
            g.frame(1. / 60.);
            g.win.swap();
            g.win.poll();
        }
        LOCAL.with_borrow_mut(|s| {
            assert!(s.mode.is_none());
            let far = s.local(&w, x + yaw.sin() * 640., z - yaw.cos() * 640., t).0.v[2];
            println!("STORM {label} +{after}s: here {:.2}, 640 blocks ahead {far:.2} / {}", s.channels[2], s.diagnostics(g).join(" / "));
        });
        Play::shot(&Str::from(format!("storm_{label}").as_str()));
    }
}
fn still(g: &Ref<Game>, at: [f64; 3], n: i32) {
    for _ in 0..n {
        crate::test::play::Play::stand(at[0], at[1], at[2]);
        g.frame(1. / 20.);
        g.win.swap();
        g.win.poll();
    }
}
/// Steady rain in the open, in a house of two floors with a window, under a bridge and in a cave: what is dry, and what is heard.
pub fn shelter(g: &Ref<Game>) {
    use crate::test::play::Play;
    let (w, p) = (g.world.get(), g.player.get());
    p.first.set(true);
    g.peaceful.set(true);
    let a = Play::land(0);
    Play::put(a[0], a[1]);
    let (x, z) = (a[0].floor() as i32, a[1].floor() as i32);
    let top = |r: i32| (-r..=r).flat_map(|i| (-r..=r).map(move |j| (i, j))).map(|(i, j)| { let c = gen_::Col::new(); w.main.column((x + i) as f64 + 0.5, (z + j) as f64 + 0.5, &c); c.h.get().ceil() as i32 }).max().unwrap();
    let y = top(5) + 1;
    let at = [x as f64 + 0.5, y as f64 + 1.05, z as f64 + 0.5];
    g.time.set(0.45);
    try_out(Some(6), false);
    let set = |i: i32, h: i32, j: i32, v: i32| w.set(x + i, y + h, z + j, v | Blocks::PLACED, 127);
    // levels: rain outside, rain on a roof, wind, drips, shower
    let mut all: Vec<(&str, f64, [f64; 5], f64)> = vec![];
    let mut look = |name: &'static str, at: [f64; 3], yaw: f64, pitch: f64, n: i32| {
        p.yaw.set(yaw);
        p.pitch.set(pitch);
        still(g, at, n);
        LOCAL.with_borrow(|s| {
            // as the shader sees it: what lies under a roof has no film
            let (cx, cz) = (at[0].floor() as i32, at[2].floor() as i32);
            let h = s.screen.get(at[0], at[2]).h;
            let wet = if h as f64 > at[1] + 1.2 { 0. } else { s.preview.cells.get(&(cx, cz, h)).map_or(-1., |m| m.wet) };
            println!("SHELTER {name}: exposure {:.2}, cave {:.2}, floor wet {wet:.2}, rain {:.3}, on the roof {:.3}, wind {:.3}, drips {:.3}, shower {:.3}", s.exposure, g.cave_now.get(), s.levels[0], s.levels[1], s.levels[2], s.levels[3], s.levels[4]);
            all.push((name, s.exposure, s.levels, wet));
        });
        Play::shot(&Str::from(format!("shelter_{name}").as_str()));
    };
    // a floor in the open
    for i in -4..=4 { for j in -4..=4 { for h in 0..9 { set(i, h, j, if h == 0 { Blocks::STONE } else { 0 }); } } }
    look("open", at, 0.6, -0.1, 400);
    // walls with a window to the north, an upper floor and a roof
    for i in -4i32..=4 { for j in -4i32..=4 {
        for h in 1..8 { if i.abs() == 4 || j.abs() == 4 { set(i, h, j, if j == -4 && i.abs() < 3 && (h == 2 || h == 1) { Blocks::GLASS } else { Blocks::STONE }); } }
        set(i, 4, j, Blocks::STONE);
        set(i, 8, j, Blocks::STONE);
    } }
    look("house", at, 0., -0.08, 500);
    look("upstairs", [at[0], at[1] + 4., at[2]], 0., -0.3, 60);
    // the roof comes off: rain falls in on the upper floor
    for i in -3..=3 { for j in -3..=3 { set(i, 8, j, 0); } }
    look("unroofed", [at[0], at[1] + 4., at[2]], 0., -0.3, 400);
    // nothing but a bridge five wide
    for i in -4i32..=4 { for j in -4i32..=4 { for h in 1..9 { set(i, h, j, if h == 5 && i.abs() < 3 { Blocks::STONE } else { 0 }); } } }
    look("bridge", at, 1.57, -0.1, 400);
    let c = Play::hollow();
    if !c.is_null() {
        for _ in 0..600 {
            still(g, [c[0], c[1] + 0.1, c[2]], 1);
            if w.ready(c[0], c[2]) && w.settled() { break; }
        }
        look("cave", [c[0], c[1] + 0.1, c[2]], 0.6, -0.1, 300);
    }
    try_out(None, false);
    let of = |n: &str| *all.iter().find(|v| v.0 == n).unwrap();
    let ok = |what: &str, v: bool| Play::ok(&Str::from(what), v);
    ok("the open is open and gets wet", of("open").1 > 0.9 && of("open").3 > 0.5);
    ok("a house keeps the rain out", of("house").1 == 0. && of("house").3 < of("open").3 * 0.7 && of("house").2[0] < 0.01);
    ok("rain is heard on the roof", !g.sound.on.get() || of("house").2[1] > 0.05);
    ok("without the roof it rains in", of("unroofed").1 > 0.5 && of("unroofed").3 > 0.4);
    ok("a bridge is a roof too", of("bridge").1 < of("open").1 * 0.6);
    ok("a cave is quiet", c.is_null() || of("cave").1 == 0. && of("cave").2.iter().sum::<f64>() < of("open").2.iter().sum::<f64>() * 0.2);
}
/// Snow that comes and goes by itself: the same place while it falls, lies deep, melts and is gone.
pub fn thaw(g: &Ref<Game>) {
    use crate::test::play::Play;
    let (w, p) = (g.world.get(), g.player.get());
    let (x, z, t0) = LOCAL.with_borrow_mut(|s| moment(s, &w, "melt")).expect("nothing melts near");
    // what the forecast leaves on open ground at this height
    let days: Vec<(f64, Film, f64)> = LOCAL.with_borrow_mut(|s| {
        s.point = [x, 120., z];
        let c = gen_::Col::new();
        w.main.column(x, z, &c);
        let mut m = Film::default();
        (-110..330).map(|k| t0 + k as f64 * 12.).filter(|t| *t > 0.).map(|t| {
            let (f, _, deg, _) = s.local(&w, x, z, t);
            m.under(12., t, &f.v, deg, c.h.get(), 1.);
            (t + 6., m, f.v[2])
        }).filter(|d| d.0 > 200.).collect()
    });
    let deep = days.iter().max_by(|a, b| a.1.snow.total_cmp(&b.1.snow)).unwrap();
    // until it is gone for the first time; later snow is another story
    let gone = days.iter().find(|d| d.0 > deep.0 && d.1.snow < deep.1.snow * 0.1).map_or(f64::MAX, |d| d.0);
    let part = |k: f64, after: bool| days.iter().filter(|d| (d.0 > deep.0) == after && d.0 <= gone).min_by(|a, b| (a.1.snow - deep.1.snow * k).abs().total_cmp(&(b.1.snow - deep.1.snow * k).abs())).copied();
    Play::put(x, z);
    let y = p.a.m.y() + 2.;
    p.yaw.set(0.6);
    p.pitch.set(-0.22);
    for _ in 0..900 { still(g, [x, y, z], 1); if w.settled() { break; } }
    let mut seen = vec![];
    for (name, d) in [("before", part(0., false)), ("falling", part(0.5, false)), ("deep", Some(*deep)), ("melting", part(0.5, true)), ("late", part(0.1, true))] {
        let Some((t, film, falls)) = d else { println!("THAW no {name}"); continue };
        g.day.set(1 + (t / 1200.).floor() as i32);
        g.time.set((t / 1200.).fract());
        still(g, [x, y, z], 40);
        LOCAL.with_borrow(|s| { assert!(s.mode.is_none()); println!("THAW {name} second {t:.0}: land {:.2}, falling {falls:.2} / {}", film.snow, s.diagnostics(g).join(" / ")); seen.push((name, s.display[1])); });
        Play::shot(&Str::from(format!("thaw_{name}").as_str()));
    }
    let of = |n: &str| seen.iter().find(|v| v.0 == n).map_or(0., |v| v.1);
    Play::ok(&Str::from("snow builds up"), of("deep") > of("falling") + 0.1 && of("falling") > of("before") - 0.02);
    Play::ok(&Str::from("and melts"), of("melting") < of("deep") - 0.1 && of("late") < of("melting"));
}
/// The weather on the game's own options page, with the mouse.
pub fn pages(g: &Ref<Game>) {
    use crate::test::play::Play;
    let old: Vec<usize> = (0..9).map(|i| option(g, i)).collect();
    g.menu.options(0);
    Play::step(20);
    let mut pick = |name: &str, i: usize, v: usize| {
        Play::on(&Str::from(name));
        Play::ok(&Str::from(name), option(g, i) == v);
    };
    for (i, label) in ["Cloud detail", "Rain and snow", "Cloud shadow detail", "Weather fog"].iter().enumerate() {
        pick(&format!("{label}: Low"), i, 0);
        pick(&format!("{label}: Ultra"), i, 3);
        pick(&format!("{label}: Auto"), i, 4);
    }
    pick("Lightning: Off", 7, 0);
    pick("Lightning: Full", 7, 2);
    pick("Lightning: Reduced", 7, 1);
    pick("Wet reflections", 4, 1 - old[4]);
    pick("Thunder captions", 8, 1 - old[8]);
    Play::ok(&Str::from("the file has them"), panel::read(&g.home.real().join("weather-v1.cfg"))[..9] == std::array::from_fn::<usize, 9, _>(|i| option(g, i)));
    Play::step(2);
    Play::shot(&Str::from("options_weather"));
    Play::on(&Str::from("Preview weather"));
    Play::step(2);
    Play::shot(&Str::from("options_list"));
    Play::on(&Str::from("Preview weather: Snow"));
    Play::ok(&Str::from("snow is tried out"), trying() == Some(16));
    Play::on(&Str::from("Preview weather"));
    Play::on(&Str::from("Preview weather: Natural"));
    Play::ok(&Str::from("and the real weather is back"), trying().is_none());
    Play::on(&Str::from("Show every weather in two minutes"));
    Play::step(3);
    Play::ok(&Str::from("the tour begins, the page closes"), trying() == Some(0) && g.menu.screen.get() != crate::prelude::menu::Menu::OPTIONS);
    try_out(None, false);
    g.menu.options(1);
    Play::step(20);
    Play::shot(&Str::from("options_sound"));
    g.menu.close();
    for (i, v) in old.iter().enumerate() { set_option(g, i, *v); }
}
