//! Reads OGG Vorbis, for music of the player's own.

/// All samples one after the other, how many belong together, and how many of those there are in a second.
pub fn read(_b: &[u8]) -> Result<(Vec<i16>, usize, i32), &'static str> {
    Err("not yet")
}
