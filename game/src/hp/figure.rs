#[allow(unused_imports)]
use crate::prelude::*;

/// Draws a person: the body, hair, beard, piercings, hats and everything worn, for the world, portraits and pictures alike.
pub struct Figure;
/// What all of `Figure` share.
#[derive(Default)]
pub struct FigureStatics {
    /// Villagers have the same head as the hero, a fifth larger and lower down, so all hair, beards and piercings fit both.
    pub LINING: Fin<Ref<Wear>>,
    pub PARTS: Fin<Arr<Str>>,
    pub fitted: Var<Arr<f32>>,
}
static FIGURE_STATICS: rt::shared::Statics<FigureStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Figure {
    pub const HEAD: f64 = 1.2;
    pub const LIFT: f64 = 1.112 - 1.466 * Figure::HEAD;
    /// Pieces of a villager's own clothes that somebody has taken from them.
    pub const TOP: i32 = 1;
    pub const TROUSERS: i32 = 2;
    pub const BOOTS: i32 = 4;
    #[inline]
    pub fn st() -> &'static FigureStatics { FIGURE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static FigureStatics) {
        Fin::init(&st.LINING, Wear::new(wear::Slot::LEGS, 0, Rarity::COMMON, wear::Boon::NONE));
        Fin::init(&st.PARTS, arr![s!("hair"), s!("beard")]);
        st.fitted.set(Arr::<f32>::new(0));
    }
    /// The full mesh or the one for far away, which also casts the shadow of the full one.
    pub fn pick(m: &Ref<cast::Model>, near: bool) -> Ref<bodies::Mesh> {
        if near && !m.far.peek().is_null() && m.near.peek().lite.peek().is_null() && m.far.get() != m.near.get() { m.near.peek().lite.set(m.far.get()); }
        if near { m.near.get() } else { m.far.get() }
    }
    pub fn fitted(m: &Arr<f32>) -> Arr<f32> {
        if Figure::st().fitted.peek().len() < m.len() { Figure::st().fitted.set(Arr::<f32>::new(m.len())); }
        {
            let mut i: i32 = 0;
            while i + 3 < m.len() {
                for k in 0..3 { Figure::st().fitted.peek().set(i + k, (m[i + k] as f64 * Figure::HEAD) as f32); }
                Figure::st().fitted.peek().set(i + 3, (m[i + 3] as f64 + m[i + 1] as f64 * Figure::LIFT) as f32);
                i += 4;
            }
        }
        Figure::st().fitted.get()
    }
    /// The other way round: hats are made for the heads of children.
    pub fn shrunk(m: &Arr<f32>) -> Arr<f32> {
        if Figure::st().fitted.peek().len() < m.len() { Figure::st().fitted.set(Arr::<f32>::new(m.len())); }
        {
            let mut i: i32 = 0;
            while i + 3 < m.len() {
                for k in 0..3 { Figure::st().fitted.peek().set(i + k, (m[i + k] as f64 / Figure::HEAD) as f32); }
                Figure::st().fitted.peek().set(i + 3, (m[i + 3] as f64 - m[i + 1] as f64 * Figure::LIFT / Figure::HEAD) as f32);
                i += 4;
            }
        }
        Figure::st().fitted.get()
    }
    /// model is the body of a villager or creature (the hero's depends on p), fit which body the clothes are cut for (-1 none), looks the packed face.
    /// hats are simple villager accessories, left out when a real helmet is worn.
    pub fn draw(B: &Ref<Bodies>, cast: &Ref<Cast>, model: &Ref<cast::Model>, fit: i32, p: &Ref<Person>, worn: &Arr<Ref<Wear>>, hats: &Arr<Str>, mt: &Arr<f32>,
        mask: i32, cuts: i32, looks: &Arr<i32>, tint_a: i32, tint_b: i32, hurt: f32, gone: f32, glow: f32, light: f32, near: bool) {
        Figure::draw_20(B, cast, model, fit, 0, 0, p, worn, hats, mt, mask, cuts, looks, tint_a, tint_b, hurt, gone, glow, light, near);
    }
    /// cut is the body of a villager under their clothes (1 slim, 2 stout), bared which of those clothes are gone.
    pub fn draw_20(B: &Ref<Bodies>, cast: &Ref<Cast>, model: &Ref<cast::Model>, fit: i32, cut: i32, bared: i32, p: &Ref<Person>, worn: &Arr<Ref<Wear>>,
        hats: &Arr<Str>, mt: &Arr<f32>, mask: i32, cuts: i32, looks: &Arr<i32>, tint_a: i32, tint_b: i32, hurt: f32, gone: f32, glow: f32, light: f32,
        near: bool) {
        let new: Option<(Arr<f32>, bool)> = Avatar::take();
        B.head_set.set(if p.is_null() { 0 } else if fit == 0 { 1 } else { 2 });
        if !p.is_null() { p.head(&B.head); }
        let on: Arr<Ref<cast::Model>> = Arr::<Ref<cast::Model>>::new(worn.len());
        let mut hide: i32 = 0;
        if fit >= 0 {
            for i in 0..worn.len() {
                if !worn[i].is_null() && worn[i].slot.get() != wear::Slot::SHIELD && !on.put(i, cast.wearable_3(fit, &worn[i].clone(), !p.is_null()
                    && !p.female.get())).is_null() { hide |= Dress::hides(&worn[i]); }
            }
        }
        let hero: bool = !p.is_null() && fit == 0;
        let hat: bool = on[0].is_null() && hats.len() > 0;
        if hat {
            for h in hats.slice() {
                hide |= if h.equals(&s!("hood")) { Dress::CROWN | Dress::LOCKS } else if h.equals(&s!("scarf")) || h.equals(&s!("circlet"))
                    || h.equals(&s!("goggles")) || h.equals(&s!("flowers")) { 0 } else { Dress::CROWN };
            }
        }
        // A tunic or cuirass alone includes fitted leggings. Wait until the
        // liner is loaded before masking legs. No equipment or stats change.
        let mut lining: Ref<cast::Model> = Ref::NULL;
        if hero && !on[wear::Slot::CHEST.ordinal()].clone().is_null() && worn[wear::Slot::LEGS.ordinal()].clone().is_null() {
            lining = cast.wearable_3(0, &Figure::st().LINING, !p.female.get());
            if !lining.is_null() { hide |= Dress::THIGH | Dress::SHIN; }
        }
        let new: Option<(Arr<f32>, bool)> = if hero { new } else { None };
        if let Some(n) = &new {
            // measured as the face of the old head, which the new one was laid on
            B.head_set.set(1);
            p.head_on(&B.head, true);
            let u: Ref<cast::Model> = if p.under.get() == 0 { Ref::NULL } else { cast.part_on(&s!("under"), p) };
            Avatar::draw(B, n, p, looks, mask, cuts, hurt, gone, glow, light, hide, near, !u.is_null());
            if !u.is_null() {
                B.draw_15(&Figure::pick(&u, near), mt, mask, 0, 0, &Arr::NULL, p.under_color.get(), Figure::trim(p.under_color.get()), 0, hurt, gone, glow,
                    light, hide, 0);
            }
            if mask & 2 != 0 { Figure::locks(B, cast, p, looks, &n.0, mask, hurt, gone, glow, light, hide, near); }
        }
        let old: bool = new.is_none();
        let mut b: Ref<cast::Model> = if hero { cast.part(&s!("body"), p) } else { model.clone() };
        if b.is_null() { b = model.clone(); }
        let mut off: i32 = 0;
        if bared != 0 && old && !p.is_null() && !p.child.get() {
            let mut keep: i32 = 1;
            // zones of the body that show now
            if bared & Figure::TOP != 0 {
                off |= Dress::TORSO | Dress::UPPER | Dress::FORE;
                keep |= Dress::TORSO | Dress::UPPER | Dress::FORE;
            }
            if bared & Figure::TROUSERS != 0 {
                off |= Dress::THIGH | Dress::SHIN;
                keep |= Dress::THIGH | Dress::SHIN;
            }
            if bared & Figure::BOOTS != 0 {
                off |= Dress::FOOT;
                keep |= Dress::FOOT | Dress::SHIN;
            }
            let k: Ref<cast::Model> = cast.bare(cut, p);
            let u: Ref<cast::Model> = cast.under(cut, p);
            if k.is_null() || u.is_null() { off = 0; } else {
                B.draw_15(&Figure::pick(&k, near), mt, mask, cuts, 0, &Arr::NULL, p.skin.get(), p.under_color.get(), p.skin.get(), hurt, gone, glow, light,
                    hide | !keep & 0x7fff, p.marks() & !255);
                B.draw_15(&Figure::pick(&u, near), mt, mask, 0, 0, &Arr::NULL, p.under_color.get(), Figure::trim(p.under_color.get()), 0, hurt, gone, glow,
                    light, hide | !keep & 0x7fff, 0);
            }
        }
        if old { B.draw_15(&Figure::pick(&b, near), mt, mask, cuts, b.set.get(), looks, if hero { p.skin.get() } else { b.hue(tint_a) },
            if hero { p.under_color.get() } else { b.hue(tint_b) }, if hero { p.ink.get() } else if p.is_null() { 0 } else { p.skin.get() }, hurt, gone, glow,
            light, hide | off, if hero { p.marks() } else { 0 }); }
        if hero && old {
            let u: Ref<cast::Model> = cast.part(&s!("under"), p);
            if !u.is_null() {
                B.draw_15(&Figure::pick(&u, near), mt, mask, 0, 0, &Arr::NULL, p.under_color.get(), Figure::trim(p.under_color.get()), 0, hurt, gone, glow,
                    light, hide, 0);
            }
        }
        if !p.is_null() && mask & 2 != 0 && old {
            let m: Arr<f32> = if hero { mt.clone() } else { Figure::fitted(mt) };
            B.head_set.set(1);
            for k in Figure::st().PARTS.iter() {
                if k.equals(&s!("beard")) && p.beard.get() == 0 { continue; }
                let mut h: Ref<cast::Model> = cast.part(&k, p);
                if k.equals(&s!("hair")) {
                    if !h.is_null() { p.worn.set(h.clone()); } else { h = p.worn.get(); }
                    // the old hair stays until the new one is ready
                }
                if !h.is_null() {
                    B.draw_15(&Figure::pick(&h, near), &m, mask, 0, if k.equals(&s!("beard")) { 1 } else { 0 },
                        &(if k.equals(&s!("beard")) { looks.clone() } else { Arr::NULL }), p.hair_color.get(), p.metal.get(), p.skin.get(), hurt, gone, glow,
                        light, hide, 0);
                }
            }
            if near {
                for i in 0..Dress::st().PIERCE.len() {
                    if p.pierced.get() >> i & 1 != 0 {
                        let h: Ref<cast::Model> = cast.pierce(i, p.ears.get(), !p.female.get());
                        if !h.is_null() {
                            B.draw_15(h.near.peek(), &m, mask, 0, 1, looks, 0xffffff, p.metal.get(), 0, hurt, gone, glow, light, 0, 0);
                        }
                    }
                }
            }
        }
        if !p.is_null() { B.head_set.set(if hero { 1 } else { 2 }); }
        if hat {
            for h in hats.slice() {
                B.draw(cast.get(&cat!("wear_", h)).near.peek(), &(if hero { Figure::shrunk(mt) } else { mt.clone() }), mask, 0, 0, tint_a, tint_b, hurt, gone,
                    glow, light);
            }
        }
        if !lining.is_null() {
            B.draw_15(&Figure::pick(&lining, near), mt, mask, 0, 0, &Arr::NULL, 0x393240, 0x736458, 0, hurt, gone, glow, light, 2_i32 << 20, 0);
        }
        for i in 0..on.len() {
            if !on[i].is_null() {
                let w: Ref<Wear> = worn[i].clone();
                B.draw_15(&Figure::pick(&on[i], near), mt, mask, 0, 0, &Arr::NULL, w.color(), w.trim(), w.glow(), hurt, gone, glow, light,
                    // the new body is rounder at the shoulders, a cloak has to lie further out there
                    (if !old && w.slot.get() == wear::Slot::CLOAK { 18 } else { Figure::over(&w, worn) }) << 20, w.rarity.get().aura());
            }
        }
        B.head_set.set(0);
    }
    /// Clothes lie over each other: trousers at the skin, boots over trousers, tunics over both. Millimetres.
    pub fn over(w: &Ref<Wear>, worn: &Arr<Ref<Wear>>) -> i32 {
        match w.slot.get() {
            wear::Slot::LEGS => { 2 }
            wear::Slot::FEET => { if w.rarity.get().ordinal() > 0 { 7 } else { 5 } }
            wear::Slot::CHEST => { if w.line() == wear::Line::PLATE { 3 } else { 5 } }
            wear::Slot::CLOAK => { 4 }
            _ => { 0 }
        }
    }
    /// Seams of underwear: darker on light cloth, lighter on dark.
    pub fn trim(c: i32) -> i32 {
        let l: i32 = (c >> 16 & 255) * 3 + (c >> 8 & 255) * 6 + (c & 255);
        let k: f64 = if l > 1400 { 0.62 } else { 1. };
        let a: f64 = (if l > 1400 { 0 } else { 70 }) as f64;
        let mut o: i32 = 0;
        for s in (0..24).step_by(8) { o |= (min(255., (c >> s & 255) as f64 * k + a) as i32) << s; }
        o
    }
    /// Hair, beard and jewellery on the new head.
    #[allow(clippy::too_many_arguments)]
    fn locks(B: &Ref<Bodies>, cast: &Ref<Cast>, p: &Ref<Person>, looks: &Arr<i32>, bones: &Arr<f32>, mask: i32, hurt: f32, gone: f32, glow: f32, light: f32, hide: i32,
        near: bool) {
        let man: bool = !p.female.get();
        if p.hair.get() == Avatar::SHORT {
            B.draw_15(&Avatar::short_hair(!man), bones, mask, 0, 0, &Arr::NULL, 0xffffff, p.hair_color.get(), 0, hurt, gone, glow, light, hide, 0);
        } else {
            let mut h: Ref<cast::Model> = cast.part_on(&s!("hair"), p);
            // the old hair stays until the new one is ready
            if !h.is_null() { p.worn_new.set(h.clone()); } else { h = p.worn_new.get(); }
            if !h.is_null() {
                // where the head is not shaved there is hair below the hair, see body.frag
                let full: bool = ![1, 10, 11, 16, 21].contains(&p.hair.get());
                B.draw_15(&Figure::pick(&h, near), bones, mask, 0, 0, &Arr::NULL, p.hair_color.get(), p.metal.get(), p.skin.get(), hurt, gone, glow, light, hide,
                    (full as i32) << 27);
            }
        }
        if p.beard.get() != 0 {
            let h: Ref<cast::Model> = cast.part_on(&s!("beard"), p);
            if !h.is_null() {
                B.draw_15(&Figure::pick(&h, near), bones, mask, 0, 1, looks, p.hair_color.get(), p.metal.get(), p.skin.get(), hurt, gone, glow, light, hide, 0);
            }
        }
        if !near { return; }
        for i in 0..Dress::st().PIERCE.len() {
            if p.pierced.get() >> i & 1 == 0 { continue; }
            let h: Ref<cast::Model> = cast.pierce_on(i, p.ears.get(), man);
            if !h.is_null() { B.draw_15(h.near.peek(), bones, mask, 0, 1, looks, 0xffffff, p.metal.get(), 0, hurt, gone, glow, light, 0, 0); }
        }
    }
    /// Everything this person needs has been sculpted.
    /// new: on the new body.
    pub fn ready(c: &Ref<Cast>, fit: i32, p: &Ref<Person>, worn: &Arr<Ref<Wear>>, new: bool) -> bool {
        let mut ok: bool = fit != 0 || !c.part(&s!("body"), p).is_null();
        if fit == 0 { ok &= !c.part(&s!("under"), p).is_null(); }
        ok &= !c.part(&s!("hair"), p).is_null() & (p.beard.get() == 0 || !c.part(&s!("beard"), p).is_null());
        for i in 0..Dress::st().PIERCE.len() {
            if p.pierced.get() >> i & 1 != 0 { ok &= !c.pierce(i, p.ears.get(), !p.female.get()).is_null(); }
        }
        if new {
            let man: bool = !p.female.get();
            if p.under.get() != 0 { ok &= !c.part_on(&s!("under"), p).is_null(); }
            if p.hair.get() != Avatar::SHORT { ok &= !c.part_on(&s!("hair"), p).is_null(); }
            if p.beard.get() != 0 { ok &= !c.part_on(&s!("beard"), p).is_null(); }
            for i in 0..Dress::st().PIERCE.len() { if p.pierced.get() >> i & 1 != 0 { ok &= !c.pierce_on(i, p.ears.get(), man).is_null(); } }
        }
        for w in worn.iter() {
            if !w.is_null() && w.slot.get() != wear::Slot::SHIELD { ok &= !c.wearable_3(fit, &w, !p.is_null() && !p.female.get()).is_null(); }
        }
        ok
    }
}

