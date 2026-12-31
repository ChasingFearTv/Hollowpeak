#[allow(unused_imports)]
use crate::prelude::*;

/// One layer per painting. Each has its own mip chain so adjacent pictures never bleed together.
#[derive(Default)]
#[repr(C)]
pub struct CardArt { pub present: Fin<Arr<bool>>, }
impl rt::Obj for CardArt {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 153, name: "hp.CardArt", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.present, to); }
}
#[allow(dead_code)]
impl CardArt {
    pub const SIZE: i32 = 240;
    pub fn new(u: &Ref<Ui>) -> Ref<CardArt> {
        let it = Ref::<CardArt>::alloc(); it.construct(u); it
    }
    pub fn construct(&self, u: &Ref<Ui>) {
        Fin::init(&self.present, Arr::<bool>::new(Perk::st().ALL.len()));
        u.cards.set(Gpu::tex3(glc::GL_TEXTURE_2D_ARRAY, glc::GL_RGBA8, CardArt::SIZE, CardArt::SIZE, self.present.len(), 5, glc::GL_LINEAR,
            glc::GL_CLAMP_TO_EDGE));
        let pixels: Buf = Buf::new_big(CardArt::SIZE * CardArt::SIZE * 4).little();
        let files: Map<Str, Path> = Pictures::list(&arr![s!("cards")]);
        for k in Perk::st().ALL.iter() {
            let file: Path = files.get(&Pictures::key(&k.title));
            if file.is_null() { continue; }
            let source: Ref<pictures::Img> = Pictures::load(&file);
            if source.is_null() { continue; }
            let painting: Ref<pictures::Img> = Pictures::scale(&source, CardArt::SIZE, CardArt::SIZE);
            pixels.clear();
            for c in painting.p.iter() { pixels.put_int(c); }
            pixels.flip();
            Gl::gl_texture_sub_image3_d(u.cards.get(), 0, 0, 0, k.ordinal(), CardArt::SIZE, CardArt::SIZE, 1, glc::GL_BGRA, glc::GL_UNSIGNED_INT_8_8_8_8_REV,
                &pixels);
            self.present.set(k.ordinal(), true);
            Art::st().used.add(1);
        }
        Gl::gl_generate_texture_mipmap(u.cards.get());
    }
    pub fn foil(k: Perk) -> i32 {
        match k.rarity.get() {
            Rarity::COMMON => { 0xffcfccbd_u32 as i32 }
            Rarity::UNCOMMON => { 0xff86dfac_u32 as i32 }
            Rarity::RARE => { 0xff84c5ff_u32 as i32 }
            Rarity::VERY_RARE => { 0xffd3a2ff_u32 as i32 }
            Rarity::LEGENDARY => { 0xffffc265_u32 as i32 }
            _ => unreachable!(),
        }
    }
    pub fn face(&self, u: &Ref<Ui>, perks: &Ref<Perks>, k: Perk, x: f32, y: f32, w: f32, h: f32, art: f32, large: bool, owned: bool, over: bool,
        selected: bool) {
        let state: i32 = if selected { 3 } else if over { 2 } else if owned { 1 } else { 0 };
        if large || over || selected {
            u.shadow(x, y + 4., w, h, 9., (if large { 19 } else { 7 }) as f32, if selected { 0x9956dfcb_u32 as i32 } else { 0xbb000000_u32 as i32 });
        }
        u.card(if self.present[k.ordinal()] { k.ordinal() } else { -1 }, x, y, w, h, art, CardArt::foil(k), large, state);
        if !self.present[k.ordinal()] {
            let size: f32 = min(w, art) * 0.72;
            u.icon(perks.picture(k), x + (w - size) / 2., y + (art - size) / 2., size, if owned { -1 } else { 0x90707c88_u32 as i32 });
        }
    }
    pub fn badge(&self, u: &Ref<Ui>, perks: &Ref<Perks>, k: Perk, cx: f32, cy: f32, radius: f32, tint: i32) {
        if self.present[k.ordinal()] { u.medallion(k.ordinal(), cx, cy, radius, tint); } else { u.icon(perks.picture(k), cx - 21., cy - 21., 42., tint); }
    }
    pub fn heading(u: &Ref<Ui>, name: &Str, x: f32, y: f32, width: f32, mut size: f32, color: i32, font: i32) {
        while size > 10. && u.width(name, size, font) > width { size -= 1.; }
        u.label(name, x, y, size, color, 0.5, font);
    }
}

