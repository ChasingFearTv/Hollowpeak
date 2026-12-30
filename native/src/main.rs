mod actor_pack;
mod audio;
mod audio_bank;
mod bag;
mod box_sweep;
mod motion_scene;
mod cloud_extent;
mod clouds;
mod capture;
mod collision;
mod creative;
mod doors;
mod draw_order;
mod fauna;
mod felling;
mod flow;
mod garden;
mod harvest;
mod home;
mod trees;
mod furniture;
mod gpu;
mod water_scene;
mod water_view;
mod paint_pack;
mod graphics;
mod texture_plan;
mod journal;
mod paths;
mod player;
mod sky;
mod smooth_contact;
mod storage;
mod stream;
mod chunk_wire;
mod java_worker;
mod survival;
mod travel;
mod timing;
mod simulation;
mod profile;
mod presentation;
mod ui_pack;
mod world;
mod world_id;
mod working_set;
mod ray;
mod world_hash;
use glam::Vec3;
use presentation::{FrameInput, Presentation};
use std::{collections::HashSet, sync::Arc, time::Instant};
use winit::{
    dpi::PhysicalSize,
    event::*,
    event_loop::{ControlFlow, EventLoop},
    keyboard::{KeyCode::*, PhysicalKey},
    window::{CursorGrabMode, Window},
};

fn direction(yaw: f32, pitch: f32) -> Vec3 {
    Vec3::new(
        yaw.sin() * pitch.cos(),
        pitch.sin(),
        -yaw.cos() * pitch.cos(),
    )
}

fn draw_frame(gpu: &mut gpu::Gpu, world: &world::World, fauna: &fauna::Fauna, game: &creative::Creative,
    presentation: &mut Presentation, input: FrameInput) -> Result<(), wgpu::SurfaceError> {
    let frame = presentation.prepare(game, world, gpu.viewport(), input);
    gpu.draw(fauna, frame)
}

fn residency_report(world: &world::World, gpu: &gpu::Gpu) -> String {
    let bytes: usize = world.chunks.values().map(|c| c.cells.capacity()*std::mem::size_of::<u16>()+c.density.capacity()).sum();
    format!("Residency: {} CPU / {} GPU chunks; CPU voxel capacity {:.1} MiB; GPU chunk mesh buffer capacity {:.1} MiB (not total RAM or VRAM)",
        world.chunks.len(),gpu.chunk_count(),bytes as f64/1048576.,gpu.chunk_mesh_capacity() as f64/1048576.)
}

/// Exit codes the launcher explains to the player: 3 for a world from another
/// version, 4 for one that is damaged, locked or unreadable.
fn cannot_open<T>(e: std::io::Error) -> T {
    eprintln!("Cannot open this world: {e}");
    std::process::exit(if e.kind() == std::io::ErrorKind::Unsupported { 3 } else { 4 });
}

