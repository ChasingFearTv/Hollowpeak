//! Final HPL8 mesh material/depth resolution and furniture instance emission.
//! Pure Rust, no JVM or GPU ownership. The Java bridge supplies canonical tables.
const H: usize = 512;
pub(crate) const CELLS: usize = 32 * 32 * H;
pub(crate) type Area<'a> = [&'a [u16]; 9];
fn cell(area: &Area<'_>, x: i32, y: usize, z: i32) -> u16 {
    let chunk = (4 + (x >> 5) + 3 * (z >> 5)) as usize;
    area[chunk][y + H * ((x & 31) + 32 * (z & 31)) as usize]
}

pub(crate) fn resolve(area: &Area<'_>, v: &mut [u32], leaves: &mut [u32], mapping: &[u8; 144], ground: &[u8; 256]) -> bool {
    if !v.len().is_multiple_of(7) || !leaves.len().is_multiple_of(5) { return false; }
    for p in v.chunks_exact_mut(7) {
        let word = p[1];
        let kind = (word >> 16) & 127;
        let mut layer = (word >> 24) as usize;
        if kind == 0 || kind == 7 {
            let x = ((p[0] & 65535) >> 10) as i32 - 4;
            let z = ((word & 65535) >> 10) as i32 - 4;
            let y = ((p[0] >> 16) / 120) as usize;
            if kind == 0 {
                if y >= H { return false; }
                let mut id = cell(area, x, y, z) as u8;
                if (id == 0 || id == 30) && y > 0 { id = cell(area, x, y - 1, z) as u8; }
                layer = 128 + ground[id as usize] as usize;
            } else {
                let mut depth = 0;
                for h in (0..=y.min(H - 1)).rev().take(48) {
                    let id = cell(area, x, h, z) as u8;
                    if id != 0 && id != 30 { break; }
                    depth += 1;
                }
                p[3] = depth;
            }
        }
        let Some(&mapped) = mapping.get(layer) else { return false; };
        p[1] = (word & 0xffffff) | (u32::from(mapped) << 24);
    }
    for p in leaves.chunks_exact_mut(5) {
        let Some(&mapped) = mapping.get((p[2] >> 24) as usize) else { return false; };
        p[2] = (p[2] & 0xffffff) | (u32::from(mapped) << 24);
    }
    true
}

fn front(area: &Area<'_>, full: &[u8], x: i32, y: usize, z: i32) -> usize {
    let mut best = 3;
    let mut most = -1;
    let directions = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    for (k, &(dx, dz)) in directions.iter().enumerate().rev() {
        let a = full[cell(area, x + dx, y, z + dz) as usize] != 0;
        let b = full[cell(area, x - dx, y, z - dz) as usize] != 0;
        let score = if a { 0 } else { 2 } + i32::from(b);
        if score > most { most = score; best = k; }
    }
    best
}

