#[allow(unused_imports)]
use crate::prelude::*;

/// Makes a new hero (looks, name and skills) and shows the choices of every level-up. Both use the same rows of skills.
#[derive(Default)]
#[repr(C)]
pub struct Maker {
    pub m: Fin<Ref<Menu>>,
    pub rnd: Fin<Random>,
    /// The hero being made.
    pub who: Var<Ref<Person>>,
    pub skills: Fin<Arr<i32>>,
    pub tab: Var<i32>,
    /// Shows the travelling clothes while shaping the body.
    pub outfit: Var<bool>,
    pub clothes: Var<Arr<Ref<Wear>>>,
    pub before: Var<Ref<Person>>,
    /// The hero of a running game only changes looks.
    pub editing: Var<bool>,
    pub old: Var<Ref<Person>>,
    /// Level-up: the page (0 what grows, 1 which card) and what was picked.
    pub page: Var<i32>,
    pub gauge: Var<i32>,
    pub card: Var<i32>,
    pub turned: Var<f64>,
    pub mix: Var<Str>,
    pub mix_kind: Var<i32>,
    pub mixed: Var<i32>,
    pub hsv: Fin<Arr<f32>>,
    pub mix_to: Var<Fun<dyn Fn(i32)>>,
    pub cloth: Var<i32>,
    /// Where on the body the page with the tattoos works, see Person.SPOTS.
    pub spot: Var<i32>,
    /// Woman or man. Each remembers its beard, lashes, paint, lips and brows, so trying the other one out loses nothing.
    pub kept: Fin<Arr<Arr<i32>>>,
    pub talk: Var<f64>,
}
impl rt::Obj for Maker {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 299, name: "hp.Maker", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.m, to);
        rt::cycles::see(&self.rnd, to);
        rt::cycles::see(&self.who, to);
        rt::cycles::see(&self.skills, to);
        rt::cycles::see(&self.clothes, to);
        rt::cycles::see(&self.before, to);
        rt::cycles::see(&self.old, to);
        rt::cycles::see(&self.hsv, to);
        rt::cycles::see(&self.kept, to);
    }
}
/// What all of `Maker` share.
#[derive(Default)]
pub struct MakerStatics {
    pub TABS: Fin<Arr<Str>>,
    pub GAUGES: Fin<Arr<Str>>,
    pub USES: Fin<Arr<Str>>,
    pub TINTS: Fin<Arr<i32>>,
    // ------------------------------------------------------------ colours: a row to pick from at once, and a page with many more and one to mix
    pub MORE: Fin<Arr<Arr<i32>>>,
    // ------------------------------------------------------------ character presets
    pub CLOTHES: Fin<Arr<Str>>,
    pub DYES: Fin<Arr<Arr<i32>>>,
    pub PRESETS: Fin<Arr<Ref<Preset>>>,
    pub PRESET_NAMES: Fin<Arr<Str>>,
    /// What the picture shows while a part is being changed: metres of the body in view and the height of its middle. Never so close that the rest is lost
    /// from sight.
    pub VIEWS: Fin<Map<Str, Arr<f64>>>,
    /// Whole bodies to start from: build, muscle, shoulders, back, chest, belly muscles, hips, butt, breasts, arms, biceps, triceps, forearms, thighs, calves.
    pub SHAPES: Fin<Arr<Str>>,
    pub SHAPE: Fin<Arr<Arr<f64>>>,
    pub PRONOUNS: Fin<Arr<Str>>,
    pub IDENTITIES: Fin<Arr<Str>>,
}
static MAKER_STATICS: rt::shared::Statics<MakerStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Maker {
    pub const BODY: i32 = 0;
    pub const LIMBS: i32 = 1;
    pub const HEAD: i32 = 2;
    pub const JAW: i32 = 3;
    pub const SIGHT: i32 = 4;
    pub const FACE: i32 = 5;
    pub const EYES: i32 = 6;
    pub const HAIR: i32 = 7;
    pub const MARKS: i32 = 8;
    pub const TATTOOS: i32 = 9;
    pub const IDENTITY: i32 = 10;
    pub const POINTS: i32 = 11;
    pub const SKIN: i32 = 0;
    pub const STRANDS: i32 = 1;
    pub const IRIS: i32 = 2;
    pub const LIP: i32 = 3;
    pub const SHADOW: i32 = 4;
    pub const INK: i32 = 5;
    pub const METAL: i32 = 6;
    pub const CLOTH: i32 = 7;
    #[inline]
    pub fn st() -> &'static MakerStatics { MAKER_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MakerStatics) {
        Fin::init(&st.TABS, arr![s!("Body"), s!("Limbs"), s!("Head"), s!("Cheeks"), s!("Eyes"), s!("Nose"), s!("Make-up"), s!("Hair"), s!("Body art"),
            s!("Tattoos"), s!("Identity"), s!("Skills")]);
        Fin::init(&st.GAUGES, arr![s!("Health"), s!("Stamina"), s!("Magic power")]);
        Fin::init(&st.USES, arr![s!("Add half a heart to your maximum health."), s!("For running, climbing, gliding, dodging and every swing."),
            s!("What spells are cast with.")]);
        Fin::init(&st.TINTS, arr![0xfff4606e_u32 as i32, 0xff8ee04e_u32 as i32, 0xff5aa8ff_u32 as i32]);
        Fin::init(&st.MORE, arr![arr![0xfbe8dc, 0xf9dfcc, 0xf6d3b8, 0xf0c4a2, 0xe8b592, 0xe0a87e, 0xd89c72, 0xcc8e64, 0xc08058, 0xae714c, 0x9c6240, 0x8a5638,
            0x7a4a30, 0x68402a, 0x573424, 0x46291c, 0x362016, 0x281812, 0xf4eeee, 0xe9dfe2, 0xdcd4dc, 0xcfcad4, 0xb9b4c2, 0x9c98a8, 0xb8c0a0, 0x9fb084,
            0x7f9a72, 0x9ab0c8, 0x7f9cc4, 0x8f88c4, 0xb09ad0, 0xd8a0b0, 0xc07078, 0x9a4650, 0x5a5a68, 0x34343e], arr![0x0e0c12, 0x1a1620, 0x2c2430, 0x1c2436,
            0x2a1626, 0x301418, 0x33241c, 0x4a3224, 0x5e3c28, 0x7a5230, 0x966838, 0xa8502c, 0xc4622c, 0xd87a34, 0xc89a4a, 0xdcb464, 0xe8d8a8, 0xf2ead0,
            0xe8e6ec, 0xc4c8d2, 0x8a8f9c, 0x5c6070, 0x3c404c, 0xf8f6fa, 0x5c0f1a, 0x8a1626, 0xb8343c, 0xdc4a48, 0x8c1c4c, 0xb82c74, 0xe07a9c, 0xf2b0c4,
            0x3a1450, 0x5a2480, 0x7a4aa0, 0xa884d0, 0x141c58, 0x24409c, 0x3a6aa8, 0x5aa0d8, 0x9cd0ec, 0x0c4a52, 0x14806f, 0x3a8a6a, 0x0e3a24, 0x5a9a3a,
            0xa4c848, 0xe0d040], arr![0x2fa7b8, 0x4a7ac0, 0x7ab4e8, 0xa8d4f0, 0x24489c, 0x1c8a84, 0x6a8a3a, 0x3aa060, 0x8cc84a, 0x5a6a3c, 0x8a5a34, 0x5c3a22,
            0xb87a2c, 0xe0a020, 0xf4cc3c, 0xe87820, 0xb83a44, 0xe01c28, 0x7a0c18, 0xd84a8c, 0xf49cc0, 0x7a5ab0, 0xa060e0, 0x4a2090, 0x9aa8b8, 0xd4dce4,
            0xf6f8fc, 0x5c6470, 0x2c2c34, 0x08080c], arr![0, 0xe8a090, 0xe07a78, 0xd05a60, 0xc4454f, 0xb02030, 0x9c2436, 0x7a1020, 0x560c18, 0x36080e,
            0x1a080c, 0x0c0a10, 0xc8684a, 0xa04428, 0x6c2c1c, 0xe890a8, 0xd84a80, 0xa81c5c, 0x7a2440, 0x5a3458, 0x4a1a5c, 0x2c1040, 0x202c5c, 0x1c4c50],
            arr![0xd4525a, 0x8f4a86, 0xd89a3c, 0x3f8c98, 0x3c2c38, 0xe08aa0, 0x0e0c10, 0x24202c, 0x4a4a58, 0x8c8c98, 0xe4e4ec, 0x4a0c14, 0x8a1420, 0xc42030,
            0x5c1440, 0xa02c70, 0x38145c, 0x6a34a4, 0xa880dc, 0x142c6c, 0x2c60b8, 0x70b0e0, 0x0c4a40, 0x2c8a50, 0x8cb844, 0xf0d060, 0xc06820, 0x7a4424],
            arr![0x1c2a4a, 0x2a2024, 0x8a1c24, 0x1c6a5a, 0xc8f0ff, 0xc88a28, 0x08080c, 0x3a3a44, 0x5a0c14, 0xc42030, 0x401458, 0x7a34b0, 0x14408c, 0x2c8ac8,
            0x0e4a30, 0x4a9a40, 0xd8629a, 0xf4f0ec], arr![0xf0c050, 0xd8dee8, 0xc8784a, 0x3a3640, 0x14121a, 0xf4d4c0, 0x8c94a4, 0x5a1c28, 0x4a2c6c, 0x2c5a74],
            arr![0xe8e0cc, 0x4a5a70, 0x8a3038, 0x2f7a6a, 0x3a3440, 0xc89a48, 0x7a5a8a, 0xd88a8a, 0x121016, 0x3c0c16, 0x2c1444, 0xf4f2f0, 0x6c7078, 0x1c3c6c,
            0x4c6c34, 0xc05028]]);
        Fin::init(&st.CLOTHES, arr![s!("Traveller"), s!("Midnight"), s!("Blood"), s!("Violet"), s!("Ash"), s!("Neon"), s!("Royal"), s!("Forest")]);
        Fin::init(&st.DYES, arr![arr![0x2f8a94, 0x5e4c3e, 0xa83a32], arr![0x1a1820, 0x121016, 0x0e0c12], arr![0x5a0e18, 0x16121a, 0x1a0c10], arr![0x34184e,
            0x18141e, 0x4a1a5c], arr![0x6a6a74, 0x2c2c34, 0x3c3a44], arr![0x123447, 0x121629, 0x15cfce], arr![0x324779, 0x573c2e, 0x922638], arr![0x385537,
            0x493125, 0x637044]]);
        Fin::init(&st.PRESETS, arr![Preset::new(&s!("Raven"), &Styling::new(15, 13, 0x1a080c), &Styling::new(7, 7, 0), 0xe9dfe2, 0x0e0c12, 0x9aa8b8, 4,
            0x0e0c10, 0, 7, 7, 0x08080c, 0b000100001, 0x8c94a4, 3, 1), Preset::new(&s!("Vampire"), &Styling::new(2, 13, 0x7a1020), &Styling::new(2, 7,
            0x7a1020), 0xf4eeee, 0x301418, 0xe01c28, 3, 0x4a0c14, 0, 0, 10, 0x5a0c14, 0b000000100, 0xf0c050, 5, 2), Preset::new(&s!("Witch"), &Styling::new(9,
            13, 0x2c1040), &Styling::new(15, 7, 0), 0xcfcad4, 0x3a1450, 0xa060e0, 3, 0x38145c, 0, 8, 9, 0x401458, 0b001100001, 0x8c94a4, 7, 3),
            Preset::new(&s!("Punk"), &Styling::new(16, 13, 0x0c0a10), &Styling::new(10, 7, 0), 0xf0c4a2, 0xb82c74, 0x8cc84a, 4, 0x24202c, 0, 10, 8, 0x08080c,
            0b110101010, 0xd8dee8, 4, 1), Preset::new(&s!("Cyberpunk"), &Styling::new(16, 14, 0x8c1c4c), &Styling::new(5, 11, 0), 0x7a4a30, 0x1be1e2, 0xf642bc,
            4, 0xa02c70, 0, 2, 5, 0x33faff, 0b1100001001, 0xd8dee8, 4, 5), Preset::new(&s!("Medieval"), &Styling::new(3, 3, 0xa04428), &Styling::new(19, 0, 0),
            0xe0a87e, 0x966838, 0x4a7ac0, 1, 0x7a4424, 4, 0, 0, 0x5a0c14, 0b000000100, 0xf0c050, 3, 6), Preset::new(&s!("Modern"), &Styling::new(6, 5,
            0xe07a78), &Styling::new(1, 0, 0), 0x9c6240, 0x2c2430, 0x8a5a34, 2, 0x5a3458, 0, 0, 0, 0x1c2a4a, 0b000000001, 0xd8dee8, 1, 4),
            Preset::new(&s!("Ranger"), &Styling::new(0, 2, 0), &Styling::new(18, 1, 0), 0xcc8e64, 0xa8502c, 0x6a8a3a, 0, 0x4c6c34, 10, 1, 4, 0x0e4a30,
            0b000000010, 0xc8784a, 6, 7)]);
        Fin::init(&st.PRESET_NAMES, List::of_arr(&Maker::st().PRESETS).map(|a0: &Ref<Preset>| a0.name.clone()).to_arr());
        Fin::init(&st.VIEWS, Map::new());
        {
            Maker::view(1.30, 1.22, &arr![s!("Shoulders"), s!("Back"), s!("Chest"), s!("Abs"), s!("Waist"), s!("Belly"), s!("Rib cage")]);
            Maker::view(1.15, 1.18, &arr![s!("Arms"), s!("Biceps"), s!("Triceps"), s!("Forearms"), s!("Hands")]);
            Maker::view(0.95, 1.46, &arr![s!("Neck")]);
            Maker::view(1.45, 0.84, &arr![s!("Hips"), s!("Butt")]);
            Maker::view(1.35, 0.56, &arr![s!("Thighs"), s!("Calves"), s!("Leg length")]);
            Maker::view(1.05, 0.36, &arr![s!("Feet")]);
            Maker::view(0.46, 1.60, &arr![s!("Brow ridge"), s!("Brow height"), s!("Brow slope"), s!("Brow spacing"), s!("Brow thickness"), s!("Brow arch"),
                s!("Eye size"), s!("Eye slant"), s!("Eye spacing"), s!("Eye height"), s!("Eye depth"), s!("Eye width"), s!("Eye opening"), s!("Eyelids"),
                s!("Inner corners"), s!("Outer corners"), s!("Under the eyes"), s!("Brow bone"), s!("Eye paint"), s!("Bridge width"), s!("Nose bridge")]);
            Maker::view(0.46, 1.565, &arr![s!("Nose size"), s!("Nose length"), s!("Nose height"), s!("Nose tip"), s!("Nose curve"), s!("Nostrils"),
                s!("Nostril height"), s!("Tip width"), s!("Tip depth"), s!("Freckles"), s!("Cheeks"), s!("Cheekbones"), s!("Cheek height"),
                s!("Cheek hollows")]);
            Maker::view(0.46, 1.535, &arr![s!("Mouth height"), s!("Mouth width"), s!("Lips"), s!("Upper lip"), s!("Lower lip"), s!("Mouth corners"),
                s!("Mouth depth"), s!("Cupid's bow"), s!("Smile lines"), s!("Jaw width"), s!("Jaw edge"), s!("Jaw height"), s!("Chin size"), s!("Chin tip"),
                s!("Chin height"), s!("Chin depth"), s!("Chin cleft"), s!("Under the chin")]);
        }
        Fin::init(&st.SHAPES, arr![s!("Slender"), s!("Athletic"), s!("Powerful"), s!("Soft"), s!("Heavy")]);
        Fin::init(&st.SHAPE, arr![arr![-0.8, -0.4, -0.3, -0.4, -0.3, 0., -0.3, -0.4, -0.5, -0.6, -0.4, -0.4, -0.4, -0.5, -0.3], arr![-0.2, 0.5, 0.3, 0.3, 0.3,
            0.6, 0., 0.2, -0.1, 0.1, 0.4, 0.3, 0.2, 0.2, 0.3], arr![0.5, 1., 0.9, 0.9, 0.9, 0.7, 0.1, 0.4, 0.1, 0.8, 0.9, 0.9, 0.8, 0.7, 0.7], arr![0.35, -0.7,
            -0.2, -0.2, 0., -0.8, 0.5, 0.6, 0.6, 0.1, -0.5, -0.3, -0.3, 0.5, 0.1], arr![1., -0.4, 0.5, 0.4, 0.5, -1., 0.7, 0.7, 0.8, 0.7, -0.1, 0., 0.2, 0.8,
            0.5]]);
        Fin::init(&st.PRONOUNS, arr![s!("She/her"), s!("He/him"), s!("They/them"), s!("She/they"), s!("He/they"), s!("Any pronouns")]);
        Fin::init(&st.IDENTITIES, arr![s!("Lesbian"), s!("Gay"), s!("Bisexual"), s!("Transgender"), s!("Queer"), s!("Questioning"), s!("Intersex"),
            s!("Asexual"), s!("Pansexual"), s!("Nonbinary"), s!("Aromantic"), s!("Straight")]);
    }
    pub fn new(m: &Ref<Menu>) -> Ref<Maker> {
        let it = Ref::<Maker>::alloc(); it.construct(m); it
    }
    pub fn construct(&self, m: &Ref<Menu>) {
        Fin::init(&self.rnd, Random::fresh());
        Fin::init(&self.skills, Arr::<i32>::new(Skill::st().ALL.len()));
        self.gauge.set(-1);
        self.card.set(-1);
        Fin::init(&self.hsv, Arr::<f32>::new(3));
        Fin::init(&self.kept, Arr::<Arr<i32>>::new(2));
        Fin::init(&self.m, m.clone());
    }
    pub fn color(&self, label: &Str, kind: i32, first: &Arr<i32>, now: i32, to: &Fun<dyn Fn(i32)>, x: f32, y: f32, w: f32) {
        let n: i32 = min(10, first.len());
        let row: Arr<i32> = first.copy_of(n);
        let mut there: bool = false;
        for c in row.iter() { there |= c == now; }
        if !there { row.set(n - 1, now); }
        let v: i32 = self.m.swatches(label, &row, now, x, y, w - 104.);
        if v != now { (to)(v); }
        let o: bool = self.m.over(x + w - 88., y, 88., 34.);
        self.u().panel(x + w - 88., y, 88., 34., 9., if o { 0xd0263238_u32 as i32 } else { 0xc0182026_u32 as i32 },
            if o { Hud::GOLD } else { 0x80d9b468_u32 as i32 }, 1.3);
        self.u().text(&s!("More"), x + w - 44., y + 23., 16., if o { Hud::GOLD } else { Hud::CREAM }, 0.5, 0);
        if self.m.pressed(&cat!(label, " more"), x + w - 88., y, 88., 34.) {
            self.mix.set(label.clone());
            self.mix_kind.set(kind);
            self.mix_to.set(to.clone());
            self.mixed.set(now);
            self.split(now);
        }
    }
    pub fn split(&self, c: i32) {
        let r: f32 = (c >> 16 & 255) as f32 / 255.;
        let g: f32 = (c >> 8 & 255) as f32 / 255.;
        let b: f32 = (c & 255) as f32 / 255.;
        let hi: f32 = max(r, max(g, b));
        let lo: f32 = min(r, min(g, b));
        let d: f32 = hi - lo;
        self.hsv.set(2, hi);
        self.hsv.set(1, if hi == 0. { 0. } else { d / hi });
        if d > 0. {
            self.hsv.set(0, (if hi == r { (g - b) / d + 6. } else if hi == g { (b - r) / d + 2. } else { (r - g) / d + 4. }) % 6. / 6.);
        }
    }
    pub fn join(h: f32, s: f32, v: f32) -> i32 {
        let mut c: i32 = 0;
        for k in 0_i32..3 {
            let t: f32 = max(0., min(1., ((h * 6. + arr![0., 4., 2.][k]) % 6. - 3.).abs() - 1.));
            c = c << 8 | round_f(v * (1. - s + s * t) * 255.);
        }
        c
    }
    pub fn mixer(&self, x: f32, mut y: f32, w: f32) {
        let u: Ref<Ui> = self.u();
        let all: Arr<i32> = Maker::st().MORE[self.mix_kind.get()].clone();
        let per: i32 = 12;
        let d: f32 = w / per as f32;
        let r: f32 = d - 12.;
        u.text(&self.mix.get(), x, y + 22., 26., Hud::GOLD, 0., 1);
        y += 48.;
        for i in 0..all.len() {
            let q: f32 = x + (i % per) as f32 * d;
            let p: f32 = y + (i / per) as f32 * (d - 4.);
            let on: bool = all[i] == self.mixed.get();
            let h: bool = self.m.over(q, p, d, d - 4.);
            u.panel(q + 4., p, r, r, r / 2., if all[i] == 0 { 0xff182026_u32 as i32 } else { 0xff000000_u32 as i32 | all[i] },
                if on { Hud::TEAL } else if h { Hud::CREAM } else { 0x60f4ead2 }, if on { 3.5 } else { 1.5 });
            if all[i] == 0 { u.rect(q + 14., p + r / 2. - 1.5, r - 20., 3., 1.5, Hud::DIM); }
            if self.m.pressed(&cat!(self.mix.get(), " shade ", i), q, p, d, d - 4.) {
                self.mixed.set(all[i]);
                self.split(self.mixed.get());
                (self.mix_to.peek())(self.mixed.get());
            }
        }
        y += ((all.len() + per - 1) / per) as f32 * (d - 4.) + 22.;
        u.text(&s!("Mix your own"), x, y + 20., 21., Hud::GOLD, 0., 0);
        y += 38.;
        let was: Arr<f32> = self.hsv.copy();
        let bx: f32 = x + w * 0.36;
        let bw: f32 = w * 0.50;
        let name: Arr<Str> = arr![s!("Hue"), s!("Strength"), s!("Brightness")];
        for k in 0..3 {
            self.hsv.set(k, self.m.slider(&name[k].clone(), self.hsv[k], 0., 1., &s!(""), x, y, w));
            for i in 0..48 {
                let t: f32 = (i as f32 + 0.5) / 48.;
                u.rect(bx + bw * i as f32 / 48., y + 32., bw / 48. + 1., 9., 0., 0xff000000_u32 as i32 | (if k == 0 { Maker::join(t, 0.85,
                    0.95) } else if k == 1 { Maker::join(self.hsv[0], t, max(0.3, self.hsv[2])) } else { Maker::join(self.hsv[0], self.hsv[1], t) }));
            }
            y += 56.;
        }
        if !Arr::same_all(&was, &self.hsv) {
            self.mixed.set(max(1, Maker::join(self.hsv[0], self.hsv[1], self.hsv[2])));
            (self.mix_to.peek())(self.mixed.get());
        }
        u.panel(x + w - 84., y - 168. + 18., 76., 118., 12., if self.mixed.get() == 0 { 0xff182026_u32 as i32 } else { 0xff000000_u32 as i32 | self.mixed.get() }, Hud::GOLD, 1.5);
        if self.m.button(&s!("Done with colours"), x, y + 10., 230., 48., true) { self.mix.set(Str::NULL); }
    }
    pub fn presets(&self, x: f32, y: f32, w: f32) {
        let mut active: i32 = -1;
        for i in 0..Maker::st().PRESETS.len() {
            let p: Ref<Preset> = Maker::st().PRESETS[i].clone();
            if (self.editing.get() || self.cloth.get() == p.outfit) && p.matches(self.who.peek()) {
                active = i;
                break;
            }
        }
        let choice: i32 = self.m.grid(&s!("Character presets"), &Maker::st().PRESET_NAMES, active, false, 4, x, y, w);
        if choice == active { return; }
        let preset: Ref<Preset> = Maker::st().PRESETS[choice].clone();
        preset.apply(self.who.peek());
        if !self.editing.get() {
            self.cloth.set(preset.outfit);
            self.dye(self.clothes.peek());
        }
        self.g().player.peek().a.feel(self.who.peek().rest(), 1.6);
    }
    /// Colours the travelling clothes of a hero that starts out.
    pub fn dye(&self, w: &Arr<Ref<Wear>>) {
        if self.editing.get() || w.is_null() { return; }
        let s: Arr<wear::Slot> = arr![wear::Slot::CHEST, wear::Slot::LEGS, wear::Slot::CLOAK];
        for i in 0..3 {
            let k: i32 = s[i].ordinal();
            if w[k].is_null() { continue; }
            w.set(k, w[k].copy());
            w[k].dye.set(Maker::st().DYES[self.cloth.get()][i]);
        }
    }
    pub fn g(&self) -> Ref<Game> { self.m.game() }
    pub fn u(&self) -> Ref<Ui> { self.m.ui() }
    // ------------------------------------------------------------ a new hero
    pub fn begin(&self) {
        if self.who.peek().is_null() {
            self.cloth.set(0);
            self.who.set(Person::random(&self.rnd));
            self.speak();
            self.skills.fill(Skill::LOW);
            self.tab.set(0);
        }
        let a: Ref<Actor> = self.g().player.peek().a.clone();
        self.clothes.set(a.worn.copy());
        self.dye(self.clothes.peek());
        self.mix.set(Str::NULL);
        self.outfit.set(false);
        self.kept.set(0, self.kept.put(1, Arr::NULL));
        self.m.near(false);
    }
    /// New looks for the hero of this world: everything but the skills.
    pub fn change(&self) {
        self.old.set(self.g().player.peek().a.person.get());
        self.who.set(self.old.peek().copy());
        self.before.set(Ref::NULL);
        self.tab.set(0);
        self.editing.set(true);
        self.begin();
        self.m.screen.set(Menu::HERO);
    }
    /// Back to the character page, with or without the changes.
    pub fn keep(&self, yes: bool) {
        if !self.editing.get() { return; }
        self.dress();
        if yes && self.who.peek().name.peek().is_blank() { self.who.peek().name.set(self.old.peek().name.get()); }
        if yes { self.who.peek().name.set(self.who.peek().name.peek().trim()); }
        self.g().player.peek().a.looks(&(if yes { self.who.get() } else { self.old.get() }));
        self.g().player.peek().limits();
        self.who.set(Ref::NULL);
        self.old.set(Ref::NULL);
        self.editing.set(false);
        self.m.near(false);
        self.m.screen.set(Menu::SHEET);
    }
    pub fn left(&self) -> i32 {
        let mut n: i32 = Skill::POINTS;
        for v in self.skills.iter() { n -= v - Skill::LOW; }
        n
    }
    pub fn view(tall: f64, mid: f64, l: &Arr<Str>) {
        for s in l.slice() { Maker::st().VIEWS.put_quiet(s.clone(), arr![tall, mid]); }
    }
    /// The picture goes to where something was changed.
    pub fn see(&self, label: &Str) {
        let v: Arr<f64> = Maker::st().VIEWS.get(label);
        if !v.is_null() { self.m.aim(v[0], v[1]); }
    }
    pub fn hero(&self, W: f32, H: f32) {
        let u: Ref<Ui> = self.u();
        let w: f32 = 1500.;
        let h: f32 = 940.;
        let x: f32 = W / 2. - w / 2.;
        let y: f32 = H / 2. - h / 2.;
        self.m.frame(x, y, w, h, &(if self.editing.get() { s!("New looks") } else { s!("Who are you?") }));
        if self.who.peek().is_null() { self.begin(); }
        let a: Ref<Actor> = self.g().player.peek().a.clone();
        let bare: bool = (self.tab.get() == Maker::MARKS || self.tab.get() == Maker::TATTOOS || self.tab.get() <= Maker::LIMBS) && !self.outfit.get();
        {
            let mut i: i32 = 0;
            while i < a.worn.len() {
                a.worn.set(i, if bare { Ref::NULL } else { self.clothes.peek()[i].clone() });
                i += 1;
            }
        }
        if self.tab.get() == Maker::TATTOOS && self.covered() {
            // without the vest, as long as somebody looks for a place for a picture
            let q: Ref<Person> = self.who.peek().copy();
            q.under.set(1);
            a.looks(&q);
        } else { a.looks(self.who.peek()); }
        self.m.figure(x + 50., y + 96., 470., 650.);
        self.who.peek().name.set(self.m.edit(&s!("Your name"), &self.who.peek().name.get(), 2, x + 50., y + 792., 300., 16));
        if self.m.button(&s!("Surprise me"), x + 364., y + 792., 156., 48., true) {
            let previous: Ref<Person> = self.who.get();
            let n: Str = self.who.peek().name.get();
            self.who.set(Person::random(&self.rnd));
            self.who.peek().pronouns.set(previous.pronouns.get());
            self.who.peek().identity.set(previous.identity.get());
            self.speak();
            if !n.is_blank() && !self.before.peek().is_null() { self.who.peek().name.set(n.clone()); }
            self.before.set(self.who.get());
        }
        let tabs: i32 = if self.editing.get() { Maker::POINTS } else { Maker::st().TABS.len() };
        let rx: f32 = x + 570.;
        let rw: f32 = w - 620.;
        let tw: f32 = (rw - ((tabs - 1) * 8) as f32) / tabs as f32;
        for i in 0..tabs {
            let q: f32 = rx + i as f32 * (tw + 8.);
            let on: bool = self.tab.get() == i;
            let o: bool = self.m.over(q, y + 96., tw, 44.);
            u.panel(q, y + 96., tw, 44., 11., if on { 0xf0305058_u32 as i32 } else if o { 0xd0263238_u32 as i32 } else { 0xc0182026_u32 as i32 },
                if on { Hud::TEAL } else { 0x50d9b468 }, if on { 2.2 } else { 1. });
            u.text(&Maker::st().TABS[i].clone(), q + tw / 2., y + 124., min(18., 18. * (tw - 10.) / u.width(&Maker::st().TABS[i].clone(), 18., 0)),
                if on { Hud::TEAL } else { Hud::CREAM }, 0.5, 0);
            if self.m.pressed(&cat!("Tab ", Maker::st().TABS[i].clone()), q, y + 96., tw, 44.) {
                self.tab.set(i);
                self.mix.set(Str::NULL);
                self.m.near(i >= Maker::HEAD && i <= Maker::HAIR);
                if i == Maker::TATTOOS { self.turn(); } else if i == Maker::HAIR { self.m.aim(0.80, 1.58); } else if i == Maker::LIMBS { self.m.aim(1.9, 0.95); }
            }
        }
        let cy: f32 = y + 176.;
        if !self.mix.peek().is_null() { self.mixer(rx, cy, rw); } else {
            match self.tab.get() {
                Maker::BODY => { self.body(rx, cy, rw); }
                Maker::LIMBS => { self.limbs(rx, cy, rw); }
                Maker::HEAD => { self.head(rx, cy, rw); }
                Maker::JAW => { self.part(&Person::st().JAW, rx, cy, rw); }
                Maker::SIGHT => { self.sight(rx, cy, rw); }
                Maker::FACE => { self.part(&Person::st().FEATURES, rx, cy, rw); }
                Maker::EYES => { self.face(rx, cy, rw); }
                Maker::HAIR => { self.hair(rx, cy, rw); }
                Maker::MARKS => { self.marks(rx, cy, rw); }
                Maker::TATTOOS => { self.tattoos(rx, cy, rw); }
                Maker::IDENTITY => { self.identity(rx, cy, rw); }
                _ => { self.points(rx, cy, rw); }
            }
        }
        if self.editing.get() {
            if self.m.button(&s!("Leave it"), rx, y + h - 90., 200., 56., true) { self.keep(false); } else if self.m.button(&s!("Done"), x + w - 330., y
                + h - 90., 280., 56., !self.who.peek().name.peek().is_blank()) { self.keep(true); }
            return;
        }
        let left: i32 = self.left();
        let named: bool = !self.who.peek().name.peek().is_blank();
        let hint: Str = if !named { s!("Your hero needs a name.") } else if left > 0 {
            if self.tab.get() == Maker::POINTS { s!("Spend every point to begin.") } else {
                cat!(left, if left == 1 { s!(" skill point is") } else { s!(" skill points are") }, " still waiting on the last page.")
            }
        } else { s!("Ready. Your looks and skills belong to this world alone.") };
        u.text(&hint, rx, y + h - 112., 18., if named && left == 0 { Hud::TEAL } else { Hud::DIM }, 0., 0);
        if self.m.button(&s!("Back"), rx, y + h - 90., 200., 56., true) {
            self.dress();
            self.m.screen.set(Menu::NEW);
            return;
        }
        if left > 0 && named {
            if self.m.button(&s!("Choose skills"), x + w - 330., y + h - 90., 280., 56., self.tab.get() != Maker::POINTS) {
                self.tab.set(Maker::POINTS);
                self.m.near(false);
            }
        } else if self.m.button(&s!("Begin"), x + w - 330., y + h - 90., 280., 56., named) {
            self.dress();
            self.who.peek().name.set(self.who.peek().name.peek().trim());
            self.m.create();
            self.born();
        }
    }
    pub fn dress(&self) {
        let a: Ref<Actor> = self.g().player.peek().a.clone();
        if !self.clothes.peek().is_null() { self.clothes.get().copy_to(0, &a.worn, 0, self.clothes.peek().len()); }
    }
    /// Gives the hero of the world that was just opened these looks and skills.
    pub fn born(&self) {
        let p: Ref<Player> = self.g().player.get();
        p.a.looks(self.who.peek());
        self.dye(&p.a.worn);
        self.skills.copy_to(0, &p.born, 0, self.skills.len());
        p.limits();
        p.a.set_hp(p.a.max());
        p.mana.set(p.max_mana());
        self.who.set(Ref::NULL);
        self.before.set(Ref::NULL);
    }
    pub fn part_7(&self, label: &Str, v: f64, low: &Str, high: &Str, x: f32, y: f32, w: f32) -> f64 {
        let track: f32 = if w < 500. { w - 36. } else { w };
        // Leave room for the value beside half-width sliders.
        let r: f32 = self.m.slider(label, v as f32, -1., 1., &s!(""), x, y, track);
        if (r as f64 - v).abs() > 1e-4 { self.see(label); }
        self.u().text(&(if (r as f64) < -0.33 { low.clone() } else if r as f64 > 0.33 { high.clone() } else { s!("middling") }), x + w, y + 24., 17.,
            Hud::GOLD, 1., 0);
        r as f64
    }
    pub fn step(&self, label: &Str, v: i32, x: f32, y: f32, w: f32) -> i32 {
        let r: i32 = round_f(self.m.slider(label, v as f32, 0., 15., &s!("%.0f"), x, y, w));
        if r != v { self.see(label); }
        r
    }
    pub fn sex(&self, female: bool) {
        if self.who.peek().female.get() == female { return; }
        self.kept.set(if self.who.peek().female.get() { 0 } else { 1 }, arr![self.who.peek().beard.get(), self.who.peek().lashes.get(),
            self.who.peek().paint.get(), self.who.peek().lips.get(), self.who.peek().brows.get()]);
        let mut k: Arr<i32> = self.kept[if female { 0 } else { 1 }].clone();
        if k.is_null() { k = if female { arr![0, 1, 3, 0, 6] } else { arr![0, 0, 0, 0, 10] }; }
        self.who.peek().female.set(female);
        self.who.peek().beard.set(k[0]);
        self.who.peek().lashes.set(k[1]);
        self.who.peek().paint.set(k[2]);
        self.who.peek().lips.set(k[3]);
        self.who.peek().brows.set(k[4]);
        if self.who.peek().voice_set.get() == (if female { 3 } else { 1 }) { self.who.peek().voice_set.set(if female { 1 } else { 3 }); }
    }
    pub fn shape(&self, i: i32) {
        let s: Arr<f64> = Maker::st().SHAPE[i].clone();
        let p: Arr<f64> = self.who.peek().part.clone();
        self.who.peek().build.set(s[0]);
        p.set(Person::MUSCLE, s[1]);
        self.who.peek().shoulders.set(s[2]);
        p.set(Person::BACK, s[3]);
        p.set(Person::CHEST, if self.who.peek().female.get() { s[8] } else { s[4] });
        p.set(Person::ABS, s[5]);
        self.who.peek().hips.set(s[6]);
        p.set(Person::BUTT, s[7]);
        p.set(Person::ARMS, s[9]);
        p.set(Person::BICEPS, s[10]);
        p.set(Person::TRICEPS, s[11]);
        p.set(Person::FOREARMS, s[12]);
        p.set(Person::THIGHS, s[13]);
        p.set(Person::CALVES, s[14]);
    }
    pub fn slide(&self, i: i32, label: &Str, low: &Str, high: &Str, x: f32, y: f32, w: f32) -> f32 {
        self.who.peek().part.set(i, self.part_7(label, self.who.peek().part[i], low, high, x, y, w));
        y + 43.
    }
    pub fn identity(&self, x: f32, y: f32, w: f32) {
        self.u().text(&s!("How would you like to be known?"), x, y + 24., 28., Hud::CREAM, 0., 1);
        self.u().text(&s!("Both answers are optional. Pick a suggestion or write your own."), x, y + 58., 18., Hud::DIM, 0., 0);
        let i: i32 = self.m.grid(&s!("Pronouns"), &Maker::st().PRONOUNS, List::of_arr(&Maker::st().PRONOUNS).index_of(&self.who.peek().pronouns.get()), false,
            3, x, y + 92., w);
        if i >= 0 { self.who.peek().pronouns.set(Maker::st().PRONOUNS[i].clone()); }
        self.who.peek().pronouns.set(self.m.edit(&s!("Your pronouns"), &self.who.peek().pronouns.get(), 901, x, y + 212., w - 165., 30));
        if self.m.button(&s!("Clear"), x + w - 148., y + 212., 148., 48., true) { self.who.peek().pronouns.set(s!("")); }
        let j: i32 = self.m.grid(&s!("LGBTQ+ identity"), &Maker::st().IDENTITIES,
            List::of_arr(&Maker::st().IDENTITIES).index_of(&self.who.peek().identity.get()), false, 3, x, y + 296., w);
        if j >= 0 { self.who.peek().identity.set(Maker::st().IDENTITIES[j].clone()); }
        self.who.peek().identity.set(self.m.edit(&s!("Your identity"), &self.who.peek().identity.get(), 902, x, y + 496., w - 165., 40));
        if self.m.button(&s!("Clear"), x + w - 148., y + 496., 148., 48., true) { self.who.peek().identity.set(s!("")); }
        self.u().text(&s!("Leave either field blank to skip it. You can change these later."), x, y + 592., 17., Hud::GOLD, 0., 0);
    }
    pub fn body(&self, x: f32, mut y: f32, w: f32) {
        self.sex(self.m.grid(&s!("Body"), &arr![s!("Woman"), s!("Man")], if self.who.peek().female.get() { 0 } else { 1 }, false, 2, x, y, w) == 0);
        y += 44.;
        self.presets(x, y, w);
        y += 90.;
        let s: i32 = self.m.grid(&s!("Start from"), &Maker::st().SHAPES, -1, false, 5, x, y, w);
        if s >= 0 { self.shape(s); }
        y += 46.;
        self.color(&s!("Skin"), Maker::SKIN, &Person::st().SKINS, self.who.peek().skin.get(), &{
            let this = me(self);
            fun!(move |c: i32| { this.who.peek().skin.set(c); })
        }, x, y, w);
        y += 44.;
        self.who.peek().height.set(self.part_7(&s!("Size"), self.who.peek().height.get(), &s!("small"), &s!("tall"), x, y, w));
        y += 43.;
        self.who.peek().build.set(self.part_7(&s!("Weight"), self.who.peek().build.get(), &s!("slim"), &s!("heavy"), x, y, w));
        y += 43.;
        y = self.slide(Person::MUSCLE, &s!("Muscle"), &s!("soft"), &s!("carved"), x, y, w);
        let c: f32 = (w - 40.) / 2.;
        let q: f32 = x + c + 40.;
        self.who.peek().shoulders.set(self.part_7(&s!("Shoulders"), self.who.peek().shoulders.get(), &s!("narrow"), &s!("broad"), x, y, c));
        y = self.slide(Person::BACK, &s!("Back"), &s!("narrow"), &s!("broad"), q, y, c);
        self.slide(Person::CHEST, &s!("Chest"), &s!("flat"), &s!("deep"), x, y, c);
        y = self.slide(Person::RIBS, &s!("Rib cage"), &s!("slim"), &s!("deep"), q, y, c);
        self.slide(Person::WAIST, &s!("Waist"), &s!("narrow"), &s!("wide"), x, y, c);
        y = self.slide(Person::BELLY, &s!("Belly"), &s!("flat"), &s!("round"), q, y, c);
        self.slide(Person::ABS, &s!("Abs"), &s!("soft"), &s!("carved"), x, y, c);
        self.who.peek().hips.set(self.part_7(&s!("Hips"), self.who.peek().hips.get(), &s!("narrow"), &s!("wide"), q, y, c));
        y += 43.;
        self.slide(Person::BUTT, &s!("Butt"), &s!("small"), &s!("large"), x, y, c);
        self.who.peek().head.set(59, self.part_7(&s!("Neck"), self.who.peek().head[59], &s!("slim"), &s!("strong"), q, y, c));
        y += 43.;
        self.outfit.set(self.m.toggle(&s!("Travelling clothes"), self.outfit.get(), x, y, w));
    }
    pub fn limbs(&self, x: f32, mut y: f32, w: f32) {
        let half: f32 = (w - 40.) / 2.;
        let o: f32 = x + half + 40.;
        self.slide(Person::ARMS, &s!("Arms"), &s!("thin"), &s!("thick"), x, y, half);
        y = self.slide(Person::FOREARMS, &s!("Forearms"), &s!("thin"), &s!("thick"), o, y, half);
        self.slide(Person::BICEPS, &s!("Biceps"), &s!("small"), &s!("large"), x, y, half);
        y = self.slide(Person::TRICEPS, &s!("Triceps"), &s!("small"), &s!("large"), o, y, half);
        self.slide(Person::HANDS, &s!("Hands"), &s!("small"), &s!("large"), x, y, half);
        y = self.slide(Person::FEET, &s!("Feet"), &s!("small"), &s!("large"), o, y, half);
        self.slide(Person::THIGHS, &s!("Thighs"), &s!("thin"), &s!("thick"), x, y, half);
        y = self.slide(Person::CALVES, &s!("Calves"), &s!("thin"), &s!("thick"), o, y, half) + 6.;
        self.who.peek().ears.set(self.m.grid(&s!("Ears"), &Person::st().EARS, self.who.peek().ears.get(), false, 3, x, y, w));
        y += 50.;
        let v: i32 = self.m.grid(&s!("Voice"), &Voices::st().HERO, self.who.peek().voice_set.get(), false, 3, x, y, w);
        y += 86.;
        if v >= 0 && v != self.who.peek().voice_set.get() {
            self.who.peek().voice_set.set(v);
            self.talk.set(0.02);
        }
        let old: f64 = self.who.peek().voice.get();
        self.who.peek().voice.set(self.part_7(&s!("Pitch"), self.who.peek().voice.get(), &s!("deep"), &s!("bright"), x, y, w - 150.));
        if self.m.button(&s!("Listen"), x + w - 130., y - 2., 130., 38., true) { self.talk.set(0.02); }
        y += 50.;
        if (old - self.who.peek().voice.get()).abs() > 0.001 { self.talk.set(0.18); }
        if self.talk.get() > 0. && self.talk.put(self.talk.get() - 0.016) <= 0. {
            if self.who.peek().voice_set.get() > 0 {
                if !self.g().voices.sample(self.who.peek().voice_set.get(), 1. + self.who.peek().voice.get() * 0.12) { self.talk.set(0.05); }
            } else {
                self.g().sound.ui(&cat!(if self.g().rnd.next_int_below(3) == 0 { s!("laugh") } else { s!("hello") },
                    if self.who.peek().female.get() { s!("_f") } else { s!("_m") }), 0.7, 1. + self.who.peek().voice.get() * 0.12);
            }
        }
        self.who.peek().under.set(self.m.grid(&s!("Underwear"), &Bare::st().UNDERWEAR, self.who.peek().under.get(), false, 3, x, y, w));
        y += 86.;
        self.color(&s!("Underwear colour"), Maker::CLOTH, &Bare::st().COLORS, self.who.peek().under_color.get(), &{
            let this = me(self);
            fun!(move |c: i32| { this.who.peek().under_color.set(c); })
        }, x, y, w);
        y += 50.;
        self.outfit.set(self.m.toggle(&s!("Travelling clothes"), self.outfit.get(), x, y, w));
    }
    /// A voice that suits a new hero.
    pub fn speak(&self) {
        self.who.peek().voice_set.set(if self.who.peek().female.get() { 1 + self.rnd.next_int_below(2) } else { 3 + self.rnd.next_int_below(3) });
    }
    /// Whole heads to start from, the face at rest, and every part of the head on its own.
    pub fn head(&self, x: f32, mut y: f32, w: f32) {
        let s: i32 = self.m.grid(&s!("Start from"), &Person::st().HEADS, -1, false, 5, x, y, w);
        let was: i32 = self.who.peek().mien.get();
        if s >= 0 { self.who.peek().head_from(s); }
        y += (2 * 40 + 16) as f32;
        self.who.peek().mien.set(self.m.grid(&s!("Expression"), &Person::st().MIENS, self.who.peek().mien.get(), false, 4, x, y, w));
        y += (2 * 40 + 20) as f32;
        if was != self.who.peek().mien.get() && !self.g().player.peek().a.face.peek().is_null() { self.g().player.peek().a.face.peek().calm(); }
        self.sliders(&Person::st().WHOLE, x, y, w);
    }
    pub fn sliders(&self, which: &Arr<i32>, x: f32, y: f32, w: f32) -> f32 {
        let c: f32 = (w - 40.) / 2.;
        for i in 0..which.len() {
            let k: i32 = which[i];
            self.who.peek().head.set(k, self.part_7(&Person::st().HEAD[k].clone(), self.who.peek().head[k], &Person::st().ENDS[k][0].clone(),
                &Person::st().ENDS[k][1].clone(), x + (i % 2) as f32 * (c + 40.), y + (i / 2 * 46) as f32, c));
        }
        y + ((which.len() + 1) / 2 * 46) as f32
    }
    /// One part of the face with everything that can be moved in it, and a way back to the middle.
    pub fn part(&self, l: &Arr<i32>, x: f32, mut y: f32, w: f32) {
        y = self.sliders(l, x, y, w);
        if self.m.button(&s!("Even these out"), x + w - 200., y + 6., 200., 42., true) {
            for k in l.iter() { self.who.peek().head.set(k, 0.); }
        }
    }
    pub fn sight(&self, x: f32, mut y: f32, w: f32) {
        self.color(&s!("Eyes"), Maker::IRIS, &Person::st().EYES, self.who.peek().eyes.get(), &{
            let this = me(self);
            fun!(move |c: i32| { this.who.peek().eyes.set(c); })
        }, x, y, w);
        y += 48.;
        let c: f32 = (w - 40.) / 2.;
        self.who.peek().eye_size.set(self.step(&s!("Eye size"), self.who.peek().eye_size.get(), x, y, c));
        self.who.peek().slant.set(self.step(&s!("Eye slant"), self.who.peek().slant.get(), x + c + 40., y, c));
        y += 46.;
        self.who.peek().brows.set(self.step(&s!("Brow thickness"), self.who.peek().brows.get(), x, y, c));
        self.who.peek().arch.set(self.step(&s!("Brow arch"), self.who.peek().arch.get(), x + c + 40., y, c));
        y += 52.;
        self.part(&Person::st().SIGHT, x, y, w);
    }
    pub fn face(&self, x: f32, mut y: f32, w: f32) {
        self.who.peek().lashes.set(self.m.grid(&s!("Lashes"), &Person::st().LASHES, self.who.peek().lashes.get(), false, 5, x, y, w));
        y += 56.;
        self.who.peek().paint.set(self.step(&s!("Eye paint"), self.who.peek().paint.get(), x, y, w));
        y += 48.;
        self.color(&s!("Eye paint colour"), Maker::SHADOW, &Person::st().SHADES, self.who.peek().shade.get(), &{
            let this = me(self);
            fun!(move |c: i32| { this.who.peek().shade.set(c); })
        }, x, y, w);
        y += 56.;
        self.color(&s!("Lips"), Maker::LIP, &Person::st().LIPS, self.who.peek().lips.get(), &{
            let this = me(self);
            fun!(move |c: i32| { this.who.peek().lips.set(c); })
        }, x, y, w);
        y += 56.;
        self.who.peek().dots.set(self.step(&s!("Freckles"), self.who.peek().dots.get(), x, y, w));
        y += 48.;
        self.who.peek().age.set(self.step(&s!("Lines of age"), self.who.peek().age.get(), x, y, w));
    }
    pub fn hair(&self, x: f32, mut y: f32, w: f32) {
        let mut names: Vec<Str> = Dress::st().HAIR_NAMES.slice().to_vec();
        if self.g().opt.hero.get() && Avatar::kit().is_some() { names.push(s!("Painted short")); }
        let names: Arr<Str> = Arr::from_vec(names);
        self.who.peek().hair.set(self.m.grid(&s!("Hair"), &names, self.who.peek().hair.get(), false, 4, x, y, w));
        y += ((names.len() + 3) / 4 * 40 + 16) as f32;
        self.color(&s!("Hair colour"), Maker::STRANDS, &Person::st().HAIRS, self.who.peek().hair_color.get(), &{
            let this = me(self);
            fun!(move |c: i32| { this.who.peek().hair_color.set(c); })
        }, x, y, w);
        y += 64.;
        self.who.peek().beard.set(self.m.grid(&s!("Beard"), &Dress::st().BEARDS, self.who.peek().beard.get(), false, 3, x, y, w));
    }
    pub fn marks(&self, x: f32, mut y: f32, w: f32) {
        if !self.editing.get() {
            let c: i32 = self.m.grid(&s!("Starting clothes"), &Maker::st().CLOTHES, self.cloth.get(), false, 4, x, y, w);
            if c != self.cloth.get() {
                self.cloth.set(c);
                self.dye(self.clothes.peek());
            }
            y += 90.;
        }
        self.who.peek().face_ink.set(self.m.grid(&s!("Tattoo on the face"), &Person::st().FACE_INK, self.who.peek().face_ink.get(), false, 4, x, y, w));
        y += (3 * 40 + 14) as f32;
        self.who.peek().body_ink.set(self.m.grid(&s!("Tattoo on the body"), &Person::st().BODY_INK, self.who.peek().body_ink.get(), false, 4, x, y, w));
        y += (3 * 40 + 14) as f32;
        self.color(&s!("Ink"), Maker::INK, &Person::st().INKS, self.who.peek().ink.get(), &{
            let this = me(self);
            fun!(move |c: i32| { this.who.peek().ink.set(c); })
        }, x, y, w);
        y += 54.;
        self.who.peek().pierced.set(self.m.grid(&s!("Piercings"), &Dress::st().PIERCE, self.who.peek().pierced.get(), true, 4, x, y, w));
        y += (3 * 40 + 14) as f32;
        self.color(&s!("Metal"), Maker::METAL, &Person::st().METALS, self.who.peek().metal.get(), &{
            let this = me(self);
            fun!(move |c: i32| { this.who.peek().metal.set(c); })
        }, x, y, w);
        y += 44.;
        self.outfit.set(self.m.toggle(&s!("Travelling clothes"), self.outfit.get(), x, y, w));
    }
    /// The chosen place lies under the underwear of this hero.
    fn covered(&self) -> bool {
        let (k, style) = (self.spot.get(), self.who.peek().under.get());
        if k >= 16 { return false; }
        let (trunk, arm, leg): (bool, bool, bool) = (k < 4 || k == 14 || k == 15, (4..10).contains(&k), (10..14).contains(&k));
        match style {
            0 | 4 => trunk || k == 10 || k == 11,
            2 => trunk || arm && k < 8 || leg,
            _ => false,
        }
    }
    /// Turns the figure so that the chosen place can be seen, and goes close.
    fn turn(&self) {
        let k: i32 = self.spot.get();
        let (tall, mid, yaw): (f64, f64, f32) = match k {
            0 => (1.05, 1.30, 0.), 1 => (1.05, 1.10, 0.), 2 => (1.05, 1.30, 3.14), 3 => (1.05, 1.08, 3.14), 4 | 5 => (1.0, 1.24, 1.25), 6 | 7 => (1.0, 1.02, 1.25),
            8 | 9 => (0.9, 0.86, 1.25), 10 | 11 => (1.15, 0.72, 0.6), 12 | 13 => (1.05, 0.36, 0.6), 14 | 15 => (1.05, 1.16, 1.35), 16 => (0.70, 1.47, 0.9), _ => (0.55, 1.57, 0.45),
        };
        self.m.near(false);
        self.m.aim(tall, mid);
        // right and left are those of the hero
        self.m.doll_yaw.set(if k >= 4 && k < 16 && k % 2 == 1 || k >= 16 { -yaw } else { yaw });
    }
    /// Pictures under the skin: a place, what is there, how large and how it is turned.
    pub fn tattoos(&self, x: f32, mut y: f32, w: f32) {
        let u: Ref<Ui> = self.u();
        let p: Ref<Person> = self.who.get();
        if !self.g().opt.hero.get() {
            u.text(&s!("These pictures are made for the new character."), x, y + 24., 19., Hud::CREAM, 0., 0);
            if self.m.toggle(&s!("New character"), false, x, y + 44., w) { self.g().opt.hero.set(true); self.m.save_options(); }
            return;
        }
        let spots: &Arr<Str> = &Person::st().SPOTS;
        let bw: f32 = (w - 5. * 6.) / 6.;
        for i in 0..spots.len() {
            let q: f32 = x + (i % 6) as f32 * (bw + 6.);
            let o: f32 = y + (i / 6 * 38) as f32;
            let (on, used, over): (bool, bool, bool) = (self.spot.get() == i, p.art[i] & 63 != 0, self.m.over(q, o, bw, 33.));
            u.panel(q, o, bw, 33., 9., if on { 0xf0305058_u32 as i32 } else if over { 0xd0263238_u32 as i32 } else { 0xc0182026_u32 as i32 },
                if on { Hud::TEAL } else if used { Hud::GOLD } else { 0x50d9b468 }, if on { 2. } else if used { 1.8 } else { 1. });
            u.text(&spots[i], q + bw / 2., o + 22., 16., if on { Hud::TEAL } else if used { Hud::GOLD } else { Hud::CREAM }, 0.5, 0);
            if self.m.pressed(&cat!("Place: ", spots[i]), q, o, bw, 33.) {
                self.spot.set(i);
                self.turn();
            }
        }
        y += 3. * 38. + 8.;
        let k: i32 = self.spot.get();
        let was: i32 = p.art[k];
        let (mut pic, mut size, mut turn, mut flip): (i32, i32, i32, bool) = (was & 63, was >> 6 & 15, was >> 10 & 31, was >> 15 & 1 != 0);
        u.guest.set(Avatar::designs());
        let c: f32 = (w - 10. * 7.) / 11.;
        let h: f32 = 72.;
        let names: &Arr<Str> = &Person::st().DRAWN;
        let skin: i32 = 0xff000000_u32 as i32 | p.skin.get();
        for i in 0..names.len() {
            let q: f32 = x + (i % 11) as f32 * (c + 7.);
            let o: f32 = y + (i / 11) as f32 * (h + 6.);
            let (on, over): (bool, bool) = (pic == i, self.m.over(q, o, c, h));
            u.panel(q, o, c, h, 9., if i == 0 { 0xc0182026_u32 as i32 } else { skin }, if on { Hud::TEAL } else if over { Hud::GOLD } else { 0x50d9b468 }, if on { 3.5 } else if over { 2.5 } else { 1. });
            if i == 0 { u.text(&names[0], q + c / 2., o + h / 2. + 6., 16., if on { Hud::TEAL } else { Hud::CREAM }, 0.5, 0); } else {
                // squares of 320 and strips of 512 x 128, see skin_map.py
                let d: i32 = i - 1;
                let (px, py, pw, ph): (i32, i32, i32, i32) = if d < 35 { (d % 12 * 320, 592 + d / 12 * 320, 320, 320) } else { ((d - 35) % 8 * 512, 1552 + (d - 35) / 8 * 128, 512, 128) };
                let s: f32 = min(c, h) - 10.;
                let (tw, th): (f32, f32) = if pw == ph { (s, s) } else { (c - 8., (c - 8.) / 4.) };
                u.picture(q + (c - tw) / 2., o + (h - th) / 2., tw, th, 4., px as f32 / 4096., py as f32 / 1808., (px + pw) as f32 / 4096., (py + ph) as f32 / 1808., skin);
            }
            if self.m.pressed(&cat!("Tattoo: ", names[i]), q, o, c, h) {
                if pic == 0 { size = 8; turn = 0; flip = false; }
                pic = i;
            }
        }
        y += 4. * (h + 6.) + 6.;
        let half: f32 = (w - 40.) / 2.;
        if pic > 0 {
            size = round_f(self.m.slider(&s!("Picture size"), size as f32, 0., 15., &s!("%.0f"), x, y, half));
            // from half a turn to the left to half a turn to the right
            let now: f32 = (if turn > 15 { turn - 32 } else { turn }) as f32 * 11.25;
            turn = round_f(self.m.slider(&s!("Turned"), now, -180., 168.75, &s!("%.0f\u{b0}"), x + half + 40., y, half) / 11.25) & 31;
            y += 42.;
            flip = self.m.toggle(&s!("Mirrored"), flip, x, y, half);
        } else {
            u.text(&s!("Choose a place, then a picture for it."), x, y + 24., 19., Hud::DIM, 0., 0);
            y += 42.;
        }
        p.art.set(k, if pic == 0 { 0 } else { pic | size << 6 | turn << 10 | (flip as i32) << 15 });
        let any: bool = p.art.iter().any(|a| a & 63 != 0);
        if self.m.button(&s!("Remove all pictures"), x + w - 220., y - 4., 220., 42., any) { for i in 0..p.art.len() { p.art.set(i, 0); } }
        y += 44.;
        self.color(&s!("Ink"), Maker::INK, &Person::st().INKS, p.ink.get(), &{
            let this = me(self);
            fun!(move |c: i32| { this.who.peek().ink.set(c); })
        }, x, y, w);
        y += 42.;
        if self.covered() && pic > 0 { u.text(&s!("The underwear covers this place. Another kind (page Limbs) shows it in the world."), x, y + 20., 17., Hud::DIM, 0., 0); }
    }
    // ------------------------------------------------------------ skills
    pub fn points(&self, x: f32, mut y: f32, w: f32) {
        let u: Ref<Ui> = self.u();
        let left: i32 = self.left();
        u.text(&(if left == 0 { s!("All points are spent") } else { cat!(left, if left == 1 { s!(" point") } else { s!(" points") }, " to spend") }), x, y
            + 22., 26., if left == 0 { Hud::TEAL } else { Hud::GOLD }, 0., 1);
        u.text(&s!("Perk cards can raise them later, and nothing is ever closed to you."), x, y + 48., 17., Hud::DIM, 0., 0);
        if self.m.button(&s!("Spread evenly"), x + w - 190., y, 190., 42., true) { self.skills.fill(Skill::LOW + Skill::POINTS / Skill::st().ALL.len()); }
        if self.m.button(&s!("Start over"), x + w - 350., y, 150., 42., left < Skill::POINTS) { self.skills.fill(Skill::LOW); }
        y += 66.;
        for s in Skill::st().ALL.iter() {
            let i: i32 = s.ordinal();
            let v: i32 = self.skills[i];
            let more: bool = left > 0 && v < Skill::HIGH;
            let over: bool = self.m.over(x, y, w, 96.);
            self.row(s, v, if over && more { v + 1 } else { v }, x, y, w, 96., false, over);
            let bx: f32 = x + w - 150.;
            if self.small(&s!("−"), &cat!(s.title, " less"), bx, y + 28., v > Skill::LOW) { self.skills.sub(i, 1); }
            u.text(&cat!(v), bx + 67., y + 60., 32., Hud::CREAM, 0.5, 1);
            if self.small(&s!("+"), &cat!(s.title, " more"), bx + 94., y + 28., more) { self.skills.add(i, 1); }
            y += 104.;
        }
    }
    pub fn small(&self, s: &Str, name: &Str, x: f32, y: f32, on: bool) -> bool {
        let u: Ref<Ui> = self.u();
        let o: bool = on && self.m.over(x, y, 40., 40.);
        u.panel(x, y, 40., 40., 20., if o { 0xf02d444a_u32 as i32 } else { 0xd01a252c_u32 as i32 },
            if on { if o { Hud::TEAL } else { Hud::GOLD } } else { 0x40d9b468 }, if o { 2.4 } else { 1.4 });
        u.text(s, x + 20., y + 28., 26., if on { if o { Hud::TEAL } else { Hud::CREAM } } else { 0x60a9a492 }, 0.5, 0);
        on && self.m.pressed(name, x, y, 40., 40.)
    }
    /// One skill: what it is, what it does now and, when next is higher, what another point would change.
    pub fn row(&self, s: Skill, v: i32, next: i32, x: f32, y: f32, w: f32, h: f32, on: bool, over: bool) {
        let u: Ref<Ui> = self.u();
        u.panel(x, y, w, h, 13., if on { 0xf0243c42_u32 as i32 } else if over { 0xd0222e35_u32 as i32 } else { 0xb0161e24_u32 as i32 },
            if on { Hud::TEAL } else if over { Hud::GOLD } else { 0x40d9b468 }, if on { 2.6 } else { 1.2 });
        u.rect(x + 12., y + 14., 6., h - 28., 3., s.color.get());
        u.text(&s.title, x + 32., y + 36., 24., s.color.get(), 0., 1);
        u.wrap(&s.about, x + 32., y + 60., 216., 15., Hud::DIM, 0);
        let now: Arr<Str> = s.effects(v);
        let then: Arr<Str> = s.effects(next);
        for i in 0..3 {
            let a: Arr<Str> = Maker::split_1(&now[i]);
            let b: Arr<Str> = Maker::split_1(&then[i]);
            let q: f32 = x + 266. + (i * 154) as f32;
            u.text(&a[0].clone(), q, y + 40., 15., Hud::DIM, 0., 0);
            u.text(&a[1].clone(), q, y + 64., 19., Hud::CREAM, 0., 0);
            if !a[1].equals(&b[1].clone()) {
                u.text(&cat!("→ ", b[1].clone()), q + u.width(&a[1].clone(), 19., 0) + 7., y + 64., 19., Hud::TEAL, 0., 0);
            }
        }
    }
    pub fn split_1(s: &Str) -> Arr<Str> {
        let mut i: i32 = s.index_of('+' as u16 as i32);
        if i < 0 { i = s.index_of('−' as u16 as i32); }
        if i < 0 {
            i = s.index_of_str(&s!(" as usual"));
            return arr![s.substring_to(0, i), s!("usual")];
        }
        arr![s.substring_to(0, i - 1), s.substring(i)]
    }
    // ------------------------------------------------------------ a new level
    pub fn level(&self, W: f32, H: f32) {
        let q: Ref<Growth> = self.g().player.peek().growth.clone();
        if !self.g().creative.get() && q.open.get() <= 0 {
            self.m.close();
            return;
        }
        let u: Ref<Ui> = self.u();
        let p: Ref<Player> = self.g().player.get();
        let w: f32 = 1280.;
        let h: f32 = 800.;
        let x: f32 = W / 2. - w / 2.;
        let y: f32 = H / 2. - h / 2.;
        self.m.frame(x, y, w, h, &(if self.g().creative.get() { s!("Creative training") } else { cat!("Level ", q.level.get() - q.open.get() + 1) }));
        if self.m.age() < 0.5 { self.m.typed(); }
        // a click meant for the world must not choose anything
        self.m.figure(x + 40., y + 96., 330., 560.);
        let rx: f32 = x + 410.;
        let rw: f32 = w - 450.;
        self.steps(x + 40., y + 676., 330.);
        if self.page.get() == 0 {
            u.text(&s!("What would you like to improve?"), rx, y + 124., 26., Hud::GOLD, 0., 1);
            let cw: f32 = (rw - 32.) / 3.;
            let ch: f32 = 420.;
            for i in 0..3 {
                let cx: f32 = rx + i as f32 * (cw + 16.);
                let cy: f32 = y + 156.;
                let o: bool = self.m.over(cx, cy, cw, ch);
                let on: bool = self.gauge.get() == i;
                u.panel(cx, cy, cw, ch, 16., if on { 0xf0243c42_u32 as i32 } else if o { 0xe0222e35_u32 as i32 } else { 0xc0161e24_u32 as i32 },
                    if on { Hud::TEAL } else if o { Maker::st().TINTS[i] } else { 0x50d9b468 }, if on || o { 2.6 } else { 1.3 });
                u.gradient(cx + 3., cy + 3., cw - 6., 170., 14., 0x00000000 | Maker::st().TINTS[i] & 0xffffff | (if o { 0x50000000 } else { 0x30000000 }),
                    0x00000000 | Maker::st().TINTS[i] & 0xffffff);
                self.picture(i, cx + cw / 2., cy + 96., if o { 1.08 } else { 1. });
                let now: f64 = if i == 0 { p.a.max() } else if i == 1 { p.a.f.peek().max_stamina.get() } else { p.max_mana() };
                u.text(&Maker::st().GAUGES[i].clone(), cx + cw / 2., cy + 214., 27., Hud::CREAM, 0.5, 1);
                let s: Str = say!(&s!("%.0f → %.0f"), now, now + (if i == 0 { 1 } else { 10 }) as f64);
                u.text(&s, cx + cw / 2., cy + 250., 24., Maker::st().TINTS[i], 0.5, 0);
                u.wrap(&Maker::st().USES[i].clone(), cx + 24., cy + 296., cw - 48., 17., Hud::DIM, 0);
                u.text(&cat!(i + 1), cx + cw / 2., cy + ch - 18., 16., Hud::GOLD, 0.5, 0);
                if self.m.pressed(&Maker::st().GAUGES[i], cx, cy, cw, ch) || self.g().win.pressed(keyc::GLFW_KEY_1 + i) {
                    if self.g().creative.get() {
                        q.choose(i);
                        self.m.typed();
                        self.m.open(Menu::SHEET, false);
                        return;
                    }
                    self.gauge.set(i);
                    self.page.set(1);
                    self.card.set(-1);
                    self.turned.set(0.);
                    self.m.typed();
                    self.g().sound.ui(&s!("cloth"), 0.5, 1.2);
                    return;
                }
            }
            if self.m.button(&s!("Later"), rx, y + h - 90., 200., 56., true) {
                self.m.close();
                return;
            }
        } else { self.cards(&q, &p, rx, y, rw, h); }
    }
    /// Three cards out of the deck, one may be kept.
    pub fn cards(&self, q: &Ref<Growth>, p: &Ref<Player>, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        let o: Arr<Perk> = p.perks.offer();
        let full: i32 = p.perks.slots.size();
        self.turned.add(0.02);
        u.text(&(if o.len() > 0 { s!("Which card do you keep?") } else { s!("You hold every card there is") }), x, y + 124., 26., Hud::GOLD, 0., 1);
        let none: bool = full >= p.perks.places();
        u.text(&cat!(full, " of ", p.perks.places(), " places taken", if none { s!(". A new card is put aside") } else { s!("") }), x + w, y + 122., 17.,
            if none { Hud::GOLD } else { Hud::DIM }, 1., 0);
        let cw: f32 = (w - 32.) / 3.;
        let ch: f32 = 500.;
        for i in 0..o.len() {
            let k: Perk = o[i];
            let cx: f32 = x + i as f32 * (cw + 16.);
            let mut cy: f32 = y + 150.;
            let in_: f32 = max(0., min(1., self.turned.get() * 3. - i as f64 * 0.35)) as f32;
            if in_ <= 0. { continue; }
            cy += (1. - in_) * (1. - in_) * 60.;
            let over: bool = self.m.over(cx, cy, cw, ch);
            let on: bool = self.card.get() == i;
            u.alpha.set(in_);
            self.card(k, p.perks.all(k), cx, cy - (if over || on { 6 } else { 0 }) as f32, cw, ch, on, over, i + 1);
            u.alpha.set(1.);
            if in_ >= 1. && (self.m.pressed(&cat!("Card ", i + 1), cx, cy, cw, ch) || self.g().win.pressed(keyc::GLFW_KEY_1 + i)) {
                self.card.set(i);
                self.g().sound.ui(&s!("click"), 0.4, 1.2);
            }
        }
        if self.m.button(&s!("Back"), x, y + h - 90., 200., 56., true) {
            self.page.set(0);
            return;
        }
        let ok: bool = self.card.get() >= 0 || o.len() == 0;
        if self.m.button(&s!("Done"), x + w - 260., y + h - 90., 260., 56., ok) || ok && self.g().win.pressed(keyc::GLFW_KEY_ENTER) {
            let k: Perk = if self.card.get() < 0 { Perk::NULL } else { o[self.card.get()] };
            q.choose(self.gauge.get());
            let room: bool = k.is_null() || p.perks.has(k) || p.perks.slots.size() < p.perks.places();
            if !k.is_null() { p.perks.take(k); }
            self.g().sound.ui(&s!("goal"), 0.6, 1.2);
            self.g().toast(&cat!(Maker::st().GAUGES[self.gauge.get()].clone(), if self.gauge.get() == 0 { s!(" +1 (half a heart)") } else { s!(" +10") },
                if k.is_null() { s!("") } else { cat!(", ", k.title, if room { s!("") } else { s!(" (put aside)") }) }));
            self.page.set(0);
            self.gauge.set(self.card.put(-1));
            self.m.typed();
            if q.open.get() <= 0 { self.m.close(); }
        }
    }
    /// One card: picture, name, what it does with one more copy, and how many the hero has.
    pub fn card(&self, k: Perk, have: i32, x: f32, y: f32, w: f32, h: f32, on: bool, over: bool, key: i32) {
        let u: Ref<Ui> = self.u();
        let foil: i32 = CardArt::foil(k);
        let mid: f32 = x + w / 2.;
        self.g().hud.paintings.face(&u, &self.g().player.peek().perks, k, x, y, w, h, 224., true, true, over, on);
        u.panel(x + 15., y + 15., 32., 34., 6., 0xef0a1018_u32 as i32, if on { Hud::TEAL } else { foil }, 1.8);
        u.text(&cat!(key), x + 31., y + 39., 21., Hud::CREAM, 0.5, 1);
        CardArt::heading(&u, &k.title, mid, y + 254., w - 32., 27., Hud::CREAM, 1);
        let meta: Str = cat!(k.rarity.get().label, "  ·  ", k.way.get().title).to_upper_case();
        CardArt::heading(&u, &meta, mid, y + 284., w - 28., 15., foil, 0);
        let effect: Str = k.says(have + 1).replace(&s!(" %"), &s!("%")).replace(&s!(" +"), &s!("\u{a0}+"));
        let skill: bool = k.way.get() == perk::Way::SKILL;
        let bonus: Str = if skill { s!("") } else { k.raises(have + 1) };
        let mut rows: i32 = if bonus.is_empty() { 0 } else { 1 };
        if skill {
            for i in 0..5 {
                if k.adds(i) > 0 { rows += 1; }
            }
        }
        let mut font: f32 = 19.;
        let mut step: f32 = 24.;
        let lines: List<Str> = List::new();
        loop {
            lines.clear();
            let mut line: Str = s!("");
            for word in effect.split(&s!(" ")).iter() {
                if !line.is_empty() && u.width(&cat!(line, " ", word), font, 0) > w - 38. {
                    lines.add(line.clone());
                    line = s!("");
                }
                line = if line.is_empty() { word.clone() } else { cat!(line, " ", word) };
            }
            lines.add(line.clone());
            if (lines.size() + rows) as f32 * step <= 119. || font <= 15. { break; }
            font -= 1.;
            step -= 1.5;
        }
        let mut ty: f32 = y + 370. - (lines.size() + rows - 1) as f32 * step / 2. + 5.;
        for line in lines.iter() {
            u.text(&line, mid, ty, font, Hud::CREAM, 0.5, 0);
            ty += step;
        }
        if !bonus.is_empty() { u.text(&bonus, mid, ty + 4., 17., Hud::GOLD, 0.5, 0); }
        if skill {
            for i in 0..5 {
                if k.adds(i) > 0 {
                    let v: i32 = self.g().player.peek().stats[i];
                    u.text(&Skill::st().ALL[i].title, x + 29., ty, 16., Skill::st().ALL[i].color.get(), 0., 0);
                    u.text(&cat!(v, "  →  ", v + k.adds(i)), x + w - 29., ty, 16., Hud::CREAM, 1., 0);
                    ty += step;
                }
            }
        }
        let status: Str = if on { s!("Selected") } else if have == 0 { s!("New") } else { cat!("Owned  ", have) };
        u.text(&status, if k.most.get() == 1 { mid } else { x + 24. }, y + h - 27., 17., if on { Hud::TEAL } else { Hud::CREAM },
            if k.most.get() == 1 { 0.5 } else { 0. }, 0);
        if k.most.get() > 1 {
            {
                let mut i: i32 = 0;
                while i < k.most.get() {
                    let px: f32 = x + w - 30. - ((k.most.get() - i - 1) * 21) as f32;
                    u.panel(px - 6., y + h - 39., 12., 12., 6., if i < have { Hud::TEAL } else if i == have { foil } else { 0xff182027_u32 as i32 },
                        if i < have { Hud::TEAL } else if i == have { Hud::CREAM } else { 0xff788188_u32 as i32 }, 1.5);
                    i += 1;
                }
            }
        }
    }
    pub fn steps(&self, x: f32, y: f32, w: f32) {
        let u: Ref<Ui> = self.u();
        let n: Arr<Str> = arr![s!("Grow"), s!("Keep")];
        let d: f32 = w / n.len() as f32;
        for i in 0..n.len() {
            let cx: f32 = x + d * (i as f32 + 0.5);
            let on: bool = i == self.page.get();
            let past: bool = i < self.page.get();
            if i > 0 { u.rect(cx - d + 26., y + 17., d - 52., 2., 1., if past || on { Hud::TEAL } else { 0x50d9b468 }); }
            u.panel(cx - 17., y, 34., 34., 17., if on { 0xf0305058_u32 as i32 } else { 0xd01a252c_u32 as i32 }, if on
                || past { Hud::TEAL } else { 0x60d9b468 }, 2.);
            u.text(&cat!(i + 1), cx, y + 24., 18., if on || past { Hud::TEAL } else { Hud::DIM }, 0.5, 0);
            u.text(&(if i == 0 && self.gauge.get() >= 0 { Maker::st().GAUGES[self.gauge.get()].clone() } else { n[i].clone() }), cx, y + 58., 17.,
                if on { Hud::CREAM } else { Hud::DIM }, 0.5, 0);
        }
    }
    pub fn picture(&self, i: i32, cx: f32, cy: f32, k: f32) {
        let u: Ref<Ui> = self.u();
        if i == 0 {
            let s: f32 = 104. * k;
            u.heart(cx - s / 2., cy - s / 2., s, 1., 0xfff4606e_u32 as i32, 0xff86203a_u32 as i32, 0.12, false, 0.);
            return;
        }
        let r: f32 = 46. * k;
        u.ring(cx, cy, r, 11. * k, 1., 0x60141a20, 0);
        u.ring(cx, cy, r, 11. * k, if i == 1 { 0.78 } else { 0.62 }, Maker::st().TINTS[i], 0x90141a20_u32 as i32);
        u.text(&(if i == 1 { s!("S") } else { s!("M") }), cx, cy + 13. * k, 38. * k, Maker::st().TINTS[i], 0.5, 1);
    }
}

