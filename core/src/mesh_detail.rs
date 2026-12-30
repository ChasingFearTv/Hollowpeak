//! From ItzAngel90's native port of the game.
//! Original Mesher grass, leaf ordering and water-column metadata. Pure kernels
//! with caller-owned buffers. No GPU, Java state, allocation or persistent cache.
use super::gen_rng::Rng;
const TUFTS: usize = 14;
const H: usize = 512;
const SEA: usize = 114;
const CELLS: usize = 32 * 32 * H;
const REGION_COLS: usize = 64 * 64;

fn seed(cx: i32, cz: i32) -> u32 {
    (cx.wrapping_mul(73856093) ^ cz.wrapping_mul(19349663)) as u32
}
fn round(x: f64) -> u32 {
    let lo = x.floor();
    (lo as i32 + i32::from(x - lo >= 0.5)) as u32
}
fn s8(x: f64) -> u32 {
    round(x.clamp(-1., 1.) * 127.) & 255
}
fn weighted(values: [f64; 4], w: [f64; 4]) -> f64 {
    values[0] * w[0] + values[1] * w[1] + values[2] * w[2] + values[3] * w[3]
}
fn mix(values: [u32; 4], shift: u32, w: [f64; 4]) -> u32 {
    weighted(values.map(|x| f64::from((x >> shift) & 255)), w) as u32
}

/// Return the number of words written. Validate every patch and the worst-case
/// output extent before writing. The output may have an existing prefix; the
/// caller passes only its free suffix. Preserve RNG consumption even on rejects.
pub(crate) fn grass(cx: i32, cz: i32, cubic: bool, packed: &[u32], coords: &[f32], patches: &[u32], out: &mut [u32]) -> Option<usize> {
    if !packed.len().is_multiple_of(7) || !coords.len().is_multiple_of(6)
        || packed.len() / 7 != coords.len() / 6 || !patches.len().is_multiple_of(4)
        || out.len() < patches.len().checked_mul(TUFTS)?
        || patches.iter().any(|&i| i as usize >= packed.len() / 7) {
        return None;
    }
    let mut rng = Rng(seed(cx, cz) ^ 77);
    let mut n = 0;
    for _ in 0..TUFTS {
        for patch in patches.chunks_exact(4) {
            let u = rng.next();
            let v = rng.next();
            let w = [(1. - u) * (1. - v), (1. - u) * v, u * v, u * (1. - v)];
            let ids = [patch[0], patch[1], patch[2], patch[3]].map(|i| i as usize);
            let rnd = rng.index(256) as u32;
            let word = |j| ids.map(|i| packed[i * 7 + j]);
            let coord = |j| weighted(ids.map(|i| f64::from(coords[i * 6 + j])), w);
            if !cubic && mix(word(3), 0, w) < 150 { continue; }
            if coord(4) < 0.5 { continue; }
            let x = coord(0);
            let y = coord(1);
            let z = coord(2);
            let color = word(2);
            let light = word(4);
            out[n..n+4].copy_from_slice(&[
                (round((x + 4.) * 1024.) & 65535) | (round(y.max(0.) * 120.) & 65535) << 16,
                (round((z + 4.) * 1024.) & 65535) | s8(coord(3)) << 16 | s8(coord(5)) << 24,
                mix(color, 0, w) | mix(color, 8, w) << 8 | mix(color, 16, w) << 16 | rnd << 24,
                mix(light, 0, w) | mix(light, 8, w) << 8 | mix(light, 16, w) << 16 | mix(light, 24, w) << 24,
            ]);
            n += 4;
        }
    }
    Some(n)
}

pub(crate) fn shuffle_leaves(cx: i32, cz: i32, cards: &mut [u32]) -> bool {
    if !cards.len().is_multiple_of(5) { return false; }
    let mut rng = Rng(seed(cx, cz));
    for i in (1..cards.len() / 5).rev() {
        let j = rng.index(i + 1);
        for k in 0..5 { cards.swap(i * 5 + k, j * 5 + k); }
    }
    true
}

