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
#[unsafe(no_mangle)]
unsafe extern "C" fn spread(
    region: *const u16,
    opaque: *const u8,
    light: *mut u8,
    seeds: *const i32,
    count: i32,
) {
    const N: usize = 64 * 64 * 512;
    let (r, op, a, seeds) = unsafe {
        (
            std::slice::from_raw_parts(region, N),
            std::slice::from_raw_parts(opaque, 65536),
            std::slice::from_raw_parts_mut(light, N),
            std::slice::from_raw_parts(seeds, count as usize),
        )
    };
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
