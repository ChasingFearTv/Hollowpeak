use crate::prelude::*;

/// What keeps an object in memory. Rust knows no list of all objects, so this only tells how many hold it.
pub struct Leak;
impl Leak {
    pub fn path<T: 'static>(target: &Ref<T>, _roots: &Ref<Game>) -> Str {
        cat!("held ", target.holders() as i32, " times")
    }
}
