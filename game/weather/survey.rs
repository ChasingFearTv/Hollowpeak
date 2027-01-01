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
            show(t - 131., "approach", -1.88);
            show(t - 87., "arriving", -1.88);
            show(t - 1., "overhead", -1.88);
            show((t / 1200.).floor() * 1200. + 18., "night", -1.88);
            show((t / 1200.).floor() * 1200. + 315., "sunrise", 1.25);
        } else {
            show(t, tag, 1.25);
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
