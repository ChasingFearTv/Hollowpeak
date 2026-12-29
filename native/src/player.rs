use crate::world::{World, key};
use glam::{IVec3, Vec3};

pub struct Player {
    pub impact: f32,
    pub eye: Vec3,
    pub fly: bool,
    speed: f32,
    remaining: f32,
}

impl Player {
    pub fn new(eye: Vec3) -> Self {
        Self {
            eye,
            impact: 0.,
            fly: false,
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
            if input.y > 0. && self.speed <= 0. && Self::blocked(w, self.eye - Vec3::Y * 0.01) {
                self.speed = 7.2
            }
            self.speed = (self.speed - 19. * STEP).max(-32.);
            let mut v = Vec3::new(input.x, 0., input.z).normalize_or_zero() * 4.6;
            v.y = self.speed;
            for axis in [0, 2, 1] {
                let mut next = self.eye;
                next[axis] += v[axis] * STEP;
                if !Self::blocked(w, next) {
                    self.eye = next;
                    continue;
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
