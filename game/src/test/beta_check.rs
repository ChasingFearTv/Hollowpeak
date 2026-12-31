#[allow(unused_imports)]
use crate::prelude::*;

pub struct BetaCheck;
#[allow(dead_code)]
impl BetaCheck {
    pub fn unrank(g: &Ref<Game>, c: Perk) -> bool { g.player.peek().perks.catalogue(c, true) }
    pub fn ceiling(g: &Ref<Game>, x: i32, y: i32, z: i32) -> bool {
        for i in 0..3 {
            if FluidEffects::seep(g.world.peek(), x - 1, y, z - i) != (if i == 2 { Blocks::AIR } else { Blocks::LAVA }) || FluidEffects::seep(g.world.peek(), x
                + 1, y, z - i) != (if i == 2 { Blocks::AIR } else { Blocks::WATER }) { return false; }
        }
        FluidEffects::seep(g.world.peek(), x, y, z) == Blocks::AIR
    }
}

