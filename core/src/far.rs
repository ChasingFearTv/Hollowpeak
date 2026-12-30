//! Distant land: Mesher.lod. A coarse tile of n by n cells. Step 4: single trees, step 16: cards for the crowns of a wood, step 64: only colours.
use crate::blocks::*;
use crate::cover::{self, BADLANDS, ELDER, GLADE};
use crate::grove::Tree;
use crate::ecology::Kind;
use crate::exact::{cos, sin};
use crate::land::{SEA, clamp};
use crate::mesher::{X_BLOSSOM, X_LEAF, X_NEEDLE, leaf_color, snowy};
use crate::rules::Rules;
use crate::world::{Col, World};
use crate::writer::{F_GROUND, F_WATER, SOLID, WATER as WATER_LIST, Writer, rgb, u8_};

/// Leaves, reach and height of a crown that is seen from afar.
fn crown(k: Kind) -> Option<(u16, f64, f64)> {
    Some(match k {
        Kind::Oak => (L_OAK, 2.6, 6.5),
        Kind::Autumn => (L_AUTUMN, 2.6, 6.5),
        Kind::Joak => (L_JUNGLE, 2.8, 8.),
        Kind::Birch => (L_BIRCH, 1.9, 8.),
        Kind::Cherry => (L_CHERRY, 3., 6.),
        Kind::Acacia => (L_ACACIA, 3., 7.),
        Kind::Jungle => (L_JUNGLE, 4., 16.),
        Kind::Pine => (L_PINE, 2.2, 8.),
        Kind::Palm => (L_JUNGLE, 2., 9.),
        Kind::Willow => (L_WILLOW, 3.4, 7.),
        Kind::Giant => (L_ELDER, 5.4, 25.),
        _ => return None,
    })
}

struct Tile<'a> {
    w: &'a mut Writer,
    /// the land at the corners, with one more row on every side
    land: Vec<Col>,
    side: usize,
    step: f64,
}

