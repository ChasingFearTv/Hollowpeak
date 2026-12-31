//! The small window that is there while the game loads.
use crate::prelude::*;
use std::sync::{Arc, Mutex};

pub struct Board {
    stage: Mutex<(i32, String)>,
}
impl Board {
    pub fn open(_icon: &Path) -> Arc<Board> {
        Arc::new(Board { stage: Mutex::new((3, "Opening Hollowpeak".into())) })
    }
    pub fn step(&self, percent: i32, text: &str) {
        *self.stage.lock().unwrap() = (percent, text.into())
    }
    pub fn ready(&self) {}
    pub fn wants_to_play(&self) -> bool {
        true
    }
    pub fn close(&self) {}
}
/// A message the player has to close.
pub fn message(text: &Str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(w: usize, text: *const u16, title: *const u16, kind: u32) -> i32;
    }
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe { MessageBoxW(0, wide(text.as_str()).as_ptr(), wide("Hollowpeak").as_ptr(), 0x10) };
}
