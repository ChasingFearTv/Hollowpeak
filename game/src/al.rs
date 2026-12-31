//! OpenAL, as far as the game uses it.
use crate::dll::Dll;
use crate::prelude::*;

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
/// The usual device; 0 when there is none, or no OpenAL.
pub fn alc_open_device(_: &Buf) -> i64 {
    if lib().is_none() { 0 } else { unsafe { c::open_device(std::ptr::null()) as i64 } }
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
