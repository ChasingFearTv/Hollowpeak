//! Original Mesher.fullCube. Packed values match MeshWriter.V with scale 1024.
//! From ItzAngel90's native port of the game.
use super::{
    ground::{oct, pack},
    mesh_stage::{H, REGION, RS},
};
const X: isize = H as isize;
const Z: isize = X * RS as isize;
const STEP: [isize; 6] = [X, -X, 1, -1, Z, -Z];
const NORMAL: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];
// For each face, offsets at u-, u+, v-, v+ in MeshWriter.corner order.
const BEVEL: [[isize; 4]; 6] = [
    [Z, -Z, -1, 1],
    [-Z, Z, -1, 1],
    [-X, X, Z, -Z],
    [-X, X, -Z, Z],
    [-X, X, -1, 1],
    [X, -X, -1, 1],
];
fn corner(f: usize, q: usize) -> [i32; 3] {
    let u = i32::from(q == 1 || q == 2);
    let v = i32::from(q > 1);
    match f {
        0 => [1, v, 1 - u],
        1 => [0, v, u],
        2 => [u, 1, 1 - v],
        3 => [u, 0, v],
        4 => [u, v, 1],
        _ => [1 - u, v, 0],
    }
}
fn texture(mut edge: u32, seed: u32, f: usize, rule: u8) -> (u32, usize, bool) {
    if seed == 0 {
        return (edge, 0, false);
    }
    let bits = seed >> (4 * f);
    let turn = if rule == 2 { bits as usize & 3 } else { 0 };
    let flip = rule == 1 && bits & 1 != 0;
    for _ in 0..turn {
        edge = (edge & 1) << 2 | (edge & 4) >> 1 | (edge & 2) << 2 | (edge & 8) >> 3
    }
    if flip {
        edge = edge & 12 | (edge & 1) << 1 | (edge & 2) >> 1
    }
    (edge | ((seed >> 24 | 1) << 8), turn, flip)
}
struct CubeRegion<'a> {
    r: &'a [u16],
    kind: &'a [u8],
    full: &'a [u8],
    op: &'a [u8],
    light: [&'a [u8]; 3],
}
impl CubeRegion<'_> {
    fn unlit(&self, i: usize, f: usize) -> bool {
        let a = if f < 2 { 1 } else { X };
        let b = if f < 4 { Z } else { 1 };
        [0, a, -a, b, -b, a + b, a - b, b - a, -a - b]
            .into_iter()
            .all(|d| self.light[0][i.wrapping_add_signed(d)] == 0)
    }
    fn shade(&self, i: usize, f: usize, [x, y, z]: [i32; 3]) -> (u32, f64) {
        let sy = if y == 1 { 1 } else { -1 };
        let u = if f < 2 {
            sy
        } else if x == 1 {
            X
        } else {
            -X
        };
        let v = if f >= 4 {
            sy
        } else if z == 1 {
            Z
        } else {
            -Z
        };
        let mut s = [0.; 3];
        let mut n = 0;
        let mut blocked = 0;
        for (k, off) in [0, u, v, u + v].into_iter().enumerate() {
            let at = i.wrapping_add_signed(off);
            if (k == 3 && blocked == 2) || self.op[self.r[at] as usize] != 0 {
                blocked += i32::from(k != 0);
                continue;
            }
            for (a, l) in s.iter_mut().zip(self.light) {
                *a += l[at] as f64
            }
            n += 1;
        }
        let ao = 1. - 0.17 * blocked as f64;
        let scale = 1. / (n.max(1) * 15) as f64;
        (pack([s[0] * scale, s[1] * scale, s[2] * scale, ao]), ao)
    }
}
// Callers reserve space for all six faces. Counts are returned in the low and high bytes.
#[inline(always)]
unsafe fn mesh_cube(
    i: i32,
    id: i32,
    seed: u32,
    col: u32,
    em: f64,
    flags: i32,
    base: i32,
    layers: *const i32,
    rules: *const u8,
    r: *const u16,
    kind: *const u8,
    full: *const u8,
    op: *const u8,
    sky: *const u8,
    warm: *const u8,
    cool: *const u8,
    vertices: *mut u32,
    coords: *mut f32,
    indices: *mut i32,
    grass: *mut i32,
) -> i32 {
    use std::slice::{from_raw_parts as read, from_raw_parts_mut as write};
    let (region, layers, rules, verts, vf, tris, g) = unsafe {
        (
            CubeRegion {
                r: read(r, REGION),
                kind: read(kind, 65536),
                full: read(full, 65536),
                op: read(op, 65536),
                light: [read(sky, REGION), read(warm, REGION), read(cool, REGION)],
            },
            read(layers, 3),
            read(rules, 256),
            write(vertices, 24 * 7),
            write(coords, 24 * 6),
            write(indices, 36),
            write(grass, 4),
        )
    };
    let i = i as usize;
    let x = (i / H % RS) as i32 - 16;
    let y = (i % H) as i32;
    let z = (i / H / RS) as i32 - 16;
    let glass = id == 99;
    let mut count = 0;
    let mut patch = 0;
    for f in 0..6 {
        let fi = i.wrapping_add_signed(STEP[f]);
        let nb = region.r[fi] as usize;
        if (region.full[nb] != 0 && (flags & 1 != 0 || region.kind[nb] != 1))
            || (glass && nb == 99)
            || (flags & 2 != 0 && region.unlit(fi, f))
        {
            continue;
        }
        let layer = layers[match f {
            2 => 0,
            3 => 2,
            _ => 1,
        }] as usize;
        let mut edge = 0;
        for (e, d) in BEVEL[f].into_iter().enumerate() {
            if region.full[region.r[i.wrapping_add_signed(d)] as usize] == 0 {
                edge |= 1 << e
            }
        }
        let (edge, turn, flip) = texture(edge, seed, f, rules[layer]);
        let [a, b, c] = NORMAL[f];
        let normal = oct(a as f64, b as f64, c as f64);
        let mut ao = [0.; 4];
        for (q, occlusion) in ao.iter_mut().enumerate() {
            let p = corner(f, q);
            let (light, o) = region.shade(fi, f, p);
            *occlusion = o;
            let (xx, yy, zz) = (x + p[0], y + p[1], z + p[2]);
            let t = (q + turn) & 3;
            let uv = u32::from((t == 1 || t == 2) != flip) << 14 | u32::from(t < 2) << 30;
            let j = count * 4 + q;
            verts[j * 7..j * 7 + 7].copy_from_slice(&[
                ((xx + 4) * 1024 | (yy * 120) << 16) as u32,
                ((zz + 4) * 1024) as u32
                    | if glass { 6 << 16 } else { 1 << 16 }
                    | (layer as u32) << 24,
                col & 0xffffff | ((em * 255. + 0.5) as u8 as u32) << 24,
                if glass { 0 } else { edge },
                light,
                normal,
                uv,
            ]);
            vf[j * 6..j * 6 + 6].copy_from_slice(&[xx, yy, zz, a, b, c].map(|v| v as f32));
        }
        let first = base + 4 * count as i32;
        if f == 2
            && id == 1
            && region.r[i] != 0x7f01
            && nb & 255 != 149
            && seed != 0
            && region.kind[nb] != 2
        {
            g.copy_from_slice(&[first, first + 1, first + 2, first + 3]);
            patch = 4;
        }
        let rotate = i32::from(ao[0] + ao[2] < ao[1] + ao[3]);
        tris[count * 6..count * 6 + 6]
            .copy_from_slice(&[0, 1, 2, 0, 2, 3].map(|j| first + ((j + rotate) & 3)));
        count += 1;
    }
    count as i32 | patch << 8
}