/// Fill exactly one tile of the padded 64x64 water metadata window. Retain
/// original signed flow and unsigned foam, including ocean fallback and edits.
pub(crate) fn water_tile(tile: usize, blocks: &[u16], level: &[i16], fx: &[i8], fz: &[i8], foam: &[u8], out: [&mut [f32]; 4]) -> bool {
    if tile >= 9 || blocks.len() != CELLS || [level.len(), fx.len(), fz.len(), foam.len()] != [1024; 4]
        || out.iter().any(|v| v.len() != REGION_COLS) { return false; }
    let [lv, ox, oz, of] = out;
    let kx = tile % 3;
    let kz = tile / 3;
    let x0 = if kx == 0 {16} else {0};
    let z0 = if kz == 0 {16} else {0};
    let xn = if kx == 1 {32} else {16};
    let zn = if kz == 1 {32} else {16};
    let dx = [0,16,48][kx];
    let dz = [0,16,48][kz];
    for z in 0..zn { for x in 0..xn {
        let q = x0 + x + 32 * (z0 + z);
        let d = dx + x + 64 * (dz + z);
        let l = level[q];
        lv[d] = if l > 0 { f32::from(l) / 64. }
            else if blocks[q * H + SEA - 1] as u8 == 30 && blocks[q * H + SEA] as u8 != 30 { SEA as f32 - 0.12 }
            else { 0. };
        let flowing = lv[d] > 0. && l > 0;
        ox[d] = if flowing { f32::from(fx[q]) / 32. } else { 0. };
        oz[d] = if flowing { f32::from(fz[q]) / 32. } else { 0. };
        of[d] = if flowing { f32::from(foam[q]) / 255. } else { 0. };
    }}
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hash(words: impl Iterator<Item=u32>) -> u64 {
        words.fold(0xcbf29ce484222325, |h, v| (h ^ u64::from(v)).wrapping_mul(0x100000001b3))
    }
    #[test]
    fn original_detail_oracle() {
        for line in include_str!("../tests/mesh_detail_fixtures.txt").lines() {
            let f: Vec<_> = line.split_whitespace().collect();
            let cx: i32 = f[0].parse().unwrap(); let cz: i32 = f[1].parse().unwrap();
            let cubic = f[2] == "1";
            let count: usize = f[3].parse().unwrap();
            let mut packed = vec![0; count * 4 * 7]; let mut coords = vec![0.; count * 4 * 6];
            let patches: Vec<u32> = (0..(count*4) as u32).collect();
            for i in 0..count*4 {
                let q = i / 4; let k = i % 4;
                let pos = [(q % 32) as f32 + [0.,0.,1.,1.][k], 1. + (q % 480) as f32 + k as f32 / 16., (q / 32) as f32 + [0.,1.,1.,0.][k], (k as f32 - 2.) / 4., if q % 5 == 0 {0.25} else {0.875}, (2. - k as f32) / 8.];
                coords[i*6..i*6+6].copy_from_slice(&pos);
                packed[i*7+2] = (i as u32).wrapping_mul(0x12345) & 0xffffff;
                packed[i*7+3] = if q % 7 == 0 { 80 } else { 200 + k as u32 };
                packed[i*7+4] = (i as u32).wrapping_mul(0x1234567) ^ 0xff000000;
            }
            let mut out = vec![0; count * 4 * TUFTS];
            let n = grass(cx, cz, cubic, &packed, &coords, &patches, &mut out).unwrap();
            assert_eq!(n, f[4].parse::<usize>().unwrap());
            assert_eq!(hash(out[..n].iter().copied()), u64::from_str_radix(f[5],16).unwrap());
            let mut leaves: Vec<u32> = (0..count as u32 * 5).collect();
            assert!(shuffle_leaves(cx, cz, &mut leaves));
            assert_eq!(hash(leaves.into_iter()), u64::from_str_radix(f[6],16).unwrap());
        }
    }
    #[test]
    fn water_window_and_invalid_inputs() {
        let mut blocks = vec![0; CELLS]; let mut level = vec![0;1024];
        let mut fx = vec![0;1024]; let mut fz = vec![0;1024]; let mut foam = vec![0;1024];
        let mut a = vec![-1.;REGION_COLS]; let mut b = a.clone(); let mut c = a.clone(); let mut d = a.clone();
        for tile in 0..9 {
            blocks.fill(0); level.fill(0); fx.fill(0); fz.fill(0); foam.fill(0);
            for q in 0..1024 { match (q+tile)%4 {
                0 => {level[q]=(6400+tile*64+q%31) as i16; fx[q]=-32+tile as i8; fz[q]=16-(q%17) as i8; foam[q]=(q+tile*19) as u8;},
                1 => blocks[q*H+SEA-1]=30|256,
                2 => {blocks[q*H+SEA-1]=30; blocks[q*H+SEA]=30;},
                _ => level[q]=-1,
            }}
            assert!(water_tile(tile,&blocks,&level,&fx,&fz,&foam,[&mut a,&mut b,&mut c,&mut d]));
        }
        let expected = include_str!("../tests/mesh_water_fixture.txt").trim();
        assert_eq!(hash([a,b,c,d].into_iter().flatten().map(f32::to_bits)),u64::from_str_radix(expected,16).unwrap());
        let mut out = [99;56]; assert_eq!(grass(0,0,false,&[0;7],&[0.;6],&[0,0,0,1],&mut out),None); assert_eq!(out,[99;56]);
        assert!(!shuffle_leaves(0,0,&mut [0;4]));
    }
}
