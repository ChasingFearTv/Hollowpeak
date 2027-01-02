use crate::collision::{self, CollisionTable};
use glam::{DVec3, IVec2, IVec3, Vec3};
use std::{
    collections::HashMap,
    io::{self, ErrorKind::InvalidData, Read},
};
const COUNT: usize = 32 * 32 * 512;
pub type Key = IVec2;
pub fn key(p: IVec3) -> Key {
    IVec2::new(p.x >> 5, p.z >> 5)
}
pub fn index(p: IVec3) -> usize {
    (((p.z & 31) * 32 + (p.x & 31)) * 512 + p.y) as usize
}

pub struct Chunk {
    pub bio: [u8; 1024],
    pub farm: bool,
    pub cells: Vec<u16>,
    pub density: Vec<i8>,
}
pub struct World {
    pub chunks: HashMap<Key, Chunk>,
    pub solid_ids: [u8; 256],
    pub collision: Option<CollisionTable>,
    pub ray_rules: Option<crate::ray::RayRules>,
    pub start: Vec3,
}
fn bytes<const N: usize>(r: &mut &[u8]) -> io::Result<[u8; N]> {
    let mut b = [0; N];
    r.read_exact(&mut b)?;
    Ok(b)
}

// hp.Chunk.pack writes unsigned base-128 run lengths and little-endian values.
fn runs<T: Copy>(
    r: &mut &[u8],
    len: usize,
    read: fn(&mut &[u8]) -> io::Result<T>,
) -> io::Result<Vec<T>> {
    // Initialize each element once from its run, rather than zero-filling
    // the full dense chunk and then overwriting it. No unsafe initialization.
    let mut dst = Vec::new();
    dst.try_reserve_exact(len).map_err(io::Error::other)?;
    while dst.len() < len {
        let mut n = 0;
        for shift in [0, 7, 14] {
            let [b] = bytes(r)?;
            n |= usize::from(b & 127) << shift;
            if b < 128 {
                break;
            }
            if shift == 14 {
                return Err(InvalidData.into());
            }
        }
        if n == 0 || n > len - dst.len() {
            return Err(InvalidData.into());
        }
        let value = read(r)?;
        dst.resize(dst.len() + n, value);
    }
    Ok(dst)
}

