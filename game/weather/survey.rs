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