/// Only the styling changes. The hero keeps their build, facial features, voice and skills.
#[derive(Default)]
#[repr(C)]
pub struct Styling {
    pub hair: i32,
    pub paint: i32,
    pub lips: i32,
}
impl rt::Obj for Styling {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 300, name: "hp.Maker$Styling", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.hair, &o.hair) && rt::Key::same(&self.paint, &o.paint) && rt::Key::same(&self.lips, &o.lips))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.hair)), rt::Key::hash(&self.paint)), rt::Key::hash(&self.lips)))
    }
}
#[allow(dead_code)]
impl Styling {
    pub fn new(hair: i32, paint: i32, lips: i32) -> Ref<Styling> { Ref::new(Styling { hair, paint, lips }) }
}

#[derive(Default)]
#[repr(C)]
pub struct Preset {
    pub name: Str,
    pub woman: Ref<Styling>,
    pub man: Ref<Styling>,
    pub skin: i32,
    pub hair_color: i32,
    pub eyes: i32,
    pub lashes: i32,
    pub shade: i32,
    pub dots: i32,
    pub face_ink: i32,
    pub body_ink: i32,
    pub ink: i32,
    pub pierced: i32,
    pub metal: i32,
    pub mien: i32,
    pub outfit: i32,
}
impl rt::Obj for Preset {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 301, name: "hp.Maker$Preset", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.woman, to);
        rt::cycles::see(&self.man, to);
    }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.name, &o.name) && rt::Key::same(&self.woman, &o.woman) && rt::Key::same(&self.man, &o.man) && rt::Key::same(&self.skin,
            &o.skin) && rt::Key::same(&self.hair_color, &o.hair_color) && rt::Key::same(&self.eyes, &o.eyes) && rt::Key::same(&self.lashes, &o.lashes)
            && rt::Key::same(&self.shade, &o.shade) && rt::Key::same(&self.dots, &o.dots) && rt::Key::same(&self.face_ink, &o.face_ink)
            && rt::Key::same(&self.body_ink, &o.body_ink) && rt::Key::same(&self.ink, &o.ink) && rt::Key::same(&self.pierced, &o.pierced)
            && rt::Key::same(&self.metal, &o.metal) && rt::Key::same(&self.mien, &o.mien) && rt::Key::same(&self.outfit, &o.outfit))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.name)), rt::Key::hash(&self.woman)), rt::Key::hash(&self.man)), rt::Key::hash(&self.skin)), rt::Key::hash(&self.hair_color)), rt::Key::hash(&self.eyes)), rt::Key::hash(&self.lashes)), rt::Key::hash(&self.shade)), rt::Key::hash(&self.dots)), rt::Key::hash(&self.face_ink)), rt::Key::hash(&self.body_ink)), rt::Key::hash(&self.ink)), rt::Key::hash(&self.pierced)), rt::Key::hash(&self.metal)), rt::Key::hash(&self.mien)), rt::Key::hash(&self.outfit)))
    }
}
#[allow(dead_code)]
impl Preset {
    pub fn new(name: &Str, woman: &Ref<Styling>, man: &Ref<Styling>, skin: i32, hair_color: i32, eyes: i32, lashes: i32, shade: i32, dots: i32, face_ink: i32,
        body_ink: i32, ink: i32, pierced: i32, metal: i32, mien: i32, outfit: i32) -> Ref<Preset> {
        Ref::new(Preset {
            name: name.clone(), woman: woman.clone(), man: man.clone(), skin, hair_color, eyes, lashes, shade, dots, face_ink, body_ink, ink, pierced, metal,
                mien, outfit
        })
    }
    pub fn apply(&self, p: &Ref<Person>) {
        let style: Ref<Styling> = if p.female.get() { self.woman.clone() } else { self.man.clone() };
        p.hair.set(style.hair);
        p.paint.set(style.paint);
        p.lips.set(style.lips);
        p.skin.set(self.skin);
        p.hair_color.set(self.hair_color);
        p.eyes.set(self.eyes);
        p.lashes.set(self.lashes);
        p.shade.set(self.shade);
        p.dots.set(self.dots);
        p.age.set(0);
        p.face_ink.set(self.face_ink);
        p.body_ink.set(self.body_ink);
        p.ink.set(self.ink);
        p.pierced.set(self.pierced);
        p.metal.set(self.metal);
        p.mien.set(self.mien);
        if p.female.get() {
            p.beard.set(0);
            p.under.set(1);
        }
        p.under_color.set(0x121016);
    }
    pub fn matches(&self, p: &Ref<Person>) -> bool {
        let style: Ref<Styling> = if p.female.get() { self.woman.clone() } else { self.man.clone() };
        p.hair.get() == style.hair && p.paint.get() == style.paint && p.lips.get() == style.lips && p.skin.get() == self.skin
            && p.hair_color.get() == self.hair_color && p.eyes.get() == self.eyes && p.lashes.get() == self.lashes && p.shade.get() == self.shade
            && p.dots.get() == self.dots && p.age.get() == 0 && p.face_ink.get() == self.face_ink && p.body_ink.get() == self.body_ink
            && p.ink.get() == self.ink && p.pierced.get() == self.pierced && p.metal.get() == self.metal && p.mien.get() == self.mien
    }
}

