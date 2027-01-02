//! One authoritative gameplay step, independent of render submission.
//! Fauna owns CPU state; rendering receives only an immutable view.
use crate::{fauna::Fauna, player::Player, stream::Stream, survival::{Frame, Survival}, timing::TICK_SECONDS, world::World};
use glam::Vec3;
use std::io;

#[derive(Clone, Copy)]
pub struct Controls {
    pub horizontal: Vec3,
    pub up: bool,
    pub down: bool,
    pub sprint: bool,
    pub crouch: bool,
    pub direction: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub slot: usize,
}

#[derive(Default)]
pub struct GameplayClock {
    autosave: f32,
    growth_ticks:u16,
}
impl GameplayClock {
    pub fn step(&mut self, context: StepContext<'_>, input: Controls) -> io::Result<()> {
        let StepContext { world, stream, player, fauna, mut survival } = context;
        let dt = TICK_SECONDS;
        self.growth_ticks+=1;
        if self.growth_ticks.is_multiple_of(60){
            let growth=stream.log.garden.tick(world);
            if !growth.is_empty(){
                let snapshot=survival.as_ref().map(|s|(s.encode(),s.worn));
                stream.edit_cells(world,&growth,snapshot)?;
                if let Some(s)=survival.as_ref(){s.audio.sound("dig_leaf");}
            }
            if self.growth_ticks>=1800{
                self.growth_ticks=0;
                stream.log.save_garden()?;
            }
        }
        let water=stream.flow.advance(world,dt);
        if !water.is_empty(){
            let snapshot=survival.as_ref().map(|s|(s.encode(),s.worn));
            stream.edit_cells(world,&water,snapshot)?;
        }
        let movement = input.horizontal + Vec3::Y * (i32::from(input.up) - i32::from(input.down)) as f32;
        if let Some(s) = survival.as_deref_mut() {
            s.travel(dt, input.sprint, player);
        } else { player.sprint = input.sprint; }
        let previous = player.eye;
        player.advance(world, movement, dt);
        let speed = (player.eye - previous).with_y(0.).length() / dt;
        fauna.hero(world, player.eye, speed, dt, survival.as_ref().map_or(0, |s| s.travel.look[0]));
        if let Some(s) = survival {
            let frame = Frame { dt, eye: player.eye, dir: input.direction, slot: input.slot, impact: player.impact };
            let night = crate::sky::daylight(s.travel.time) < 0.3;
            fauna.update(world, s, frame, input.crouch, speed, night);
            s.tick(world, stream, frame)?;
            self.autosave += dt;
            if self.autosave >= 30. {
                // Checkpoint cadence uses simulation time, not render time.
                self.autosave -= 30.;
                s.checkpoint(&mut stream.log, player.eye, input.yaw, input.pitch, input.slot)?;
            }
        }
        Ok(())
    }
}

pub struct StepContext<'a> {
    pub world: &'a mut World,
    pub stream: &'a mut Stream,
    pub player: &'a mut Player,
    pub fauna: &'a mut Fauna,
    pub survival: Option<&'a mut Survival>,
}
