//! hp.Noise and the four 4-metre fields sampled in hp.Gen.generate.
include!("noise_gradients.in");
pub struct Noise(pub(super) [usize; 512]);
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
    // Java Noise.n2, with original Java gradient bit patterns (no per-instance trig).
    pub(super) fn n2(&self, x: f64, y: f64) -> f64 {
        let f2=0.5*(3.0_f64.sqrt()-1.);
        let g2=(3.-3.0_f64.sqrt())/6.;
        let s=(x+y)*f2;
        let i=(x+s).floor() as i32; let j=(y+s).floor() as i32;
        let t=f64::from(i.wrapping_add(j))*g2;
        let x0=x-f64::from(i)+t; let y0=y-f64::from(j)+t;
        let i1=usize::from(x0>y0); let j1=1-i1;
        let ii=(i&255) as usize; let jj=(j&255) as usize;
        let corner=|x:f64,y:f64,di:usize,dj:usize| {
            let q=0.5-x*x-y*y;
            if q<=0. {return 0.;}
            let g=self.0[ii+di+self.0[jj+dj]];
            let q=q*q;
            q*q*(f64::from_bits(GX[g])*x+f64::from_bits(GY[g])*y)
        };
        let mut n=0.;
        n+=corner(x0,y0,0,0);
        n+=corner(x0-i1 as f64+g2,y0-j1 as f64+g2,i1,j1);
        n+=corner(x0-1.+2.*g2,y0-1.+2.*g2,1,1);
        n*99.2
    }
    pub(super) fn n3(&self, x: f64, y: f64, z: f64) -> f64 {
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
        let unskew = f64::from(i.wrapping_add(j).wrapping_add(k)) * (1. / 6.);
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
    pub fn lattice(&self, x0: i32, z0: i32, ny: usize, dst: &mut [[f64; 4]]) {
        for lz in 0..9 {
            for lx in 0..9 {
                let x = f64::from(x0.wrapping_add(lx * 4));
                let z = f64::from(z0.wrapping_add(lz * 4));
                for k in 0..ny {
                    let y = (k * 4) as f64;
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
                    dst[(lz * 9 + lx) as usize * ny + k] = fields;
                }
            }
        }
    }
}
