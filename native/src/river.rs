//! Rivers.shape. Segment coordinates, direction and levels are originally
//! Java floats. Subtract endpoints in f32 before widening, as in the game.
use super::{FIELD, density_field::ss, noise::Noise};

#[repr(C)]
pub(super) struct Segment {
    x: f32,
    z: f32,
    end_x: f32,
    end_z: f32,
    level: f32,
    end_level: f32,
    width: f32,
    slope: f32,
    up: f32,
    depth: f32,
    dx: f32,
    dz: f32,
    side: f32,
    lake: f32,
    cliff: f32,
    cx: f32,
    cz: f32,
    cdx: f32,
    cdz: f32,
}

pub(super) fn shape(
    n: &Noise,
    x: f64,
    z: f64,
    h: f64,
    mountain: f64,
    river: f64,
    segments: &[Segment],
) -> [f64; 10] {
    let mut result = [h, river, -1., 99., 0., 0., 0., 0., 0., 0.];
    let mut inside = 1e9;
    let mut bed: f64 = 0.;
    let mut roof: f64 = 1e9;
    let mut out = 99.;
    let mut lout = 0.;
    let mut current = None;
    let gorge = ss(0.08, 0.45, mountain);
    let mut nearest = 99.;
    for s in segments {
        let (x0, z0) = (f64::from(s.x), f64::from(s.z));
        let dx = f64::from(s.end_x - s.x);
        let dz = f64::from(s.end_z - s.z);
        let l2 = dx * dx + dz * dz;
        let u = if l2 < 1e-9 {
            0.
        } else {
            (((x - x0) * dx + (z - z0) * dz) / l2).clamp(0., 1.)
        };
        let (qx, qz) = (x - x0 - dx * u, z - z0 - dz * u);
        let d = (qx * qx + qz * qz).sqrt();
        let mut w = f64::from(s.width);
        if d > w + 56. {
            continue;
        }
        let lake = s.lake != 0.;
        if lake {
            let a = qz.atan2(qx);
            w *= 1.
                + 0.20 * (a * 2. + x0).sin()
                + 0.12 * (a * 3. + z0 * 0.7).sin()
                + 0.10 * n.n2(x * 0.05, z * 0.05);
        } else {
            w *= 1. + 0.22 * n.n2(x * 0.06 + 31., z * 0.06)
        }
        let e = d - w;
        let lv = f64::from(s.level) + f64::from(s.end_level - s.level) * u;
        if e < 0. {
            let q = d / w;
            let b = lv - f64::from(s.depth) * (1. - q * q).max(0.).sqrt() - 0.22;
            if lv < inside - 0.01 || (lv < inside + 0.01 && b < bed) {
                bed = if lv < inside - 0.01 { b } else { bed.min(b) };
                inside = lv;
                current = Some(s);
            }
        } else {
            let slope = if lake { 0.30 } else { f64::from(s.side) };
            let mut r = lv + 0.45 + e * slope + e * e * 0.022;
            if e > 9. {
                r += (e - 9.) * (e - 9.) * 0.085 * gorge
            }
            if s.cliff != 0. {
                let back = (f64::from(s.cx) - x) * f64::from(s.cdx)
                    + (f64::from(s.cz) - z) * f64::from(s.cdz);
                if back > -0.6 {
                    r += (back + 0.6) * 7.
                }
            }
            roof = roof.min(r);
            if e < out {
                out = e;
                lout = lv
            }
        }
        if e < nearest {
            nearest = e;
            result[8] = lv;
            result[9] = if lake { 99. } else { f64::from(s.width) }
        }
    }
    result[3] = nearest.max(0.);
    if let Some(s) = current {
        let speed = if s.lake != 0. {
            0.
        } else {
            (0.45 + f64::from(s.slope) * 16. + f64::from(s.width) * 0.05).min(3.4)
        };
        result[0] = bed.max(4.);
        result[1] = 1.;
        result[2] = inside;
        result[5] = f64::from(s.dx) * speed;
        result[6] = f64::from(s.dz) * speed;
        result[7] = if s.lake != 0. {
            0.
        } else {
            ss(0.035, 0.15, f64::from(s.slope)) * 0.75
        };
        for s in segments.iter().filter(|s| s.up > 0.) {
            let x = x - f64::from(s.x);
            let z = z - f64::from(s.z);
            let d = x.hypot(z);
            let r = f64::from(s.width) + 5.5;
            let diff = (f64::from(s.level) - inside).abs();
            if d < r && diff < 1.2 {
                result[7] = result[7].max(1. - d / r);
                result[0] = result[0].min(inside - f64::from(s.depth) * 0.5 - 1.3 * (1. - d / r));
            }
        }
        for s in segments
            .iter()
            .filter(|s| s.up > 0. && (f64::from(s.level) - inside).abs() < 0.7)
        {
            let x = x - f64::from(s.x);
            let z = z - f64::from(s.z);
            let (dx, dz) = (f64::from(s.dx), f64::from(s.dz));
            let along = x * dx + z * dz;
            let across = z * dx - x * dz;
            if !(0.0..=1.5).contains(&along) || across.abs() > f64::from(s.width) * 0.97 {
                continue;
            }
            result[4] = f64::from(s.up);
            result[7] = 1.;
            result[5] = dx * 2.6;
            result[6] = dz * 2.6;
        }
    } else if nearest < 50. {
        let a = (2.2 - (h - roof).abs()).max(0.) / 2.2;
        let h = h.min(roof) - a * a * 2.2 * 0.25;
        let rim = if out < 3. {
            lout + 0.30 + out.min(1.) * 0.3
        } else {
            lout + 0.6 - (out - 3.) * 0.55
        };
        result[0] = h.max(rim);
        if nearest < 1.2 {
            result[1] = river.max(0.5)
        }
    }
    result
}

