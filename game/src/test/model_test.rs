#[allow(unused_imports)]
use crate::prelude::*;

/// Writes shapes of the game as GLB and OBJ, turned, scaled and moved at random, reads them back as if somebody had made them, and checks that they end up
/// where the originals are. ./run-test.sh hp.ModelTest folder
#[derive(Default)]
#[repr(C)]
pub struct ModelTest {}
impl rt::Obj for ModelTest {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 478, name: "hp.ModelTest", above: &[] };
}
/// What all of `ModelTest` share.
#[derive(Default)]
pub struct ModelTestStatics { pub bad: Var<i32>, }
static MODEL_TEST_STATICS: rt::shared::Statics<ModelTestStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl ModelTest {
    #[inline]
    pub fn st() -> &'static ModelTestStatics { MODEL_TEST_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static ModelTestStatics) {}
    pub fn new() -> Ref<ModelTest> {
        let it = Ref::<ModelTest>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn ok(s: &Str, g: bool) {
        if !g { ModelTest::st().bad.add(1); }
        println!("{}", &cat!(if g { s!("  ok    ") } else { s!("  FAIL  ") }, s));
    }
    pub fn main(a: &Arr<Str>) {
        let d: Path = Path::of(&a[0].clone());
        Files::create_directories(&d.resolve(&s!("models")));
        Pictures::st().dir.set(d.clone());
        Relief::load(&Path::of(&s!("res/gear")));
        let l: List<Ref<Case>> = List::new();
        let T: Arr<items::Type> = arr![items::Type::SWORD, items::Type::AXE, items::Type::SPEAR, items::Type::HAMMER, items::Type::PISTOL];
        for i in 0..T.len() {
            l.add(Case::new(&cat!("Iron ", T[i].label), &Gear::weapon(&items::Tool::new(T[i], 3, 0, 0)).mesh.get(), models::How::HELD, i == 2));
        }
        for s in arr![wear::Slot::HEAD, wear::Slot::CHEST, wear::Slot::LEGS, wear::Slot::FEET].iter() {
            let w: Ref<Wear> = Wear::new(s, 5, Rarity::COMMON, wear::Boon::NONE);
            let m: Ref<cast::Model> = Dress::wear(&Dress::st().HERO, s, wear::Line::PLATE, 0, 2, true);
            m.called.set(Arr::<Str>::new(0));
            m.finish(&s!("x"));
            l.add(Case::new(w.name.peek(), m.near.peek(), models::How::WORN, s == wear::Slot::FEET));
        }
        for id in arr![Blocks::CHEST, Blocks::BENCH, Blocks::DOOR, Blocks::TORCH, Blocks::BED, Props::BARREL, Props::ANVIL, Props::TABLE, Props::CHAIR,
            Props::SIGN].iter() {
            l.add(Case::new(&Items::st().DEF[id].name, &Gear::block(id).mesh.get(), models::How::UPRIGHT, false));
        }
        {
            let k: Ref<Cast> = Cast::new(&Jobs::new_1(12));
            {
                let mut i: i32 = 0;
                while i < 600 && k.all.get(&s!("wolf")).is_null() {
                    sleep(50);
                    i += 1;
                }
            }
            l.add(Case::new(&s!("wolf"), k.all.get(&s!("wolf")).near.peek(), models::How::WORN, false));
        }
        let r: Random = Random::new(9);
        for c in l.look() { ModelTest::write(&d.resolve(&s!("models")), c, &r); }
        let mut t: i64 = nano_time();
        let sheets: List<Buf> = Models::load(&d.resolve(&s!("models")), 6);
        print!("{}", say!(&s!("        read %d models in %d ms, %d sheets%n"), Models::names().size(), (nano_time() - t) / 1000000, sheets.size() / 2));
        ModelTest::ok(&s!("every model was read"), Models::names().size() >= l.size());
        if a.len() > 1 { return; }
        for c in l.look() {
            t = nano_time();
            let m: Ref<models::Made> = Models::fit(&c.name, &c.m, c.how);
            let ms: i64 = (nano_time() - t) / 1000000;
            if m.is_null() {
                ModelTest::ok(&cat!(c.name, " was found"), false);
                continue;
            }
            let n: i32 = c.m.v.peek().len() / 9;
            let k: i32 = m.near.v.peek().len() / 9;
            let mut sum: f64 = 0.;
            let mut size: f64 = 0.;
            let turn: f64 = 0.;
            let mut same: i32 = 0;
            let mut cnt: i32 = 0;
            {
                let mut i: i32 = 0;
                while i < n {
                    let mut best: f64 = 9e9;
                    let mut at: i32 = 0;
                    for j in 0..k {
                        let mut e: f64 = 0.;
                        for q in 0..3 {
                            let x: f64 = ModelTest::f(&c.m, i, q) - ModelTest::f(&m.near, j, q);
                            e += x * x;
                        }
                        if e < best {
                            best = e;
                            at = j;
                        }
                    }
                    sum += best.sqrt();
                    cnt += 1;
                    if c.m.bones.get() < 2 || c.m.v.peek()[i * 9 + 5] == m.near.v.peek()[at * 9 + 5] { same += 1; }
                    for q in 0_i32..3 { size = max(size, ModelTest::f(&c.m, i, q).abs()); }
                    i += max(1, n / 3000);
                }
            }
            ModelTest::ok(&say!(&s!("%s lies %.1f mm from the original on average, %d%% of the bones agree (%d ms, far %d of %d triangles)"), c.name,
                sum / cnt as f64 * 1000., same * 100 / cnt, ms, m.far.i.peek().len() / 3, m.near.i.peek().len() / 3), (sum / cnt as f64) < 0.008
                && same as f64 > cnt as f64 * 0.85);
        }
        println!("{}", &(if ModelTest::st().bad.get() == 0 { s!("all fine") } else { cat!(ModelTest::st().bad.get(), " bad") }));
        std::process::exit(ModelTest::st().bad.get());
    }
    pub fn f(m: &Ref<bodies::Mesh>, i: i32, k: i32) -> f64 { f32::from_bits(m.v.peek()[i * 9 + k] as u32) as f64 }
    pub fn write(d: &Path, c: &Ref<Case>, r: &Random) {
        let n: i32 = c.m.v.peek().len() / 9;
        let s: f64 = (r.next_double() * 6. - 3.).exp();
        let yaw: i32 = if c.how != models::How::HELD { 0 } else { r.next_int_below(4) };
        let roll: i32 = if c.how == models::How::HELD { r.next_int_below(4) } else { 0 };
        let mv: Arr<f64> = arr![r.next_double() * 9. * s, r.next_double() * 9. * s, -r.next_double() * 5. * s];
        let p: Arr<f32> = Arr::<f32>::new(n * 3);
        let uv: Arr<f32> = Arr::<f32>::new(n * 2);
        for i in 0..n {
            let mut x: f64 = ModelTest::f(&c.m, i, 0);
            let mut y: f64 = ModelTest::f(&c.m, i, 1);
            let mut z: f64 = ModelTest::f(&c.m, i, 2);
            for k in 0..yaw {
                let q: f64 = x;
                x = z;
                z = -q;
            }
            for k in 0..roll {
                let q: f64 = y;
                y = z;
                z = -q;
            }
            p.set(i * 3, (x * s + mv[0]) as f32);
            p.set(i * 3 + 1, (y * s + mv[1]) as f32);
            p.set(i * 3 + 2, (z * s + mv[2]) as f32);
            uv.set(i * 2, (ModelTest::f(&c.m, i, 0) * 2.3 + 0.5) as f32);
            uv.set(i * 2 + 1, (ModelTest::f(&c.m, i, 1) + ModelTest::f(&c.m, i, 2) + 0.2) as f32);
        }
        if c.obj {
            {
                let end = attempt(|| -> Flow<()> {
                    let w: Text = Text::new();
                    let end = attempt(|| -> Flow<()> {
                        w.append(&s!("# trial\n"));
                        for i in 0..n {
                            w.append(&cat!("v ", p[i * 3], " ", p[i * 3 + 1], " ", p[i * 3 + 2], " .8 .55 .3\n"));
                        }
                        {
                            let mut i: i32 = 0;
                            while i < c.m.i.peek().len() {
                                w.append(&cat!("f ", c.m.i.peek()[i] + 1, " ", c.m.i.peek()[i + 1] + 1, " ", c.m.i.peek()[i + 2] + 1, "\n"));
                                i += 3;
                            }
                        }
                        #[allow(unreachable_code)] Flow::On
                    });
                    Files::write_string(&d.resolve(&cat!(&c.name, ".obj")), &w.to_str());
                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                    #[allow(unreachable_code)] Flow::On
                });
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
            }
            return;
        }
        let im: Board = Board::new(256, 256);
        for y in 0..256 {
            for x in 0..256 { im.set_rgb(x, y, if x / 32 + y / 32 & 1 == 0 { 0x3f8fd0 } else { 0xf0c040 }); }
        }
        let png: Output = Output::bytes();
        png.write(&Arr::from_vec(im.png().into_iter().map(|b| b as i8).collect()));
        let pn: i32 = p.len() * 4;
        let un: i32 = uv.len() * 4;
        let in_: i32 = c.m.i.peek().len() * 4;
        let gn: i32 = png.size();
        let b: Buf = Buf::new_big(pn + un + in_ + gn + 3 & !3).little();
        for v in p.iter() { b.put_float(v); }
        for v in uv.iter() { b.put_float(v); }
        for v in c.m.i.get().iter() { b.put_int(v); }
        b.put_bytes(&png.to_byte_array());
        let mut js: Str = cat!("{\"asset\":{\"version\":\"2.0\"},\"scene\":0,\"scenes\":[{\"nodes\":[0]}],\"nodes\":[{\"mesh\":0}],\"meshes\":[{\"primitives\":[{\"attributes\":{\"POSITION\":0,\"TEXCOORD_0\":1},\"indices\":2,\"material\":0}]}],\"materials\":[{\"pbrMetallicRoughness\":{\"baseColorTexture\":{\"index\":0},\"roughnessFactor\":0.35,\"metallicFactor\":0.8}}],\"textures\":[{\"source\":0}],\"images\":[{\"bufferView\":3,\"mimeType\":\"image/png\"}],\"accessors\":[{\"bufferView\":0,\"componentType\":5126,\"count\":", n, ",\"type\":\"VEC3\"},{\"bufferView\":1,\"componentType\":5126,\"count\":", n, ",\"type\":\"VEC2\"},{\"bufferView\":2,\"componentType\":5125,\"count\":", c.m.i.peek().len(), ",\"type\":\"SCALAR\"}],\"bufferViews\":[{\"buffer\":0,\"byteOffset\":0,\"byteLength\":", pn, "},{\"buffer\":0,\"byteOffset\":", pn, ",\"byteLength\":", un, "},{\"buffer\":0,\"byteOffset\":", pn + un, ",\"byteLength\":", in_, "},{\"buffer\":0,\"byteOffset\":", pn + un + in_, ",\"byteLength\":", gn, "}],\"buffers\":[{\"byteLength\":", b.capacity(), "}]}");
        while js.len() % 4 != 0 { js = cat!(js, " "); }
        let j: Arr<i8> = js.get_bytes();
        let o: Buf = Buf::new_big(28 + j.len() + b.capacity()).little();
        o.put_int(0x46546c67).put_int(2).put_int(o.capacity()).put_int(j.len()).put_int(0x4e4f534a).put_bytes(&j).put_int(b.capacity()).put_int(0x4e4942).put_bytes(&b.array());
        Files::write(&d.resolve(&cat!(c.name, ".glb")), &o.array());
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Case {
    pub name: Str,
    pub m: Ref<bodies::Mesh>,
    pub how: models::How,
    pub obj: bool,
}
impl rt::Obj for Case {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 479, name: "hp.ModelTest$Case", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.m, to);
        rt::cycles::see(&self.how, to);
    }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.name, &o.name) && rt::Key::same(&self.m, &o.m) && rt::Key::same(&self.how, &o.how) && rt::Key::same(&self.obj, &o.obj))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.name)), rt::Key::hash(&self.m)), rt::Key::hash(&self.how)),
            rt::Key::hash(&self.obj)))
    }
}
#[allow(dead_code)]
impl Case {
    pub fn new(name: &Str, m: &Ref<bodies::Mesh>, how: models::How, obj: bool) -> Ref<Case> { Ref::new(Case { name: name.clone(), m: m.clone(), how, obj }) }
}

