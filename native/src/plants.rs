//! Gen.plants. Preserve the descending order: ceiling growth changes
//! subsequent decisions lower down the same cave column.
use super::{noise::Noise, world_hash::hash};
const MARSH: i32 = 14;
const MOOR: i32 = 15;
const ELDER: i32 = 16;
const BADLANDS: i32 = 17;
const GLADE: i32 = 18;
const FIELDS: i32 = 19;

fn grass(n: &Noise, seed: i32, x: i32, y: i32, z: i32, c: &[f64; 10]) -> u16 {
    let [h, amp, _, edge, _, _, wl, _, _, surface] = *c;
    let isle = y as f64 > h + amp + 12.;
    let b = if isle { 0 } else { surface as i32 };
    let mut r = hash(seed, x, z, 41 + y);
    let tall = match b {
        5 => 0.20,
        6 => 0.16,
        MARSH => 0.22,
        MOOR | FIELDS => 0.06,
        _ => 0.085,
    };
    if r < tall {
        return 50;
    }
    r -= tall;
    let fl = n.n2(x as f64 * 0.035 + 20., z as f64 * 0.035);
    let bloom = if isle {
        0.16
    } else {
        match b {
            FIELDS => {
                if fl > -0.30 {
                    0.27
                } else {
                    0.06
                }
            }
            MOOR => {
                if fl > -0.12 {
                    0.34
                } else {
                    0.05
                }
            }
            0 | 3 => {
                if fl > 0.16 {
                    0.20
                } else {
                    0.012
                }
            }
            7 | BADLANDS => 0.008,
            _ => {
                if fl > 0.24 {
                    0.13
                } else {
                    0.008
                }
            }
        }
    };
    if r < bloom {
        let pick = hash(seed, x, z, 47 + y);
        let k = n.n2(x as f64 * 0.02 + 70., z as f64 * 0.02 - 9.);
        return match b {
            MOOR => {
                if pick < 0.9 {
                    69
                } else {
                    54
                }
            }
            FIELDS if k > 0.22 => 69,
            2 => {
                if pick < 0.8 {
                    51
                } else {
                    52
                }
            }
            _ if pick < 0.14 => 54,
            _ if k > 0.3 => 53,
            _ if k > 0. => 52,
            _ if k > -0.3 => 54,
            _ => 51,
        };
    }
    r -= bloom;
    let fern = match b {
        ELDER => 0.17,
        6 | MARSH => 0.10,
        1 | 8 | GLADE => 0.055,
        _ => 0.,
    };
    if r < fern {
        return 59;
    }
    r -= fern;
    if r < 0.006 {
        return 57;
    }
    r -= 0.006;
    if r < match b {
        GLADE => 0.05,
        1 | 2 | 8 | ELDER => 0.010,
        _ => 0.,
    } {
        return 55;
    }
    if r < match b {
        GLADE => 0.09,
        _ if isle || b == 3 => 0.018,
        ELDER => 0.014,
        _ => 0.,
    } {
        return 68;
    }
    if b == GLADE && r < 0.13 {
        return 56;
    }
    if (h < 115.4 || edge < 2.2 && wl < 0.) && r < if b == MARSH { 0.42 } else { 0.30 } {
        return 58;
    }
    0
}

// Kernels.plants pins the chunk, block kind lookup and 1024 ordered columns.
#[unsafe(no_mangle)]
unsafe extern "C" fn plant_stage(
    seed: i32,
    x0: i32,
    z0: i32,
    top: i32,
    chasm: i32,
    blocks: *mut u16,
    kind: *const u8,
    cols: *const [f64; 10],
) {
    let t = unsafe { std::slice::from_raw_parts_mut(blocks, 524288) };
    let kind = unsafe { std::slice::from_raw_parts(kind, 256) };
    let cols = unsafe { std::slice::from_raw_parts(cols, 1024) };
    let n = Noise::new(seed);
    for (j, (t, c)) in t.chunks_exact_mut(512).zip(cols).enumerate() {
        let x = x0.wrapping_add((j % 32) as i32);
        let z = z0.wrapping_add((j / 32) as i32);
        let [h, amp, temp, edge, land, bio, level, fx, fz, _] = *c;
        for y in (4..=top.min(504) as usize).rev() {
            let id = t[y];
            if id >= 0x8000 || kind[id as u8 as usize] != 1 {
                continue;
            }
            if t[y + 1] == 0 && y >= 113 {
                if id == 1 {
                    t[y + 1] = grass(&n, seed, x, y as i32, z, c)
                } else if matches!(id, 4 | 6) && y > 114 {
                    if hash(seed, x, z, 43) < if bio as i32 == BADLANDS { 0.02 } else { 0.008 } {
                        t[y + 1] = 60
                    }
                } else if id == 4 && temp < 0.5 && hash(seed, x, z, 44) < 0.03 {
                    t[y + 1] = 58
                }
            }
            if t[y + 1] == 30
                && t[y + 2] == 0
                && (((110..114).contains(&y) && edge > 3.)
                    || (level > 0. && fx * fx + fz * fz < 0.3 && level > (y + 1) as f64))
                && land > 0.98
                && temp > -0.3
                && hash(seed, x, z, 45) < if bio as i32 == MARSH { 0.16 } else { 0.06 }
            {
                t[y + 2] = 65
            }
            if h - y as f64 > 7. + amp {
                let deep = chasm != 0 && y < 44;
                if t[y + 1] == 0 && t[y + 2] == 0 {
                    let r = hash(seed, x.wrapping_mul(3).wrapping_add(y as i32), z, 51);
                    if deep && r < 0.012 && t[y + 4] == 0 && t[y + 5] == 0 {
                        t[y + 1] = 66
                    } else if r < if deep {
                        0.07
                    } else if n.n3(x as f64 * 0.05, y as f64 * 0.05, z as f64 * 0.05) > 0.15 {
                        0.035
                    } else {
                        0.006
                    } {
                        t[y + 1] = 56
                    } else if r > 0.965 {
                        t[y + 1] = 62
                    } else if deep && r > 0.93 {
                        t[y + 1] = 59
                    }
                }
                if t[y - 1] == 0
                    && t[y - 2] == 0
                    && hash(seed, x, z.wrapping_mul(3).wrapping_add(y as i32), 52) < 0.035
                {
                    t[y - 1] = 63
                }
            }
        }
    }
}
