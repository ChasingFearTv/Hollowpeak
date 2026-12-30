//! Authoritative creature and hero animation simulation. No GPU ownership.
#[path = "fauna_render.rs"]
mod render;
pub use render::{ActorView, FaunaRenderer};
use crate::{motion_scene::MotionScene, world::{World, key}};
use glam::{DVec3, IVec3, Vec3};
const MAX: usize = 32;
const ROWS: usize = 386;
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
    blow: [f32; 3],
    cycles: [f32; 10],
}
struct HeroMotion {
    cycles: [[f32; 5]; 2],
    phase: f32,
    gait: usize,
    attack: f32,
    previous_phase: f32,
    previous_gait: usize,
    previous_attack: f32,
}
impl HeroMotion {
    fn new(cycles: [[f32; 5]; 2]) -> Self {
        Self { cycles, phase: 0., gait: 0, attack: 1., previous_phase: 0., previous_gait: 0, previous_attack: 1. }
    }
}
struct Animal {
    kind: usize,
    hp: f32,
    p: Vec3,
    previous: Vec3,
    previous_yaw: f32,
    previous_phase: f32,
    previous_gait: usize,
    previous_age: f32,
    previous_action: usize,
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
    hero: HeroMotion,
    kinds: Vec<Kind>,
    table: Vec<Vec<usize>>,
    actors: Vec<Animal>,
    rng: u64,
    spawn: f32,
    swing: f32,
    pending: Option<(f32, f32, f32, usize, u16)>,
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
fn ground(w: &impl MotionScene, p: Vec3, depth: i32) -> Option<Vec3> {
    w.floor_surface(p,depth)
}
fn free(w: &impl MotionScene, p: Vec3, k: &Kind) -> bool {
    let p=p.as_dvec3();
    let width=f64::from(k.w);
    let height=f64::from(k.h);
    let lo=p-DVec3::new(width,0.,width)+DVec3::Y*0.005;
    let hi=p+DVec3::new(width,height,width);
    !w.body_blocked(lo,hi) && w.smooth_body_clear(p,width,height)
}
// Axis-parallel rays must not use 0/0 in the slab test. A ray starting
// inside the box has entry 0, including exact boundary contacts.
fn actor_entry(origin: Vec3, dir: Vec3, lo: Vec3, hi: Vec3, reach:f32)->Option<f32> {
    if !origin.is_finite() || !dir.is_finite() || !lo.is_finite() || !hi.is_finite()
        || !lo.cmple(hi).all() || !reach.is_finite() || reach < 0. || dir.length_squared()<1e-12 {return None;}
    let (mut near,mut far)=(0f32,reach);
    for i in 0..3 {
        if dir[i].abs()<1e-8 {
            if origin[i]<lo[i] || origin[i]>hi[i] {return None;}
        } else {
            let a=(lo[i]-origin[i])/dir[i];
            let b=(hi[i]-origin[i])/dir[i];
            near=near.max(a.min(b));far=far.min(a.max(b));
            if near>far {return None;}
        }
    }
    Some(near)
}
#[test]
fn actor_ray_parallel_and_inside() {
    assert_eq!(actor_entry(Vec3::new(0.,1.,1.),Vec3::X,Vec3::ONE,Vec3::splat(2.),4.),Some(1.));
    assert_eq!(actor_entry(Vec3::splat(1.5),Vec3::Y,Vec3::ONE,Vec3::splat(2.),4.),Some(0.));
    assert!(actor_entry(Vec3::ZERO,Vec3::Y,Vec3::ONE,Vec3::splat(2.),4.).is_none());
    assert!(actor_entry(Vec3::ONE,Vec3::Y,Vec3::ONE,Vec3::splat(2.),f32::NAN).is_none());
    assert!(actor_entry(Vec3::ONE,Vec3::Y,Vec3::splat(2.),Vec3::ONE,4.).is_none());
}
impl Animal {
    fn new(kind: usize, k: &Kind, p: Vec3) -> Self {
        Self {
            kind,
            hp: k.hp,
            p,
            previous: p,
            previous_yaw: 0.,
            previous_phase: 0.,
            previous_gait: 0,
            previous_age: 2.,
            previous_action: 0,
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
    pub fn reset_interpolation(&mut self) {
        self.hero.previous_phase = self.hero.phase;
        self.hero.previous_gait = self.hero.gait;
        self.hero.previous_attack = self.hero.attack;
        self.reset_actor_interpolation();
    }
    fn reset_actor_interpolation(&mut self) {
        for a in &mut self.actors {
            a.previous = a.p;
            a.previous_yaw = a.yaw;
            a.previous_phase = a.phase;
            a.previous_gait = a.gait;
            a.previous_age = a.age;
            a.previous_action = a.action;
        }
    }
    pub fn cancel_attack(&mut self) {
        self.pending = None;
        self.swing = 0.;
        self.hero.attack = 10.;
        self.reset_interpolation();
    }
    pub(crate) fn living_bounds(&self) -> impl Iterator<Item=(DVec3,DVec3)> + '_ {
        self.actors.iter().filter(|a| a.hp > 0.).map(|a| {
            let k = &self.kinds[a.kind];
            let p = a.p.as_dvec3();
            let width = f64::from(k.w);
            (p-DVec3::new(width,0.,width), p+DVec3::new(width,f64::from(k.h),width))
        })
    }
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
            assert!(k.cycles.iter().all(|cycle| *cycle > 0. && cycle.is_finite()));
        }
        let mut a = Animal::new(0, &self.kinds[0], p);
        a.gait = 1;
        a.phase = 0.35;
        a.yaw = -0.55;
        self.actors.push(a);
        let mut second = Animal::new(0, &self.kinds[0], p + dir.cross(Vec3::Y) * 2.2);
        second.gait = 1;
        second.phase = 0.65;
        self.actors.push(second);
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
        self.reset_interpolation();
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
            let Some(index) = self.kinds.iter().position(|k| k.name == name) else { return; };
            index
        } else {
            let pool = &self.table[bio as usize * 3 + mode];
            if pool.is_empty() { return; }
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
        for i in 0..n.min(MAX as u32) {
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
            let center=a.p+Vec3::Y*b.y;
            if let Some(t)=actor_entry(eye,dir,center-b,center+b,near)
                && t<near
                && (1..=(t*12.) as i32).all(|j| !w.solid_at((eye+dir*(j as f32/12.)).as_dvec3()))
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
            self.hero.previous_attack = 0.;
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
        self.reset_actor_interpolation();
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
                            !w.solid_at((a.p.lerp(player, j as f32 / 10.) + Vec3::Y * 0.6).as_dvec3())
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
            a.phase = (a.phase + dt / k.cycles[a.gait]).fract();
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

impl Fauna {
    pub fn hero(&mut self, w: &impl MotionScene, eye: Vec3, speed: f32, dt: f32, rig: u8) {
        let h = &mut self.hero;
        let body = usize::from(rig % 2);
        h.previous_phase = h.phase;
        h.previous_gait = h.gait;
        h.previous_attack = h.attack;
        h.gait = if !w.solid_at((eye - Vec3::Y * 1.74).as_dvec3()) {
            3
        } else if speed > 5. {
            2
        } else {
            usize::from(speed > 0.1)
        };
        let cycle = h.cycles[body][h.gait];
        h.phase = (h.phase + dt / cycle).fract();
        h.attack += dt;
    }
}

// Shortest arc yaw; cyclic phase always advances through the wrap.
fn blend_angle(a: f32, b: f32, t: f32) -> f32 {
    let pi = std::f32::consts::PI;
    a + ((b - a + pi).rem_euclid(2. * pi) - pi) * t
}
fn blend_cycle(a: f32, b: f32, t: f32) -> f32 {
    (a + (b - a).rem_euclid(1.) * t).fract()
}
#[test]
fn interpolation_wraps_without_reversing() {
    assert!((blend_angle(3.1, -3.1, 0.5) - std::f32::consts::PI).abs() < 1e-5);
    let phase = blend_cycle(0.95, 0.05, 0.5);
    assert!(phase.min(1. - phase) < 1e-5);
    assert_eq!(blend_cycle(0.2, 0.2, 0.5), 0.2);
}
