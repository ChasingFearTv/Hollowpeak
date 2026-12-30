//! From ItzAngel90's native port of the game.
//! MeshWriter's daylight/deep split and stable index compaction.
//! No renderer, JVM, allocation, or persistent world state. The caller owns
//! the two remap spans and exact-sized outputs. One-based map entries reserve
//! zero for unused vertices. Deep vertices follow first triangle encounter;
//! daylight vertices retain original source order, even when shared with deep.
const VERT: usize = 7;
/// Only keeps the counts within Java's numbers. The port allowed an eighth of this, which a chunk full of furniture exceeds.
pub(crate) const MAX_WIRE_WORDS: usize = 128 * 1024 * 1024;

fn is_lit(v: &[u32], tri: &[u32]) -> bool {
    tri.iter().any(|&i| v[i as usize * VERT + 4] & 255 != 0)
}
fn valid(v: &[u32], groups: [&[u32]; 3], maps: &[u32]) -> bool {
    v.len() <= 2 * MAX_WIRE_WORDS
        && v.len().is_multiple_of(VERT)
        && maps.len() == 2 * (v.len() / VERT)
        && groups.iter().all(|g| g.len() <= 2 * MAX_WIRE_WORDS
            && g.len().is_multiple_of(3)
            && g.iter().all(|&i| (i as usize) < v.len() / VERT))
}

/// [daylight vertex count, daylight solid index count, deep vertex count,
/// deep index count]. Cutout and water indices always remain in daylight.
pub(crate) fn plan(shallow: bool, v: &[u32], groups: [&[u32]; 3], maps: &mut [u32]) -> Option<[u32; 4]> {
    if !valid(v, groups, maps) { return None; }
    maps.fill(0);
    let (day, deep) = maps.split_at_mut(v.len() / VERT);
    let mut counts = [0u32; 4];
    for tri in groups[0].chunks_exact(3) {
        if is_lit(v, tri) {
            counts[1] += 3;
            for &i in tri { day[i as usize] = 1; }
        } else if !shallow {
            counts[3] += 3;
            for &i in tri {
                let slot = &mut deep[i as usize];
                if *slot == 0 { counts[2] += 1; *slot = counts[2]; }
            }
        }
    }
    for group in &groups[1..] {
        for &i in *group { day[i as usize] = 1; }
    }
    for slot in day {
        if *slot != 0 { counts[0] += 1; *slot = counts[0]; }
    }
    let n = counts.map(|x| x as usize);
    if n[0] * VERT > MAX_WIRE_WORDS || n[2] * VERT > MAX_WIRE_WORDS
        || n[1] + groups[1].len() + groups[2].len() > MAX_WIRE_WORDS
        || n[3] > MAX_WIRE_WORDS { return None; }
    Some(counts)
}