// The adapter serializes 19 floats per segment once per tile change and
// supplies a disjoint output buffer of ten doubles. No references retained.
#[unsafe(no_mangle)]
unsafe extern "C" fn river_shape(
    seed: i32,
    x: f64,
    z: f64,
    h: f64,
    mm: f64,
    river: f64,
    count: i32,
    tile: *const Segment,
    out: *mut [f64; 10],
) {
    const _: () = assert!(std::mem::size_of::<Segment>() == 19 * 4);
    let segs = unsafe { std::slice::from_raw_parts(tile, count as usize) };
    FIELD.with_borrow_mut(|cache| {
        if cache.as_ref().map(|v| v.0) != Some(seed) {
            *cache = Some((seed, Noise::new(seed)))
        }
        unsafe { *out = shape(&cache.as_ref().unwrap().1, x, z, h, mm, river, segs) }
    });
}

#[cfg(test)]
mod grid_tests {
    use super::*;
    use crate::column_grid;
    #[test]
    fn mixed_dry_river_and_lake_rows_keep_scalar_outputs() {
        let n=Noise::new(-123);
        let mut tile=Vec::new();
        for i in 0..3 {
            let lake=i==2;
            tile.push(Segment{x:-12.+i as f32*9.,z:3.,end_x:if lake{6.}else{9.},end_z:if lake{3.}else{18.},
                level:119.+i as f32,end_level:119.+i as f32,width:4.+i as f32,slope:0.09,up:if i==0{125.}else{0.},
                depth:2.,dx:0.8,dz:0.6,side:0.52,lake:if lake{1.}else{0.},cliff:0.,cx:0.,cz:0.,cdx:0.,cdz:0.});
        }
        let mut wet=0;
        for j in 0..34 {
            let rows:[[f64;14];34]=std::array::from_fn(|i|{let mut r=[0.;14];r[0]=126.+i as f64*0.13;r[1]=0.3;r[7]=if i%5==0{0.02}else{0.9};r[8]=0.13;r});
            let mut out=[[0.;10];34];
            for segs in [&tile[..],&[][..]] {
                column_grid::rivers(&n,[-16,0],j*34,&rows,segs,&mut out);
                for (i,result) in out.iter().enumerate(){
                    let row=rows[i];let [x,z]=column_grid::point([-16,0],j*34+i);
                    let want=if row[7]>0.02&&!segs.is_empty(){shape(&n,x,z,row[0],row[1],row[8],segs)}else{[row[0],row[8],-1.,99.,0.,0.,0.,0.,0.,0.]};
                    assert_eq!(result.map(f64::to_bits),want.map(f64::to_bits));
                    wet+=usize::from(result[2]>=0.);
                }
            }
        }
        assert!(wet>0);
    }
}
