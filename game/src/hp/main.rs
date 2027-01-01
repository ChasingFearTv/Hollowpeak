#[allow(unused_imports)]
use crate::prelude::*;

/// Starts the game. With "--check folder" it opens a new world in a hidden window instead, saves a picture and a log in that folder, and ends with 0 when
/// everything worked. package.sh uses this to test the finished .exe.
pub struct Main;
#[allow(dead_code)]
impl Main {
    /// Settings, saves and the log live here.
    pub fn home() -> Path {
        let h: Str = rt::text::setting(&s!("hp.home"));
        if !h.is_null() { Path::of(&h) } else { Path::of_parts([&rt::text::setting(&s!("user.home")), &s!("Saved Games"), &s!("Hollowpeak")]) }
    }
    pub fn main(args: &Arr<Str>) {
        if args.len() == 3 && args[0].equals(&s!("--finish-update")) {
            Installer::finish(args);
            return;
        }
        let args_list: List<Str> = List::of_arr(args);
        let check: bool = args.len() > 1 && args[0].equals(&s!("--check"));
        let preview: bool = args.len() > 1 && args[0].equals(&s!("--startup-check"));
        let hidden: bool = check || preview;
        let safe: bool = args_list.contains(&s!("--safe"));
        let home: Path = if hidden { Path::of(&args[1].clone()) } else { Main::home() };
        let settings: Path = home.resolve(&s!("graphics.txt"));
        let log: Path = home.resolve(&s!("log.txt"));
        Log::open(&log);
        Backend::choose(&home, &settings, safe);
        let mut w: Ref<Window> = Ref::NULL;
        let mut result: i32 = 0;
        {
            let end = attempt(|| -> Flow<()> {
                let q: Ref<Quality> = Quality::new();
                let mut g: Ref<Game> = Default::default();
                {
                    let end = attempt(|| -> Flow<()> {
                        let boot: Ref<Startup> = Startup::new();
                        let end = attempt(|| -> Flow<()> {
                            let icon: Path = Gpu::st().res.peek().resolve(&s!("icon.png"));
                            Startup::check_icon(&icon);
                            boot.begin(!hidden, &icon);
                            boot.step(5, &s!("Checking graphics hardware"));
                            let fresh: bool = !Files::exists(&settings);
                            if !safe && !fresh { q.load(&settings); }
                            if preview { (); }
                            let sized: bool = !safe && q.window_width.get() >= 640 && q.window_height.get() >= 360;
                            w = Window::new_7(&s!("Hollowpeak"), if safe { 1024 } else { 1280 }, if safe { 576 } else { 720 }, false, hidden,
                                rt::text::setting_is(&s!("gldebug")), true);
                            boot.graphics(&q, fresh, safe);
                            if hidden { q.fullscreen.set(false); }
                            w.icon(&icon);
                            let window: Ref<Window> = w.clone();
                            g = window.load(&{
                                let window = window.clone();
                                let q = q.clone();
                                let home = home.clone();
                                let boot = boot.clone();
                                fun!(move || Game::new_5(&window, &q, &home, (!check || rt::text::setting_is(&s!("weatherProbe"))) && !safe, &{
                                    let boot = boot.clone();
                                    fun!(move |a0: Option<i32>, a1: &Str| { boot.step(a0.unwrap_or_else(|| rt::shared::null()), a1); })
                                }))
                            });
                            g.temporary_settings.set(safe);
                            w.vsync(q.vsync.get() && !hidden);
                            w.poll();
                            Log::info(&Store::report());
                            if !check {
                                boot.step(89, &s!("Preparing the main menu"));
                                g.menu.to_title();
                                w.poll();
                                boot.step(96, &s!("Drawing the first frame"));
                                g.frame(1_f64 / 60.);
                                w.swap();
                                if !hidden {
                                    Installer::after_restart();
                                    Backend::started();
                                    // whoever closes the launcher now has not seen Vulkan fail
                                    boot.await_play();
                                    Backend::starting();
                                    // the window is still to come
                                }
                                if sized { w.size(q.window_width.get(), q.window_height.get()); }
                                w.reveal(q.fullscreen.get());
                                w.poll();
                                g.frame(1_f64 / 60.);
                                w.swap();
                                Log::info(&cat!("Menu ready after ", Main::age(), " ms"));
                                Backend::started();
                                if preview { g.R.screenshot(&home.resolve(&s!("title.png"))); }
                            }
                            #[allow(unreachable_code)] Flow::On
                        });
                        boot.close();
                        match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                }
                Backend::started();
                if check { result = Main::check(&g, &w, &home); } else if preview { result = if Log::st().errors.get() == 0 { 0 } else { 1 }; } else { Main::play(&g, &w); }
                g.save();
                if !safe {
                    q.save(&settings);
                    g.opt.save(&home.resolve(&s!("options.txt")));
                }
                g.sound.close();
                if !g.world.peek().is_null() { g.world.get().close(); }
                g.jobs.close();
                w.destroy();
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(t) => {
                    Log::error(&s!("the game stopped"), &t);
                    result = 1;
                    {
                        if !w.is_null() { w.destroy(); }
                    }
                    if !hidden && Backend::again(args, &settings) { std::process::exit(0); }
                    if !hidden {
                        crate::launcher::message(&cat!("Hollowpeak had to stop.\n", t, "\n\n",
                            if safe { s!("") } else { s!("Try Hollowpeak Safe Mode in the game folder.\n") }, "Details are in ", log));
                    }
                }
            }
        }
        std::process::exit(result);
    }
    pub fn play(g: &Ref<Game>, w: &Ref<Window>) {
        let mut last: i64 = nano_time();
        while !w.closing() {
            w.poll();
            let now: i64 = nano_time();
            let dt: f64 = (now - last) as f64 / 1e9;
            last = now;
            g.frame(dt);
            w.swap();
            Main::pace(now, g.R.q.frame_cap.get());
        }
    }
    /// Waits until the next frame may begin: asleep for most of it, awake for the last moment, because sleep ends late.
    pub fn pace(began: i64, most: i32) {
        if most <= 0 { return; }
        let until: i64 = began + 1000000000 / most as i64;
        {
            let mut left: i64 = Default::default();
            while ({ left = until - nano_time(); left }) > 0 {
                if left > 2500000 { std::thread::sleep(std::time::Duration::from_nanos((left - 2000000) as u64)); } else { std::hint::spin_loop(); }
            }
        }
    }
    /// Opens a world, looks around for a few seconds and takes a picture.
    pub fn check(g: &Ref<Game>, w: &Ref<Window>, home: &Path) -> i32 {
        if rt::text::setting_is(&s!("weatherProbe")) {g.opt.master.set(0.); }
        g.open(&s!("check"), 1337, false, false);
        let end: i64 = nano_time() + 150000000000;
        let mut frames: i32 = 0;
        while frames < 240 && nano_time() < end {
            w.poll();
            g.frame(1_f64 / 60.);
            w.swap();
            if g.state.get() == Game::PLAY { frames += 1; }
        }
        g.R.screenshot(&home.resolve(&s!("check.png")));
        if frames == 240 && rt::text::setting_is(&s!("weatherProbe")) { crate::weather_live::package_probe(g, home); }
        if frames == 240 && rt::text::setting_or(&s!("weatherProbe"), &s!("")).equals(&s!("again")) { crate::weather_live::package_again(g, home); }
        let ok: bool = frames == 240 && Log::st().errors.get() == 0;
        Log::info(&cat!("check ", if ok { s!("passed") } else { s!("FAILED") }, " after ", Main::age(), " ms, ", frames, " frames, ", Log::st().errors.get(),
            " errors"));
        if ok { 0 } else { 1 }
    }
    pub fn age() -> i64 { crate::hand::age() }
}

