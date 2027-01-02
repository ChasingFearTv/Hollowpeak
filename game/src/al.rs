//! OpenAL, as far as the game uses it.
use crate::dll::Dll;
use crate::prelude::*;
use std::ffi::{CStr, CString, c_char, c_void};

fn lib() -> Option<&'static Dll> {
    static LIB: std::sync::OnceLock<Option<Dll>> = std::sync::OnceLock::new();
    LIB.get_or_init(|| Dll::open("OpenAL.dll")).as_ref()
}

mod c {
    use super::lib;
    use std::ffi::{c_char, c_void};
    crate::outside! { lib;
        open_device = "alcOpenDevice"(name: *const c_char) -> *mut c_void;
        close_device = "alcCloseDevice"(d: *mut c_void) -> i8;
        create_context = "alcCreateContext"(d: *mut c_void, a: *const i32) -> *mut c_void;
        destroy_context = "alcDestroyContext"(c: *mut c_void);
        make_current = "alcMakeContextCurrent"(c: *mut c_void) -> i8;
        extension = "alcIsExtensionPresent"(d: *mut c_void, name: *const c_char) -> i8;
        get_string = "alcGetString"(d: *mut c_void, what: i32) -> *const c_char;
        get_integerv = "alcGetIntegerv"(d: *mut c_void, what: i32, n: i32, to: *mut i32);
        get_proc_address = "alcGetProcAddress"(d: *mut c_void, name: *const c_char) -> *mut c_void;
        al_extension = "alIsExtensionPresent"(name: *const c_char) -> i8;
        disable = "alDisable"(what: i32);
        get_error = "alGetError"() -> i32;
        gen_sources = "alGenSources"(n: i32, to: *mut i32);
        gen_buffers = "alGenBuffers"(n: i32, to: *mut i32);
        delete_buffers = "alDeleteBuffers"(n: i32, of: *const i32);
        gen_effects = "alGenEffects"(n: i32, to: *mut i32);
        gen_slots = "alGenAuxiliaryEffectSlots"(n: i32, to: *mut i32);
        effecti = "alEffecti"(e: i32, p: i32, v: i32);
        effectf = "alEffectf"(e: i32, p: i32, v: f32);
        sloti = "alAuxiliaryEffectSloti"(s: i32, p: i32, v: i32);
        slotf = "alAuxiliaryEffectSlotf"(s: i32, p: i32, v: f32);
        distance_model = "alDistanceModel"(m: i32);
        listenerf = "alListenerf"(p: i32, v: f32);
        sourcei = "alSourcei"(s: i32, p: i32, v: i32);
        sourcef = "alSourcef"(s: i32, p: i32, v: f32);
        source3i = "alSource3i"(s: i32, p: i32, x: i32, y: i32, z: i32);
        source3f = "alSource3f"(s: i32, p: i32, x: f32, y: f32, z: f32);
        get_sourcei = "alGetSourcei"(s: i32, p: i32, to: *mut i32);
        get_bufferi = "alGetBufferi"(b: i32, p: i32, to: *mut i32);
        play = "alSourcePlay"(s: i32);
        pause = "alSourcePause"(s: i32);
        stop = "alSourceStop"(s: i32);
        queue = "alSourceQueueBuffers"(s: i32, n: i32, b: *const i32);
        unqueue = "alSourceUnqueueBuffers"(s: i32, n: i32, b: *mut i32);
        buffer_data = "alBufferData"(b: i32, format: i32, data: *const c_void, size: i32, rate: i32);
    }
}
fn one(f: unsafe fn(i32, *mut i32)) -> i32 {
    let mut v = 0;
    unsafe { f(1, &mut v) };
    v
}
/// A device by its name, or the usual one; 0 when it cannot be had, or there is no OpenAL.
pub fn open_named(name: Option<&str>) -> i64 {
    if lib().is_none() { return 0; }
    let n = name.and_then(|n| CString::new(n).ok());
    unsafe { c::open_device(n.as_ref().map_or(std::ptr::null(), |n| n.as_ptr())) as i64 }
}
// Which devices there are, and moving from one to another. Numbers are those of OpenAL Soft's alc.h and alext.h.
const ALC_DEVICE_SPECIFIER: i32 = 0x1005;
const ALC_ALL_DEVICES_SPECIFIER: i32 = 0x1013;
const ALC_CONNECTED: i32 = 0x313;
const AL_STOP_SOURCES_ON_DISCONNECT_SOFT: i32 = 0x19AB;
pub const ALC_PLAYBACK_DEVICE_SOFT: i32 = 0x19D4;
pub const ALC_EVENT_TYPE_DEFAULT_DEVICE_CHANGED_SOFT: i32 = 0x19D6;
pub const ALC_EVENT_TYPE_DEVICE_ADDED_SOFT: i32 = 0x19D7;
const ALC_EVENT_TYPE_DEVICE_REMOVED_SOFT: i32 = 0x19D8;
pub type DeviceEvent = unsafe extern "C" fn(i32, i32, *mut c_void, i32, *const c_char, *mut c_void);
fn extension(d: i64, name: &std::ffi::CStr) -> bool {
    lib().is_some() && unsafe { c::extension(d as _, name.as_ptr()) != 0 }
}
/// A function that only some OpenALs have; 0 when this one does not.
fn extra(name: &std::ffi::CStr) -> usize {
    if lib().is_none() { 0 } else { unsafe { c::get_proc_address(std::ptr::null_mut(), name.as_ptr()) as usize } }
}
/// A list of names, each ended by a zero, the last by two.
unsafe fn names(mut at: *const c_char) -> Vec<String> {
    let mut l = Vec::new();
    while !at.is_null() && unsafe { *at } != 0 {
        let s = unsafe { CStr::from_ptr(at) };
        l.push(s.to_string_lossy().into_owned());
        at = unsafe { at.add(s.to_bytes().len() + 1) };
    }
    l
}
pub fn device_names() -> Vec<String> {
    if lib().is_none() { return Vec::new(); }
    let what = if extension(0, c"ALC_ENUMERATE_ALL_EXT") { ALC_ALL_DEVICES_SPECIFIER } else { ALC_DEVICE_SPECIFIER };
    unsafe { names(c::get_string(std::ptr::null_mut(), what)) }
}
/// The name of an opened device.
pub fn device_name(d: i64) -> String {
    if d == 0 { return String::new(); }
    let what = if extension(0, c"ALC_ENUMERATE_ALL_EXT") { ALC_ALL_DEVICES_SPECIFIER } else { ALC_DEVICE_SPECIFIER };
    let s = unsafe { c::get_string(d as _, what) };
    if s.is_null() { String::new() } else { unsafe { CStr::from_ptr(s) }.to_string_lossy().into_owned() }
}
pub fn can_reopen() -> bool {
    extension(0, c"ALC_SOFT_reopen_device") && extra(c"alcReopenDeviceSOFT") != 0
}
/// Moves an open device to another speaker, with its context, sources and buffers. False, and nothing changed, when that cannot be done.
pub fn reopen(d: i64, name: Option<&str>) -> bool {
    let at = extra(c"alcReopenDeviceSOFT");
    if d == 0 || at == 0 { return false; }
    let n = name.and_then(|n| CString::new(n).ok());
    let f = unsafe { std::mem::transmute::<usize, unsafe extern "C" fn(*mut c_void, *const c_char, *const i32) -> i8>(at) };
    unsafe { f(d as _, n.as_ref().map_or(std::ptr::null(), |n| n.as_ptr()), std::ptr::null()) != 0 }
}
/// False once the speaker of an open device was taken away.
pub fn connected(d: i64) -> bool {
    if !extension(d, c"ALC_EXT_disconnect") { return true; }
    let mut v = 1;
    unsafe { c::get_integerv(d as _, ALC_CONNECTED, 1, &mut v) };
    v != 0
}
/// Sounds go on, unheard, while their device is gone, and are there again on the next one. Needs a current context.
pub fn keep_playing_when_lost() {
    if lib().is_some() && unsafe { c::al_extension(c"AL_SOFTX_hold_on_disconnect".as_ptr()) != 0 } {
        unsafe { c::disable(AL_STOP_SOURCES_ON_DISCONNECT_SOFT) };
    }
}
/// Calls `to` when devices come, go or another becomes the usual one; None stops that.
pub fn watch_devices(to: Option<DeviceEvent>) {
    let (control, callback) = (extra(c"alcEventControlSOFT"), extra(c"alcEventCallbackSOFT"));
    if !extension(0, c"ALC_SOFT_system_events") || control == 0 || callback == 0 { return; }
    let events = [ALC_EVENT_TYPE_DEFAULT_DEVICE_CHANGED_SOFT, ALC_EVENT_TYPE_DEVICE_ADDED_SOFT, ALC_EVENT_TYPE_DEVICE_REMOVED_SOFT];
    unsafe {
        let control = std::mem::transmute::<usize, unsafe extern "C" fn(i32, *const i32, i8) -> i8>(control);
        let callback = std::mem::transmute::<usize, unsafe extern "C" fn(Option<DeviceEvent>, *mut c_void)>(callback);
        callback(to, std::ptr::null_mut());
        control(events.len() as i32, events.as_ptr(), to.is_some() as i8);
    }
}
pub fn alc_close_device(d: i64) {
    unsafe { c::close_device(d as _) };
}
pub fn alc_create_context(d: i64, _: &Arr<i32>) -> i64 {
    unsafe { c::create_context(d as _, std::ptr::null()) as i64 }
}
pub fn alc_destroy_context(x: i64) {
    unsafe { c::destroy_context(x as _) }
}
pub fn alc_make_context_current(x: i64) {
    unsafe { c::make_current(x as _) };
}
/// Whether the device can do echoes.
pub fn effects(d: i64) -> bool {
    unsafe { c::extension(d as _, c"ALC_EXT_EFX".as_ptr()) != 0 }
}
pub fn al_get_error() -> i32 {
    unsafe { c::get_error() }
}
pub fn al_gen_sources() -> i32 {
    one(c::gen_sources)
}
pub fn al_gen_buffers() -> i32 {
    one(c::gen_buffers)
}
pub fn al_gen_effects() -> i32 {
    one(c::gen_effects)
}
pub fn al_gen_auxiliary_effect_slots() -> i32 {
    one(c::gen_slots)
}
pub fn al_delete_buffers(b: i32) {
    unsafe { c::delete_buffers(1, &b) }
}
pub fn al_effecti(e: i32, p: i32, v: i32) {
    unsafe { c::effecti(e, p, v) }
}
pub fn al_effectf(e: i32, p: i32, v: f32) {
    unsafe { c::effectf(e, p, v) }
}
pub fn al_auxiliary_effect_sloti(s: i32, p: i32, v: i32) {
    unsafe { c::sloti(s, p, v) }
}
pub fn al_auxiliary_effect_slotf(s: i32, p: i32, v: f32) {
    unsafe { c::slotf(s, p, v) }
}
pub fn al_distance_model(m: i32) {
    unsafe { c::distance_model(m) }
}
pub fn al_listenerf(p: i32, v: f32) {
    unsafe { c::listenerf(p, v) }
}
pub fn al_sourcei(s: i32, p: i32, v: i32) {
    unsafe { c::sourcei(s, p, v) }
}
pub fn al_sourcef(s: i32, p: i32, v: f32) {
    unsafe { c::sourcef(s, p, v) }
}
pub fn al_source3i(s: i32, p: i32, x: i32, y: i32, z: i32) {
    unsafe { c::source3i(s, p, x, y, z) }
}
pub fn al_source3f(s: i32, p: i32, x: f32, y: f32, z: f32) {
    unsafe { c::source3f(s, p, x, y, z) }
}
pub fn al_get_sourcei(s: i32, p: i32) -> i32 {
    let mut v = 0;
    unsafe { c::get_sourcei(s, p, &mut v) };
    v
}
pub fn al_get_bufferi(b: i32, p: i32) -> i32 {
    let mut v = 0;
    unsafe { c::get_bufferi(b, p, &mut v) };
    v
}
pub fn al_source_play(s: i32) {
    unsafe { c::play(s) }
}
pub fn al_source_pause(s: i32) {
    unsafe { c::pause(s) }
}
pub fn al_source_stop(s: i32) {
    unsafe { c::stop(s) }
}
pub fn al_source_queue_buffers(s: i32, b: i32) {
    unsafe { c::queue(s, 1, &b) }
}
pub fn al_source_unqueue_buffers(s: i32) -> i32 {
    let mut v = 0;
    unsafe { c::unqueue(s, 1, &mut v) };
    v
}
pub fn al_buffer_data(b: i32, format: i32, data: &Arr<i16>, rate: i32) {
    unsafe { c::buffer_data(b, format, data.as_ptr() as _, data.len() * 2, rate) }
}
