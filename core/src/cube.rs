//! Original Mesher.fullCube. Packed values match MeshWriter.V with scale 1024.
//! From ItzAngel90's native port of the game.
use super::{
    ground::{oct, pack},
    mesh_stage::{H, RS},
    writer::Writer,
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
pub struct CubeRegion<'a> {
    pub r: &'a [u16],
    pub kind: &'a [u8],
    pub full: &'a [u8],
    pub op: &'a [u8],
    pub light: [&'a [u8]; 3],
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
pub struct Cube {
    pub id: usize,
    /// 0 keeps the texture as it is; any other number turns and shades it a little, so natural blocks differ
    pub seed: u32,
    pub col: u32,
    pub em: f64,
    /// texture layers: top, side, bottom
    pub layers: [u32; 3],
    /// blocks of ground hide what is behind them
    pub cubic: bool,
    /// leave out what lies in the dark
    pub shallow: bool,
}
/// One whole block. Tops of turf go to grass, because it grows there.
pub fn cube(region: &CubeRegion, i: usize, c: &Cube, rules: &[u8], out: &mut Writer, grass: &mut Vec<u32>) {
    let &Cube { id, seed, col, em, layers, cubic, shallow } = c;
    let base = out.next();
    let x = (i / H % RS) as i32 - 16;
    let y = (i % H) as i32;
    let z = (i / H / RS) as i32 - 16;
    let glass = id == 99;
    let list = usize::from(glass);
    let mut count = 0;
    for f in 0..6 {
        let fi = i.wrapping_add_signed(STEP[f]);
        let nb = region.r[fi] as usize;
        if (region.full[nb] != 0 && (cubic || region.kind[nb] != 1))
            || (glass && nb == 99)
            || (shallow && region.unlit(fi, f))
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
            out.v.extend_from_slice(&[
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
            out.vf.extend_from_slice(&[xx, yy, zz, a, b, c].map(|v| v as f32));
        }
        let first = base + 4 * count;
        if f == 2
            && id == 1
            && region.r[i] != 0x7f01
            && nb & 255 != 149
            && seed != 0
            && region.kind[nb] != 2
        {
            grass.extend_from_slice(&[first, first + 1, first + 2, first + 3]);
        }
        let rotate = u32::from(ao[0] + ao[2] < ao[1] + ao[3]);
        out.lists[list].extend([0, 1, 2, 0, 2, 3].map(|j| first + ((j + rotate) & 3)));
        count += 1;
    }
}
