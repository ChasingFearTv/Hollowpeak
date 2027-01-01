//! Pure forecast. Absolute coordinates and time are independent of rendering and streaming.
include!("table.rs");
pub type Channels = [f64; 8];
pub fn mix(a: Channels, b: Channels, u: f64) -> Channels {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)
}
pub fn smooth(v: f64) -> f64 {
    let x = v.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
pub fn hash(mut h: u32) -> u32 {
    h = (h ^ (h >> 16)).wrapping_mul(0x7feb_352d);
    h = (h ^ (h >> 15)).wrapping_mul(0x846c_a68b);
    h ^ (h >> 16)
}
fn choose(seed: u64, k: i64, c: usize) -> (u32, usize) {
    let roll = hash(seed as u32 ^ (seed >> 32) as u32 ^ (k as u32).wrapping_mul(0x9e37_79b9)) % 100;
    let mut sum = 0;
    for (i, &w) in WEIGHTS[c].iter().enumerate() {
        sum += w;
        if roll < sum {
            return (roll, i);
        }
    }
    unreachable!()
}
#[derive(Clone, Copy, Default)]
pub struct Front {
    pub k: i64,
    pub roll: u32,
    pub ep: usize,
    pub a: usize,
    pub b: usize,
    pub v: Channels,
    pub cold: f64,
}
pub fn sample(seed: u64, c: usize, t: f64, x: f64, z: f64) -> Front {
    let p = t - x / 12. - z / 40.;
    let k = (p / 420.).floor() as i64;
    let q = p - k as f64 * 420.;
    let (roll, ep) = choose(seed, k, c);
    let i = TIMES.partition_point(|&s| s <= q).clamp(1, 7) - 1;
    let a = SEQUENCE[ep][i];
    let b = if i == 6 {
        SEQUENCE[choose(seed, k + 1, c).1][0]
    } else {
        SEQUENCE[ep][i + 1]
    };
    let u = smooth((q - TIMES[i]) / (TIMES[i + 1] - TIMES[i]));
    let cold = match EP[ep] {
        "powder" => -5.,
        "whiteout" => -8.,
        "mix" => -2.,
        _ => 0.,
    } * smooth(q.min(420. - q) / 90.);
    Front {
        k,
        roll,
        ep,
        a,
        b,
        v: mix(STATES[a], STATES[b], u),
        cold,
    }
}
pub fn meander(x: f64, z: f64) -> f64 {
    16. * (z * 0.0047 - x * 0.0014).sin() + 7. * (x * 0.003 + z * 0.001).sin()
}
pub const DEGREES: [f64; 10] = [13., 11., 24., 14., -9., 2., 26., 6., 21., 11.];
pub fn liquid(temp: f64) -> f64 {
    smooth((temp + 1.5) / 3.5)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vectors() {
        let mut count = 0;
        for row in include_str!("forecast_vectors.csv").lines().skip(1) {
            let p: Vec<_> = row.split(',').collect();
            let n = |i: usize| p[i].parse::<f64>().unwrap();
            let f = sample(
                n(1) as u64,
                CLIMATES.iter().position(|&c| c == p[0]).unwrap(),
                n(2),
                n(3),
                n(4),
            );
            assert_eq!(
                (f.k, f.roll, EP[f.ep], NAMES[f.a], NAMES[f.b]),
                (n(5) as i64, n(6) as u32, p[7], p[8], p[9]),
                "{row}"
            );
            for i in 0..8 {
                assert!((f.v[i] - n(10 + i)).abs() <= 0.000002, "{row} {i}");
            }
            count += 1
        }
        assert_eq!(count, 480);
        println!("{count} vectors passed")
    }
    #[test]
    fn rates() {
        for (i, line) in include_str!("sampled_rates.csv")
            .lines()
            .skip(1)
            .enumerate()
        {
            let mut hit = [0; 6];
            for seed in [1, 42, 731, 2026, 99173, 4294967295] {
                for t in (0..84000).step_by(5) {
                    let v = sample(seed, i, t as f64, 0., 0.).v;
                    for (j, k) in [2, 1, 4, 5, 6, 7].into_iter().enumerate() {
                        hit[j] += (v[k] >= [0.12, 0.7, 0.5, 0.3, 0.3, 0.3][j]) as i32
                    }
                }
            }
            for (j, p) in line.split(',').skip(2).enumerate() {
                assert!((hit[j] as f64 / 1008. - p.parse::<f64>().unwrap()).abs() < 0.00501)
            }
        }
    }
    #[test]
    fn continuity() {
        for t in [-420., -25., 0., 395., 420.] {
            let a = sample(1 << 32, 4, t - 1e-7, 0., 0.);
            let b = sample(1, 4, t, 0., 0.);
            for i in 0..8 {
                assert!((a.v[i] - b.v[i]).abs() < 1e-6)
            }
        }
    }
}
