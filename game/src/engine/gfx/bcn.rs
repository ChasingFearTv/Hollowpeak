//! Packs pictures into the block formats graphics cards read directly: BC7 (mode 6) for colour with opacity, BC5 for two unrelated channels.
//! Both take one byte a texel instead of four. Written for this game; runs on any thread.

/// How four bits weigh the two ends of a line in BC7.
const W: [i32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];

fn block(px: &[u8], w: usize, h: usize, x: usize, y: usize) -> [[u8; 4]; 16] {
    std::array::from_fn(|k| {
        let i = 4 * ((x + k % 4).min(w - 1) + (y + k / 4).min(h - 1) * w);
        [px[i], px[i + 1], px[i + 2], px[i + 3]]
    })
}

/// The ends nearest to these: seven bits a channel and one bit that all four share.
fn ends(v: [f32; 4]) -> ([i32; 4], i32) {
    let mut best = (f32::MAX, [0; 4], 0);
    for p in 0..2 {
        let q: [i32; 4] = std::array::from_fn(|c| (((v[c] - p as f32) / 2.).round() as i32).clamp(0, 127));
        let e: f32 = (0..4).map(|c| (v[c] - (q[c] * 2 + p) as f32).powi(2)).sum();
        // opaque stays opaque
        let e = if v[3] > 254.5 && q[3] * 2 + p != 255 { e + 1e6 } else { e };
        if e < best.0 {
            best = (e, q, p);
        }
    }
    (best.1, best.2)
}

fn fit(t: &[[u8; 4]; 16], a: [f32; 4], b: [f32; 4]) -> (i32, [i32; 4], i32, [i32; 4], i32, [usize; 16]) {
    let ((qa, pa), (qb, pb)) = (ends(a), ends(b));
    let line: [[i32; 4]; 16] = std::array::from_fn(|k| std::array::from_fn(|c| ((64 - W[k]) * (qa[c] * 2 + pa) + W[k] * (qb[c] * 2 + pb) + 32) >> 6));
    let (mut all, mut at) = (0, [0; 16]);
    for (i, p) in t.iter().enumerate() {
        let mut least = i32::MAX;
        for (k, l) in line.iter().enumerate() {
            let e = (0..4).map(|c| (p[c] as i32 - l[c]).pow(2)).sum();
            if e < least {
                (least, at[i]) = (e, k);
            }
        }
        all += least;
    }
    (all, qa, pa, qb, pb, at)
}

fn bc7(t: &[[u8; 4]; 16]) -> [u8; 16] {
    // the line through the colours along which they differ most
    let mean: [f32; 4] = std::array::from_fn(|c| t.iter().map(|p| p[c] as f32).sum::<f32>() / 16.);
    let d: [[f32; 4]; 16] = std::array::from_fn(|i| std::array::from_fn(|c| t[i][c] as f32 - mean[c]));
    let m: [[f32; 4]; 4] = std::array::from_fn(|r| std::array::from_fn(|c| d.iter().map(|p| p[r] * p[c]).sum()));
    let far = d.iter().max_by(|a, b| a.iter().map(|v| v * v).sum::<f32>().total_cmp(&b.iter().map(|v| v * v).sum())).unwrap();
    let mut v = *far;
    for _ in 0..6 {
        let n: [f32; 4] = std::array::from_fn(|r| (0..4).map(|c| m[r][c] * v[c]).sum());
        let l = n.iter().map(|q| q * q).sum::<f32>().sqrt();
        if l < 1e-6 {
            break;
        }
        v = n.map(|q| q / l);
    }
    let l = v.iter().map(|q| q * q).sum::<f32>().sqrt().max(1e-6);
    v = v.map(|q| q / l);
    let on: [f32; 16] = std::array::from_fn(|i| (0..4).map(|c| d[i][c] * v[c]).sum());
    let (lo, hi) = on.iter().fold((f32::MAX, f32::MIN), |(a, b), &q| (a.min(q), b.max(q)));
    let end = |s: f32| std::array::from_fn(|c| (mean[c] + v[c] * s).clamp(0., 255.));
    let mut best = fit(t, end(lo), end(hi));
    // then the ends that suit the steps just chosen, twice
    for _ in 0..2 {
        let (mut aa, mut ab, mut bb, mut ax, mut bx) = (0f32, 0f32, 0f32, [0f32; 4], [0f32; 4]);
        for (i, p) in t.iter().enumerate() {
            let b = W[best.5[i]] as f32 / 64.;
            let a = 1. - b;
            aa += a * a;
            ab += a * b;
            bb += b * b;
            for c in 0..4 {
                ax[c] += a * p[c] as f32;
                bx[c] += b * p[c] as f32;
            }
        }
        let det = aa * bb - ab * ab;
        if det.abs() < 1e-4 {
            break;
        }
        let a = std::array::from_fn(|c| ((ax[c] * bb - bx[c] * ab) / det).clamp(0., 255.));
        let b = std::array::from_fn(|c| ((bx[c] * aa - ax[c] * ab) / det).clamp(0., 255.));
        let n = fit(t, a, b);
        if n.0 >= best.0 {
            break;
        }
        best = n;
    }
    let (_, mut qa, mut pa, mut qb, mut pb, mut at) = best;
    // the first step has only three bits, so it must lie in the lower half
    if at[0] > 7 {
        (qa, pa, qb, pb) = (qb, pb, qa, pa);
        at = at.map(|k| 15 - k);
    }
    let (mut o, mut n) = (1u128 << 6, 7);
    let mut put = |v: i32, bits: u32| {
        o |= (v as u128) << n;
        n += bits;
    };
    for c in 0..4 {
        put(qa[c], 7);
        put(qb[c], 7);
    }
    put(pa, 1);
    put(pb, 1);
    for (i, k) in at.iter().enumerate() {
        put(*k as i32, if i == 0 { 3 } else { 4 });
    }
    o.to_le_bytes()
}

