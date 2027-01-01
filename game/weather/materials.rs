//! Wet-response only. Never write LabPBR bytes back to the native RG normal / B roughness / A glow atlas.
use crate::prelude::*;
fn response(blue: u8, green: u8, base: u8) -> [u8; 4] {
    let porosity = if blue <= 64 {
        (blue as u16 * 255 / 64) as u8
    } else {
        base
    };
    [porosity, if green >= 230 { 255 } else { 0 }, blue, green]
}
pub fn build(renderer: &Renderer, count: i32) {
    let n = 64;
    let tex = Gpu::tex3(
        glc::GL_TEXTURE_2D_ARRAY,
        glc::GL_RGBA8,
        n,
        n,
        count,
        7,
        glc::GL_LINEAR,
        glc::GL_REPEAT,
    );
    let files = Pictures::list(&arr![s!("blocks"), s!("materials")]);
    let mut found = 0;
    for layer in 0..count {
        let mut value = match layer {
            Blocks::X_METAL | Blocks::X_COINS => [0, 255, 0, 255],
            Blocks::X_DIRT | Blocks::X_SAND | Blocks::X_TURF_TOP | Blocks::X_PATH => [212, 0, 0, 0],
            Blocks::X_MARBLE | Blocks::X_ICE => [28, 0, 0, 0],
            _ => [110, 0, 0, 0],
        };
        let mut rgba = value.repeat((n * n) as usize);
        for name in [Surfaces::fixture(layer), Surfaces::sample(layer)] {
            if name.is_null() {
                continue;
            }
            let file = files.get(&Pictures::key(&cat!(name, "_s")));
            if file.is_null() {
                continue;
            }
            let img = Pictures::load(&file);
            if img.is_null() {
                continue;
            }
            for j in 0..n {
                for i in 0..n {
                    let pix = img.p[(j * img.h.get() / n) * img.w.get() + i * img.w.get() / n];
                    let start = ((j * n + i) * 4) as usize;
                    rgba[start..start + 4].copy_from_slice(&response(
                        pix as u8,
                        (pix >> 8) as u8,
                        value[0],
                    ));
                }
            }
            found += 1;
            break;
        }
        let b = Buf::of_bytes(&rgba);
        Gl::gl_texture_sub_image3_d(
            tex,
            0,
            0,
            0,
            layer,
            n,
            n,
            1,
            glc::GL_RGBA,
            glc::GL_UNSIGNED_BYTE,
            &b,
        );
    }
    Gl::gl_generate_texture_mipmap(tex);
    if renderer.weather_spec.get() != 0 {
        Gl::gl_delete_textures(renderer.weather_spec.get());
    }
    renderer.weather_spec.set(tex);
    Log::info(&cat!(
        "Surface weather: ",
        found,
        " LabPBR specular maps, ",
        count - found,
        " native layers"
    ));
}
#[test]
fn porosity() {
    assert_eq!(response(64, 229, 127), [255, 0, 64, 229]);
    assert_eq!(response(65, 230, 127), [127, 255, 65, 230]);
}
