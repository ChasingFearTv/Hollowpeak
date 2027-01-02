//! Batched open-water geometry, matching Mesher.surface and MeshWriter.V.
//! Fixed-size caller-owned output, one slot per center column. No JVM state.
const H: usize = 512;
const RS: usize = 64;
const REGION: usize = H * RS * RS;
const COLUMNS: usize = 1024;
pub(crate) const WORDS: usize = COLUMNS * 28;
pub(crate) const COORDS: usize = COLUMNS * 24;
pub(crate) const LIGHTS: usize = COLUMNS * 3;

fn quant(x: f64) -> u32 {
    let lo = x.floor();
    (lo as i32 + i32::from(x - lo >= 0.5)) as u32 & 65535
}
fn u8_word(x: f64) -> u32 { (x.clamp(0., 1.) * 255. + 0.5) as u8 as u32 }
fn light_at(blocks: &[u16], opaque: &[u8], light: [&[u8]; 3], x: usize, y: f64, z: usize) -> [f64; 3] {
    // x,z are integer corner coordinates; floor(x+16-.5) = x+15.
    let y0 = (y - 0.5).floor() as i32;
    let mut sums = [0u32; 3];
    let mut n = 0;
    for k in 0..8 {
        let yy = y0 + ((k >> 1) & 1) as i32;
        if !(0..512).contains(&yy) { continue; }
        let i = yy as usize + H * (x + 15 + (k & 1) + RS * (z + 15 + (k >> 2)));
        if opaque[blocks[i] as usize] == 0 {
            for (sum, channel) in sums.iter_mut().zip(light) { *sum += u32::from(channel[i]); }
            n += 1;
        }
    }
    if n == 0 { [0.; 3] } else {
        let q = 1. / f64::from(n * 15);
        sums.map(|v| f64::from(v) * q)
    }
}

/// Dry slots are not read by the caller. Preserve the final corner's raw
/// light state, because subsequent Java shape helpers may use ls/lw/lc.
pub(crate) fn emit(blocks: &[u16], opaque: &[u8], light: [&[u8]; 3], surfaces: &[f64], words: &mut [u32], coords: &mut [f32], last_light: &mut [f64]) -> bool {
    if blocks.len() != REGION || opaque.len() != 65536 || light.iter().any(|v| v.len() != REGION)
        || surfaces.len() != COLUMNS * 16 || words.len() != WORDS || coords.len() != COORDS || last_light.len() != LIGHTS { return false; }
    // Validate before writing; caller supplies original water-preparation data.
    if surfaces.chunks_exact(16).any(|s| s[0] != 0. && s.chunks_exact(4).any(|c| c.iter().any(|v| !v.is_finite()) || !(0. ..=512.).contains(&c[0]) || c[1].abs() > 8. || c[2].abs() > 8.)) { return false; }
    for (column, s) in surfaces.chunks_exact(16).enumerate() {
        if s[0] == 0. { continue; }
        let x = column % 32;
        let z = column / 32;
        let nx = (s[0] + s[12] - s[4] - s[8]) / 2.;
        let nz = (s[8] + s[12] - s[0] - s[4]) / 2.;
        let sum = nx.abs() + 1. + nz.abs();
        let normal = quant(nx / sum * 32767.) | quant(nz / sum * 32767.) << 16;
        for (k, c) in s.chunks_exact(4).enumerate() {
            let cx = x + usize::from(k == 1 || k == 2);
            let cz = z + usize::from(k < 2);
            let h = c[0];
            let l = light_at(blocks, opaque, light, cx, h + 1.1, cz);
            let p = column * 28 + k * 7;
            words[p..p+7].copy_from_slice(&[
                quant((cx as f64 + 4.) * 1024.) | quant(h.max(0.) * 120.) << 16,
                quant((cz as f64 + 4.) * 1024.) | 7 << 16,
                0xffffff | u8_word(c[3]) << 24,
                0,
                u8_word(l[0]) | u8_word(l[1]) << 8 | u8_word(l[2]) << 16 | 0xff000000,
                normal,
                quant((1. + c[1] * 0.2) * 16384.) | quant((1. + c[2] * 0.2) * 16384.) << 16,
            ]);
            let p = column * 24 + k * 6;
            coords[p..p+6].copy_from_slice(&[cx as f32, h as f32, cz as f32, nx as f32, 1., nz as f32]);
            if k == 3 { last_light[column*3..column*3+3].copy_from_slice(&l); }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hash(h: u64, v: u64) -> u64 { (h ^ v).wrapping_mul(0x100000001b3) }
    #[test]
    fn original_water_vertex_oracle() {
        let mut blocks = vec![0; REGION]; let mut opaque = vec![0;65536]; opaque[3] = 1;
        let mut light = [vec![0;REGION],vec![0;REGION],vec![0;REGION]];
        for i in 0..REGION {
            if i % 7 == 0 { blocks[i] = 3; }
            for (k, channel) in light.iter_mut().enumerate() { channel[i] = ((i / (k+1) + k*5) % 16) as u8; }
        }
        let mut s = vec![0.; COLUMNS*16]; let mut w = vec![0;WORDS]; let mut c = vec![0.;COORDS]; let mut l = vec![0.;LIGHTS];
        for (case, line) in include_str!("../tools/water_emit_fixtures.txt").lines().enumerate() {
            s.fill(0.);
            for column in 0..COLUMNS { if (column+case)%5==0 { continue; } for k in 0..4 {
                let h = if case == 3 { 511. + ((k+case)%4) as f64 / 8. } else { 1. + ((column+case*17)%490) as f64 + ((k+case)%4) as f64/8. };
                s[column*16+k*4..column*16+k*4+4].copy_from_slice(&[h, (k as f64-2.)/8., (column%7) as f64/16.-0.25, ((column+k)%9) as f64/8.]);
            }}
            assert!(emit(&blocks,&opaque,[&light[0],&light[1],&light[2]],&s,&mut w,&mut c,&mut l));
            let mut h=0xcbf29ce484222325;
            for column in 0..COLUMNS { if s[column*16]==0. {continue;}
                for &v in &w[column*28..column*28+28] {h=hash(h,u64::from(v));}
                for &v in &c[column*24..column*24+24] {h=hash(h,u64::from(v.to_bits()));}
                for &v in &l[column*3..column*3+3] {h=hash(h,v.to_bits());}
            }
            assert_eq!(format!("{case} {h:016x}"),line);
        }
        s[0]=f64::NAN;
        assert!(!emit(&blocks,&opaque,[&light[0],&light[1],&light[2]],&s,&mut w,&mut c,&mut l));
    }
}
