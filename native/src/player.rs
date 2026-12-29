use crate::world::{World, key};
use glam::{IVec3, Vec3};

pub struct Player {
    pub impact: f32,
    pub eye: Vec3,
    pub fly: bool,
    pub sprint: bool,
    pub pace: f32,
    pub eating: bool,
    pub swim: bool,
    velocity: Vec3,
    coyote: f32,
    held: bool,
    wall: bool,
    speed: f32,
    remaining: f32,
}

impl Player {
    pub fn new(eye: Vec3) -> Self {
        Self {
            eye,
            impact: 0.,
            fly: false,
            sprint: false,
            pace: 1.,
            eating: false,
            swim: false,
            velocity: Vec3::ZERO,
            coyote: 0.,
            held: false,
            wall: false,
            speed: 0.,
            remaining: 0.,
        }
    }
    fn bounds(eye: Vec3) -> (IVec3, IVec3) {
        (
            (eye - Vec3::new(0.29, 1.6999, 0.29)).floor().as_ivec3(),
            (eye + Vec3::new(0.29, 0.18, 0.29)).floor().as_ivec3(),
        )
    }
    pub fn overlaps(&self, p: IVec3) -> bool {
        let (lo, hi) = Self::bounds(self.eye);
        p.cmpge(lo).all() && p.cmple(hi).all()
    }
    fn blocked(w: &World, eye: Vec3) -> bool {
        let (lo, hi) = Self::bounds(eye);
        if lo.y < 0 || hi.y >= 512 {
            return true;
        }
        for x in lo.x..=hi.x {
            for z in lo.z..=hi.z {
                for y in lo.y..=hi.y {
                    if w.solid(IVec3::new(x, y, z)) {
                        return true;
                    }
                }
            }
        }
        false
    }
    // Java spawn points can lie on a cell boundary. Check the whole body footprint.
    pub fn spawn(w: &World) -> Self {
        let mut player = Self::new(w.start);
        while Self::blocked(w, player.eye) && player.eye.y < 510. {
            player.eye.y += 1.;
        }
        assert!(!Self::blocked(w, player.eye), "No clear space above spawn");
        player
    }
    pub fn toggle(&mut self, w: &World) {
        if !self.fly || !Self::blocked(w, self.eye) {
            self.fly = !self.fly;
            self.velocity = Vec3::ZERO;
            self.speed = 0.
        }
    }
    pub fn advance(&mut self, w: &World, input: Vec3, dt: f32) {
        self.impact = 0.;
        const STEP: f32 = 1. / 120.;
        self.remaining += dt.min(0.05);
        while self.remaining >= STEP {
            self.remaining -= STEP;
            if self.fly {
                let next = self.eye + input.normalize_or_zero() * STEP * 8.;
                if w.chunks.contains_key(&key(next.floor().as_ivec3())) {
                    self.eye = next;
                    self.eye.y = self.eye.y.clamp(1., 511.)
                }
                continue;
            }
            // Mover.medium samples relative to the feet. Player.move uses hysteresis at the surface.
            let mut wet = 0.;
            for (h, weight) in [(0.15, 0.3), (1.70 * 0.55, 0.4), (1.70 * 0.85, 0.3)] {
                if w.get((self.eye - Vec3::Y * (1.7 - h)).floor().as_ivec3()) == 30 {
                    wet += weight;
                }
            }
            self.swim = wet > if self.swim { 0.35 } else { 0.55 };
            let grounded = self.speed <= 0. && Self::blocked(w, self.eye - Vec3::Y * 0.01);
            self.coyote = if grounded { 0.12 } else { self.coyote - STEP };
            let hold = input.y > 0.;
            let dir = Vec3::new(input.x, 0., input.z).normalize_or_zero();
            let moving = dir != Vec3::ZERO;
            let (speed, accel) = if self.swim {
                let up = if hold {
                    2.7
                } else if input.y < 0. {
                    -2.8
                } else if wet > 0.95 {
                    1.
                } else if wet > 0.6 {
                    0.35
                } else {
                    -0.5
                };
                self.speed += (up - self.speed) * STEP * 5.;
                if hold && self.wall && wet < 0.95 {
                    self.speed = 7.2
                }
                (if self.sprint { 4.8 } else { 3.1 }, 4.)
            } else {
                if hold && !self.held && self.coyote > 0. {
                    self.speed = 8.;
                    self.coyote = 0.;
                }
                let gravity = if self.speed > 0. && !hold && !grounded {
                    30.
                } else {
                    22.
                };
                self.speed = (self.speed - gravity * STEP).max(-32.);
                let s: f32 = if input.y < 0. {
                    2.
                } else if self.sprint {
                    6.9 * 1.12
                } else {
                    4.4
                };
                let s = s * self.pace;
                let s = if self.eating { s * 0.55 } else { s };
                if grounded {
                    (s, if moving { 13. } else { 15. })
                } else {
                    (s.max(3.6), if moving { 2.6 } else { 0.5 })
                }
            };
            self.held = hold;
            self.wall = false;
            self.velocity += (dir * speed - self.velocity) * (1. - (-accel * STEP).exp());
            let mut v = self.velocity;
            v.y = self.speed;
            for axis in [0, 2, 1] {
                let mut next = self.eye;
                next[axis] += v[axis] * STEP;
                if !Self::blocked(w, next) {
                    self.eye = next;
                    continue;
                }
                if axis != 1 {
                    self.wall = true;
                    self.velocity[axis] = 0.;
                }
                if axis == 1 {
                    // Stop flush on the floor so jumping works after a long fall.
                    if self.speed < 0. {
                        self.impact = self.impact.max(-self.speed);
                        self.eye.y = (next.y - 1.6999).floor() + 2.7
                    }
                    self.speed = 0.;
                }
            }
        }
    }
}

#[test]
#[ignore = "requires hp.Export"]
fn jump_and_land() {
    let w = World::decode(&std::fs::read("target/forest.hp1").unwrap()).unwrap();
    let mut p = Player::new(w.start);
    assert!(!Player::blocked(&w, p.eye));
    p.advance(&w, Vec3::Y, 0.04);
    assert!(p.eye.y > w.start.y);
    for _ in 0..120 {
        p.advance(&w, Vec3::ZERO, 0.01)
    }
    assert!((p.eye.y - w.start.y).abs() < 0.001);
}

#[test]
#[ignore = "requires hp.Export"]
fn swim_and_dive() {
    let mut w = World::decode(&std::fs::read("target/forest.hp1").unwrap()).unwrap();
    let mut p = Player::new(w.start + Vec3::Y * 5.);
    for y in -4..=3 {
        let cell = p.eye.floor().as_ivec3() + IVec3::Y * y;
        w.chunks.get_mut(&key(cell)).unwrap().cells[crate::world::index(cell)] = 30;
    }
    let start = p.eye.y;
    for _ in 0..10 {
        p.advance(&w, Vec3::Y, 0.04)
    }
    assert!(p.swim && p.eye.y > start);
    for _ in 0..20 {
        p.advance(&w, -Vec3::Y, 0.04)
    }
    assert!(p.swim && p.eye.y < start);
}
