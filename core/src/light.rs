//! Daylight and lamplight spreading through open space, one step darker with every block: Mesher.light.
//! The region is 64 by 64 columns of 512 blocks; a place is y + 512 * (x + 64 * z).
use std::cell::RefCell;

const H: usize = 512;
const RS: usize = 64;
const RZ: usize = RS * H;
pub const N: usize = RS * RS * H;
const ALL: usize = N - 1;
const SEA: i32 = 114;
/// Blocks of the material library: their material stands in the upper bits, and its tables behind those of the blocks.
const LIBRARY: [usize; 3] = [79, 252, 253];
pub const IDS: usize = 640;

pub struct Tables<'a> {
    /// by voxel: holds light back
    pub solid: &'a [u8; 65536],
    /// by block: what it takes from daylight that falls through, and the light it gives
    pub fade: &'a [i8; IDS],
    pub warm: &'a [i8; IDS],
    pub cool: &'a [i8; IDS],
}
pub struct Light<'a> {
    pub sky: &'a mut [i8; N],
    pub warm: &'a mut [i8; N],
    pub cool: &'a mut [i8; N],
    pub top: &'a mut [i32; RS * RS],
    pub low: &'a mut [i32; RS * RS],
}

thread_local! { static ROOM: RefCell<(Vec<u32>, Vec<u32>)> = const { RefCell::new((Vec::new(), Vec::new())) }; }

fn what(v: u16) -> usize {
    let id = (v & 255) as usize;
    if LIBRARY.contains(&id) { 512 + (v >> 8 & 127) as usize } else { id }
}

fn spread(a: &mut [i8; N], queue: &mut Vec<u32>, solid: impl Fn(usize) -> bool) {
    let mut at = 0;
    while at < queue.len() {
        let i = queue[at] as usize & ALL;
        at += 1;
        let l = a[i] - 1;
        if l < 1 {
            continue;
        }
        let (y, x, z) = (i & (H - 1), i / H & 63, i / RZ);
        let mut to = |inside: bool, j: usize| {
            let j = j & ALL;
            if inside && a[j] < l && !solid(j) {
                a[j] = l;
                queue.push(j as u32);
            }
        };
        to(y < H - 1, i + 1);
        to(y > 0, i.wrapping_sub(1));
        to(x > 0, i.wrapping_sub(H));
        to(x < RS - 1, i + H);
        to(z > 0, i.wrapping_sub(RZ));
        to(z < RS - 1, i + RZ);
    }
}

/// The highest block of a column. Empty air is passed 32 blocks at a time.
pub fn highest(col: &[u16]) -> i32 {
    for (k, part) in col.chunks(32).enumerate().rev() {
        if part.iter().fold(0, |a, v| a | v) != 0 {
            return (k * 32 + part.iter().rposition(|v| *v != 0).unwrap()) as i32;
        }
    }
    -1
}

/// Nothing but air lies at height lid and above, nor within 15 blocks under it. What is above is not looked at.
pub fn light(blocks: &[u16; N], t: &Tables, lid: usize, out: Light) {
    ROOM.with_borrow_mut(|(queue, lamps)| {
        let Light { sky, warm, cool, top, low } = out;
        let solid = |i: usize| t.solid[blocks[i & ALL] as usize] != 0;
        for a in [&mut *sky, &mut *warm, &mut *cool] {
            a.chunks_exact_mut(H).for_each(|c| c[..lid].fill(0));
        }
        queue.clear();
        lamps.clear();
        // blocks that may give light; natural ground, the first sixteen, never does
        let gives: [bool; 256] = std::array::from_fn(|i| i > 15 && (LIBRARY.contains(&i) || t.warm[i] | t.cool[i] != 0));
        for c in 0..RS * RS {
            let b = c * H;
            let col: &[u16; H] = blocks[b..b + H].try_into().unwrap();
            let shut = |y: i32| t.solid[col[y as usize & (H - 1)] as usize] != 0;
            let light: &mut [i8; H] = (&mut sky[b..b + H]).try_into().unwrap();
            let mut y = highest(&col[..lid]);
            top[c] = y;
            light[(y + 1) as usize..lid].fill(15);
            let mut l = 15;
            while y >= 0 && !shut(y) {
                l -= t.fade[(col[y as usize] & 255) as usize] as i32;
                if l <= 0 {
                    break;
                }
                light[y as usize] = l as i8;
                y -= 1;
            }
            low[c] = y + 1;
            // open air under a floating isle gets light from the sides
            let (mut q, lim) = (y, SEA + 14);
            while q > lim {
                while q > lim && shut(q) {
                    q -= 1;
                }
                let e = q;
                while q > lim - 40 && q > 0 && !shut(q) {
                    q -= 1;
                }
                if e - q >= 26 {
                    for v in &mut light[(q + 1) as usize..=e as usize] {
                        *v = (*v).max(11);
                    }
                }
            }
            for k in (0..(top[c] + 1) as usize).rev() {
                if gives[(col[k] & 255) as usize] {
                    let w = what(col[k]);
                    if t.warm[w] | t.cool[w] != 0 {
                        lamps.push((b + k) as u32);
                    }
                }
            }
        }
        for z in 0..RS {
            for x in 0..RS {
                let c = x + z * RS;
                let b = c * H;
                let height = |inside: bool, c: usize| if inside { top[c & (RS * RS - 1)] } else { 0 };
                let t = height(x > 0, c.wrapping_sub(1)).max(height(x < RS - 1, c + 1)).max(height(z > 0, c.wrapping_sub(RS))).max(height(z < RS - 1, c + RS));
                for y in low[c]..=t {
                    let i = b + y as usize;
                    let l = sky[i & ALL] - 1;
                    if l < 1 {
                        continue;
                    }
                    let dark = |inside: bool, j: usize| inside && sky[j & ALL] < l && !solid(j);
                    if dark(x > 0, i.wrapping_sub(H)) || dark(x < RS - 1, i + H) || dark(z > 0, i.wrapping_sub(RZ)) || dark(z < RS - 1, i + RZ) {
                        queue.push(i as u32);
                    }
                }
            }
        }
        spread(sky, queue, solid);
        for (a, gives) in [(warm, t.warm), (cool, t.cool)] {
            queue.clear();
            for &i in lamps.iter() {
                let e = gives[what(blocks[i as usize & ALL])];
                if e > 0 {
                    a[i as usize & ALL] = e;
                    queue.push(i);
                }
            }
            spread(a, queue, solid);
        }
    });
}
