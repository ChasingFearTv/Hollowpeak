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
        assert_eq!(panel::read(&s.settings)[7], 0);
    });
    shot("no-flash.png");
    key(keyc::GLFW_KEY_F5);
    saves(g, home);
    println!("Weather probe verified settings, no-flash, picker and shelter");
}
/// What a place looks like: hour of the forecast, rain, snowfall, then wet, snow, pools on average and of every column.
struct Seen {
    clock: f64,
    falls: [f64; 2],
    mean: [f64; 3],
    film: HashMap<(i32, i32, i32), Film>,
}
fn seen() -> Seen {
    LOCAL.with_borrow(|s| {
        assert!(s.mode.is_none(), "a preview is on");
        Seen { clock: s.clock, falls: [s.liquid, s.ice], mean: s.display, film: s.natural.cells.clone() }
    })
}
fn frames(g: &Game, n: i32) {
    for _ in 0..n {
        g.win.poll();
        g.frame(0.05);
        g.win.swap();
    }
}
fn reopen(g: &Ref<Game>, name: &str) {
    g.open(&Str::from(name), 1337, false, false);
    for _ in 0..4800 {
        if g.state.get() == Game::PLAY {
            break;
        }
        frames(g, 1)
    }
    assert_eq!(g.state.get(), Game::PLAY);
}
/// The same columns before and after. Both lived through the seconds in between, so the older one may only have moved on a little.
fn alike(what: &str, was: &Seen, now: &Seen) {
    let gone = now.clock - was.clock;
    assert!((0. ..20.).contains(&gone), "{what}: the clock went from {} to {}", was.clock, now.clock);
    let mut most: f64 = 0.;
    let mut both = 0;
    for (k, a) in &was.film {
        if let Some(b) = now.film.get(k) {
            both += 1;
            most = most.max((a.wet - b.wet).abs()).max((a.snow - b.snow).abs()).max((a.pool - b.pool).abs());
        }
    }
    println!("weather saved {what}: {gone:.2}s later, {both} columns, {most:.4} apart at most, wet {:.3} {:.3}, snow {:.3} {:.3}, pools {:.3} {:.3}, falling {:.2}/{:.2} and {:.2}/{:.2}",
        was.mean[0], now.mean[0], was.mean[1], now.mean[1], was.mean[2], now.mean[2], was.falls[0], was.falls[1], now.falls[0], now.falls[1]);
    assert!(both > 1500, "{what}: only {both} columns came back");
    // rain wets by 0.045 of what is still dry a second, snow and sun are slower
    assert!(most < 0.02 + 0.045 * gone, "{what}: {most} apart");
    for i in 0..2 {
        assert!((was.falls[i] - now.falls[i]).abs() < 0.15, "{what}: other weather");
    }
}
/// Saves in the middle of rain, of snow, and while snow melts. Every world is opened again at once, and once more by `-DweatherProbe=again`, a second start of the program.
fn saves(g: &Ref<Game>, home: &rt::files::Path) {
    let mut told = String::new();
    for what in ["rain", "snow", "melt"] {
        let (x, z, t) = LOCAL.with_borrow_mut(|s| moment(s, g.world.peek(), what)).unwrap_or_else(|| panic!("no {what} near"));
        let m = &g.player.peek().a.m;
        g.day.set(1 + (t / 1200.).floor() as i32);
        g.time.set((t / 1200.).fract());
        let y = { let c = gen_::Col::new(); g.world.peek().main.column(x, z, &c); c.h.get() };
        for i in 0..2400 {
            let ready = g.world.peek().ready(x, z);
            let floor = if ready { g.world.peek().floor(x, y + 12., z) } else { 0. };
            m.set_x(x);
            m.set_y(if floor > 0. { floor + 0.05 } else { y + 2. });
            m.set_z(z);
            m.set_vx(m.set_vy(m.set_vz(0.)));
            m.set_fell(0.);
            g.time.set((t / 1200.).fract());
            g.day.set(1 + (t / 1200.).floor() as i32);
            frames(g, 1);
            if ready && i > 60 && g.world.peek().settled() {
                break;
            }
        }
        frames(g, 20);
        let was = seen();
        println!("weather check save {what}: {}", LOCAL.with_borrow(|s| s.diagnostics(g).join(" / ")));
        match what {
            "rain" => assert!(was.falls[0] > 0.3 && was.mean[0] > 0.3, "no rain"),
            "snow" => assert!(was.falls[1] > 0.3 && was.mean[1] > 0.2, "no snow"),
            _ => assert!(was.mean[1] > 0.05 && was.mean[0] > 0.05 && LOCAL.with_borrow(|s| s.temp) > 0., "nothing melts"),
        }
        g.R.screenshot(&home.resolve(&Str::from(format!("save-{what}.png"))));
        g.save();
        // every world stays as it was saved here, for the second start
        let folder = g.saves().real().to_path_buf();
        let copy = folder.join(format!("check-{what}"));
        let _ = std::fs::remove_dir_all(&copy);
        copied(&folder.join(g.name.get().as_str()), &copy);
        told += &format!("{what} {} {} {} {} {}\n", was.clock, was.falls[0], was.falls[1], x, z);
        LOCAL.with_borrow(|s| s.natural.store(&home.real().join(format!("expected-{what}.dat")), s.seed, s.clock)).unwrap();
        reopen(g, "check");
        frames(g, 6);
        let now = seen();
        alike(&format!("{what}, opened again"), &was, &now);
        LOCAL.with_borrow(|s| assert!(s.settings_values[7] == 0 && s.strikes.flash == 0. && s.strikes.caption == 0.));
        g.R.screenshot(&home.resolve(&Str::from(format!("load-{what}.png"))));
    }
    std::fs::write(home.real().join("expected.txt"), told).unwrap();
}
fn copied(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for f in std::fs::read_dir(from).unwrap().flatten() {
        if f.path().is_dir() { copied(&f.path(), &to.join(f.file_name())) } else { std::fs::copy(f.path(), to.join(f.file_name())).map(|_| ()).unwrap() }
    }
}
/// The second start: a new program opens what the first one saved.
pub fn package_again(g: &Ref<Game>, home: &rt::files::Path) {
    for line in std::fs::read_to_string(home.real().join("expected.txt")).expect("run weatherProbe=true first").lines() {
        let v: Vec<&str> = line.split(' ').collect();
        let n = |i: usize| v[i].parse::<f64>().unwrap();
        reopen(g, &format!("check-{}", v[0]));
        frames(g, 6);
        let film = Ground::load(&home.real().join(format!("expected-{}.dat", v[0])), 1337).cells;
        let now = seen();
        let mut mean = [0.; 3];
        for (i, f) in [|m: &Film| m.wet, |m: &Film| m.snow, |m: &Film| m.pool].into_iter().enumerate() {
            mean[i] = film.values().map(f).sum::<f64>() / film.len() as f64;
        }
        alike(&format!("{}, new start", v[0]), &Seen { clock: n(1), falls: [n(2), n(3)], mean, film }, &now);
        LOCAL.with_borrow(|s| assert_eq!(s.settings_values[7], 0, "the lightning setting was forgotten"));
        g.R.screenshot(&home.resolve(&Str::from(format!("again-{}.png", v[0]))));
    }
    println!("Weather probe verified rain, snow and melting after a new start");
}
/// A place on open land near the start and a moment of this world's own forecast with the weather asked for.
fn moment(s: &mut Weather, w: &World, what: &str) -> Option<(f64, f64, f64)> {
    let (cx, cz) = ((s.point[0] / 128.).floor() as i32, (s.point[2] / 128.).floor() as i32);
    s.point[1] = 120.;
    for r in 0..28i32 {
        for i in -r..=r {
            for j in (-r..=r).filter(|j| i.abs().max(j.abs()) == r) {
                let (x, z) = ((cx + i) as f64 * 128. + 0.5, (cz + j) as f64 * 128. + 0.5);
                let col = gen_::Col::new();
                w.main.column(x, z, &col);
                let h = col.h.get();
                if h < 117. || h > 175. || col.land.get() < 0.95 {
                    continue;
                }
                for k in 4..60 {
                    let at = k as f64 * 105.;
                    let (f, _, base, _) = s.local(w, x, z, at);
                    let deg = base - 0.055 * (h - 114.) + 3. * noon(at);
                    let good = match what {
                        "rain" => f.v[2] > 0.6 && deg > 4.,
                        "snow" => f.v[2] > 0.5 && deg < -2.5,
                        _ => f.v[2] < 0.05 && deg > 0.4 && deg < 6.,
                    };
                    if !good {
                        continue;
                    }
                    s.land.clear();
                    let film = s.soak(w, (cx + i, cz + j), at).1[0];
                    s.land.clear();
                    if what == "rain" && film.wet > 0.4 || what == "snow" && film.snow > 0.3 || what == "melt" && film.snow > 0.15 && film.wet > 0.1 {
                        return Some((x, z, at));
                    }
                }
            }
        }
    }
    None
}