impl Chunk {
    pub fn decode(r: &mut &[u8]) -> io::Result<Self> {
        if bytes::<1>(r)? != [0] {
            return Err(InvalidData.into());
        }
        let cells = runs(r, COUNT, |r| Ok(u16::from_le_bytes(bytes(r)?)))?;
        let density = runs(r, COUNT, |r| Ok(bytes::<1>(r)?[0] as i8))?;
        Ok(Self {
            cells,
            density,
            bio: [0; 1024],
            farm: false,
        })
    }
}
impl World {
    pub fn spawn(&mut self) -> io::Result<()> {
        if self.has_smooth_terrain()
            && let Some(floor)=self.floor_surface(self.start.with_y(510.),510)
        {
            let feet=floor.as_dvec3();
            let lo=feet-DVec3::new(0.29,0.,0.29)+DVec3::Y*0.005;
            let hi=feet+DVec3::new(0.29,1.88,0.29);
            if !self.body_blocked(lo,hi) && self.smooth_body_clear(feet,0.29,1.88) {
                self.start=floor+Vec3::Y*1.7;
                return Ok(());
            }
        }
        let p = self.start.floor().as_ivec3();
        for y in (1..510).rev() {
            let q = IVec3::new(p.x, y, p.z);
            if self.solid(q) && !self.solid(q + IVec3::Y) && !self.solid(q + IVec3::Y * 2) {
                self.start.y = y as f32 + 2.7;
                return Ok(());
            }
        }
        Err(InvalidData.into())
    }
    #[cfg(test)]
    pub fn decode(mut r: &[u8]) -> io::Result<Self> {
        if bytes::<4>(&mut r)? != *b"HPF1" {
            return Err(InvalidData.into());
        }
        for expected in [32, 512, 7] {
            if i32::from_be_bytes(bytes(&mut r)?) != expected {
                return Err(InvalidData.into());
            }
        }
        let x = f32::from_be_bytes(bytes(&mut r)?);
        let z = f32::from_be_bytes(bytes(&mut r)?);
        let mut w = World {
            chunks: HashMap::new(),
            solid_ids: [0; 256],
            collision: None, ray_rules: None,
            start: Vec3::new(x, 0., z),
        };
        for id in &mut w.solid_ids {
            *id = bytes::<4>(&mut r)?[3] & 1
        }
        for i in 0..49 {
            w.chunks
                .insert(Key::new(i % 7, i / 7), Chunk::decode(&mut r)?);
        }
        if !r.is_empty() {
            return Err(InvalidData.into());
        }
        w.spawn()?;
        Ok(w)
    }
    pub fn get(&self, p: IVec3) -> u8 {
        self.word(p).unwrap_or(0) as u8
    }
    pub(crate) fn word(&self, p: IVec3) -> Option<u16> {
        if !(0..512).contains(&p.y) { return None; }
        self.chunks.get(&key(p)).map(|c| c.cells[index(p)])
    }
    pub(crate) fn water_at_point(&self, eye: Vec3) -> bool {
        if !eye.is_finite() || !(0.0..512.0).contains(&eye.y) { return false; }
        let p = eye.floor().as_ivec3();
        if self.get(p) != 30 { return false; }
        let fraction = eye.y - eye.y.floor();
        crate::water_view::submerged(true, fraction > 0.88 && self.get(p + IVec3::Y) == 30, fraction)
    }
    pub fn can_edit(&self, p: IVec3) -> bool {
        (1..512).contains(&p.y) && self.chunks.contains_key(&key(p)) && self.get(p) != 21
    }
    pub fn edit(&mut self, p: IVec3, id: u16) -> bool {
        if !self.can_edit(p) {
            return false;
        }
        let c = self.chunks.get_mut(&key(p)).unwrap();
        c.cells[index(p)] = id;
        c.density[index(p)] = if (1..30).contains(&id) { 70 } else if id==30 {0} else { -128 };
        true
    }
    pub fn solid(&self, p: IVec3) -> bool {
        !self.chunks.contains_key(&key(p)) || self.solid_ids[self.get(p) as usize] != 0
    }
    // The wire includes conservative full boxes for natural ground. With the
    // smooth solver available, omit just those boxes; cubic and placed blocks
    // keep their original collision definitions. HPF1 fixtures keep fallback.
    fn motion_boxes(&self, v: u16) -> &[collision::Box6] {
        if self.ray_rules.as_ref().is_some_and(|r| r.uses_density(v)) { return &[]; }
        if let Some(table) = &self.collision { table.boxes(v) }
        else if self.solid_ids[usize::from(v as u8)] != 0 { collision::FULL }
        else { &[] }
    }
    /// Original World.solidAt point semantics: canonical anchor boxes plus
    /// smooth density. Missing terrain is solid for movement/visibility.
    pub(crate) fn solid_at(&self, p: DVec3) -> bool {
        if !p.is_finite() || p.abs().max_element() >= f64::from(i32::MAX)-4096. { return true; }
        let cell=p.floor().as_ivec3();
        if !(0..512).contains(&cell.y) { return cell.y < 0; }
        let Some(chunk)=self.chunks.get(&key(cell)) else { return true; };
        let local=p-cell.as_dvec3();
        self.motion_boxes(chunk.cells[index(cell)]).iter().any(|b|
            (0..3).all(|a| local[a]>=f64::from(b[a]) && local[a]<=f64::from(b[a+3])))
            || self.density_at(p)>0.
    }
    /// Original World.floor search (quarter-metre probes and six bisections),
    /// restricted to the caller's range. Never invent a floor in unloaded land.
    pub(crate) fn floor_surface(&self, p: Vec3, depth: i32) -> Option<Vec3> {
        if !p.is_finite() || p.abs().max_element() >= i32::MAX as f32-4096. || depth<=0
            || !self.chunks.contains_key(&key(p.floor().as_ivec3())) { return None; }
        let p=p.as_dvec3(); let mut y=p.y.min(512.);
        let end=(p.y-f64::from(depth.min(512))).max(0.);
        let anchor=p.floor().as_ivec3();
        let chunk=self.chunks.get(&key(anchor))?;
        let smooth=self.has_smooth_terrain();
        while y>end {
            // In cubic mode the point query uses only its anchor box.
            // Skip empty cells without changing the quarter-metre probe phase.
            let cell_y=y.floor();
            if !smooth && (0. ..512.).contains(&cell_y)
                && self.motion_boxes(chunk.cells[index(IVec3::new(anchor.x,cell_y as i32,anchor.z))]).is_empty() {
                while y>end && y.floor()==cell_y { y-=0.25; }
                continue;
            }
            if self.solid_at(DVec3::new(p.x,y,p.z)) {
                let (mut a,mut b)=(y,y+0.25);
                for _ in 0..6 {
                    let m=(a+b)/2.;
                    if self.solid_at(DVec3::new(p.x,m,p.z)) { a=m; } else { b=m; }
                }
                return Some(DVec3::new(p.x,b,p.z).as_vec3());
            }
            y-=0.25;
        }
        None
    }
    /// Mover.free tests three sphere centers in addition to discrete boxes.
    pub(crate) fn smooth_body_clear(&self, feet: DVec3, width: f64, height: f64) -> bool {
        !self.has_smooth_terrain() || [width.min(height*0.5),height*0.6,height-0.1].into_iter()
            .all(|h| self.density_at(feet+DVec3::Y*h)<=0.)
    }
    /// Original Space.terraced rule: only natural cubic terrain may receive
    /// the larger one-block step allowance. A missing chunk fails closed.
    pub(crate) fn terraced(&self, lo:DVec3,hi:DVec3)->bool {
        let Some(rules)=self.ray_rules.as_ref().filter(|r| r.cubic_mode()) else {return false;};
        if !Self::valid_body(lo,hi) { return false; }
        let a=lo.floor().as_ivec3();let b=hi.floor().as_ivec3();
        for z in a.z..=b.z { for x in a.x..=b.x {
            let Some(c)=self.chunks.get(&Key::new(x>>5,z>>5)) else {return false;};
            for y in a.y..=b.y {
                if !(0..512).contains(&y) {return false;}
                let v=c.cells[index(IVec3::new(x,y,z))];
                if !rules.natural_cube(v) && !self.motion_boxes(v).is_empty() {return false;}
            }
        } }
        true
    }
    fn valid_body(lo: DVec3, hi: DVec3) -> bool {
        lo.is_finite() && hi.is_finite() && lo.cmplt(hi).all()
            && lo.abs().max_element().max(hi.abs().max_element()) < f64::from(i32::MAX) - 4096.
            && (hi - lo).max_element() <= 8.
    }
    /// Enumerate potentially overlapping boxes without allocating or asking Java.
    /// Keep unloaded cells solid and account for shapes protruding from neighbors.
    fn visit_boxes(&self, lo: DVec3, hi: DVec3, mut visit: impl FnMut(IVec3, &[collision::Box6]) -> bool) -> bool {
        let (min, max) = self.collision.as_ref().map_or((DVec3::ZERO, DVec3::ONE), CollisionTable::extents);
        let (a, b) = collision::anchors(lo, hi, min, max);
        for z in a.z..=b.z {
            for x in a.x..=b.x {
                let chunk = self.chunks.get(&Key::new(x >> 5, z >> 5));
                for y in a.y..=b.y {
                    let p = IVec3::new(x, y, z);
                    let Some(chunk) = chunk.filter(|_| (0..512).contains(&y)) else {
                        if visit(p, collision::FULL) { return true; }
                        continue;
                    };
                    let v = chunk.cells[index(p)];
                    let boxes = self.motion_boxes(v);
                    if !boxes.is_empty() && visit(p, boxes) { return true; }
                }
            }
        }
        false
    }
    pub fn body_blocked(&self, lo: DVec3, hi: DVec3) -> bool {
        !Self::valid_body(lo, hi) || lo.y < 0. || hi.y > 512.
            || self.visit_boxes(lo, hi, |p, boxes| collision::intersects(p, boxes, lo, hi))
    }
    /// Swept axis motion: exact first box contact, including thin boards.
    /// No per-contact binary search or per-step geometry allocation. The caller
    /// retains its current body dimensions, input handling and simulation tick.
    pub fn sweep_body(&self, lo: DVec3, hi: DVec3, axis: usize, delta: f64) -> f64 {
        if !Self::valid_body(lo, hi) || axis >= 3 || !delta.is_finite() || delta.abs() > 2. || delta == 0. {
            return 0.;
        }
        let mut qlo = lo;
        let mut qhi = hi;
        qlo[axis] += delta.min(0.);
        qhi[axis] += delta.max(0.);
        let mut allowed = delta;
        self.visit_boxes(qlo, qhi, |p, boxes| {
            let p = p.as_dvec3();
            let local_lo = lo - p;
            let local_hi = hi - p;
            for b in boxes {
                allowed = crate::box_sweep::limit(
                    local_lo.to_array(), local_hi.to_array(),
                    [f64::from(b[0]), f64::from(b[1]), f64::from(b[2])],
                    [f64::from(b[3]), f64::from(b[4]), f64::from(b[5])],
                    axis, delta, allowed,
                );
                if allowed == 0. { return true; }
            }
            allowed == 0.
        });
        allowed
    }
    fn visible(&self, p: IVec3) -> bool {
        self.get(p) != 0
    }
    // Live worlds use canonical shape-aware picking. Legacy offline HPF1 fixtures
    // lack shape metadata and retain the historical test-only DDA fallback.
    #[cfg(test)]
    pub fn pick(&self, eye: Vec3, d: Vec3) -> Option<(IVec3, IVec3)> {
        self.pick_at(eye, d, 7.)
    }
    pub fn pick_at(&self, eye: Vec3, d: Vec3, reach: f64) -> Option<(IVec3, IVec3)> {
        // Invalid camera input must not create an unbounded traversal or
        // overflow integer cell coordinates. Normal gameplay directions are unit vectors.
        let length_squared = d.length_squared();
        if !eye.is_finite() || !d.is_finite() || length_squared <= 0. || length_squared > 2.
            || !reach.is_finite() || !(0. ..=64.).contains(&reach) || reach == 0. {
            return None;
        }
        if eye.abs().max_element() >= (i32::MAX as f32 - 4096.) {
            return None;
        }
        if self.ray_rules.is_some() {
            return self.shape_ray(eye.as_dvec3(), d.as_dvec3(), reach).map(|h| (h.cell, h.cell + h.normal));
        }
        let d = d.normalize();
        let mut p = eye.floor().as_ivec3();
        let step = d.signum().as_ivec3();
        let delta = d.recip().abs();
        let mut t = ((p.as_vec3() + d.signum().max(Vec3::ZERO) - eye) / d).abs();
        for i in 0..3 {
            if d[i] == 0. {
                t[i] = f32::INFINITY
            }
        }
        loop {
            let axis = if t.x <= t.y && t.x <= t.z {
                0
            } else if t.y < t.z {
                1
            } else {
                2
            };
            if f64::from(t[axis]) > reach {
                return None;
            }
            let prev = p;
            p[axis] += step[axis];
            t[axis] += delta[axis];
            if self.visible(p) {
                return Some((p, prev));
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runs_preserve_order_and_trailing_bytes() {
        let mut input: &[u8] = &[2, 7, 0x81, 1, 9, 0xaa];
        let decoded = runs(&mut input, 131, |r| Ok(bytes::<1>(r)?[0])).unwrap();
        assert_eq!(&decoded[..2], &[7, 7]);
        assert!(decoded[2..].iter().all(|&x| x == 9));
        assert_eq!(input, &[0xaa]);
        assert!(runs(&mut &[3, 7][..], 2, |r| Ok(bytes::<1>(r)?[0])).is_err());
    }
    #[test]
    fn malformed_runs() {
        for data in [&[0, 1][..], &[3, 2], &[128, 128, 128, 1], &[1]] {
            assert!(runs(&mut &data[..], 2, |r| Ok(bytes::<1>(r)?[0])).is_err());
        }
    }
    #[test]
    fn invalid_ray_is_rejected() {
        let w = World { chunks: HashMap::new(), solid_ids: [0; 256], collision: None, ray_rules: None, start: Vec3::ZERO };
        for d in [Vec3::ZERO, Vec3::splat(f32::NAN), Vec3::splat(f32::INFINITY), Vec3::splat(1e30)] {
            assert!(w.pick(Vec3::ZERO, d).is_none());
        }
        assert!(w.pick(Vec3::splat(f32::NAN), Vec3::Y).is_none());
        assert!(w.pick(Vec3::splat(i32::MAX as f32), Vec3::Y).is_none());
        assert!(w.pick(Vec3::ZERO, Vec3::Y).is_none());
    }
    #[test]
    fn mode_specific_reach_in_fixture_world() {
        let mut w=World { chunks: HashMap::new(), solid_ids:[0;256], collision:None, ray_rules:None, start:Vec3::ZERO };
        w.chunks.insert(Key::ZERO,Chunk{cells:vec![0;COUNT],density:vec![-128;COUNT],bio:[0;1024],farm:false});
        let p=IVec3::new(7,10,2);
        assert!(w.edit(p,80));
        let eye=Vec3::new(0.5,10.5,2.5);
        assert!(w.pick_at(eye,Vec3::X,5.2).is_none());
        assert_eq!(w.pick_at(eye,Vec3::X,8.),Some((p,p-IVec3::X)));
        assert!(w.pick_at(eye,Vec3::X,f64::NAN).is_none());
    }
    #[test]
    fn boundaries() {
        assert_eq!(key(IVec3::new(-1, 511, -33)), Key::new(-1, -2));
        assert_eq!(index(IVec3::new(-1, 511, -33)), COUNT - 1);
        assert_eq!(index(IVec3::new(32, 0, 0)), 0);
    }
    #[test]
    #[ignore = "requires hp.Export"]
    fn forest() {
        let mut w = World::decode(&std::fs::read("target/forest.hp1").unwrap()).unwrap();
        println!("eye {:?}", w.start);
        let (hit, above) = w.pick(w.start, Vec3::NEG_Y).unwrap();
        assert_eq!(above, hit + IVec3::Y);
        assert!(w.edit(above, 80));
        assert_eq!(w.pick(w.start, Vec3::NEG_Y).unwrap().0, above);
        assert!(w.edit(above, 0));
        assert_eq!(w.pick(w.start, Vec3::NEG_Y).unwrap().0, hit);
        assert_eq!(w.get(above), 0);
    }
}
