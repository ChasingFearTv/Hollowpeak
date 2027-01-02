//! Original engine.phys.Mover.depth sphere/density contact kernel.
//! No allocation, host state, or GPU dependency; shared by native movement.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Contact {
    pub normal: [f64; 3],
    pub depth: f64,
}

pub(crate) fn contact(
    center: [f64; 3],
    radius: f64,
    density: impl Fn([f64; 3]) -> f64,
    normal: impl Fn([f64; 3]) -> [f64; 3],
) -> Option<Contact> {
    if !center.iter().all(|v| v.is_finite()) || !radius.is_finite() || !(0. ..=4.).contains(&radius) || radius == 0. {
        return None;
    }
    let d0 = density(center);
    let n = normal(center);
    let at = |t: f64| std::array::from_fn(|i| center[i] + n[i] * t);
    let depth = if d0 > 0. {
        let mut t = 0.;
        while t < 1.6 && density(at(t)) > 0. { t += 0.1; }
        t + radius * 0.9
    } else {
        if density(at(-radius)) <= 0. { return None; }
        let (mut lo, mut hi) = (0., radius);
        for _ in 0..6 {
            let m = (lo + hi) / 2.;
            if density(at(-m)) > 0. { hi = m; } else { lo = m; }
        }
        let depth = radius - hi;
        if depth < 0.002 { return None; }
        depth
    };
    Some(Contact { normal: n, depth })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn density(mode: usize, p: [f64;3]) -> f64 {
        let [x,y,z] = p;
        match mode {
            0 => 10. - y,
            1 => 10. + x * 0.4 - z * 0.2 - y,
            2 => y - 10.,
            3 => 2. - (x*x+(y-10.)*(y-10.)+z*z).sqrt(),
            4 => -1.,
            _ => x - 1.,
        }
    }
    fn normal(mode: usize, p: [f64;3]) -> [f64;3] {
        let n: [f64;3] = std::array::from_fn(|i| {
            let mut a = p; let mut b = p;
            a[i] -= 0.35; b[i] += 0.35;
            density(mode,a) - density(mode,b)
        });
        let len = (n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt();
        if len < 1e-6 { [0.,1.,0.] } else { n.map(|v| v / len) }
    }
    #[test]
    fn original_mover_depth_oracle() {
        let mut rows = 0;
        for line in include_str!("../tools/smooth_contact_fixtures.txt").lines() {
            let mut s = line.split_whitespace();
            let mode: usize = s.next().unwrap().parse().unwrap();
            let p = std::array::from_fn(|_| s.next().unwrap().parse().unwrap());
            let r = s.next().unwrap().parse().unwrap();
            let got = contact(p, r, |q| density(mode,q), |q| normal(mode,q));
            let expected = s.next().unwrap();
            if expected == "none" { assert!(got.is_none(), "{line}: {got:?}"); }
            else {
                let g = got.unwrap_or_else(|| panic!("missing contact: {line}"));
                let n = [expected.parse::<f64>().unwrap(), s.next().unwrap().parse().unwrap(), s.next().unwrap().parse().unwrap()];
                let depth: f64 = s.next().unwrap().parse().unwrap();
                for (a,b) in g.normal.into_iter().zip(n) { assert!((a-b).abs()<1e-10,"{line}: {g:?}"); }
                assert!((g.depth-depth).abs()<1e-10,"{line}: {g:?}");
            }
            assert!(s.next().is_none()); rows += 1;
        }
        assert_eq!(rows, 216);
    }
    #[test]
    fn invalid_contact_inputs_do_not_query_world() {
        for (p,r) in [([f64::NAN,0.,0.],0.3),([0.;3],0.),([0.;3],f64::INFINITY),([0.;3],5.)] {
            assert!(contact(p,r,|_| panic!("density"),|_| panic!("normal")).is_none());
        }
    }
}