/// One channel of BC5: two ends and six steps between them.
fn bc4(v: [u8; 16]) -> [u8; 8] {
    let (lo, hi) = v.iter().fold((255, 0), |(a, b), &q| (q.min(a), q.max(b)));
    let (mut o, mut n) = (hi as u64 | (lo as u64) << 8, 16);
    if hi > lo {
        let (a, b) = (hi as i32, lo as i32);
        let line: [i32; 8] = std::array::from_fn(|k| match k as i32 {
            0 => a * 7,
            1 => b * 7,
            k => (8 - k) * a + (k - 1) * b,
        });
        for q in v {
            let k = (0..8).min_by_key(|&k| (line[k] - q as i32 * 7).abs()).unwrap();
            o |= (k as u64) << n;
            n += 3;
        }
    }
    o.to_le_bytes()
}

/// RGBA to BC7.
pub fn colour(px: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut o = Vec::with_capacity(w.div_ceil(4) * h.div_ceil(4) * 16);
    for y in (0..h).step_by(4) {
        for x in (0..w).step_by(4) {
            o.extend(bc7(&block(px, w, h, x, y)));
        }
    }
    o
}

/// Two channels of RGBA to BC5.
pub fn pair(px: &[u8], w: usize, h: usize, a: usize, b: usize) -> Vec<u8> {
    let mut o = Vec::with_capacity(w.div_ceil(4) * h.div_ceil(4) * 16);
    for y in (0..h).step_by(4) {
        for x in (0..w).step_by(4) {
            let t = block(px, w, h, x, y);
            o.extend(bc4(std::array::from_fn(|i| t[i][a])));
            o.extend(bc4(std::array::from_fn(|i| t[i][b])));
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Reads a block back the way the graphics card does.
    fn read7(b: &[u8]) -> [[u8; 4]; 16] {
        let v = u128::from_le_bytes(b.try_into().unwrap());
        assert_eq!(v & 127, 64, "mode 6");
        let get = |at: u32, n: u32| (v >> at & ((1 << n) - 1)) as i32;
        let (pa, pb) = (get(63, 1), get(64, 1));
        let mut at = 65;
        std::array::from_fn(|i| {
            let n = if i == 0 { 3 } else { 4 };
            let k = W[get(at, n) as usize];
            at += n;
            std::array::from_fn(|c| (((64 - k) * (get(7 + 14 * c as u32, 7) * 2 + pa) + k * (get(14 + 14 * c as u32, 7) * 2 + pb) + 32) >> 6) as u8)
        })
    }
    fn read4(b: &[u8]) -> [u8; 16] {
        let v = u64::from_le_bytes(b.try_into().unwrap());
        let (a, b) = ((v & 255) as i32, (v >> 8 & 255) as i32);
        std::array::from_fn(|i| match (v >> (16 + 3 * i) & 7) as i32 {
            0 => a,
            1 => b,
            k => ((8 - k) * a + (k - 1) * b + 3) / 7,
        } as u8)
    }
    fn loss(px: &[u8], w: usize, h: usize) -> [f64; 2] {
        let (c, p) = (colour(px, w, h), pair(px, w, h, 0, 1));
        let (mut e, mut f) = (0f64, 0f64);
        for (n, b) in c.chunks(16).enumerate() {
            let t = block(px, w, h, n % (w / 4) * 4, n / (w / 4) * 4);
            let r = read7(b);
            let (q0, q1) = (read4(&p[n * 16..n * 16 + 8]), read4(&p[n * 16 + 8..n * 16 + 16]));
            for i in 0..16 {
                e += (0..4).map(|k| (t[i][k] as f64 - r[i][k] as f64).powi(2)).sum::<f64>() / 4.;
                f += ((t[i][0] as f64 - q0[i] as f64).powi(2) + (t[i][1] as f64 - q1[i] as f64).powi(2)) / 2.;
                if t[i][3] == 255 && t.iter().all(|q| q[3] == 255) {
                    assert_eq!(r[i][3], 255, "opaque stays opaque");
                }
            }
        }
        [e, f].map(|v| 10. * (255f64 * 255. / (v / (w * h) as f64).max(1e-9)).log10())
    }
    #[test]
    fn plain_and_smooth_blocks_survive() {
        for c in [[0, 0, 0, 255], [255, 255, 255, 255], [17, 200, 90, 255], [120, 121, 122, 0]] {
            let r = read7(&bc7(&[c; 16]));
            assert!((0..4).all(|k| (r[0][k] as i32 - c[k] as i32).abs() <= 1), "{c:?} {:?}", r[0]);
        }
        let t: Vec<u8> = (0..64 * 64).flat_map(|i| [(i % 64 * 4) as u8, (i / 64 * 4) as u8, 90, 255]).collect();
        let [a, b] = loss(&t, 64, 64);
        assert!(a > 38. && b > 45., "{a} {b}");
    }
    /// HP_PICTURES=a.png;b.png tells how much real pictures lose.
    #[test]
    fn real_pictures() {
        for f in std::env::var("HP_PICTURES").unwrap_or_default().split(';').filter(|f| !f.is_empty()) {
            let p = crate::pic::read(&std::fs::read(f).unwrap()).unwrap();
            let t = std::time::Instant::now();
            let n = colour(&p.px, p.w as usize, p.h as usize).len();
            let ms = t.elapsed().as_secs_f64() * 1e3;
            let [a, b] = loss(&p.px, p.w as usize, p.h as usize);
            println!("PSNR {a:.1} dB as BC7, {b:.1} dB as BC5, {n} bytes, {ms:.0} ms: {f}");
        }
    }
}
