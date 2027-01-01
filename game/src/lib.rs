//! Hollowpeak.
#![allow(arithmetic_overflow, non_snake_case, non_upper_case_globals, non_camel_case_types, unused_parens, unused_variables, unused_mut, unused_assignments, unused_must_use, unused_labels, dead_code, clippy::all)]
#![recursion_limit = "512"]
pub mod al;
pub mod alc;
pub mod canvas;
pub mod dll;
pub mod engine;
pub mod glc;
pub mod glfw;
pub mod hand;
pub mod hp;
pub mod keyc;
pub mod launcher;
pub mod native;
pub mod pic;
pub mod prelude;
pub mod prof;
/// The checks of the game, played with the real thing: only with --features tests.
#[cfg(feature = "tests")]
pub mod test;
pub mod vorbis;
pub mod web;
#[path="../weather/mod.rs"]
pub mod weather_live;
