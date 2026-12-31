use crate::prelude::*;

/// What GitHub has to say about newer versions.
pub struct Updates;
impl Updates {
    pub fn installed() -> Str {
        std::fs::read_to_string(Gpu::st().res.get().resolve(&s!("version.txt")).real()).map_or(s!("dev"), |s| Str::from(s.trim()))
    }
}
