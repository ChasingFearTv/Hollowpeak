//! Loaded by the isolated Java adapter. The pure kernels share no JVM state.
mod noise;

// SAFETY: Kernels.java checks all buffer sizes and pins distinct arrays for the call.
#[unsafe(no_mangle)]
unsafe extern "C" fn columns(seed: i32, x: i32, z: i32, h: i32, out: *mut f64) {
    let h = h as usize;
    let dst = unsafe { std::slice::from_raw_parts_mut(out, 1024 * 4 * h) };
    let mut nodes = vec![[0.; 4]; 81 * h];
    noise::Noise::new(seed).lattice(x, z, h, &mut nodes);
    for (c, column) in dst.chunks_exact_mut(4 * h).enumerate() {
        let (x, z) = (c % 32, c / 32);
        let u = ((x % 4) as f64 + 0.5) / 4.;
        let v = ((z % 4) as f64 + 0.5) / 4.;
        let b = (x / 4 + z / 4 * 9) * h;
        for k in 0..h {
            let i = b + k;
            for q in 0..4 {
                column[q * h + k] = nodes[i][q] * ((1. - u) * (1. - v))
                    + nodes[i + h][q] * (u * (1. - v))
                    + nodes[i + 9 * h][q] * ((1. - u) * v)
                    + nodes[i + 10 * h][q] * (u * v);
            }
        }
    }
}

// hp.Mesher.spread, with the same six-neighbour order and padded 64x512x64 region.
const N: usize = 64 * 64 * 512;
fn flood(r: &[u16], op: &[u8], a: &mut [u8], seeds: &[i32]) {
    let mut queue = std::collections::VecDeque::from(seeds.to_vec());
    while let Some(i) = queue.pop_front() {
        let i = i as usize;
        let l = a[i].saturating_sub(1);
        if l == 0 {
            continue;
        }
        let mut push = |j: usize| {
            if a[j] < l && op[r[j] as usize] == 0 {
                a[j] = l;
                queue.push_back(j as i32)
            }
        };
        if i % 512 < 511 {
            push(i + 1)
        }
        if i % 512 > 0 {
            push(i - 1)
        }
        if i / 512 % 64 > 0 {
            push(i - 512)
        }
        if i / 512 % 64 < 63 {
            push(i + 512)
        }
        if i >= 32768 {
            push(i - 32768)
        }
        if i < N - 32768 {
            push(i + 32768)
        }
    }
}

// Mesher.light. The isolated adapter checks extents and pins disjoint arrays.
#[unsafe(no_mangle)]
unsafe extern "C" fn illuminate(
    region: *const u16,
    tables: *const u8,
    sky: *mut u8,
    warm: *mut u8,
    cool: *mut u8,
    top: *mut i32,
    low: *mut i32,
) {
    let (r, t, sky, warm, cool, top, low) = unsafe {
        use std::slice::{from_raw_parts as read, from_raw_parts_mut as write};
        (
            read(region, N),
            read(tables, 65536 + 768),
            write(sky, N),
            write(warm, N),
            write(cool, N),
            write(top, 4096),
            write(low, 4096),
        )
    };
    let (opaque, t) = t.split_at(65536);
    let (attenuation, emit) = t.split_at(256);
    let solid = |i: usize| opaque[r[i] as usize] != 0;
    let mut sources = Vec::new();
    sky.fill(0);
    for c in 0usize..4096 {
        let base = c * 512;
        let mut y = 512;
        while y > 0 && r[base + y - 1] == 0 {
            y -= 1
        }
        top[c] = y as i32 - 1;
        sky[base + y..base + 512].fill(15);
        let mut value = 15u8;
        while y > 0 {
            let i = base + y - 1;
            if solid(i) {
                break;
            }
            value = value.saturating_sub(attenuation[r[i] as u8 as usize]);
            if value == 0 {
                break;
            }
            sky[i] = value;
            y -= 1;
        }
        low[c] = y as i32;
        // Java q is the highest remaining cell, y is one past it.
        while y > 129 {
            while y > 129 && solid(base + y - 1) {
                y -= 1
            }
            let end = y;
            while y > 89 && !solid(base + y - 1) {
                y -= 1
            }
            if end - y >= 26 {
                sky[base + y..base + end].fill(11)
            }
        }
        for off in (0..=top[c]).rev() {
            let i = base + off as usize;
            let id = r[i] as u8 as usize;
            if id > 15 && (emit[id] | emit[256 + id]) != 0 {
                sources.push((i, id))
            }
        }
    }
    let mut seeds = Vec::new();
    for c in 0usize..4096 {
        let x = c % 64;
        let z = c / 64;
        let mut neighbors = [0; 4];
        let mut n = 0;
        for (ok, other) in [
            (x > 0, c.wrapping_sub(1)),
            (x < 63, c + 1),
            (z > 0, c.wrapping_sub(64)),
            (z < 63, c + 64),
        ] {
            if ok {
                neighbors[n] = other;
                n += 1;
            }
        }
        let neighbors = &neighbors[..n];
        let end = neighbors.iter().map(|&j| top[j]).max().unwrap();
        for y in low[c]..=end {
            let i = c * 512 + y as usize;
            let v = sky[i].saturating_sub(1);
            if v > 0
                && neighbors.iter().any(|j| {
                    let b = j * 512 + y as usize;
                    sky[b] < v && !solid(b)
                })
            {
                seeds.push(i as i32)
            }
        }
    }
    flood(r, opaque, sky, &seeds);
    for (dst, strength) in [(warm, &emit[..256]), (cool, &emit[256..])] {
        dst.fill(0);
        seeds.clear();
        for &(i, id) in &sources {
            if strength[id] != 0 {
                dst[i] = strength[id];
                seeds.push(i as i32)
            }
        }
        flood(r, opaque, dst, &seeds)
    }
}

