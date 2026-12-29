//! Static Cast geometry and Quad animation clips, sampled by native actors.
use crate::world::{World, key};
use glam::{IVec3, Vec3};
use wgpu::{util::DeviceExt, *};
const MAX: usize = 32;
const ROWS: usize = 386;
struct Mesh {
    v: Buffer,
    i: Buffer,
    count: u32,
}
struct Kind {
    name: String,
    hp: f32,
    walk: f32,
    run: f32,
    damage: f32,
    w: f32,
    h: f32,
    drops: Vec<[u32; 4]>,
    herd: [u32; 2],
    mesh: [Mesh; 2],
    bones: usize,
    blow: [f32; 3],
    clips: [(f32, Vec<f32>); 10],
}
struct Animal {
    kind: usize,
    hp: f32,
    p: Vec3,
    home: Vec3,
    goal: Option<Vec3>,
    wait: f32,
    flee: f32,
    hostile: bool,
    cool: f32,
    action: usize,
    age: f32,
    wind: f32,
    yaw: f32,
    phase: f32,
    gait: usize,
    hurt: f32,
}
pub struct Fauna {
    hero: Hero,
    kinds: Vec<Kind>,
    table: Vec<Vec<usize>>,
    actors: Vec<Animal>,
    rng: u64,
    spawn: f32,
    swing: f32,
    pending: Option<(f32, f32, f32, usize, u16)>,
    pub palette: Buffer,
    rows: Vec<[f32; 4]>,
    draws: Vec<(usize, usize)>,
}
fn word(r: &mut &[u8]) -> u32 {
    let (a, b) = r.split_at(4);
    *r = b;
    u32::from_be_bytes(a.try_into().unwrap())
}
fn scalar(r: &mut &[u8]) -> f32 {
    f32::from_bits(word(r))
}
fn mesh(d: &Device, r: &mut &[u8]) -> Mesh {
    let n = word(r);
    let count = word(r);
    let mut buffer = |len, usage| {
        let v: Vec<u32> = (0..len).map(|_| word(r)).collect();
        d.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Cast"),
            contents: bytemuck::cast_slice(&v),
            usage,
        })
    };
    Mesh {
        v: buffer(n * 7, BufferUsages::VERTEX),
        i: buffer(count, BufferUsages::INDEX),
        count,
    }
}
impl Fauna {
    pub fn load(d: &Device) -> Self {
        let bytes = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/animals.hp1"),
        )
        .expect("Run hp.Animals");
        let mut r = bytes.as_slice();
        assert_eq!(word(&mut r), u32::from_be_bytes(*b"HPA2"));
        let kinds = (0..word(&mut r))
            .map(|_| {
                let _ordinal = word(&mut r);
                let len = word(&mut r) as usize;
                let name = String::from_utf8(r[..len].to_vec()).unwrap();
                r = &r[len..];
                let [hp, walk, run, damage, w, h] = std::array::from_fn(|_| scalar(&mut r));
                let drops = (0..word(&mut r) / 4)
                    .map(|_| std::array::from_fn(|_| word(&mut r)))
                    .collect();
                let herd = std::array::from_fn(|_| word(&mut r));
                let mesh = std::array::from_fn(|_| mesh(d, &mut r));
                let bones = word(&mut r) as usize;
                assert!(bones * 3 + 2 <= ROWS);
                let blow = std::array::from_fn(|_| scalar(&mut r));
                let clips = std::array::from_fn(|_| {
                    (
                        scalar(&mut r),
                        (0..bones * 12 * 32).map(|_| scalar(&mut r)).collect(),
                    )
                });
                Kind {
                    name,
                    hp,
                    walk,
                    run,
                    damage,
                    w,
                    h,
                    drops,
                    herd,
                    mesh,
                    bones,
                    blow,
                    clips,
                }
            })
            .collect();
        let table = (0..768)
            .map(|_| (0..word(&mut r)).map(|_| word(&mut r) as usize).collect())
            .collect();
        assert!(r.is_empty());
        let palette = d.create_buffer(&BufferDescriptor {
            label: Some("Quad palettes"),
            size: ((MAX + 1) * ROWS * 16) as u64,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            hero: Hero::load(d),
            pending: None,
            kinds,
            table,
            actors: vec![],
            rng: 0,
            spawn: 0.,
            swing: 0.,
            palette,
            rows: vec![[0.; 4]; (MAX + 1) * ROWS],
            draws: vec![],
        }
    }
    pub fn prepare(
        &mut self,
        q: &Queue,
        eye: Vec3,
        player: Vec3,
        dir: Vec3,
        look: [u8; 4],
        wear: ([u16; 6], u16),
    ) {
        self.hero.show = eye.distance_squared(player) > 0.64;
        if self.hero.show {
            let o = MAX * ROWS;
            self.hero.prepare(&mut self.rows[o..], look, player, dir);
            self.hero.worn = wear.0;
            self.rows[o + ROWS - 1][0] = wear.1 as f32;
            let offsets = &self.hero.outfits[self.hero.body].offsets;
            for id in wear.0 {
                if let Some(&pos) = offsets.get(&id) {
                    let key = id + self.hero.body as u16 * 512;
                    if !self.hero.gear.contains_key(&key) {
                        self.hero.file.seek(SeekFrom::Start(pos)).unwrap();
                        self.hero
                            .gear
                            .insert(key, read_mesh(&self.hero.device, &mut self.hero.file));
                    }
                }
            }
            self.hero
                .gear
                .retain(|key, _| wear.0.contains(&(*key - self.hero.body as u16 * 512)));
            q.write_buffer(
                &self.palette,
                (o * 16) as u64,
                bytemuck::cast_slice(&self.rows[o..]),
            );
        }
        self.draws.clear();
        for a in &self.actors {
            let d = eye.distance_squared(a.p);
            if d > 96. * 96. {
                continue;
            }
            let k = &self.kinds[a.kind];
            let o = self.draws.len() * ROWS;
            self.draws.push((a.kind, usize::from(d > 225.)));
            self.rows[o] = a.p.extend(a.hurt * 4.).to_array();
            self.rows[o + 1] = [a.yaw.sin(), a.yaw.cos(), 0., 0.];
            let attack = a.age < 1.;
            let phase = if attack { a.age * 31. } else { a.phase * 32. };
            let t = phase.fract();
            let i = phase as usize % 32;
            let v = &k.clips[if attack { 4 + a.action } else { a.gait }].1;
            let n = k.bones * 12;
            for j in 0..n {
                let x = v[i * n + j];
                self.rows[o + 2 + j / 4][j % 4] = x + (v[((i + 1) % 32) * n + j] - x) * t;
            }
        }
        if !self.draws.is_empty() {
            q.write_buffer(
                &self.palette,
                0,
                bytemuck::cast_slice(&self.rows[..self.draws.len() * ROWS]),
            );
        }
    }
    pub fn draw(&self, pass: &mut RenderPass<'_>) {
        if self.hero.show {
            let parts = &self.hero.outfits[self.hero.body].parts;
            let gear = self.hero.worn[..5]
                .iter()
                .enumerate()
                .filter_map(|(i, &id)| {
                    if id == 0 {
                        None
                    } else if (id - 40000) % 64 == 63 {
                        Some(&parts[i - 1])
                    } else {
                        self.hero.gear.get(&(id + self.hero.body as u16 * 512))
                    }
                });
            for m in parts[4..6]
                .iter()
                .chain(std::iter::once(&parts[6 + self.hero.hair]))
                .chain(gear)
            {
                if m.count == 0 {
                    continue;
                }
                pass.set_vertex_buffer(0, m.v.slice(..));
                pass.set_index_buffer(m.i.slice(..), IndexFormat::Uint32);
                pass.draw_indexed(0..m.count, 0, MAX as u32..MAX as u32 + 1);
            }
        }
        for (i, &(kind, lod)) in self.draws.iter().enumerate() {
            let m = &self.kinds[kind].mesh[lod];
            pass.set_vertex_buffer(0, m.v.slice(..));
            pass.set_index_buffer(m.i.slice(..), IndexFormat::Uint32);
            pass.draw_indexed(0..m.count, 0, i as u32..i as u32 + 1);
        }
    }
}

