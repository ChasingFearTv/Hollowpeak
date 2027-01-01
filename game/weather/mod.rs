//! Main-thread weather. No World refs are retained between frames or across world changes.
use crate::prelude::{Arr, Blocks, Chunk, Fx, Game, Gen, Ref, Renderer, Str, World, gen_, keyc};
use std::{
    cell::RefCell,
    collections::HashMap,
    path::{Path, PathBuf},
};
mod forecast;
use forecast::*;
mod audio;
mod effects;
mod ground;
mod panel;
pub use panel::{names, option, set_option, try_out, trying};
include!("probe.rs");
use ground::*;
thread_local! {static LOCAL:RefCell<Weather>=RefCell::new(Weather::default());}
#[derive(Default)]
struct Weather {
    file: PathBuf,
    settings: PathBuf,
    seed: u64,
    clock: f64,
    previous: f64,
    dt: f64,
    origin: (i32, i32),
    climate: HashMap<(i32, i32), usize>,
    islands: Vec<[f64; 4]>,
    island_origin: Option<(i32, i32)>,
    grid: Vec<[f32; 4]>,
    /// Open land of the same cells, at the two heights of LAND. Worked out from the forecast alone, so it needs no place in saves.
    land: HashMap<(i32, i32), [Film; 2]>,
    /// The same during a preview, where all places are alike.
    stage: Film,
    land_gpu: Vec<u32>,
    tick: f64,
    point: [f64; 3],
    previous_yaw: f64,
    valid: bool,
    front: Front,
    weights: [f64; 10],
    temp: f64,
    wind: [f64; 2],
    channels: Channels,
    exposure: f64,
    liquid: f64,
    ice: f64,
    natural: Ground,
    preview: Ground,
    screen: Roofs,
    display: [f64; 3],
    load_ms: f64,
    mode: Option<usize>,
    paused: bool,
    tour: bool,
    elapsed: f64,
    from: Channels,
    old_temp: f64,
    panel: bool,
    row: usize,
    settings_values: [usize; 10],
    /// Clouds, drops, cloud shadows and fog: 0 low to 3 ultra, what Auto comes to already worked out.
    tiers: [usize; 4],
    strikes: effects::Storm,
    particles: usize,
    audio: bool,
    levels: [f64; 5],
    gpu: f64,
    focus: usize,
    phase_clock: f64,
    advection: [f64; 2],
}
pub fn reset(g: &Game) {
    LOCAL.with_borrow_mut(|s| {
        *s = Weather::default();
        s.seed = g.seed.get() as u32 as u64;
        s.file = g
            .saves()
            .resolve(&g.name.get())
            .real()
            .join("weather-v1.dat");
        s.settings = g.home.real().join("weather-v1.cfg");
        s.settings_values = panel::read(&s.settings);
        s.natural = Ground::load(&s.file, s.seed);
        s.tick = f64::NEG_INFINITY;
        for (i, name) in REGIONS.iter().enumerate() {
            if Gen::st().BIOMES[i as i32].as_str() != *name {
                eprintln!("Weather region mismatch: {i} {name}");
            }
        }
    })
}
pub fn save(g: &Game) {
    LOCAL.with_borrow(|s| {
        if s.file.parent() == Some(g.saves().resolve(&g.name.get()).real())
            && s.seed == g.seed.get() as u32 as u64
        {
            if let Err(e) = s.natural.store(&s.file, s.seed, s.clock) {
                eprintln!("Weather save: {e}")
            }
        }
    })
}
pub fn invalidate(x: i32, z: i32) {
    LOCAL.with_borrow_mut(|s| s.screen.invalidate(x, z))
}
/// Local, shelter-adjusted conditions for the equipped weather cards.
pub fn outdoors() -> (Channels, f64, f64) {
    LOCAL.with_borrow(|s| {
        let mut c = s.channels;
        for channel in &mut c { *channel *= s.exposure; }
        (c, s.liquid * s.exposure, s.ice * s.exposure)
    })
}
pub fn rain() -> f64 {
    LOCAL.with_borrow(|s| s.liquid)
}
pub fn wind_bed() -> f64 {
    LOCAL.with_borrow(|s| {
        if s.previous <= 0. {
            1.
        } else {
            (0.26 + 0.37 * s.channels[1])
                * (0.12 + 0.88 * s.exposure)
                * s.settings_values[6] as f64
                * 0.2
        }
    })
}
pub fn tick(g: &Game, dt: f64) {
    if g.state.get() != Game::PLAY {
        LOCAL.with_borrow_mut(|s| {
            if s.audio && s.previous > 0. {
                audio::quiet(g);
                s.levels = [0.; 5];
            }
            s.valid = false;
            s.previous = 0.;
            g.R.rain.set(0.);
        });
        return;
    }
    LOCAL.with_borrow_mut(|s| s.advance(g, dt))
}
pub fn draw(g: &Game) {
    if g.state.get() == Game::PLAY {
        LOCAL.with_borrow_mut(|s| s.render(g))
    }
}
pub fn hud(g: &Game) {
    if g.state.get() == Game::PLAY {
        LOCAL.with_borrow(|s| s.overlay(g))
    }
}
pub fn steps(n: i32) -> i32 {
    LOCAL.with_borrow(|s| {
        if s.grid.is_empty() {
            n
        } else {
            [2, 10, 26, 40][s.tiers[0]]
        }
    })
}
pub fn uniforms(r: &Renderer) {
    LOCAL.with_borrow(|s| {
        let (amount, mist) = (r.q.cloud_amount.get(), (r.q.mist.get() * [0.35, 0.65, 1., 1.2][s.tiers[3]]).sqrt());
        let active = !s.grid.is_empty() && s.previous > 0. && s.screen.gpu.len() == 2304;
        let c = s.channels;
        r.v4(
            s.origin.0 as f64 * 128.,
            s.origin.1 as f64 * 128.,
            if active { 1. } else { 0. },
            s.tiers[2] as f64,
        );
        r.v4(
            s.screen.x as f64,
            s.screen.z as f64,
            s.settings_values[4] as f64,
            s.exposure,
        );
        if !active {
            r.v4(0., 0., 0., 0.);
            r.v4(0., 0., 0., 0.);
            r.v4(0., 0., 0., 0.);
            return;
        }
        r.v4(s.liquid, s.ice, c[5], c[6]);
        r.v4(c[7], s.strikes.flash, s.valid as i32 as f64, s.dt.min(0.1));
        r.v4(
            (s.clock * 4.8).rem_euclid(8192.),
            (s.clock * 1.44).rem_euclid(8192.),
            s.wind[0],
            s.wind[1],
        );
        if active {
            for v in &s.grid {
                for x in [(v[0] * amount).min(1.), v[1], v[2] * mist, v[3]] {
                    r.u.put_float(x);
                }
            }
            for v in &s.screen.gpu {
                r.u.put_int(*v as i32);
            }
            // 73 vectors for 289 cells
            for i in 0..292 {
                r.u.put_int(s.land_gpu.get(i).copied().unwrap_or(0) as i32);
            }
        }
    })
}
impl Weather {
    fn local(&mut self, w: &World, x: f64, z: f64, t: f64) -> (Front, [f64; 10], f64, usize) {
        let (px, pz) = (x / 128., z / 128.);
        let (ox, oz) = (px.floor() as i32, pz.floor() as i32);
        let (u, v) = (smooth(px - ox as f64), smooth(pz - oz as f64));
        let mut weights = [0.; 10];
        let mut primary = 0;
        for i in 0..4 {
            let k = (ox + (i & 1), oz + (i >> 1));
            let id = *self.climate.entry(k).or_insert_with(|| {
                let col = gen_::Col::new();
                w.main.column(k.0 as f64 * 128., k.1 as f64 * 128., &col);
                let bio = if col.mm.get() > 0.54 {
                    9
                } else if col.land.get() < 0.90 && col.h.get() < 117. {
                    10
                } else {
                    col.bio.get() as usize
                };
                BIOME.get(bio).copied().filter(|&v| v < 10).unwrap_or(0)
            });
            weights[id] += if i & 1 == 0 { 1. - u } else { u } * if i < 2 { 1. - v } else { v };
            if weights[id] > weights[primary] {
                primary = id
            }
        }
        // Islands sit above another biome. Blend with upland air only near the
        // floating land, leaving the climate in the valley underneath unchanged.
        let height = self.point[1];
        if height > 143. {
            let mut influence: f64 = 0.;
            for &[ix, iz, r, iy] in &self.islands {
                let h = smooth((height - iy + 14.) / 22.);
                influence = influence.max(h * smooth((r + 40. - (ix - x).hypot(iz - z)) / 48.));
            }
            if influence > 0. {
                for w in &mut weights {
                    *w *= 1. - influence
                }
                weights[BIOME[13]] += influence;
                if weights[BIOME[13]] > weights[primary] {
                    primary = BIOME[13]
                }
            }
        }
        let time = t + meander(x, z);
        let mut f = sample(self.seed, primary, time, x, z);
        let mut temp = 0.;
        let mut sum = [0.; 8];
        for (c, &weight) in weights.iter().enumerate() {
            if weight > 0. {
                let r = if c == primary {
                    f
                } else {
                    sample(self.seed, c, time, x, z)
                };
                for j in 0..8 {
                    sum[j] += r.v[j] * weight
                }
                temp += (DEGREES[c] + r.cold) * weight;
            }
        }
        f.v = sum;
        (f, weights, temp, primary)
    }
    fn advance(&mut self, g: &Game, dt: f64) {
        let start = std::time::Instant::now();
        let w = g.world.peek();
        let sky = &g.sky;
        let (x, y, z) = (g.cam.x.get(), g.cam.y.get(), g.cam.z.get());
        let t = ((g.day.get() - 1) as f64 + g.time.get()) * 1200.;
        let jump = self.previous <= 0.
            || (t - self.previous).abs() > 1.
            || (x - self.point[0]).abs() + (z - self.point[2]).abs() + (y - self.point[1]).abs()
                > 12.;
        self.valid = !jump && (g.cam.yaw.get() - self.previous_yaw).abs() < 0.55;
        if !self.valid {
            g.R.prev_cloud.set(0)
        }
        self.previous_yaw = g.cam.yaw.get();
        self.dt = dt;
        self.clock = t;
        self.point = [x, y, z];
        self.controls(g);
        self.tiers = std::array::from_fn(|i| self.tier(i, g.R.q.preset.get()));
        if self.climate.len() > 1700 {
            self.climate.clear()
        }
        let island_cell = ((x / 128.).floor() as i32, (z / 128.).floor() as i32);
        if y > 143. && self.island_origin != Some(island_cell) {
            self.island_origin = Some(island_cell);
            self.islands.clear();
            for island in w
                .main
                .isles
                .near(
                    (island_cell.0 as f64 + 0.5) * 128.,
                    (island_cell.1 as f64 + 0.5) * 128.,
                    430.,
                )
                .iter()
            {
                self.islands.push([
                    island.x.get(),
                    island.z.get(),
                    island.R.get(),
                    island.y.get(),
                ]);
            }
        }
        let (f, weights, base, primary) = self.local(w, x, z, t);
        self.front = f;
        self.weights = weights;
        self.focus = primary;
        let day = -(g.time.get() * std::f64::consts::TAU).cos();
        let temp = base - 0.055 * (y - 114.) + 3. * day;
        let mut c = f.v;
        c[3] *= 1. - 0.5 * c[1] * weights[6];
        let mut degrees = temp;
        if let Some(i) = self.mode {
            if !self.paused {
                self.elapsed += dt;
            }
            if self.tour && self.elapsed >= 6. {
                self.select((i + 1 < 21).then_some(i + 1), true);
            }
            if let Some(k) = self.mode {
                let alpha = smooth(self.elapsed / 2.);
                c = mix(self.from, STATES[k], alpha);
                let target = match k {
                    14 => 0.25,
                    15..=17 => -8.,
                    18 => 32.,
                    19 => 22.,
                    _ => 14.,
                };
                degrees = self.old_temp + (target - self.old_temp) * alpha;
            }
        }
        let elapsed = if self.mode.is_some() && self.paused {
            0.
        } else {
            dt
        };
        self.phase_clock += elapsed;
        self.channels = c;
        self.temp = degrees;
        self.liquid = liquid(degrees) * c[2];
        self.ice = c[2] - self.liquid;
        let angle = 0.291 + 0.15 * (t * 0.047).sin() + 0.07 * (z * 0.002 + t * 0.13).sin();
        let gust = (0.91 + 0.09 * (t * 0.91 + x * 0.017).sin()) * c[1];
        self.wind = [angle.cos() * gust, angle.sin() * gust];
        for (d, wind) in self.advection.iter_mut().zip(self.wind) {
            *d += elapsed * wind;
        }
        let origin = ((x / 128.).floor() as i32 - 8, (z / 128.).floor() as i32 - 8);
        if self.origin != origin
            || jump
            || (self.tick - t).abs() >= 0.25
            || self.mode.is_some() && self.elapsed <= 2.1
        {
            self.origin = origin;
            self.tick = t;
            self.grid.clear();
            self.land_gpu.clear();
            for i in 0..289 {
                let cell = (origin.0 + i % 17, origin.1 + i / 17);
                let v = if self.mode.is_some() {
                    self.land_gpu.push(pack([self.stage; 2]));
                    c
                } else {
                    let (v, film) = self.soak(w, cell, t);
                    self.land_gpu.push(pack(film));
                    v
                };
                self.grid
                    .push([v[0] as f32, v[2] as f32, v[3] as f32, (v[5] + v[6]) as f32]);
            }
        }
        self.surface(g, f.v, temp, day, jump);
        g.R.rain.set(self.liquid as f32);
        self.channels[5] *= 1. - self.display[0];
        let c = self.channels;
        self.events(g, jump);
        if self.strikes.flash > 0.01 {
            self.valid = false
        }

        self.previous = t;
        let dark = smooth((c[0] - 0.38) / 0.62);
        let flash = self.strikes.flash * self.exposure;
        sky.wind_dir.set(angle);
        sky.wind.set((0.15 + gust * 2.3) as f32);
        sky.cloud_cover.set(c[0] as f32);
        sky.cirrus.set((0.16 + 0.62 * c[0]) as f32);
        sky.cloud_base.set((430. - 125. * dark) as f32);
        sky.cloud_top.set((810. + 250. * c[4]) as f32);
        sky.stars.set(sky.stars.get() * (1. - dark as f32));
        let fog = [0.35, 0.65, 1., 1.2][self.tiers[3]];
        let air = c[3] * c[3] * fog;
        sky.mist.set(sky.mist.get() + (0.046 * air) as f32);
        sky.mist_height
            .set(sky.mist_height.get() + (air * 42.) as f32);
        sky.haze.set(
            sky.haze.get()
                + (0.004 * air
                    + 0.003 * c[2]
                    + 0.011 * self.ice * c[1]
                    + 0.012 * self.channels[5]
                    + 0.006 * c[6]) as f32,
        );
        sky.rays.set(sky.rays.get() * (1. - 0.9 * dark as f32));
        // Clouds take the sun's direction away, not the day: its light comes from the whole sky instead, and only thick storm clouds swallow it.
        let heavy = (0.30 * c[2] + 0.28 * c[4]).min(0.5);
        let grey = (sky.amb[0] + sky.amb[1] + sky.amb[2]) as f64 / 3.;
        let spread = (sky.sun_col[0] + sky.sun_col[1] + sky.sun_col[2]) as f64 / 3. * 0.055;
        for i in 0..3 {
            let tint = ([0.88, 0.96, 1.05][i as usize] - 1.) * dark
                + [0.36, 0., -0.36][i as usize] * c[5]
                + [0.05, -0.10, 0.13][i as usize] * c[7];
            sky.sun_col
                .set(i, sky.sun_col[i] * (1. - 0.90 * dark) as f32);
            let own = sky.amb[i] as f64;
            let cloudy = (own + (grey * [0.97, 1., 1.05][i as usize] - own) * 0.75 * dark + spread * dark) * (1. - heavy * dark);
            sky.amb.set(i, (cloudy * (1. + tint) + flash * 0.34) as f32);
            sky.gnd.set(i, sky.gnd[i] * (1. - 0.34 * dark) as f32);
        }
        self.gpu = g.R.gpu_ms.get();
        self.load_ms = start.elapsed().as_secs_f64() * 1000.;
    }
}
#[cfg(feature = "tests")]
pub fn proof(g: &Ref<Game>, tour: bool) {
    use crate::test::play::Play;
    let w = &g.win;
    let p = g.player.get();
    let town = Play::near_village();
    let (mut x, mut z) = ((town.x.get() + 8) as f64, (town.z.get() + 8) as f64);
    if !tour {
        let at = Play::land(0);
        if !at.is_null() {
            x = at[0];
            z = at[1];
        }
    }
    Play::put(x, z);
    Play::step(45);
    p.yaw.set(1.2);
    p.pitch.set(-0.10);
    let y = p.a.m.y();
    let seed = g.seed.get() as u32 as u64;
    let shift = meander(x, z) - x / 12. - z / 40.;
    let k = (1..120)
        .find(|i| {
            sample(seed, 0, *i as f64 * 420. + 175., 0., 0.).v[4] > 0.8 && *i as f64 * 420. > shift
        })
        .unwrap();
    if !tour {
        let initial = k as f64 * 420. - shift + 5.;
        g.day.set(1 + (initial / 1200.).floor() as i32);
        g.time.set((initial / 1200.).fract());
    } else {
        w.fake(keyc::GLFW_KEY_F1 + 9, true);
    }
    let start = std::time::Instant::now();
    let mut last = start;
    let mut next = 0.;
    let mut seconds = 0.;
    let mut index = 0;
    let mut rain = false;
    let mut clearing = false;
    let fast = std::env::var_os("HP_ACCELERATE").is_some();
    let tag = if tour { "tour" } else { "natural" };
    println!("PROOF {tag} {x} {y} {z} seed {seed} accelerated={fast}");
    while seconds < if tour { 128. } else { 402. } {
        let now = std::time::Instant::now();
        let dt = if fast {
            0.05
        } else {
            now.duration_since(last).as_secs_f64().clamp(0.00001, 0.05)
        };
        last = now;
        g.frame(dt);
        seconds += dt;
        let (mode, precip, exposure) =
            LOCAL.with_borrow(|s| (s.mode, s.liquid + s.ice, s.exposure));
        if !tour {
            assert!(mode.is_none());
            if precip > 0.12 && !rain {
                println!("First precipitation {seconds:.2}s");
                rain = true;
            }
            if rain && precip < 0.03 {
                clearing = true;
            }
        }
        if seconds >= next {
            let lines = LOCAL.with_borrow(|s| s.diagnostics(g));
            println!(
                "WEATHER {tag} {:.2}s {:?} exposure {:.2} {}",
                seconds,
                mode,
                exposure,
                lines.join(" / ")
            );
            let path = std::path::PathBuf::from(format!("build/wx/{tag}-{index:02}.png"));
            g.R.screenshot(&rt::files::Path::real_of(&path));
            index += 1;
            next = if tour {
                if index == 1 {
                    3.
                } else if index == 22 {
                    127.
                } else {
                    next + 6.
                }
            } else {
                next + 20.
            };
        }
        w.swap();
        w.poll();
        if tour && seconds < 1. {
            w.fake(keyc::GLFW_KEY_F1 + 9, false);
        }
    }
    g.save();
    if tour {
        assert!(LOCAL.with_borrow(|s| s.mode.is_none()));
    } else {
        assert!(rain && clearing);
    }
    println!(
        "PROOF DONE {tag} {}s actual {}s",
        seconds,
        start.elapsed().as_secs_f64()
    );
}

#[cfg(feature = "tests")]
include!("survey.rs");
