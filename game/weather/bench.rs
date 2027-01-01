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
