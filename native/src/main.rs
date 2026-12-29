mod gpu;
mod journal;
mod noise;
mod player;
mod sky;
mod stream;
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
    let log = if bench {
        journal::Journal::default()
    } else {
        std::fs::create_dir_all(root.join("saves")).unwrap();
        journal::Journal::open(&root.join(format!("saves/wild-{seed}.hpe")), seed)
            .expect("Cannot safely open native edit journal")
    };
    let (mut stream, mut world) =
        stream::Stream::start(seed, bench, log).expect("Run native/prepare.ps1 with Java 25");
    let materials = std::fs::File::open(root.join("target/materials.hp3"))
        .expect("Run native/prepare.ps1 first");

    let events = EventLoop::new().unwrap();
    let size = if bench { (2560, 1440) } else { (1280, 720) };
    #[allow(deprecated)]
    let window=Arc::new(events.create_window(Window::default_attributes().with_title("Hollowpeak | Click to look · WASD · Space jump · F fly · Shift down · L/R dig/build · Esc release").with_visible(!bench).with_inner_size(PhysicalSize::new(size.0,size.1))).unwrap());
    let mut gpu = pollster::block_on(gpu::Gpu::new(window.clone(), bench, materials));

    let mesh = Instant::now();
    let spawn = world.start;
    loop {
        let settled = stream.pump(&mut world, &mut gpu, spawn, true).unwrap();
        if settled || (!bench && world.chunks.len() >= 9) {
            break;
        }
    }
    world.spawn().expect("No valid spawn");
    println!(
        "{} live chunks in {:?}, eye {:?}",
        world.chunks.len(),
        mesh.elapsed(),
        world.start
    );
    let eye = world.start;
    let (mut yaw, mut pitch) = (40f32.to_radians(), -8f32.to_radians());
    if bench {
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
    let mut player = player::Player::new(eye);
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
                yaw += x as f32 * 0.002;
                pitch = (pitch - y as f32 * 0.002).clamp(-1.56, 1.56);
            }
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => el.exit(),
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
                    keys.clear();
                    captured = false;
                    let _ = window.set_cursor_grab(CursorGrabMode::None);
                    window.set_cursor_visible(true);
                }
                WindowEvent::KeyboardInput { event, .. } => {
                    if let PhysicalKey::Code(key) = event.physical_key {
                        if event.state.is_pressed() {
                            if keys.insert(key) && key == KeyF {
                                player.toggle(&world)
                            }
                        } else {
                            keys.remove(&key);
                        }
                    }
                }
                WindowEvent::MouseInput {
                    button,
                    state: ElementState::Pressed,
                    ..
                } => {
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
                            MouseButton::Right if !player.overlaps(place) => (place, 80),
                            _ => return,
                        };
                        if let Err(e) = stream.edit(&mut world, cell, id) {
                            eprintln!("Cannot save block edit: {e}");
                            el.exit()
                        }
                    }
                }
                WindowEvent::Resized(s) => {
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
                        + Vec3::Y * axis(Space, ShiftLeft);
                    if let Err(e) = stream.pump(&mut world, &mut gpu, player.eye, false) {
                        eprintln!("Streaming failed: {e}");
                        el.exit();
                        return;
                    }
                    player.advance(&world, movement, dt);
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