use crate::survival::Survival;
fn random(seed: &mut u64) -> f32 {
    *seed = seed.wrapping_mul(0x5deece66d).wrapping_add(11) & ((1 << 48) - 1);
    (*seed >> 24) as f32 / 16777216.
}
fn bearing(r: &mut u64) -> Vec3 {
    let (x, z) = (random(r) * std::f32::consts::TAU).sin_cos();
    Vec3::new(x, 0., z)
}
fn ground(w: &World, p: Vec3, depth: i32) -> Option<Vec3> {
    let mut cell = p.floor().as_ivec3();
    if !w.chunks.contains_key(&key(cell)) {
        return None;
    }
    for _ in 0..depth {
        if w.solid(cell) {
            return Some(Vec3::new(p.x, cell.y as f32 + 1., p.z));
        }
        cell.y -= 1;
    }
    None
}
fn free(w: &World, p: Vec3, k: &Kind) -> bool {
    for x in [-k.w, k.w] {
        for z in [-k.w, k.w] {
            for y in [0.05, k.h * 0.5, k.h] {
                if w.solid((p + Vec3::new(x, y, z)).floor().as_ivec3()) {
                    return false;
                }
            }
        }
    }
    true
}
impl Animal {
    fn new(kind: usize, k: &Kind, p: Vec3) -> Self {
        Self {
            kind,
            hp: k.hp,
            p,
            home: p,
            goal: None,
            wait: 0.,
            flee: 0.,
            hostile: false,
            cool: 0.,
            yaw: 0.,
            phase: 0.,
            gait: 0,
            hurt: 0.,
            action: 0,
            age: 2.,
            wind: 0.,
        }
    }
}
impl Fauna {
    pub fn danger(&self, eye: Vec3) -> bool {
        self.actors
            .iter()
            .any(|a| hunter(&self.kinds[a.kind].name) && a.p.distance_squared(eye) < 144.)
    }
    pub fn verify_cast(&mut self, w: &World, eye: Vec3, dir: Vec3) {
        let p = eye + dir * 2. - Vec3::Y * 0.8;
        for _ in 0..1000 {
            self.populate(w, eye, false)
        }
        println!("Daytime wild population {}", self.actors.len());
        self.actors.clear();
        for _ in 0..1000 {
            self.populate(w, eye, true)
        }
        println!("Nighttime wild population {}", self.actors.len());
        self.actors.clear();
        let mut survival = Survival::new(1337);
        self.actors.push(Animal::new(
            0,
            &self.kinds[0],
            eye + dir * 1.15 - Vec3::Y * 0.6,
        ));
        self.actors[0].wait = 1.;
        self.spawn = 1.;
        assert!(self.strike(w, &mut survival, 0, eye, dir));
        for _ in 0..8 {
            self.update(
                w,
                &mut survival,
                crate::survival::Frame {
                    eye,
                    dir,
                    dt: 0.01,
                    impact: 0.,
                    slot: 0,
                },
                false,
                0.,
                false,
            )
        }
        assert!(
            (self.actors[0].hp - 8.35).abs() < 0.001,
            "Java Fists first light vs 10 HP sheep"
        );
        assert!(self.actors[0].flee > 0.);
        self.actors.clear();
        assert_eq!(self.kinds.len(), 17);
        for k in &self.kinds {
            assert!(k.bones > 0);
            for (cycle, clip) in &k.clips {
                assert!(*cycle > 0. && clip.iter().all(|v| v.is_finite()));
            }
        }
        let mut a = Animal::new(0, &self.kinds[0], p);
        a.gait = 1;
        a.phase = 0.35;
        a.yaw = -0.55;
        self.actors.push(a);
        for (name, side) in [("GRUK", -1.3), ("BONELING", 1.3)] {
            let i = self.kinds.iter().position(|k| k.name == name).unwrap();
            let mut b = Animal::new(
                i,
                &self.kinds[i],
                p + dir.cross(Vec3::Y) * side + dir * 0.7 - Vec3::Y * 0.5,
            );
            b.yaw = -0.7;
            b.age = 0.26;
            self.actors.push(b);
        }
    }
    pub fn seed(&mut self, seed: i32) {
        self.rng = (seed as u64) ^ 0x5deece66d;
    }
    fn populate(&mut self, w: &World, eye: Vec3, night: bool) {
        if self.actors.len() >= MAX {
            return;
        }
        let rng = &mut self.rng;
        let dir = bearing(rng);
        let radius = 26. + random(rng) * 44.;
        let at = eye + dir * radius;
        let Some(p) = ground(w, at.with_y(506.), 506) else {
            return;
        };
        let cell = p.floor().as_ivec3();
        if p.y <= 114.5 || w.get(cell - IVec3::Y) > 6 {
            return;
        }
        let c = &w.chunks[&key(cell)];
        let bio = c.bio[((cell.x & 31) + 32 * (cell.z & 31)) as usize];
        let foes = self
            .actors
            .iter()
            .filter(|a| hunter(&self.kinds[a.kind].name))
            .count();
        let mode = if self.actors.len() - foes < 14 && !night && random(rng) >= 1. / 3. {
            usize::from(c.farm)
        } else if foes == 0
            && radius > 40.
            && !c.farm
            && random(rng) < 0.25 / if night { 5. } else { 7. }
        {
            2
        } else if foes < 5
            && radius >= 36.
            && !c.farm
            && random(rng) < 0.25
            && ((night && random(rng) < 1. / 3.)
                || (!night && radius > 45. && random(rng) < 1. / 26.))
        {
            3
        } else {
            return;
        };
        let kind = if mode == 3 {
            let roll = random(rng);
            let name = if !night || roll >= 0.68 {
                "GRUK"
            } else if roll < 0.40 {
                "BONELING"
            } else {
                "GLOB"
            };
            self.kinds.iter().position(|k| k.name == name).unwrap()
        } else {
            let pool = &self.table[bio as usize * 3 + mode];
            pool[(random(rng) * pool.len() as f32) as usize]
        };
        let Some(k) = self.kinds.get(kind) else {
            return;
        };
        if k.name == "GATOR" {
            return;
        }
        let n = if mode == 3 {
            if night { 1 } else { 2 }
        } else {
            k.herd[0] + (random(rng) * k.herd[1] as f32) as u32
        };
        for i in 0..n {
            let offset = bearing(rng) * (-2. * random(rng).max(1e-7).ln()).sqrt() * i as f32;
            let Some(pos) = ground(w, p + offset + Vec3::Y * 3., 9) else {
                continue;
            };
            if (pos.y - p.y).abs() > 4. || !free(w, pos, k) || self.actors.len() >= MAX {
                continue;
            }
            self.actors.push(Animal::new(kind, k, pos));
        }
    }
    fn aim(&self, w: &World, eye: Vec3, dir: Vec3, reach: f32) -> Option<usize> {
        let mut near = reach;
        let mut found = None;
        for (i, a) in self.actors.iter().enumerate() {
            let k = &self.kinds[a.kind];
            let b = Vec3::new(k.w, k.h * 0.5, k.w);
            let v = a.p + Vec3::Y * b.y - eye;
            let t0 = (v - b) / dir;
            let t1 = (v + b) / dir;
            let t = t0.min(t1).max_element().max(0.);
            if t < near
                && t <= t0.max(t1).min_element()
                && (1..=(t * 12.) as i32)
                    .all(|j| !w.solid((eye + dir * (j as f32 / 12.)).floor().as_ivec3()))
            {
                near = t;
                found = Some(i)
            }
        }
        found
    }
    pub fn strike(
        &mut self,
        w: &World,
        s: &mut Survival,
        slot: usize,
        eye: Vec3,
        dir: Vec3,
    ) -> bool {
        let [damage, from, cancel, reach, cost] = s.weapon(slot);
        if self.aim(w, eye, dir, 1.5 + reach).is_none() {
            return false;
        }
        if self.swing <= 0. && s.attack(cost) {
            self.hero.attack = 0.;
            self.swing = cancel;
            self.pending = Some((from, damage, reach, slot, s.weapon_id(slot)));
        }
        true
    }
    pub fn update(
        &mut self,
        w: &World,
        s: &mut Survival,
        frame: crate::survival::Frame,
        crouch: bool,
        speed: f32,
        night: bool,
    ) {
        let crate::survival::Frame { eye, dir, dt, .. } = frame;
        self.spawn -= dt;
        self.swing -= dt;
        if self.spawn <= 0. {
            self.spawn = 0.4;
            self.populate(w, eye, night)
        }
        if let Some((time, damage, reach, slot, id)) = self.pending {
            self.pending = None;
            if time > dt {
                self.pending = Some((time - dt, damage, reach, slot, id))
            } else if s.weapon_id(slot) == id
                && let Some(i) = self.aim(w, eye, dir, 1.5 + reach)
            {
                let a = &mut self.actors[i];
                let k = &self.kinds[a.kind];
                a.hp -= damage;
                a.hurt = 0.24;
                if a.hp <= 0. {
                    let mut msg = format!("{} defeated", k.name);
                    for &[item, lo, hi, chance] in &k.drops {
                        if random(&mut self.rng) * 100. < chance as f32 {
                            let n = lo + (random(&mut self.rng) * (hi + 1 - lo) as f32) as u32;
                            if !s.loot(item as u16, n as u16) {
                                msg.push_str("  Bag full")
                            }
                        }
                    }
                    s.hit(slot, id, msg);
                    self.actors.swap_remove(i);
                } else {
                    s.hit(
                        slot,
                        id,
                        format!("{}   {:.0} / {:.0}", k.name, a.hp.ceil(), k.hp),
                    );
                    if hunter(&k.name) || k.name == "BOAR" {
                        a.hostile = true
                    } else {
                        a.flee = 4. + 2. * random(&mut self.rng);
                        a.goal = Some(2. * a.p - eye)
                    }
                }
            }
        }
        self.actors.retain(|a| {
            eye.distance_squared(a.p) < 96. * 96.
                && w.chunks.contains_key(&key(a.p.floor().as_ivec3()))
        });
        let player = eye - Vec3::Y * 1.7;
        for a in &mut self.actors {
            let k = &self.kinds[a.kind];
            let rng = &mut self.rng;
            a.age += dt;
            a.wait -= dt;
            a.flee -= dt;
            a.cool -= dt;
            a.hurt = (a.hurt - dt).max(0.);
            let delta = player - a.p;
            let dist = delta.length();
            let face = delta.with_y(0.).normalize_or_zero();
            let (reach, chase) = match k.name.as_str() {
                "WOLF" => (20., 38.),
                "BEAR" => (6., 22.),
                "CAT" => (24., 38.),
                "GRUK" | "BONELING" | "GLOB" => (22., 38.),
                _ => (0., 38.),
            };
            if dist < reach {
                a.hostile = true
            } else if dist > chase {
                a.hostile = false
            }
            let wary = match k.name.as_str() {
                "DEER" => [4., 8., 14.],
                "RABBIT" => [2.5, 6., 10.],
                "HORSE" => [0., 0., 7.],
                _ => [0.; 3],
            };
            if !crouch
                && a.flee <= 0.
                && dist < wary[usize::from(speed > 2.) + usize::from(speed > 5.)]
            {
                a.flee = 4. + random(rng) * 2.;
                a.goal = Some(2. * a.p - player);
            }
            let mut v = Vec3::ZERO;
            if a.hostile {
                let gap = dist - k.w - 0.3;
                let range = match k.name.as_str() {
                    "BOAR" => 1.1,
                    "CAT" => 1.4,
                    _ => 1.3,
                };
                if a.wind > 0. {
                    a.wind -= dt;
                    if a.wind <= 0.
                        && gap < range
                        && (1..10).all(|j| {
                            !w.solid(
                                (a.p.lerp(player, j as f32 / 10.) + Vec3::Y * 0.6)
                                    .floor()
                                    .as_ivec3(),
                            )
                        })
                    {
                        s.struck(
                            k.damage
                                * k.blow[2]
                                * match a.action {
                                    3 => 0.85,
                                    5 => 0.5,
                                    _ => 1.,
                                },
                        )
                    }
                } else if a.cool <= 0. && gap < range + 0.5 {
                    a.age = 0.;
                    let roll = (random(rng) * 10.) as u8;
                    a.action = match (k.name.as_str(), roll) {
                        ("BOAR", 0..8) => 1,
                        ("BEAR", 0..6) | ("CAT", 0..6) | ("WOLF", 3..5) => 3,
                        ("BEAR", 6..8) => 2,
                        ("CAT", 6..8) | ("WOLF", 0..3) => 5,
                        _ => 0,
                    };
                    a.wind = if k.blow[0] > 0. {
                        k.blow[0]
                    } else {
                        [0.29, 0.36, 0.42, 0.30, 0.38, 0.29][a.action]
                    };
                    a.cool = if k.name == "BEAR" { 1.1 } else { 1.5 } + random(rng) * 1.4;
                    if k.blow[1] > 0. {
                        a.cool = a.cool.max(k.blow[1]);
                    }
                } else {
                    let want = if a.cool < 0.3 {
                        0.
                    } else if k.name == "BEAR" {
                        1.6
                    } else {
                        3.2
                    };
                    let forward = if gap > want + 1. {
                        k.run
                    } else if gap < want - 0.6 {
                        -k.walk * 1.6
                    } else {
                        0.
                    };
                    v = face * forward;
                    if a.cool > 0.3 && gap < 6. {
                        v += Vec3::new(-face.z, 0., face.x) * k.walk * 1.9
                    }
                }
                a.yaw = face.x.atan2(face.z);
            } else if a.wait <= 0. || a.flee > 0. {
                let goal = *a.goal.get_or_insert_with(|| {
                    let g = a.p + bearing(rng) * (3. + 9. * random(rng));
                    if g.distance(a.home) > 40. { a.home } else { g }
                });
                let delta = (goal - a.p).with_y(0.);
                if delta.length() < 0.8 {
                    a.goal = None;
                    a.wait = 2. + 7. * random(rng)
                } else {
                    v = delta.normalize() * if a.flee > 0. { k.run } else { k.walk };
                    a.yaw = v.x.atan2(v.z)
                }
            }
            if v != Vec3::ZERO {
                let next = a.p + v * dt;
                if let Some(p) = ground(w, next + Vec3::Y * 1.01, 4)
                    && free(w, p, k)
                    && w.get(p.floor().as_ivec3()) != 30
                {
                    a.p = p
                } else {
                    a.goal = None;
                    v = Vec3::ZERO
                }
            }
            a.gait = usize::from(v != Vec3::ZERO) + usize::from(v.length() > k.walk * 1.8);
            if a.gait == 0 && a.wait > 1. && !a.hostile {
                a.gait = 3
            }
            a.phase = (a.phase + dt / k.clips[a.gait].0).fract();
        }
        for i in 0..self.actors.len() {
            let (before, after) = self.actors.split_at_mut(i);
            let b = &mut after[0];
            if b.p.distance_squared(player) > 42. * 42. {
                continue;
            }
            let kb = &self.kinds[b.kind];
            for a in before {
                let ka = &self.kinds[a.kind];
                if a.p.y + ka.h <= b.p.y + 0.06 || b.p.y + kb.h <= a.p.y + 0.06 {
                    continue;
                }
                let delta = (b.p - a.p).with_y(0.);
                let d = delta.length();
                let r = ka.w + kb.w;
                if d >= r {
                    continue;
                }
                let push = if d < 1e-6 { Vec3::X } else { delta / d } * (r - d).min(0.23);
                let moved = free(w, a.p - push * 0.5, ka);
                if moved {
                    a.p -= push * 0.5
                }
                let rest = if moved { push * 0.5 } else { push };
                if free(w, b.p + rest, kb) {
                    b.p += rest
                } else if moved && free(w, a.p - rest, ka) {
                    a.p -= rest
                }
            }
        }
    }
}
fn hunter(name: &str) -> bool {
    matches!(
        name,
        "BEAR" | "WOLF" | "CAT" | "GATOR" | "GRUK" | "BONELING" | "GLOB"
    )
}

