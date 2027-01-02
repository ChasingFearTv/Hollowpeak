//! Which speaker or headset the sound goes to. The choice is a device's name; empty means whatever Windows has as its usual one, also when that changes
//! while the game runs. Moving to another device keeps every sound and source (ALC_SOFT_reopen_device), so nothing is loaded again.
use crate::al;
use crate::prelude::*;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Default)]
struct State {
    /// The chosen device, "" for the usual one.
    wanted: String,
    /// The chosen one is not there, so the usual one plays.
    fallen_back: bool,
    looked: Option<Instant>,
    /// For the menu: the devices as last seen, when they were last asked for, whether their list was open, and whether the last pick did not work.
    seen: Vec<String>,
    asked: Option<Instant>,
    open: bool,
    failed: bool,
}
static STATE: Mutex<State> = Mutex::new(State { wanted: String::new(), fallen_back: false, looked: None, seen: Vec::new(), asked: None, open: false, failed: false });
/// Windows says that a device came, went, or that another one is the usual one now. Set from a thread of OpenAL.
static DEFAULT_CHANGED: AtomicBool = AtomicBool::new(false);
static ADDED: AtomicBool = AtomicBool::new(false);
static LIST_CHANGED: AtomicBool = AtomicBool::new(false);

/// What the player chose before; call before the sound is started.
pub fn prefer(name: &str) {
    STATE.lock().unwrap().wanted = name.to_string();
}
pub fn wanted() -> String {
    STATE.lock().unwrap().wanted.clone()
}
/// Whether the chosen device is missing and the usual one stands in for it.
pub fn fallen_back() -> bool {
    STATE.lock().unwrap().fallen_back
}
/// Every device there is, by the names OpenAL knows them by.
pub fn devices() -> Vec<String> {
    al::device_names()
}
/// The devices for a menu that calls this every frame it is shown, with whether its list is open: looked up anew when the page or the list is opened
/// and when Windows says that something came or went.
pub fn menu_devices(open: bool) -> Vec<String> {
    let changed = list_changed();
    let mut s = STATE.lock().unwrap();
    let fresh = s.asked.is_none_or(|t| t.elapsed() > Duration::from_millis(500));
    if fresh {
        s.failed = false;
    }
    if fresh || changed || open && !s.open {
        s.seen = devices();
    }
    s.asked = Some(Instant::now());
    s.open = open;
    s.seen.clone()
}
/// Whether the device picked last could not be opened.
pub fn failed() -> bool {
    STATE.lock().unwrap().failed
}
/// A name as a player knows it.
pub fn label(name: &str) -> &str {
    name.strip_prefix("OpenAL Soft on ").unwrap_or(name).trim()
}
/// The device the sound goes to right now.
pub fn current(device: i64) -> String {
    al::device_name(device)
}
/// Whether another device can be taken while the game runs.
pub fn can_switch() -> bool {
    al::can_reopen()
}
fn say(s: String) {
    Log::info(&Str::from(s));
}

/// At start: the chosen device, or the usual one when that one cannot be had. 0 when there is no sound at all.
pub fn open() -> i64 {
    let mut s = STATE.lock().unwrap();
    s.fallen_back = false;
    if !s.wanted.is_empty() {
        let d = al::open_named(Some(&s.wanted));
        if d != 0 {
            return d;
        }
        say(format!("sound: the chosen output device \"{}\" is not connected or cannot be opened, playing on the system default instead", label(&s.wanted)));
        s.fallen_back = true;
    }
    al::open_named(None)
}

/// Call once, when the context is current.
pub fn watch(device: i64) {
    al::keep_playing_when_lost();
    al::watch_devices(Some(changed));
    say(format!("sound: playing on \"{}\"", label(&current(device))));
}
/// Before the device is closed.
pub fn forget() {
    al::watch_devices(None);
}
unsafe extern "C" fn changed(event: i32, kind: i32, _: *mut std::ffi::c_void, _: i32, _: *const std::ffi::c_char, _: *mut std::ffi::c_void) {
    if kind != al::ALC_PLAYBACK_DEVICE_SOFT {
        return;
    }
    match event {
        al::ALC_EVENT_TYPE_DEFAULT_DEVICE_CHANGED_SOFT => DEFAULT_CHANGED.store(true, Ordering::Relaxed),
        al::ALC_EVENT_TYPE_DEVICE_ADDED_SOFT => ADDED.store(true, Ordering::Relaxed),
        _ => {}
    }
    LIST_CHANGED.store(true, Ordering::Relaxed);
}
/// True once after devices came or went.
fn list_changed() -> bool {
    LIST_CHANGED.swap(false, Ordering::Relaxed)
}

/// Takes a device the player picked. False when it cannot be had; the sound then stays where it was, and so does the choice.
pub fn choose(device: i64, name: &str) -> bool {
    if can_switch() {
        if !al::reopen(device, if name.is_empty() { None } else { Some(name) }) {
            say(format!("sound: cannot play on \"{}\", staying on \"{}\"", label(name), label(&current(device))));
            STATE.lock().unwrap().failed = true;
            return false;
        }
        say(format!("sound: now playing on \"{}\"", label(&current(device))));
    } else {
        say("sound: this OpenAL cannot change devices while running, the choice applies at the next start".to_string());
    }
    let mut s = STATE.lock().unwrap();
    s.wanted = name.to_string();
    s.fallen_back = false;
    s.failed = false;
    true
}

/// Once a frame: a device that was unplugged, a chosen one that is back, another usual device.
pub fn tick(device: i64) {
    let mut s = STATE.lock().unwrap();
    // Windows needs a moment after plugging, and sends several messages at once
    if s.looked.is_some_and(|t| t.elapsed() < Duration::from_millis(700)) {
        return;
    }
    s.looked = Some(Instant::now());
    if !can_switch() {
        return;
    }
    let default_changed = DEFAULT_CHANGED.swap(false, Ordering::Relaxed);
    let added = ADDED.swap(false, Ordering::Relaxed);
    if !al::connected(device) {
        let lost = current(device);
        if al::reopen(device, None) {
            say(format!("sound: \"{}\" was disconnected, playing on the system default \"{}\"", label(&lost), label(&current(device))));
            s.fallen_back = !s.wanted.is_empty();
        }
        return;
    }
    if added && s.fallen_back && devices().contains(&s.wanted) && al::reopen(device, Some(&s.wanted)) {
        say(format!("sound: \"{}\" is back, playing on it again", label(&s.wanted)));
        s.fallen_back = false;
    } else if default_changed && (s.wanted.is_empty() || s.fallen_back) && al::reopen(device, None) {
        say(format!("sound: the system default changed, playing on \"{}\"", label(&current(device))));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels() {
        assert_eq!(label("OpenAL Soft on Speakers (Some Card) "), "Speakers (Some Card)");
        assert_eq!(label("Headset"), "Headset");
    }
}
