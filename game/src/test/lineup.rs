#[allow(unused_imports)]
use crate::prelude::*;

/// Draws dressed people for Studio (needs the inside of the package).
#[derive(Default)]
#[repr(C)]
pub struct Lineup {}
impl rt::Obj for Lineup {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 453, name: "hp.Lineup", above: &[] };
}
/// What all of `Lineup` share.
#[derive(Default)]
pub struct LineupStatics {
    pub MADE: Fin<Arr<Arr<i32>>>,
    pub DYE: Fin<Arr<i32>>,
    // One head for pictures of feelings: E the hero, V villagers of all ages.
    /// Head shape and resting face for pictures, -1 for the usual one; man: a man's face with a beard.
    pub shape: Var<i32>,
    pub mien: Var<i32>,
    pub man: Var<bool>,
    pub MESH: Fin<Map<Str, Ref<bodies::Mesh>>>,
}
static LINEUP_STATICS: rt::shared::Statics<LineupStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Lineup {
    #[inline]
    pub fn st() -> &'static LineupStatics { LINEUP_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static LineupStatics) {
        Fin::init(&st.MADE, arr![arr![0, 1, 1, 15, 16], arr![2, 2, 2, 17, 17], arr![5, 5, 9, 10, 14]]);
        Fin::init(&st.DYE, arr![-1, 0x24586a, 0x2f5fa8, 0x6a2f8f, 0xe8e0f0]);
        st.shape.set(-1);
        st.mien.set(-1);
        Fin::init(&st.MESH, Map::new());
    }
    pub fn new() -> Ref<Lineup> {
        let it = Ref::<Lineup>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn folk(i: i32) -> Ref<One> {
        let p: Ref<Person> = Person::folk(&Random::new((i * 77 + 5) as i64), (25 + i * 5) as f64);
        p.under.set(i % 5);
        p.female.set(i % 2 == 0);
        if p.female.get() { p.beard.set(0); }
        One::new(&p)
    }
    pub fn into_(p: &Ref<Person>, q: &Ref<Pose>) { p.into_(q); }
    /// U: five kinds of underwear, women in front, men behind; M: builds from slim to strong; C: the same bodies dressed.
    pub fn body(k: u16, i: i32) -> Ref<Person> {
        let p: Ref<Person> = Person::new();
        p.female.set(i < 5);
        let j: i32 = i % 5;
        p.hair.set(if p.female.get() { arr![0, 2, 6, 13, 9][j] } else { arr![1, 7, 5, 4, 8][j] });
        p.hair_color.set(Person::st().HAIRS[(i * 3 + 1) % 8]);
        p.skin.set(Person::st().SKINS[(j * 2 + (if p.female.get() { 0 } else { 1 })) % 7]);
        p.lashes.set(if p.female.get() { 2 } else { 0 });
        p.brows.set(if p.female.get() { 6 } else { 12 });
        p.beard.set(if p.female.get() { 0 } else { j });
        // H, h: heads with every slider in the middle, all low, all high and mixed, women or men
        if k as i32 == 'H' as u16 as i32 {
            p.hair.set(arr![11, 11, 11, 1, 11][j]);
            p.beard.set(0);
            p.ears.set(if j == 3 { 0 } else { 2 });
            p.skin.set(Person::st().SKINS[j % 3]);
            {
                let mut q: i32 = 0;
                while q < p.head.len() {
                    p.head.set(q, if j == 0 { 0. } else if j == 1 { -1. } else if j == 2 { 1. } else if j == 3 { 0. } else if q % 2 == 0 { 0.8 } else { -0.8 });
                    q += 1;
                }
            }
            return p;
        }
        // Y: the hairstyles from Tripo
        if k as i32 == 'Y' as u16 as i32 {
            p.hair.set(17 + j);
            p.beard.set(0);
            p.ears.set(j % 2 * 2);
            p.hair_color.set(Person::st().HAIRS[arr![1, 3, 6, 0, 9][j] % Person::st().HAIRS.len()]);
            return p;
        }
        if k as i32 == 'U' as u16 as i32 {
            p.under.set(j);
            p.under_color.set(Bare::st().COLORS[j]);
            return p;
        }
        p.under.set(1);
        p.under_color.set(Bare::st().COLORS[(j + 1) % 8]);
        let v: Arr<f64> = p.part.clone();
        match j {
            0 => {
                p.build.set(-0.9);
                v.set(0, -1.);
                v.set(2, -1.);
                v.set(12, -0.8);
                p.shoulders.set(-0.8);
            }
            1 => { v.set(0, 0.); }
            2 => {
                v.set(0, 1.);
                for q in 1..10 { v.set(q, 0.7); }
                p.shoulders.set(0.8);
                v.set(2, 0.);
                v.set(12, 0.4);
            }
            3 => {
                p.build.set(1.);
                v.set(0, -0.6);
                v.set(3, -0.9);
                v.set(2, 1.);
                v.set(12, 1.);
                p.hips.set(0.8);
            }
            _ => {
                v.set(0, 0.4);
                v.set(8, 1.);
                v.set(9, 1.);
                v.set(4, -0.8);
                p.hips.set(0.5);
                v.set(2, 0.6);
                v.set(12, 0.8);
                p.height.set(0.8);
            }
        }
        p
    }
    pub fn draw(B: &Ref<Bodies>, c: &Ref<Cast>, mt: &Arr<f32>, k: u16, i: i32, p: &Ref<Person>) {
        let mut p = p.clone();
        let hide: i32 = 0;
        let w: Arr<Ref<Wear>> = Arr::<Ref<Wear>>::new(5);
        if k as i32 >= '0' as u16 as i32 && k as i32 <= '2' as u16 as i32 || k as i32 == 'F' as u16 as i32 {
            let l: i32 = if k as i32 == 'F' as u16 as i32 { 2 } else { k as i32 - '0' as u16 as i32 };
            for s in wear::Slot::values().iter() {
                let a: Ref<Wear> = Wear::new(s, Lineup::st().MADE[l][i], Rarity::at(i), if i > 1 { wear::Boon::at(3 + i) } else { wear::Boon::NONE });
                if l == 0 { a.dye.set(Lineup::st().DYE[i]); } else if s == wear::Slot::CLOAK { a.dye.set(arr![0x6a5a48, 0x8a3a34, 0x2f5fa8, 0x4a2a78,
                    0xa82828][i]); }
                if a.line().ordinal() != l { println!("{}", &cat!("line ", a.line())); }
                w.set(s.ordinal(), a.clone());
            }
        }
        if k as i32 == 'C' as u16 as i32 {
            for s in wear::Slot::values().iter() {
                if s != wear::Slot::HEAD && s != wear::Slot::SHIELD {
                    w.set(s.ordinal(), Wear::new(s, Lineup::st().MADE[i % 3][i % 5], Rarity::at(i % 5), wear::Boon::NONE));
                    if s != wear::Slot::LEGS { w[s.ordinal()].clone().dye.set(Lineup::st().DYE[1 + i % 4]); }
                }
            }
        }
        let mut fit: i32 = if k as i32 == 'F' as u16 as i32 { 2 - i % 2 } else { 0 };
        let lk: Arr<i32> = Arr::<i32>::new(8);
        if k as i32 == 'F' as u16 as i32 { p = Person::folk(&Random::new((i * 77 + 5) as i64), (25 + i * 9) as f64); }
        p.looks(&lk);
        Face::new(i as i64).set(face::Feel::CALM).pack(&lk);
        if k as i32 == 'V' as u16 as i32 {
            p = Lineup::folk(i).p.clone();
            p.looks(&lk);
            let cu: i32 = 1 + i / 2 % 2;
            Face::new(i as i64).set(face::Feel::CALM).pack(&lk);
            while c.bare(cu, &p).is_null() || c.under(cu, &p).is_null() || !Figure::ready(c, -1, &p, &w, false) { Lineup::nap(); }
            Figure::draw_20(B, c, &c.get(&cat!("folk", 2 - cu + (if p.female.get() { 0 } else { 6 }))), -1, cu, 7, &p, &w, &Arr::<Str>::new(0), mt, -1, 0, &lk,
                0x4a7a5a, 0xe0b050, 0., 0., 0., 1., true);
            return;
        }
        // dressA: the eight painted sets; -Dq rarity, -Dfit body, -Dfrom first, -Dmade another metal for all
        if k as i32 == 'A' as u16 as i32 {
            let q: i32 = rt::text::setting_int(&s!("q"), 2);
            let made: i32 = rt::text::setting_int(&s!("made"), arr![23, 24, 5, 6, 13, 25, 26, 27][(i + rt::text::setting_int(&s!("from"), 0)) % 8]);
            fit = rt::text::setting_int(&s!("fit"), 0);
            for s in wear::Slot::values().iter() {
                if s != wear::Slot::CLOAK && s != wear::Slot::SHIELD {
                    w.set(s.ordinal(), Wear::new(s, made, Rarity::at(q), if q > 2 { wear::Boon::at(3 + i) } else { wear::Boon::NONE }));
                }
            }
            if fit > 0 { p = Person::folk(&Random::new((i * 77 + 5) as i64), (25 + i * 4) as f64); }
            p.looks(&lk);
        }
        while !Figure::ready(c, fit, &p, &w, false) { Lineup::nap(); }
        Figure::draw(B, c, &(if k as i32 == 'A' as u16 as i32 && fit > 0 { c.get(&cat!("folk", i % 6
            + (if p.female.get() { 0 } else { 6 }))) } else if k as i32 == 'F' as u16 as i32 { c.get(&cat!("folk", i
            + (if p.female.get() { 0 } else { 6 }))) } else { c.get(&s!("hero")) }), fit, &p, &w, &Arr::<Str>::new(0), mt, -1, 0, &lk, 0x4a7a5a, 0xe0b050, 0.,
            0., 0., 1., true);
    }
    /// People saved before heads had shapes, and before that before there were women and men, can still be read to the last byte.
    pub fn old_people() -> bool {
        {
            let end = attempt(|| -> Flow<bool> {
                let p: Ref<Person> = Person::random(&Random::new(4));
                let b: Output = Output::bytes();
                p.write(&b.clone());
                let all: Arr<i8> = b.to_byte_array();
                let mut ok: bool = true;
                // without heads, without women and men, and with heads but from before the voices could be chosen
                for k in 0..3 {
                    let voice: i32 = 4;
                    let cut: i32 = all.len() - voice - (if k == 2 { 0 } else { 8 + 8 * p.head.len() }) - (if k == 1 { 13 + 8 * p.part.len() } else { 0 });
                    let q: Buf = Buf::of(&all.copy_of(cut));
                    q.put_int_at(0, p.skin.get() | [1_i32 << 28, 0, 3_i32 << 28][k as usize]);
                    let i: Input = Input::of_arr(&q.array());
                    let r: Ref<Person> = Person::read(&i);
                    ok &= i.available() == 0 && r.name.peek().equals(&p.name.get()) && r.skin.get() == p.skin.get() && r.hair.get() == p.hair.get()
                        && (if k == 2 { Arr::same_all(&r.head, &p.head) && r.mien.get() == p.mien.get() && r.voice_set.get() == 0 } else { r.head[5] < 0. && r.mien.get() == 0 });
                }
                let c: Ref<Person> = p.copy();
                return Flow::Return(ok && Arr::same_all(&c.head, &p.head) && c.mien.get() == p.mien.get());
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => unreachable!(),
                Ok(Flow::Return(v)) => { return v; }
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Exception) => {
                    eprintln!("{}", e.trace());
                    return false;
                }
                Err(e) => e.throw(),
            }
        }
    }
    pub fn plain(lk: &Arr<i32>, f: face::Feel) {
        Person::new().looks(lk);
        Face::new(1).set(f).pack(lk);
    }
    pub fn shapes() -> i32 { Person::st().HEADS.len() }
    pub fn miens() -> i32 { Person::st().MIENS.len() }
    pub fn head(B: &Ref<Bodies>, c: &Ref<Cast>, mt: &Arr<f32>, folk: bool, i: i32, mut f: face::Feel, hair: bool) {
        let mut p: Ref<Person> = Person::new();
        if hair {
            p.hair.set(i);
            p.hair_color.set(Person::st().HAIRS[i % 13]);
            p.eyes.set(Person::st().EYES[i % 8]);
            p.lashes.set(2);
            p.paint.set(9);
            p.shade.set(Person::st().SHADES[i % 6]);
        }
        if Lineup::st().shape.get() >= 0 {
            p.head_from(Lineup::st().shape.get());
            p.hair.set(if Lineup::st().man.get() { arr![1, 7, 5, 0, 11, 7, 1, 10, 5, 7][i % 10] } else { arr![0, 6, 12, 3, 9, 2, 14, 4, 13, 8][i % 10] });
            p.hair_color.set(Person::st().HAIRS[i % 8]);
            p.skin.set(Person::st().SKINS[i % 6]);
            p.eyes.set(Person::st().EYES[i % 8]);
            p.female.set(!Lineup::st().man.get());
            if Lineup::st().man.get() {
                p.lashes.set(0);
                p.brows.set(11);
                p.beard.set(i % 6);
            } else { p.lashes.set(2); }
        }
        if Lineup::st().mien.get() >= 0 {
            p.mien.set(Lineup::st().mien.get());
            f = p.rest();
        }
        if folk { p = Person::folk(&Random::new((i * 131 + 3) as i64), (14 + i * 7 % 66) as f64); }
        let lk: Arr<i32> = Arr::<i32>::new(8);
        p.looks(&lk);
        Face::new(i as i64).set(f).pack(&lk);
        let w: Arr<Ref<Wear>> = Arr::<Ref<Wear>>::new(5);
        while !Figure::ready(c, if folk { 1 } else { 0 }, &p, &w, false) { Lineup::nap(); }
        Figure::draw(B, c, &c.get(&(if folk { cat!("folk", i % 6 + (if p.female.get() { 0 } else { 6 })) } else { s!("hero") })), if folk { -1 } else { 0 },
            &p, &w, &Arr::<Str>::new(0), mt, 2, 0, &lk, 0x4a7a5a, 0xe0b050, 0., 0., 0., 1., true);
    }
    pub fn nap() -> bool {
        { sleep(5); }
        true
    }
    pub fn piece(p: &Ref<relief::Piece>, head: i32) -> Ref<gear::Look> {
        let l: Ref<gear::Look> = gear::Look::new();
        l.mesh.set(Lineup::st().MESH.compute_if_absent(p.name.get(), |k: &Str| Relief::mesh(p, &Ref::NULL, &Default::default())));
        if head >= 0 { l.a.set(Arms::tint(Items::st().HEADS[head].color, p.head.get() as f64)); }
        l
    }
    pub fn a(l: &Ref<gear::Look>) -> i32 { l.a.get() }
    pub fn b(l: &Ref<gear::Look>) -> i32 { l.b.get() }
}

/// A villager for a picture.
#[derive(Default)]
#[repr(C)]
pub struct One { pub p: Ref<Person>, }
impl rt::Obj for One {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 454, name: "hp.Lineup$One", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.p, to); }
    fn same_(&self, o: &Self) -> Option<bool> { Some(rt::Key::same(&self.p, &o.p)) }
    fn hash_(&self) -> Option<i32> { Some(rt::key::mix(0, rt::Key::hash(&self.p))) }
}
#[allow(dead_code)]
impl One {
    pub fn new(p: &Ref<Person>) -> Ref<One> { Ref::new(One { p: p.clone() }) }
    pub fn into_(&self, q: &Ref<Pose>, n: i32) { self.p.into_(q); }
}