fn main() {
    let mut graphics = graphics::Graphics::parse(std::env::args()).unwrap_or_else(|e| {
        eprintln!("Graphics settings: {e}"); std::process::exit(2);
    });
    if std::env::args().any(|s| s == "--check-graphics") { println!("{}", graphics.description()); return; }
    if let Err(e) = paths::initialize() {
        eprintln!("Cannot locate Hollowpeak: {e}");
        std::process::exit(1);
    }
    // Validate actual prepared model data before starting the Java worker or
    // opening a save. This is also a device-free owner validation gate.
    if std::env::args().any(|s| s == "--check-actor-packs") {
        let root = paths::root().join("target");
        match actor_pack::validate_files(&root.join("animals.hp1"), &root.join("hero.hp1"), 256 * 1024 * 1024) {
            Ok(_) => { println!("PASS: prepared HPA2 / HPH2 actor packs"); return; }
            Err(e) => { eprintln!("Invalid prepared actor packs: {e}"); std::process::exit(1); }
        }
    }
    // Check bounded UI and material data before creating a save or starting the worker.
    let root = crate::paths::root();
    let prepared = || -> std::io::Result<_> {
        let icon_data = ui_pack::read_icons(&root.join("target/icons.hp2"))?;
        let forms = creative::Forms::load()?;
        let mut materials = std::fs::File::open(root.join("target/materials.hp3"))?;
        let banks = ui_pack::materials(&mut materials)?;
        Ok((icon_data, forms, materials, banks))
    };
    let (icon_data, forms, materials, banks) = prepared().unwrap_or_else(|e| {
        eprintln!("Invalid prepared UI/material assets: {e}"); std::process::exit(1);
    });
    let (mut creative, pixels) = creative::Creative::load(&icon_data, forms).unwrap_or_else(|e| {
        eprintln!("Invalid prepared icon catalog: {e}"); std::process::exit(1);
    });
    if std::env::args().any(|s| s == "--check-ui-packs") {
        println!("PASS: prepared HPI2 / HPB1 / HPM3 packs"); return;
    }
    if let Err(e) = paint_pack::check(&root.join("target/paint.hp1")) {
        eprintln!("Paint data: {e}. Run native preparation or VALIDATE.cmd."); std::process::exit(1);
    }
    if let Err(e) = clouds::check_weather_pack(&root.join("target/clouds.hp1")) {
        eprintln!("Invalid prepared weather pack: {e}");
        std::process::exit(1);
    }
    let start = Instant::now();
    let bench = std::env::args().any(|s| s == "--bench");
    let smoke = std::env::args().any(|s| s == "--smoke");
    let smooth = std::env::args().any(|s| s == "--smooth");
    let fps = match std::env::args().find_map(|s| s.strip_prefix("--fps=").map(timing::parse_fps)).transpose() {
        Ok(value) => value.flatten(),
        Err(e) => { eprintln!("{e}"); std::process::exit(2); }
    };
    let seed = if bench {
        5
    } else {
        std::env::args()
            .find_map(|s| {
                s.strip_prefix("--seed=")
                    .map(|n| n.parse::<i32>().expect("Invalid seed"))
            })
            .unwrap_or(1337)
    };
    let mut run = (!bench && std::env::args().any(|a| a == "--survival"))
        .then(|| survival::Survival::new(seed));
    let log = if bench || smoke {
        journal::Journal::default()
    } else {
        std::fs::create_dir_all(root.join("saves")).unwrap();
        if let Some(game) = &mut run {
            let mut log = journal::Journal::load(
                &root.join("saves").join(paths::save_name(seed,true,smooth)),
                seed,
                Some(game.encode()),
            )
            .unwrap_or_else(cannot_open);
            game.restore(log.state.unwrap()).expect("Invalid survival save; preserve it for recovery");
            if let Some(w) = log.worn {
                game.worn = w;
            }
            game.containers = std::mem::take(&mut log.containers);
            game.validate_equipment_and_containers().expect("Invalid equipment or container save; preserve it for recovery");
            game.resume_ovens();
            log
        } else {
            journal::Journal::open(&root.join("saves").join(paths::save_name(seed,false,smooth)), seed)
                .unwrap_or_else(cannot_open)
        }
    };
    let (mut stream, mut world) =
        stream::Stream::start(seed, bench, log).expect("Run native/prepare.ps1 with Java 25");

    stream.set_radius(graphics.radius());
    println!("Graphics: {}", graphics.description());
    let events = EventLoop::new().unwrap();
    let size = if bench || (smoke && !std::env::args().any(|s| s.starts_with("--resolution="))) {
        (2560, 1440)
    } else {
        (graphics.width, graphics.height)
    };
    let attrs = Window::default_attributes()
        .with_title("Hollowpeak")
        .with_visible(false)
        .with_inner_size(PhysicalSize::new(size.0, size.1));
    #[allow(deprecated)]
    let window = Arc::new(events.create_window(attrs).unwrap());
    let (mut gpu, mut fauna) = pollster::block_on(gpu::Gpu::new(window.clone(), bench, smoke, materials, banks, pixels, graphics));
    drop(icon_data);
    let mut presentation = Presentation::new(bench);

    fauna.seed(seed);
    gpu.clouds.seed(seed);
    let resume = stream.log.travel;
    let origin = world.start;
    if let Some(s) = &mut run {
        if !smoke && !std::env::args().any(|a| a == "--mute") {
            s.audio = audio::Audio::start();
        }
        if let Some(t) = resume {
            s.travel = t;
            s.audio.mute = t.muted;
        }
        creative.selected = s.travel.slot;
        creative.survival = run;
    }
    let mesh = Instant::now();
    let spawn = resume.map_or(world.start, |t| t.eye);
    loop {
        let settled = stream.pump(&mut world, &mut gpu, spawn, true).unwrap();
        if settled || (!bench && world.chunks.len() >= 9) {
            break;
        }
    }
    if resume.is_some() {
        world.start = spawn
    } else {
        world.spawn().expect("No valid spawn");
    }
    println!(
        "{} live chunks in {:?}, eye {:?}",
        world.chunks.len(),
        mesh.elapsed(),
        world.start
    );
    let eye = world.start;
    let (mut yaw, mut pitch) = (40f32.to_radians(), -8f32.to_radians());
    if bench {
        if std::env::args().any(|s| s == "--furniture") {
            let p = eye.floor().as_ivec3();
            for (offset, id) in [(-1, 110), (0, 132), (1, 128)] {
                let cell = p + glam::ivec3(offset, -1, -3);
                for y in 1..=3 {
                    stream
                        .edit(&mut world, cell + glam::IVec3::Y * y, 0)
                        .unwrap()
                }
                stream.edit(&mut world, cell, id).unwrap();
            }
            while !stream.pump(&mut world, &mut gpu, eye, true).unwrap() {}
            assert!(gpu.furniture_count() >= 3);
            yaw = 0.;
            pitch = -0.11;
        }
        let mut draw = |gpu: &mut gpu::Gpu| {
            draw_frame(gpu, &world, &fauna, &creative, &mut presentation, FrameInput::still(eye, direction(yaw, pitch), false)).unwrap();
        };
        draw(&mut gpu);
        gpu.wait();
        println!("First frame {:?}", start.elapsed());
        for _ in 0..90 {
            draw(&mut gpu)
        }
        gpu.wait();
        let mut times = Vec::with_capacity(1200);
        let mut last = Instant::now();
        for i in 0..1200 {
            draw(&mut gpu);
            if i == 1199 {
                gpu.wait()
            }
            let now = Instant::now();
            times.push((now - last).as_secs_f64() * 1000.);
            last = now;
        }
        creative.open = std::env::args().any(|s| s == "--show-blocks");
        draw_frame(&mut gpu, &world, &fauna, &creative, &mut presentation, FrameInput::still(eye, direction(yaw, pitch), true)).unwrap();
        times.sort_by(f64::total_cmp);
        let ms = times.iter().sum::<f64>() / times.len() as f64;
        println!("Fixed view 1% low {:.1} FPS", profile::low_one_percent(&times));
        println!(
            "{:.1} FPS mean {:.3} ms p50 {:.3} p95 {:.3} p99 {:.3} p99.9 {:.3}",
            1000. / ms,
            ms,
            times[599],
            times[1139],
            times[1187],
            times[1198]
        );
        if std::env::args().any(|s| s == "--traverse") {
            let timer = Instant::now();
            let mut frames = Vec::new();
            let mut last = timer;
            let p = eye.floor().as_ivec3() - glam::IVec3::Y;
            stream.edit(&mut world, p, 80).unwrap();
            // Cross enough chunk boundaries for the selected radius, then revisit the edited chunk.
            let steps = graphics.radius() + 1;
            for n in (1..=steps).chain((0..steps).rev()) {
                let offset = n as f32 * 32.;
                let at = eye + Vec3::new(offset, 10., 0.);
                loop {
                    let done = stream.pump(&mut world, &mut gpu, at, false).unwrap();
                    draw_frame(&mut gpu, &world, &fauna, &creative, &mut presentation, FrameInput::still(at, direction(yaw, pitch), false)).unwrap();
                    let now = Instant::now();
                    frames.push((now - last).as_secs_f64() * 1000.);
                    last = now;
                    assert!(world.chunks.len() <= graphics.chunk_limit());
                    if done {
                        break;
                    }
                }
                if n == steps {
                    assert!(!world.chunks.contains_key(&world::key(p)))
                }
            }
            gpu.wait();
            assert_eq!(world.get(p), 80);
            frames.sort_by(f64::total_cmp);
            let n = frames.len();
            println!("Traversal 1% low {:.1} FPS", profile::low_one_percent(&frames));
            println!(
                "Traversal + edit replay {:?}, frames {n}, p50 {:.3} p99 {:.3} p99.9 {:.3} max {:.3} ms",
                timer.elapsed(),
                frames[n / 2],
                frames[n * 99 / 100],
                frames[n * 999 / 1000],
                frames[n - 1]
            );
        }
        println!("{}", residency_report(&world,&gpu));
        stream.report_working_set();
        return;
    }
    let viewport = || {
        let s = window.inner_size();
        glam::vec2(s.width as f32, s.height as f32).max(glam::Vec2::ONE)
    };
    let mut size = viewport();
    window.set_title(&format!("{} | {}", creative.title(size), graphics.description()));
    if let Some(t) = resume {
        yaw = t.yaw;
        pitch = t.pitch;
    }
    let mut gameplay_clock = simulation::GameplayClock::default();
    let mut player = match player::Player::spawn(&world) {
        Ok(p) => p,
        Err(e) => { eprintln!("Cannot spawn safely: {e}"); return; }
    };
    if smoke {
        // Exercise real spawn, creative HUD, and edit remeshing without opening a player journal.
        let p = player.eye.floor().as_ivec3() + glam::ivec3(2, 0, 0);
        stream.edit(&mut world, p, 80).unwrap();
        let pool = p + glam::ivec3(0, -1, -3);
        for x in -1..=1 {
            for z in -1..=1 {
                let q = pool + glam::ivec3(x, 0, z);
                stream.edit(&mut world, q, 30).unwrap();
                stream.edit(&mut world, q + glam::IVec3::Y, 0).unwrap();
            }
        }
        while !stream.pump(&mut world, &mut gpu, player.eye, true).unwrap() {}
        assert_eq!(world.get(p), 80);
        assert_eq!(world.get(pool), 30);
        assert!(gpu.has_water());
        if std::env::args().any(|a| a == "--water-smoke") {
            let inside = pool.as_vec3() + Vec3::splat(0.5);
            let above = inside + Vec3::Y * 1.0 + Vec3::Z * 0.25;
            assert!(world.water_at_point(inside));
            assert!(!world.water_at_point(pool.as_vec3() + Vec3::new(0.5, 0.95, 0.5)));
            assert!(!world.water_at_point(above));
            let snapshots_before = gpu.water_snapshot_count();
            draw_frame(&mut gpu, &world, &fauna, &creative, &mut presentation,
                FrameInput::still(above, (inside-above).normalize(), false)).unwrap();
            draw_frame(&mut gpu, &world, &fauna, &creative, &mut presentation,
                FrameInput::still(inside, Vec3::new(0., 0.3, -1.).normalize(), false)).unwrap();
            gpu.wait();
            let snapshots = gpu.water_snapshot_count() - snapshots_before;
            assert_eq!(snapshots > 0, gpu.water_refraction_enabled());
            println!("PASS: above/below-water rendering; scene snapshot enabled={}, copies={snapshots}", gpu.water_refraction_enabled());
        }

        if std::env::args().any(|a| a == "--graphics-smoke") {
            // Establish a small settled neighborhood, then widen and shrink
            // while an outer request is in flight.
            graphics.set_radius(2); stream.set_radius(graphics.radius());
            while !stream.pump(&mut world, &mut gpu, player.eye, true).unwrap() {}
            graphics.set_radius(3); stream.set_radius(graphics.radius());
            assert!(!stream.pump(&mut world, &mut gpu, player.eye, false).unwrap());
            graphics.set_radius(2); graphics.clouds = false; graphics.shadows = false; graphics.grass = 0;
            stream.set_radius(graphics.radius()); gpu.set_graphics(graphics);
            while !stream.pump(&mut world, &mut gpu, player.eye, true).unwrap() {}
            assert_eq!(world.chunks.len(), graphics.chunk_limit());
            assert_eq!(gpu.chunk_count(), graphics.chunk_limit());
            draw_frame(&mut gpu, &world, &fauna, &creative, &mut presentation, FrameInput::still(player.eye, direction(yaw,pitch), false)).unwrap();
            graphics.clouds = true; graphics.shadows = true; graphics.grass = 119; graphics.step_fov(10);
            gpu.set_graphics(graphics);
            draw_frame(&mut gpu, &world, &fauna, &creative, &mut presentation, FrameInput::still(player.eye, direction(yaw,pitch), false)).unwrap();
            println!("PASS: graphics extent / in-flight shrink / feature toggles");
        }
        let cast = std::env::args().any(|a| a == "--cast");
        if std::env::args().any(|a| a == "--clouds") {
            pitch = 0.42;
            for _ in 0..32 {
                draw_frame(&mut gpu, &world, &fauna, &creative, &mut presentation, FrameInput::still(player.eye, direction(yaw, pitch), false))
                    .unwrap();
            }
        }
        if cast {
            fauna
                .verify_cast(&world, player.eye, direction(yaw, 0.));
        }
        if std::env::args().any(|a| a == "--hero") {
            creative.survival.as_mut().unwrap().screen = 3;
        }
        creative.open = creative.survival.is_some() && !cast;
        draw_frame(&mut gpu, &world, &fauna, &creative, &mut presentation,
            FrameInput::still(player.eye, direction(yaw,pitch), creative.open || cast)).unwrap();
        if cast {
            let (visible, draws) = gpu.actor_draw_counts();
            assert!(visible >= 4 && draws < visible, "same-kind cast must use instanced batches");
            println!("Cast: {visible} visible creatures in {draws} mesh batches per pass");
        }
        gpu.wait();
        println!("Seed {seed} smoke passed at {:?}", player.eye);
        return;
    }
    window.set_visible(true);
    let mut keys = HashSet::new();
    let mut captured = false;
    let mut last = Instant::now();
    let mut active = true;
    let mut focused = true;
    let mut clock = timing::SimulationClock::default();
    let mut pacer = timing::FramePacer::new(fps);
    let mut profile = std::env::args().any(|s| s == "--profile").then(profile::RuntimeProfile::default);
    let interpolate = !std::env::args().any(|s| s == "--no-interpolation");
    let mut previous_eye = player.eye;
    let mut jump_latched = false;
    let mut was_simulating = false;
    let mut was_clock_running = false;
    // Target and whether it came from a bed. Streaming proceeds on redraw,
    // so a distant respawn never blocks the window event handler.
    let mut respawn: Option<(Vec3, bool)> = None;
    println!("Simulation: 60 Hz (120 Hz player substeps); frame cap: {:?}", fps);
    #[allow(deprecated)]
    events
        .run(move |event, el| match event {
            Event::DeviceEvent {
                event: DeviceEvent::MouseMotion { delta: (x, y) },
                ..
            } if captured => {
                let (gain, sign) = creative.survival.as_ref().map_or((0.002, 1.), |s| {
                    (
                        s.travel.sensitivity as f32 * 0.00021,
                        if s.travel.invert { -1. } else { 1. },
                    )
                });
                yaw = (yaw + x as f32 * gain).rem_euclid(std::f32::consts::TAU);
                pitch = (pitch - y as f32 * gain * sign).clamp(-1.56, 1.56);
            }
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    println!("Simulation ticks: {}, overload time discarded: {:.3} s", clock.ticks, clock.discarded_ns as f64 / 1e9);
                    if let Some(s) = &mut creative.survival
                        && let Err(e) = s.checkpoint(&mut stream.log, player.eye, yaw, pitch, creative.selected)
                            .and_then(|_| s.smelt(0., &mut stream.log, true)) {
                            eprintln!("Final save failed; journal preserved for recovery: {e}");
                    }
                    el.exit()
                }
                WindowEvent::Focused(true) => {
                    focused = true;
                    was_clock_running = false;
                    last = Instant::now();
                    clock.reset();
                    pacer.reset();
                    previous_eye = player.eye;
                    fauna.reset_interpolation();
                    window.request_redraw();
                }
                WindowEvent::Focused(false)
                | WindowEvent::KeyboardInput {
                    event:
                        KeyEvent {
                            physical_key: PhysicalKey::Code(Escape),
                            state: ElementState::Pressed,
                            ..
                        },
                    ..
                } => {
                    if matches!(event, WindowEvent::Focused(false)) { focused = false; }
                    was_clock_running = false;
                    fauna.reset_interpolation();
                    clock.reset();
                    jump_latched = false;
                    previous_eye = player.eye;
                    last = Instant::now();
                    let mut pause = false;
                    if let Some(s) = &mut creative.survival {
                        pause = !s.dead()
                            && (!creative.open || matches!(event, WindowEvent::Focused(false)));
                        s.cancel();
                        if pause {
                            s.screen = 1;
                        }
                    }
                    creative.open = pause;
                    keys.clear();
                    captured = false;
                    let _ = window.set_cursor_grab(CursorGrabMode::None);
                    window.set_cursor_visible(true);
                }
                WindowEvent::KeyboardInput { event, .. } => {
                    if let PhysicalKey::Code(key) = event.physical_key {
                        if event.state.is_pressed() {
                            if keys.insert(key) && !event.repeat {
                                if key == Space && !creative.open && focused { jump_latched = true; }
                                if let Some(i) = [
                                    Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8,
                                    Digit9,
                                ]
                                .iter()
                                .position(|&v| v == key)
                                {
                                    creative.selected = i
                                }
                                match key {
                                    Enter
                                        if creative
                                            .survival
                                            .as_ref()
                                            .is_some_and(|s| s.dead()) =>
                                    {
                                        if respawn.is_none() {
                                            let s = creative.survival.as_mut().unwrap();
                                            let bed = s.travel.bed;
                                            respawn = Some((bed.unwrap_or(origin), bed.is_some()));
                                            s.respawning = true;
                                            keys.clear();
                                            jump_latched = false;
                                            clock.reset();
                                            was_clock_running = false;
                                            fauna.cancel_attack();
                                        }
                                    }
                                    KeyV if !creative.open => {
                                        if let Some(s) = &mut creative.survival {
                                            s.travel.camera = (s.travel.camera + 1) % 3;
                                        }
                                    }
                                    F5 | F6 | F7 | F8 | F9 | BracketLeft | BracketRight => {
                                        match key {
                                            F5 => graphics.set_radius(graphics.radius()-1),
                                            F6 => graphics.set_radius(graphics.radius()+1),
                                            F7 => graphics.shadows = !graphics.shadows,
                                            F8 => graphics.clouds = !graphics.clouds,
                                            F9 => graphics.grass_next(),
                                            BracketLeft => graphics.step_fov(-5),
                                            BracketRight => graphics.step_fov(5),
                                            _ => unreachable!(),
                                        }
                                        stream.set_radius(graphics.radius());
                                        gpu.set_graphics(graphics);
                                        println!("Graphics: {}", graphics.description());
                                    }
                                    F11 => {
                                        let fullscreen = window.fullscreen().is_none().then_some(winit::window::Fullscreen::Borderless(None));
                                        window.set_fullscreen(fullscreen);
                                    }
                                    F10 => {
                                        if let Some(s) = &mut creative.survival {
                                            s.audio.mute = !s.audio.mute;
                                            s.message = if s.audio.mute {
                                                "Sound off"
                                            } else {
                                                "Sound on"
                                            }
                                            .into();
                                            s.notice = 2.;
                                            s.audio.sound("click");
                                        }
                                    }
                                    KeyE => {
                                        if let Some(s) = &mut creative.survival {
                                            s.cancel();
                                            s.bench = false;
                                        }
                                        creative.open = !creative.open;
                                        captured = false;
                                        keys.clear();
                                        let _ = window.set_cursor_grab(CursorGrabMode::None);
                                        window.set_cursor_visible(true);
                                    }
                                    KeyF if creative.survival.is_none()
                                        && !creative.open =>
                                    {
                                        player.toggle(&world)
                                    }
                                    KeyR if !creative.open => {
                                        creative.forms.cycle(keys.contains(&ShiftLeft))
                                    }
                                    KeyY if !creative.open => {
                                        if let Some((hit, _)) =
                                            world.pick_at(player.eye, direction(yaw, pitch), creative.reach())
                                        {
                                            creative.pick(world.get(hit))
                                        }
                                    }
                                    _ => (),
                                }
                                window.set_title(&format!("{} | {}", creative.title(size), graphics.description()));
                            }
                        } else {
                            keys.remove(&key);
                        }
                    }
                }
                WindowEvent::MouseWheel { delta, .. } => {
                    creative.scroll(match delta {
                        MouseScrollDelta::LineDelta(_, y) => y,
                        MouseScrollDelta::PixelDelta(p) => p.y as f32,
                    });
                    window.set_title(&format!("{} | {}", creative.title(size), graphics.description()));
                }
                WindowEvent::CursorMoved { position, .. } if creative.open => {
                    if creative.survival.is_some() {
                        creative.cursor = glam::vec2(position.x as f32, position.y as f32);
                        return;
                    }
                    let old = creative.hover(size);
                    creative.cursor = glam::vec2(position.x as f32, position.y as f32);
                    if old != creative.hover(size) {
                        window.set_title(&format!("{} | {}", creative.title(size), graphics.description()));
                    }
                }
                WindowEvent::MouseInput {
                    button,
                    state: ElementState::Released,
                    ..
                } => {
                    if let Some(s) = &mut creative.survival {
                        match button {
                            MouseButton::Left => s.mining = false,
                            MouseButton::Right => s.using = false,
                            _ => (),
                        }
                    }
                }
                WindowEvent::MouseInput {
                    button,
                    state: ElementState::Pressed,
                    ..
                } => {
                    if let Some(s) = &mut creative.survival {
                        if s.dead() {
                            return;
                        }
                        if creative.open {
                            s.audio.sound("click");
                            if s.screen != 0 {
                                let quit =
                                    s.menu(size, creative.cursor, button == MouseButton::Right);
                                s.checkpoint(
                                    &mut stream.log,
                                    player.eye,
                                    yaw,
                                    pitch,
                                    creative.selected,
                                )
                                .expect("Save options");
                                if quit {
                                    s.smelt(0., &mut stream.log, true).expect("Flush furnaces");
                                    el.exit();
                                } else if s.screen == 0 {
                                    creative.open = false;
                                    captured = window
                                        .set_cursor_grab(CursorGrabMode::Locked)
                                        .or_else(|_| {
                                            window.set_cursor_grab(CursorGrabMode::Confined)
                                        })
                                        .is_ok();
                                    window.set_cursor_visible(!captured);
                                }
                                return;
                            }
                            s.click(size, creative.cursor, button == MouseButton::Right);
                            s.save(&mut stream).expect("Save inventory");
                            return;
                        }
                        if captured {
                            if button == MouseButton::Left {
                                if fauna.strike(
                                    &world,
                                    s,
                                    creative.selected,
                                    player.eye,
                                    direction(yaw, pitch),
                                ) {
                                    return;
                                }
                                s.mining = true;
                                return;
                            }
                            if button == MouseButton::Right {
                                let target = world.pick_at(player.eye, direction(yaw, pitch), survival::REACH);
                                if let Some((p, _)) = target
                                    && world.get(p) == doors::DOOR
                                {
                                    if let Some((plan, open)) = doors::toggle(&world, p) {
                                        if doors::panel_clear(&world, &plan, std::iter::once(player::Player::body(player.eye)).chain(fauna.living_bounds())) {
                                            if let Err(e) = s.commit_door(&mut world, &mut stream, &plan, open) {
                                                eprintln!("Cannot save door: {e}"); el.exit();
                                            }
                                        } else {
                                            s.message = "Door blocked".into();
                                            s.notice = 3.;
                                        }
                                    }
                                    return;
                                }
                                if let Some((p, _)) = target
                                    && home::bed(world.get(p))
                                {
                                    if fauna.danger(player.eye) {
                                        s.message = "Not while enemies are near".into();
                                        s.notice = 3.;
                                        return;
                                    }
                                    s.sleep(p);
                                    s.checkpoint(
                                        &mut stream.log,
                                        player.eye,
                                        yaw,
                                        pitch,
                                        creative.selected,
                                    )
                                    .expect("Save bed");
                                    return;
                                }
                                if target.is_some_and(|(hit, _)| s.interact(hit, world.get(hit)))
                                {
                                    creative.open = true;
                                    captured = false;
                                    keys.clear();
                                    let _ = window.set_cursor_grab(CursorGrabMode::None);
                                    window.set_cursor_visible(true);
                                    return;
                                }
                                if s.put_on(creative.selected) {
                                    s.save(&mut stream).expect("Save worn gear");
                                    return;
                                }
                                s.using = true;
                            }
                        }
                    }
                    if creative.open {
                        if let Some(id) = creative.hover(size) {
                            creative.slots[creative.selected] = id;
                            creative.open = false;
                            window.set_title(&format!("{} | {}", creative.title(size), graphics.description()));
                        } else {
                            return;
                        }
                    }
                    if !captured {
                        captured = window
                            .set_cursor_grab(CursorGrabMode::Locked)
                            .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined))
                            .is_ok();
                        window.set_cursor_visible(!captured);
                    } else if let Some((hit, place)) = world.pick_at(player.eye, direction(yaw, pitch), creative.reach())
                    {
                        if button == MouseButton::Right && creative.survival.is_none()
                            && let Some((plan, _)) = doors::toggle(&world, hit)
                        {
                            if doors::panel_clear(&world, &plan, std::iter::once(player::Player::body(player.eye)).chain(fauna.living_bounds())) {
                                if let Err(e) = stream.edit_plan(&mut world, &plan, None) {
                                    eprintln!("Cannot save door: {e}"); el.exit();
                                }
                            } else {
                                window.set_title("Hollowpeak | Door blocked");
                            }
                            return;
                        }
                        if button==MouseButton::Left && creative.survival.is_none()
                            && world.word(hit).is_some_and(felling::natural) {
                            if let Some(tree)=felling::Tree::plan(&world,hit)
                                && let Err(e)=stream.edit_cells(&mut world,&tree.edits,None) {
                                eprintln!("Cannot save tree removal: {e}"); el.exit();
                            }
                            return;
                        }
                        if button == MouseButton::Left && creative.survival.is_none() {
                            if let Some(plan) = harvest::removal(&world, hit)
                                && let Err(e) = stream.edit_cells(&mut world, &plan.edits, None) {
                                eprintln!("Cannot save removal: {e}"); el.exit();
                            }
                            return;
                        }
                        let plan = match button {
                            MouseButton::Left => doors::removal(&world, hit),
                            MouseButton::Right if creative.held() != 0 => {
                                let word = creative.forms.voxel(creative.held(), player.eye,
                                    direction(yaw, pitch), hit, place);
                                doors::placement(&world, place, word, |p| player.overlaps(p))
                            }
                            _ => return,
                        };
                        let Some(plan) = plan else { return; };
                        let result = if let Some(s) = &mut creative.survival {
                            s.place(creative.selected, &plan, &mut world, &mut stream)
                        } else {
                            stream.edit_plan(&mut world, &plan, None)
                        };
                        if let Err(e) = result {
                            eprintln!("Cannot save block edit: {e}");
                            el.exit()
                        }
                    }
                }
                WindowEvent::Resized(s) => {
                    size = glam::vec2(s.width as f32, s.height as f32).max(glam::Vec2::ONE);
                    active = s.width > 0 && s.height > 0;
                    was_clock_running = false;
                    last = Instant::now();
                    clock.reset();
                    pacer.reset();
                    previous_eye = player.eye;
                    fauna.reset_interpolation();
                    jump_latched = false;
                    if active {
                        gpu.resize(s.width, s.height)
                    }
                }
                WindowEvent::RedrawRequested if active => {
                    let now = Instant::now();
                    let elapsed = now.saturating_duration_since(last);
                    last = now;
                    let axis = |a, b| (keys.contains(&a) as i32 - keys.contains(&b) as i32) as f32;
                    let forward = direction(yaw, 0.);
                    let horizontal = forward * axis(KeyW, KeyS) + forward.cross(Vec3::Y) * axis(KeyD, KeyA);
                    let stream_start = profile.as_ref().map(|_| Instant::now());
                    let center = respawn.map_or(player.eye, |(target, _)| target);
                    let settled = match stream.pump(&mut world, &mut gpu, center, false) {
                        Ok(settled) => settled,
                        Err(e) => { eprintln!("Streaming failed: {e}"); el.exit(); return; }
                    };
                    if settled && let Some((target, bed)) = respawn {
                        world.start = target;
                        let next = if bed { player::Player::spawn(&world) }
                            else { world.spawn().and_then(|_| player::Player::spawn(&world)) };
                        match next {
                            Ok(next) => {
                                let s = creative.survival.as_mut().unwrap();
                                if let Err(e) = s.finish_respawn(&mut stream.log, next.eye, yaw, pitch, creative.selected) {
                                    eprintln!("Respawn persistence failed: {e}"); el.exit(); return;
                                }
                                player = next;
                                previous_eye = player.eye;
                                respawn = None;
                                creative.open = false;
                                gpu.clouds.prev = glam::Mat4::ZERO;
                                fauna.cancel_attack();
                                keys.clear();
                                jump_latched = false;
                                clock.reset();
                                was_clock_running = false;
                                last = Instant::now();
                            }
                            Err(e) if bed => {
                                eprintln!("Bed respawn unavailable, loading origin: {e}");
                                respawn = Some((origin, false));
                            }
                            Err(e) => { eprintln!("No safe respawn: {e}"); el.exit(); return; }
                        }
                    }
                    if let (Some(p), Some(start)) = (&mut profile, stream_start) {
                        p.stream.add(start.elapsed());
                        if focused && was_clock_running { p.frame.add(elapsed); }
                    }
                    let sim_start = profile.as_ref().map(|_| Instant::now());
                    let simulating = focused && respawn.is_none() && !creative.open
                        && !creative.survival.as_ref().is_some_and(|s| s.dead());
                    // Preserve existing inventory-open furnace behavior; explicit pause
                    // menus and focus loss stop both clocks, not just rendering.
                    let furnaces = focused && respawn.is_none() && creative.survival.as_ref().is_some_and(|s| s.screen == 0);
                    if simulating != was_simulating {
                        was_clock_running = false;
                        clock.reset();
                        previous_eye = player.eye;
                        fauna.reset_interpolation();
                        if !simulating { jump_latched = false; }
                        was_simulating = simulating;
                    }
                    let running = simulating || furnaces;
                    let admitted = if running && was_clock_running { elapsed } else { std::time::Duration::ZERO };
                    was_clock_running = running;
                    let batch = if running {
                        clock.advance(admitted)
                    } else {
                        clock.reset();
                        timing::StepBatch { steps: 0, alpha: 1.0 }
                    };
                    let result: std::io::Result<()> = (|| {
                        for _ in 0..batch.steps {
                            let dt = timing::TICK_SECONDS;
                            if let Some(s) = &mut creative.survival && furnaces {
                                s.smelt(dt, &mut stream.log, false)?;
                            }
                            if !simulating || creative.survival.as_ref().is_some_and(|s| s.dead()) { continue; }
                            let tapped = std::mem::take(&mut jump_latched);
                            let up = keys.contains(&Space) || tapped;
                            let down = keys.contains(&if player.fly { ShiftLeft } else { ControlLeft });
                            let sprint = keys.contains(&ShiftLeft) && !keys.contains(&ControlLeft)
                                && horizontal.length_squared() > 0.;
                            previous_eye = player.eye;
                            let slot = creative.selected;
                            gameplay_clock.step(simulation::StepContext {
                                world: &mut world, stream: &mut stream, player: &mut player,
                                fauna: &mut fauna, survival: creative.survival.as_mut(),
                            }, simulation::Controls {
                                horizontal, up, down, sprint, crouch: keys.contains(&ControlLeft),
                                direction: direction(yaw, pitch), yaw, pitch, slot,
                            })?;
                        }
                        Ok(())
                    })();
                    if let Err(e) = result {
                        eprintln!("Simulation/persistence failed; stop to preserve saves: {e}");
                        el.exit();
                        return;
                    }
                    if let (Some(p), Some(start)) = (&mut profile, sim_start) { p.simulation.add(start.elapsed()); }
                    let alpha = if interpolate && simulating && !creative.survival.as_ref().is_some_and(|s| s.dead()) { batch.alpha } else { 1. };
                    let rendered_eye = previous_eye.lerp(player.eye, alpha);
                    let draw_start = profile.as_ref().map(|_| Instant::now());
                    let drawn = draw_frame(&mut gpu, &world, &fauna, &creative, &mut presentation, FrameInput { authoritative_eye: player.eye, rendered_eye, direction: direction(yaw,pitch), alpha, capture: false });
                    if let (Some(p), Some(start)) = (&mut profile, draw_start) { p.draw.add(start.elapsed()); }
                    pacer.rendered(now, Instant::now());
                    match drawn {
                        Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                            let s = window.inner_size();
                            gpu.resize(s.width, s.height)
                        }
                        Err(wgpu::SurfaceError::Timeout) | Ok(()) => (),
                        Err(e) => {
                            eprintln!("{e}");
                            el.exit()
                        }
                    }
                }
                _ => (),
            },
            Event::LoopExiting => {
                if let Err(e)=stream.log.save_garden(){eprintln!("Sapling timers: {e}");}
                if let Some(p) = &profile {
                    let mut report = p.report();
                    report.push_str(&stream.log.durability_report());
                    report.push_str(&stream.profile_report());
                    report.push_str(&format!("{}\n{}\n",graphics.description(),residency_report(&world,&gpu)));
                    report.push_str(&format!("Scheduled simulation ticks: {} / overload discarded {:.3} s\n", clock.ticks, clock.discarded_ns as f64 / 1e9));
                    let path = crate::paths::root().join("target/runtime-profile.txt");
                    if let Err(e) = std::fs::write(&path, &report) { eprintln!("Cannot save CPU profile: {e}"); }
                    println!("{report}");
                }
            }
            Event::AboutToWait => {
                if active && focused {
                    let now = Instant::now();
                    if pacer.due(now) {
                        window.request_redraw();
                        el.set_control_flow(ControlFlow::Wait);
                    } else if let Some(deadline) = pacer.deadline() {
                        el.set_control_flow(ControlFlow::WaitUntil(deadline));
                    }
                } else { el.set_control_flow(ControlFlow::Wait); }
            }
            _ => (),
        })
        .unwrap();
}
