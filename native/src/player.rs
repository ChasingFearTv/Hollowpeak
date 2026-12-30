use crate::{motion_scene::MotionScene, world::World};
#[cfg(test)]
use crate::world::key;
use glam::{DVec3, IVec3, Vec3};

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
    pub(crate) fn body(eye: Vec3) -> (glam::DVec3, glam::DVec3) {
        let eye = eye.as_dvec3();
        (eye - glam::DVec3::new(0.29, 1.6999, 0.29), eye + glam::DVec3::new(0.29, 0.18, 0.29))
    }
    fn boxes_blocked(w: &impl MotionScene, eye: Vec3) -> bool {
        let (lo, hi) = Self::body(eye);
        w.body_blocked(lo, hi)
    }
    fn blocked(w: &impl MotionScene, eye: Vec3) -> bool {
        Self::boxes_blocked(w,eye) || !w.smooth_body_clear(eye.as_dvec3()-DVec3::Y*1.7,0.29,1.88)
    }
    fn smooth_ground(w: &impl MotionScene, eye: Vec3) -> bool {
        w.smooth_contact(eye.as_dvec3()-DVec3::Y*(1.7-0.29+0.012),0.29)
            .is_some_and(|g| g.normal[1]>0.52)
    }
    // Port the original Mover's three-sphere density response, preserving
    // the native controller's body size and swept discrete-shape motion.
    // Keep all work bounded and reject corrections through hard boxes.
    fn resolve_smooth(&mut self, w: &impl MotionScene, was_ground: bool, before: Vec3) {
        let mut grounded = false;
        for _ in 0..3 {
            let mut any = false;
            for (q, h) in [0.29,0.94,1.59].into_iter().enumerate() {
                let center=self.eye.as_dvec3()+DVec3::Y*(h-1.7);
                let Some(g)=w.smooth_contact(center,0.29) else { continue; };
                any=true;
                let n=DVec3::from_array(g.normal);
                if q==0 && n.y>0.52 {
                    let lift=(g.depth/n.y.max(0.52)).min(0.5) as f32;
                    let (next,hit)=Self::move_axis(w,self.eye,1,lift);
                    if !hit {
                        self.eye=next;
                        grounded=true;
                        if self.speed<0. {
                            self.impact=self.impact.max(-self.speed);
                            self.speed=0.;
                        }
                    }
                } else {
                    if n.y< -0.4 {
                        let (next,hit)=Self::move_axis(w,self.eye,1,-g.depth.min(0.1) as f32);
                        if !hit { self.eye=next; }
                        if self.speed>0. { self.speed=0.; }
                    }
                    let l=n.x.hypot(n.z);
                    if l>0.05 {
                        let shift=n*g.depth.min(0.2);
                        let (x,bx)=Self::move_axis(w,self.eye,0,shift.x as f32);
                        let (z,bz)=Self::move_axis(w,x,2,shift.z as f32);
                        if !bx && !bz { self.eye=z; }
                        self.wall=true;
                        let into=f64::from(self.velocity.x)*n.x+f64::from(self.velocity.z)*n.z;
                        if into<0. {
                            let k=into/(l*l)*0.9;
                            self.velocity.x-=(n.x*k) as f32;
                            self.velocity.z-=(n.z*k) as f32;
                        }
                        if q==0 && n.y>0. && n.y<=0.52 && self.speed<0. { self.speed*=0.92; }
                    }
                }
            }
            if !any { break; }
        }
        if was_ground && !grounded && self.speed<=0. && self.speed> -4. {
            // Stay attached to shallow downhill surfaces, as in Mover.one.
            for u in [0.04f64,0.10,0.16,0.22,0.28,0.34,0.40] {
                let probe=self.eye-Vec3::Y*u as f32;
                if Self::boxes_blocked(w,probe) { break; }
                if let Some(g)=w.smooth_contact(probe.as_dvec3()-DVec3::Y*(1.7-0.29),0.29)
                    && g.normal[1]>0.52 {
                    let (next,hit)=Self::move_axis(w,self.eye,1,-(u-g.depth).max(0.) as f32);
                    if !hit { self.eye=next; self.speed=0.; }
                    break;
                }
            }
        }
        // Conservative escape when a smooth correction is constrained by a
        // nearby constructed block. Never knowingly move a clear body center
        // into the terrain. Existing pre-overlap recovery is still separate.
        if Self::blocked(w,self.eye) && !Self::blocked(w,before) {
            self.eye=before;
            self.speed=0.;
            self.velocity=Vec3::ZERO;
        }
    }
    fn move_axis(w: &impl MotionScene, eye: Vec3, axis: usize, delta: f32) -> (Vec3, bool) {
        let (lo, hi) = Self::body(eye);
        let allowed = w.sweep_body(lo, hi, axis, f64::from(delta));
        let hit = (allowed - f64::from(delta)).abs() > 1e-9;
        let mut next = eye;
        // Keep a tiny contact gap so rounding back to f32 cannot embed the body.
        let safe = if hit { allowed.signum() * (allowed.abs() - 0.0001).max(0.) } else { allowed };
        let wanted = f64::from(eye[axis]) + safe;
        let rounded = wanted as f32;
        // Round toward the starting position, never through the contact plane.
        next[axis] = if delta > 0. && f64::from(rounded) > wanted {
            rounded.next_down()
        } else if delta < 0. && f64::from(rounded) < wanted {
            rounded.next_up()
        } else { rounded };
        if hit && Self::boxes_blocked(w, next) { (eye, true) } else { (next, hit) }
    }
    // Original Mover's .62 m step-up allowance, with swept clearance above,
    // across and down to the actual supporting surface.
    fn step_up(w: &impl MotionScene, eye: Vec3, next: Vec3) -> Option<Vec3> {
        let delta = next - eye;
        for lift in [0.13, 0.255, 0.38, 0.505, 0.62, 1.02] {
            if lift>0.62 {
                let feet=next.as_dvec3()-DVec3::Y*1.7;
                if !w.terraced(feet-DVec3::new(0.29,-0.02,0.29),feet+DVec3::new(0.29,0.97,0.29)) {break;}
            }
            let (raised, ceiling) = Self::move_axis(w, eye, 1, lift);
            if ceiling { break; }
            let (x, bx) = Self::move_axis(w, raised, 0, delta.x);
            let (z, bz) = Self::move_axis(w, x, 2, delta.z);
            if bx || bz { continue; }
            let (floor, grounded) = Self::move_axis(w, z, 1, -lift);
            if grounded && !Self::blocked(w, floor) { return Some(floor); }
        }
        None
    }
    fn follow_terraces(&mut self,w:&impl MotionScene,was_ground:bool) {
        if !was_ground || self.speed>0. || self.speed<= -4. || Self::blocked(w,self.eye-Vec3::Y*0.01) {return;}
        let (lower,hit)=Self::move_axis(w,self.eye,1,-1.02);
        let gap=self.eye.y-lower.y;
        if hit && gap>0. && gap<=1.02 {
            let feet=lower.as_dvec3()-DVec3::Y*1.7;
            if w.terraced(feet-DVec3::new(0.29,0.1,0.29),feet+DVec3::new(0.29,f64::from(gap)-0.01,0.29)) {
                self.eye=lower;self.speed=0.;
            }
        }
    }
    // Java spawn points can lie on a cell boundary. Check the whole body footprint.
    pub fn spawn(w: &World) -> std::io::Result<Self> {
        let mut player = Self::new(w.start);
        if !player.eye.is_finite() || !(1. ..=511.).contains(&player.eye.y)
            || !w.loaded_at(player.eye) {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Spawn outside loaded world"));
        }
        while Self::blocked(w, player.eye) && player.eye.y < 510. {
            player.eye.y += 1.;
        }
        if Self::blocked(w, player.eye) {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "No clear space above spawn"));
        }
        Ok(player)
    }
    pub fn toggle(&mut self, w: &impl MotionScene) {
        if !self.fly || !Self::blocked(w, self.eye) {
            self.fly = !self.fly;
            self.velocity = Vec3::ZERO;
            self.speed = 0.
        }
    }
    pub fn advance(&mut self, w: &impl MotionScene, input: Vec3, dt: f32) {
        self.impact = 0.;
        if !input.is_finite() || !dt.is_finite() || dt <= 0. || !self.eye.is_finite() { return; }
        const STEP: f32 = 1. / 120.;
        self.remaining += dt.min(0.05);
        while self.remaining >= STEP {
            self.remaining -= STEP;
            if self.fly {
                let next = self.eye + input.normalize_or_zero() * STEP * 8.;
                if w.loaded_at(next) {
                    self.eye = next;
                    self.eye.y = self.eye.y.clamp(1., 511.)
                }
                continue;
            }
            // Mover.medium samples relative to the feet. Player.move uses hysteresis at the surface.
            let mut wet = 0.;
            for (h, weight) in [(0.15, 0.3), (1.70 * 0.55, 0.4), (1.70 * 0.85, 0.3)] {
                if w.water_at((self.eye - Vec3::Y * (1.7 - h)).floor().as_ivec3()) {
                    wet += weight;
                }
            }
            self.swim = wet > if self.swim { 0.35 } else { 0.55 };
            let before = self.eye;
            let grounded = self.speed <= 0. && (Self::blocked(w, self.eye - Vec3::Y * 0.01) || Self::smooth_ground(w,self.eye));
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
                let delta = v[axis] * STEP;
                if delta == 0. { continue; }
                let (resolved, hit) = Self::move_axis(w, self.eye, axis, delta);
                if !hit {
                    self.eye = resolved;
                    continue;
                }
                if axis != 1 {
                    let mut target = self.eye;
                    target[axis] += delta;
                    if grounded && !self.swim && self.speed <= 0.5
                        && let Some(stepped) = Self::step_up(w, self.eye, target)
                    {
                        self.eye = stepped;
                        continue;
                    }
                    self.eye = resolved;
                    self.wall = true;
                    self.velocity[axis] = 0.;
                } else {
                    if self.speed < 0. {
                        self.impact = self.impact.max(-self.speed);
                    }
                    self.eye = resolved;
                    self.speed = 0.;
                }
            }
            if w.has_smooth_terrain() { self.resolve_smooth(w,grounded,before); }
            else if !self.swim && (self.eye-before).with_y(0.).length_squared()>0. { self.follow_terraces(w,grounded); }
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

#[cfg(test)]
mod shape_tests {
    use super::*;
    use crate::{collision::{self, CollisionTable}, world::{Chunk, index}};
    fn test_world() -> World {
        let slab = [[0., 0., 0., 1., 0.5, 1.]];
        let fence = [[0.36, 0., 0.36, 0.64, 1.3, 0.64]];
        let bytes = collision::fixture(&[&[], collision::FULL, &slab, &fence], |v| match v { 80 => 1, 336 => 2, 3664 => 3, _ => 0 });
        let mut w = World {
            chunks: Default::default(), solid_ids: [0; 256], start: Vec3::new(3.5, 2.7, 3.5),
            collision: Some(CollisionTable::read(&mut &bytes[..]).unwrap()), ray_rules: None,
        };
        w.solid_ids[80] = 1;
        w.chunks.insert(glam::IVec2::ZERO, Chunk { bio: [0; 1024], farm: false, cells: vec![0; 32*32*512], density: vec![0; 32*32*512] });
        let c = w.chunks.get_mut(&glam::IVec2::ZERO).unwrap();
        for x in 0..32 { for z in 0..32 { c.cells[index(IVec3::new(x, 0, z))] = 80; } }
        c.cells[index(IVec3::new(4, 1, 3))] = 336;
        c.cells[index(IVec3::new(8, 1, 3))] = 3664;
        w
    }
    #[test]
    fn lands_on_half_block_and_fence_at_actual_height() {
        let w = test_world();
        for (x, y) in [(4.5, 3.2), (8.5, 4.0)] {
            let mut p = Player::new(Vec3::new(x, 8., 3.5));
            for _ in 0..240 { p.advance(&w, Vec3::ZERO, 0.01); }
            assert!((p.eye.y - y).abs() < 0.002, "expected {y}, got {}", p.eye.y);
            assert!(!Player::blocked(&w, p.eye));
        }
    }
    #[test]
    fn walks_onto_slab_but_not_fence_or_low_ceiling() {
        let mut w = test_world();
        let mut p = Player::new(w.start);
        for _ in 0..35 { p.advance(&w, Vec3::X, 0.01); }
        assert!(p.eye.x > 4.0 && (p.eye.y - 3.2).abs() < 0.002, "{:?}", p.eye);
        let eye = Vec3::new(7.07, 2.7, 3.5);
        assert!(Player::step_up(&w, eye, Vec3::new(8.1, 2.7, 3.5)).is_none());
        w.chunks.get_mut(&glam::IVec2::ZERO).unwrap().cells[index(IVec3::new(3, 3, 3))] = 80;
        assert!(Player::step_up(&w, w.start, Vec3::new(4.0, 2.7, 3.5)).is_none());
    }
    #[test]
    fn swept_motion_stops_at_thin_panel_and_bad_input_is_ignored() {
        let mut w = test_world();
        // A narrow panel that can be crossed by a single attempted movement.
        let panel = [[0.48, 0., 0., 0.52, 1., 1.]];
        let raw = collision::fixture(&[&[], collision::FULL, &panel], |v| match v {80 => 1, 500 => 2, _ => 0});
        w.collision = Some(CollisionTable::read(&mut &raw[..]).unwrap());
        w.chunks.get_mut(&glam::IVec2::ZERO).unwrap().cells[index(IVec3::new(10, 1, 3))] = 500;
        let allowed = w.sweep_body(glam::DVec3::new(9.5, 1.1, 3.4), glam::DVec3::new(9.9, 1.9, 3.6), 0, 1.5);
        assert!((allowed - 0.58).abs() < 1e-6, "{allowed}");
        let reverse = w.sweep_body(glam::DVec3::new(11., 1.1, 3.4), glam::DVec3::new(11.4, 1.9, 3.6), 0, -1.5);
        assert!((reverse + 0.48).abs() < 1e-6, "{reverse}");
        let mut p = Player::new(w.start);
        p.advance(&w, Vec3::splat(f32::NAN), 0.04);
        p.advance(&w, Vec3::Y, f32::NAN);
        assert_eq!(p.eye, w.start);
    }
    #[test]
    fn natural_cubic_steps_allow_one_block_but_constructed_walls_do_not() {
        let mut w=test_world();
        let bytes=collision::fixture(&[&[],collision::FULL], |v| if v==1||v==80 {1}else{0});
        w.collision=Some(CollisionTable::read(&mut &bytes[..]).unwrap());
        let mut meta=[0u8;513];meta[0]=1;meta[2]=1;
        w.ray_rules=Some(crate::ray::RayRules::read(&mut &meta[..],5).unwrap());
        let c=w.chunks.get_mut(&glam::IVec2::ZERO).unwrap();
        c.cells.fill(0);
        for x in 0..32 {for z in 0..32 {c.cells[index(IVec3::new(x,0,z))]=1;}}
        c.cells[index(IVec3::new(4,1,3))]=1;
        let eye=Vec3::new(3.69,2.7,3.5);let target=eye+Vec3::X*0.1;
        let stepped=Player::step_up(&w,eye,target).expect("natural step");
        assert!((stepped.y-3.7).abs()<0.002);
        w.chunks.get_mut(&glam::IVec2::ZERO).unwrap().cells[index(IVec3::new(4,1,3))]=80;
        assert!(Player::step_up(&w,eye,target).is_none());
    }
    fn smooth_world() -> World {
        let mut w=test_world();
        let bytes=collision::fixture(&[&[],collision::FULL], |v| if v==1 {1}else{0});
        w.collision=Some(CollisionTable::read(&mut &bytes[..]).unwrap());
        let mut meta=[0u8;513]; meta[2]=1; // air + block 1 smooth
        w.ray_rules=Some(crate::ray::RayRules::read(&mut &meta[..],5).unwrap());
        let c=w.chunks.get_mut(&glam::IVec2::ZERO).unwrap();
        c.cells.fill(0); c.density.fill(-100);
        for x in 0..32 { for z in 0..32 { for y in 0..=10 {
            let i=index(IVec3::new(x,y,z));
            c.cells[i]=1; c.density[i]=if y==10 {20+(x/4) as i8*5}else{100};
        } } }
        w.start=Vec3::new(5.5,15.,5.5);
        w
    }
    #[test]
    fn smooth_ground_landing_and_jump_use_density_not_full_cube() {
        let w=smooth_world();
        let floor=w.floor_surface(w.start,10).unwrap().y;
        assert!(floor>10.5 && floor<11.);
        let mut p=Player::new(w.start);
        for _ in 0..240 { p.advance(&w,Vec3::ZERO,0.01); }
        assert!((p.eye.y-(floor+1.7)).abs()<0.025,"floor={floor} eye={:?}",p.eye);
        let before=p.eye;
        p.advance(&w,Vec3::Y,0.04);
        assert!(p.eye.y>before.y+0.05);
        for _ in 0..240 { p.advance(&w,Vec3::ZERO,0.01); }
        assert!((p.eye.y-before.y).abs()<0.025);
    }
    #[test]
    fn smooth_walk_and_point_queries_keep_fractional_height() {
        let w=smooth_world();
        let a=w.floor_surface(Vec3::new(5.5,15.,5.5),10).unwrap();
        let b=w.floor_surface(Vec3::new(19.5,15.,5.5),10).unwrap();
        assert!(b.y>a.y);
        let mut p=Player::new(a+Vec3::Y*1.7);
        for _ in 0..160 { p.advance(&w,Vec3::X,0.01); }
        let floor=w.floor_surface(p.eye,4).unwrap();
        assert!(p.eye.x>a.x+3.);
        assert!((p.eye.y-floor.y-1.7).abs()<0.08,"{:?}, {floor:?}",p.eye);
        assert!(!w.solid_at(a.as_dvec3()+DVec3::Y*0.02));
        assert!(w.solid_at(a.as_dvec3()-DVec3::Y*0.02));
        assert!(w.floor_surface(Vec3::new(40.,20.,3.),10).is_none());
    }
    #[test]
    fn overhang_and_unloaded_chunks_block_at_boundaries() {
        let w = test_world();
        assert!(w.body_blocked(glam::DVec3::new(8.4, 2.1, 3.4), glam::DVec3::new(8.6, 2.7, 3.6)));
        assert!(w.body_blocked(glam::DVec3::new(31.8, 2., 2.), glam::DVec3::new(32.1, 3., 3.)));
        assert!(!w.body_blocked(glam::DVec3::new(31.0, 2., 2.), glam::DVec3::new(31.9, 3., 3.)));
    }
}

#[cfg(test)]
mod scene_tests {
    use super::*;
    use crate::{box_sweep, smooth_contact::Contact};

    // An analytic platform and wall, deliberately not aligned to voxel cells.
    // This exercises the real controller without allocating a chunk or a GPU.
    struct BoxScene {
        boxes: [(DVec3, DVec3); 2],
    }
    impl MotionScene for BoxScene {
        fn body_blocked(&self, lo: DVec3, hi: DVec3) -> bool {
            self.boxes.iter().any(|&(a,b)| lo.cmplt(b).all() && hi.cmpgt(a).all())
        }
        fn sweep_body(&self, lo: DVec3, hi: DVec3, axis: usize, delta: f64) -> f64 {
            self.boxes.iter().fold(delta, |allowed, &(a,b)| {
                box_sweep::limit(lo.to_array(),hi.to_array(),a.to_array(),b.to_array(),axis,delta,allowed)
            })
        }
        fn smooth_body_clear(&self, _: DVec3, _: f64, _: f64) -> bool { true }
        fn smooth_contact(&self, _: DVec3, _: f64) -> Option<Contact> { None }
        fn has_smooth_terrain(&self) -> bool { false }
        fn terraced(&self, _: DVec3, _: DVec3) -> bool { false }
        fn loaded_at(&self, _: Vec3) -> bool { true }
        fn water_at(&self, _: IVec3) -> bool { false }
        fn floor_surface(&self, _: Vec3, _: i32) -> Option<Vec3> { None }
        fn solid_at(&self, p: DVec3) -> bool {
            self.boxes.iter().any(|&(a,b)| p.cmpge(a).all() && p.cmple(b).all())
        }
    }
    #[test]
    fn controller_lands_and_stops_in_non_voxel_scene() {
        let scene = BoxScene { boxes: [
            (DVec3::new(10.,1.125,10.), DVec3::new(20.,2.375,20.)),
            (DVec3::new(14.125,2.375,10.), DVec3::new(14.25,8.,20.)),
        ] };
        let mut p = Player::new(Vec3::new(12.,8.,12.));
        for _ in 0..240 { p.advance(&scene, Vec3::ZERO, 0.01); }
        assert!((p.eye.y - 4.075).abs() < 0.002);
        for _ in 0..120 { p.advance(&scene, Vec3::X, 0.01); }
        assert!((p.eye.x - (14.125-0.29)).abs() < 0.002);
        assert!(!Player::blocked(&scene, p.eye));
        let before = p.eye.y;
        p.advance(&scene, Vec3::Y, 0.04);
        assert!(p.eye.y > before);
    }
}
