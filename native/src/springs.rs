//! Original Rivers.trace spring selection, independent of river geometry and caches.
use super::{column_grid, terrain_base::BaseLand, world_hash::hash};
pub(super) const WORDS: usize = 9;

fn round_grid(value: f64) -> i32 {
    let v = value / 24.;
    let floor = v.floor();
    (floor + f64::from(u8::from(v - floor >= 0.5))) as i64 as i32
}

/// Return up to four ordered eligible source grid points. The caller may try
/// another point if a trace fails the original length/point-count requirements.
/// The moisture rejection terminates the candidate loop, not merely one attempt.
pub(super) fn select(land: &mut BaseLand, seed: i32, gx: i32, gz: i32,
                     style: usize, frontier: bool, out: &mut [i32; WORDS]) {
    const SEA: f64 = 114.;
    const SPRINGS: f64 = 440.;
    let mut highest = 0.;
    let mut melt = [0.; 2];
    for q in 0..14 {
        let x = (f64::from(gx) + hash(seed,gx.wrapping_mul(16).wrapping_add(q),gz,815)) * SPRINGS;
        let z = (f64::from(gz) + hash(seed,gx,gz.wrapping_mul(16).wrapping_add(q),816)) * SPRINGS;
        let c = land.land(x,z,style,frontier);
        if c[1] > 0.3 && c[0] > SEA + 60. && c[0] < SEA + 260. && c[0] > highest {
            highest = c[0]; melt = [x,z];
        }
    }
    let mut count = 0;
    for t in (if highest > 0. { -1 } else { 0 })..3 {
        let [x,z] = if t < 0 { melt } else {
            [(f64::from(gx) + hash(seed,gx,gz,810+t)) * SPRINGS,
             (f64::from(gz) + hash(seed,gx,gz,820+t)) * SPRINGS]
        };
        let p = [round_grid(x),round_grid(z)];
        let [px,pz] = column_grid::drainage_point(seed,p);
        let c = land.land(px,pz,style,frontier);
        if c[0] < SEA + 9. || c[7] < 0.98 || c[0] > SEA + 280. { continue; }
        let wet = (if style == 4 { 1.35 } else { 1.0 }) *
            (if c[6] > 0.4 { 0.10 } else if c[5] == 7. { 0.30 } else if c[5] == 5. { 0.34 } else { 0.74 });
        if t >= 0 && hash(seed,gx,gz,830+t) > wet { break; }
        out[1+2*count..3+2*count].copy_from_slice(&p);
        count += 1;
    }
    out[0] = count as i32;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_spring_candidates() {
        let mut count = 0; let mut nonempty = 0; let mut out = [0; WORDS];
        for line in include_str!("../tools/spring_fixtures.txt").lines() {
            let mut p = line.split_whitespace();
            let seed = p.next().unwrap().parse().unwrap();
            let style = p.next().unwrap().parse().unwrap();
            let frontier = p.next().unwrap()=="1";
            let gx = p.next().unwrap().parse().unwrap(); let gz = p.next().unwrap().parse().unwrap();
            let expected: Vec<i32> = p.map(|v| v.parse().unwrap()).collect();
            let mut land = BaseLand::new(seed);
            select(&mut land,seed,gx,gz,style,frontier,&mut out);
            assert_eq!(&out[..1+2*out[0] as usize],expected.as_slice(),"fixture {count}");
            if out[0] != 0 { nonempty += 1; } count += 1;
        }
        assert_eq!(count,960); assert!(nonempty>100);
    }
    #[test]
    fn java_grid_round_ties_and_signed_wrap() {
        assert_eq!(round_grid(-12.),0); assert_eq!(round_grid(12.),1);
        assert_eq!(round_grid(-36.),-1); assert_eq!(round_grid(36.),2);
        assert_eq!(round_grid(24.*2147483648.),i32::MIN);
    }
}