/// Emit into exact-sized, disjoint output arrays. No source is modified.
/// Validate external extents and index/map ranges even in the second call.
pub(crate) fn emit(shallow: bool, v: &[u32], groups: [&[u32]; 3], maps: &[u32], counts: [u32; 4],
                   vertices: [&mut [u32]; 2], indices: [&mut [u32]; 2]) -> bool {
    if !valid(v, groups, maps) { return false; }
    let n = counts.map(|x| x as usize);
    // Bound before multiplication, including on 32-bit hosts.
    if n.iter().any(|&x| x > MAX_WIRE_WORDS) { return false; }
    let [day_v, deep_v] = vertices;
    let [day_i, deep_i] = indices;
    if day_v.len() != n[0] * VERT || deep_v.len() != n[2] * VERT
        || day_i.len() != n[1] + groups[1].len() + groups[2].len() || deep_i.len() != n[3]
        || [day_v.len(), deep_v.len(), day_i.len(), deep_i.len()].iter().any(|&x| x > MAX_WIRE_WORDS)
        || (shallow && (n[2] != 0 || n[3] != 0)) { return false; }
    let (day, deep) = maps.split_at(v.len() / VERT);
    // The day map must be contiguous in source order. The deep map is
    // assigned in triangle order; verify its range and first-use sequence.
    let mut used_day = 0;
    for (src, (&a, &b)) in v.chunks_exact(VERT).zip(day.iter().zip(deep)) {
        if a != 0 {
            if used_day >= n[0] || a as usize != used_day + 1 { return false; }
            day_v[used_day * VERT..(used_day + 1) * VERT].copy_from_slice(src);
            used_day += 1;
        }
        if b as usize > n[2] { return false; }
    }
    if used_day != n[0] { return false; }
    let mut d = 0;
    let mut e = 0;
    let mut next_deep = 1u32;
    for tri in groups[0].chunks_exact(3) {
        if is_lit(v, tri) {
            if d + 3 > n[1] { return false; }
            for &i in tri {
                let a = day[i as usize];
                if a == 0 { return false; }
                day_i[d] = a - 1; d += 1;
            }
        } else if !shallow {
            if e + 3 > deep_i.len() { return false; }
            for &i in tri {
                let b = deep[i as usize];
                if b == 0 || b > next_deep { return false; }
                if b == next_deep {
                    let o = (b as usize - 1) * VERT;
                    let src = i as usize * VERT;
                    deep_v[o..o + VERT].copy_from_slice(&v[src..src + VERT]);
                    next_deep += 1;
                }
                deep_i[e] = b - 1; e += 1;
            }
        }
    }
    if d != n[1] || e != n[3] || next_deep as usize != n[2] + 1 { return false; }
    for group in &groups[1..] {
        for &i in *group {
            let a = day[i as usize];
            if a == 0 { return false; }
            day_i[d] = a - 1; d += 1;
        }
    }
    d == day_i.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Rng(u32);
    impl Rng { fn next(&mut self) -> u32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; self.0 } }
    fn fixture(case: usize) -> (Vec<u32>, [Vec<u32>; 3]) {
        let count = if case == 0 { 0 } else if case == 64 { 160_001 } else if case == 65 { 160_003 } else if case == 66 { 280_001 } else { 1 + case * 37 % 307 };
        let mut r = Rng(0x7a93_31e5 ^ case as u32);
        let mut v = Vec::with_capacity(count * 7);
        for i in 0..count {
            for w in 0..7 {
                let mut x = r.next();
                if w == 4 { x = (x & !255) | u32::from(if case == 65 { false } else if case == 66 { i % 3 == 0 } else { case % 7 == 1 || (case % 7 != 2 && i % 3 == 0) }); }
                v.push(x);
            }
        }
        let groups = std::array::from_fn(|g| {
            let n = if count == 0 { 0 } else if case >= 64 { count / (g + 1) } else if (case % 7 == 3 && g == 0) || (case % 7 == 4 && g != 0) { 0 } else { (case * (g + 7) + 11) % 181 };
            (0..n * 3).map(|_| r.next() % count.max(1) as u32).collect()
        });
        (v, groups)
    }
    fn hash(h: &mut u64, x: u32) { *h = (*h ^ u64::from(x)).wrapping_mul(0x100000001b3); }
    fn array(h: &mut u64, a: &[u32]) { hash(h,a.len() as u32); for &x in a { hash(h,x); } }
    #[test]
    fn original_mesh_writer() {
        for line in include_str!("../tests/mesh_finish_fixtures.txt").lines() {
            let mut p=line.split_whitespace();
            let case=p.next().unwrap().parse().unwrap();
            let shallow=p.next().unwrap()=="1";
            let want=u64::from_str_radix(p.next().unwrap(),16).unwrap();
            let (v, g)=fixture(case); let groups=g.each_ref().map(Vec::as_slice);
            let mut maps=vec![0;2*v.len()/VERT];
            let c=plan(shallow,&v,groups,&mut maps).unwrap(); let n=c.map(|x|x as usize);
            let mut dv=vec![0;n[0]*VERT]; let mut di=vec![0;n[1]+g[1].len()+g[2].len()];
            let mut ev=vec![0;n[2]*VERT]; let mut ei=vec![0;n[3]];
            assert!(emit(shallow,&v,groups,&maps,c,[&mut dv,&mut ev],[&mut di,&mut ei]));
            let mut h=0xcbf29ce484222325;
            for a in [&dv,&di,&ev,&ei] {array(&mut h,a);}
            for x in [c[0],c[1],g[1].len() as u32,g[2].len() as u32,c[2],c[3]] {hash(&mut h,x);}
            assert_eq!(h,want,"case {case} shallow={shallow}");
        }
    }
    #[test]
    fn invalid_extents_and_indices() {
        let v=[0;7]; let mut m=[0;2];
        assert!(plan(false,&v,[&[0,0,1],&[],&[]],&mut m).is_none());
        assert!(plan(false,&v,[&[0],&[],&[]],&mut m).is_none());
        assert!(plan(false,&v,[&[],&[],&[]],&mut m[..1]).is_none());
        let g=[&[0,0,0][..],&[][..],&[][..]];
        let c=plan(false,&v,g,&mut m).unwrap();
        assert!(!emit(false,&v,g,&m,c,[&mut [],&mut [0;6]],[&mut [],&mut [0;3]]));
        m[1]=2;
        assert!(!emit(false,&v,g,&m,c,[&mut [],&mut [0;7]],[&mut [],&mut [0;3]]));
    }
}
