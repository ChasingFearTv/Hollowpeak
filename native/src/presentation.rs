//! Application-owned render preparation. The GPU consumes a frame description
//! and immutable actor state, never inventory, input or survival ownership.
use crate::{creative::Creative, fauna::ActorView, world::World};
use glam::{Vec2, Vec3};
use std::time::Instant;

pub struct FrameInput {
    pub authoritative_eye: Vec3,
    pub rendered_eye: Vec3,
    pub direction: Vec3,
    pub alpha: f32,
    pub capture: bool,
}
impl FrameInput {
    pub fn still(eye: Vec3, direction: Vec3, capture: bool) -> Self {
        Self { authoritative_eye: eye, rendered_eye: eye, direction, alpha: 1., capture }
    }
}
pub struct FrameView<'a> {
    pub authoritative_eye: Vec3,
    pub sight: Vec3,
    pub actor: ActorView,
    pub target: Option<Vec3>,
    pub seconds: f64,
    pub sky_time: f64,
    pub cloud_time: f64,
    pub crosshair: bool,
    pub underwater: bool,
    pub icons: &'a [[f32;4]],
    pub capture: bool,
}
pub struct Presentation {
    clock: Instant,
    bench: bool,
    icons: Vec<[f32;4]>,
}
impl Presentation {
    pub fn new(bench: bool) -> Self { Self { clock: Instant::now(), bench, icons: Vec::with_capacity(540) } }
    pub fn prepare(&mut self, game: &Creative, world: &World, size: Vec2, input: FrameInput) -> FrameView<'_> {
        let player = input.rendered_eye;
        let dir = input.direction;
        let (mut eye, mut sight) = (player, dir);
        let mut look = [0;4];
        if let Some(s) = &game.survival {
            look = s.travel.look;
            let preview = s.screen == 3;
            let distance = if preview { 2.6 } else { [0.,5.5,2.3][s.travel.camera as usize] };
            if distance > 0. {
                let axis = if preview { dir.with_y(0.).normalize_or_zero() } else { -dir };
                let side = dir.cross(Vec3::Y).normalize_or_zero();
                let delta = axis*distance + side*if preview {0.94}else{0.4} + Vec3::Y*if preview {-0.64}else{0.2};
                for i in 1..=64 {
                    let p = player + delta*(i as f32/64.);
                    if [p,p+side*0.13,p-side*0.13,p-Vec3::Y*0.12].iter().any(|v| world.solid_at(v.as_dvec3())) { break; }
                    eye = p;
                }
                let candidate = if preview {-axis} else {(player+dir*3.-eye).normalize_or_zero()};
                if candidate.length_squared() > 0. { sight = candidate; }
            }
        }
        let seconds = self.clock.elapsed().as_secs_f64();
        let default_time = if self.bench {0.42} else {0.32+seconds/1200.};
        let sky_time = if self.bench {0.42} else {game.survival.as_ref().map_or(default_time, |s|s.travel.time)};
        let cloud_time = game.survival.as_ref().map_or(default_time, |s| f64::from(s.travel.day)+s.travel.time);
        let (wear,hide_mask)=game.survival.as_ref().map_or(([0;6],0),|s|s.outfit());
        self.icons.clear();
        if !self.bench || game.open { game.layout(size, &mut self.icons); }
        FrameView {
            authoritative_eye: input.authoritative_eye, sight,
            actor: ActorView { eye, player, direction:dir, look, alpha:input.alpha, wear, hide_mask },
            target: world.pick_at(input.authoritative_eye,dir,game.reach()).map(|p| p.0.as_vec3()),
            seconds, sky_time, cloud_time, crosshair: !game.open, underwater: world.water_at_point(eye), icons: &self.icons, capture:input.capture,
        }
    }
}

#[test]
fn benchmark_frame_does_not_mutate_game_or_emit_hidden_slots() {
    use crate::world::World;
    let w = World { chunks: Default::default(), solid_ids:[0;256], collision:None, ray_rules:None, start:Vec3::ZERO };
    // Test-only constructor stays next to private gameplay fields.
    let mut game=crate::creative::test_creative();
    let size=Vec2::new(1280.,720.);
    let mut p=Presentation::new(true);
    let eye=Vec3::new(1.,10.,1.);
    let f=p.prepare(&game,&w,size,FrameInput::still(eye,Vec3::X,false));
    assert!(!f.underwater); assert!(f.icons.is_empty()); assert!(f.crosshair); assert_eq!(f.sky_time,0.42);
    assert_eq!(f.actor.eye,eye); assert_eq!(f.actor.player,eye); assert_eq!(f.authoritative_eye,eye);
    assert_eq!(f.sight,Vec3::X); assert_eq!(f.target,None);
    game.open=true;
    let f=p.prepare(&game,&w,size,FrameInput{authoritative_eye:eye,rendered_eye:eye+Vec3::X, direction:Vec3::X,alpha:0.5,capture:true});
    assert!(!f.crosshair); assert_eq!(f.icons.len(),19); assert!(f.capture);
    assert_eq!(f.actor.eye,eye+Vec3::X); assert_eq!(f.actor.alpha,0.5);
    assert_eq!(game.selected,3);
}
