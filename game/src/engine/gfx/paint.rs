#[allow(unused_imports)]
use crate::prelude::*;

/// Tileable noise textures the shaders paint with.
pub struct Paint;
#[allow(dead_code)]
impl Paint {
    pub fn h(x: i32, y: i32, z: i32, s: i32) -> f32 {
        let mut n: i32 = x * 374761393 + y * 668265263 + z * 1274126177 + s * 974634777;
        n = (n ^ (n as u32 >> 13) as i32) * 1274126177;
        n ^= (n as u32 >> 16) as i32;
        (n & 0xffffff) as f32 / 16777216.
    }
    pub fn sm(t: f32) -> f32 { t * t * t * (t * (t * 6. - 15.) + 10.) }
    pub fn g(x: i32, y: i32, z: i32, s: i32, dx: f32, dy: f32, dz: f32) -> f32 {
        let a: f32 = Paint::h(x, y, z, s) * 6.2831853;
        let u: f32 = Paint::h(x, y, z, s + 57) * 2. - 1.;
        let r: f32 = ((1. - u * u) as f64).sqrt() as f32;
        dx * (a as f64).cos() as f32 * r + dy * (a as f64).sin() as f32 * r + dz * u
    }
    pub fn perlin(x: f32, y: f32, z: f32, px: i32, py: i32, pz: i32, s: i32) -> f32 {
        let ix: i32 = (x as f64).floor() as i32;
        let iy: i32 = (y as f64).floor() as i32;
        let iz: i32 = (z as f64).floor() as i32;
        let fx: f32 = x - ix as f32;
        let fy: f32 = y - iy as f32;
        let fz: f32 = z - iz as f32;
        let u: f32 = Paint::sm(fx);
        let v: f32 = Paint::sm(fy);
        let w: f32 = Paint::sm(fz);
        let mut r: f32 = 0.;
        for k in 0..8 {
            let a: i32 = k & 1;
            let b: i32 = k >> 1 & 1;
            let c: i32 = k >> 2;
            let q: f32 = (if a == 1 { u } else { 1. - u }) * (if b == 1 { v } else { 1. - v }) * (if c == 1 { w } else { 1. - w });
            if q != 0. {
                r += q * Paint::g(floor_mod(ix + a, px), floor_mod(iy + b, py), floor_mod(iz + c, pz), s, fx - a as f32, fy - b as f32, fz - c as f32);
            }
        }
        r
    }
    pub fn fbm2(x: f32, y: f32, mut px: i32, mut py: i32, oct: i32, s: i32) -> f32 {
        let mut a: f32 = 1.;
        let mut t: f32 = 0.;
        let mut n: f32 = 0.;
        for o in 0..oct {
            t += Paint::perlin(x * px as f32, y * py as f32, 0.37, px, py, 1_i32 << 20, s + o) * a;
            n += a;
            a *= 0.55;
            px *= 2;
            py *= 2;
        }
        t / n
    }
    pub fn worley(x: f32, y: f32, z: f32, p: i32, s: i32, d3: bool) -> Arr<f32> {
        let ix: i32 = (x as f64).floor() as i32;
        let iy: i32 = (y as f64).floor() as i32;
        let iz: i32 = (z as f64).floor() as i32;
        let mut f1: f32 = 9.;
        let mut f2: f32 = 9.;
        {
            let mut c: i32 = if d3 { -1 } else { 0 };
            while c <= (if d3 { 1 } else { 0 }) {
                for b in -1..=1 {
                    for a in -1..=1 {
                        let qx: i32 = floor_mod(ix + a, p);
                        let qy: i32 = floor_mod(iy + b, p);
                        let qz: i32 = if d3 { floor_mod(iz + c, p) } else { 0 };
                        let dx: f32 = (ix + a) as f32 + Paint::h(qx, qy, qz, s) - x;
                        let dy: f32 = (iy + b) as f32 + Paint::h(qx, qy, qz, s + 1) - y;
                        let dz: f32 = if d3 { (iz + c) as f32 + Paint::h(qx, qy, qz, s + 2) - z } else { 0. };
                        let d: f32 = ((dx * dx + dy * dy + dz * dz) as f64).sqrt() as f32;
                        if d < f1 {
                            f2 = f1;
                            f1 = d;
                        } else if d < f2 { f2 = d; }
                    }
                }
                c += 1;
            }
        }
        arr![f1, f2]
    }
    pub fn b(v: f32) -> i8 { (if v <= 0. { 0 } else if v >= 1. { 255 } else { (v * 255.) as i32 }) as i8 }
    /// r soft clouds, g distance to cell edges, b brush strokes, a grain.
    pub fn paint() -> i32 {
        let N: i32 = 512;
        let d: Buf = Buf::new_big(N * N * 4);
        List::range(0, N).parallel().for_each(|&y: &i32| {
            for x in 0..N {
                let u: f32 = x as f32 / N as f32;
                let v: f32 = y as f32 / N as f32;
                let wx: f32 = Paint::fbm2(u, v, 4, 4, 3, 90) * 0.05;
                let wy: f32 = Paint::fbm2(u, v, 4, 4, 3, 95) * 0.05;
                let r: f32 = 0.5 + Paint::fbm2(u, v, 4, 4, 5, 1) * 1.15;
                let w: Arr<f32> = Paint::worley((u + wx) * 8., (v + wy) * 8., 0., 8, 7, false);
                let s: f32 = 0.5 + (Paint::fbm2(u + wx, v + wy, 3, 22, 3, 30) * 0.8 + Paint::fbm2(u, v, 8, 40, 2, 40) * 0.5) * 1.1;
                let i: i32 = (x + y * N) * 4;
                d.put_at(i, Paint::b(r));
                d.put_at(i + 1, Paint::b((w[1] - w[0]) * 0.9));
                d.put_at(i + 2, Paint::b(s));
                d.put_at(i + 3, Paint::b(Paint::h(x, y, 0, 99)));
            }
        });
        let t: i32 = Gpu::tex(glc::GL_RGBA8, N, N, 10, glc::GL_LINEAR, glc::GL_REPEAT);
        Gl::gl_texture_sub_image2_d(t, 0, 0, 0, N, N, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &d);
        Gl::gl_generate_texture_mipmap(t);
        Gl::gl_texture_parameterf(t, glc::GL_TEXTURE_MAX_ANISOTROPY, 8.);
        t
    }
    /// r billowy cloud shape, g fine detail.
    pub fn volume() -> i32 {
        let N: i32 = 64;
        let d: Buf = Buf::new_big(N * N * N * 2);
        List::range(0, N).parallel().for_each(|&z: &i32| {
            for y in 0..N {
                for x in 0..N {
                    let u: f32 = x as f32 / N as f32;
                    let v: f32 = y as f32 / N as f32;
                    let w: f32 = z as f32 / N as f32;
                    let a: f32 = 1. - Paint::worley(u * 5., v * 5., w * 5., 5, 3, true)[0];
                    let c: f32 = 1. - Paint::worley(u * 10., v * 10., w * 10., 10, 9, true)[0];
                    let e: f32 = 1. - Paint::worley(u * 20., v * 20., w * 20., 20, 15, true)[0];
                    let q: f32 = 0.5 + Paint::perlin(u * 4., v * 4., w * 4., 4, 4, 4, 5) * 0.8;
                    let i: i32 = (x + N * (y + N * z)) * 2;
                    d.put_at(i, Paint::b(a * 0.55 + c * 0.25 + q * 0.3));
                    d.put_at(i + 1, Paint::b(c * 0.6 + e * 0.4));
                }
            }
        });
        let t: i32 = Gpu::tex3(glc::GL_TEXTURE_3D, glc::GL_RG8, N, N, N, 6, glc::GL_LINEAR, glc::GL_REPEAT);
        Gl::gl_texture_sub_image3_d(t, 0, 0, 0, 0, N, N, N, glc::GL_RG, glc::GL_UNSIGNED_BYTE, &d);
        Gl::gl_generate_texture_mipmap(t);
        t
    }
}