/// Returns required instance count, even if the output buffer is too small.
/// Flags: bit 0 eligible model, bit 1 Props.is, bit 2 K_FIX, bit 3 TABLE,
/// bit 4 LANTERN. Canonical word-indexed flags preserve door/window filters.
/// Never publish a truncated output; caller grows the buffer and retries.
pub(crate) fn instances(area: &Area<'_>, light: &[u16], flags: &[u8], full: &[u8], tops: &[f32; 256], turns: &[u32; 4], origin: [i32; 2], out: &mut [u32]) -> usize {
    let mut count = 0;
    for (i, &word) in area[4].iter().enumerate() {
        let f = flags[word as usize];
        if f & 1 == 0 { continue; }
        if let Some(row) = out.get_mut(count * 6..count * 6 + 6) {
            let id = word as u8;
            let y = i % H;
            let x = (i / H % 32) as i32;
            let z = (i / H / 32) as i32;
            let side = if f & 2 != 0 { usize::from((word >> 8) & 3) }
                else if f & 4 != 0 { 0 } else { front(area, full, x, y, z) };
            let top = if y == 0 { 0. } else { tops[area[4][i - 1] as u8 as usize] };
            let lift = if top > 0. && f & 8 == 0 && f & (2 | 16) != 0 { top - 1. } else { 0. };
            row.copy_from_slice(&[u32::from(id), (origin[0].wrapping_add(x) as f32 + 0.5).to_bits(),
                (y as f32 + lift).to_bits(), (origin[1].wrapping_add(z) as f32 + 0.5).to_bits(), turns[side], u32::from(light[i])]);
        }
        count += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn material_depth_and_neighbor_resolution() {
        let mut chunks = vec![vec![0u16; CELLS]; 9];
        chunks[3][10 + H * (31 + 32 * 4)] = 3;
        chunks[4][9 + H * (4 + 32 * 4)] = 30;
        chunks[4][8 + H * (4 + 32 * 4)] = 3;
        let area = std::array::from_fn(|i| chunks[i].as_slice());
        let map = std::array::from_fn(|i| (143 - i) as u8);
        let mut ground = [0; 256]; ground[3] = 4;
        let mut v = [10*120<<16 | 3*1024, 8*1024, 0, 0, 0, 0, 0,
            10*120<<16 | 8*1024, 7<<16 | 8*1024 | 5<<24, 0, 0, 0, 0, 0];
        let mut leaves = [0,0,3<<24 | 42,0,0];
        assert!(resolve(&area,&mut v,&mut leaves,&map,&ground));
        assert_eq!(v[1]>>24,11); assert_eq!(v[10],2); assert_eq!(v[8]>>24,138);
        assert_eq!(leaves[2],140<<24 | 42);
    }
    #[test]
    fn instances_order_orientation_lift_and_overflow() {
        let mut chunks = vec![vec![0u16; CELLS];9];
        chunks[4][0]=131; chunks[4][1]=132 | 3<<8; chunks[4][H]=100;
        chunks[3][H*31]=3;
        let area=std::array::from_fn(|i|chunks[i].as_slice());
        let mut flags=vec![0;65536]; flags[131]=1|2|8; flags[132|3<<8]=1|2; flags[100]=1;
        let mut full=vec![0;65536]; full[3]=1;
        let mut tops=[0.;256]; tops[131]=0.86;
        let light=vec![42;CELLS]; let mut out=[0;18];
        assert_eq!(instances(&area,&light,&flags,&full,&tops,&[1,3,2,0],[-32,64],&mut out[..6]),3);
        assert_eq!(instances(&area,&light,&flags,&full,&tops,&[1,3,2,0],[-32,64],&mut out),3);
        assert_eq!([out[0],out[6],out[12]],[131,132,100]);
        assert_eq!(out[8],(1f32+(0.86f32-1.)).to_bits()); assert_eq!(out[10],0);
        assert_eq!(out[1],(-31.5f32).to_bits()); assert_eq!(out[5],42);
    }
    #[test]
    fn front_ties_and_depth_bounds() {
        let mut chunks=vec![vec![0u16;CELLS];9];
        let mut full=vec![0;65536]; full[3]=1;
        let expected=[3, 1, 0, 3, 3, 3, 3, 3, 2, 2, 2, 2, 1, 1, 0, 3];
        for (mask,&want) in expected.iter().enumerate() {
            for (k,(x,z)) in [(15,16),(17,16),(16,15),(16,17)].into_iter().enumerate() {
                chunks[4][10+H*(x+32*z)]=if mask&(1<<k)!=0 {3}else{0};
            }
            let area=std::array::from_fn(|i|chunks[i].as_slice());
            assert_eq!(front(&area,&full,16,10,16),want,"mask {mask}");
        }
        let area=std::array::from_fn(|i|chunks[i].as_slice());
        let map=[0;144];let ground=[0;256];
        let mut v=[65535<<16 | 4*1024,7<<16 | 4*1024,0,0,0,0,0];
        assert!(resolve(&area,&mut v,&mut [],&map,&ground)); assert_eq!(v[3],48);
        v[1]=4*1024;assert!(!resolve(&area,&mut v,&mut [],&map,&ground));
        assert!(!resolve(&area,&mut [0;6],&mut [],&map,&ground));
    }
}
