//! Seeded simplex noise, the same as Noise.java. The tables come from there, because sine and cosine may differ by a bit.
const G2: f64 = (3. - 1.7320508075688772) / 6.;
const F2: f64 = 0.5 * (1.7320508075688772 - 1.);
const F3: f64 = 1. / 3.;
const G3: f64 = 1. / 6.;

pub struct Noise {
    p: [u8; 512],
    g2: [[f64; 2]; 256],
    g3: [[f64; 3]; 256],
}

fn fl(v: f64) -> i32 {
    let i = v as i32;
    if v < i as f64 { i - 1 } else { i }
}

pub fn ss(a: f64, b: f64, x: f64) -> f64 {
    let v = (x - a) / (b - a);
    let t = if v < 0. { 0. } else if v > 1. { 1. } else { v };
    t * t * (3. - 2. * t)
}

impl Noise {
    pub fn new(p: &[i32], gx: &[f64], gy: &[f64], g3: &[i32]) -> Noise {
        Noise { p: std::array::from_fn(|i| p[i] as u8), g2: std::array::from_fn(|i| [gx[i], gy[i]]), g3: std::array::from_fn(|i| std::array::from_fn(|k| g3[i * 3 + k] as f64)) }
    }

    fn at(&self, i: usize) -> usize {
        self.p[i & 511] as usize
    }

    pub fn n2(&self, x: f64, y: f64) -> f64 {
        let s = (x + y) * F2;
        let (i, j) = (fl(x + s), fl(y + s));
        let t = i.wrapping_add(j) as f64 * G2;
        let (x0, y0) = (x - i as f64 + t, y - j as f64 + t);
        let (i1, j1) = if x0 > y0 { (1, 0) } else { (0, 1) };
        let (ii, jj) = ((i & 255) as usize, (j & 255) as usize);
        let corner = |x: f64, y: f64, a: usize, b: usize| {
            let q = 0.5 - x * x - y * y;
            if q > 0. {
                let g = self.g2[self.at(ii + a + self.at(jj + b))];
                let q = q * q;
                q * q * (g[0] * x + g[1] * y)
            } else {
                0.
            }
        };
        let mut n = 0.;
        n += corner(x0, y0, 0, 0);
        n += corner(x0 - i1 as f64 + G2, y0 - j1 as f64 + G2, i1, j1);
        n += corner(x0 - 1. + 2. * G2, y0 - 1. + 2. * G2, 1, 1);
        n * 99.2
    }

    pub fn n3(&self, x: f64, y: f64, z: f64) -> f64 {
        let s = (x + y + z) * F3;
        let (i, j, k) = (fl(x + s), fl(y + s), fl(z + s));
        let t = i.wrapping_add(j).wrapping_add(k) as f64 * G3;
        let (x0, y0, z0) = (x - i as f64 + t, y - j as f64 + t, z - k as f64 + t);
        let (a, b): ([usize; 3], [usize; 3]) = if x0 >= y0 {
            if y0 >= z0 { ([1, 0, 0], [1, 1, 0]) } else if x0 >= z0 { ([1, 0, 0], [1, 0, 1]) } else { ([0, 0, 1], [1, 0, 1]) }
        } else if y0 < z0 {
            ([0, 0, 1], [0, 1, 1])
        } else if x0 < z0 {
            ([0, 1, 0], [0, 1, 1])
        } else {
            ([0, 1, 0], [1, 1, 0])
        };
        let (ii, jj, kk) = ((i & 255) as usize, (j & 255) as usize, (k & 255) as usize);
        let corner = |x: f64, y: f64, z: f64, o: [usize; 3]| {
            let q = 0.6 - x * x - y * y - z * z;
            if q <= 0. {
                return 0.;
            }
            let g = self.g3[self.at(ii + o[0] + self.at(jj + o[1] + self.at(kk + o[2])))];
            let q = q * q;
            q * q * (g[0] * x + g[1] * y + g[2] * z)
        };
        let step = |o: [usize; 3], f: f64| (x0 - o[0] as f64 + f, y0 - o[1] as f64 + f, z0 - o[2] as f64 + f);
        let (p, q) = (step(a, G3), step(b, 2. * G3));
        32. * (corner(x0, y0, z0, [0; 3]) + corner(p.0, p.1, p.2, a) + corner(q.0, q.1, q.2, b) + corner(x0 - 0.5, y0 - 0.5, z0 - 0.5, [1; 3]))
    }
}
