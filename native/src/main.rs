mod gpu;
mod player;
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
use world::World;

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
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/forest.hp1");
    let mut world =
        World::decode(&std::fs::read(path).expect("Run hp.Export first")).expect("Invalid forest");
    let materials = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/materials.hp1"),
    )
    .expect("Run hp.Bake first");
    assert_eq!(materials.len(), 772 + 16 * 1398100);
    assert_eq!(&materials[..4], b"HPM1");
    world.layers.copy_from_slice(&materials[4..772]);
    assert!(world.layers.iter().all(|&i| i < 16));
    println!("Decoded {:?}, eye {:?}", start.elapsed(), world.start);
    let events = EventLoop::new().unwrap();
    let size = if bench { (2560, 1440) } else { (1280, 720) };
    #[allow(deprecated)]
    let window=Arc::new(events.create_window(Window::default_attributes().with_title("Hollowpeak | Click to look · WASD · Space jump · F fly · Shift down · L/R dig/build · Esc release").with_visible(!bench).with_inner_size(PhysicalSize::new(size.0,size.1))).unwrap());
    let mut gpu = pollster::block_on(gpu::Gpu::new(window.clone(), bench, &materials[772..]));
    drop(materials);
    let mesh = Instant::now();
    let mut total = 0;
    std::thread::scope(|scope| {
        let w = &world;
        let workers = std::thread::available_parallelism()
            .map_or(1, usize::from)
            .min(8);
        let mut receivers = Vec::new();
        for k in 0..workers {
            let (tx, rx) = std::sync::mpsc::sync_channel(1);
            receivers.push(rx);
            scope.spawn(move || {
                for i in (k..49).step_by(workers) {
                    tx.send(w.mesh(i)).unwrap()
                }
            });
        }
        for i in 0..49 {
            let faces = receivers[i % workers].recv().unwrap();
            total += faces.len();
            gpu.upload(i, &faces);
        }
    });
    println!(
        "Mesh + upload {:?}, {} faces, {} bytes",
        mesh.elapsed(),
        total,
        total * 8
    );
    let eye = world.start;
    let (mut yaw, mut pitch) = (40f32.to_radians(), -8f32.to_radians());
    if bench {
        let draw = || gpu.draw(&world, eye, direction(yaw, pitch), false).unwrap();
        draw();
        gpu.wait();
        println!("First frame {:?}", start.elapsed());
        for _ in 0..90 {
            draw()
        }
        gpu.wait();
        let mut times = Vec::with_capacity(1200);
        let mut last = Instant::now();
        for i in 0..1200 {
            draw();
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
                        if world.edit(cell, id) {
                            for i in 0..49 {
                                let x = cell.x - i as i32 % 7 * 32;
                                let z = cell.z - i as i32 / 7 * 32;
                                if (-1..=32).contains(&x) && (-1..=32).contains(&z) {
                                    gpu.upload(i, &world.mesh(i))
                                }
                            }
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
