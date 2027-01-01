#[allow(unused_imports)]
use crate::prelude::*;

/// Immediate-mode 2D drawing: rounded panels, text at any size, icons, soft shadows. Coordinates are pixels from the top left, scaled by scale.
#[derive(Default)]
#[repr(C)]
pub struct Ui {
    pub p: Fin<Ref<gpu::Prog>>,
    pub buf: Fin<Ref<gpu::Stream>>,
    pub b: Var<Buf>,
    pub n: Var<i32>,
    pub atlas: Fin<i32>,
    pub ax: Var<i32>,
    pub ay: Var<i32>,
    pub ah: Var<i32>,
    pub glyphs: Fin<Map<i64, Ref<G>>>,
    pub metrics: Fin<Map<i32, ()>>,
    pub probe: Fin<Canvas>,
    pub fonts: Fin<Map<i32, ()>>,
    pub icons: Var<i32>,
    pub picture: Var<i32>,
    pub picture2: Var<i32>,
    pub picture3: Var<i32>,
    /// Stands in for the first picture until the end of this frame.
    pub guest: Var<i32>,
    pub portrait: Var<i32>,
    // A second picture, drawn with chart().
    // A third one, drawn with cave().
    /// A figure with a clear background, drawn with portrait().
    pub w: Var<f32>,
    pub h: Var<f32>,
    pub clip: Fin<Arr<f32>>,
    pub alpha: Var<f32>,
    pub mul: Var<f32>,
    pub family: Fin<Arr<Str>>,
    pub batches: Fin<List<Arr<i32>>>,
    /// Over the alpha of single things: how clearly a whole group is drawn.
    pub veil: Var<f32>,
    pub skin: Var<i32>,
    pub parts: Fin<Map<Str, Arr<f32>>>,
    /// Changes every text before it is drawn, for example to put in the names of keys.
    pub words: Var<Fun<dyn Fn(&Str) -> Str>>,
    /// The illustrated deck has smaller layers than the resizable interface skin.
    pub cards: Var<i32>,
}
impl rt::Obj for Ui {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 123, name: "engine.ui.Ui", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.buf, to);
        rt::cycles::see(&self.b, to);
        rt::cycles::see(&self.glyphs, to);
        rt::cycles::see(&self.metrics, to);
        rt::cycles::see(&self.probe, to);
        rt::cycles::see(&self.fonts, to);
        rt::cycles::see(&self.clip, to);
        rt::cycles::see(&self.family, to);
        rt::cycles::see(&self.batches, to);
        rt::cycles::see(&self.parts, to);
    }
}
#[allow(dead_code)]
impl Ui {
    pub const AS: i32 = 2048;
    // ------------------------------------------------------------------ painted parts, see engine.gfx.Pictures
    pub const SKIN: i32 = 1024;
    pub fn new() -> Ref<Ui> {
        let it = Ref::<Ui>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.p, Gpu::prog(&s!(""), &arr![s!("ui.vert"), s!("ui.frag")]));
        Fin::init(&self.buf, gpu::Stream::new((80 * 16000) as i64));
        self.b.set(self.buf.next());
        self.ax.set(1);
        self.ay.set(1);
        Fin::init(&self.glyphs, Map::new());
        Fin::init(&self.metrics, Map::new());
        Fin::init(&self.probe, Board::new(8, 8).canvas());
        Fin::init(&self.fonts, Map::new());
        Fin::init(&self.clip, arr![0., 0., 1e6, 1e6]);
        self.alpha.set(1.);
        self.mul.set(1.);
        Fin::init(&self.family, Arr::<Str>::new(2));
        Fin::init(&self.batches, List::new());
        self.veil.set(1.);
        Fin::init(&self.parts, Map::new());
        self.words.set(fun!(move |s: &Str| s.clone()));
        Fin::init(&self.atlas, Gpu::tex(glc::GL_R8, Ui::AS, Ui::AS, 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
        Gl::gl_clear_tex_image(self.atlas.get(), 0, glc::GL_RED, glc::GL_UNSIGNED_BYTE, &Default::default());
        let have: Set<Str> = Set::copy(&List::of_arr(&Arr::<Str>::new(0)));
        self.family.set(0, Ui::pick(&have, &arr![s!("Segoe UI Semibold"), s!("Segoe UI"), s!("SansSerif")]));
        self.family.set(1, Ui::pick(&have, &arr![s!("Palatino Linotype"), s!("Constantia"), s!("Georgia"), s!("Serif")]));
        ();
    }
    pub fn pick(h: &Set<Str>, f: &Arr<Str>) -> Str {
        for s in f.slice() {
            if h.contains(s) { return s.clone(); }
        }
        f[f.len() - 1].clone()
    }
    pub fn glyph(&self, face: i32, px: i32, c: u16) -> Ref<G> {
        let k: i64 = (face as i64) << 40 | (px as i64) << 20 | c as i64;
        let g = self.glyphs.get(&k); if !g.is_null() { return g; }
        let (shape, adv) = Ui::font(face).letter(c, px);
        let Some([x0, y0, x1, y1]) = shape.within() else {
            let g = G::new(0., 0., 0., 0., 0, 0, 0, 0, adv); self.glyphs.put_quiet(k, g.clone()); return g;
        };
        let (x, y) = (x0.floor() as i32, y0.floor() as i32);
        let (gw, gh) = (x1.ceil() as i32 - x + 2, y1.ceil() as i32 - y + 2);
        if self.ax.get() + gw >= Ui::AS {
            self.ax.set(1); self.ay.add(self.ah.get() + 1); self.ah.set(0);
        }
        if self.ay.get() + gh >= Ui::AS {
            self.glyphs.clear(); self.ax.set(1); self.ay.set(1); self.ah.set(0);
        }
        let im = Board::new(gw, gh); let q = im.canvas(); q.set_ink(&Ink::rgb(255, 255, 255)); q.translate((1 - x) as f64, (1 - y) as f64); q.fill(&shape);
        let bb = Buf::of_bytes(&im.p.iter().map(|c| (c >> 24) as u8).collect::<Vec<u8>>());
        Gl::gl_pixel_storei(glc::GL_UNPACK_ALIGNMENT, 1);
        Gl::gl_texture_sub_image2_d(self.atlas.get(), 0, self.ax.get(), self.ay.get(), gw, gh, glc::GL_RED, glc::GL_UNSIGNED_BYTE, &bb);
        Gl::gl_pixel_storei(glc::GL_UNPACK_ALIGNMENT, 4);
        let s = Ui::AS as f32; let (ax, ay) = (self.ax.get(), self.ay.get());
        let g = G::new(ax as f32 / s, ay as f32 / s, (ax + gw) as f32 / s, (ay + gh) as f32 / s, gw, gh, x - 1, y - 1, adv);
        self.glyphs.put_quiet(k, g.clone()); self.ax.add(gw + 1); self.ah.set(rt::names::max(self.ah.get(), gh)); g
    }
    /// 0 for most of the text, 1 for titles.
    fn font(face: i32) -> &'static crate::hand::Font {
        static ALL: [std::sync::OnceLock<crate::hand::Font>; 2] = [const { std::sync::OnceLock::new() }; 2];
        ALL[face as usize].get_or_init(|| crate::hand::Font::open(if face == 0 { &["seguisb.ttf", "segoeui.ttf", "arial.ttf"] } else { &["palab.ttf",
            "constanb.ttf", "georgiab.ttf", "timesbd.ttf"] }))
    }
    pub fn abgr(c: i32, a: f32) -> i32 {
        c >> 16 & 255 | c & 0xff00 | (c & 255) << 16 | (((c as u32 >> 24) as i32 as f32 * rt::names::max(0., min(1., a))) as i32) << 24
    }
    /// Starts a frame. s scales every coordinate, so layouts are written for a fixed virtual height.
    pub fn begin(&self, pw: i32, ph: i32, s: f32) {
        self.mul.set(s);
        self.w.set(pw as f32 / s);
        self.h.set(ph as f32 / s);
        self.clip(0., 0., 1e5, 1e5);
        self.alpha.set(self.veil.put(1.));
    }
    pub fn scale(&self) -> f32 { self.mul.get() }
    pub fn clip(&self, x: f32, y: f32, cw: f32, ch: f32) {
        self.clip.set(0, x * self.mul.get());
        self.clip.set(1, y * self.mul.get());
        self.clip.set(2, (x + cw) * self.mul.get());
        self.clip.set(3, (y + ch) * self.mul.get());
    }
    pub fn no_clip(&self) { self.clip(0., 0., 1e5, 1e5); }
    pub fn q(&self, x: f32, y: f32, qw: f32, qh: f32, u0: f32, v0: f32, u1: f32, v1: f32, c0: i32, c1: i32, rad: f32, brd: f32, kind: i32) {
        if self.n.get() >= 16000 { return; }
        self.b.peek().put_float(x).put_float(y).put_float(qw).put_float(qh).put_float(u0).put_float(v0).put_float(u1).put_float(v1).put_int(Ui::abgr(c0,
            self.alpha.get() * self.veil.get())).put_int(Ui::abgr(c1, self.alpha.get() * self.veil.get())).put_float(rad).put_float(brd).put_float(self.clip[0]).put_float(self.clip[1]).put_float(self.clip[2]).put_float(self.clip[3]).put_int(kind).put_int(0).put_int(0).put_int(0);
        self.n.add(1);
    }
    /// Cut brass trim, woven fill and bright corner inlays.
    pub fn trim(&self, x: f32, y: f32, w: f32, h: f32, base: i32, rim: i32, notch: f32) {
        self.q(x * self.mul.get(), y * self.mul.get(), w * self.mul.get(), h * self.mul.get(), 0., 0., 1., 1., base, rim, notch * self.mul.get(),
            self.mul.get(), 16);
    }
    pub fn streak(&self, x: f32, y: f32, dx: f32, dy: f32, radius: f32, color: i32) {
        self.q(x * self.mul.get(), y * self.mul.get(), dx * self.mul.get(), dy * self.mul.get(), 0., 0., 1., 1., color, 0, radius * self.mul.get(), 0., 17);
    }
    pub fn panel(&self, x: f32, y: f32, pw: f32, ph: f32, rad: f32, fill: i32, border: i32, bw: f32) {
        self.q(x * self.mul.get(), y * self.mul.get(), pw * self.mul.get(), ph * self.mul.get(), 0., 0., 1., 1., fill, border, rad * self.mul.get(),
            bw * self.mul.get(), 0);
    }
    /// Is there a painted part of this name?
    pub fn has(&self, part: &Str) -> bool { self.parts.contains_key(part) }
    /// Hands over the painted parts of the interface. Each is kept at the same size inside and drawn in its own proportions.
    pub fn skin(&self, names: &List<Str>, pics: &List<Ref<pictures::Img>>) {
        if self.skin.get() != 0 { Gl::gl_delete_textures(self.skin.get()); }
        self.parts.clear();
        self.skin.set(0);
        if names.is_empty() { return; }
        self.skin.set(Gpu::tex3(glc::GL_TEXTURE_2D_ARRAY, glc::GL_RGBA8, Ui::SKIN, Ui::SKIN, names.size(), 8, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
        Gl::gl_pixel_storei(glc::GL_UNPACK_ALIGNMENT, 4);
        {
            let mut i: i32 = 0;
            while i < names.size() {
                let mut a: Ref<pictures::Img> = pics.get(i);
                self.parts.put_quiet(names.get(i), arr![i as f32, a.w.get() as f32, a.h.get() as f32]);
                let mut s: i32 = Ui::SKIN;
                {
                    let mut m: i32 = 0;
                    while m < 8 {
                        a = Pictures::scale(&a, s, s);
                        let d: Buf = Buf::new(s * s * 4);
                        for c in Ui::bled(&a).iter() { d.put((c >> 16) as i8).put((c >> 8) as i8).put(c as i8).put((c as u32 >> 24) as i32 as i8); }
                        d.flip();
                        Gl::gl_texture_sub_image3_d(self.skin.get(), m, 0, 0, i, s, s, 1, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &d);
                        ();
                        m += 1;
                        s /= 2;
                    }
                }
                i += 1;
            }
        }
        Gl::gl_texture_parameterf(self.skin.get(), glc::GL_TEXTURE_MAX_ANISOTROPY, 8.);
    }
    /// Clear spots beside painted ones take their colour, so that no dark line shows around the part.
    pub fn bled(a: &Ref<pictures::Img>) -> Arr<i32> {
        let o: Arr<i32> = a.p.copy();
        for i in 0..o.len() {
            if (o[i] as u32 >> 24) as i32 == 0 {
                let x: i32 = i % a.w.get();
                let n: Arr<i32> = arr![if x > 0 { i - 1 } else { i }, if x < a.w.get() - 1 { i + 1 } else { i },
                    if i >= a.w.get() { i - a.w.get() } else { i }, if i < o.len() - a.w.get() { i + a.w.get() } else { i }];
                for j in n.iter() {
                    if (a.p[j] as u32 >> 24) as i32 != 0 {
                        o.set(i, a.p[j] & 0xffffff);
                        break;
                    }
                }
            }
        }
        o
    }
    /// Draws a painted part at any size: its corners keep their shape, the sides and the middle stretch. False if there is no such part.
    pub fn part(&self, name: &Str, x: f32, y: f32, pw: f32, ph: f32, tint: i32) -> bool {
        let s: Arr<f32> = self.parts.get(name);
        if s.is_null() { return false; }
        let k: f32 = min(pw / s[1], ph / s[2]);
        let c: f32 = 0.27 * min(s[1], s[2]);
        let cu: f32 = c / s[1];
        let cv: f32 = c / s[2];
        let d: f32 = c * k;
        let X: Arr<f32> = arr![x, x + d, x + pw - d, x + pw];
        let Y: Arr<f32> = arr![y, y + d, y + ph - d, y + ph];
        let U: Arr<f32> = arr![0., cu, 1. - cu, 1.];
        let V: Arr<f32> = arr![0., cv, 1. - cv, 1.];
        for j in 0..3 {
            for i in 0..3 {
                self.skinned(X[i], Y[j], X[i + 1] - X[i], Y[j + 1] - Y[j], U[i], V[j], U[i + 1], V[j + 1], tint, s[0] as i32);
            }
        }
        true
    }
    /// Draws a painted part as it is, only its left share of the width.
    pub fn image(&self, name: &Str, x: f32, y: f32, pw: f32, ph: f32, mut share: f32, tint: i32) -> bool {
        let s: Arr<f32> = self.parts.get(name);
        if s.is_null() { return false; }
        share = rt::names::max(0., min(1., share));
        if share > 0. { self.skinned(x, y, pw * share, ph, 0., 0., share, 1., tint, s[0] as i32); }
        true
    }
    /// Width of a part divided by its height.
    pub fn shape(&self, name: &Str) -> f32 {
        let s: Arr<f32> = self.parts.get(name);
        if s.is_null() { 1. } else { s[1] / s[2] }
    }
    pub fn skinned(&self, x: f32, y: f32, pw: f32, ph: f32, u0: f32, v0: f32, u1: f32, v1: f32, tint: i32, layer: i32) {
        if pw <= 0. || ph <= 0. { return; }
        let was: i32 = self.n.get();
        self.q(x * self.mul.get(), y * self.mul.get(), pw * self.mul.get(), ph * self.mul.get(), u0, v0, u1, v1, tint, 0, 0., 0., 13);
        if self.n.get() > was { self.b.peek().put_int_at(self.b.peek().position() - 12, layer); }
    }
    pub fn rect(&self, x: f32, y: f32, pw: f32, ph: f32, rad: f32, fill: i32) { self.panel(x, y, pw, ph, rad, fill, 0, 0.); }
    pub fn gradient(&self, x: f32, y: f32, pw: f32, ph: f32, rad: f32, top: i32, bottom: i32) {
        self.q(x * self.mul.get(), y * self.mul.get(), pw * self.mul.get(), ph * self.mul.get(), 0., 0., 1., 1., top, bottom, rad * self.mul.get(), 0., 6);
    }
    pub fn shadow(&self, x: f32, y: f32, pw: f32, ph: f32, rad: f32, blur: f32, c: i32) {
        self.q(x * self.mul.get(), y * self.mul.get(), pw * self.mul.get(), ph * self.mul.get(), 0., 0., 1., 1., c, 0, rad * self.mul.get(),
            blur * self.mul.get(), 3);
    }
    pub fn icon(&self, cell: i32, x: f32, y: f32, s: f32, tint: i32) {
        let per: i32 = 32;
        let u: f32 = (cell % per) as f32 / per as f32;
        let v: f32 = (cell / per) as f32 / per as f32;
        let e: f32 = 1. / per as f32;
        self.q(x * self.mul.get(), y * self.mul.get(), s * self.mul.get(), s * self.mul.get(), u, v + e, u + e, v, tint, 0, 0., 0., 2);
    }
    pub fn picture(&self, x: f32, y: f32, pw: f32, ph: f32, rad: f32, u0: f32, v0: f32, u1: f32, v1: f32, tint: i32) {
        self.q(x * self.mul.get(), y * self.mul.get(), pw * self.mul.get(), ph * self.mul.get(), u0, v0, u1, v1, tint, 0, rad * self.mul.get(), 0., 4);
    }
    pub fn cave(&self, x: f32, y: f32, pw: f32, ph: f32, rad: f32, u0: f32, v0: f32, u1: f32, v1: f32, tint: i32) {
        self.q(x * self.mul.get(), y * self.mul.get(), pw * self.mul.get(), ph * self.mul.get(), u0, v0, u1, v1, tint, 0, rad * self.mul.get(), 0., 12);
    }
    pub fn chart(&self, x: f32, y: f32, pw: f32, ph: f32, rad: f32, u0: f32, v0: f32, u1: f32, v1: f32, tint: i32) {
        self.q(x * self.mul.get(), y * self.mul.get(), pw * self.mul.get(), ph * self.mul.get(), u0, v0, u1, v1, tint, 0, rad * self.mul.get(), 0., 8);
    }
    pub fn portrait(&self, x: f32, y: f32, pw: f32, ph: f32, tint: i32) {
        self.q(x * self.mul.get(), y * self.mul.get(), pw * self.mul.get(), ph * self.mul.get(), 0., 1., 1., 0., tint, 0, 0., 0., 9);
    }
    /// Soft light behind an item, power 0 to 1; near 1 with slowly turning rays.
    pub fn glow(&self, x: f32, y: f32, s: f32, rgb: i32, power: f32, time: f64) {
        self.q(x * self.mul.get(), y * self.mul.get(), s * self.mul.get(), s * self.mul.get(), 0., 0., 1., 1., 0xff000000_u32 as i32 | rgb, 0, power,
            (time % 1000.) as f32, 10);
    }
    /// A shine that passes over an icon now and then.
    pub fn shine(&self, cell: i32, x: f32, y: f32, s: f32, rgb: i32, power: f32, time: f64) {
        let per: i32 = 32;
        let u: f32 = (cell % per) as f32 / per as f32;
        let v: f32 = (cell / per) as f32 / per as f32;
        let e: f32 = 1. / per as f32;
        self.q(x * self.mul.get(), y * self.mul.get(), s * self.mul.get(), s * self.mul.get(), u, v + e, u + e, v, 0xff000000_u32 as i32 | rgb, 0, power,
            (time % 1000.) as f32, 11);
    }
    pub fn ring(&self, cx: f32, cy: f32, r: f32, width: f32, share: f32, on: i32, off: i32) {
        self.q((cx - r) * self.mul.get(), (cy - r) * self.mul.get(), r * 2. * self.mul.get(), r * 2. * self.mul.get(), 0., 0., 1., 1., on, off, share,
            width * self.mul.get(), 5);
    }
    /// A soft heart, filled from 0 to 1; line is the outline's share of the half width; metal hearts have a shine that passes over them (shine from -2 to 2).
    pub fn heart(&self, x: f32, y: f32, s: f32, fill: f32, body: i32, outline: i32, line: f32, metal: bool, shine: f32) {
        self.q(x * self.mul.get(), y * self.mul.get(), s * self.mul.get(), s * self.mul.get(), 0., shine, 1., shine, body, outline, rt::names::max(0., min(1.,
            fill)), line + (if metal { 1 } else { 0 }) as f32, 7);
    }
    pub fn width(&self, s: &Str, size: f32, face: i32) -> f32 {
        let mut s = s.clone();
        s = (self.words.peek())(&s);
        let px: i32 = rt::names::max(6, round_f(size * self.mul.get()));
        let mut t: f32 = 0.;
        {
            let mut i: i32 = 0;
            while i < s.len() {
                t += self.glyph(face, px, s.char_at(i)).adv;
                i += 1;
            }
        }
        t / self.mul.get()
    }
    /// Draws text with its baseline at y. align 0 left, .5 centre, 1 right.
    pub fn text(&self, s: &Str, x: f32, y: f32, size: f32, col: i32, align: f32, face: i32) {
        let mut s = s.clone();
        s = (self.words.peek())(&s);
        let px: i32 = rt::names::max(6, round_f(size * self.mul.get()));
        let mut cx: f32 = x * self.mul.get() - (if align == 0. { 0. } else { self.width(&s, size, face) * self.mul.get() * align });
        let by: f32 = round_f(y * self.mul.get()) as f32;
        {
            let mut i: i32 = 0;
            while i < s.len() {
                let g: Ref<G> = self.glyph(face, px, s.char_at(i));
                if g.w > 0 {
                    self.q((round_f(cx) + g.ox) as f32, by + g.oy as f32, g.w as f32, g.h as f32, g.u0, g.v0, g.u1, g.v1, col, 0, 0., 0., 1);
                }
                cx += g.adv;
                i += 1;
            }
        }
    }
    pub fn label(&self, s: &Str, x: f32, y: f32, size: f32, col: i32, align: f32, face: i32) {
        self.text(s, x, y + size * 0.07, size, (col as u32 >> 24) as i32 * 3 / 4 << 24 | 0x101018, align, face);
        self.text(s, x, y, size, col, align, face);
    }
    pub fn wrap(&self, s: &Str, x: f32, mut y: f32, max: f32, size: f32, col: i32, face: i32) -> f32 {
        let mut s = s.clone();
        s = (self.words.peek())(&s);
        let l: Text = Text::new();
        for wd in s.split(&s!(" ")).iter() {
            if l.len() > 0 && self.width(&cat!(l, " ", wd), size, face) > max {
                self.text(&l.to_str(), x, y, size, col, 0., face);
                y += size * 1.35;
                l.set_len(0);
            }
            if l.len() > 0 { l.append(&(' ' as u16)); }
            l.append(&wd);
        }
        if l.len() > 0 {
            self.text(&l.to_str(), x, y, size, col, 0., face);
            y += size * 1.35;
        }
        y
    }
    pub fn card(&self, layer: i32, x: f32, y: f32, w: f32, h: f32, art: f32, foil: i32, full: bool, state: i32) {
        self.q(x * self.mul.get(), y * self.mul.get(), w * self.mul.get(), h * self.mul.get(), layer as f32, state as f32, layer as f32, state as f32, -1,
            foil, if full { self.mul.get() } else { -self.mul.get() }, art, 14);
    }
    pub fn medallion(&self, layer: i32, cx: f32, cy: f32, r: f32, tint: i32) {
        self.q((cx - r) * self.mul.get(), (cy - r) * self.mul.get(), 2. * r * self.mul.get(), 2. * r * self.mul.get(), 0., 0., 1., 1., tint, 0,
            r * self.mul.get(), layer as f32, 15);
    }
    pub fn flush(&self, pw: i32, ph: i32) {
        if self.n.get() > 0 {
            self.p.use_().f(&s!("uSize"), &arr![pw as f64, ph as f64]);
            self.buf.bind(14);
            Gl::gl_bind_texture_unit(0, self.atlas.get());
            if self.icons.get() != 0 { Gl::gl_bind_texture_unit(1, self.icons.get()); }
            let first: i32 = if self.guest.get() != 0 { self.guest.get() } else { self.picture.get() };
            if first != 0 { Gl::gl_bind_texture_unit(2, first); }
            self.guest.set(0);
            if self.picture2.get() != 0 { Gl::gl_bind_texture_unit(3, self.picture2.get()); }
            if self.portrait.get() != 0 { Gl::gl_bind_texture_unit(4, self.portrait.get()); }
            if self.picture3.get() != 0 { Gl::gl_bind_texture_unit(5, self.picture3.get()); }
            if self.skin.get() != 0 { Gl::gl_bind_texture_unit(6, self.skin.get()); }
            if self.cards.get() != 0 { Gl::gl_bind_texture_unit(7, self.cards.get()); }
            Gl::gl_enable(glc::GL_BLEND);
            Gl::gl_blend_func_separate(glc::GL_SRC_ALPHA, glc::GL_ONE_MINUS_SRC_ALPHA, glc::GL_ONE, glc::GL_ONE_MINUS_SRC_ALPHA);
            Gl::gl_disable(glc::GL_DEPTH_TEST);
            Gl::gl_disable(glc::GL_CULL_FACE);
            Gl::gl_draw_arrays(glc::GL_TRIANGLES, 0, self.n.get() * 6);
            Gl::gl_disable(glc::GL_BLEND);
        }
        self.n.set(0);
        self.b.set(self.buf.next());
    }
}

#[derive(Default)]
#[repr(C)]
pub struct G {
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
    pub w: i32,
    pub h: i32,
    pub ox: i32,
    pub oy: i32,
    pub adv: f32,
}
impl rt::Obj for G {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 124, name: "engine.ui.Ui$G", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.u0, &o.u0) && rt::Key::same(&self.v0, &o.v0) && rt::Key::same(&self.u1, &o.u1) && rt::Key::same(&self.v1, &o.v1)
            && rt::Key::same(&self.w, &o.w) && rt::Key::same(&self.h, &o.h) && rt::Key::same(&self.ox, &o.ox) && rt::Key::same(&self.oy, &o.oy)
            && rt::Key::same(&self.adv, &o.adv))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.u0)),
            rt::Key::hash(&self.v0)), rt::Key::hash(&self.u1)), rt::Key::hash(&self.v1)), rt::Key::hash(&self.w)), rt::Key::hash(&self.h)),
            rt::Key::hash(&self.ox)), rt::Key::hash(&self.oy)), rt::Key::hash(&self.adv)))
    }
}
#[allow(dead_code)]
impl G {
    pub fn new(u0: f32, v0: f32, u1: f32, v1: f32, w: i32, h: i32, ox: i32, oy: i32, adv: f32) -> Ref<G> { Ref::new(G { u0, v0, u1, v1, w, h, ox, oy, adv }) }
}

