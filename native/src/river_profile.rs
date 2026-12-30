//! Original Rivers.trace waterfall/gorge planning. No JVM or GPU ownership.
//! Inputs are the canonical ordered resting points and original polyline lengths.
use super::world_hash::hash;
const SEA: f64 = 114.;
pub(super) const MAX_NODES: usize = 16_384;

pub(super) fn plan(seed: i32, ids: &[i64], len: &[f64], level: &mut [f64], great: &mut [f64], wide: &mut [f64], along: &mut [f64]) {
    let nodes = ids.len();
    debug_assert!(nodes > 0 && nodes <= MAX_NODES);
    debug_assert!( [len.len(), level.len(), great.len(), wide.len(), along.len()].iter().all(|&n| n == nodes));
    great.fill(0.); wide.fill(0.); along[0] = 0.;
    for k in 1..nodes { along[k] = along[k-1] + len[k-1]; }
    let mut k = 1;
    while k + 1 < nodes {
        let c = ids[k] as u64;
        let ch = ((c ^ (c >> 32)) as i32).wrapping_mul(17).wrapping_add(c as i32);
        if hash(seed,ch,3,814) > 0.8 { k += 1; continue; }
        let reach = 90. + 150. * hash(seed,ch,4,814) + if level[k] > SEA + 55. {110.} else {0.};
        let mut e = k;
        while e + 1 < nodes && along[e+1] - along[k] <= reach { e += 1; }
        if e == k { k += 1; continue; }
        let mut drop = level[k] - level[e];
        if drop > 118. {
            while e > k + 1 && level[k] - level[e] > 118. { e -= 1; }
            drop = level[k] - level[e];
        }
        if drop < 16. || (level[k] - level[k+1]) / len[k].max(1.) < 0.10 { k += 1; continue; }
        let lo = level[e];
        great[k] = drop;
        level[k+1..e].fill(lo);
        k = e;
    }
    // Widths are not read during planning. Separate local upstream widening
    // from the constant downstream suffix; avoid scanning the whole river for
    // each fall. The max of finite nonnegative contributions is order-independent.
    let width = |k: usize| {
        let c = ids[k] as u64;
        let ch = ((c ^ (c >> 32)) as i32).wrapping_mul(17).wrapping_add(c as i32);
        let drop = great[k];
        (drop * 0.15 * (0.55 + 0.8 * hash(seed,ch,5,814))).clamp(1.6,8.5).min(345. / drop)
    };
    for k in 1..nodes-1 {
        if great[k] == 0. { continue; }
        let w = width(k);
        for q in (0..=k).rev() {
            let distance = along[q] - along[k];
            if distance <= -170. { break; }
            let t = ((distance - (-170.)) / 145.).clamp(0.,1.);
            wide[q] = wide[q].max(w * (t * t * (3. - 2. * t)));
        }
    }
    let mut downstream: f64 = 0.;
    for q in 0..nodes {
        if q > 0 && great[q-1] > 0. { downstream = downstream.max(width(q-1) * 0.92); }
        wide[q] = wide[q].max(downstream);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_waterfall_profiles() {
        let mut cases=0;
        for line in include_str!("../tools/river_profile_fixtures.txt").lines() {
            let mut words=line.split_whitespace();
            let seed=words.next().unwrap().parse::<i32>().unwrap();
            let n=words.next().unwrap().parse::<usize>().unwrap();
            let ids: Vec<i64>=(0..n).map(|_| words.next().unwrap().parse().unwrap()).collect();
            let mut floats=|| (0..n).map(|_| f64::from_bits(u64::from_str_radix(words.next().unwrap(),16).unwrap())).collect::<Vec<_>>();
            let len=floats(); let mut level=floats();
            let expected_level=floats(); let expected_great=floats(); let expected_wide=floats(); let expected_along=floats();
            let mut great=vec![0.;n]; let mut wide=vec![0.;n]; let mut along=vec![0.;n];
            plan(seed,&ids,&len,&mut level,&mut great,&mut wide,&mut along);
            for (actual,expected) in [(&level,&expected_level),(&great,&expected_great),(&wide,&expected_wide),(&along,&expected_along)] {
                assert!(actual.iter().zip(expected).all(|(a,b)| a.to_bits()==b.to_bits()),"case {cases}");
            }
            cases+=1;
        }
        assert_eq!(cases,192);
    }
}