/// Many blocks in one call, since a call for each costs more than the work. Ten numbers per block: place, id, seed, colour,
/// glow as the two halves of a double (low first), the three texture layers, and one unused. Writes from vertex base and index
/// from on. made: faces, then corners that grow grass.
#[unsafe(no_mangle)]
unsafe extern "C" fn hp_cubes(
    n: i32,
    list: *const i32,
    flags: i32,
    base: i32,
    rules: *const u8,
    r: *const u16,
    kind: *const u8,
    full: *const u8,
    op: *const u8,
    sky: *const u8,
    warm: *const u8,
    cool: *const u8,
    vertices: *mut u32,
    coords: *mut f32,
    indices: *mut i32,
    grass: *mut i32,
    made: *mut i32,
) {
    let (mut faces, mut patch) = (0usize, 0usize);
    for q in unsafe { std::slice::from_raw_parts(list, n as usize * 10) }.chunks_exact(10) {
        let em = f64::from_bits(q[4] as u32 as u64 | (q[5] as u32 as u64) << 32);
        let k = unsafe {
            mesh_cube(
                q[0], q[1], q[2] as u32, q[3] as u32, em, flags, base + 4 * faces as i32, q[6..].as_ptr(), rules, r, kind, full, op, sky, warm, cool,
                vertices.add(faces * 28), coords.add(faces * 24), indices.add(faces * 6), grass.add(patch),
            )
        };
        faces += (k & 255) as usize;
        patch += (k >> 8) as usize;
    }
    unsafe { std::slice::from_raw_parts_mut(made, 2) }.copy_from_slice(&[faces as i32, patch as i32]);
}
