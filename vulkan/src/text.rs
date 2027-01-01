//! OpenGL names and pixel layouts as the engine passes them, and what they mean to Vulkan.
use ash::vk::{self, Format as F};

pub const RED: u32 = 0x1903; pub const RGBA: u32 = 0x1908; pub const RG: u32 = 0x8227; pub const RED_INTEGER: u32 = 0x8D94; pub const BGRA: u32 = 0x80E1;
pub const BYTE: u32 = 0x1400; pub const UBYTE: u32 = 0x1401; pub const USHORT: u32 = 0x1403; pub const FLOAT: u32 = 0x1406; pub const USHORT_4444: u32 = 0x8033; pub const UINT_8888_REV: u32 = 0x8367;

pub fn format(gl: u32) -> F { match gl {
    0x8058 => F::R8G8B8A8_UNORM, 0x881A => F::R16G16B16A16_SFLOAT, 0x822F => F::R16G16_SFLOAT, 0x822E => F::R32_SFLOAT, 0x8229 => F::R8_UNORM, 0x822B => F::R8G8_UNORM,
    0x8232 => F::R8_UINT, 0x8234 => F::R16_UINT, 0x8236 => F::R32_UINT, 0x8F94 => F::R8_SNORM, 0x8C3A => F::B10G11R11_UFLOAT_PACK32,
    0x8056 => F::R8G8B8A8_UNORM, // four bits a channel, widened on the way in without changing a value
    0x8E8C => F::BC7_UNORM_BLOCK, 0x8DBD => F::BC5_UNORM_BLOCK, // sixteen texels in sixteen bytes
    0x8CAC | 0x81A6 => F::D32_SFLOAT, _ => panic!("picture format 0x{gl:x}") } }
pub fn is_depth(f: F) -> bool { f == F::D32_SFLOAT }
pub fn is_packed(f: F) -> bool { matches!(f, F::BC7_UNORM_BLOCK | F::BC5_UNORM_BLOCK) }
pub fn is_whole(f: F) -> bool { matches!(f, F::R8_UINT | F::R16_UINT | F::R32_UINT) }
pub fn texel(f: F) -> usize { match f { F::R8_UNORM | F::R8_UINT | F::R8_SNORM => 1, F::R8G8_UNORM | F::R16_UINT => 2, F::R16G16B16A16_SFLOAT => 8, _ => 4 } }
pub fn given(fmt: u32, kind: u32) -> usize { let n = match fmt { RED | RED_INTEGER => 1, RG => 2, _ => 4 }; match kind { BYTE | UBYTE => n, USHORT => n * 2, USHORT_4444 => 2, UINT_8888_REV => 4, _ => n * 4 } }

pub fn half(v: f32) -> u16 {
    let b = v.to_bits(); let s = (b >> 16 & 0x8000) as u16; let e = (b >> 23 & 255) as i32 - 112; let m = b & 0x7fffff;
    if b & 0x7fffffff == 0 { return s } if e >= 31 { return s | if e == 143 && m != 0 { 0x7e00 } else { 0x7c00 } }
    if e <= 0 { if e < -10 { return s } let m = m | 0x800000; let k = 14 - e; let r = m >> k; let rest = m & ((1 << k) - 1); let mid = 1 << (k - 1); return s | (r + (rest > mid || rest == mid && r & 1 == 1) as u32) as u16 }
    let r = (e as u32) << 10 | m >> 13; let rest = m & 0x1fff; s | (r + (rest > 0x1000 || rest == 0x1000 && r & 1 == 1) as u32) as u16
}

/// Writes one row of given pixels in the layout of the picture.
pub unsafe fn row(src: *const u8, dst: *mut u8, n: usize, fmt: u32, kind: u32, to: F) { unsafe {
    match (fmt, kind) {
        (_, USHORT_4444) => for i in 0..n { let v = (src as *const u16).add(i).read_unaligned(); for c in 0..4 { *dst.add(i * 4 + c) = (v >> (12 - 4 * c) & 15) as u8 * 17; } },
        (BGRA, _) => for i in 0..n { let p = src.add(i * 4); for (c, k) in [2, 1, 0, 3].into_iter().enumerate() { *dst.add(i * 4 + c) = *p.add(k); } },
        (_, FLOAT) if to != F::R32_SFLOAT => { let c = given(fmt, kind) / 4 * n; for i in 0..c { (dst as *mut u16).add(i).write_unaligned(half((src as *const f32).add(i).read_unaligned())); } }
        _ => std::ptr::copy_nonoverlapping(src, dst, n * given(fmt, kind)),
    }
} }

pub unsafe fn color(fmt: u32, kind: u32, v: *const u8) -> vk::ClearColorValue { unsafe {
    if v.is_null() { return vk::ClearColorValue { uint32: [0; 4] } }
    let n = given(fmt, FLOAT) / 4;
    if fmt == RED_INTEGER { let x = match kind { UBYTE => *v as u32, USHORT => (v as *const u16).read_unaligned() as u32, _ => (v as *const u32).read_unaligned() }; return vk::ClearColorValue { uint32: [x, 0, 0, 0] } }
    let mut f = [0f32, 0., 0., 1.];
    for (i, f) in f.iter_mut().enumerate().take(n) { *f = match kind {
        FLOAT => (v as *const f32).add(i).read_unaligned(), UBYTE => *v.add(i) as f32 / 255., BYTE => (*(v.add(i) as *const i8) as f32 / 127.).max(-1.),
        USHORT_4444 => ((v as *const u16).read_unaligned() >> (12 - 4 * i) & 15) as f32 / 15., _ => panic!("clear value 0x{kind:x}") } }
    vk::ClearColorValue { float32: f }
} }

pub fn compare(gl: u32) -> vk::CompareOp { vk::CompareOp::from_raw(gl as i32 - 0x200) } // both count never, less, equal, less or equal, greater, ...
pub fn factor(gl: u32) -> vk::BlendFactor { match gl { 0 => vk::BlendFactor::ZERO, 1 => vk::BlendFactor::ONE, 0x300 => vk::BlendFactor::SRC_COLOR, 0x302 => vk::BlendFactor::SRC_ALPHA, 0x303 => vk::BlendFactor::ONE_MINUS_SRC_ALPHA, _ => panic!("blend factor 0x{gl:x}") } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn halves() { for (a, b) in [(0., 0), (1., 0x3c00), (-2., 0xc000), (65504., 0x7bff), (1e9, 0x7c00), (5.9604645e-8, 1), (0.333_251_95, 0x3555)] { assert_eq!(half(a), b, "{a}"); } }
    #[test] fn four_bits_widen_exactly() { let v = 0xf00fu16; let mut o = [0u8; 4]; unsafe { row(&v as *const u16 as *const u8, o.as_mut_ptr(), 1, RGBA, USHORT_4444, F::R8G8B8A8_UNORM) }; assert_eq!(o, [255, 0, 0, 255]); }
    #[test] fn compare_names() { assert_eq!(compare(0x201), vk::CompareOp::LESS); assert_eq!(compare(0x203), vk::CompareOp::LESS_OR_EQUAL); assert_eq!(compare(0x204), vk::CompareOp::GREATER); }
}
