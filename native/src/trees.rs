//! Gen.growTree. Positions are relative to the sapling, not the soil.
//! Keep duplicate writes and iteration order for Gen.Put overlap semantics.
#[path = "gen_rng.rs"]
mod gen_rng;
pub(crate) use gen_rng::Rng;
type Pos = [i32; 3];
struct Tree<'a> {
    r: Rng,
    put: &'a mut dyn FnMut(Pos, i32),
}
fn round(x: f64) -> i32 {
    (x + 0.5).floor() as i32
}
impl Tree<'_> {
    fn trunk(&mut self, start: i32, end: i32, id: i32) {
        for y in start..=end {
            (self.put)([0, y, 0], id)
        }
    }
    fn branch(&mut self, y: i32, a: f64, s: f64, n: i32, id: i32) -> Pos {
        let mut p = [0, y, 0];
        for j in 1..=n {
            p = [
                round(a.cos() * s * j as f64),
                y + j,
                round(a.sin() * s * j as f64),
            ];
            (self.put)(p, id);
        }
        p[1] += 1;
        p
    }
    fn blob(&mut self, p: Pos, rx: f64, ry: f64, id: i32, offset: f64) {
        let a = rx.ceil() as i32;
        let b = ry.ceil() as i32;
        for y in -b..=b {
            for z in -a..=a {
                for x in -a..=a {
                    let (px, pz) = (x as f64 + offset, z as f64 + offset);
                    if (px * px + pz * pz) / (rx * rx) + (y * y) as f64 / (ry * ry)
                        < 1. - self.r.next() * 0.22
                    {
                        (self.put)([p[0] + x, p[1] + y, p[2] + z], id)
                    }
                }
            }
        }
    }
    // 6.28 is the original literal used by Gen; replacing it changes trees.
    #[allow(clippy::approx_constant)]
    fn grow(&mut self, kind: i32) {
        let rand = |r: &mut Rng, n| r.index(n) as i32;
        match kind {
            0..=2 => {
                let h = 4 + rand(&mut self.r, 3) + if kind == 2 { 2 } else { 0 };
                let leaf = [40, 43, 45][kind as usize];
                let r = 2.6 + self.r.next() * 0.7;
                self.blob([0, h + 1, 0], r, 2.1, leaf, 0.);
                let n = 2 + rand(&mut self.r, 2);
                let mut a = self.r.next() * 6.28;
                for i in 0..n {
                    let p = self.branch(h - 2 + (i & 1), a, 0.95, 2, 32);
                    let r = 1.9 + self.r.next() * 0.6;
                    self.blob(p, r, 1.6, leaf, 0.);
                    a += 6.28 / n as f64 + self.r.next() * 0.7;
                }
                self.trunk(0, h, 32);
            }
            3 => {
                let h = 7 + rand(&mut self.r, 3);
                self.blob([0, h - 1, 0], 1.9, 3.1, 41, 0.);
                let mut side = || if self.r.next() < 0.5 { 1 } else { -1 };
                let p = [side(), h - 3, side()];
                self.blob(p, 1.6, 1.4, 41, 0.);
                self.trunk(0, h, 33);
            }
            4 => {
                let h = 9 + rand(&mut self.r, 7);
                let b = 2 + rand(&mut self.r, 2);
                for y in b..=h + 1 {
                    let f = (y - b) as f64 / (h + 1 - b) as f64;
                    let saw = (h - y).rem_euclid(3) as f64 / 3.;
                    let r = (3.1 + (0.7 - 3.1) * f) * (0.62 + 0.5 * saw);
                    let a = r.ceil() as i32;
                    for z in -a..=a {
                        for x in -a..=a {
                            if ((x * x + z * z) as f64) < r * r + 0.3 {
                                (self.put)([x, y, z], 42)
                            }
                        }
                    }
                }
                (self.put)([0, h + 2, 0], 42);
                self.trunk(0, h, 34);
            }
            5 => {
                let h = 3 + rand(&mut self.r, 2);
                let mut a = self.r.next() * 6.28;
                for i in 0..3 {
                    let p = self.branch(h - 1, a, 1., 2 + (i & 1), 36);
                    let r = 2.7 + self.r.next() * 0.6;
                    self.blob(p, r, 1.5, 44, 0.);
                    a += 2.1 + self.r.next() * 0.4;
                }
                self.blob([0, h + 3, 0], 2.8, 1.6, 44, 0.);
                self.trunk(0, h + 1, 36);
            }
            6 => {
                let h = 4 + rand(&mut self.r, 2);
                let a = self.r.next() * 6.28;
                self.trunk(0, h, 32);
                let p = self.branch(h, a, 1., 2, 32);
                self.blob(p, 3.6, 1.05, 46, 0.);
                let p = self.branch(h - 2, a, -1., 2, 32);
                self.blob(p, 2.4, 1., 46, 0.);
            }
            7 => {
                let h = 13 + rand(&mut self.r, 7);
                self.blob([0, h + 1, 0], 4.6, 2.1, 45, 0.4);
                let mut a = self.r.next() * 6.28;
                for i in 0..3 {
                    let p = self.branch(h - 6 + i * 2, a, 1., 3, 37);
                    self.blob(p, 2.7, 1.5, 45, 0.);
                    a += 2.1;
                }
                for y in -1..=h {
                    for z in 0..2 {
                        for x in 0..2 {
                            (self.put)([x, y, z], 37)
                        }
                    }
                }
            }
            8 => {
                let h = 6 + rand(&mut self.r, 3);
                let a = self.r.next() * 6.28;
                let k = 1. + self.r.next() * 1.6;
                for i in 0..=h {
                    let f = i as f64 / h as f64;
                    let x = round(a.cos() * k * f * f);
                    let z = round(a.sin() * k * f * f);
                    (self.put)([x, i, z], 35);
                    if i == h {
                        (self.put)([x, i + 1, z], 61)
                    }
                }
            }
            9 => {
                let h = 2 + rand(&mut self.r, 3);
                self.trunk(0, h - 1, 38);
                if h > 2 {
                    let d = if self.r.next() < 0.5 { 1 } else { -1 };
                    let (x, z) = if self.r.next() < 0.5 { (d, 0) } else { (0, d) };
                    for y in 1..3 {
                        (self.put)([x, y, z], 38)
                    }
                }
            }
            10 => {
                let h = 5 + rand(&mut self.r, 3);
                let mut a = self.r.next() * 6.28;
                self.trunk(-1, h, 32);
                self.blob([0, h + 1, 0], 3.6, 1.7, 48, 0.);
                for _ in 0..3 {
                    let p = self.branch(h - 2, a, 1., 2, 32);
                    self.blob(p, 2.5, 1.3, 48, 0.);
                    a += 2.1;
                }
                for _ in 0..22 {
                    let q = 2.7 + self.r.next() * 1.9;
                    let x = round(a.cos() * q);
                    let z = round(a.sin() * q);
                    for y in 0..2 + rand(&mut self.r, 4) {
                        (self.put)([x, h + 1 - y, z], 48)
                    }
                    a += 0.2856;
                }
            }
            11 => {
                let h = 24 + rand(&mut self.r, 11);
                let mut a = self.r.next() * 6.28;
                for y in -2..=h {
                    for z in -1i32..=1 {
                        for x in -1i32..=1 {
                            if x == 0 && z == 0
                                || ((y as f64) < h as f64 * 0.72 && x.abs() + z.abs() < 2)
                                || y < 5
                            {
                                (self.put)([x, y, z], 37)
                            }
                        }
                    }
                }
                for _ in 0..5 {
                    for k in 1..=4 {
                        let q = k as f64 + 0.8;
                        for y in -2..=4 - k {
                            (self.put)([round(a.cos() * q), y, round(a.sin() * q)], 37)
                        }
                    }
                    a += 1.257;
                }
                self.blob([0, h + 1, 0], 4.6, 2.6, 49, 0.);
                for i in 0..7 {
                    let p = self.branch((h as f64 * 0.52) as i32 + i * (h / 16 + 1), a, 1.2, 4, 37);
                    self.blob(p, 3.9 - i as f64 * 0.12, 1.8, 49, 0.);
                    a += 2.4;
                }
            }
            12..=17 => {
                let leaf = [40, 43, 44, 46, 45, 48][(kind - 12) as usize];
                let r = 1.3 + self.r.next() * 0.7;
                self.blob([0, 0, 0], r, 1.1, leaf, 0.);
                if self.r.next() < 0.5 {
                    let p = [1 + rand(&mut self.r, 2), 0, rand(&mut self.r, 3) - 1];
                    let r = 1.1 + self.r.next() * 0.4;
                    self.blob(p, r, 1., leaf, 0.);
                }
                if self.r.next() < 0.25 {
                    (self.put)([0, 1, 1], 57)
                }
            }
            _ => unreachable!(),
        }
    }
}
pub(crate) fn grow(kind: i32, seed: i32, put: &mut dyn FnMut(Pos, i32)) {
    Tree {
        r: Rng((seed as u32).wrapping_mul(7919).wrapping_add(13)),
        put,
    }
    .grow(kind)
}
