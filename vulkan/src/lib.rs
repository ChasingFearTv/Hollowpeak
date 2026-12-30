//! Runs the engine's drawing on Vulkan. Java calls these functions through engine.gfx.Vk; engine.gfx.Gl decides which
//! renderer receives a call. The game, its render passes and its shaders are the same for both.
//!
//! Pictures keep OpenGL's row order (first row at the bottom) and are flipped once, when a frame is shown. Every picture
//! stays in the GENERAL layout. All calls come from one thread at a time.
#![allow(clippy::missing_safety_doc, clippy::too_many_arguments)]
mod device; mod memory; mod spirv; mod text;
use device::Device;
use std::ffi::{CStr, c_char, c_void};

static mut DEVICE: Option<Box<Device>> = None;
#[allow(static_mut_refs)]
fn d() -> &'static mut Device { unsafe { DEVICE.as_deref_mut().expect("the Vulkan renderer was not started") } }
unsafe fn text(p: *const c_char) -> String { unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned() }

/// Starts the renderer in a window. Returns 0, or 1 with the reason in `why`.
#[unsafe(no_mangle)] pub unsafe extern "C" fn vk_start(hwnd: isize, w: i32, h: i32, spirv: *const c_char, why: *mut u8, room: i32) -> i32 {
    match unsafe { Device::new(hwnd, w.max(1) as u32, h.max(1) as u32, &text(spirv)) } {
        Ok(v) => { unsafe { DEVICE = Some(Box::new(v)) }; 0 }
        Err(e) => { let b = e.as_bytes(); let n = b.len().min(room as usize - 1); unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), why, n); *why.add(n) = 0 }; 1 }
    }
}
#[unsafe(no_mangle)] #[allow(static_mut_refs)] pub extern "C" fn vk_stop() { unsafe { if let Some(mut v) = DEVICE.take() { v.stop() } } }
#[unsafe(no_mangle)] pub unsafe extern "C" fn vk_about(what: i32, out: *mut u8, room: i32) { let s = d().about(what); let b = s.as_bytes(); let n = b.len().min(room as usize - 1); unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), out, n); *out.add(n) = 0 } }
#[unsafe(no_mangle)] pub extern "C" fn vk_number(what: i32) -> i64 { d().number(what) }
#[unsafe(no_mangle)] pub extern "C" fn vk_swap() { d().swap() }
#[unsafe(no_mangle)] pub extern "C" fn vk_vsync(on: i32) { d().vsync(on != 0) }
/// Draws as usual but never shows anything, for tests in a hidden window.
#[unsafe(no_mangle)] pub extern "C" fn vk_hide() { d().hide() }
#[unsafe(no_mangle)] pub extern "C" fn vk_unit(i: i32) -> i32 { d().unit(i) }
#[unsafe(no_mangle)] pub extern "C" fn vk_texture_size(t: i32, side: i32) -> i32 { d().texture_size(t, side as usize) }
#[unsafe(no_mangle)] pub extern "C" fn vk_finish() { d().finish() }
#[unsafe(no_mangle)] pub extern "C" fn vk_barrier() { d().barrier() }

#[unsafe(no_mangle)] pub unsafe extern "C" fn vk_program(name: *const c_char, compute: i32) -> i32 { let s = unsafe { text(name) }; match d().program(&s, compute != 0) { Ok(v) => v, Err(e) => { eprintln!("vulkan program {s}: {e}"); 0 } } }
#[unsafe(no_mangle)] pub extern "C" fn vk_use(p: i32) { d().use_program(p) }
#[unsafe(no_mangle)] pub unsafe extern "C" fn vk_uniform(p: i32, at: i32, bytes: i32, v: *const u8) { d().uniform(p, at as usize, unsafe { std::slice::from_raw_parts(v, bytes as usize) }) }

#[unsafe(no_mangle)] pub extern "C" fn vk_buffer() -> i32 { d().buffer() }
#[unsafe(no_mangle)] pub unsafe extern "C" fn vk_buffer_storage(b: i32, bytes: i64, v: *const c_void, host: i32) -> i32 { d().buffer_storage(b, bytes as u64, v as *const u8, host != 0) as i32 }
#[unsafe(no_mangle)] pub extern "C" fn vk_buffer_map(b: i32) -> i64 { d().buffer_map(b) as i64 }
#[unsafe(no_mangle)] pub unsafe extern "C" fn vk_buffer_put(b: i32, at: i64, bytes: i64, v: *const c_void) { d().buffer_put(b, at as u64, unsafe { std::slice::from_raw_parts(v as *const u8, bytes as usize) }) }
#[unsafe(no_mangle)] pub extern "C" fn vk_buffer_copy(a: i32, b: i32, from: i64, to: i64, bytes: i64) { d().buffer_copy(a, b, from as u64, to as u64, bytes as u64) }
#[unsafe(no_mangle)] pub extern "C" fn vk_buffer_clear(b: i32, at: i64, bytes: i64) { d().buffer_clear(b, at as u64, bytes) }
#[unsafe(no_mangle)] pub extern "C" fn vk_buffer_delete(b: i32) { d().buffer_delete(b) }
#[unsafe(no_mangle)] pub extern "C" fn vk_bind_buffer(target: i32, slot: i32, b: i32, at: i64, bytes: i64) { d().bind_buffer(target as u32, slot, b, at as u64, bytes) }

