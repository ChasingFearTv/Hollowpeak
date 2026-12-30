//! Original Gen.generate terrestrial density, independent of JVM and renderer.
//! Shared by the chunk producer and the floating-island fallback.
use super::noise::Noise;
pub(crate) const MAX_NY: usize = 130;
pub(crate) const LATTICE_NODES: usize = 81;

pub(super) fn ss(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub(super) fn crag(n: &Noise, x: f64, y: f64, z: f64) -> f64 {
    let a = n.n3(x * 0.105, y * 0.022, z * 0.105).abs();
    let b = n.n3(x * 0.21 + 40., y * 0.060, z * 0.21).abs();
    let w = n.n3(x * 0.019, y * 0.013, z * 0.019 + 70.);
    let ly = (y + 9. * w) * (0.135 + 0.02 * w);
    let f = ly - ly.floor();
    let on = ss(-0.12, 0.30, n.n3(x * 0.027 + 140., y * 0.031, z * 0.027));
    (0.30 - a.min(0.42)) * 3.4 + (0.20 - b.min(0.32)) * 1.5 + (ss(0., 0.22, f) - f) * 1.5 * on
}

/// Interpolate one column in the same order as Gen.generate. Only one column
/// is materialized; no 1024-column expanded lattice is needed.
pub(crate) fn interpolate(nodes: &[[f64; 4]], ny: usize, ci: usize, dst: &mut [f64]) {
    debug_assert_eq!(nodes.len(), LATTICE_NODES * ny);
    debug_assert_eq!(dst.len(), 4 * ny);
    debug_assert!(ci < 1024);
    let (x,z)=(ci%32,ci/32);
    let u=((x%4) as f64+0.5)/4.;
    let v=((z%4) as f64+0.5)/4.;
    let b=(x/4+z/4*9)*ny;
    let (w0,w1,w2,w3)=((1.-u)*(1.-v),u*(1.-v),(1.-u)*v,u*v);
    for k in 0..ny {
        for q in 0..4 {
            dst[q*ny+k]=nodes[b+k][q]*w0+nodes[b+ny+k][q]*w1
                +nodes[b+9*ny+k][q]*w2+nodes[b+10*ny+k][q]*w3;
        }
    }
}

/// Parameters in the existing density ABI's original order.
pub(crate) fn parameters(n: &Noise, x:i32, z:i32, p:&[f64;20], hold:i32) -> [f64;9] {
    let (x,z)=(f64::from(x),f64::from(z));
    let (height,amp,edge,mm,slope)=(p[0],p[1],p[3],p[5],p[9]);
    let inv=if edge<=1. {1.}else{1./(1.+(slope*slope).min(36.)).sqrt()};
    let rough=( (slope-0.60).clamp(0.,1.)*1.3+mm*0.25*ss(0.35,0.7,slope)).min(1.)*ss(1.5,7.,edge);
    let open=edge>9. && height>123. && (mm>0.3 || n.n2(x*0.008+500.,z*0.008)>0.12);
    let tight=edge<9. || height<119.;
    let heart=ss(0.25,0.5,mm);
    let halls=0.11*ss(0.12,0.45,n.n2((x+0.5)*0.0031+90.,(z+0.5)*0.0031-40.));
    [height,amp,inv,rough,u8::from(open) as f64,u8::from(tight) as f64,heart,halls,f64::from(hold)]
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn fill(n:&Noise,x:i32,z:i32,ny:usize,f:&[f64],params:&[f64;9],chs:&[[f64;3]],out:&mut [f64],ext:&mut [u8]) {
    debug_assert_eq!(f.len(),4*ny);
    debug_assert_eq!(out.len(),ext.len());
    debug_assert!(out.is_empty() || ((out.len()-1)>>2)+1<ny);
    let [height,amplitude,inv,rough,open,tight,heart,halls,hold]=*params;
    let (x,z)=(f64::from(x),f64::from(z));
    for i in 0..out.len() {
        let y = i as f64 + 0.5;
        let t = ((i & 3) as f64 + 0.5) / 4.;
        let sample = |q: usize| {
            let k = q * ny + (i >> 2);
            f[k] + (f[k + 1] - f[k]) * t
        };
        let dep = height - y;
        let mut d = (dep + amplitude * sample(0)) * inv;
        if rough > 0.05 && d > -3. && d < 3. {
            d += crag(n, x, y, z) * rough
        }
        ext[i] = u8::from(d <= 0.);
        if d > 0. {
            let att = if open != 0. {
                1.
            } else if tight != 0. {
                ss(7., 17., dep)
            } else {
                ss(3., 12., dep)
            };
            let (a, b) = (sample(1), sample(2));
            let dc =
                ((a * a + b * b).sqrt() - 0.125 * att * ss(3., 8., y)) * 21. + (1. - att) * 8.;
            let thr = 0.40
                + (1. - ss(6., 22., y)) * 0.5
                + ss(108., 174., y) * (0.32 - 0.26 * heart * ss(14., 34., dep))
                - halls * ss(20., 40., dep)
                + (1. - ss(7., 20., dep)) * 1.2;
            d = d.min(dc.min((thr - sample(3)) * 24.));
        }
        for c in chs {
            let (px, pz) = (x + 0.5, z + 0.5);
            let dx = px - c[0];
            let dz = pz - c[1];
            let dd = (dx * dx + dz * dz).sqrt();
            d = d.min(99.);
            if dd > 64. {
                continue;
            }
            let wob = n.n3(px * 0.06, y * 0.05, pz * 0.06) * 2.6;
            if y > 54. {
                d = d.min(dd - (c[2] + wob + ss(119., 148., y) * 3.))
            }
            let ey = (y - 64.) / if y > 64. { 22. } else { 17. };
            let er = dd / 46.;
            d = d.min(((er * er + ey * ey).sqrt() - 1.) * 14. + wob * 1.6);
        }
        if i < 3 || ((i as f64) < hold && i as f64 >= hold - 4. && y < height) {
            d = d.max(1.)
        }
        out[i] = d;
    }
}
