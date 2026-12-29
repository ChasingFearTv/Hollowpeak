//! Native picking based on hp.Space.ray and hp.World.density/normal.
//! Collision and picking are distinct: leaves and plants can be picked even
//! when non-solid; liquids are traversed; natural smooth ground uses density.
use crate::{collision::{self, Box6}, world::{World, key, index}, world_hash::hash};
use glam::{DVec3, IVec3};
use std::io::{self, Read, ErrorKind::InvalidData};

pub struct RayRules {
    cubic: bool,
    kind: [u8; 256],
    fallback: [u8; 256],
    seed: i32,
}
impl RayRules {
    pub fn read(r: &mut impl Read, seed: i32) -> io::Result<Self> {
        let mut cubic = [0];
        let mut kind = [0; 256];
        let mut fallback = [0; 256];
        r.read_exact(&mut cubic)?;
        r.read_exact(&mut kind)?;
        r.read_exact(&mut fallback)?;
        if cubic[0] > 1 || kind.iter().any(|&k| k > 7) || fallback.iter().any(|&k| k > 4) {
            return Err(InvalidData.into());
        }
        Ok(Self { cubic: cubic[0] != 0, kind, fallback, seed })
    }
    pub(crate) fn plant_id(&self,v:u16)->bool {self.kind[v as u8 as usize]==5}
    fn smooth(&self, v: u16) -> bool {
        self.kind[usize::from(v as u8)] == 1 && v & 0x8000 == 0
    }
    pub(crate) fn natural_cube(&self,v:u16)->bool { self.cubic && self.smooth(v) }
    pub(crate) fn cubic_mode(&self)->bool { self.cubic }
    pub(crate) fn uses_density(&self, v: u16) -> bool {
        !self.cubic && self.smooth(v)
    }
    fn plant(&self, cell: IVec3) -> Box6 {
        // Preserve original Java's float rounding, including the .24f radius.
        let a = (0.5 + (hash(self.seed, cell.x, cell.z, 77) - 0.5) * 0.4) as f32;
        let b = (0.5 + (hash(self.seed, cell.x, cell.z, 78) - 0.5) * 0.4) as f32;
        [a - 0.24, 0., b - 0.24, a + 0.24, 0.8, b + 0.24]
    }
}
static PLANT: Box6 = [0.2, 0., 0.2, 0.8, 0.8, 0.8];
static FIX: Box6 = [0.3, 0., 0.3, 0.7, 0.8, 0.7];
#[derive(Debug, Clone, Copy)]
pub(crate) struct Hit {
    pub cell: IVec3,
    pub normal: IVec3,
    pub distance: f64,
}
// Slab test uses the original Space.ray face priority and works on exactly
// axis-aligned rays without 0/0 or a NaN at the edge of a voxel.
fn intersect(o: DVec3, d: DVec3, b: &Box6, max: f64) -> Option<(f64, IVec3)> {
    let mut entry = 0.;
    let mut exit = max;
    let mut normal = IVec3::Y;
    for axis in 0..3 {
        let lo = f64::from(b[axis]);
        let hi = f64::from(b[axis + 3]);
        if d[axis].abs() < 1e-9 {
            if o[axis] < lo || o[axis] > hi { return None; }
            continue;
        }
        let mut p = (lo - o[axis]) / d[axis];
        let mut q = (hi - o[axis]) / d[axis];
        let mut sign = -1;
        if p > q { std::mem::swap(&mut p, &mut q); sign = 1; }
        if p > entry {
            entry = p;
            normal = IVec3::ZERO;
            normal[axis] = sign;
        }
        if q < exit { exit = q; }
        if entry > exit { return None; }
    }
    Some((entry, normal))
}
impl World {
    fn voxel_for_ray(&self, p: IVec3) -> Option<u16> {
        if !(0..512).contains(&p.y) { return None; }
        self.chunks.get(&key(p)).map(|c| c.cells[index(p)])
    }
    // Java World.den: apply the block-kind sign convention, not a raw-density
    // interpolation over all blocks. Placed natural material is a crisp cube.
    fn density_corner(c: Option<&crate::world::Chunk>, p: IVec3, rules: &RayRules) -> f64 {
        if p.y < 0 { return 127.; }
        if p.y >= 512 { return -127.; }
        let Some(c) = c else { return -1.; };
        let i = index(p);
        let d = c.density[i];
        f64::from(if rules.smooth(c.cells[i]) { d.max(1) } else { d.clamp(-127, -1) })
    }
    fn terrain_density(&self, p: DVec3, rules: &RayRules) -> f64 {
        if rules.cubic { return -1.; }
        let p = p - DVec3::splat(0.5);
        let cell = p.floor().as_ivec3();
        let f = p - cell.as_dvec3();
        // Usually all eight samples are in one chunk. Resolve the four x/z
        // columns once, retaining the original Java accumulation order.
        let base = key(cell);
        let c00 = self.chunks.get(&base);
        let c10 = if cell.x & 31 == 31 { self.chunks.get(&key(cell + IVec3::X)) } else { c00 };
        let c01 = if cell.z & 31 == 31 { self.chunks.get(&key(cell + IVec3::Z)) } else { c00 };
        let c11 = if cell.z & 31 != 31 { c10 } else if cell.x & 31 != 31 { c01 }
            else { self.chunks.get(&key(cell + IVec3::X + IVec3::Z)) };
        let cols = [c00,c10,c01,c11];
        let mut r = 0.;
        for k in 0..8 {
            let offset = IVec3::new(k & 1, (k >> 1) & 1, k >> 2);
            let w = (if offset.x != 0 { f.x } else { 1. - f.x })
                * (if offset.y != 0 { f.y } else { 1. - f.y })
                * (if offset.z != 0 { f.z } else { 1. - f.z });
            if w > 0. { r += w * Self::density_corner(cols[(offset.x+2*offset.z) as usize], cell + offset, rules); }
        }
        r
    }
    pub(crate) fn has_smooth_terrain(&self) -> bool {
        self.ray_rules.as_ref().is_some_and(|r| !r.cubic)
    }
    // Trilinear density is a convex combination of corner values. If no
    // positive corner lies in the sphere's bounding cells, contact cannot
    // exist; skip the six normal samples and bisection. For an inside center,
    // the positive-corner condition is necessarily satisfied as well.
    fn may_contact(&self,p: DVec3,radius:f64,rules:&RayRules)->bool {
        let a=(p-DVec3::splat(radius+0.5)).floor().as_ivec3();
        let b=(p+DVec3::splat(radius-0.5)).floor().as_ivec3()+IVec3::ONE;
        for z in a.z..=b.z { for x in a.x..=b.x {
            let c=self.chunks.get(&key(IVec3::new(x,0,z)));
            for y in a.y..=b.y {
                if Self::density_corner(c,IVec3::new(x,y,z),rules)>0. { return true; }
            }
        } }
        false
    }
    pub(crate) fn density_at(&self, p: DVec3) -> f64 {
        if !p.is_finite() || p.abs().max_element() >= f64::from(i32::MAX)-4096. { return -1.; }
        self.ray_rules.as_ref().map_or(-1., |rules| self.terrain_density(p,rules))
    }
    pub(crate) fn smooth_contact(&self, p: DVec3, radius: f64) -> Option<crate::smooth_contact::Contact> {
        let rules = self.ray_rules.as_ref()?;
        if rules.cubic || !p.is_finite() || p.abs().max_element() >= f64::from(i32::MAX)-4096.
            || !radius.is_finite() || !(0. ..=4.).contains(&radius) || radius==0.
            || !self.may_contact(p,radius,rules) { return None; }
        crate::smooth_contact::contact(p.to_array(),radius,
            |q| self.terrain_density(DVec3::from_array(q),rules),
            |q| self.terrain_normal(DVec3::from_array(q),rules).to_array())
    }
    fn terrain_normal(&self, p: DVec3, rules: &RayRules) -> DVec3 {
        let e = 0.35;
        let n = DVec3::new(
            self.terrain_density(p - DVec3::X * e, rules) - self.terrain_density(p + DVec3::X * e, rules),
            self.terrain_density(p - DVec3::Y * e, rules) - self.terrain_density(p + DVec3::Y * e, rules),
            self.terrain_density(p - DVec3::Z * e, rules) - self.terrain_density(p + DVec3::Z * e, rules),
        );
        let len = n.length();
        if len < 1e-6 { DVec3::Y } else { n / len }
    }
    fn surface_hit(&self, o: DVec3, d: DVec3, max: f64, limit: f64, rules: &RayRules) -> Option<Hit> {
        if rules.cubic { return None; }
        let mut previous = 0.;
        let mut q = 0.;
        let mut step = if max > 20. { 0.35 } else { 0.12 };
        while q < limit {
            if self.terrain_density(o + d * q, rules) > 0. {
                let mut a = previous;
                let mut b = q;
                for _ in 0..7 {
                    let m = (a + b) / 2.;
                    if self.terrain_density(o + d * m, rules) > 0. { b = m; } else { a = m; }
                }
                let p = o + d * b;
                let n = self.terrain_normal(p, rules);
                let origin = p.floor().as_ivec3();
                let mut best = 9.;
                let mut chosen = None;
                // Same z, y, x order as the original Space.find.
                for z in -1..=1 { for y in -1..=1 { for x in -1..=1 {
                    let cell = origin + IVec3::new(x, y, z);
                    if !self.voxel_for_ray(cell).is_some_and(|v| rules.smooth(v)) { continue; }
                    let v = cell.as_dvec3() + DVec3::splat(0.5) - p + n * 0.35;
                    let dist = v.length_squared();
                    if dist < best { best = dist; chosen = Some(cell); }
                } } }
                let an = n.abs();
                let axis = if an.y >= an.x * 0.8 && an.y >= an.z * 0.8 { 1 } else if an.x > an.z { 0 } else { 2 };
                let mut normal = IVec3::ZERO;
                normal[axis] = if n[axis] > 0. { 1 } else { -1 };
                return chosen.map(|cell| Hit { cell, normal, distance: b });
            }
            previous = q;
            if q > 12. { step = 0.5; }
            q += step;
        }
        None
    }
    /// Bounded picking query. Uses the actual canonical box table and original
    /// plant offsets. Unknown chunks are not selectable, nor visible through.
    /// Original Java's anchor-cell traversal is retained for protruding props;
    /// selecting their protrusions from a different cell is future work.
    pub(crate) fn shape_ray(&self, o: DVec3, d: DVec3, max: f64) -> Option<Hit> {
        let rules = self.ray_rules.as_ref()?;
        let table = self.collision.as_ref()?;
        let length = d.length();
        if !o.is_finite() || !d.is_finite() || !length.is_finite() || length < 1e-9
            || !max.is_finite() || !(0. ..=64.).contains(&max) || max == 0.
            || o.abs().max_element() >= f64::from(i32::MAX) - 4096. { return None; }
        let d = d / length;
        let mut cell = o.floor().as_ivec3();
        let mut step = IVec3::ZERO;
        let mut t = DVec3::splat(f64::INFINITY);
        let mut delta = t;
        for i in 0..3 {
            if d[i].abs() < 1e-9 { continue; }
            step[i] = if d[i] > 0. { 1 } else { -1 };
            delta[i] = (1. / d[i]).abs();
            t[i] = (if step[i] > 0 { f64::from(cell[i] + 1) - o[i] } else { o[i] - f64::from(cell[i]) }) * delta[i];
        }
        let mut enter = 0.;
        let mut limit = max;
        let mut hit = None;
        // A normalized ray of <=64 m visits fewer than 116 cells. The explicit
        // bound is a second line of defense against degenerate input.
        for _ in 0..256 {
            if enter >= max { break; }
            if !self.chunks.contains_key(&key(cell)) { limit = enter; break; }
            if let Some(v) = self.voxel_for_ray(cell).filter(|&v| v as u8 != 0) {
                let id = usize::from(v as u8);
                let mut boxes = table.boxes(v);
                if !rules.cubic && rules.smooth(v) { boxes = &[]; }
                let plant;
                if rules.kind[id] == 4 { boxes = collision::FULL; }
                else if boxes.is_empty() {
                    boxes = match rules.fallback[id] {
                        1 => collision::FULL,
                        2 => std::slice::from_ref(&PLANT),
                        3 => { plant = rules.plant(cell); std::slice::from_ref(&plant) },
                        4 => std::slice::from_ref(&FIX),
                        _ => &[],
                    };
                }
                for b in boxes {
                    if let Some((distance, normal)) = intersect(o - cell.as_dvec3(), d, b, max)
                        && hit.is_none_or(|h: Hit| distance < h.distance) {
                        hit = Some(Hit { cell, normal, distance });
                    }
                }
                if let Some(h) = hit { limit = h.distance; break; }
            }
            // Same strict tie order as Space.ray (z, then y, then x).
            let axis = if t.x < t.y && t.x < t.z { 0 } else if t.y < t.z { 1 } else { 2 };
            enter = t[axis];
            t[axis] += delta[axis];
            cell[axis] += step[axis];
        }
        self.surface_hit(o, d, max, limit, rules).or(hit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{collision::CollisionTable, world::{Chunk, Key}};
    use glam::Vec3;

    fn scene(cubic: bool) -> World {
        let slab = [[0., 0., 0., 1., 0.5, 1.]];
        let panel = [[0., 0., 0.42, 1., 1., 0.58]];
        let table = collision::fixture(&[&[], collision::FULL, &slab, &panel], |v| match v {
            1 | 0x8001 | 80 => 1,
            336 => 2,
            3152 => 3,
            _ => 0,
        });
        let mut kind = [0; 256];
        for (id, k) in [(1, 1), (30, 2), (40, 4), (50, 5), (51, 5), (75, 7), (80, 6)] { kind[id] = k; }
        let mut fallback = [0; 256];
        for (id, k) in [(40, 1), (50, 2), (51, 3), (75, 4)] { fallback[id] = k; }
        let mut w = World {
            chunks: Default::default(), solid_ids: [0; 256], start: Vec3::ZERO,
            collision: Some(CollisionTable::read(&mut &table[..]).unwrap()),
            ray_rules: Some(RayRules { cubic, kind, fallback, seed: -123 }),
        };
        for x in [-1, 0] {
            w.chunks.insert(Key::new(x, 0), Chunk { bio: [0; 1024], farm: false, cells: vec![0; 32*32*512], density: vec![-127; 32*32*512] });
        }
        let mut put = |x, y, z, v, d| {
            let p = IVec3::new(x, y, z);
            let c = w.chunks.get_mut(&key(p)).unwrap();
            c.cells[index(p)] = v;
            c.density[index(p)] = d;
        };
        for (z, v) in [(5,336), (7,30), (9,3152), (11,50), (13,51), (15,40), (17,75)] {
            put(2,10,z,v,-127); put(4,10,z,80,-127);
        }
        put(-1,10,19,336,-127); put(1,10,19,80,-127);
        for x in 4..=8 { for z in 21..=25 { for y in 8..=10 {
            put(x,y,z,1,if y==10 { (30+(x-4)*8) as i8 } else { 100 });
        } } }
        put(9,10,23,0x8001,70);
        w
    }
    #[test]
    fn original_java_ray_fixture() {
        let worlds = [scene(false), scene(true)];
        let mut rows = 0;
        for line in include_str!("../tools/ray_fixtures.txt").lines() {
            let mut fields = line.split_whitespace();
            let mode: usize = fields.next().unwrap().parse().unwrap();
            let a: [f64; 6] = std::array::from_fn(|_| fields.next().unwrap().parse().unwrap());
            let got = worlds[mode].shape_ray(DVec3::new(a[0],a[1],a[2]),DVec3::new(a[3],a[4],a[5]),7.);
            let first = fields.next().unwrap();
            if first == "none" { assert!(got.is_none(), "{line}: {got:?}"); }
            else {
                let x: i32 = first.parse().unwrap();
                let p: [i32;5] = std::array::from_fn(|_| fields.next().unwrap().parse().unwrap());
                let distance: f64 = fields.next().unwrap().parse().unwrap();
                let hit = got.unwrap_or_else(|| panic!("Missing hit: {line}"));
                assert_eq!(hit.cell, IVec3::new(x,p[0],p[1]), "{line}");
                assert_eq!(hit.normal, IVec3::new(p[2],p[3],p[4]), "{line}");
                assert!((hit.distance-distance).abs() < 1e-9, "{line}: {hit:?}");
            }
            assert!(fields.next().is_none());
            rows += 1;
        }
        assert_eq!(rows, 48);
    }
    #[test]
    fn axis_boundaries_invalid_input_and_unloaded_space() {
        let w = scene(true);
        // Exact zero direction components and integer starting coordinates.
        let hit = w.shape_ray(DVec3::new(2., 12.5, 5.5), -DVec3::Y, 7.).unwrap();
        assert_eq!(hit.cell, IVec3::new(2,10,5));
        assert_eq!(hit.normal, IVec3::Y);
        assert!(w.shape_ray(DVec3::ZERO, DVec3::ZERO,7.).is_none());
        assert!(w.shape_ray(DVec3::ZERO, DVec3::X, f64::INFINITY).is_none());
        assert!(w.shape_ray(DVec3::splat(f64::NAN),DVec3::X,7.).is_none());
        assert!(w.shape_ray(DVec3::new(-33.,10.25,19.5),DVec3::X,64.).is_none());
        // Reach is metric, not dependent on the length of the input direction.
        assert!(w.shape_ray(DVec3::new(0.5,10.25,5.5),DVec3::X*2.,1.).is_none());
        assert_eq!(w.pick(Vec3::new(2.5,12.5,5.5),Vec3::NEG_Y), Some((IVec3::new(2,10,5),IVec3::new(2,11,5))));
    }
    #[test]
    fn density_columns_match_independent_corner_queries() {
        let mut w = scene(false);
        // Cross x=0 and z=32, including a missing diagonal and top/bottom.
        w.chunks.insert(Key::new(0,1), Chunk { bio:[0;1024], farm:false,
            cells:vec![1;32*32*512], density:vec![39;32*32*512] });
        let rules = w.ray_rules.as_ref().unwrap();
        for x in [-32.25,-0.6,-0.1,0.25,0.6,5.7,31.8,32.2] {
            for z in [0.25,23.6,31.1,31.8,32.3,32.7] {
                for y in [-0.25,0.5,9.9,10.8,511.8,512.2] {
                    let p = DVec3::new(x,y,z);
                    let q = p-DVec3::splat(0.5);
                    let c=q.floor().as_ivec3(); let f=q-c.as_dvec3();
                    let mut reference=0.;
                    for k in 0..8 {
                        let off=IVec3::new(k&1,k>>1&1,k>>2);
                        let weight=(if off.x!=0 {f.x}else{1.-f.x})*(if off.y!=0{f.y}else{1.-f.y})*(if off.z!=0{f.z}else{1.-f.z});
                        if weight>0. {
                            let cell=c+off;
                            reference+=weight*World::density_corner(w.chunks.get(&key(cell)),cell,rules);
                        }
                    }
                    assert_eq!(w.density_at(p).to_bits(),reference.to_bits(),"{p:?}");
                }
            }
        }
    }
    #[test]
    fn reject_invalid_ray_metadata() {
        let mut b = [0;513];
        assert!(RayRules::read(&mut &b[..512], 0).is_err());
        b[0]=2;
        assert!(RayRules::read(&mut &b[..], 0).is_err());
        b[0]=0; b[1]=8;
        assert!(RayRules::read(&mut &b[..], 0).is_err());
        b[1]=0; b[512]=5;
        assert!(RayRules::read(&mut &b[..], 0).is_err());
        b[512]=0;
        assert!(RayRules::read(&mut &b[..], 0).is_ok());
    }
}
