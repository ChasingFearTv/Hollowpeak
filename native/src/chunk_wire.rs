//! HPL9 transport codec. No scheduler, process or GPU ownership.
//! HPL9 is HPL8 with a request number before every request and reply, so that
//! replies may arrive in any order. The chunk and mesh payload is unchanged.
use crate::{collision::CollisionTable, ray::RayRules, world::{Chunk, Key}};
use glam::Vec3;
use std::{collections::HashMap, io::{self, Read, ErrorKind::InvalidData}, time::Instant};

pub struct Mesh {
    // The wire sends daylight/cutout, water, then underground-only geometry.
    // Preserve the daylight range through the combined upload.
    pub shadow_indices: u32,
    pub water: u32,
    pub furniture: Vec<u32>,
    pub heights: (f32, f32),
    pub v: Vec<u32>,
    pub i: Vec<u32>,
    pub grass: Vec<u32>,
    pub leaves: Vec<u32>,
}
pub(crate) struct Packet {
    pub(crate) chunk: Chunk,
    pub(crate) mesh: Mesh,
    pub(crate) received: Option<Instant>,
    /// Number of the request this answers.
    pub(crate) id: u32,
}
fn number(r: &mut impl Read) -> io::Result<u32> {
    let mut b = [0; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_be_bytes(b))
}
pub(crate) fn words(r: &mut impl Read, stride: usize) -> io::Result<Vec<u32>> {
    let n = number(r)? as usize;
    if n > 16 * 1024 * 1024 || !n.is_multiple_of(stride) {
        return Err(InvalidData.into());
    }
    let mut data = Vec::new();
    data.try_reserve_exact(n).map_err(io::Error::other)?;
    data.resize(n, 0u32);
    r.read_exact(bytemuck::cast_slice_mut(&mut data))?;
    // Word payloads are little-endian, irrespective of host endian.
    #[cfg(target_endian = "big")]
    for word in &mut data {
        *word = u32::from_le(*word);
    }
    Ok(data)
}
pub(crate) fn validate_mesh(v: &[u32], i: &[u32]) -> io::Result<()> {
    if !v.len().is_multiple_of(7) || !i.len().is_multiple_of(3) || i.iter().any(|&j| j as usize >= v.len() / 7) {
        return Err(InvalidData.into());
    }
    Ok(())
}
pub(crate) fn merge_deep(v: &mut Vec<u32>, i: &mut Vec<u32>, dv: Vec<u32>, di: Vec<u32>) -> io::Result<()> {
    // Validate each mesh in its own index space before merging. Checking only
    // the combined mesh could allow invalid shallow indices into deep vertices.
    validate_mesh(v, i)?;
    validate_mesh(&dv, &di)?;
    let base = u32::try_from(v.len() / 7).map_err(|_| io::ErrorKind::InvalidData)?;
    let count = v.len().checked_add(dv.len()).ok_or(InvalidData)? / 7;
    if u32::try_from(count).is_err() { return Err(InvalidData.into()); }
    v.try_reserve_exact(dv.len()).map_err(io::Error::other)?;
    i.try_reserve_exact(di.len()).map_err(io::Error::other)?;
    v.extend(dv);
    i.extend(di.into_iter().map(|j| j + base));
    Ok(())
}
pub(crate) fn merge_deep_before_water(v: &mut Vec<u32>, i: &mut Vec<u32>, dv: Vec<u32>, di: Vec<u32>, water: usize) -> io::Result<()> {
    if water > i.len() || !water.is_multiple_of(3) { return Err(InvalidData.into()); }
    let dry = i.len() - water;
    merge_deep(v, i, dv, di)?;
    // The wire puts shallow water last. Deep opaque triangles must precede it.
    // Rotate only when both spans exist; the common no-deep path does no copy.
    i[dry..].rotate_left(water);
    Ok(())
}
/// One complete numbered reply.
pub(crate) fn receive_reply(r: &mut impl Read, data: &mut Vec<u8>) -> io::Result<Packet> {
    let id = number(r)?;
    let mut packet = receive(r, data)?;
    packet.id = id;
    Ok(packet)
}
pub(crate) fn receive(r: &mut impl Read, data: &mut Vec<u8>) -> io::Result<Packet> {
    let n = number(r)? as usize;
    if n > 4 * 1024 * 1024 {
        return Err(InvalidData.into());
    }
    // Reuse the compressed chunk staging buffer across requests. The decoded
    // chunk owns its arrays, so no packet borrows the scratch storage.
    data.try_reserve(n.saturating_sub(data.len())).map_err(io::Error::other)?;
    data.resize(n, 0);
    r.read_exact(data)?;
    let mut src = &data[..];
    let mut chunk = Chunk::decode(&mut src)?;
    r.read_exact(&mut chunk.bio)?;
    let mut farm = [0];
    r.read_exact(&mut farm)?;
    chunk.farm = farm[0] != 0;
    if farm[0] > 1 || !src.is_empty() {
        return Err(InvalidData.into());
    }
    let mut v = words(r, 7)?;
    let mut i = words(r, 3)?;
    validate_mesh(&v, &i)?;
    let water = number(r)?;
    if water as usize > i.len() || !water.is_multiple_of(3) {
        return Err(InvalidData.into());
    }
    let shadow_indices = i.len() as u32 - water;
    let grass = words(r, 4)?;
    let leaves = words(r, 5)?;
    let mut deep = [0];
    r.read_exact(&mut deep)?;
    match deep[0] {
        0 => (),
        1 => merge_deep_before_water(&mut v, &mut i, words(r, 7)?, words(r, 3)?, water as usize)?,
        _ => return Err(InvalidData.into()),
    }
    let furniture = words(r, 6)?;
    let mut lo = u32::MAX;
    let mut hi = 0;
    for pos in v
        .iter()
        .step_by(7)
        .chain(grass.iter().step_by(4))
        .chain(leaves.iter().step_by(5))
    {
        let y = pos >> 16;
        lo = lo.min(y);
        hi = hi.max(y);
    }
    Ok(Packet {
        chunk,
        received: None,
        id: 0,
        mesh: Mesh {
            shadow_indices,
            water,
            furniture,
            heights: (lo.min(hi) as f32 / 120., hi as f32 / 120.),
            v,
            i,
            grass,
            leaves,
        },
    })
}
pub(crate) struct WorkerHello {
    pub(crate) start: Vec3,
    pub(crate) solid_ids: [u8; 256],
    pub(crate) collision: CollisionTable,
    pub(crate) ray_rules: RayRules,
}
pub(crate) fn handshake(r: &mut impl Read, seed: i32) -> io::Result<WorkerHello> {
    let mut magic = [0; 4];
    r.read_exact(&mut magic)?;
    if magic != *b"HPL9" { return Err(InvalidData.into()); }
    let x = f32::from_bits(number(r)?);
    let z = f32::from_bits(number(r)?);
    let mut solid_ids = [0; 256];
    r.read_exact(&mut solid_ids)?;
    if !x.is_finite() || !z.is_finite() || solid_ids.iter().any(|&v| v > 1) { return Err(InvalidData.into()); }
    let collision = CollisionTable::read(r)?;
    let rules = RayRules::read(r, seed)?;
    Ok(WorkerHello { start: Vec3::new(x, 0., z), solid_ids, collision, ray_rules: rules })
}

