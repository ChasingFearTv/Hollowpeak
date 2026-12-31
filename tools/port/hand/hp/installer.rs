use crate::prelude::*;

/// Puts a newer version of the game in the place of this one.
pub struct Installer;
impl Installer {
    pub fn finish(_args: &Arr<Str>) {}
    pub fn after_restart() {}
}
