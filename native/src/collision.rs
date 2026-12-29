//! Canonical block-local collision boxes exported once by the reference worker.
//! All hot queries run in Rust. Terrain density collision remains a separate task.
use glam::{DVec3, IVec3};
use std::io::{self, ErrorKind::InvalidData, Read};

pub type Box6 = [f32; 6];
pub const FULL: &[Box6] = &[[0., 0., 0., 1., 1., 1.]];
const VOXELS: usize = 65536;

pub struct CollisionTable {
    groups: Vec<Vec<Box6>>,
    ids: Vec<u16>,
    min: DVec3,
    max: DVec3,
}
fn u16_be(r: &mut impl Read) -> io::Result<u16> {
    let mut b = [0; 2];
    r.read_exact(&mut b)?;
    Ok(u16::from_be_bytes(b))
}
fn u32_be(r: &mut impl Read) -> io::Result<u32> {
    let mut b = [0; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_be_bytes(b))
}
impl CollisionTable {
    pub fn read(r: &mut impl Read) -> io::Result<Self> {
        let n = u32_be(r)? as usize;
        if !(1..=4096).contains(&n) {
            return Err(InvalidData.into());
        }
        let mut groups = Vec::with_capacity(n);
        // Include the conservative unloaded-cell box in the broadphase.
        let mut min = DVec3::ZERO;
        let mut max = DVec3::ONE;
        for _ in 0..n {
            let count = u16_be(r)? as usize;
            if count > 256 {
                return Err(InvalidData.into());
            }
            let mut boxes = Vec::with_capacity(count);
            for _ in 0..count {
                let mut b = [0.; 6];
                for v in &mut b {
                    *v = f32::from_bits(u32_be(r)?);
                }
                for a in 0..3 {
                    if !b[a].is_finite() || !b[a + 3].is_finite() || b[a] < -4. || b[a + 3] > 5. || b[a] > b[a + 3] {
                        return Err(InvalidData.into());
                    }
                    min[a] = min[a].min(f64::from(b[a]));
                    max[a] = max[a].max(f64::from(b[a + 3]));
                }
                boxes.push(b);
            }
            groups.push(boxes);
        }
        let mut ids = vec![0u16; VOXELS];
        for id in &mut ids {
            *id = u16_be(r)?;
            if usize::from(*id) >= groups.len() {
                return Err(InvalidData.into());
            }
        }
        Ok(Self { groups, ids, min, max })
    }
    pub fn boxes(&self, voxel: u16) -> &[Box6] {
        &self.groups[usize::from(self.ids[usize::from(voxel)])]
    }
    pub fn extents(&self) -> (DVec3, DVec3) {
        (self.min, self.max)
    }
}

/// Strict AABB overlap, as in original engine.phys.Mover.hits. Compute in f64
/// so a local fractional box remains meaningful at distant world coordinates.
pub fn intersects(cell: IVec3, boxes: &[Box6], lo: DVec3, hi: DVec3) -> bool {
    let p = cell.as_dvec3();
    let lo = lo - p;
    let hi = hi - p;
    boxes.iter().any(|b| (0..3).all(|a| hi[a] > f64::from(b[a]) && lo[a] < f64::from(b[a + 3])))
}

/// Integer anchor bounds for shapes that can protrude from their own cells.
/// A fence, chair or wide prop can overlap the body from a neighboring cell.
pub fn anchors(lo: DVec3, hi: DVec3, min: DVec3, max: DVec3) -> (IVec3, IVec3) {
    ((lo - max).floor().as_ivec3() + IVec3::ONE,
     (hi - min).ceil().as_ivec3() - IVec3::ONE)
}

#[cfg(test)]
pub fn fixture(groups: &[&[Box6]], select: impl Fn(u16) -> u16) -> Vec<u8> {
    let mut data = (groups.len() as u32).to_be_bytes().to_vec();
    for boxes in groups {
        data.extend((boxes.len() as u16).to_be_bytes());
        for b in *boxes {
            for f in b { data.extend(f.to_be_bytes()); }
        }
    }
    for v in 0..=u16::MAX { data.extend(select(v).to_be_bytes()); }
    data
}

#[test]
fn tables_reject_bad_packet_and_preserve_shape_extents() {
    let slab = [[0., 0., 0., 1., 0.5, 1.]];
    let fence = [[0.36, 0., 0.36, 0.64, 1.3, 0.64]];
    let wide = [[-0.75, 0., 0., 1.75, 1., 1.]];
    let bytes = fixture(&[&[], FULL, &slab, &fence, &wide], |v| match v { 80 => 1, 336 => 2, 3664 => 3, 130 => 4, _ => 0 });
    let t = CollisionTable::read(&mut &bytes[..]).unwrap();
    assert_eq!(t.boxes(336), slab.as_slice());
    assert_eq!(t.extents().0.x, -0.75);
    assert!(t.extents().1.y > 1.29);
    assert_eq!(t.extents().1.x, 1.75);
    assert!(CollisionTable::read(&mut &bytes[..bytes.len()-1]).is_err());
    let mut bad = bytes;
    let end = bad.len();
    bad[end-1] = 99;
    assert!(CollisionTable::read(&mut &bad[..]).is_err());
    let bad = fixture(&[&[[0., f32::NAN, 0., 1., 1., 1.]]], |_| 0);
    assert!(CollisionTable::read(&mut &bad[..]).is_err());
}

#[test]
fn overlap_and_anchor_range_include_protruding_shapes() {
    let cell = IVec3::new(-4, 10, 7);
    let fence = [[0.36, 0., 0.36, 0.64, 1.3, 0.64]];
    let lo = DVec3::new(-3.6, 11.1, 7.4);
    let hi = DVec3::new(-3.4, 11.7, 7.6);
    assert!(intersects(cell, &fence, lo, hi));
    let (a, b) = anchors(lo, hi, DVec3::ZERO, DVec3::new(1., 1.3, 1.));
    assert!(cell.cmpge(a).all() && cell.cmple(b).all());
    assert!(!intersects(cell, FULL, lo, hi));
    let lo = cell.as_dvec3() + DVec3::new(0., 1., 0.);
    assert!(!intersects(cell, FULL, lo, lo + DVec3::ONE));
}

#[test]
fn original_java_shape_wire_fixture() {
    let hex = include_str!("../tools/collision_fixture.hex").trim().as_bytes();
    let (pairs, remainder) = hex.as_chunks::<2>();
    assert!(remainder.is_empty());
    let bytes: Vec<u8> = pairs.iter().map(|pair| {
        u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()
    }).collect();
    let mut r = &bytes[..];
    let t = CollisionTable::read(&mut r).unwrap();
    assert!(r.is_empty());
    let mut hash = 0xcbf29ce484222325u64;
    let mut add = |v: u32| { for b in v.to_le_bytes() { hash = (hash ^ u64::from(b)).wrapping_mul(0x100000001b3); } };
    for v in 0..=u16::MAX {
        let boxes = t.boxes(v);
        add(boxes.len() as u32);
        for b in boxes { for f in b { add(f.to_bits()); } }
    }
    let expected = include_str!("../tools/collision_fixture.txt").split_whitespace().next().unwrap();
    assert_eq!(format!("{hash:016x}"), expected);
}