/// Encode one complete edit snapshot. The caller retains journal ownership.
/// Check every extent before writing; no partial request is sent on error.
pub(crate) fn encode_request(k: Key, edits: &HashMap<Key, HashMap<usize, u16>>, msg: &mut Vec<u8>) -> io::Result<()> {
    let mut size = 44usize;
    let mut slots = [None; 9];
    for (slot, entry) in slots.iter_mut().enumerate() {
        let x = k.x.checked_add(slot as i32 % 3 - 1).ok_or(InvalidData)?;
        let z = k.y.checked_add(slot as i32 / 3 - 1).ok_or(InvalidData)?;
        *entry = edits.get(&Key::new(x, z));
        if let Some(cells) = entry {
            if cells.len() > 32 * 32 * 512 || cells.keys().any(|&i| i >= 32 * 32 * 512) { return Err(InvalidData.into()); }
            size = size.checked_add(cells.len() * 6).ok_or(InvalidData)?;
        }
    }
    msg.clear();
    msg.try_reserve_exact(size).map_err(io::Error::other)?;
    msg.extend(k.x.to_be_bytes());
    msg.extend(k.y.to_be_bytes());
    for entry in slots {
        msg.extend((entry.map_or(0, HashMap::len) as u32).to_be_bytes());
        if let Some(cells) = entry {
            for (&i, &word) in cells {
                msg.extend((i as u32).to_be_bytes());
                msg.extend(word.to_be_bytes());
            }
        }
    }
    debug_assert_eq!(msg.len(), size);
    Ok(())
}

#[test]
fn request_snapshot_wire_and_bounds() {
    let k = Key::new(-2, 3);
    let mut edits = HashMap::new();
    edits.insert(k, HashMap::from([(511usize, 0x8050u16)]));
    edits.insert(k + Key::new(1, 1), HashMap::from([(524287usize, 0u16)]));
    let mut msg = Vec::new();
    encode_request(k, &edits, &mut msg).unwrap();
    assert_eq!(msg.len(), 56);
    let mut r = &msg[..];
    assert_eq!(number(&mut r).unwrap() as i32, -2);
    assert_eq!(number(&mut r).unwrap(), 3);
    for slot in 0..9 {
        let count = number(&mut r).unwrap();
        if slot == 4 || slot == 8 {
            assert_eq!(count, 1);
            assert_eq!(number(&mut r).unwrap(), if slot == 4 {511} else {524287});
            let mut b = [0; 2]; r.read_exact(&mut b).unwrap();
            assert_eq!(u16::from_be_bytes(b), if slot == 4 {0x8050} else {0});
        } else { assert_eq!(count, 0); }
    }
    assert!(r.is_empty());
    let before = msg.clone();
    edits.get_mut(&k).unwrap().insert(524288, 1);
    assert!(encode_request(k, &edits, &mut msg).is_err());
    assert_eq!(msg, before);
    assert!(encode_request(Key::new(i32::MAX, 0), &HashMap::new(), &mut msg).is_err());
}
