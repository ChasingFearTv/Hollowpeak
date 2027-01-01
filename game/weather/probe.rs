/// Opt-in native package probe. Only runs inside --check's isolated disposable world.
pub fn package_probe(g: &Ref<Game>, home: &rt::files::Path) {
    let key = |k| {
        g.win.fake(k, true);
        g.frame(0.016);
        g.win.swap();
        g.win.poll();
        g.win.fake(k, false);
    };
    let run = |frames| {
        for _ in 0..frames {
            g.win.poll();
            g.frame(0.05);
            g.win.swap();
        }
    };
    let shot = |name: &str| {
        g.R.screenshot(&home.resolve(&Str::from(name)));
    };
    let report = |name: &str| {
        LOCAL.with_borrow(|s| {
            println!(
                "weather check {name}: {:?} exposure={} {}",
                s.mode,
                s.exposure,
                s.diagnostics(g).join(" / ")
            )
        });
    };
    g.opt.difficulty.set(0);
    key(keyc::GLFW_KEY_F1 + 8);
    run(2);
    shot("settings.png");
    key(keyc::GLFW_KEY_F1 + 8);
    key(keyc::GLFW_KEY_F1 + 9);
    run(46);
    key(keyc::GLFW_KEY_F1 + 3);
    run(6);
    LOCAL.with_borrow(|s| assert!(s.paused && s.mode == Some(0)));
    key(keyc::GLFW_KEY_F1 + 3);
    for i in 0..21 {
        if i > 0 {
            key(keyc::GLFW_KEY_F1 + 1);
        }
        run(51);
        report(NAMES[i]);
        LOCAL.with_borrow(|s| assert_eq!(s.mode, Some(i)));
        shot(&format!("{i:02}-{}.png", NAMES[i]));
        if i == 7 {
            LOCAL.with_borrow(|s| assert!(s.strikes.played));
        }
        if i == 6 {
            if g.sound.on.get() {
                for k in [
                    "wxRain",
                    "wxEaves",
                    "wxGust",
                    "wxDrip",
                    "wxShower",
                    "wxThunder",
                ] {
                    assert!(g.sound.knows(&Str::lit(k)), "Missing sound {k}");
                }
                LOCAL.with_borrow(|s| assert!(s.levels[4] > 0.05));
                for k in ["wxRain", "wxShower", "wxGust"] {
                    let channel = g.sound.loops.get(&Str::lit(k));
                    assert!(channel.now.get() > 0.001, "silent channel {k}");
                    assert_eq!(
                        crate::al::al_get_sourcei(channel.src.get(), crate::alc::AL_SOURCE_STATE),
                        crate::alc::AL_PLAYING
                    );
                }
                println!(
                    "Weather bank verified in OpenAL, stereo rain, gust and shower sources playing"
                );
            } else {
                println!("OpenAL unavailable for weather probe");
            }
            let w = g.world.get();
            let (x, y, z) = (
                g.cam.x.get().floor() as i32,
                g.cam.y.get().ceil() as i32 + 3,
                g.cam.z.get().floor() as i32,
            );
            let mut original = Vec::new();
            for a in x - 3..=x + 3 {
                for b in z - 3..=z + 3 {
                    original.push((a, b, w.get(a, y, b), w.raw(a, y, b)));
                    w.set(a, y, b, Blocks::GLASS | Blocks::PLACED, 127);
                }
            }
            run(12);
            report("glass");
            LOCAL.with_borrow(|s| {
                assert_eq!(s.exposure, 0.);
                if g.sound.on.get() {
                    assert!(s.levels[1] > s.levels[0]);
                }
            });
            shot("roof.png");
            LOCAL.with_borrow(|s| {
                assert_eq!(
                    s.screen
                        .exposed(x as f64 + 0.5, (y - 2) as f64, z as f64 + 0.5, s.wind),
                    0.
                )
            });
            for (a, b, v, d) in original {
                w.set(a, y, b, v, d);
            }
            run(12);
            report("restored");
            LOCAL.with_borrow(|s| assert!(s.screen.get(x as f64, z as f64).h <= y));
        }
    }
    key(keyc::GLFW_KEY_F5);
    run(4);
    LOCAL.with_borrow(|s| assert!(s.mode.is_none() && s.preview.cells.is_empty()));
    report("natural");
    shot("natural.png");
    // F9, move up to the picker, choose a storm with flash lighting disabled.
    key(keyc::GLFW_KEY_F1 + 8);
    for _ in 0..3 {
        key(keyc::GLFW_KEY_UP);
    }
    key(keyc::GLFW_KEY_LEFT);
    for _ in 0..2 {
        key(keyc::GLFW_KEY_DOWN);
    }
    for _ in 0..8 {
        key(keyc::GLFW_KEY_RIGHT);
    }
    key(keyc::GLFW_KEY_F1 + 8);
    run(56);
    LOCAL.with_borrow(|s| {
        assert_eq!(s.mode, Some(7));
        assert!(s.strikes.played && s.strikes.flash == 0.);
        assert_eq!(panel::read(&s.settings, 2)[7], 0);
    });
    shot("no-flash.png");
    key(keyc::GLFW_KEY_F5);
    // Find an actual wet point on this world's timeline, save, and reload the
    // disposable check world. No preview values may enter the sidecar.
    let t = LOCAL.with_borrow_mut(|s| {
        let [x, _, z] = s.point;
        (1..180)
            .map(|k| k as f64 * 420. + 175. - meander(x, z) + x / 12. + z / 40.)
            .find(|&t| s.local(g.world.peek(), x, z, t).0.v[2] > 0.68)
            .unwrap()
    });
    g.day.set(1 + (t / 1200.).floor() as i32);
    g.time.set((t / 1200.).fract());
    run(15);
    let (time, wet, seed) = LOCAL.with_borrow(|s| {
        assert!(s.mode.is_none() && s.liquid > 0.3);
        (s.clock, s.display[0], s.seed)
    });
    report("save-rain");
    g.save();
    LOCAL.with_borrow(|s| assert!(!Ground::load(&s.file, seed).cells.is_empty()));
    g.open(&Str::lit("check"), 1337, false, false);
    for _ in 0..2400 {
        if g.state.get() == Game::PLAY {
            break;
        }
        run(1)
    }
    assert_eq!(g.state.get(), Game::PLAY);
    run(6);
    report("load-rain");
    LOCAL.with_borrow(|s| {
        assert_eq!(s.seed, seed);
        assert!(s.mode.is_none() && s.liquid > 0.3 && (s.clock - time).abs() < 1.);
        assert!((s.display[0] - wet).abs() < 0.08);
        assert_eq!(s.settings_values[7], 0);
        assert!(s.strikes.flash == 0.);
    });
    println!("Weather probe verified save/reload, settings, no-flash, picker and shelter");
}
