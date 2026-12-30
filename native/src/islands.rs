//! Isles.hill, side, column and at for the generator's rough, loose-inclusive pass.
use super::{FIELD, density_field::{crag, ss}, noise::Noise};
#[repr(C)]
struct Island {
    x: f64,
    z: f64,
    y: f64,
    r: f64,
    reach: f64,
    seed: f64,
    tx: f64,
    tz: f64,
    peak: f64,
    px: f64,
    pz: f64,
    split: f64,
    ca: f64,
    sa: f64,
    brook: f64,
    lx: f64,
    lz: f64,
    dx: f64,
    dz: f64,
    sx: f64,
    sz: f64,
    w: f64,
    sr: f64,
    level: f64,
}
#[derive(Clone, Copy, Default)]
#[repr(C)]
struct Lobe {
    x: f64,
    z: f64,
    r: f64,
    deep: f64,
    top: f64,
    power: f64,
    loose: f64,
}
impl Island {
    fn surface(&self, n: &Noise, x: f64, z: f64) -> (f64, f64, f64) {
        let s = self;
        let mut h = s.y
            + 2.1 * n.n2(x * 0.034 + s.seed, z * 0.034)
            + 0.7 * n.n2(x * 0.11, z * 0.11 + s.seed)
            + s.tx * (x - s.x)
            + s.tz * (z - s.z);
        if s.peak > 0. {
            let p = 1. - (x - s.px).hypot(z - s.pz) / (s.r * 0.62)
                + 0.22 * n.n2(x * 0.06 + 9., z * 0.06 + s.seed);
            if p > 0. {
                let e = 1. - n.n2(x * 0.085 + s.seed, z * 0.085).abs();
                h += s.peak * p.min(1.).powf(1.35) * (0.55 + 0.6 * e * e);
            }
        }
        let mut cut = 99.;
        if s.split != 0. {
            cut = (x - s.x) * s.ca
                + (z - s.z) * s.sa
                + s.r * 0.10
                + 2.6 * n.n2(x * 0.07, z * 0.07 + s.seed)
                + 1.1 * n.n2(x * 0.2 + s.seed, z * 0.2);
            h -= ss(-0.5, 0.5, cut) * (1.6 + s.r * 0.085);
        }
        let mut wet = 99.;
        if s.brook != 0. {
            let ax = x - s.lx;
            let az = z - s.lz;
            let along = ax * s.dx + az * s.dz;
            let off = -ax * s.dz + az * s.dx;
            let len = (s.sx - s.lx).hypot(s.sz - s.lz);
            let chan = if along < -len || along > 5. {
                99.
            } else {
                (off - 0.9
                    * ((along + len) * 0.42).sin()
                    * ss(0., 4., -along)
                    * ss(0., 4., along + len))
                .abs()
                    - s.w
            };
            let pond =
                (x - s.sx).hypot(z - s.sz) / (1. + 0.22 * n.n2(x * 0.16, z * 0.16 + s.seed)) - s.sr;
            wet = chan.min(pond);
            let k = 1. - ss(1.2, 8., wet);
            h += (s.level + 0.32 - h) * k;
            if wet < 0. {
                h = s.level - 1.5f64.min(0.35 - wet * 0.75);
            }
        }
        (h, cut, wet)
    }
    fn column(&self, n: &Noise, x: f64, z: f64, lobes: &[Lobe], lo: usize, output: &mut [f64]) {
        let dx = x - self.x;
        let dz = z - self.z;
        output[0] = 0.;
        if dx * dx + dz * dz > self.reach * self.reach {
            return;
        }
        let mut active = [(Lobe::default(), 0.); 40];
        let mut count = 0;
        let mut small = 0.;
        let mut big = 0.;
        for &l in lobes {
            let dx = x - l.x;
            let dz = z - l.z;
            let q = dx * dx + dz * dz;
            let m = l.r * 1.42 + 1.5;
            if q > m * m {
                continue;
            }
            if count == 0 {
                big = n.n2(x * 0.052 + self.seed, z * 0.052) * 0.26;
                small = n.n2(x * 0.17, z * 0.17 + self.seed) * 0.11;
            }
            active[count] = (
                l,
                q.sqrt() / l.r
                    * (1.
                        + if l.loose != 0. {
                            small * 2.2
                        } else {
                            big + small
                        }),
            );
            count += 1;
            if count == 40 {
                break;
            }
        }
        if count == 0 {
            return;
        }
        let (surf, cut, wet) = self.surface(n, x, z);
        output[0] = count as f64;
        output[1] = wet;
        // Isles.at retains its previous top/depth if no mass beats -9.
        // Split-island gap evaluation still reads that top.
        let (mut top, mut deep) = if output.len() > 2 {
            (output[3], output[4])
        } else {
            (0., 0.)
        };
        for (j, row) in output[2..].chunks_exact_mut(3).enumerate() {
            let y = (j + lo) as f64 + 0.5;
            let (mut best, mut loose) = (-9., false);
            for &(l, rel) in &active[..count] {
                let free = l.loose != 0.;
                let up = if free {
                    l.top + small * 6.
                } else {
                    surf + l.top
                } - y;
                let t = up / l.deep;
                if up < -4. || t > 1.2 {
                    continue;
                }
                let f = 1. - t.clamp(0., 1.);
                let prof = if l.power == 1.05 { f } else { f.powf(l.power) };
                let notch = if up > 1.4 && up < 6.2 {
                    1. - (up - 3.8).abs() / 2.4
                } else {
                    0.
                };
                let lat = (prof - rel) * l.r * 0.84
                    - notch.max(0.) * (l.r * 0.10).min(1.5)
                    - (t - 1.).max(0.) * l.deep * 0.5;
                let d = lat.min(up);
                if d > best {
                    best = d;
                    top = if free { l.top + small * 6. } else { surf };
                    deep = t;
                    loose = free
                }
            }
            let up = top - y;
            if !loose && cut < 98. {
                best = best.min(cut.abs() - (1.7 + self.r * 0.025 - up * 0.045).max(0.))
            }
            if best > -3.4 && best < 3.4 && up > 0.7 {
                let amp = if loose {
                    0.45
                } else {
                    (0.5 + self.r / 34.).min(1.25)
                };
                best = (best + crag(n, x, y, z) * amp * ss(0.7, 4.5, up)).min(best.max(up));
            }
            row.copy_from_slice(&[best, top, deep]);
        }
    }
}
// IslandScratch owns fixed parameter and output arrays. The lobe slice
// is packed once per island and matches the number of source lobes.
#[unsafe(no_mangle)]
unsafe extern "C" fn island_column(
    seed: i32,
    x: f64,
    z: f64,
    lo: i32,
    len: i32,
    count: i32,
    s: *const Island,
    lobes: *const Lobe,
    out: *mut f64,
) {
    const _: () =
        assert!(std::mem::size_of::<Island>() == 24 * 8 && std::mem::size_of::<Lobe>() == 7 * 8);
    FIELD.with_borrow_mut(|cache| {
        if cache.as_ref().map(|v| v.0) != Some(seed) {
            *cache = Some((seed, Noise::new(seed)))
        }
        unsafe {
            (*s).column(
                &cache.as_ref().unwrap().1,
                x,
                z,
                std::slice::from_raw_parts(lobes, count as usize),
                lo as usize,
                std::slice::from_raw_parts_mut(out, 2 + len as usize * 3),
            );
        }
    })
}
