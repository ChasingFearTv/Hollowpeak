//! hp.Noise and the four 4-metre fields sampled in hp.Gen.generate.
use std::io::{self, Write};
pub struct Noise([usize; 512]);
impl Noise {
    pub fn new(seed: i32) -> Self {
        let mut s = seed as u32;
        let mut p = std::array::from_fn(|i| i);
        for i in (1..256).rev() {
            s = s.wrapping_add(0x6D2B79F5);
            let t = (s ^ (s >> 15)).wrapping_mul(1 | s);
            let t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
            let j = ((u64::from(t ^ (t >> 14)) * (i + 1) as u64) >> 32) as usize;
            p.swap(i, j);
        }
        p.copy_within(..256, 256);
        Self(p)
    }
    fn n3(&self, x: f64, y: f64, z: f64) -> f64 {
        const E: [[i8; 3]; 12] = [
            [1, 1, 0],
            [-1, 1, 0],
            [1, -1, 0],
            [-1, -1, 0],
            [1, 0, 1],
            [-1, 0, 1],
            [1, 0, -1],
            [-1, 0, -1],
            [0, 1, 1],
            [0, -1, 1],
            [0, 1, -1],
            [0, -1, -1],
        ];
        let skew = (x + y + z) * (1. / 3.);
        let [i, j, k] = [x, y, z].map(|a| (a + skew).floor() as i32);
        let unskew = f64::from(i + j + k) * (1. / 6.);
        let (x, y, z) = (
            x - i as f64 + unskew,
            y - j as f64 + unskew,
            z - k as f64 + unskew,
        );
        // Ties follow Noise.n3's x, y, z priority.
        let a = [
            usize::from(x >= y && x >= z),
            usize::from(y > x && y >= z),
            usize::from(z > x && z > y),
        ];
        let b = [
            usize::from(x >= y || x >= z),
            usize::from(y > x || y >= z),
            usize::from(z > x || z > y),
        ];
        let [i, j, k] = [i, j, k].map(|a| (a & 255) as usize);
        let p = &self.0;
        let corner = |[u, v, w]: [usize; 3], offset: f64| {
            // Preserve Java rounding at the last corner.
            let (x, y, z) = if offset == 0.5 {
                (x - 0.5, y - 0.5, z - 0.5)
            } else {
                (
                    x - u as f64 + offset,
                    y - v as f64 + offset,
                    z - w as f64 + offset,
                )
            };
            let q = 0.6 - x * x - y * y - z * z;
            if q <= 0. {
                return 0.;
            }
            let g = E[p[i + u + p[j + v + p[k + w]]] % 12];
            let q = q * q;
            q * q * (f64::from(g[0]) * x + f64::from(g[1]) * y + f64::from(g[2]) * z)
        };
        32. * (corner([0; 3], 0.) + corner(a, 1. / 6.) + corner(b, 2. / 6.) + corner([1; 3], 0.5))
    }
    pub fn lattice(&self, x0: i32, z0: i32, ny: u32, w: &mut impl Write) -> io::Result<()> {
        if ny > 130 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        for lz in 0..9 {
            for lx in 0..9 {
                let x = f64::from(x0 + lx * 4);
                let z = f64::from(z0 + lz * 4);
                for k in 0..ny {
                    let y = f64::from(k * 4);
                    let over = if y > 90. {
                        self.n3(x * 0.023, y * 0.031, z * 0.023) * 0.84
                            + self.n3(x * 0.062, y * 0.075, z * 0.062) * 0.13
                    } else {
                        0.
                    };
                    let fields = [
                        over,
                        self.n3(x * 0.0155, y * 0.023, z * 0.0155),
                        self.n3(x * 0.0155 + 200., y * 0.023, z * 0.0155),
                        self.n3(x * 0.011, y * 0.019, z * 0.011 + 90.) * 0.75
                            + self.n3(x * 0.03, y * 0.038, z * 0.03) * 0.3,
                    ];
                    for f in fields {
                        w.write_all(&f.to_be_bytes())?
                    }
                }
            }
        }
        w.flush()
    }
}
