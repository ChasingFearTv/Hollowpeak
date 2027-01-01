// Pictures of chosen weather at chosen places: HP_LOOK="town:rain,coast:clear", HP_HOUR from 0 to 1, HP_OUT a folder.
impl Play {
    pub fn weather_look() {
        let g = Play::st().g.get();
        g.R.sketch.set(false);
        g.opt.difficulty.set(0);
        g.peaceful.set(true);
        g.hud(false);
        let p = g.player.get();
        p.first.set(true);
        let env = |k: &str, or: &str| std::env::var(k).unwrap_or(or.into());
        let hour: f64 = env("HP_HOUR", "0.42").parse().unwrap();
        let out = env("HP_OUT", "build/wx/look");
        std::fs::create_dir_all(&out).unwrap();
        let mut last = String::new();
        let mut at = (0., 0., 0., 0.);
        for job in env("HP_LOOK", "town:clear,town:rain").split(',') {
            let (site, state) = job.split_once(':').unwrap();
            if site != last {
                let (x, z, up) = match site {
                    "town" => {
                        let q = Play::near_village();
                        ((q.x.get() + 8) as f64, (q.z.get() + 8) as f64, 1.)
                    }
                    "coast" | "forest" | "meadow" | "snowland" | "desert" | "cinders" => {
                        let a = Play::land(match site { "coast" => 10, "forest" => 1, "meadow" => 0, "desert" => 4, "cinders" => 25, _ => 7 });
                        (a[0], a[1], 1.)
                    }
                    _ => {
                        let s = crate::prelude::finder::Finder::nearest(&g.world.peek().gen_(), &Str::from(site), p.a.m.x(), p.a.m.z());
                        (s.x, s.z, 2.5)
                    }
                };
                Play::put(x, z);
                for _ in 0..1500 {
                    if g.world.peek().settled() {
                        break;
                    }
                    Play::step(1);
                }
                at = (x, p.a.m.y() + up, z, env("HP_YAW", "1.2").parse().unwrap());
                last = site.into();
            }
            p.yaw.set(at.3);
            p.pitch.set(-0.10);
            g.time.set(hour);
            crate::weather_live::try_out(crate::weather_live::names().iter().position(|n| *n == state), false);
            for _ in 0..env("HP_LONG", "180").parse::<i32>().unwrap() {
                Play::stand(at.0, at.1, at.2);
                g.time.set(hour);
                g.frame(1. / 20.);
                g.win.swap();
                g.win.poll();
            }
            g.R.screenshot(&rt::files::Path::real_of(&std::path::Path::new(&out).join(format!("{site}_{state}.png"))));
            println!("LOOK {site} {state} {:.0} {:.0} {:.0}", at.0, at.1, at.2);
        }
    }
}
// Matched static viewpoints. GPU is the engine's delayed Vulkan timestamp interval.
impl Play {
    pub fn weather_run() {
        use std::io::Write;
        let game = Play::st().g.get();
        let g = &game;
        g.R.sketch.set(false);
        g.opt.difficulty.set(0);
        let p = g.player.get();
        p.a.set_max(p.a.set_hp(9000.));
        let q = Play::near_village();
        let duration = std::env::var("HP_SECONDS")
            .ok()
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(60.);
        let label = std::env::var("HP_CASE").unwrap_or_else(|_| "original".into());
        match label.as_str() {
            "storm" => return crate::weather_live::oncoming(g),
            "shelter" => return crate::weather_live::shelter(g),
            "thaw" => return crate::weather_live::thaw(g),
            "pages" => return crate::weather_live::pages(g),
            _ => {}
        }
        if label == "survey" {
            crate::weather_live::survey(g);
            return;
        }
        if label == "tour" || label == "natural" {
            crate::weather_live::proof(g, label == "tour");
            return;
        }
        let mut log = std::io::BufWriter::new(
            std::fs::File::create(format!("build/wx/{label}.csv")).unwrap(),
        );
        writeln!(log, "site,run,cpu_ms,gpu_ms,frame_ms").unwrap();
        for (site, id) in [("town", -1), ("coast", 10), ("forest", 1)] {
            let (x, z) = if id < 0 {
                ((q.x.get() + 8) as f64, (q.z.get() + 8) as f64)
            } else {
                let a = Play::land(id);
                if a.is_null() {
                    println!("Missing {site}");
                    continue;
                }
                (a[0], a[1])
            };
            Play::put(x, z);
            let y = p.a.m.y() + 2.0;
            println!("SITE {site} {x} {y} {z} {}", g.world.peek().biome(x, z));
            for run in 0..3 {
                p.yaw.set(1.2);
                p.pitch.set(-0.13);
                let start = std::time::Instant::now();
                let mut photo = false;
                let warm = if label == "original" { 3. } else { 6. };
                while start.elapsed().as_secs_f64() < duration + warm {
                    Play::stand(x, y, z);
                    g.day.set(1);
                    g.time.set(0.42);
                    let n = nano_time();
                    g.frame(1. / 120.);
                    let c = nano_time();
                    Play::st().w.peek().swap();
                    Play::st().w.peek().poll();
                    let total = nano_time() - n;
                    if start.elapsed().as_secs_f64() < warm {
                        if !photo && run == 0 && start.elapsed().as_secs_f64() > warm - 1. {
                            Play::shot(&cat!("wx_", Str::from(label.as_str()), "_", s!(site)));
                            photo = true;
                        }
                        continue;
                    }
                    writeln!(
                        log,
                        "{site},{run},{:.5},{:.5},{:.5}",
                        (c - n) as f64 / 1e6,
                        g.R.gpu_ms.get(),
                        total as f64 / 1e6
                    )
                    .unwrap();
                }
                log.flush().unwrap();
            }
        }
    }
}
