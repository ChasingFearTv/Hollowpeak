use crate::prelude::*;

/// How much memory the game holds.
pub struct Own;
impl Own {
    pub fn report(_game: &Ref<Game>) {
        println!("OWN used {} MB", crate::hand::memory() >> 20);
    }
}