#[unsafe(no_mangle)] pub extern "C" fn vk_texture(target: i32) -> i32 { d().texture(target as u32) }
#[unsafe(no_mangle)] pub extern "C" fn vk_texture_storage(t: i32, fmt: i32, w: i32, h: i32, z: i32, levels: i32, samples: i32) { d().texture_storage(t, fmt as u32, w as u32, h as u32, z as u32, levels as u32, samples as u32) }
#[unsafe(no_mangle)] pub extern "C" fn vk_texture_param(t: i32, name: i32, v: f32) { d().texture_param(t, name as u32, v) }
#[unsafe(no_mangle)] pub unsafe extern "C" fn vk_texture_put(t: i32, level: i32, x: i32, y: i32, z: i32, w: i32, h: i32, n: i32, fmt: i32, kind: i32, align: i32, v: *const c_void) { unsafe { d().texture_put(t, level as u32, [x, y, z], [w as u32, h as u32, n as u32], fmt as u32, kind as u32, align as usize, v as *const u8) } }
#[unsafe(no_mangle)] pub unsafe extern "C" fn vk_texture_clear(t: i32, level: i32, fmt: i32, kind: i32, v: *const c_void) { unsafe { d().texture_clear(t, level as u32, fmt as u32, kind as u32, v as *const u8) } }
#[unsafe(no_mangle)] pub extern "C" fn vk_texture_mips(t: i32) { d().texture_mips(t) }
#[unsafe(no_mangle)] pub extern "C" fn vk_texture_copy(a: i32, b: i32, w: i32, h: i32) { d().texture_copy(a, b, w as u32, h as u32) }
#[unsafe(no_mangle)] pub unsafe extern "C" fn vk_texture_read(t: i32, v: *mut c_void) { unsafe { d().texture_read(t, v as *mut u8) } }
#[unsafe(no_mangle)] pub extern "C" fn vk_texture_delete(t: i32) { d().texture_delete(t) }
#[unsafe(no_mangle)] pub extern "C" fn vk_bind_texture(slot: i32, t: i32) { d().bind_texture(slot as usize, t) }
#[unsafe(no_mangle)] pub extern "C" fn vk_bind_image(slot: i32, t: i32, level: i32) { d().bind_image(slot as usize, t, level as u32) }

#[unsafe(no_mangle)] pub extern "C" fn vk_target() -> i32 { d().target() }
#[unsafe(no_mangle)] pub extern "C" fn vk_target_part(f: i32, part: i32, t: i32, layer: i32) { d().target_part(f, part as u32, t, layer as u32) }
#[unsafe(no_mangle)] pub extern "C" fn vk_target_delete(f: i32) { d().target_delete(f) }
#[unsafe(no_mangle)] pub extern "C" fn vk_bind_target(f: i32) { d().bind_target(f) }
#[unsafe(no_mangle)] pub extern "C" fn vk_clear(depth: i32, color: i32, z: f32, r: f32, g: f32, b: f32, a: f32) { d().clear(depth != 0, color, z, [r, g, b, a]) }
#[unsafe(no_mangle)] pub extern "C" fn vk_resolve(a: i32, b: i32) { d().resolve(a, b) }
#[unsafe(no_mangle)] pub extern "C" fn vk_viewport(x: i32, y: i32, w: i32, h: i32) { d().viewport(x, y, w, h) }
#[unsafe(no_mangle)] pub extern "C" fn vk_enable(cap: i32, on: i32) { d().enable(cap as u32, on != 0) }
#[unsafe(no_mangle)] pub extern "C" fn vk_depth(func: i32, write: i32) { d().depth(func as u32, write) }
#[unsafe(no_mangle)] pub extern "C" fn vk_offset(slope: f32, units: f32) { d().offset(slope, units) }
#[unsafe(no_mangle)] pub extern "C" fn vk_blend(a: i32, b: i32, c: i32, e: i32) { d().blend([a as u32, b as u32, c as u32, e as u32]) }

#[unsafe(no_mangle)] pub extern "C" fn vk_dispatch(x: i32, y: i32, z: i32) { d().dispatch(x as u32, y as u32, z as u32) }
#[unsafe(no_mangle)] pub extern "C" fn vk_draw(first: i32, count: i32) { d().draw(first as u32, count as u32) }
/// indexed: 1 for indexed commands; count_at below 0 draws exactly `most` commands.
#[unsafe(no_mangle)] pub extern "C" fn vk_draw_many(indexed: i32, at: i64, count_at: i64, most: i32, stride: i32) { d().draw_many(indexed != 0, at as u64, count_at, most as u32, if stride == 0 { if indexed != 0 { 20 } else { 16 } } else { stride as u32 }) }

#[unsafe(no_mangle)] pub extern "C" fn vk_fence() -> i64 { d().fence() }
#[unsafe(no_mangle)] pub extern "C" fn vk_wait(f: i64, flush: i32, nanos: i64) -> i32 { d().wait(f as u64, flush != 0, nanos as u64) as i32 }
#[unsafe(no_mangle)] pub extern "C" fn vk_stamp(slot: i32) { d().stamp(slot as u32) }
#[unsafe(no_mangle)] pub extern "C" fn vk_stamp_ready(slot: i32) -> i32 { d().stamp_value(slot as u32).is_some() as i32 }
#[unsafe(no_mangle)] pub extern "C" fn vk_stamp_value(slot: i32) -> i64 { d().stamp_value(slot as u32).unwrap_or(0) }
