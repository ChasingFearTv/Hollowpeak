#[allow(unused_imports)]
use crate::prelude::*;

/// How someone looks: skin, hair, eyes, tattoos, piercings and build.
#[derive(Default)]
#[repr(C)]
pub struct Person {
    /// The hair that was drawn last.
    pub worn: Var<Ref<cast::Model>>,
    /// The same for the new body.
    pub worn_new: Var<Ref<cast::Model>>,
    pub skin: Var<i32>,
    pub hair: Var<i32>,
    pub hair_color: Var<i32>,
    pub beard: Var<i32>,
    pub eyes: Var<i32>,
    pub ears: Var<i32>,
    pub lashes: Var<i32>,
    pub face_ink: Var<i32>,
    pub body_ink: Var<i32>,
    pub ink: Var<i32>,
    pub pierced: Var<i32>,
    pub metal: Var<i32>,
    /// From 0 to 15: how big and how slanted the eyes are, how thick and arched the brows, lid paint, wrinkles and freckles.
    pub eye_size: Var<i32>,
    pub slant: Var<i32>,
    pub brows: Var<i32>,
    pub arch: Var<i32>,
    pub paint: Var<i32>,
    pub age: Var<i32>,
    pub dots: Var<i32>,
    /// Lip colour, 0 for natural.
    pub lips: Var<i32>,
    pub shade: Var<i32>,
    /// All from -1 to 1.
    pub height: Var<f64>,
    pub build: Var<f64>,
    pub shoulders: Var<f64>,
    pub hips: Var<f64>,
    pub voice: Var<f64>,
    pub name: Var<Str>,
    pub pronouns: Var<Str>,
    pub identity: Var<Str>,
    /// Which of Voices.HERO this hero speaks with, 0 for the classic sounds without words.
    pub voice_set: Var<i32>,
    /// Woman or man: a different skeleton of shapes under the same sliders.
    pub female: Var<bool>,
    /// Sizes of single parts of the body, all from -1 to 1, in the order of PARTS.
    pub part: Fin<Arr<f64>>,
    /// Tattoos of the new body, one for every place in ART: 6 bits design (0 none), 4 size, 5 turn, 1 mirrored.
    pub art: Fin<Arr<i32>>,
    /// Shape of the head, all from -1 to 1, in the order of HEAD; see head.glsl.
    pub head: Fin<Arr<f64>>,
    /// The face at rest, one of MIENS.
    pub mien: Var<i32>,
    /// Kind and colour of the underwear, see Bare.
    pub under: Var<i32>,
    pub under_color: Var<i32>,
    /// Still growing: children have none of the shapes of grown people.
    pub child: Var<bool>,
}
impl rt::Obj for Person {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 336, name: "hp.Person", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.worn, to);
        rt::cycles::see(&self.worn_new, to);
        rt::cycles::see(&self.part, to);
        rt::cycles::see(&self.head, to);
        rt::cycles::see(&self.art, to);
    }
}
/// What all of `Person` share.
#[derive(Default)]
pub struct PersonStatics {
    pub SKINS: Fin<Arr<i32>>,
    pub HAIRS: Fin<Arr<i32>>,
    pub EYES: Fin<Arr<i32>>,
    pub INKS: Fin<Arr<i32>>,
    pub METALS: Fin<Arr<i32>>,
    pub FACE_INK: Fin<Arr<Str>>,
    pub BODY_INK: Fin<Arr<Str>>,
    /// Places for the tattoos in pictures, and those pictures as they lie in art/player_character/export/player_tattoos.png.
    pub SPOTS: Fin<Arr<Str>>,
    pub DRAWN: Fin<Arr<Str>>,
    pub EARS: Fin<Arr<Str>>,
    pub LASHES: Fin<Arr<Str>>,
    pub LIPS: Fin<Arr<i32>>,
    pub SHADES: Fin<Arr<i32>>,
    pub HEAD: Fin<Arr<Str>>,
    pub ENDS: Fin<Arr<Arr<Str>>>,
    /// Which of them belong to the head as a whole and which are features of the face that can be moved around.
    pub WHOLE: Fin<Arr<i32>>,
    pub JAW: Fin<Arr<i32>>,
    pub SIGHT: Fin<Arr<i32>>,
    pub FEATURES: Fin<Arr<i32>>,
    /// Whole heads to start from, from cute to cool; numbers as in HEAD, in hundredths.
    pub HEADS: Fin<Arr<Str>>,
    pub SHAPES: Fin<Arr<Arr<i32>>>,
    /// Hairline and where nose, mouth, cheeks and chin sit in these shapes; HEAD from 16 on.
    pub PLACES: Fin<Arr<Arr<i32>>>,
    /// Brows, eyes, nose and lips in detail; HEAD from 24 on.
    pub FINE: Fin<Arr<Arr<i32>>>,
    /// The face when nothing special happens.
    pub MIENS: Fin<Arr<Str>>,
    pub RESTS: Fin<Arr<face::Feel>>,
    /// What every slider in the middle means: the gentle, clear face everybody starts from. Soft cheeks and jaws, a small nose, open eyes.
    pub SOFT_F: Fin<Arr<f64>>,
    pub SOFT_M: Fin<Arr<f64>>,
    pub PARTS: Fin<Arr<Str>>,
    pub NAMES: Fin<Arr<Str>>,
}
static PERSON_STATICS: rt::shared::Statics<PersonStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Person {
    pub const MUSCLE: i32 = 0;
    pub const BACK: i32 = 1;
    pub const CHEST: i32 = 2;
    pub const ABS: i32 = 3;
    pub const ARMS: i32 = 4;
    pub const BICEPS: i32 = 5;
    pub const TRICEPS: i32 = 6;
    pub const FOREARMS: i32 = 7;
    pub const THIGHS: i32 = 8;
    pub const CALVES: i32 = 9;
    pub const FEET: i32 = 10;
    pub const BUTT: i32 = 12;
    pub const WAIST: i32 = 13;
    pub const BELLY: i32 = 14;
    pub const RIBS: i32 = 15;
    pub const HANDS: i32 = 16;
    /// No longer used, kept so that older saves can be read.
    pub const BREASTS: i32 = 11;
    /// Places for tattoos: 16 on the body (see res/shaders/avatar.glsl), then neck and cheek.
    pub const PLACES: i32 = 18;
    pub const MERGED: i32 = 9;
    #[inline]
    pub fn st() -> &'static PersonStatics { PERSON_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PersonStatics) {
        Fin::init(&st.SKINS, arr![0xf6d3b8, 0xe8b592, 0xd89c72, 0xc08058, 0x9c6240, 0x7a4a30, 0x573424, 0xb8c0a0, 0x9ab0c8]);
        Fin::init(&st.HAIRS, arr![0xa8502c, 0x2c2430, 0x4a3224, 0x7a5230, 0xc89a4a, 0xe8d8a8, 0xe8e6ec, 0x8a8f9c, 0xb8343c, 0x3a6aa8, 0x3a8a6a, 0x7a4aa0,
            0xe07a9c]);
        Fin::init(&st.EYES, arr![0x2fa7b8, 0x4a7ac0, 0x6a8a3a, 0x8a5a34, 0xb87a2c, 0x7a5ab0, 0xb83a44, 0x9aa8b8]);
        Fin::init(&st.INKS, arr![0x1c2a4a, 0x2a2024, 0x8a1c24, 0x1c6a5a, 0xc8f0ff, 0xc88a28]);
        Fin::init(&st.METALS, arr![0xf0c050, 0xd8dee8, 0xc8784a, 0x3a3640]);
        Fin::init(&st.FACE_INK, arr![s!("None"), s!("Cheek stripes"), s!("Eye line"), s!("Star brow"), s!("Crescents"), s!("Chin lines"), s!("War band"),
            s!("Black tears"), s!("Crosses"), s!("Thorns"), s!("Cobweb")]);
        Fin::init(&st.SPOTS, arr![s!("Chest"), s!("Belly"), s!("Upper back"), s!("Lower back"), s!("Right upper arm"), s!("Left upper arm"),
            s!("Right forearm"), s!("Left forearm"), s!("Right hand"), s!("Left hand"), s!("Right thigh"), s!("Left thigh"), s!("Right calf"),
            s!("Left calf"), s!("Right side"), s!("Left side"), s!("Neck"), s!("Cheek")]);
        Fin::init(&st.DRAWN, arr![s!("None"), s!("Church window"), s!("Roses"), s!("Dagger and thorns"), s!("Cross"), s!("Bat wings"), s!("Moth"),
            s!("Corner web"), s!("Smoke"), s!("Bone hand"), s!("Rune skull"), s!("Tribal sleeve"), s!("Tribal spine"), s!("Tribal chest"), s!("Swirl"),
            s!("Flames"), s!("Lightning"), s!("Moon and eye"), s!("Star"), s!("Dragon"), s!("Phoenix"), s!("Compass"), s!("Flowers"), s!("Jewels"),
            s!("Crown and laurel"), s!("Hanging jewels"), s!("Spade crown"), s!("Wings"), s!("Swords and rose"), s!("Web compass"), s!("Dice"),
            s!("Corner"), s!("Small corner"), s!("Side ornament"), s!("Stars"), s!("Scrolls"), s!("Tribal band"), s!("Rune band"), s!("Knot band"),
            s!("Medallion band"), s!("Dark knot band"), s!("Barbed wire"), s!("Thorns")]);
        Fin::init(&st.BODY_INK, arr![s!("None"), s!("Arm bands"), s!("Shoulder sun"), s!("Spirals"), s!("Vines"), s!("Runes"), s!("Tiger"), s!("Thorns"),
            s!("Cobwebs"), s!("Moons"), s!("Bones")]);
        Fin::init(&st.EARS, arr![s!("Long"), s!("Pointed"), s!("Round")]);
        Fin::init(&st.LASHES, arr![s!("Plain"), s!("Painted line"), s!("Full"), s!("Smoky"), s!("Winged")]);
        Fin::init(&st.LIPS, arr![0, 0xc4454f, 0x9c2436, 0xe07a78, 0x7a2440, 0xc8684a, 0x5a3458]);
        Fin::init(&st.SHADES, arr![0xd4525a, 0x8f4a86, 0xd89a3c, 0x3f8c98, 0x3c2c38, 0xe08aa0]);
        Fin::init(&st.HEAD, arr![s!("Face width"), s!("Face length"), s!("Forehead"), s!("Cheeks"), s!("Cheekbones"), s!("Jaw width"), s!("Jaw edge"),
            s!("Chin size"), s!("Chin tip"), s!("Nose size"), s!("Nose length"), s!("Nose bridge"), s!("Eye spacing"), s!("Eye height"), s!("Ear size"),
            s!("Head size"), s!("Hairline"), s!("Nose height"), s!("Mouth height"), s!("Mouth width"), s!("Lips"), s!("Cheek height"), s!("Chin height"),
            s!("Chin depth"), s!("Brow ridge"), s!("Brow height"), s!("Eye depth"), s!("Eye width"), s!("Eye opening"), s!("Eyelids"), s!("Nostrils"),
            s!("Nose tip"), s!("Nose curve"), s!("Bridge width"), s!("Upper lip"), s!("Lower lip"), s!("Mouth corners"), s!("Mouth depth"), s!("Ear angle"),
            s!("Temples"), s!("Brow slope"), s!("Brow spacing"), s!("Inner corners"), s!("Outer corners"), s!("Under the eyes"), s!("Cheek hollows"),
            s!("Smile lines"), s!("Cupid's bow"), s!("Tip width"), s!("Tip depth"), s!("Nostril height"), s!("Brow bone"), s!("Back of head"), s!("Crown"),
            s!("Jaw height"), s!("Chin cleft"), s!("Under the chin"), s!("Ear height"), s!("Ear tips"), s!("Neck")]);
        Fin::init(&st.ENDS, arr![arr![s!("narrow"), s!("wide")], arr![s!("short"), s!("long")], arr![s!("low"), s!("high")], arr![s!("hollow"), s!("chubby")],
            arr![s!("soft"), s!("high")], arr![s!("narrow"), s!("broad")], arr![s!("round"), s!("square")], arr![s!("small"), s!("strong")], arr![s!("broad"),
            s!("pointed")], arr![s!("small"), s!("large")], arr![s!("short"), s!("long")], arr![s!("flat"), s!("high")], arr![s!("close"), s!("wide")],
            arr![s!("low"), s!("high")], arr![s!("small"), s!("large")], arr![s!("small"), s!("large")], arr![s!("low"), s!("high")], arr![s!("low"),
            s!("high")], arr![s!("low"), s!("high")], arr![s!("narrow"), s!("wide")], arr![s!("thin"), s!("full")], arr![s!("low"), s!("high")],
            arr![s!("low"), s!("high")], arr![s!("back"), s!("forward")], arr![s!("soft"), s!("heavy")], arr![s!("low"), s!("high")], arr![s!("deep"),
            s!("forward")], arr![s!("narrow"), s!("wide")], arr![s!("narrow"), s!("round")], arr![s!("hooded"), s!("open")], arr![s!("narrow"), s!("flared")],
            arr![s!("down"), s!("up")], arr![s!("dipped"), s!("arched")], arr![s!("thin"), s!("broad")], arr![s!("thin"), s!("full")], arr![s!("thin"),
            s!("full")], arr![s!("down"), s!("up")], arr![s!("back"), s!("forward")], arr![s!("flat"), s!("out")], arr![s!("narrow"), s!("wide")],
            arr![s!("sad"), s!("bold")], arr![s!("close"), s!("wide")], arr![s!("low"), s!("high")], arr![s!("down"), s!("up")], arr![s!("smooth"),
            s!("puffy")], arr![s!("filled"), s!("hollow")], arr![s!("smooth"), s!("deep")], arr![s!("flat"), s!("curved")], arr![s!("narrow"), s!("broad")],
            arr![s!("flat"), s!("forward")], arr![s!("low"), s!("high")], arr![s!("flat"), s!("round")], arr![s!("flat"), s!("round")], arr![s!("low"),
            s!("high")], arr![s!("low"), s!("high")], arr![s!("even"), s!("split")], arr![s!("tight"), s!("full")], arr![s!("low"), s!("high")],
            arr![s!("short"), s!("long")], arr![s!("slim"), s!("strong")]]);
        Fin::init(&st.WHOLE, arr![0, 1, 15, 2, 39, 16, 53, 52, 59]);
        Fin::init(&st.JAW, arr![4, 21, 3, 45, 46, 5, 6, 54, 7, 8, 22, 23, 55, 56, 14, 38, 57, 58]);
        Fin::init(&st.SIGHT, arr![24, 51, 25, 40, 41, 12, 13, 26, 27, 28, 29, 42, 43, 44]);
        Fin::init(&st.FEATURES, arr![9, 10, 17, 11, 33, 32, 31, 48, 49, 30, 50, 18, 19, 20, 34, 35, 47, 36, 37]);
        Fin::init(&st.HEADS, arr![s!("Oval"), s!("Round"), s!("Baby doll"), s!("Heart"), s!("Diamond"), s!("Long"), s!("Sharp"), s!("Square"), s!("Chiselled"),
            s!("Rugged")]);
        Fin::init(&st.SHAPES, arr![arr![-30, 20, 0, -10, 10, -35, 0, 5, 25, -10, 0, 20, 0, 0, 0, 0], arr![20, -25, 10, 75, -30, 10, -45, -10, -10, -45, -40,
            -35, 10, -15, 0, 20], arr![0, -35, 60, 60, -50, -45, -50, -35, 40, -85, -60, -60, 30, -50, -30, 70], arr![5, 0, 35, 15, 45, -45, -40, 5, 80, -50,
            -20, 10, 10, -10, -10, 10], arr![-20, 20, 0, -40, 95, -40, -10, 15, 65, -20, 10, 45, 5, 5, 0, -5], arr![-55, 90, 25, -40, 25, -25, 5, 30, 25, 5,
            45, 55, -15, 15, 5, -10], arr![-45, 55, 0, -65, 75, -30, 30, 40, 75, -15, 35, 70, 0, 15, 15, -15], arr![5, 15, -10, -20, 15, 40, 80, 40, -35, 15,
            10, 30, 0, 5, 0, -10], arr![-25, 50, -5, -75, 85, 15, 90, 70, -5, 5, 30, 85, -5, 15, 5, -20], arr![20, 25, -25, -5, 40, 45, 55, 80, -45, 50, 25,
            60, -5, 5, 20, -20]]);
        Fin::init(&st.PLACES, arr![arr![0, 0, 0, 0, 0, 0, 0, 0], arr![5, 5, 10, 5, 5, 0, 5, 0], arr![25, -10, 25, -20, 15, -15, 15, -10], arr![15, 0, 5, -10,
            20, 10, 0, 0], arr![0, 0, 0, 0, 5, 25, 0, 0], arr![15, 5, 0, -5, -5, 15, 0, 5], arr![10, 5, 5, -5, -10, 25, 0, 10], arr![-10, 0, 0, 15, -5, 0, 0,
            5], arr![10, 5, 5, 10, -10, 25, 0, 15], arr![-10, 0, -5, 20, -15, -5, 0, 20]]);
        Fin::init(&st.FINE, arr![arr![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], arr![-20, 10, 10, 0, 20, 10, 5, 20, -15, 15, 0, 10, 10, 0, 0, 15],
            arr![-50, 25, 15, 10, 50, 30, -20, 40, -30, 0, 15, 15, 15, 5, 0, 10], arr![-20, 15, 5, 10, 20, 15, -20, 25, -15, -20, 15, 20, 10, 5, -10, 10],
            arr![0, 5, -10, 15, -5, 0, -15, 10, 0, -20, 5, 10, 5, 0, -10, -20], arr![5, 0, -15, 0, -10, -15, -5, -15, 20, -15, -10, 0, -5, 0, 0, -15], arr![10,
            0, -15, 15, -25, -10, -20, -5, 15, -35, -15, -5, -5, 0, -15, -20], arr![30, -10, -10, 0, -15, -15, 15, -5, 5, 20, -15, 0, -5, 0, 0, 10], arr![40,
            -15, -25, 10, -25, -20, 0, 0, 10, 0, -10, 5, -5, 0, -15, -10], arr![60, -25, -30, -5, -25, -30, 35, -20, 35, 35, -20, 5, -15, 5, 10, 5]]);
        Fin::init(&st.MIENS, arr![s!("Friendly"), s!("Bright"), s!("Sweet"), s!("Calm"), s!("Cool"), s!("Sly"), s!("Stern"), s!("Dreamy")]);
        Fin::init(&st.RESTS, arr![face::Feel::CALM, face::Feel::BRIGHT, face::Feel::SWEET, face::Feel::SERENE, face::Feel::COOL, face::Feel::SLY,
            face::Feel::STERN, face::Feel::DREAMY]);
        Fin::init(&st.SOFT_F, Person::soft(&arr![0., 0.04, 1., -0.12, 2., 0.10, 3., 0.26, 4., -0.10, 5., -0.14, 6., -0.35, 7., -0.10, 8., 0.04, 9., -0.42, 10.,
            -0.25, 11., -0.10, 13., -0.04, 17., 0.08, 18., 0.05, 20., 0.14, 24., -0.40, 25., 0.12, 26., 0.12, 28., 0.30, 29., 0.22, 30., -0.22, 31., 0.16, 33.,
            -0.25, 36., 0.14, 45., -0.30, 46., -0.55, 47., 0.10, 48., -0.20, 59., -0.12]));
        Fin::init(&st.SOFT_M, Person::soft(&arr![0., 0.06, 1., -0.12, 2., 0.06, 3., 0.20, 4., -0.05, 5., 0.02, 6., -0.20, 7., 0.02, 8., -0.10, 9., -0.34, 10.,
            -0.30, 11., -0.05, 17., 0.08, 18., 0.03, 20., 0.06, 24., -0.38, 25., 0.10, 26., 0.10, 28., 0.24, 29., 0.16, 30., -0.18, 31., 0.10, 33., -0.16, 36.,
            0.12, 45., -0.25, 46., -0.50, 48., -0.12, 59., 0.06]));
        Fin::init(&st.PARTS, arr![s!("Muscle"), s!("Back"), s!("Chest"), s!("Abs"), s!("Arms"), s!("Biceps"), s!("Triceps"), s!("Forearms"), s!("Thighs"),
            s!("Calves"), s!("Feet"), s!("Breasts"), s!("Butt"), s!("Waist"), s!("Belly"), s!("Rib cage"), s!("Hands")]);
        Fin::init(&st.NAMES, arr![s!("Wren"), s!("Rowan"), s!("Ash"), s!("Sable"), s!("Linnet"), s!("Corin"), s!("Tamsin"), s!("Alder"), s!("Isolde"),
            s!("Bram"), s!("Maren"), s!("Fenn"), s!("Orla"), s!("Joss"), s!("Elowen"), s!("Kestrel"), s!("Idris"), s!("Sorrel"), s!("Vesper"), s!("Hale")]);
    }
    pub fn new() -> Ref<Person> {
        let it = Ref::<Person>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.skin.set(Person::st().SKINS[1]);
        self.hair_color.set(Person::st().HAIRS[0]);
        self.eyes.set(Person::st().EYES[0]);
        self.lashes.set(1);
        self.ink.set(Person::st().INKS[0]);
        self.metal.set(Person::st().METALS[0]);
        self.eye_size.set(8);
        self.slant.set(7);
        self.brows.set(7);
        self.arch.set(7);
        self.paint.set(3);
        self.shade.set(Person::st().SHADES[0]);
        self.name.set(s!("Wren"));
        self.pronouns.set(s!(""));
        self.identity.set(s!(""));
        self.female.set(true);
        Fin::init(&self.part, Arr::<f64>::new(Person::st().PARTS.len()));
        Fin::init(&self.art, Arr::<i32>::new(Person::PLACES));
        Fin::init(&self.head, Arr::<f64>::new(Person::st().HEAD.len()));
        { self.head_from(0); }
        self.under_color.set(Bare::st().COLORS[0]);
    }
    pub fn head_from(&self, i: i32) {
        for k in 0..self.head.len() {
            self.head.set(k, (if k < 16 { Person::st().SHAPES[i][k] } else if k < 24 { Person::st().PLACES[i][k - 16] } else if k < 40 { Person::st().FINE[i][k - 24] } else { 0 }) as f64 / 100.);
        }
    }
    pub fn rest(&self) -> face::Feel { Person::st().RESTS[max(0, min(Person::st().RESTS.len() - 1, self.mien.get()))] }
    /// Packs the head for the graphics card.
    pub fn head(&self, o: &Arr<i32>) { self.head_on(o, false); }
    /// new: for the new body, whose own face is the first of the whole shapes, the one everybody starts with.
    pub fn head_on(&self, o: &Arr<i32>, new: bool) {
        let soft: Arr<f64> = if new { Arr::<f64>::new(Person::st().HEAD.len()) } else if self.female.get() { Person::st().SOFT_F.clone() } else { Person::st().SOFT_M.clone() };
        for i in 0..12 {
            let mut w: i32 = 0;
            for k in 0..5 {
                let mut v: f64 = max(-1., min(1., self.head[i * 5 + k]));
                let a: f64 = soft[i * 5 + k];
                if new {
                    let m: f64 = if i * 5 + k < 16 { Person::st().SHAPES[0][i * 5 + k] as f64 / 100. } else { 0. };
                    v = if v > m { (v - m) / (1. - m) } else { (v - m) / (1. + m) };
                }
                v = if v > 0. { a + (1. - a) * v } else { a + (1. + a) * v };
                w |= (rt::names::round(v * 31.) as i32 & 63) << k * 6;
            }
            o.set(i, w);
        }
    }
    pub fn soft(l: &Arr<f64>) -> Arr<f64> {
        let a: Arr<f64> = Arr::<f64>::new(Person::st().HEAD.len());
        for i in (0..l.len()).step_by(2) { a.set(l[i] as i32, l[i + 1]); }
        a
    }
    /// Some head of its own: one of the whole shapes, more or less of it, and a little chance everywhere. Drawn from its own dice, so everything else about
    /// people stays as it was.
    pub fn any_head(&self, years: f64) {
        let r: Random = Random::new((self.height.get().to_bits() as i64) ^ (self.build.get().to_bits() as i64) * 31 ^ self.skin.get() as i64);
        let young: bool = years < 18.;
        let cute: Arr<i32> = arr![1, 2, 3, 0];
        let all: Arr<i32> = if self.female.get() { arr![0, 0, 1, 2, 3, 3, 4, 5, 6, 7] } else { arr![0, 1, 4, 5, 6, 7, 7, 8, 8, 9] };
        self.head_from(if young { cute[r.next_int_below(3)] } else { all[r.next_int_below(all.len())] });
        let k: f64 = 0.45 + r.next_double() * 0.55;
        for i in 0..self.head.len() { self.head.set(i, max(-1., min(1., self.head[i] * k + r.next_gaussian() * 0.16))); }
        self.mien.set(if young { r.next_int_below(3) } else { r.next_int_below(Person::st().MIENS.len()) });
        if years > 55. { self.head.set(3, max(-1., self.head[3] - 0.3)); }
    }
    pub fn random(r: &Random) -> Ref<Person> {
        let p: Ref<Person> = Person::new();
        p.female.set(r.next_boolean());
        p.skin.set(Person::st().SKINS[r.next_int_below(if r.next_int_below(5) == 0 { 9 } else { 7 })]);
        p.hair.set(r.next_int_below(15));
        p.hair_color.set(Person::st().HAIRS[r.next_int_below(if r.next_int_below(3) == 0 { Person::st().HAIRS.len() } else { 8 })]);
        p.beard.set(if !p.female.get() && r.next_int_below(5) < 3 { 1 + r.next_int_below(5) } else { 0 });
        p.eyes.set(Person::st().EYES[r.next_int_below(Person::st().EYES.len())]);
        p.ears.set(if r.next_int_below(3) == 0 { 1 + r.next_int_below(2) } else { 0 });
        p.lashes.set(if p.female.get() { 1 + r.next_int_below(2) } else { 0 });
        p.eye_size.set(4 + r.next_int_below(10));
        p.slant.set(3 + r.next_int_below(10));
        p.brows.set(if p.female.get() { 3 + r.next_int_below(7) } else { 8 + r.next_int_below(8) });
        p.arch.set(r.next_int_below(14));
        p.paint.set(if !p.female.get() { 0 } else if r.next_int_below(3) == 0 { 7 + r.next_int_below(8) } else { r.next_int_below(6) });
        p.shade.set(Person::st().SHADES[r.next_int_below(Person::st().SHADES.len())]);
        p.lips.set(if !p.female.get() || r.next_int_below(2) == 0 { 0 } else { Person::st().LIPS[1 + r.next_int_below(Person::st().LIPS.len() - 1)] });
        p.dots.set(if r.next_int_below(4) == 0 { 6 + r.next_int_below(9) } else { 0 });
        p.face_ink.set(if r.next_int_below(3) == 0 { 1 + r.next_int_below(6) } else { 0 });
        p.body_ink.set(if r.next_int_below(3) == 0 { 1 + r.next_int_below(6) } else { 0 });
        p.ink.set(Person::st().INKS[r.next_int_below(Person::st().INKS.len())]);
        p.pierced.set(if r.next_int_below(2) == 0 { 1_i32 << r.next_int_below(7) | 1_i32 << r.next_int_below(3) } else { 0 });
        p.metal.set(Person::st().METALS[r.next_int_below(3)]);
        {
            let mut i: i32 = 0;
            while i < p.part.len() {
                p.part.set(i, max(-1., min(1., r.next_gaussian() * 0.42)));
                i += 1;
            }
        }
        p.under.set(r.next_int_below(Bare::st().UNDERWEAR.len()));
        p.under_color.set(Bare::st().COLORS[r.next_int_below(Bare::st().COLORS.len())]);
        p.height.set(r.next_double() * 1.6 - 0.8);
        p.build.set(r.next_double() * 1.4 - 0.7);
        p.shoulders.set(r.next_double() * 1.6 - 0.8);
        p.hips.set(r.next_double() * 1.6 - 0.8);
        p.name.set(Person::st().NAMES[r.next_int_below(Person::st().NAMES.len())].clone());
        p.any_head(30.);
        p
    }
    pub fn scale(&self) -> f64 { (1. + self.height.get() * 0.13) * (if self.female.get() { 0.985 } else { 1.015 }) }
    /// How strongly muscles show, from 0 to 1.
    pub fn tone(&self) -> f64 {
        Person::clamp((self.part[Person::MUSCLE] + 1.) * 0.5 * (if self.female.get() { 0.80 } else { 1. }) + 0.04 - max(0., self.build.get()) * 0.10)
    }
    pub fn abs(&self) -> f64 {
        Person::clamp((self.part[Person::MUSCLE] + 1.) * 0.30 + (self.part[Person::ABS] + 1.) * 0.34 * (if self.female.get() { 0.85 } else { 1. }) - 0.06)
    }
    pub fn clamp(v: f64) -> f64 { max(0., min(1., v)) }
    /// Width of every bone for this build: how big the parts between the joints are. Works for every body with these bones.
    pub fn girth(&self, rig: &Ref<Rig>) -> Arr<Arr<f64>> {
        let b: f64 = self.build.get();
        let fat: f64 = max(0., b);
        let mu: f64 = self.part[Person::MUSCLE];
        let ar: f64 = self.part[Person::ARMS];
        let g: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(rig.size());
        for i in 0..g.len() {
            let bone: Ref<rig::Bone> = rig.get(i);
            let mut n: Str = if bone.digit.get() > 0 { s!("hand") } else if bone.twist.get() > 0. { s!("fore") } else { bone.name.clone() };
            if n.ends_with(&s!("L")) || n.ends_with(&s!("R")) { n = n.substring_to(0, n.len() - 1); }
            g.set(i, match n.as_str() {
                "chest" => {
                    arr![(if self.female.get() { 0.930 } else { 1.100 }) + b * 0.095 + self.part[Person::BACK] * 0.060 + self.part[Person::CHEST] * 0.035
                        + self.part[Person::RIBS] * 0.075 + mu * 0.030, 1., (if self.female.get() { 0.940 } else { 1.080 }) + b * 0.130
                        + self.part[Person::CHEST] * 0.090 + self.part[Person::RIBS] * 0.080 + mu * 0.030]
                }
                "spine" => {
                    arr![(if self.female.get() { 0.860 } else { 1.050 }) + b * 0.125 + fat * 0.120 - self.part[Person::ABS] * 0.045
                        + self.part[Person::WAIST] * 0.120, 1., (if self.female.get() { 0.900 } else { 1.020 }) + b * 0.130
                        + fat * 0.160 - self.part[Person::ABS] * 0.060 + self.part[Person::WAIST] * 0.060 + self.part[Person::BELLY] * 0.050]
                }
                "hips" => {
                    arr![(if self.female.get() { 1.100 } else { 0.960 }) + self.hips.get() * 0.110 + b * 0.100, 1.,
                        (if self.female.get() { 1.020 } else { 0.980 }) + self.hips.get() * 0.030 + b * 0.130]
                }
                "arm" => {
                    let k: f64 = (if self.female.get() { 0.978 } else { 1.025 }) + ar * 0.160 + b * 0.130 + mu * 0.050;
                    arr![k, 1., k]
                }
                "fore" => {
                    let k: f64 = (if self.female.get() { 0.982 } else { 1.025 }) + ar * 0.080 + self.part[Person::FOREARMS] * 0.090 + b * 0.080;
                    arr![k, 1., k]
                }
                "hand" => {
                    let k: f64 = (if self.female.get() { 0.920 } else { 1.080 }) * (1. + self.part[Person::HANDS] * 0.12);
                    arr![k, k, k]
                }
                "leg" => {
                    let k: f64 = (if self.female.get() { 1.010 } else { 1.015 }) + self.part[Person::THIGHS] * 0.090 + b * 0.130;
                    arr![k, 1., k]
                }
                "shin" => {
                    let k: f64 = (if self.female.get() { 0.987 } else { 1.020 }) + self.part[Person::CALVES] * 0.070 + b * 0.075;
                    arr![k, 1., k]
                }
                "foot" => {
                    let k: f64 = (if self.female.get() { 0.920 } else { 1.060 }) + self.part[Person::FEET] * 0.150;
                    arr![k, 1. + self.part[Person::FEET] * 0.05, k * 1.01]
                }
                _ => { arr![1., 1., 1.] }
            });
        }
        g
    }
    /// Shape of the flesh bones: size and offset of every muscle and soft part, for a body as big as this skeleton. Clothes and armor follow, because they
    /// hang on the same bones.
    pub fn shape(&self, rig: &Ref<Rig>) -> Arr<Arr<f64>> {
        let b: f64 = self.build.get();
        let fat: f64 = max(0., b);
        let mu: f64 = self.part[Person::MUSCLE];
        let ar: f64 = self.part[Person::ARMS];
        let k: f64 = if rig.find(&s!("breastL")) < 0 { 1. } else { rig.get(rig.id(&s!("breastL"))).reach.get() / 0.0858 };
        let g: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(rig.size());
        let c: f64 = self.part[Person::CHEST];
        let bust: f64 = (c + 1.) / 2.;
        let big: f64 = max(0., c);
        let full: f64 = big * (2. - big);
        let seat: f64 = self.part[Person::BUTT];
        let up: f64 = max(0., seat);
        let round: f64 = up * (2. - up);
        for i in 0..g.len() {
            if !rig.bones.at(i).flesh.get() { continue; }
            let mut n: Str = rig.bones.at(i).name.clone();
            let s: f64 = (if n.ends_with(&s!("L")) { 1 } else { -1 }) as f64;
            if n.ends_with(&s!("L")) || n.ends_with(&s!("R")) { n = n.substring_to(0, n.len() - 1); }
            g.set(i, match n.as_str() {
                "breast" => {
                    if self.female.get() {
                        Person::of(1.02 + bust * 0.24 + full * 0.42, 1.01 + bust * 0.20 + full * 0.39, 1.04 + bust * 0.28 + full * 0.50, s * (0.001
                            + bust * 0.004 + full * 0.013), 0.001 - bust * 0.011 - full * 0.014, 0.010 + bust * 0.036 + full * 0.052, k)
                    } else {
                        Person::of(1.03 + c * 0.09 + full * 0.30 + mu * 0.06, 1.02 + c * 0.06 + full * 0.24, 1.06 + c * 0.18 + full * 0.42 + mu * 0.11,
                            s * full * 0.009, 0., 0.006 + c * 0.012 + full * 0.038 + mu * 0.008 + fat * 0.006, k)
                    }
                }
                "belly" => {
                    let v: f64 = max(0., self.part[Person::BELLY]);
                    Person::of(1. + fat * 0.10 + v * 0.10, 1. + fat * 0.03 + v * 0.06, 1. + fat * 0.16 + v * 0.22, 0., -fat * 0.010 - v * 0.008, b * 0.014
                        + fat * 0.024 + self.part[Person::BELLY] * 0.014 + v * 0.024 - self.part[Person::ABS] * 0.016 - mu * 0.002, k)
                }
                "lat" => {
                    let v: f64 = self.part[Person::BACK];
                    Person::of(1. + v * 0.16 + mu * 0.09, 1., 1. + v * 0.14 + mu * 0.07, s * ((if self.female.get() { -0.003 } else { 0.006 }) + v * 0.018
                        + mu * 0.008), 0., -v * 0.007 - mu * 0.003, k)
                }
                "delt" => {
                    let v: f64 = (if self.female.get() { 0.985 } else { 1.025 }) + self.shoulders.get() * 0.18 + mu * 0.13 + ar * 0.06;
                    Person::of(v, v, v, 0., 0., 0., k)
                }
                "biceps" => {
                    let v: f64 = (if self.female.get() { 0.985 } else { 1.025 }) + self.part[Person::BICEPS] * 0.30 + mu * 0.14;
                    Person::of(v, 1., v, 0., 0., self.part[Person::BICEPS] * 0.012 + mu * 0.004, k)
                }
                "triceps" => {
                    let v: f64 = (if self.female.get() { 0.985 } else { 1.025 }) + self.part[Person::TRICEPS] * 0.28 + mu * 0.13;
                    Person::of(v, 1., v, 0., 0., -self.part[Person::TRICEPS] * 0.013 - mu * 0.004, k)
                }
                "forearm" => {
                    let v: f64 = (if self.female.get() { 0.985 } else { 1.025 }) + self.part[Person::FOREARMS] * 0.27 + mu * 0.09;
                    Person::of(v, 1., v, 0., 0., 0., k)
                }
                "butt" => {
                    let v: f64 = (if self.female.get() { 1.07 } else { 1. }) + seat * 0.16 + round * 0.46 + fat * 0.06;
                    Person::of(v, v * (1. - round * 0.04), v * (1. + round * 0.10), s * (seat * 0.003 + round * 0.011), 0.002 + seat * 0.003 + round * 0.017,
                        -(if self.female.get() { 0.012 } else { 0.004 }) - seat * 0.018 - round * 0.058 - mu * 0.003, k)
                }
                "thigh" => {
                    let v: f64 = (if self.female.get() { 1.05 } else { 1.03 }) + self.part[Person::THIGHS] * 0.18 + mu * 0.050 + fat * 0.06;
                    Person::of(v, 1., v, 0., 0., 0., k)
                }
                "calf" => {
                    let v: f64 = 1.02 + self.part[Person::CALVES] * 0.27 + mu * 0.08;
                    Person::of(v, 1., v, 0., 0., -self.part[Person::CALVES] * 0.010 - mu * 0.003, k)
                }
                _ => { Arr::NULL }
            });
        }
        g
    }
    pub fn of(sx: f64, sy: f64, sz: f64, x: f64, y: f64, z: f64, k: f64) -> Arr<f64> { arr![sx, sy, sz, x * k, y * k, z * k] }
    /// Moves joints of the skeleton: broad shoulders and wide hips are not only a matter of flesh. Offsets in metres along the rest pose.
    pub fn joints(&self, rig: &Ref<Rig>) -> Arr<Arr<f64>> {
        let g: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(rig.size());
        let k: f64 = rig.get(rig.id(&s!("armL"))).x.get() / 0.165;
        let h: f64 = rig.get(rig.id(&s!("legL"))).x.get() / 0.085;
        {
            let mut s: i32 = 1;
            while s >= -1 {
                let n: Str = if s > 0 { s!("L") } else { s!("R") };
                g.set(rig.id(&cat!("arm", n)), arr![s as f64 * k * ((if self.female.get() { -0.005 } else { 0.009 }) + self.shoulders.get() * 0.026
                    + self.part[Person::BACK] * 0.008 + self.build.get() * 0.006),
                    self.shoulders.get() * 0.002 - (if self.female.get() { 0.009 } else { 0.010 }) * k, 0.]);
                g.set(rig.id(&cat!("leg", n)), arr![s as f64 * h * ((if self.female.get() { 0.005 } else { -0.002 }) + self.hips.get() * 0.008
                    + self.build.get() * 0.005), 0., 0.]);
                s -= 2;
            }
        }
        // a long relaxed neck: the shoulders hang low and the head is carried high
        g.set(rig.id(&s!("head")), arr![0., (if self.female.get() { 0.012 } else { 0.016 }) * k, 0.]);
        g
    }
    /// Puts this body into a pose.
    pub fn into_(&self, p: &Ref<Pose>) {
        if self.child.get() {
            p.girth.set(p.shape.put(p.joint.put(Arr::NULL)));
            return;
        }
        p.girth.set(self.girth(&p.rig));
        p.shape.set(self.shape(&p.rig));
        p.joint.set(self.joints(&p.rig));
    }
    /// How heavy the soft parts are and how firm: small and trained bodies move less.
    pub fn weight(&self, f: &Ref<Flesh>, rig: &Ref<Rig>) {
        let fat: f64 = max(0., self.build.get());
        let bust: f64 = (self.part[Person::CHEST] + 1.) / 2. + max(0., self.part[Person::CHEST]) * 0.5;
        f.firm.set(Person::clamp(0.30 + self.part[Person::MUSCLE] * 0.30 - self.build.get() * 0.15));
        let id: Arr<i32> = f.ids();
        for i in 0..id.len() {
            let n: Str = rig.bones.at(id[i]).name.clone();
            f.heft.set(i, if n.starts_with(&s!("breast")) { if self.female.get() { 0.55 + bust * 0.75 } else { 0.25
                + fat * 0.35 } } else if n.equals(&s!("belly")) { 0.45 + fat * 0.75 - self.part[Person::ABS] * 0.20 } else if n.starts_with(&s!("butt")) { 0.70
                + self.part[Person::BUTT] * 0.30 + fat * 0.25 } else if n.starts_with(&s!("thigh")) { 0.75 + self.part[Person::THIGHS] * 0.20
                + fat * 0.30 } else { 0.8 + self.build.get() * 0.2 });
            f.heft.set(i, max(0.15, f.heft[i]));
        }
    }
    /// Holds soft parts still where armor or tight leather covers them.
    pub fn hold(f: &Ref<Flesh>, rig: &Ref<Rig>, w: &Arr<Ref<Wear>>) {
        let id: Arr<i32> = f.ids();
        for i in 0..id.len() {
            let n: Str = rig.bones.at(id[i]).name.clone();
            let arm: bool = n.starts_with(&s!("delt")) || n.starts_with(&s!("bic")) || n.starts_with(&s!("tric")) || n.starts_with(&s!("fore"));
            let low: bool = n.starts_with(&s!("butt")) || n.starts_with(&s!("thigh")) || n.starts_with(&s!("calf"));
            let q: Ref<Wear> = w[if low { wear::Slot::LEGS.ordinal() } else { wear::Slot::CHEST.ordinal() }].clone();
            let t: Ref<Wear> = if low && n.starts_with(&s!("butt")) { w[wear::Slot::CHEST.ordinal()].clone() } else { Ref::NULL };
            f.held.set(i, max(Person::stiff(&q), Person::stiff(&t) * 0.6) * (if arm { 0.8 } else { 1. }));
        }
    }
    pub fn stiff(w: &Ref<Wear>) -> f64 {
        if w.is_null() { 0. } else {
            match w.line() {
                wear::Line::CLOTH => { 0.22 }
                wear::Line::LEATHER => { 0.60 }
                wear::Line::PLATE => { 1. }
                _ => unreachable!(),
            }
        }
    }
    /// A villager: the same variety as anyone, simpler ornaments, and hair that greys with the years.
    pub fn folk(r: &Random, years: f64) -> Ref<Person> {
        let p: Ref<Person> = Person::random(r);
        p.child.set(years < 18.);
        if years > 50. { p.part.sub(Person::MUSCLE, min(0.8, (years - 50.) * 0.025)); }
        p.ears.set(0);
        p.face_ink.set(p.body_ink.put(0));
        if r.next_int_below(3) > 0 { p.pierced.set(0); } else { p.pierced.and(0b100111); }
        p.age.set(if years < 38. { 0 } else { min(15., (years - 38.) * 0.42) as i32 });
        if years > (52 + r.next_int_below(16)) as f64 { p.hair_color.set(if years > 66. { 0xe8e6ec } else { 0x9a9ca4 }); }
        if years < 20. {
            p.beard.set(0);
            p.eye_size.set(min(15, p.eye_size.get() + 3));
        }
        p.any_head(years);
        p
    }
    pub fn mix(a: i32, b: i32, t: f64) -> i32 {
        let mut r: i32 = 0;
        for s in (0..24).step_by(8) { r |= (((a >> s & 255) as f64 * (1. - t) + (b >> s & 255) as f64 * t) as i32) << s; }
        r
    }
    /// The painted features for the drawn face, see Face.look.
    pub fn looks(&self, o: &Arr<i32>) {
        let brow: i32 = Person::mix(self.hair_color.get(), 0x2a1c1c, if self.hair_color.get() == 0xe8e6ec
            || self.hair_color.get() == 0xe8d8a8 { 0.25 } else { 0.45 });
        Face::look_13(o, self.eyes.get(), self.eye_size.get(), self.slant.get(), brow, self.brows.get(), self.arch.get(),
            if self.lips.get() == 0 { Person::mix(self.skin.get(), 0xa8323c, if self.female.get() { 0.52 } else { 0.26 }) } else { Person::mix(self.lips.get(),
            self.skin.get(), 0.22) }, self.lashes.get(), self.paint.get(), self.shade.get(), self.age.get(), self.dots.get());
    }
    /// Tattoos, and how strongly the muscles show, see body.vert.
    pub fn marks(&self) -> i32 {
        self.face_ink.get() | self.body_ink.get() << 4 | (rt::names::round(self.tone() * 31.) as i32) << 11 | (rt::names::round(self.abs() * 31.) as i32) << 16
    }
    /// The tattoos of the body, two places in a number, and those of neck and cheek.
    pub fn art_bits(&self) -> Arr<i32> { Arr::from_vec((0..8).map(|i| self.art[i * 2] & 0xffff | self.art[i * 2 + 1] << 16).collect::<Vec<i32>>()) }
    pub fn art_face(&self) -> i32 { self.art[16] & 0xffff | self.art[17] << 16 }
    fn painted(&self) -> bool { self.art.iter().any(|a| a & 63 != 0) }
    pub fn write(&self, o: &Output) {
        for v in arr![self.skin.get() | 7_i32 << 28 | (if self.painted() { 1_i32 << 26 } else { 0 }) | (if self.pronouns.peek().is_blank() && self.identity.peek().is_blank() { 0 } else { 1_i32 << 27 }),
            self.hair.get(), self.hair_color.get(), self.beard.get(), self.eyes.get(), self.ears.get(), self.lashes.get(), self.face_ink.get(),
            self.body_ink.get(), self.ink.get(), self.pierced.get(), self.metal.get(), self.eye_size.get(), self.slant.get(), self.brows.get(),
            self.arch.get(), self.paint.get(), self.age.get(), self.dots.get(), self.lips.get(), self.shade.get()].iter() { o.write_int(v); }
        for v in arr![self.height.get(), self.build.get(), self.shoulders.get(), self.hips.get(), self.voice.get()].iter() { o.write_double(v); }
        o.write_utf(&self.name.get());
        o.write_boolean(self.female.get());
        o.write_int(self.under.get());
        o.write_int(self.under_color.get());
        o.write_int(self.part.len());
        for k in 0..self.part.len() { o.write_double(if k == Person::BREASTS { Person::MERGED as f64 } else { self.part[k] }); }
        o.write_int(self.mien.get());
        o.write_int(self.head.len());
        for v in self.head.iter() { o.write_double(v); }
        o.write_int(self.voice_set.get());
        if !self.pronouns.peek().is_blank() || !self.identity.peek().is_blank() {
            o.write_utf(&self.pronouns.get());
            o.write_utf(&self.identity.get());
        }
        if self.painted() {
            o.write_int(self.art.len());
            for v in self.art.iter() { o.write_int(v); }
        }
    }
    pub fn copy(&self) -> Ref<Person> {
        {
            let end = attempt(|| -> Flow<Ref<Person>> {
                let b: Output = Output::bytes();
                self.write(&b.clone());
                return Flow::Return(Person::read(&Input::of_arr(&b.to_byte_array())));
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => unreachable!(),
                Ok(Flow::Return(v)) => { return v; }
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Ex::caused(ExKind::UncheckedIo, &e).throw(); }
                Err(e) => e.throw(),
            }
        }
    }
    pub fn read(i: &Input) -> Ref<Person> {
        let p: Ref<Person> = Person::new();
        p.skin.set(i.read_int());
        let identity: bool = p.skin.get() & 1_i32 << 27 != 0;
        let painted: bool = p.skin.get() & 1_i32 << 26 != 0;
        let parts: bool = p.skin.get() >> 28 & 1 != 0;
        let heads: bool = p.skin.get() >> 29 & 1 != 0;
        let words: bool = p.skin.get() >> 30 & 1 != 0;
        p.skin.and(0xffffff);
        p.hair.set(i.read_int());
        p.hair_color.set(i.read_int());
        p.beard.set(i.read_int());
        p.eyes.set(i.read_int());
        p.ears.set(i.read_int());
        p.lashes.set(i.read_int());
        p.face_ink.set(i.read_int());
        p.body_ink.set(i.read_int());
        p.ink.set(i.read_int());
        p.pierced.set(i.read_int());
        p.metal.set(i.read_int());
        p.eye_size.set(i.read_int());
        p.slant.set(i.read_int());
        p.brows.set(i.read_int());
        p.arch.set(i.read_int());
        p.paint.set(i.read_int());
        p.age.set(i.read_int());
        p.dots.set(i.read_int());
        p.lips.set(i.read_int());
        p.shade.set(i.read_int());
        p.height.set(i.read_double());
        p.build.set(i.read_double());
        p.shoulders.set(i.read_double());
        p.hips.set(i.read_double());
        p.voice.set(i.read_double());
        p.name.set(i.read_utf());
        if parts {
            p.female.set(i.read_boolean());
            p.under.set(i.read_int());
            p.under_color.set(i.read_int());
            let n: i32 = i.read_int();
            for k in 0..n {
                let v: f64 = i.read_double();
                if k == Person::BREASTS {
                    // once a slider of its own, now one with the chest
                    if v < Person::MERGED as f64 && p.female.get() { p.part.set(Person::CHEST, v); }
                } else if k < p.part.len() { p.part.set(k, v); }
            }
        } else {
            // from before there were women and men
            p.female.set(p.beard.get() == 0 && p.lashes.get() > 0);
            p.part.set(Person::MUSCLE, p.build.get() * 0.4);
        }
        if heads {
            p.mien.set(i.read_int());
            let n: i32 = i.read_int();
            for k in 0..n {
                let v: f64 = i.read_double();
                if k < p.head.len() { p.head.set(k, v); }
            }
        } else { p.head_from(0); }
        if words { p.voice_set.set(i.read_int()); }
        if identity {
            p.pronouns.set(i.read_utf());
            p.identity.set(i.read_utf());
        }
        if painted {
            let n: i32 = i.read_int();
            for k in 0..n {
                let v: i32 = i.read_int();
                if k < p.art.len() { p.art.set(k, v & 0xffff); }
            }
        }
        p
    }
}

