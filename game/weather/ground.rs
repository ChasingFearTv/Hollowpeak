use super::*;
const N: i32 = 48;
const LIMIT: usize = 16384;
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub(super) struct Film {
    pub(super) time: f64,
    pub(super) wet: f64,
    pub(super) snow: f64,
    pub(super) pool: f64,
    pub(super) track: f64,
}
impl Film {
    fn evolve(&mut self, dt: f64, r: f64, s: f64, temp: f64, sun: f64, wind: f64) {
        let melt = self.snow.min(dt * temp.max(0.) * 0.00072 * (1. + sun));
        self.snow = (1. - (1. - self.snow) * (-0.009 * s * dt).exp() - melt).clamp(0., 1.);
        let dry = (1. + sun + wind + 0.025 * temp.max(0.)) * 0.0023;
        self.wet =
            (1. - (1. - self.wet) * (-0.045 * r * dt).exp() + melt).min(1.) * (-dry * dt).exp();
        self.pool = (self.pool
            + (1. - self.pool) * smooth((self.wet - 0.45) * 2.) * (1. - (-0.022 * r * dt).exp())
            + melt * 0.45)
            .min(1.)
            * (-dry * 0.55 * dt).exp();
        self.track = (self.track - dt * (0.025 + 0.1 * s)).max(0.);
    }
}
/// Heights at which the open land of a region is worked out; the shader goes from one to the other.
const LAND: [f64; 2] = [114., 200.];
/// What lies between two moments of the past when the weather is made up for.
const PAST: f64 = 12.;
/// How long ago still counts.
const MEMORY: f64 = 1260.;
pub(super) fn pack(m: [Film; 2]) -> u32 {
    let b = |v: f64| (v.clamp(0., 1.) * 255.) as u32;
    b(m[0].wet) | b(m[0].pool) << 8 | b(m[0].snow) << 16 | b(m[1].snow) << 24
}
pub(super) fn noon(t: f64) -> f64 {
    -(t / 1200. * std::f64::consts::TAU).cos()
}
impl Film {
    /// One step under a forecast. temp belongs to height 114 without the hour of the day, e is how open the place is.
    fn under(&mut self, dt: f64, t: f64, v: &Channels, temp: f64, h: f64, e: f64) {
        let sun = noon(t);
        let deg = temp + sun * 3. - (h - 114.) * 0.055;
        let rain = v[2] * e;
        self.evolve(dt, rain * liquid(deg), rain * (1. - liquid(deg)), deg, sun.max(0.) * (1. - v[0]), v[1]);
    }
}
impl Weather {
    /// The forecast of a cell now, and what the weather of the last twenty minutes left on its open land.
    pub(super) fn soak(&mut self, w: &World, cell: (i32, i32), t: f64) -> (Channels, [Film; 2]) {
        let (x, z) = (cell.0 as f64 * 128., cell.1 as f64 * 128.);
        let (f, _, temp, _) = self.local(w, x, z, t);
        let fresh = Film { time: (t - MEMORY).max(0.), ..Film::default() };
        let mut film = self.land.get(&cell).copied().unwrap_or([fresh; 2]);
        if film[0].time > t || t - film[0].time > MEMORY {
            film = [fresh; 2];
        }
        // longer gaps, as after sleeping or on arrival, in coarse steps; the last one is this moment
        while t - film[0].time > 2. {
            let dt = (t - film[0].time).min(3. * PAST);
            let at = film[0].time + dt * 0.5;
            let (past, _, deg, _) = self.local(w, x, z, at);
            for (m, h) in film.iter_mut().zip(LAND) {
                m.under(dt, at, &past.v, deg, h, 1.);
                m.time += dt;
            }
        }
        for (m, h) in film.iter_mut().zip(LAND) {
            m.under(t - m.time, t, &f.v, temp, h, 1.);
            m.time = t;
        }
        if self.land.len() > 4000 {
            self.land.retain(|_, m| t - m[0].time < 1.);
        }
        self.land.insert(cell, film);
        (f.v, film)
    }
    /// A column that nobody has seen yet looks like the open land around it.
    fn untouched(&self, x: i32, z: i32, h: i32, e: f64, now: f64) -> Film {
        let (px, pz) = (x as f64 / 128., z as f64 / 128.);
        let (ox, oz) = (px.floor() as i32, pz.floor() as i32);
        let (u, v) = (px - ox as f64, pz - oz as f64);
        let k = ((h as f64 - LAND[0]) / (LAND[1] - LAND[0])).clamp(0., 1.);
        let mut out = Film { time: now, ..Film::default() };
        for i in 0..4 {
            let Some(m) = self.land.get(&(ox + (i & 1), oz + (i >> 1))) else { continue };
            let a = if i & 1 == 0 { 1. - u } else { u } * if i < 2 { 1. - v } else { v };
            let under = 0.45 + 0.55 * e;
            out.wet += a * m[0].wet * under;
            out.pool += a * m[0].pool * under;
            out.snow += a * (m[0].snow + (m[1].snow - m[0].snow) * k) * under;
        }
        out
    }
}
#[derive(Default)]
pub(super) struct Ground {
    pub(super) cells: HashMap<(i32, i32, i32), Film>,
    clock: f64,
}
impl Ground {
    pub(super) fn load(path: &Path, seed: u64) -> Self {
        let mut out = Self::default();
        let Ok(meta) = path.metadata() else {
            return out;
        };
        if meta.len() > 2_000_000 {
            return out;
        }
        let Ok(bytes) = std::fs::read(path) else {
            return out;
        };
        let mut p = bytes
            .chunks_exact(8)
            .map(|b| u64::from_le_bytes(b.try_into().unwrap()));
        if p.next() != Some(0x48505731) || p.next() != Some(seed) {
            return out;
        }
        out.clock = f64::from_bits(p.next().unwrap_or_default());
        for _ in 0..LIMIT {
            let Some(k) = p.next() else { break };
            let h = p.next().unwrap_or(999);
            let [time, wet, snow, pool] =
                std::array::from_fn(|_| f64::from_bits(p.next().unwrap_or(u64::MAX)));
            if h < 513
                && time.is_finite()
                && [wet, snow, pool].iter().all(|x| (0.0..=1.).contains(x))
            {
                out.cells.insert(
                    ((k >> 32) as i32, k as i32, h as i32),
                    Film {
                        time,
                        wet,
                        snow,
                        pool,
                        track: 0.,
                    },
                );
            }
        }
        out
    }
    pub(super) fn store(&self, path: &Path, seed: u64, t: f64) -> std::io::Result<()> {
        let mut buf = Vec::with_capacity(24 + self.cells.len() * 48);
        let mut push = |v: u64| buf.extend_from_slice(&v.to_le_bytes());
        push(0x48505731);
        push(seed);
        push(t.to_bits());
        for (&(x, z, h), m) in &self.cells {
            push(((x as u64) << 32) | z as u32 as u64);
            push(h as u64);
            for v in [m.time, m.wet, m.snow, m.pool] {
                push(v.to_bits())
            }
        }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, buf)?;
        std::fs::rename(tmp, path)
    }
    fn trim(&mut self) {
        if self.cells.len() > LIMIT {
            let mut keys: Vec<_> = self.cells.iter().map(|(k, v)| (v.time, *k)).collect();
            keys.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            for (_, k) in keys.into_iter().take(self.cells.len() - 12000) {
                self.cells.remove(&k);
            }
        }
    }
}
#[derive(Default, Clone, Copy)]
pub(super) struct Roof {
    pub h: i32,
    pub tree: i32,
    pub id: i32,
    stamp: i32,
}
#[derive(Default)]
pub(super) struct Roofs {
    pub x: i32,
    pub z: i32,
    tiles: Vec<Roof>,
    pub gpu: Vec<u32>,
    pub dirty: bool,
    // A 48x48 footprint overlaps at most nine 32-block chunks. Re-scan
    // columns only on changes, including streaming in and out of the world.
    stamps: [i32; 9],
    elapsed: f64,
}
pub(super) fn blocker(v: i32) -> bool {
    let id = v & 255;
    if id == Blocks::AIR {
        return false;
    }
    if id == Blocks::DOOR {
        return Blocks::shape(v) & 4 == 0;
    }
    if id == Blocks::GLASS && Blocks::shape(v) >= 122 {
        return false;
    }
    matches!(id, Blocks::GLASS | Blocks::WATER | Blocks::LAVA)
        || Blocks::st().SOLID[id] && Blocks::st().KIND[id] != Blocks::K_LEAF
}
pub(super) fn top(c: &Chunk, x: i32, z: i32) -> Roof {
    let mut a = Roof {
        stamp: c.version.get(),
        ..Roof::default()
    };
    let base = Chunk::idx(x & 31, 0, z & 31);
    for y in (0..Blocks::H).rev() {
        let v = c.cell(base + y);
        let id = v & 255;
        if id == 0 {
            continue;
        }
        if Blocks::st().KIND[id] == Blocks::K_LEAF {
            a.tree = a.tree.max(y + 1);
            continue;
        }
        if blocker(v) {
            a.h = y + 1;
            a.id = id;
            break;
        }
    }
    a
}
impl Roofs {
    pub fn invalidate(&mut self, x: i32, z: i32) {
        if let Some(i) = self.idx(x, z) {
            self.tiles[i].stamp = i32::MIN;
            self.dirty = true;
        }
    }
    fn idx(&self, x: i32, z: i32) -> Option<usize> {
        if (0..N).contains(&(x - self.x))
            && (0..N).contains(&(z - self.z))
            && !self.tiles.is_empty()
        {
            Some(((z - self.z) * N + x - self.x) as usize)
        } else {
            None
        }
    }
    pub fn get(&self, x: f64, z: f64) -> Roof {
        self.idx(x.floor() as i32, z.floor() as i32)
            .map(|i| self.tiles[i])
            .unwrap_or(Roof {
                h: 999,
                ..Roof::default()
            })
    }
    pub fn exposed(&self, x: f64, y: f64, z: f64, wind: [f64; 2]) -> f64 {
        let a = self.get(x, z);
        if y < a.h as f64 {
            return 0.;
        }
        for k in 1..=5 {
            let d = k as f64 * 1.6;
            if self.get(x - d * wind[0] * 0.34, z - d * wind[1] * 0.34).h as f64 > y + d {
                return 0.;
            }
        }
        if y < a.tree as f64 { 0.28 } else { 1. }
    }
    fn sync(&mut self, w: &World, x: i32, z: i32) -> bool {
        let (x, z) = (x - 24, z - 24);
        let moved = x != self.x || z != self.z || self.tiles.is_empty();
        let mut next = if moved {
            vec![Roof::default(); 2304]
        } else {
            Vec::new()
        };
        let mut change = moved || self.dirty;
        let mut index = 0;
        for cz in z >> 5..=(z + 47) >> 5 {
            for cx in x >> 5..=(x + 47) >> 5 {
                let c = w.at(cx * 32, cz * 32);
                let stamp = if c.is_null() {
                    i32::MIN + 1
                } else {
                    c.version.get()
                };
                let prior = std::mem::replace(&mut self.stamps[index], stamp);
                index += 1;
                if !moved && !self.dirty && prior == stamp {
                    continue;
                }
                for j in z.max(cz * 32)..(z + 48).min(cz * 32 + 32) {
                    for i in x.max(cx * 32)..(x + 48).min(cx * 32 + 32) {
                        let k = ((j - z) * 48 + i - x) as usize;
                        let mut a = self.idx(i, j).map(|l| self.tiles[l]).unwrap_or(Roof {
                            stamp: i32::MIN,
                            ..Roof::default()
                        });
                        if a.stamp != stamp {
                            change = true;
                            a = if c.is_null() {
                                Roof {
                                    h: 999,
                                    stamp,
                                    ..Roof::default()
                                }
                            } else {
                                top(&c, i, j)
                            };
                        }
                        if moved {
                            next[k] = a
                        } else {
                            self.tiles[k] = a
                        }
                    }
                }
            }
        }
        if moved {
            self.tiles = next;
            self.x = x;
            self.z = z;
            self.gpu.resize(2304, 0);
        }
        self.dirty = false;
        change
    }
}
impl Weather {
    pub(super) fn surface(&mut self, g: &Game, v: Channels, temp: f64, day: f64, jump: bool) {
        let [x, y, z] = self.point;
        let update = self
            .screen
            .sync(g.world.peek(), x.floor() as i32, z.floor() as i32);
        self.exposure = self.screen.exposed(x, y, z, self.wind);
        let now = self.clock;
        self.screen.elapsed += self.dt;
        if !jump && !update && self.screen.elapsed < if self.mode.is_some() { 0.075 } else { 0.25 }
        {
            return;
        }
        let delta = self.screen.elapsed.min(0.15);
        self.screen.elapsed = 0.;
        self.natural.clock = now;
        let preview = self.mode.is_some();
        let speed = if self.paused { 0. } else { delta * 27. };
        let sun = day.max(0.) * (1. - v[0]);
        let py = g.player.peek().a.m.y();
        let px = g.player.peek().a.m.x();
        let pz = g.player.peek().a.m.z();
        let mut total = [0.; 3];
        let mut open = 0.;
        let mut past: Vec<(f64, f64, Channels, f64)> = Vec::new();
        if preview {
            self.stage.evolve(speed, self.liquid, self.ice, self.temp, 1. - self.channels[0], self.channels[1]);
        }
        for i in 0..2304 {
            let roof = self.screen.tiles[i];
            let h = roof.h;
            if h > 512 {
                self.screen.gpu[i] = 0;
                continue;
            }
            let ax = self.screen.x + i as i32 % 48;
            let az = self.screen.z + i as i32 / 48;
            let key = (ax, az, h);
            let e = if roof.tree > h { 0.28 } else { 1. };
            let d = temp + (y - h as f64) * 0.055;
            open += 1.;
            let mut m = match self.natural.cells.get(&key) {
                Some(m) => *m,
                None => self.untouched(ax, az, h, e, now),
            };
            if m.time > now {
                m = self.untouched(ax, az, h, e, now);
            }
            if now - m.time > 2. {
                // the whole patch lived through the same weather, so its past is looked up once
                if past.is_empty() {
                    let mut at = (now - MEMORY).max(0.);
                    while at < now {
                        let dt = (now - at).min(PAST);
                        let (f, _, deg, _) = self.local(g.world.peek(), x, z, at + dt * 0.5);
                        // without the islands' colder air, which temp already has
                        past.push((at, dt, f.v, deg));
                        at += dt;
                    }
                }
                for (at, dt, v, deg) in &past {
                    let dt = (at + dt - m.time).min(*dt);
                    if dt > 0. {
                        m.under(dt, at + dt * 0.5, v, *deg, h as f64, e);
                    }
                }
            } else if now > m.time {
                m.evolve(
                    now - m.time,
                    e * v[2] * liquid(d),
                    e * v[2] * (1. - liquid(d)),
                    d,
                    sun,
                    v[1],
                );
            }
            m.time = now;
            self.natural.cells.insert(key, m);
            let mut m = if preview {
                let stage = self.stage;
                let a = self.preview.cells.entry(key).or_insert(stage);
                a.evolve(
                    speed,
                    e * self.liquid,
                    e * self.ice,
                    self.temp,
                    1. - self.channels[0],
                    self.channels[1],
                );
                a.time = now;
                *a
            } else {
                m
            };
            if m.snow > 0.05
                && (py - h as f64).abs() < 0.45
                && px.floor() as i32 == ax
                && pz.floor() as i32 == az
            {
                m.track = 1.;
                let own = if preview { &mut self.preview } else { &mut self.natural };
                own.cells.insert(key, m);
            }
            total[0] += m.wet;
            total[1] += m.snow;
            total[2] += m.pool;
            self.screen.gpu[i] = h as u32
                | ((m.wet * 127.) as u32) << 10
                | ((m.snow * (1. - m.track * 0.65) * 127.) as u32) << 17
                | ((m.pool * 63.) as u32) << 24
                | ((roof.tree > h) as u32) << 30
                | ((roof.id == Blocks::WATER) as u32) << 31;
        }
        self.display = total.map(|v| v / f64::max(open, 1.));
        self.natural.trim();
        self.preview.trim();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shelter() {
        let mut r = Roofs {
            x: -24,
            z: -24,
            tiles: vec![Roof::default(); 2304],
            ..Default::default()
        };
        assert_eq!(r.exposed(0.2, 120., 0.2, [1., 0.]), 1.);
        let i = r.idx(-1, 0).unwrap();
        r.tiles[i].h = 125;
        assert_eq!(r.exposed(0.2, 120., 0.2, [1., 0.]), 0.);
        assert_eq!(r.exposed(0.2, 120., 0.2, [-1., 0.]), 1.);
        let i = r.idx(0, 0).unwrap();
        r.tiles[i].h = 122;
        assert_eq!(r.exposed(0.2, 120., 0.2, [0., 0.]), 0.);
        assert_eq!(r.exposed(0.2, 122., 0.2, [0., 0.]), 1.);
        assert!(blocker(Blocks::GLASS) && !blocker(Blocks::GLASS | (122 << 8)));
        assert!(blocker(Blocks::DOOR) && !blocker(Blocks::DOOR | (4 << 8)));
    }
    #[test]
    fn frame_rate_independent() {
        let run = |rate: u32| {
            let mut m = Film::default();
            for _ in 0..(rate * 120) {
                m.evolve(1. / rate as f64, 0.8, 0., 11., 0.25, 0.43)
            }
            m
        };
        let a = run(4);
        let b = run(144);
        assert!((a.pool - b.pool).abs() < 0.003 && (a.wet - b.wet).abs() < 0.003);
    }
    #[test]
    fn frost() {
        let mut m = Film::default();
        m.evolve(180., 0., 1., -6., 0., 0.);
        assert!(m.snow > 0.7);
        m.evolve(40., 0., 0., 15., 1., 0.);
        assert_eq!(m.snow, 0.);
        assert!(m.wet > 0.);
        let k = m.wet;
        m.evolve(100., 0., 0., 14., 1., 1.);
        assert!(m.wet < k);
    }
    #[test]
    fn reload() {
        let mut a = Ground::default();
        let path = std::env::temp_dir().join(format!("wx-{}.test", std::process::id()));
        let mut m = Film::default();
        m.evolve(85., 1., 0., 12., 0., 0.3);
        a.cells.insert((-20, 1, 311), m);
        a.store(&path, 2, 42.).unwrap();
        assert_eq!(Ground::load(&path, 2).cells, a.cells);
        assert!(Ground::load(&path, 3).cells.is_empty());
        let mut control = Film::default();
        control.evolve(145., 0., 1., -4., 0., 0.4);
        control.evolve(18., 0., 0., 9., 0.5, 0.4);
        a.cells.insert((17, -34, 265), control);
        a.store(&path, 2, 163.).unwrap();
        let mut b = Ground::load(&path, 2);
        for i in 0..120 {
            let m = b.cells.get_mut(&(17, -34, 265)).unwrap();
            for f in [&mut *m, &mut control] {
                f.evolve(0.25, if i < 60 { 0.4 } else { 0. }, 0., 9., 0.5, 0.4)
            }
            assert_eq!(*m, control);
        }
        let _ = std::fs::remove_file(path);
    }
}
