use super::*;
#[derive(Default)]
pub(super) struct Storm {
    pub flash: f64,
    pub caption: f64,
    bolt: [f64; 3],
    delay: Option<f64>,
    distance: f64,
    pub(super) played: bool,
}
fn rand(i: u32) -> f64 {
    hash(i) as f64 / 4294967296.
}
fn quad(f: &Fx, p: [f64; 3], r: [f64; 3], u: [f64; 3], color: u32, kind: i32, glow: f64) {
    if f.n.get() + 6 > 144000 {
        return;
    }
    let b = f.b.peek();
    if b.remaining() < 144 {
        return;
    }
    let camera = f.cam.peek();
    let center = [
        p[0] - camera.x.get(),
        p[1] - camera.y.get(),
        p[2] - camera.z.get(),
    ];
    let rgba = (color & 0xff00ff00) | ((color & 255) << 16) | ((color >> 16) & 255);
    let code = kind as u32 | (((glow * 16.).min(255.) as u32) << 8);
    let vertices = [0usize, 1, 3, 0, 3, 2].map(|i| {
        let a = if i & 1 == 0 { -1. } else { 1. };
        let d = if i & 2 == 0 { -1. } else { 1. };
        let pos = |k: usize| ((center[k] + a * r[k] + d * u[k]) as f32).to_bits();
        [
            pos(0),
            pos(1),
            pos(2),
            rgba,
            ((i as u32 & 1) << 12) | ((i as u32 & 2) << 27),
            code,
        ]
    });
    // Fx::vert layout, six 24-byte vertices in a mapped frame stream. Exclusive main-thread
    // append, capacity checked above, no references survive the frame. Windows is little endian.
    unsafe {
        std::ptr::copy_nonoverlapping(vertices.as_ptr().cast::<u8>(), b.here(), 144);
    }
    b.set_position(b.position() + 144);
    f.n.add(6);
}
impl Weather {
    pub(super) fn events(&mut self, g: &Game, jump: bool) {
        let c = self.channels;
        let st = &mut self.strikes;
        let dt = if self.mode.is_some() && self.paused {
            0.
        } else {
            self.dt
        };
        if jump {
            *st = Storm::default()
        }
        st.caption = (st.caption - dt).max(0.);
        st.flash = if self.settings_values[7] == 0 {
            0.
        } else {
            st.flash * (-dt * 9.).exp()
        };
        let [x, y, z] = self.point;
        let slot = (self.clock / 9.).floor();
        let cx = (x / 128.).floor();
        let cz = (z / 128.).floor();
        let random = hash(
            self.seed as u32
                ^ slot as u32
                ^ (cx as i32 as u32).rotate_left(11)
                ^ (cz as i32 as u32).rotate_left(19),
        );
        let strike = if self.mode.is_some() {
            self.mode == Some(7) && self.elapsed > 2.45 && !st.played
        } else {
            !jump && slot > (self.previous / 9.).floor() && rand(random) < c[4]
        };
        if strike && c[4] > 0.14 {
            let (bx, bz) = if self.mode.is_some() {
                (
                    x + g.cam.yaw.get().sin() * 39.,
                    z - g.cam.yaw.get().cos() * 39.,
                )
            } else {
                (
                    128. * cx + 128. * rand(random ^ 7),
                    128. * cz + 128. * rand(random ^ 9),
                )
            };
            let w = g.world.peek();
            let chunk = w.at(bx.floor() as i32, bz.floor() as i32);
            if !chunk.is_null() {
                let roof = top(&chunk, bx.floor() as i32, bz.floor() as i32);
                let h = roof.h.max(roof.tree) as f64;
                st.bolt = [bx, h, bz];
                st.distance = ((x - bx).powi(2) + (y - h).powi(2) + (z - bz).powi(2)).sqrt();
                st.delay = Some(st.distance / 343.);
                st.played = true;
                st.flash = [0., 0.31, if self.mode.is_some() { 0.55 } else { 1. }]
                    [self.settings_values[7]];
            }
        }
        if let Some(delay) = st.delay {
            if delay <= dt {
                st.delay = None;
                st.caption = 2.5;
                let near = 1. / (1. + st.distance / 140.);
                if g.sound.on.get() {
                    g.sound.ui(
                        &Str::lit("wxThunder"),
                        0.18 * self.settings_values[5] as f64
                            * (0.28 + 0.72 * self.exposure)
                            * near,
                        0.65 + near * 0.45,
                    );
                }
            } else {
                st.delay = Some(delay - dt);
            }
        }
        self.ambience(g);
    }
    pub(super) fn render(&mut self, g: &Game) {
        let start = std::time::Instant::now();
        self.particles = 0;
        if g.sky.underwater.get() || g.blind.get() {
            return;
        }
        let f = &*g.fx;
        let [x, y, z] = self.point;
        let yaw = g.cam.yaw.get();
        let (sn, cs) = yaw.sin_cos();
        let st = &self.strikes;
        if st.flash > 0.035 {
            let [bx, by, bz] = st.bolt;
            let mut a = st.bolt;
            for i in 0..38 {
                let b = [
                    bx + 6. * (rand(i + 12) - 0.5) + i as f64 * 0.22,
                    by + i as f64 * 7.,
                    bz + 4. * (rand(i + 91) - 0.5),
                ];
                let line = |a: [f64; 3], b: [f64; 3], d: f64| {
                    quad(
                        f,
                        std::array::from_fn(|i| (a[i] + b[i]) * 0.5),
                        [cs * d, 0., sn * d],
                        std::array::from_fn(|i| (b[i] - a[i]) * 0.5),
                        0xffc0dfff,
                        Fx::GHOST,
                        28. * st.flash,
                    )
                };
                line(a, b, 0.105);
                if i % 5 == 2 {
                    line(
                        b,
                        [b[0] + 8. * (rand(i) - 0.5), b[1] - 10., b[2] + 7.],
                        0.046,
                    );
                }
                a = b;
            }
        }
        // Reject off-screen particles before checking the shelter ray or writing any
        // mapped vertices. Expand by a quad radius and camera roll at the edges.
        let (sp, cp) = g.cam.pitch.get().sin_cos();
        let vertical = (g.cam.fov.get() * 0.5).tan();
        let horizontal = vertical * g.win.w.get() as f64 / g.win.h.get().max(1) as f64;
        let roll = g.cam.roll.get().sin().abs();
        let tan_y = vertical + horizontal * roll;
        let tan_x = horizontal + vertical * roll;
        let wrap = |d: f64, size: f64| d - (d / size).floor() * size;
        let cap = [2000, 5000, 10000, 18000][self.settings_values[1]];
        let c = self.channels;
        for (kind, rate) in [self.liquid, self.ice, c[5], c[6], c[7]]
            .into_iter()
            .enumerate()
        {
            if rate < 0.012 {
                continue;
            }
            let count = (cap as f64 * rate * [0.45, 0.40, 0.052, 0.15, 0.11][kind]) as u32;
            let t = self.phase_clock;
            let range = 40.;
            for i in 0..count {
                let seed = i * 7 + kind as u32 * 123456;
                let base = rand(seed + 1);
                let vel = [17., 1.65, 0.23, 0.75, -0.25][kind] * (0.76 + 0.52 * base);
                let phase = rand(seed + 2) * 6.28;
                let h = if kind == 2 { 8. } else { 17. };
                let mut fall = wrap(rand(seed + 3) * h - t * vel - y + h * 0.41, h) + y - h * 0.41;
                // Use a world-anchored ray: drift remains continuous while falling through the camera volume.
                let drift = [5.4, 2.9, 6.8, 1.4, 0.6][kind];
                let flutter = if kind == 0 {
                    0.
                } else {
                    (phase + t * 1.6).sin() * 0.45
                };
                let ax = wrap(
                    rand(seed + 4) * range + drift * self.advection[0] + flutter - x,
                    range,
                ) - range * 0.5;
                let az = wrap(
                    rand(seed + 5) * range + drift * self.advection[1] + flutter * 0.5 - z,
                    range,
                ) - range * 0.5;
                let flat = ax * sn - az * cs;
                if kind != 2 && !(kind == 1 && c[1] > 0.8 && base > 0.9) {
                    let up = fall - y;
                    let depth = flat * cp + up * sp;
                    if depth < -0.5
                        || (ax * cs + az * sn).abs() > depth.max(0.) * tan_x + 0.8
                        || (up * cp - flat * sp).abs() > depth.max(0.) * tan_y + 0.8
                    {
                        continue;
                    }
                }
                if ax * ax + az * az > 380. {
                    continue;
                }
                let (px, pz) = (x + ax, z + az);
                let roof = self.screen.get(px, pz);
                let floor = roof.h as f64;
                if kind == 2 || kind == 1 && c[1] > 0.8 && base > 0.9 {
                    fall = floor
                        + 0.07
                        + (phase + t * 0.3).sin().abs() * if kind == 2 { 2.4 } else { 0.6 };
                    if (fall - y).abs() > 7. {
                        continue;
                    }
                }
                if fall < floor || self.screen.exposed(px, fall, pz, self.wind) <= rand(seed + 6) {
                    continue;
                }
                let size = match kind {
                    0 => 0.009 + 0.013 * rate,
                    1 => 0.023 + 0.035 * base,
                    2 => 0.7 + 1.8 * base,
                    3 => 0.022 + 0.028 * base,
                    _ => 0.045 + 0.036 * base,
                };
                let len = if kind == 0 {
                    (0.09 + rate * 0.21).min(fall - floor)
                } else {
                    size
                };
                let mut col = [0x74bbdaff, 0xe4f1f7ff, 0x76cd975c, 0xc67b706b, 0xcd71ffd8][kind];
                let typ = [1, 1, 8, 2, 7][kind];
                if kind == 3 && base > 0.94 {
                    col = 0xbcff8951;
                }
                let side = [cs * size, 0., sn * size];
                let delta = if kind == 0 {
                    [-len * self.wind[0] * 0.32, len, -len * self.wind[1] * 0.32]
                } else {
                    [flutter * size, size, 0.]
                };
                quad(
                    f,
                    [px, fall, pz],
                    side,
                    delta,
                    col,
                    typ,
                    if kind == 4 {
                        3.2
                    } else if kind == 0 {
                        0.8
                    } else {
                        0.
                    },
                );
                if kind == 0 && fall - floor < 0.30 && roof.id != Blocks::WATER {
                    quad(
                        f,
                        [px, floor + 0.051, pz],
                        [cs * 0.065, 0., sn * 0.065],
                        [0., 0.055, 0.],
                        0x95bad9f0,
                        Fx::SPARK,
                        0.85,
                    );
                }
                self.particles += 1;
            }
        }
        self.load_ms += start.elapsed().as_secs_f64() * 1000.;
    }
}