impl Tile<'_> {
    fn at(&self, i: usize, j: usize) -> &Col {
        &self.land[i + 1 + (j + 1) * self.side]
    }
    /// Is the water here wide enough to be seen?
    fn stream(&self, o: &Col) -> bool {
        o.ww > if self.step > 4. { 2.4 } else { 0. }
    }
    fn sea(&self, i: usize, j: usize) -> bool {
        (0..4).any(|q| self.at(i + (q & 1), j + (q >> 1)).h < SEA + 0.4)
    }
    fn water(&mut self, i: usize, y: f64, j: usize, o: Option<Col>) -> u32 {
        let (foam, tu, tv) = o.map_or((0., 0., 0.), |o| (o.foam * 0.7, 1. + o.fx * 0.2, 1. + o.fz * 0.2));
        self.w.vertex(i as f64 * self.step, y, j as f64 * self.step, 0., 1., 0., F_WATER, 0xffffff, foam, 0, 0, [1., 0., 0.], 1., tu, tv)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn tile(world: &World, t: &Rules, w: &mut Writer, x0: i32, z0: i32, step: i32, n: usize, trees: &[Tree]) {
    let (size, wide) = (n as i32 * step, step as f64);
    let side = n + 3;
    let ecology = world.style.ecology;
    let mut land = vec![Col::DRY; side * side];
    world.walk(|m| {
        for (k, o) in land.iter_mut().enumerate() {
            let (x, z) = ((x0 + ((k % side) as i32 - 1) * step) as f64, (z0 + ((k / side) as i32 - 1) * step) as f64);
            if step <= 16 { world.column(m, x, z, o) } else { world.land(m, x, z, o) }
        }
    });
    w.begin();
    w.scale = if size <= 260 {
        240.
    } else if size <= 1030 {
        60.
    } else {
        15.
    };
    let mut a = Tile { w, land, side, step: wide };
    for k in 0..side * side {
        let o = a.land[k];
        if o.edge < wide * 0.55 && a.stream(&o) {
            a.land[k].h = o.h.min(o.near - 0.5);
        }
    }
    let sink = if step > 16 {
        5.
    } else if step > 4 {
        1.2
    } else {
        0.3
    };
    for j in 0..=n {
        for i in 0..=n {
            let k = i + 1 + (j + 1) * side;
            let o = a.land[k];
            let (sx, sz) = ((a.land[k + 1].h - a.land[k - 1].h) / (2 * step) as f64, (a.land[k + side].h - a.land[k - side].h) / (2 * step) as f64);
            let l = (1. + sx * sx + sz * sz).sqrt();
            let ny = 1. / l;
            let (x, z) = ((x0 + i as i32 * step) as f64, (z0 + j as i32 * step) as f64);
            let steep = if step > 16 {
                0.86
            } else if step > 4 {
                0.92
            } else {
                1.
            };
            let top = world.cover(&o, ny * steep, o.h, x, z);
            let [mut r, mut g, mut b] = t.mat[top as usize];
            if top == GRASS {
                (r, g, b) = (o.r, o.g, o.b);
                if step > 4 {
                    let f = clamp(o.tree * if step > 16 { 1.1 } else { 0.5 }, 0., 0.8) * (1. - o.mm);
                    let c = t.leaf[cover::leaf(&o) as usize];
                    r += ((c >> 16 & 255) as f64 * 0.8 - r) * f;
                    g += ((c >> 8 & 255) as f64 * 0.8 - g) * f;
                    b += ((c & 255) as f64 * 0.8 - b) * f;
                }
            }
            let s = &t.ground[top as usize * 8 + 3..][..3];
            let mat = u8_(s[0] as f64) | u8_(s[1] as f64) << 8 | u8_(s[2] as f64) << 16 | u8_(world.white(&o, o.h, x, z) as f32 as f64) << 24;
            let down = if o.h > SEA && o.h < SEA + sink + 0.3 { (o.h - SEA - 0.3).max(0.) } else { sink };
            a.w.vertex(i as f64 * wide, (o.h - down).max(0.), j as f64 * wide, -sx / l, ny, -sz / l, F_GROUND, rgb(r, g, b), 0., 0, mat, [1., 0., 0.], 1., 0., 0.);
        }
    }
    a.w.cur = SOLID;
    for j in 0..n {
        for i in 0..n {
            // each square is cut along its flatter diagonal, so ridges and cliff edges stay straight
            let p = (i + j * (n + 1)) as u32;
            let q = p + n as u32 + 1;
            let d1 = (a.at(i, j).h - a.at(i + 1, j + 1).h).abs();
            let d2 = (a.at(i + 1, j).h - a.at(i, j + 1).h).abs();
            if d2 < d1 || d1 == d2 && (i + j) & 1 != 0 {
                a.w.tri(p, q, p + 1);
                a.w.tri(p + 1, q, q + 1);
            } else {
                a.w.tri(p, q, q + 1);
                a.w.tri(p, q + 1, p + 1);
            }
        }
    }
    a.w.cur = WATER_LIST;
    let y = SEA - 0.14;
    for j in 0..n {
        let mut i = 0;
        while i < n {
            let from = i;
            while i < n && a.sea(i, j) {
                i += 1;
            }
            if i > from {
                let p = a.water(from, y, j + 1, None);
                a.water(i, y, j + 1, None);
                a.water(i, y, j, None);
                a.water(from, y, j, None);
                a.w.quad(p, p + 1, p + 2, p + 3);
            }
            i += 1;
        }
    }
    if step <= 16 {
        for j in 0..n {
            for i in 0..n {
                // rivers and lakes: the land around them cuts out their shape
                let (mut level, mut any) = (0f64, false);
                for q in 0..4 {
                    let o = a.at(i + (q & 1), j + (q >> 1));
                    if o.near < SEA || !a.stream(o) {
                        continue;
                    }
                    level = level.max(o.near);
                    any |= o.wl >= 0. || o.edge < wide * 0.55;
                }
                if !any {
                    continue;
                }
                let p = a.w.next();
                for q in 0..4 {
                    let (di, dj) = (usize::from(q == 1 || q == 2), usize::from(q < 2));
                    let o = *a.at(i + di, j + dj);
                    let y = if o.near >= SEA && a.stream(&o) { o.near } else { level };
                    a.water(i + di, y - 0.04, j + dj, Some(o));
                }
                a.w.quad(p, p + 1, p + 2, p + 3);
            }
        }
    }
    a.w.cur = SOLID;
    (a.w.ls, a.w.lw, a.w.lc) = (1., 0., 0.);
    let hash = |x: i32, z: i32, k: i32| world.n.hash(x, z, k);
    if step == 16 {
        for j in 0..n {
            for i in 0..n {
                // far woods: some cards for each crown
                let o = *a.at(i, j);
                if o.h < SEA + 2. || o.edge < if ecology { 2. } else { 14. } || o.mm > 0.5 {
                    continue;
                }
                if ecology && (o.tree <= 0. || o.surface_bio == 4 || o.surface_bio == BADLANDS || o.surface_bio == GLADE) {
                    continue;
                }
                let c = cover::leaf(&o);
                let pine = c == L_PINE;
                let many = (o.tree * 2.6).min(3.);
                let (x, z) = (x0 + i as i32 * step, z0 + j as i32 * step);
                for q in 0..3 {
                    if hash(x + q, z, 77) > many - q as f64 {
                        break;
                    }
                    let (u, v) = (hash(x, z + q, 78), hash(x + q, z, 79));
                    let y = (o.h * (1. - u) + a.at(i + 1, j).h * u) * (1. - v) + (a.at(i, j + 1).h * (1. - u) + a.at(i + 1, j + 1).h * u) * v - 1.;
                    let mut tall = 0.8 + 0.5 * hash(x, z, 80 + q);
                    if ecology {
                        tall *= match o.surface_bio {
                            7 | 29 => 0.73,
                            ELDER => 1.75,
                            6 => 1.38,
                            _ => 1.,
                        } * (1. - 0.26 * o.exposure);
                    }
                    let m = if pine { 3 } else { 2 };
                    for k in 0..m {
                        let (f, s) = (k as f64 / m as f64, k as f64 - 0.5);
                        let (px, py, pz) = if pine { (0., 3.5 + k as f64 * 4., 0.) } else { (s * 3., 5.2 + k as f64 * 1.3, s * 2.2) };
                        let mut col = leaf_color(t, &world.n, c as usize, x, z, k);
                        if world.snow_tree(&o, x as f64, z as f64) {
                            col = snowy(col, 0.68 + 0.22 * f);
                        }
                        let layer = if pine {
                            X_NEEDLE
                        } else if c == L_CHERRY {
                            X_BLOSSOM
                        } else {
                            X_LEAF
                        };
                        let big = if pine { 5.6 - k as f64 * 1.5 } else { 5.6 } * tall.min(1.);
                        a.w.leaf((i as f64 + u) * wide + px, y + py * tall, (j as f64 + v) * wide + pz, s * 0.5, 0.8, 0.25, hash(x, z + k, q), col, layer, big, 0.8 + 0.2 * f);
                    }
                }
            }
        }
    }
    for q in trees {
        let Some((leaves, reach, high)) = crown(q.kind) else { continue };
        let pine = q.kind == Kind::Pine;
        let m = if pine { 5 } else { 6 };
        let layer = if pine {
            X_NEEDLE
        } else if q.kind == Kind::Cherry {
            X_BLOSSOM
        } else {
            X_LEAF
        };
        for k in 0..m {
            let (at, f) = (k as f64 * 2.4 + q.seed as f64, k as f64 / m as f64);
            let (c, s) = (cos(at), sin(at));
            let (mut dx, mut dy, mut dz, mut big);
            if pine {
                (dx, dy, dz, big) = (c * 0.4, 2.5 + f * 11., s * 0.4, 5.4 * (1. - f * 0.72));
            } else {
                (dx, dz) = if k > 0 { (c * reach * 0.62, s * reach * 0.62) } else { (0., 0.) };
                dy = high - 1.4 + (k % 3) as f64 * 0.9;
                big = reach * 1.45;
            }
            if q.height > 0 {
                let h = q.height as f64;
                dy = if pine { 2. + f * h } else { h + 1. - (1. - f) * (h * 0.27).max(1.) };
                let scale = q.crown / reach;
                dx *= scale;
                dz *= scale;
                big *= if pine { scale } else { 0.77 * scale };
            }
            let mut col = leaf_color(t, &world.n, leaves as usize, q.x, q.z, k);
            if q.snowy {
                col = snowy(col, 0.65 + 0.30 * f);
            }
            let (nx, nz) = if pine { (c * 0.7, s * 0.7) } else { (dx / reach, dz / reach) };
            a.w.leaf((q.x - x0) as f64 + 0.5 + dx, q.y as f64 + dy, (q.z - z0) as f64 + 0.5 + dz, nx, 0.75, nz, hash(q.x, q.z, k), col, layer, big.min(6.), 0.8 + 0.2 * f);
        }
    }
}
