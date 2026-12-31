#[allow(unused_imports)]
use crate::prelude::*;

/// Close-up surface details in the item's own coordinates.
pub struct Handcraft;
#[allow(dead_code)]
impl Handcraft {
    pub fn finish(s: &Ref<Shape>, id: i32) {
        let gold: i32 = 0xe5b85c;
        match id {
            Items::STICK => {
                for i in -2..=2 {
                    let z: f64 = i as f64 * 0.024;
                    s.at(0.017, 0.018, 0.).paint(Sculpt::CLOTH, if i & 1 == 0 { 0xcdac76 } else { 0x967043 }).lathe(10, 1., 1., &arr![z - 0.012, 0.034,
                        z - 0.008, 0.041, z + 0.009, 0.041, z + 0.012, 0.034]);
                }
                s.at(0., 0., 0.).paint(Sculpt::WOOD, 0xcfa063).bar(8, &arr![-0.03, 0., -0.4, 0.034, -0.03, 0., -0.401, 0.]).bar(8, &arr![-0.01, -0.01, 0.4,
                    0.026, -0.01, -0.01, 0.401, 0.]);
            }
            Items::BONES => {
                s.paint(Sculpt::BONE, 0xf2e0bf).lathe(12, 1., 1., &arr![-0.32, 0.059, -0.26, 0.069, -0.14, 0.049, 0., 0.046, 0.17, 0.051, 0.26, 0.064, 0.32,
                    0.058]);
                for i in arr![-1, 1].iter() {
                    for j in arr![-1, 1].iter() {
                        s.paint(Sculpt::BONE, 0xe8dcc0).bar(10, &arr![0., i as f64 * 0.035, j as f64 * 0.265, 0.059, 0., i as f64 * 0.059, j as f64 * 0.32,
                            0.071, 0., i as f64 * 0.06, j as f64 * 0.374, 0.045, 0., i as f64 * 0.06, j as f64 * 0.395, 0.]);
                    }
                }
            }
            Items::FANG | Items::DRAGONTOOTH => {
                let dragon: bool = id == Items::DRAGONTOOTH;
                let z: f64 = if dragon { -0.33 } else { -0.283 };
                let r: f64 = if dragon { 0.138 } else { 0.094 };
                s.at(0., if dragon { -0.09 } else { -0.05 }, 0.).paint(Sculpt::BONE, 0x9d7857).lathe(16, 1., 1., &arr![z - 0.05, 0., z - 0.044, r * 0.73,
                    z - 0.022, r, z + 0.03, r * 0.93]);
                for i in 0..14 {
                    let a: f64 = i as f64 * PI / 7.;
                    s.paint(Sculpt::BONE, if i % 2 == 0 { 0xcea779 } else { 0xe3cfb1 }).bar(4, &arr![r * a.cos(), r * a.sin(), z, 0.012, 0.7 * r * a.cos(),
                        r * 0.72 * a.sin() + 0.046, z + 0.135, 0.001]);
                }
                s.at(0., 0., 0.);
            }
            Items::ANTLER => {
                s.at(0., -0.10, 0.).paint(Sculpt::BONE, 0x976139).lathe(15, 1., 1., &arr![-0.41, 0., -0.4, 0.053, -0.37, 0.076, -0.34, 0.053, -0.31, 0.046]);
                for i in 0..12 {
                    s.paint(Sculpt::BONE, 0xc79b6c).gem(0.06 * (0.524 * i as f64).sin(), 0.06 * (0.524 * i as f64).cos(), -0.368, 0.018);
                }
                s.at(0., 0., 0.).paint(Sculpt::BONE, 0xd8c09a).bar(8, &arr![0., 0., -0.07, 0.028, -0.08, 0.095, 0.16, 0.017, -0.13, 0.12, 0.23, 0.]);
            }
            Items::FEATHER => {
                for i in 0..21 {
                    let z: f64 = -0.29 + i as f64 * 0.028;
                    let w: f64 = 0.096 * ((i + 1) as f64 * PI / 23.).sin().powf(0.61);
                    for side in arr![-1, 1].iter() {
                        if i == 4 && side == 1 || i == 14 && side == -1 { continue; }
                        s.paint(Sculpt::FEATHER, if i > 16 { 0x91644e } else if i % 4 == 0 { 0xd0b594 } else { 0xf7e8d0 }).bar(5, &arr![0., 0., z, 0.009, 0.,
                            w * side as f64 * 0.65, z + 0.046, 0.008, 0., w * side as f64, z + 0.081, 0.001]);
                    }
                }
            }
            Items::CORE => {
                s.paint(Sculpt::METAL, 0xa37544).lathe(16, 1., 1., &arr![0.108, 0.19, 0.13, 0.19, 0.13, 0.223, 0.107, 0.224]);
                for i in 0..8 {
                    let a: f64 = i as f64 * PI / 4.;
                    s.paint(Sculpt::GLOSS, 0xb7fff9).glow(0.53).gem(0.238 * a.cos(), 0.238 * a.sin(), 0.122, 0.023);
                }
            }
            Items::BUTTER => {
                s.paint(Sculpt::CLOTH, 0xf4e7c5).box_(0., -0.088, 0., 0.196, 0.008, 0.283);
                for i in arr![-1, 1].iter() {
                    s.paint(Sculpt::CLOTH, 0xe8ce9c).box_(0.163 * i as f64, -0.044, 0., 0.008, 0.05, 0.272).paint(Sculpt::CLOTH,
                        0x528f76).box_(0.172 * i as f64, -0.055, 0., 0.003, 0.012, 0.27);
                }
                for i in -2..=2 {
                    s.paint(Sculpt::SKIN, 0xffe996).bar(8, &arr![-0.115, 0.089, 0.08 * i as f64, 0.002, 0.092, 0.089, 0.08 * i as f64, 0.01, 0.141, 0.089,
                        0.08 * i as f64, 0.001]);
                }
            }
            Items::HIDE | Items::WRAITHCLOTH => {
                let spirit: bool = id == Items::WRAITHCLOTH;
                for i in -6..=6 {
                    let z: f64 = 0.041 * i as f64;
                    let y: f64 = if spirit { -0.245 + 0.16 * (z + 0.25) } else { -0.28 + 0.03 * (z + 0.25) };
                    s.paint(if spirit { Sculpt::GLOW } else { Sculpt::CLOTH }, if spirit { 0xa4d6f5 } else { 0xffd093 }).glow(if spirit { 0.52 } else { 0. }).bar(5, &arr![-0.012, y, z, 0.006, 0., y - 0.017, z + 0.004, 0.008, 0.014, y + 0.005, z + 0.01, 0.005]);
                }
                s.warp(&fun!(move |v: &Arr<f64>| { v.add(0, 0.023 * (24. * v[1] + 4. * v[2]).sin()); }));
            }
            Items::COALS => {
                for i in 0..7 {
                    s.paint(Sculpt::STONE, 0x514c59).gem(0.12 * (i as f64 * 0.9).sin(), 0.10 * (i as f64 * 0.9).cos(), 0.075 * ((i * 3) as f64).cos(), 0.085);
                }
            }
            Items::NIGHTSHARD => {
                for i in 0..4 {
                    s.at(0.025 * (i - 2) as f64, 0.018 * i as f64, 0.).paint(Sculpt::GLOSS, 0x9363d9).glow(0.21).blade(&arr![-0.24, -0.025, 0.025, 0.035,
                        -0.14, -0.054, 0.05, 0.042, 0.22 - 0.07 * i as f64, 0., 0., 0.]);
                }
                s.at(0., 0., 0.);
            }
            _ => {}
        }
        if Trinket::of(id) == Trinket::SATCHEL {
            s.paint(Sculpt::LEATHER, 0x613721).bar(10, &arr![-0.16, 0.18, 0., 0.023, -0.13, 0.31, 0., 0.023, 0.12, 0.31, 0., 0.023, 0.16, 0.18, 0., 0.023]);
            for i in -6..=6 {
                s.paint(Sculpt::CLOTH, 0xedc781).bar(5, &arr![0.04 * i as f64 - 0.012, 0.015, 0.17, 0.004, 0.04 * i as f64 + 0.012, 0.015, 0.17, 0.004]);
            }
            for j in arr![-1, 1].iter() { s.paint(Sculpt::METAL, gold).gem(0.14 * j as f64, 0., 0.21, 0.019); }
        }
        if Trinket::of(id) == Trinket::GRIMOIRE {
            for side in arr![-1, 1].iter() {
                let y: f64 = side as f64 * 0.092;
                for j in arr![-1, 1].iter() {
                    s.paint(Sculpt::METAL, gold).bar(6, &arr![0., y, 0.035, 0.007, j as f64 * 0.071, y, 0.14, 0.005]);
                    s.paint(Sculpt::GLOSS, 0x649689).bar(10, &arr![0., y, 0.02, 0.013, 0.076 * j as f64, y, 0.055, 0.046, 0.14 * j as f64, y, 0.073,
                        0.004]).paint(Sculpt::GLOSS, 0x4a676c).bar(9, &arr![0., y, -0.01, 0.018, 0.07 * j as f64, y, -0.066, 0.039, 0.099 * j as f64, y,
                        -0.139, 0.004]).paint(Sculpt::GLOW, 0xffdc84).glow(0.4).gem(0.084 * j as f64, y * 1.43, 0.055, 0.015);
                }
                s.paint(Sculpt::METAL, gold).bar(8, &arr![0., y, -0.089, 0.006, 0., y, 0.024, 0.021, 0., y, 0.084, 0.007]);
            }
            s.z_up();
        }
        // Bake fine veins and grain into the vertex colours of untextured materials.
        s.warp(&fun!(move |v: &Arr<f64>| {
            let mat: i32 = v[10] as i32;
            if mat != Sculpt::WOOD && mat != Sculpt::LEATHER && mat != Sculpt::CLOTH && mat != Sculpt::BONE && mat != Sculpt::STONE { return; }
            let wave: f64 = (59. * v[0] + 21. * v[1] + 7. * v[2] + id as f64 + (v[2] * 12.).sin()).sin();
            let factor: f64 = 0.93 + 0.07 * wave;
            let c: i32 = v[8] as i32;
            v.set(8, ((((c >> 16 & 255) as f64 * factor) as i32) << 16 | (((c >> 8 & 255) as f64 * factor) as i32) << 8 | ((c & 255) as f64 * factor) as i32) as f64);
        }));
    }
}

