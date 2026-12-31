#[allow(unused_imports)]
use crate::prelude::*;

/// The chances of one creature: the numbers of `Random`, but the seed lies in the creature's record, where the simulation goes on with it. See dice.rs there.
pub struct Dice;
impl Dice {
    const SEED: usize = 46;
    const NEXT: usize = 47;
    const HAS: usize = 48;
    pub fn new(b: &Ref<crate::engine::phys::body::Body>, seed: i64) -> Random {
        let at = b.at.get() as usize;
        let r = Random::shared(at + Dice::SEED * 8, at + Dice::NEXT * 8, at + Dice::HAS * 8);
        r.set_seed(seed);
        r
    }
}
