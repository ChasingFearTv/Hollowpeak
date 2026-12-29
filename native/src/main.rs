mod audio;
mod bag;
mod clouds;
mod creative;
mod fauna;
mod furniture;
mod gpu;
mod journal;
mod player;
mod sky;
mod storage;
mod stream;
mod survival;
mod travel;
mod world;
use glam::Vec3;
use std::{collections::HashSet, sync::Arc, time::Instant};
use winit::{
    dpi::PhysicalSize,
    event::*,
    event_loop::EventLoop,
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

fn main() {
    let start = Instant::now();
    let bench = std::env::args().any(|s| s == "--bench");
    let smoke = std::env::args().any(|s| s == "--smoke");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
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
                &root.join(format!("saves/survival-{seed}.hps")),
                seed,
                Some(game.encode()),
            )
            .expect("Cannot open survival save");
            game.restore(log.state.unwrap());
            if let Some(w) = log.worn {
                game.worn = w;
            }
            game.containers = std::mem::take(&mut log.containers);
            game.resume_ovens();
            log
        } else {
            journal::Journal::open(&root.join(format!("saves/wild-{seed}.hpe")), seed)
                .expect("Cannot safely open native edit journal")
        }
    };
    let (mut stream, mut world) =
        stream::Stream::start(seed, bench, log).expect("Run native/prepare.ps1 with Java 25");
    let materials = std::fs::File::open(root.join("target/materials.hp3"))
        .expect("Run native/prepare.ps1 first");

    let events = EventLoop::new().unwrap();
    let size = if bench || smoke {
        (2560, 1440)
    } else {
        (1280, 720)
    };
    let attrs = Window::default_attributes()
        .with_title("Hollowpeak")
        .with_visible(false)
        .with_inner_size(PhysicalSize::new(size.0, size.1));
    #[allow(deprecated)]
    let window = Arc::new(events.create_window(attrs).unwrap());
    let mut gpu = pollster::block_on(gpu::Gpu::new(window.clone(), bench, smoke, materials));

    gpu.fauna.seed(seed);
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
        gpu.creative.selected = s.travel.slot;
        gpu.creative.survival = run;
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
        let draw =
            |gpu: &mut gpu::Gpu| gpu.draw(&world, eye, direction(yaw, pitch), false).unwrap();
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
        gpu.creative.open = std::env::args().any(|s| s == "--show-blocks");
        gpu.draw(&world, eye, direction(yaw, pitch), true).unwrap();
        times.sort_by(f64::total_cmp);
        let ms = times.iter().sum::<f64>() / 1200.;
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
            // Cross four chunk boundaries, fully evict the edited chunk, then revisit it.
            for offset in [32., 64., 96., 128., 96., 64., 32., 0.] {
                let at = eye + Vec3::new(offset, 10., 0.);
                loop {
                    let done = stream.pump(&mut world, &mut gpu, at, false).unwrap();
                    gpu.draw(&world, at, direction(yaw, pitch), false).unwrap();
                    let now = Instant::now();
                    frames.push((now - last).as_secs_f64() * 1000.);
                    last = now;
                    assert!(world.chunks.len() <= 49);
                    if done {
                        break;
                    }
                }
                if offset == 128. {
                    assert!(!world.chunks.contains_key(&world::key(p)))
                }
            }
            gpu.wait();
            assert_eq!(world.get(p), 80);
            frames.sort_by(f64::total_cmp);
            let n = frames.len();
            println!(
                "Traversal + edit replay {:?}, frames {n}, p50 {:.3} p99 {:.3} p99.9 {:.3} max {:.3} ms",
                timer.elapsed(),
                frames[n / 2],
                frames[n * 99 / 100],
                frames[n * 999 / 1000],
                frames[n - 1]
            );
        }
        return;
    }
    let viewport = || {
        let s = window.inner_size();
        glam::vec2(s.width as f32, s.height as f32).max(glam::Vec2::ONE)
    };
    let mut size = viewport();
    window.set_title(&gpu.creative.title(size));
    if let Some(t) = resume {
        yaw = t.yaw;
        pitch = t.pitch;
    }
    let mut autosave = 0.;
    let mut player = player::Player::spawn(&world);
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
        let cast = std::env::args().any(|a| a == "--cast");
        if std::env::args().any(|a| a == "--clouds") {
            pitch = 0.42;
            for _ in 0..32 {
                gpu.draw(&world, player.eye, direction(yaw, pitch), false)
                    .unwrap();
            }
        }
        if cast {
            gpu.fauna
                .verify_cast(&world, player.eye, direction(yaw, 0.));
        }
        if std::env::args().any(|a| a == "--hero") {
            gpu.creative.survival.as_mut().unwrap().screen = 3;
        }
        gpu.creative.open = gpu.creative.survival.is_some() && !cast;
        gpu.draw(
            &world,
            player.eye,
            direction(yaw, pitch),
            gpu.creative.open || cast,
        )
        .unwrap();
        gpu.wait();
        println!("Seed {seed} smoke passed at {:?}", player.eye);
        return;
    }
    window.set_visible(true);
    let mut keys = HashSet::new();
    let mut captured = false;
    let mut last = Instant::now();
    let mut active = true;
    #[allow(deprecated)]
    events
        .run(move |event, el| match event {
            Event::DeviceEvent {
                event: DeviceEvent::MouseMotion { delta: (x, y) },
                ..
            } if captured => {
                let (gain, sign) = gpu.creative.survival.as_ref().map_or((0.002, 1.), |s| {
                    (
                        s.travel.sensitivity as f32 * 0.00021,
                        if s.travel.invert { -1. } else { 1. },
                    )
                });
                yaw += x as f32 * gain;
                pitch = (pitch - y as f32 * gain * sign).clamp(-1.56, 1.56);
            }
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    if let Some(s) = &mut gpu.creative.survival {
                        s.checkpoint(
                            &mut stream.log,
                            player.eye,
                            yaw,
                            pitch,
                            gpu.creative.selected,
                        )
                        .expect("Save player");
                        s.smelt(0., &mut stream.log, true).expect("Flush furnaces");
                    }
                    el.exit()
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
                    let mut pause = false;
                    if let Some(s) = &mut gpu.creative.survival {
                        pause = !s.dead()
                            && (!gpu.creative.open || matches!(event, WindowEvent::Focused(false)));
                        s.cancel();
                        if pause {
                            s.screen = 1;
                        }
                    }
                    gpu.creative.open = pause;
                    keys.clear();
                    captured = false;
                    let _ = window.set_cursor_grab(CursorGrabMode::None);
                    window.set_cursor_visible(true);
                }
                WindowEvent::KeyboardInput { event, .. } => {
                    if let PhysicalKey::Code(key) = event.physical_key {
                        if event.state.is_pressed() {
                            if keys.insert(key) && !event.repeat {
                                if let Some(i) = [
                                    Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8,
                                    Digit9,
                                ]
                                .iter()
                                .position(|&v| v == key)
                                {
                                    gpu.creative.selected = i
                                }
                                match key {
                                    Enter
                                        if gpu
                                            .creative
                                            .survival
                                            .as_ref()
                                            .is_some_and(|s| s.dead()) =>
                                    {
                                        let bed =
                                            gpu.creative.survival.as_ref().unwrap().travel.bed;
                                        let spawn = bed.unwrap_or(origin);
                                        world.start = spawn;
                                        while !stream
                                            .pump(&mut world, &mut gpu, spawn, true)
                                            .unwrap()
                                        {}
                                        if bed.is_none() {
                                            world.spawn().unwrap();
                                        }
                                        player = player::Player::spawn(&world);
                                        gpu.creative.survival.as_mut().unwrap().revive();
                                    }
                                    KeyV if !gpu.creative.open => {
                                        if let Some(s) = &mut gpu.creative.survival {
                                            s.travel.camera = (s.travel.camera + 1) % 3;
                                        }
                                    }
                                    F10 => {
                                        if let Some(s) = &mut gpu.creative.survival {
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
                                        if let Some(s) = &mut gpu.creative.survival {
                                            s.cancel();
                                            s.bench = false;
                                        }
                                        gpu.creative.open = !gpu.creative.open;
                                        captured = false;
                                        keys.clear();
                                        let _ = window.set_cursor_grab(CursorGrabMode::None);
                                        window.set_cursor_visible(true);
                                    }
                                    KeyF if gpu.creative.survival.is_none()
                                        && !gpu.creative.open =>
                                    {
                                        player.toggle(&world)
                                    }
                                    KeyR if !gpu.creative.open => {
                                        gpu.creative.forms.cycle(keys.contains(&ShiftLeft))
                                    }
                                    KeyY if !gpu.creative.open => {
                                        if let Some((hit, _)) =
                                            world.pick(player.eye, direction(yaw, pitch))
                                        {
                                            gpu.creative.pick(world.get(hit))
                                        }
                                    }
                                    _ => (),
                                }
                                window.set_title(&gpu.creative.title(size));
                            }
                        } else {
                            keys.remove(&key);
                        }
                    }
                }
                WindowEvent::MouseWheel { delta, .. } => {
                    gpu.creative.scroll(match delta {
                        MouseScrollDelta::LineDelta(_, y) => y,
                        MouseScrollDelta::PixelDelta(p) => p.y as f32,
                    });
                    window.set_title(&gpu.creative.title(size));
                }
                WindowEvent::CursorMoved { position, .. } if gpu.creative.open => {
                    if gpu.creative.survival.is_some() {
                        gpu.creative.cursor = glam::vec2(position.x as f32, position.y as f32);
                        return;
                    }
                    let old = gpu.creative.hover(size);
                    gpu.creative.cursor = glam::vec2(position.x as f32, position.y as f32);
                    if old != gpu.creative.hover(size) {
                        window.set_title(&gpu.creative.title(size));
                    }
                }
                WindowEvent::MouseInput {
                    button,
                    state: ElementState::Released,
                    ..
                } => {
                    if let Some(s) = &mut gpu.creative.survival {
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
                    if let Some(s) = &mut gpu.creative.survival {
                        if s.dead() {
                            return;
                        }
                        if gpu.creative.open {
                            s.audio.sound("click");
                            if s.screen != 0 {
                                let quit =
                                    s.menu(size, gpu.creative.cursor, button == MouseButton::Right);
                                s.checkpoint(
                                    &mut stream.log,
                                    player.eye,
                                    yaw,
                                    pitch,
                                    gpu.creative.selected,
                                )
                                .expect("Save options");
                                if quit {
                                    s.smelt(0., &mut stream.log, true).expect("Flush furnaces");
                                    el.exit();
                                } else if s.screen == 0 {
                                    gpu.creative.open = false;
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
                            s.click(size, gpu.creative.cursor, button == MouseButton::Right);
                            s.save(&mut stream).expect("Save inventory");
                            return;
                        }
                        if captured {
                            if button == MouseButton::Left {
                                if gpu.fauna.strike(
                                    &world,
                                    s,
                                    gpu.creative.selected,
                                    player.eye,
                                    direction(yaw, pitch),
                                ) {
                                    return;
                                }
                                s.mining = true;
                                return;
                            }
                            if button == MouseButton::Right {
                                if let Some((p, _)) = world.pick(player.eye, direction(yaw, pitch))
                                    && world.get(p) == 111
                                {
                                    if gpu.fauna.danger(player.eye) {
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
                                        gpu.creative.selected,
                                    )
                                    .expect("Save bed");
                                    return;
                                }
                                if world
                                    .pick(player.eye, direction(yaw, pitch))
                                    .is_some_and(|(hit, _)| s.interact(hit, world.get(hit)))
                                {
                                    gpu.creative.open = true;
                                    captured = false;
                                    keys.clear();
                                    let _ = window.set_cursor_grab(CursorGrabMode::None);
                                    window.set_cursor_visible(true);
                                    return;
                                }
                                if s.put_on(gpu.creative.selected) {
                                    s.save(&mut stream).expect("Save worn gear");
                                    return;
                                }
                                s.using = true;
                            }
                        }
                    }
                    if gpu.creative.open {
                        if let Some(id) = gpu.creative.hover(size) {
                            gpu.creative.slots[gpu.creative.selected] = id;
                            gpu.creative.open = false;
                            window.set_title(&gpu.creative.title(size));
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
                    } else if let Some((hit, place)) = world.pick(player.eye, direction(yaw, pitch))
                    {
                        let (cell, id) = match button {
                            MouseButton::Left => (hit, 0),
                            MouseButton::Right
                                if gpu.creative.held() != 0
                                    && world.get(place) == 0
                                    && !player.overlaps(place) =>
                            {
                                (
                                    place,
                                    gpu.creative.forms.voxel(
                                        gpu.creative.held(),
                                        player.eye,
                                        direction(yaw, pitch),
                                        hit,
                                        place,
                                    ),
                                )
                            }
                            _ => return,
                        };
                        let result = if let Some(s) = &mut gpu.creative.survival {
                            s.place(gpu.creative.selected, cell, id, &mut world, &mut stream)
                        } else {
                            stream.edit(&mut world, cell, id)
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
                    if active {
                        gpu.resize(s.width, s.height)
                    }
                }
                WindowEvent::RedrawRequested if active => {
                    let dt = last.elapsed().as_secs_f32().min(0.05);
                    last = Instant::now();
                    let axis = |a, b| (keys.contains(&a) as i32 - keys.contains(&b) as i32) as f32;
                    let forward = direction(yaw, 0.);
                    let movement = forward * axis(KeyW, KeyS)
                        + forward.cross(Vec3::Y) * axis(KeyD, KeyA)
                        + Vec3::Y * axis(Space, if player.fly { ShiftLeft } else { ControlLeft });
                    if let Err(e) = stream.pump(&mut world, &mut gpu, player.eye, false) {
                        eprintln!("Streaming failed: {e}");
                        el.exit();
                        return;
                    }
                    if let Some(s) = &mut gpu.creative.survival
                        && s.screen == 0
                    {
                        s.smelt(dt, &mut stream.log, false).expect("Save furnaces");
                    }
                    if !gpu.creative.open
                        && !gpu.creative.survival.as_ref().is_some_and(|s| s.dead())
                    {
                        let sprint = keys.contains(&ShiftLeft)
                            && !keys.contains(&ControlLeft)
                            && (movement.x != 0. || movement.z != 0.);
                        if let Some(s) = &mut gpu.creative.survival {
                            s.travel(dt, sprint, &mut player)
                        } else {
                            player.sprint = sprint
                        }
                        let before = player.eye;
                        player.advance(&world, movement, dt);
                        gpu.fauna.hero(
                            &world,
                            player.eye,
                            (player.eye - before).with_y(0.).length() / dt.max(0.0001),
                            dt,
                        );
                        if let Some(s) = &mut gpu.creative.survival {
                            gpu.fauna.update(
                                &world,
                                s,
                                survival::Frame {
                                    dt,
                                    eye: player.eye,
                                    dir: direction(yaw, pitch),
                                    slot: gpu.creative.selected,
                                    impact: player.impact,
                                },
                                keys.contains(&ControlLeft),
                                (player.eye - before).with_y(0.).length() / dt.max(0.0001),
                                gpu.sky.day < 0.3,
                            );
                            s.tick(
                                &mut world,
                                &mut stream,
                                survival::Frame {
                                    dt,
                                    eye: player.eye,
                                    dir: direction(yaw, pitch),
                                    slot: gpu.creative.selected,
                                    impact: player.impact,
                                },
                            )
                            .expect("Save survival");
                            autosave += dt;
                            if autosave >= 30. {
                                autosave = 0.;
                                s.checkpoint(
                                    &mut stream.log,
                                    player.eye,
                                    yaw,
                                    pitch,
                                    gpu.creative.selected,
                                )
                                .expect("Save travel");
                            }
                        }
                    }
                    match gpu.draw(&world, player.eye, direction(yaw, pitch), false) {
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
            Event::AboutToWait if active => window.request_redraw(),
            _ => (),
        })
        .unwrap();
}