use std::io::{Read, Seek, SeekFrom};
fn integer(f: &mut std::io::BufReader<std::fs::File>) -> u32 {
    let mut b = [0; 4];
    f.read_exact(&mut b).unwrap();
    u32::from_be_bytes(b)
}
fn mesh_len(f: &mut std::io::BufReader<std::fs::File>) -> usize {
    let n = integer(f) as usize * 28 + integer(f) as usize * 4;
    f.seek_relative(-8).unwrap();
    n + 8
}
fn read_mesh(d: &Device, f: &mut std::io::BufReader<std::fs::File>) -> Mesh {
    let mut data = vec![0; mesh_len(f)];
    f.read_exact(&mut data).unwrap();
    mesh(d, &mut data.as_slice())
}
struct Outfit {
    offsets: std::collections::HashMap<u16, u64>,
    parts: Vec<Mesh>,
    clips: [(f32, Vec<f32>); 5],
    bones: usize,
}
struct Hero {
    file: std::io::BufReader<std::fs::File>,
    device: Device,
    worn: [u16; 6],
    gear: std::collections::HashMap<u16, Mesh>,
    outfits: [Outfit; 2],
    colors: [Vec<u32>; 2],
    phase: f32,
    gait: usize,
    attack: f32,
    show: bool,
    body: usize,
    hair: usize,
}
impl Hero {
    fn load(d: &Device) -> Self {
        let mut file = std::io::BufReader::new(
            std::fs::File::open(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/hero.hp1"),
            )
            .expect("Run hp.Heroes"),
        );
        assert_eq!(integer(&mut file), u32::from_be_bytes(*b"HPH2"));
        let colors = std::array::from_fn(|_| {
            (0..integer(&mut file))
                .map(|_| integer(&mut file))
                .collect()
        });
        let outfits = std::array::from_fn(|_| {
            let parts = (0..21).map(|_| read_mesh(d, &mut file)).collect();
            let mut offsets = std::collections::HashMap::new();
            loop {
                let id = integer(&mut file);
                if id == 0 {
                    break;
                }
                offsets.insert(id as u16, file.stream_position().unwrap());
                let len = mesh_len(&mut file);
                file.seek_relative(len as i64).unwrap();
            }
            let bones = integer(&mut file) as usize;
            let mut bytes = vec![0; 5 * (4 + bones * 12 * 32 * 4)];
            file.read_exact(&mut bytes).unwrap();
            let mut r = bytes.as_slice();
            assert!(bones * 3 + 2 <= ROWS);
            let clips = std::array::from_fn(|_| {
                (
                    scalar(&mut r),
                    (0..bones * 12 * 32).map(|_| scalar(&mut r)).collect(),
                )
            });
            Outfit {
                offsets,
                parts,
                clips,
                bones,
            }
        });
        Self {
            file,
            device: d.clone(),
            worn: [0; 6],
            gear: Default::default(),
            outfits,
            colors,
            phase: 0.,
            gait: 0,
            attack: 1.,
            show: false,
            body: 0,
            hair: 0,
        }
    }
    fn prepare(&mut self, rows: &mut [[f32; 4]], look: [u8; 4], eye: Vec3, dir: Vec3) {
        self.body = look[0] as usize % 2;
        self.hair = look[1] as usize % 15;
        let body = &self.outfits[self.body];
        let yaw = dir.x.atan2(dir.z);
        rows[0] = (eye - Vec3::Y * 1.7).extend(0.).to_array();
        rows[1] = [yaw.sin(), yaw.cos(), 0., 0.];
        for i in 0..2 {
            let c = &self.colors[i];
            rows[1][2 + i] = c[look[2 + i] as usize % c.len()] as f32;
        }
        let attack = self.attack < body.clips[4].0;
        let f = if attack {
            31. * self.attack / body.clips[4].0
        } else {
            32. * self.phase
        };
        let clip = &body.clips[if attack { 4 } else { self.gait }].1;
        let n = body.bones * 12;
        for j in 0..n {
            let a = f as usize % 32;
            let x = clip[n * a + j];
            rows[2 + j / 4][j % 4] = x + (clip[n * ((a + 1) % 32) + j] - x) * f.fract();
        }
    }
}
impl Fauna {
    pub fn hero(&mut self, w: &World, eye: Vec3, speed: f32, dt: f32) {
        let h = &mut self.hero;
        h.gait = if !w.solid((eye - Vec3::Y * 1.73).floor().as_ivec3()) {
            3
        } else if speed > 5. {
            2
        } else {
            usize::from(speed > 0.1)
        };
        let (cycle, _) = &h.outfits[h.body].clips[h.gait];
        h.phase = (h.phase + dt / cycle).fract();
        h.attack += dt;
    }
}
