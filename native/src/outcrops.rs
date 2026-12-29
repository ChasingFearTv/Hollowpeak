//! Density-producing Gen.growTree branches. Keep origin offsets in the
//! double calculations to match the game's world-coordinate rounding.
use super::trees::Rng;
struct Rock {
    center: [f64; 3],
    radii: [f64; 3],
    sin: f64,
    cos: f64,
}
impl Rock {
    fn density(&self, point: [f64; 3]) -> f64 {
        let [x, y, z] = point;
        let [cx, cy, cz] = self.center;
        let [rx, ry, rz] = self.radii;
        let (dx, dy, dz) = (x - cx, y - cy, z - cz);
        let px = (dx * self.cos - dz * self.sin) / rx;
        let pz = (dx * self.sin + dz * self.cos) / rz;
        let py = (dy + px * 0.3) / ry;
        let m = px.abs().max(py.abs().max(pz.abs()));
        let e = (px * px + py * py + pz * pz).sqrt();
        (1. - (m * 0.45 + e * 0.62)) * rx.min(ry)
    }
}

#[allow(clippy::approx_constant)] // exact Java angle multiplier
pub(super) fn draw(
    kind: i32,
    seed: i32,
    origin: [i32; 3],
    mut emit: impl FnMut([i32; 3], i32, f64),
) {
    let mut r = Rng((seed as u32).wrapping_mul(7919).wrapping_add(13));
    if kind == 21 {
        let h = 5. + r.next() * 9.;
        let w = 2.6 + h * 0.26 + r.next();
        let th = 0.7 + h * 0.045;
        let (lx, lz) = ((r.next() - 0.5) * 2.4, (r.next() - 0.5) * 2.4);
        let a = w.ceil() as i32 + 3;
        for y in -2..=(h + w) as i32 {
            let yc = y as f64 + 0.5;
            let f = (yc / h).clamp(0., 1.);
            let (cx, cz) = (lx * f * f, lz * f * f);
            let u = (yc - h) / (w * 0.62);
            let radius = th * (1.25 - 0.45 * f + 0.7 * (-(y.max(0) as f64) * 0.9).exp());
            for z in -a..=a {
                for x in -a..=a {
                    let q = (x as f64 - cx).hypot(z as f64 - cz);
                    let stem = if yc > h + 0.4 { -9. } else { radius - q };
                    let e = (q * q / (w * w) + u * u).sqrt();
                    let cap = ((1. - e) * w * 0.62).min(yc - h + 0.9 - q * q / (w * w) * 0.9);
                    let d = stem.max(cap);
                    if d > -1. {
                        emit([x, y, z], if cap > stem { 25 } else { 26 }, d)
                    }
                }
            }
        }
        return;
    }
    let id = match kind {
        18 => 3,
        19 => 9,
        20 => 6,
        _ => return,
    };
    let n = 1 + r.index(3);
    let big = 1.1 + r.next() * r.next() * 2.6;
    let [ox, oy, oz] = origin.map(f64::from);
    let rocks: [Rock; 3] = std::array::from_fn(|i| {
        let a = r.next() * 6.28;
        let q = if i == 0 {
            0.
        } else {
            big * (0.7 + r.next() * 0.5)
        };
        let k = if i == 0 { 1. } else { 0.45 + r.next() * 0.3 };
        let center = [
            ox + 0.5 + a.cos() * q,
            oy + big * (0.12 + r.next() * 0.3) * k,
            oz + 0.5 + a.sin() * q,
        ];
        let radii = [
            big * k * (0.8 + r.next() * 0.5),
            big * k * (0.75 + r.next() * 0.5),
            big * k * (0.8 + r.next() * 0.5),
        ];
        let angle = r.next() * 3.;
        r.next(); // eighth component in Java's shape record
        Rock {
            center,
            radii,
            sin: angle.sin(),
            cos: angle.cos(),
        }
    });
    let a = (big * 2.6).ceil() as i32;
    let up = (big * 1.9).ceil() as i32;
    for y in -up..=up {
        for z in -a..=a {
            for x in -a..=a {
                let point = [
                    ox + x as f64 + 0.5,
                    oy + y as f64 + 0.5,
                    oz + z as f64 + 0.5,
                ];
                let d = rocks[..n]
                    .iter()
                    .fold(-9f64, |d, q| d.max(q.density(point)));
                if d > -1. {
                    emit([x, y, z], id, d)
                }
            }
        }
    }
}
