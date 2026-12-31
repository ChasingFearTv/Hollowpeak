#[allow(unused_imports)]
use crate::prelude::*;

/// Models somebody made elsewhere (GLB, glTF, OBJ), found by name in art/models. A model is turned, sized and placed so that it lies as closely as possible on
/// the shape the game has for the
/// same thing, and takes over how that shape follows the bones. Its colours, relief, shine and light go into the picture sheets that all painted things share.
pub struct Models;
/// What all of `Models` share.
#[derive(Default)]
pub struct ModelsStatics {
    pub ALL: Fin<Map<Str, Ref<Raw>>>,
    /// Models something in the game has asked for.
    pub asked: Fin<Set<Str>>,
    // Each leg should share the floor. Fit the rigid tilt first, then correct only the
    // remaining tiny differences in the feet, tapering the change out below the seat.
    pub FLOOR: Fin<Set<Str>>,
}
static MODELS_STATICS: rt::shared::Statics<ModelsStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Models {
    pub const S: i32 = 4096;
    pub const GUTTER: i32 = 8;
    #[inline]
    pub fn st() -> &'static ModelsStatics { MODELS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static ModelsStatics) {
        Fin::init(&st.ALL, Map::new());
        Fin::init(&st.asked, Set::new());
        Fin::init(&st.FLOOR, Set::new());
        {
            for name in s!("Anvil|Apothecary Drawers|Apple Arbor|Bakers Island|Barrel|Bead Chest|Bead Exchange|Bed|Bee Bath|Beehive|Berry Barrow|Bone Altar|Book Nook|Braided Footstool|Brazier|Bread Counter|Butter Churn|Cat Hearth Basket|Cauldron|Chair|Chest|Chimney Pot|Cistern Fountain|Clay Pantry|Clover Desk|Copper Soaking Tub|Cottage Clock|Crate|Crypt Mirror|Duck House|Echo Seat|Emberhide Drum|Enchanter|Fish Rack|Fletchers Rack|Flower Box|Founder's Statue|Frost Reliquary|Furnace|Garden Swing|Glowcap Nursery|Grindstone|Harp|Hay Bale|Hearth Table|Heat Basin|Herbalists Table|Honeycomb Hutch|Inglenook Hearth|Iron Cookstove|Jailers Cage|Lavender Press|Lectern|Longtail Bench|Loom|Map Table|Market Crate|Masons Block|Meadow Bed|Memory Arch|Mending Basket|Mineral Loom|Mossy Washstand|Mourning Settee|Mouse Pantry|Mushroom Stall|Orchard Sideboard|Ossuary Urn|Otter Dock|Painted Vases|Pantry Cupboard|Pigeon Loft|Pilgrim Cot|Pine Cradle|Porridge Bench|Potted Shrub|Potter's Wheel|Potters Kiln|Pumpkin Chair|Quilt Ladder|Quilted Rocker|Raven Bureau|Reed Partition|Resting Pool|Rosehip Range|Rosewood Vanity|Round Tea Table|Sacks of Grain|Saint Reliquary|Shepherds Rest|Slipper Bench|Spindle Wheel|Splitback Chair|Spring Reservoir|Stacked Firewood|Stillroom Bench|Stone Coffin|Sunbeam Screen|Table|Tanners Frame|Tavern Tap|Throne|Tithe Coffer|Tombstone|Trough|Vesper Wardrobe|Vigil Kneeler|Village Bell|Warmstone Bed|Weapon Rack|Well Beacon|Willow Loveseat|Wishing Well|Workbench").split(&s!("[|]")).iter() { Models::st().FLOOR.add(Pictures::key(&name)); }
        }
    }
    pub fn has(name: &Str) -> bool { Models::st().ALL.contains_key(&Pictures::key(name)) }
    pub fn names() -> Set<Str> { Set::copy(&Models::st().ALL.keys()) }
    // ------------------------------------------------------------------ files
    /// Reads every model in the folder. first: number of the first free sheet. Returns the new sheets, a pair of pictures each.
    pub fn load(dir: &Path, first: i32) -> List<Buf> {
        let files: List<Path> = List::new();
        if Files::is_directory(dir) {
            {
                let end = attempt(|| -> Flow<()> {
                    let q: List<Path> = Files::walk(dir, 3);
                    let end = attempt(|| -> Flow<()> {
                        for p in q.sorted().iter() {
                            let n: Str = p.to_str().to_lower_case();
                            if n.matches(&s!(".*\\.(glb|gltf|obj)")) { files.add(p.clone()); } else if n.matches(&s!(".*\\.(fbx|stl|usdz|blend|dae|3mf|ply)")) { Log::info(&cat!("model not read, save it as GLB: ", p.get_file_name())); }
                        }
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                    #[allow(unreachable_code)] Flow::On
                });
                match end {
                    Ok(Flow::On) => {}
                    #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                    Err(e) if e.is(Catch::Io) => { Log::error(&s!("models"), &e); }
                    Err(e) => e.throw(),
                }
            }
        }
        if files.is_empty() { return List::new(); }
        let t0: i64 = nano_time();
        let got: List<Ref<Raw>> = files.parallel().map(|p: &Path| {
            {
                let end = attempt(|| -> Flow<Ref<Raw>> {
                    let n: Str = p.get_file_name().to_str();
                    let r: Ref<Raw> = if n.to_lower_case().ends_with(&s!(".obj")) { Models::obj(p) } else { Models::gltf(p) };
                    r.name.set(Pictures::key(&n.substring_to(0, n.last_index_of('.' as u16 as i32))));
                    let sk: Path = p.resolve_sibling(&cat!(n.substring_to(0, n.last_index_of('.' as u16 as i32)), ".skin"));
                    if Files::exists(&sk) {
                        Models::skin(&r, &sk);
                        for q in r.skin.peek().slice() { q.whole.set(true); }
                    }
                    if r.bone.peek().is_null() && Models::st().FLOOR.contains(&r.name.get()) { Models::level(r.v.peek()); }
                    if r.tri.peek().len() < 3 { Ex::text(ExKind::Io, &s!("it has no triangles")).throw(); }
                    return Flow::Return(Models::thin(&r, 90000));
                    #[allow(unreachable_code)] Flow::On
                });
                match end {
                    Ok(Flow::On) => unreachable!(),
                    Ok(Flow::Return(v)) => { return v; }
                    #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                    Err(e) if e.is(Catch::Exception) => {
                        Log::error(&cat!("model ", p.get_file_name(), ": ", e.get_message()), &Ex::NULL);
                        return Ref::NULL;
                    }
                    Err(e) => e.throw(),
                }
            }
        }).filter(|a0: &Ref<Raw>| !Any::of(a0.clone()).is_null());
        let t1: i64 = nano_time();
        let l: List<Ref<Surface>> = List::new();
        let mut props: i32 = 0;
        for r in got.look() {
            if !Models::st().ALL.put_if_absent(r.name.get(), r.clone()).is_null() { continue; }
            let family: PropMaterial = if r.bone.peek().is_null() { PropMaterial::of(r.name.peek()) } else { PropMaterial::NULL };
            if !family.is_null() { props += 1; }
            let limit: i32 = if family.is_null() { 1024 } else { family.limit(r.name.peek()) };
            {
                let mut i: i32 = 0;
                while i < r.skin.peek().len() {
                    let q: Ref<Surface> = r.skin.peek()[i].clone();
                    q.name.set(cat!(r.name.get(), i));
                    let mut m: i32 = 16;
                    for image in arr![q.base.get(), q.normal.get(), q.rough.get(), q.light.get()].iter() {
                        if !image.is_null() { m = max(m, max(image.w.get(), image.h.get())); }
                    }
                    q.size.set(min(limit, highest_one_bit(m * 2 - 1)));
                    if !family.is_null() {
                        q.material.set(family.packed(r.name.peek(), q.size.get(), !q.rough.peek().is_null() && q.metal.get() > 0.));
                    }
                    l.add(q.clone());
                    i += 1;
                }
            }
        }
        Log::info(&cat!(props, " props using shared materials"));
        l.sort(|a: &Ref<Surface>, b: &Ref<Surface>| b.size.get() - a.size.get());
        // large ones first, each at a multiple of its own size: that fills the sheets without gaps
        let mut at: i64 = 0;
        for q in l.look() {
            let mut c: i64 = at;
            at += q.size.get() as i64 * q.size.get() as i64;
            q.sheet.set((c / (Models::S as i64 * Models::S as i64)) as i32);
            c %= Models::S as i64 * Models::S as i64;
            let mut x: i32 = 0;
            let mut y: i32 = 0;
            for b in 0..13 {
                x |= ((c >> 2 * b & 1) as i32) << b;
                y |= ((c >> 2 * b + 1 & 1) as i32) << b;
            }
            q.u.set(x as f64);
            q.v.set(y as f64);
        }
        let n: i32 = ((at + Models::S as i64 * Models::S as i64 - 1) / (Models::S as i64 * Models::S as i64)) as i32;
        if first + n > 200 {
            Log::error(&s!("too many models"), &Ex::NULL);
            Models::st().ALL.clear();
            return List::new();
        }
        let out: List<Buf> = List::new();
        for i in 0..n {
            out.add(Buf::new(Models::S * Models::S * 4));
            out.add(Buf::new(Models::S * Models::S));
        }
        let code: i64 = Store::code(&arr![s!("engine::anim::models"), s!("engine::gfx::pictures")]);
        l.parallel().for_each(|q: &Ref<Surface>| {
            Models::lay(q, code, &out.get(q.sheet.get() * 2), &out.get(q.sheet.get() * 2 + 1));
            q.sheet.add(first);
            let g: f64 = q.gutter() as f64;
            q.w.set((q.size.get() as f64 - 2. * g) / Models::S as f64);
            q.u.set((q.u.get() + g) / Models::S as f64);
            q.v.set((q.v.get() + g) / Models::S as f64);
            q.base.set(q.normal.put(q.rough.put(q.light.put(Ref::NULL))));
        });
        Log::info(&cat!(Models::st().ALL.size(), " models read, ", n, " sheets, ", (t1 - t0) / 1000000, " + ", (nano_time() - t1) / 1000000, " ms"));
        out
    }
    pub fn feet(v: &Arr<f32>, b: &Arr<f32>) -> Arr<i32> {
        let cross: Arr<i32> = arr![-1, -1, -1, -1];
        for i in (0..v.len()).step_by(8) {
            let j: i32 = (if v[i] * 2. < b[0] + b[3] { 0 } else { 1 }) + (if v[i + 2] * 2. < b[2] + b[5] { 0 } else { 2 });
            if cross[j] < 0 || v[i + 1] < v[cross[j] + 1] { cross.set(j, i); }
        }
        cross
    }
    pub fn level(v: &Arr<f32>) {
        let mut b: Arr<f32> = Models::box__2(v, 8);
        let h: f64 = (b[4] - b[1]) as f64;
        let bottom: f64 = b[1] as f64;
        let span: f64 = max(h, max(b[3] - b[0], b[5] - b[2]) as f64);
        for pass in 0..3 {
            let foot: Arr<i32> = Models::feet(v, &b);
            let mut x: f64 = 0.;
            let mut y: f64 = 0.;
            let mut z: f64 = 0.;
            for i in foot.iter() {
                if i < 0 || (v[i + 1] - b[1]) as f64 > span * 0.13 { return; }
                x += (v[i] / 4.) as f64;
                y += (v[i + 1] / 4.) as f64;
                z += (v[i + 2] / 4.) as f64;
            }
            let mut xx: f64 = 0.;
            let mut zz: f64 = 0.;
            let mut xz: f64 = 0.;
            let mut xy: f64 = 0.;
            let mut zy: f64 = 0.;
            for i in foot.iter() {
                let u: f64 = v[i] as f64 - x;
                let w: f64 = v[i + 2] as f64 - z;
                xx += u * u;
                zz += w * w;
                xz += u * w;
                xy += u * (v[i + 1] as f64 - y);
                zy += w * (v[i + 1] as f64 - y);
            }
            let det: f64 = xx * zz - xz * xz;
            if det < span * span * span * span * 0.00002 { break; }
            let a: f64 = (xy * zz - zy * xz) / det;
            let c: f64 = (zy * xx - xy * xz) / det;
            if hypot(a, c) < 0.001 || hypot(a, c) > 0.20 { break; }
            let q: Arr<f64> = Q::between(-a, 1., -c, 0., 1., 0.);
            for i in (0..v.len()).step_by(8) {
                for j in (i..i + 6).step_by(3) {
                    let p: Arr<f64> = Q::rot(&q, v[j] as f64, v[j + 1] as f64, v[j + 2] as f64);
                    for k in 0..3 { v.set(j + k, p[k] as f32); }
                }
            }
            b = Models::box__2(v, 8);
        }
        let mut cut: f64 = 0.;
        for i in Models::feet(v, &b).iter() {
            if i >= 0 { cut = max(cut, (v[i + 1] - b[1]) as f64); }
        }
        cut = min(cut, 0.08 * h);
        let fade: f64 = max(h * 0.20, cut * 3.);
        for i in (1..v.len()).step_by(8) {
            let t: f64 = (v[i] - b[1]) as f64;
            v.set(i, (bottom + max(0., t - cut * clamp(1. - (t - cut) / fade, 0., 1.))) as f32);
        }
    }
    pub fn skin(r: &Ref<Raw>, f: &Path) {
        let a: Arr<i8> = Files::read_all_bytes(f);
        let mut e: i32 = 0;
        while a[e] as i32 != '\n' as u16 as i32 { e += 1; }
        let h: Map<Str, Any> = Json::map(&Json::read(&Str::bytes(&a.copy_of_range(0, 0 + e))));
        let n: i32 = Json::in_(&h.get(&s!("count")), 0);
        if n != r.col.peek().len() { Ex::text(ExKind::Io, &s!("its .skin belongs to another model")).throw(); }
        r.names.set(Json::list(&h.get(&s!("bones"))).map(|a0: &Any| a0.to_str()).to_arr());
        r.size.set(Json::map(&h.get(&s!("size"))));
        r.joints.set(Json::map(&h.get(&s!("joints"))));
        r.add.set(h.get(&s!("add")));
        r.full.set(!h.get(&s!("full")).is_null());
        r.bone.set(Arr::<i32>::new(n));
        r.pull.set(Arr::<i32>::new(n));
        r.part.set(Arr::<i32>::new(n));
        let b: Buf = Buf::of(&a).little();
        for i in 0..n {
            let o: i32 = e + 1 + i * 10;
            r.bone.get().set(i, b.get_int_at(o));
            r.pull.get().set(i, b.get_int_at(o + 4));
            r.part.get().set(i, b.get_at(o + 8) as i32 & 31 | (b.get_at(o + 9) as i32 & 31) << 5 | (b.get_at(o + 8) as i32 >> 5 & 3) << 10);
        }
        // The original horse skin has just one tint. Split the tail and the crest behind
        // the neck before reducing the mesh so both detail levels keep the same colours.
        if f.get_file_name().to_str().equals_ignore_case(&s!("Horse.skin")) {
            r.full.set(true);
            for i in 0..n {
                let bone: Str = r.names.peek()[r.bone.peek()[i] & 255].clone();
                let y: f32 = r.v.peek()[8 * i + 1];
                let z: f32 = r.v.peek()[8 * i + 2];
                let crest: bool = y as f64 > 1.22 && z as f64 > 0.16 && (z as f64) < 0.36 + (y as f64 - 1.22) * 0.98 && (y as f64) < 1.67;
                if r.part.peek()[i] >> 10 == 1 && (bone.starts_with(&s!("tail")) || crest) { r.part.peek().set(i, r.part.peek()[i] & 1023 | 2_i32 << 10); }
            }
        }
    }
    /// Only the measures of a body, for tests without pictures.
    pub fn measures(name: &Str, size: &Map<Str, Any>, joints: &Map<Str, Any>) {
        let r: Ref<Raw> = Raw::new();
        r.name.set(Pictures::key(name));
        r.size.set(size.clone());
        r.joints.set(joints.clone());
        Models::st().ALL.put_quiet(r.name.get(), r.clone());
    }
    /// Whether this model takes a creature's colour as it is.
    pub fn full(name: &Str) -> bool {
        let r: Ref<Raw> = Models::st().ALL.get(&Pictures::key(name));
        !r.is_null() && r.full.get()
    }
    /// The measures of a body that brings its own bones, or null.
    pub fn size(name: &Str) -> Map<Str, Any> {
        let r: Ref<Raw> = Models::st().ALL.get(&Pictures::key(name));
        if r.is_null() { Map::NULL } else { r.size.get() }
    }
    /// Least and largest x, y and z of a model as it lies in its file.
    pub fn box_(name: &Str) -> Arr<f64> {
        let r: Ref<Raw> = Models::st().ALL.get(&Pictures::key(name));
        let b: Arr<f64> = arr![1e9, 1e9, 1e9, -1e9, -1e9, -1e9];
        if !r.is_null() {
            {
                let mut i: i32 = 0;
                while i < r.v.peek().len() {
                    for k in 0..3 {
                        b.set(k, min(b[k], r.v.peek()[i + k] as f64));
                        b.set(k + 3, max(b[k + 3], r.v.peek()[i + k] as f64));
                    }
                    i += 8;
                }
            }
        }
        b
    }
    /// Where its bones are.
    pub fn joints(name: &Str) -> Map<Str, Arr<f64>> {
        let r: Ref<Raw> = Models::st().ALL.get(&Pictures::key(name));
        let o: Map<Str, Arr<f64>> = Map::new();
        if !r.is_null() && !r.joints.peek().is_null() {
            for e in r.joints.peek().entries().iter() { o.put_quiet(e.get_key(), Json::list(&e.get_value()).map(|x: &Any| Json::num(x, 0.)).to_arr()); }
        }
        o
    }
    /// Gives a two-legged body the measures its model was made for.
    pub fn measure(name: &Str, b: &Ref<Biped>) -> bool {
        let m: Map<Str, Any> = Models::size(name);
        if m.is_null() || !m.contains_key(&s!("torso")) { return false; }
        b.leg.set(Json::num(&m.get(&s!("leg")), 0.));
        b.torso.set(Json::num(&m.get(&s!("torso")), 0.));
        b.shoulder.set(Json::num(&m.get(&s!("shoulder")), 0.));
        b.arm.set(Json::num(&m.get(&s!("arm")), 0.));
        b.neck.set(Json::num(&m.get(&s!("neck")), 0.));
        b.head.set(Json::num(&m.get(&s!("head")), 0.));
        b.hip_w.set(Json::num(&m.get(&s!("hipW")), 0.));
        b.foot.set(Json::num(&m.get(&s!("foot")), 0.));
        b.knee.set(Json::num(&m.get(&s!("knee")), 0.535));
        b.ankle.set(Json::num(&m.get(&s!("ankle")), 0.085));
        b.hand.set(Json::num(&m.get(&s!("hand")), 1.));
        true
    }
    /// A model with its own bones, on the skeleton of the game. Null if there is none.
    pub fn bound(name: &Str, rig: &Ref<Rig>) -> Ref<Made> {
        let key: Str = Pictures::key(name);
        let r: Ref<Raw> = Models::st().ALL.get(&key);
        if r.is_null() || r.names.peek().is_null() { return Ref::NULL; }
        Models::st().asked.add(key.clone());
        for o in Json::list(r.add.peek()).iter() {
            let q: List<Any> = Json::list(&o);
            let n: Str = q.get(0).take::<Str>();
            let a: Arr<f64> = Models::joints(name).get(&n);
            if rig.find(&n) >= 0 || a.is_null() { continue; }
            let up: i32 = rig.find(&q.get(1).take::<Str>());
            rig.bone(&n, &q.get(1).take::<Str>(), &arr![a[0], a[1], a[2], a[3], a[4], a[5], Json::num(&q.get(2), 0.03)]);
            if n.equals(&s!("tail1")) && rig.find(&s!("armL")) < 0 || rig.bones.at(up).soft.get() { rig.soft(); }
        }
        let to: Arr<i32> = Arr::<i32>::new(r.names.peek().len());
        for i in 0..to.len() {
            if r.names.peek()[i].equals(&s!("jaw")) && rig.find(&s!("jaw")) < 0 {
                let a: Arr<f64> = Models::joints(name).get(&s!("jaw"));
                if !a.is_null() { rig.bone(&s!("jaw"), &s!("head"), &arr![a[0], a[1], a[2], a[3], a[4], a[5], 0.02]); }
            }
            to.set(i, rig.find(&r.names.peek()[i]));
            if to[i] < 0 {
                Log::error(&cat!("model ", name, ": no bone ", r.names.peek()[i].clone()), &Ex::NULL);
                return Ref::NULL;
            }
        }
        let half: Arr<i32> = rig.halves();
        let m: Arr<f64> = Models::id();
        let like: Ref<bodies::Mesh> = bodies::Mesh::new(&Arr::<i32>::new(0), &Arr::<i32>::new(0), rig.size());
        let near: Ref<bodies::Mesh> = Models::build(&r, &m, &like, &Arr::<f32>::new(0), How::UPRIGHT);
        let mut far: Ref<bodies::Mesh> = Ref::NULL;
        let q: Ref<Raw> = Models::thin(&r, 7000);
        far = Models::build(&q, &m, &like, &Arr::<f32>::new(0), How::UPRIGHT);
        let mut k: i32 = 0;
        for z in arr![near.clone(), far.clone()].iter() {
            let s: Ref<Raw> = if rt::num::inc(&mut k) == 0 { r.clone() } else { q.clone() };
            {
                let mut i: i32 = 0;
                while i < s.bone.peek().len() {
                    let mut b: i32 = 0;
                    for c in 0..4 { b |= to[s.bone.peek()[i] >> c * 8 & 255] << c * 8; }
                    let bw: i64 = Models::bend(rig, &half, b, s.pull.peek()[i]);
                    z.v.peek().set(i * 9 + 5, bw as i32);
                    z.v.peek().set(i * 9 + 6, (bw as u64 >> 32) as i64 as i32);
                    z.v.peek().set(i * 9 + 7, z.v.peek()[i * 9 + 7] & !4095 | s.part.peek()[i]);
                    i += 1;
                }
            }
        }
        Made::new(&near, &far, &Models::box__2(&arr![0., 0., 0.], 3))
    }
    /// Hands the skin around a joint over to the joint between: where two bones held it, now the nearer one and the one half-way do.
    pub fn bend(rig: &Ref<Rig>, half: &Arr<i32>, b: i32, w: i32) -> i64 {
        let id: Arr<i32> = Arr::<i32>::new(4);
        let v: Arr<i32> = Arr::<i32>::new(4);
        for c in 0..4 {
            id.set(c, b >> c * 8 & 255);
            v.set(c, w >> c * 8 & 255);
        }
        let done: Arr<bool> = Arr::<bool>::new(4);
        for c in 0..4 {
            if v[c] == 0 || done[c] || id[c] >= half.len() || half[id[c]] < 0 { continue; }
            let up: i32 = rig.bones.at(id[c]).parent.get();
            for a in 0..4 {
                if a != c && id[a] == up && v[a] > 0 && !done[a] {
                    let all: i32 = v[a] + v[c];
                    let less: i32 = min(v[a], v[c]);
                    let far: i32 = if v[a] < v[c] { a } else { c };
                    let near: i32 = if far == a { c } else { a };
                    id.set(far, half[id[c]]);
                    v.set(far, 2 * less);
                    v.set(near, all - 2 * less);
                    done.set(a, done.put(c, true));
                    break;
                }
            }
        }
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        for c in 0..4 {
            x |= id[c] << c * 8;
            y |= v[c] << c * 8;
        }
        x as i64 & 0xffffffff | (y as i64) << 32
    }
    /// Puts the pictures of a surface on their place on the sheet: from the last start if they are still the same, or painted now.
    pub fn lay(q: &Ref<Surface>, code: i64, c: &Buf, m: &Buf) {
        let Z: i32 = q.size.get();
        let h: i32 = Z / 2;
        let X: i32 = q.u.get() as i32;
        let Y: i32 = q.v.get() as i32;
        let k: Crc = Crc::new();
        for p in arr![q.base.get(), q.normal.get(), q.rough.get(), q.light.get()].iter() {
            if !p.is_null() { k.update(&p.file); }
            k.update_one(if p.is_null() { 1 } else { 2 });
        }
        k.update(&cat!(Z, " ", q.roughness.get(), " ", q.metal.get(), " ", cat!(&q.shines.get()), q.whole.get()).get_bytes());
        let z: Arr<Arr<i8>> = Store::get(&cat!("paint_", q.name.get()), if code == 0 { 0 } else { code * 31 + k.get_value() }, &{
            let q = q.clone();
            fun!(move || {
                let a: Buf = Buf::new_big(Z * Z * 4);
                let b: Buf = Buf::new_big(h * h * 4);
                Models::paint(&q, &a, &b);
                return arr![a.array(), b.array()];
            })
        });
        for y in 0..Z { c.put_bytes_at((X + (Y + y) * Models::S) * 4, &z[0].clone(), y * Z * 4, Z * 4); }
        for y in 0..h { m.put_bytes_at((X / 2 + (Y / 2 + y) * (Models::S / 2)) * 4, &z[1].clone(), y * h * 4, h * 4); }
    }
    pub fn paint(q: &Ref<Surface>, c: &Buf, m: &Buf) {
        let base: Ref<pictures::Img> = if q.base.peek().is_null() { Ref::NULL } else { q.base.peek().open() };
        let light: Ref<pictures::Img> = if q.light.peek().is_null() { Ref::NULL } else { q.light.peek().open() };
        let normal: Ref<pictures::Img> = if q.normal.peek().is_null() { Ref::NULL } else { q.normal.peek().open() };
        let rougher: Ref<pictures::Img> = if q.rough.peek().is_null() { Ref::NULL } else { q.rough.peek().open() };
        let Z: i32 = q.size.get();
        let g: i32 = q.gutter();
        let in_: i32 = Z - 2 * g;
        let b: Ref<pictures::Img> = if base.is_null() { Ref::NULL } else { Pictures::scale(&base, in_, in_) };
        let li: Ref<pictures::Img> = if light.is_null() { Ref::NULL } else { Pictures::scale(&light, in_, in_) };
        for y in 0..Z {
            for x in 0..Z {
                let i: i32 = max(0, min(in_ - 1, x - g)) + max(0, min(in_ - 1, y - g)) * in_;
                let col: i32 = if b.is_null() { 0xffffffff_u32 as i32 } else { b.p[i] };
                let e: i32 = if li.is_null() { 0xffffff } else { li.p[i] };
                let r: f64 = (e >> 16 & 255) as f64 * q.shines.peek()[0];
                let G: f64 = (e >> 8 & 255) as f64 * q.shines.peek()[1];
                let B: f64 = (e & 255) as f64 * q.shines.peek()[2];
                let glow: f64 = min(255., max(r, max(G, B)));
                let mut R0: i32 = col >> 16 & 255;
                let mut G0: i32 = col >> 8 & 255;
                let mut B0: i32 = col & 255;
                if glow > 12. {
                    let t: f64 = min(1., glow / 160.);
                    R0 = min(255., R0 as f64 * (1. - t) + r * t) as i32;
                    G0 = min(255., G0 as f64 * (1. - t) + G * t) as i32;
                    B0 = min(255., B0 as f64 * (1. - t) + B * t) as i32;
                }
                let o: i32 = (x + y * Z) * 4;
                c.put_at(o, R0 as i8).put_at(o + 1, G0 as i8).put_at(o + 2, B0 as i8).put_at(o + 3, glow as i32 as i8);
            }
        }
        let h: i32 = Z / 2;
        let hg: i32 = g / 2;
        let hin: i32 = h - 2 * hg;
        let nm: Ref<pictures::Img> = if normal.is_null() { Ref::NULL } else { Pictures::scale(&normal, hin, hin) };
        let ro: Ref<pictures::Img> = if rougher.is_null() { Ref::NULL } else { Pictures::scale(&rougher, hin, hin) };
        let lb: Ref<pictures::Img> = if !nm.is_null() || base.is_null() { Ref::NULL } else { Pictures::scale(&base, hin, hin) };
        for y in 0..h {
            for x in 0..h {
                let px: i32 = max(0, min(hin - 1, x - hg));
                let py: i32 = max(0, min(hin - 1, y - hg));
                let i: i32 = px + py * hin;
                let mut sx: f64 = 0.;
                let mut sy: f64 = 0.;
                if !nm.is_null() {
                    let k: i32 = nm.p[i];
                    let nx: f64 = (k >> 16 & 255) as f64 / 127.5 - 1.;
                    let ny: f64 = (k >> 8 & 255) as f64 / 127.5 - 1.;
                    let nz: f64 = max(0.25, (k & 255) as f64 / 127.5 - 1.);
                    sx = -nx / nz / 0.75;
                    sy = ny / nz / 0.75;
                } else if !lb.is_null() {
                    // no relief given: a little from light and dark
                    sx = (Models::lum(lb.p[min(hin - 1, px + 1) + py * hin]) - Models::lum(lb.p[max(0, px - 1) + py * hin])) * 0.9;
                    sy = (Models::lum(lb.p[px + min(hin - 1, py + 1) * hin]) - Models::lum(lb.p[px + max(0, py - 1) * hin])) * 0.9;
                }
                let rough: f64 = q.roughness.get() * (if ro.is_null() { 1. } else { (ro.p[i] >> 8 & 255) as f64 / 255. });
                let metal: f64 = q.metal.get() * (if ro.is_null() { 1. } else { (ro.p[i] & 255) as f64 / 255. });
                let shine: f64 = min(1., (1. - rough).powf(1.1) * (0.75 + 0.35 * metal) + 0.10 * metal);
                let o: i32 = (x + y * h) * 4;
                m.put_at(o, Models::slope(sx)).put_at(o + 1, Models::slope(sy)).put_at(o + 2, (if ro.is_null() || q.whole.get() { 255 } else { max(0, min(255,
                    ((ro.p[i] & 255) - 70) * 3)) }) as i8).put_at(o + 3, (shine * 255.) as i32 as i8);
            }
        }
    }
    pub fn slope(s: f64) -> i8 { max(0., min(255., 128. + 120. * s)) as i32 as i8 }
    pub fn lum(c: i32) -> f64 {
        ((c >> 16 & 255) as f64 * 0.3 + (c >> 8 & 255) as f64 * 0.59 + (c & 255) as f64 * 0.11) / 255.
    }
    pub fn picture(a: &Arr<i8>) -> Ref<pictures::Img> {
        let in_: Buf = Buf::new(a.len());
        in_.put_bytes(a).flip();
        let w: Arr<i32> = Arr::<i32>::new(1);
        let h: Arr<i32> = Arr::<i32>::new(1);
        let c: Arr<i32> = Arr::<i32>::new(1);
        let o: Buf = pic::load(&in_, &w, &h, &c);
        ();
        if o.is_null() { Ex::text(ExKind::Io, &s!("a picture inside is not PNG or JPEG")).throw(); }
        let mut i: Ref<pictures::Img> = pictures::Img::new(w[0], h[0]);
        {
            let mut k: i32 = 0;
            while k < i.p.len() {
                i.p.set(k, 0xff000000_u32 as i32 | (o.get_at(k * 4) as i32 & 255) << 16 | (o.get_at(k * 4 + 1) as i32 & 255) << 8 | o.get_at(k * 4
                    + 2) as i32 & 255);
                k += 1;
            }
        }
        ();
        if max(i.w.get(), i.h.get()) > 2048 {
            let s: f64 = 2048. / max(i.w.get(), i.h.get()) as f64;
            i = Pictures::scale(&i, max(1, (i.w.get() as f64 * s) as i32), max(1, (i.h.get() as f64 * s) as i32));
        }
        i
    }
    pub fn gltf(f: &Path) -> Ref<Raw> {
        let a: Arr<i8> = Files::read_all_bytes(f);
        let b: Buf = Buf::of(&a).little();
        let mut js: Str = Default::default();
        let mut bin: Buf = Default::default();
        if a.len() > 20 && b.get_int_at(0) == 0x46546c67 {
            let l: i32 = b.get_int_at(12);
            js = Str::bytes(&a.copy_of_range(20, 20 + l));
            let o: i32 = 20 + l;
            if o + 8 <= a.len() { bin = b.slice_at(o + 8, min(b.get_int_at(o), a.len() - o - 8)).little(); }
        } else { js = Str::bytes(&a); }
        let g: Map<Str, Any> = Json::map(&Json::read(&js));
        for x in Json::list(&g.get(&s!("extensionsRequired"))).iter() {
            if x.to_str().matches(&s!(".*(draco|meshopt|basisu|webp).*")) { Ex::text(ExKind::Io, &cat!("it is packed with ", x,
                ", save it without compression")).throw(); }
        }
        let buf: List<Buf> = List::new();
        for x in Json::list(&g.get(&s!("buffers"))).iter() {
            let uri: Str = Json::map(&x).get(&s!("uri")).take::<Str>();
            buf.add(if uri.is_null() { bin.clone() } else { Buf::of(&Models::uri(f, &uri)).little() });
        }
        let views: List<Any> = Json::list(&g.get(&s!("bufferViews")));
        let acc: List<Any> = Json::list(&g.get(&s!("accessors")));
        let mats: List<Any> = Json::list(&g.get(&s!("materials")));
        let tex: List<Any> = Json::list(&g.get(&s!("textures")));
        let images: List<Any> = Json::list(&g.get(&s!("images")));
        let nodes: List<Any> = Json::list(&g.get(&s!("nodes")));
        let meshes: List<Any> = Json::list(&g.get(&s!("meshes")));
        let pic: Arr<Ref<Pic>> = Arr::<Ref<Pic>>::new(images.size());
        let want: Arr<i32> = Arr::<i32>::new(images.size());
        let load: Fun<dyn Fn(&Any) -> Ref<Pic>> = {
            let tex = tex.clone();
            let pic = pic.clone();
            let want = want.clone();
            let images = images.clone();
            let f = f.clone();
            let views = views.clone();
            let buf = buf.clone();
            fun!(move |o: &Any| {
                if o.is_null() { return Ref::NULL; }
                let t: i32 = Json::in_(&Json::map(o).get(&s!("index")), -1);
                if t < 0 || t >= tex.size() { return Ref::NULL; }
                let i: i32 = Json::in_(&Json::map(&tex.get(t)).get(&s!("source")), -1);
                if i < 0 || i >= pic.len() { return Ref::NULL; }
                if pic[i].is_null() && want.inc(i) == 0 {
                    {
                        let end = attempt(|| -> Flow<()> {
                            let q: Map<Str, Any> = Json::map(&images.get(i));
                            let mut d: Arr<i8> = Default::default();
                            if !q.get(&s!("uri")).is_null() { d = Models::uri(&f, &q.get(&s!("uri")).take::<Str>()); } else {
                                let w: Map<Str, Any> = Json::map(&views.get(Json::in_(&q.get(&s!("bufferView")), 0)));
                                d = Arr::<i8>::new(Json::in_(&w.get(&s!("byteLength")), 0));
                                buf.get(Json::in_(&w.get(&s!("buffer")), 0)).get_bytes_at(Json::in_(&w.get(&s!("byteOffset")), 0), &d);
                            }
                            pic.set(i, Pic::new(&d));
                            #[allow(unreachable_code)] Flow::On
                        });
                        match end {
                            Ok(Flow::On) => {}
                            #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                            Err(e) if e.is(Catch::Io) || e.is(Catch::Runtime) => { Log::info(&cat!("model ", f.get_file_name(), ": ", e.get_message())); }
                            Err(e) => e.throw(),
                        }
                    }
                }
                return pic[i].clone();
            })
        };
        let skin: Arr<Ref<Surface>> = Arr::<Ref<Surface>>::new(mats.size() + 1);
        let tint: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(skin.len());
        {
            let mut i: i32 = 0;
            while i < mats.size() {
                let m: Map<Str, Any> = Json::map(&mats.get(i));
                let p: Map<Str, Any> = Json::map(&m.get(&s!("pbrMetallicRoughness")));
                let sg: Map<Str, Any> = Json::map(&Json::map(&m.get(&s!("extensions"))).get(&s!("KHR_materials_pbrSpecularGlossiness")));
                let q: Ref<Surface> = skin.put(i, Surface::new());
                q.base.set((load)(&(if !p.get(&s!("baseColorTexture")).is_null() { p.get(&s!("baseColorTexture")) } else { sg.get(&s!("diffuseTexture")) })));
                q.normal.set((load)(&m.get(&s!("normalTexture"))));
                q.rough.set((load)(&p.get(&s!("metallicRoughnessTexture"))));
                q.light.set((load)(&m.get(&s!("emissiveTexture"))));
                q.roughness.set(Json::num(&p.get(&s!("roughnessFactor")), if sg.is_empty() { 1. } else { 1. - Json::num(&sg.get(&s!("glossinessFactor")),
                    0.3) }));
                q.metal.set(Json::num(&p.get(&s!("metallicFactor")), (if q.rough.peek().is_null() && p.is_empty() { 0 } else { 1 }) as f64));
                let k: f64 = Json::num(&Json::map(&Json::map(&m.get(&s!("extensions"))).get(&s!("KHR_materials_emissive_strength"))).get(&s!("emissiveStrength")), 1.);
                let e: List<Any> = Json::list(&m.get(&s!("emissiveFactor")));
                {
                    let mut c: i32 = 0;
                    while c < 3 && c < e.size() {
                        q.shines.get().set(c, min(1., Json::num(&e.get(c), 0.) * k));
                        c += 1;
                    }
                }
                tint.set(i, Models::four(&(if !p.get(&s!("baseColorFactor")).is_null() { p.get(&s!("baseColorFactor")) } else { sg.get(&s!("diffuseFactor")) })));
                i += 1;
            }
        }
        skin.set(mats.size(), Surface::new());
        tint.set(mats.size(), arr![1., 1., 1., 1.]);
        let o: Ref<Pile> = Pile::new();
        let scenes: List<Any> = Json::list(&g.get(&s!("scenes")));
        let mut roots: List<Any> = if scenes.is_empty() { List::new() } else {
            Json::list(&Json::map(&scenes.get(min(scenes.size() - 1, Json::in_(&g.get(&s!("scene")), 0)))).get(&s!("nodes")))
        };
        if roots.is_empty() {
            roots = List::new();
            if nodes.is_empty() {
                {
                    let mut i: i32 = 0;
                    while i < meshes.size() {
                        Models::mesh(&Json::map(&meshes.get(i)), &Models::id(), &acc, &views, &buf, &tint, skin.len() - 1, &o);
                        i += 1;
                    }
                }
            } else {
                let kids: Set<i32> = Set::new();
                for n in nodes.iter() {
                    for c in Json::list(&Json::map(&n).get(&s!("children"))).iter() { kids.add(Json::in_(&c, -1)); }
                }
                {
                    let mut i: i32 = 0;
                    while i < nodes.size() {
                        if !kids.contains(&i) { roots.add(Any::of(i as f64)); }
                        i += 1;
                    }
                }
            }
        }
        for r in roots.iter() {
            Models::node(Json::in_(&r, 0), &Models::id(), &nodes, &meshes, &acc, &views, &buf, &tint, skin.len() - 1, &o, 0);
        }
        o.raw(&skin)
    }
    pub fn uri(f: &Path, u: &Str) -> Arr<i8> {
        if u.starts_with(&s!("data:")) { return crate::hand::base64(&u.substring(u.index_of(',' as u16 as i32) + 1)); }
        let p: Path = f.resolve_sibling(&crate::hand::unescape(u)).normalize();
        if !p.starts_with(&f.to_absolute_path().get_parent()) && !p.to_absolute_path().normalize().starts_with(&f.to_absolute_path().normalize().get_parent()) { Ex::text(ExKind::Io, &s!("it points outside its folder")).throw(); }
        Files::read_all_bytes(&p)
    }
    pub fn four(l: &Any) -> Arr<f64> {
        let r: Arr<f64> = arr![1., 1., 1., 1.];
        let q: List<Any> = Json::list(l);
        {
            let mut i: i32 = 0;
            while i < 4 && i < q.size() {
                r.set(i, Json::num(&q.get(i), 1.));
                i += 1;
            }
        }
        r
    }
    pub fn id() -> Arr<f64> { arr![1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0.] }
    /// Three rows of four.
    pub fn mul(a: &Arr<f64>, b: &Arr<f64>) -> Arr<f64> {
        let r: Arr<f64> = Arr::<f64>::new(12);
        for i in 0..3 {
            for j in 0..4 {
                r.set(i * 4 + j, a[i * 4] * b[j] + a[i * 4 + 1] * b[4 + j] + a[i * 4 + 2] * b[8 + j] + (if j == 3 { a[i * 4 + 3] } else { 0. }));
            }
        }
        r
    }
    pub fn node(i: i32, up: &Arr<f64>, nodes: &List<Any>, meshes: &List<Any>, acc: &List<Any>, views: &List<Any>, buf: &List<Buf>, tint: &Arr<Arr<f64>>,
        plain: i32, o: &Ref<Pile>, deep: i32) {
        if deep > 40 || i < 0 || i >= nodes.size() { return; }
        let n: Map<Str, Any> = Json::map(&nodes.get(i));
        let mut m: Arr<f64> = Models::id();
        let x: List<Any> = Json::list(&n.get(&s!("matrix")));
        if x.size() == 16 {
            for r in 0..3 {
                for c in 0..4 { m.set(r * 4 + c, Json::num(&x.get(c * 4 + r), 0.)); }
            }
        } else {
            let t: List<Any> = Json::list(&n.get(&s!("translation")));
            let q: List<Any> = Json::list(&n.get(&s!("rotation")));
            let s: List<Any> = Json::list(&n.get(&s!("scale")));
            let R: Arr<f64> = if q.size() == 4 {
                arr![Json::num(&q.get(0), 0.), Json::num(&q.get(1), 0.), Json::num(&q.get(2), 0.), Json::num(&q.get(3), 1.)]
            } else { arr![0., 0., 0., 1.] };
            let a: f64 = R[0];
            let b: f64 = R[1];
            let c: f64 = R[2];
            let w: f64 = R[3];
            let k: Arr<f64> = arr![1. - 2. * (b * b + c * c), 2. * (a * b - c * w), 2. * (a * c + b * w), 2. * (a * b + c * w), 1. - 2. * (a * a + c * c),
                2. * (b * c - a * w), 2. * (a * c - b * w), 2. * (b * c + a * w), 1. - 2. * (a * a + b * b)];
            for r in 0..3 {
                for j in 0..3 { m.set(r * 4 + j, k[r * 3 + j] * (if s.size() == 3 { Json::num(&s.get(j), 1.) } else { 1. })); }
                m.set(r * 4 + 3, if t.size() == 3 { Json::num(&t.get(r), 0.) } else { 0. });
            }
        }
        m = Models::mul(up, &m);
        let me: i32 = Json::in_(&n.get(&s!("mesh")), -1);
        if me >= 0 {
            Models::mesh(&Json::map(&meshes.get(me)), &(if !n.get(&s!("skin")).is_null() { Models::id() } else { m.clone() }), acc, views, buf, tint, plain, o);
        }
        for c in Json::list(&n.get(&s!("children"))).iter() { Models::node(Json::in_(&c, -1), &m, nodes, meshes, acc, views, buf, tint, plain, o, deep + 1); }
    }
    /// The numbers of an accessor, k per entry.
    pub fn numbers(at: &Any, acc: &List<Any>, views: &List<Any>, buf: &List<Buf>, k: i32) -> Arr<f64> {
        let i: i32 = Json::in_(at, -1);
        if i < 0 { return Arr::NULL; }
        let a: Map<Str, Any> = Json::map(&acc.get(i));
        let n: i32 = Json::in_(&a.get(&s!("count")), 0);
        let type_: i32 = Json::in_(&a.get(&s!("componentType")), 5126);
        let size: i32 = if type_ == 5120 || type_ == 5121 { 1 } else if type_ == 5122 || type_ == 5123 { 2 } else { 4 };
        let have: i32 = match a.get(&s!("type")).take::<Str>().as_str() {
            "SCALAR" => { 1 }
            "VEC2" => { 2 }
            "VEC3" => { 3 }
            "VEC4" => { 4 }
            _ => { Ex::text(ExKind::Io, &s!("odd numbers inside")).throw(); }
        };
        let r: Arr<f64> = Arr::<f64>::new(n * k);
        if a.get(&s!("bufferView")).is_null() { return r; }
        let v: Map<Str, Any> = Json::map(&views.get(Json::in_(&a.get(&s!("bufferView")), 0)));
        let b: Buf = buf.get(Json::in_(&v.get(&s!("buffer")), 0));
        let o: i32 = Json::in_(&v.get(&s!("byteOffset")), 0) + Json::in_(&a.get(&s!("byteOffset")), 0);
        let step: i32 = Json::in_(&v.get(&s!("byteStride")), size * have);
        let norm: bool = (a.get(&s!("normalized")) == Any::of(true));
        for e in 0..n {
            for c in 0..k {
                if c >= have {
                    r.set(e * k + c, 1.);
                    continue;
                }
                let p: i32 = o + e * step + c * size;
                r.set(e * k + c, match type_ {
                    5120 => { b.get_at(p) as f64 / (if norm { 127. } else { 1. }) }
                    5121 => { (b.get_at(p) as i32 & 255) as f64 / (if norm { 255. } else { 1. }) }
                    5122 => { b.get_short_at(p) as f64 / (if norm { 32767. } else { 1. }) }
                    5123 => { (b.get_short_at(p) as i32 & 65535) as f64 / (if norm { 65535. } else { 1. }) }
                    5125 => { (b.get_int_at(p) as i64 & 0xffffffff) as f64 }
                    _ => { b.get_float_at(p) as f64 }
                });
            }
        }
        r
    }
    pub fn mesh(me: &Map<Str, Any>, m: &Arr<f64>, acc: &List<Any>, views: &List<Any>, buf: &List<Buf>, tint: &Arr<Arr<f64>>, plain: i32, o: &Ref<Pile>) {
        let det: f64 = m[0] * (m[5] * m[10] - m[6] * m[9]) - m[1] * (m[4] * m[10] - m[6] * m[8]) + m[2] * (m[4] * m[9] - m[5] * m[8]);
        for x in Json::list(&me.get(&s!("primitives"))).iter() {
            let q: Map<Str, Any> = Json::map(&x);
            let at: Map<Str, Any> = Json::map(&q.get(&s!("attributes")));
            let mode: i32 = Json::in_(&q.get(&s!("mode")), 4);
            if mode < 4 || mode > 6 { continue; }
            let p: Arr<f64> = Models::numbers(&at.get(&s!("POSITION")), acc, views, buf, 3);
            let nn: Arr<f64> = Models::numbers(&at.get(&s!("NORMAL")), acc, views, buf, 3);
            let uv: Arr<f64> = Models::numbers(&at.get(&s!("TEXCOORD_0")), acc, views, buf, 2);
            let vc: Arr<f64> = Models::numbers(&at.get(&s!("COLOR_0")), acc, views, buf, 4);
            let mut ix: Arr<f64> = Models::numbers(&q.get(&s!("indices")), acc, views, buf, 1);
            if p.is_null() { continue; }
            let mut s: i32 = Json::in_(&q.get(&s!("material")), plain);
            if s < 0 || s > plain { s = plain; }
            let n: i32 = p.len() / 3;
            if ix.is_null() {
                ix = Arr::<f64>::new(n);
                for i in 0..n { ix.set(i, i as f64); }
            }
            let mut t: Arr<i32> = Default::default();
            if mode == 4 {
                t = Arr::<i32>::new(ix.len() / 3 * 3);
                for i in 0..t.len() { t.set(i, ix[i] as i32); }
            } else {
                t = Arr::<i32>::new(max(0, ix.len() - 2) * 3);
                {
                    let mut i: i32 = 0;
                    while i + 2 < ix.len() {
                        t.set(i * 3, ix[if mode == 6 { 0 } else if i % 2 == 0 { i } else { i + 1 }] as i32);
                        t.set(i * 3 + 1, ix[if mode == 6 { i + 1 } else if i % 2 == 0 { i + 1 } else { i }] as i32);
                        t.set(i * 3 + 2, ix[i + 2] as i32);
                        i += 1;
                    }
                }
            }
            if det < 0. {
                for i in (0..t.len()).step_by(3) {
                    let c: i32 = t[i + 1];
                    t.set(i + 1, t[i + 2]);
                    t.set(i + 2, c);
                }
            }
            let P: Arr<f64> = Arr::<f64>::new(p.len());
            for i in 0..n {
                for r in 0..3 {
                    P.set(i * 3 + r, m[r * 4] * p[i * 3] + m[r * 4 + 1] * p[i * 3 + 1] + m[r * 4 + 2] * p[i * 3 + 2] + m[r * 4 + 3]);
                }
            }
            let c: Arr<i32> = Arr::<i32>::new(n);
            for i in 0..n {
                let f: Arr<f64> = tint[s].clone();
                c.set(i, Models::rgb(f[0] * (if vc.is_null() { 1. } else { vc[i * 4] }), f[1] * (if vc.is_null() { 1. } else { vc[i * 4 + 1] }),
                    f[2] * (if vc.is_null() { 1. } else { vc[i * 4 + 2] })));
            }
            if !nn.is_null() {
                let N: Arr<f64> = Arr::<f64>::new(P.len());
                // normals turn with the inverse of the matrix, turned on its side
                let k: Arr<f64> = arr![m[5] * m[10] - m[6] * m[9], m[6] * m[8] - m[4] * m[10], m[4] * m[9] - m[5] * m[8], m[2] * m[9] - m[1] * m[10],
                    m[0] * m[10] - m[2] * m[8], m[1] * m[8] - m[0] * m[9], m[1] * m[6] - m[2] * m[5], m[2] * m[4] - m[0] * m[6], m[0] * m[5] - m[1] * m[4]];
                for i in 0..n {
                    let mut l: f64 = 0.;
                    for r in 0..3 {
                        N.set(i * 3 + r, (k[r * 3] * nn[i * 3] + k[r * 3 + 1] * nn[i * 3 + 1] + k[r * 3 + 2] * nn[i * 3 + 2]) * signum(det));
                        l += N[i * 3 + r] * N[i * 3 + r];
                    }
                    l = l.sqrt() + 1e-30;
                    for r in 0..3 { N.div(i * 3 + r, l); }
                }
                let base: i32 = o.n.get();
                for i in 0..n {
                    o.corner(&arr![P[i * 3], P[i * 3 + 1], P[i * 3 + 2]], &arr![N[i * 3], N[i * 3 + 1], N[i * 3 + 2]],
                        if uv.is_null() { 0.5 } else { uv[i * 2] }, if uv.is_null() { 0.5 } else { uv[i * 2 + 1] }, c[i], s);
                }
                for i in t.iter() {
                    if i < 0 || i >= n { Ex::text(ExKind::Io, &s!("its triangles are broken")).throw(); }
                    o.idx(base + i);
                }
            } else {
                let U: Arr<f64> = uv.clone();
                Models::edges(&t, &P, &{
                    let U = U.clone();
                    fun!(move |i: i32| if U.is_null() { arr![0.5, 0.5] } else { arr![U[i * 2], U[i * 2 + 1]] })
                }, &{
                    let c = c.clone();
                    fun!(move |i: i32| c[i])
                }, s, o);
            }
        }
    }
    pub fn rgb(r: f64, g: f64, b: f64) -> i32 {
        // colour factors are given in linear light
        let mut c: i32 = 0;
        for mut v in arr![r, g, b].iter() {
            v = max(0., min(1., v));
            v = if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1_f64 / 2.4) - 0.055 };
            c = c << 8 | round(v * 255.) as i32;
        }
        c
    }
    /// Triangles without normals: soft where the faces meet gently, sharp at real edges.
    pub fn edges(t: &Arr<i32>, P: &Arr<f64>, uv: &Fun<dyn Fn(i32) -> Arr<f64>>, col: &Fun<dyn Fn(i32) -> i32>, s: i32, o: &Ref<Pile>) {
        let f: i32 = t.len() / 3;
        let F: Arr<f64> = Arr::<f64>::new(f * 3);
        let mut size: f64 = 0.;
        for v in P.iter() { size = max(size, v.abs()); }
        let cell: f64 = max(1e-9, size * 1e-5);
        let near: Map<List<i64>, Arr<i32>> = Map::new();
        for i in 0..f {
            let a: i32 = t[i * 3] * 3;
            let b: i32 = t[i * 3 + 1] * 3;
            let c: i32 = t[i * 3 + 2] * 3;
            let x: f64 = P[b] - P[a];
            let y: f64 = P[b + 1] - P[a + 1];
            let z: f64 = P[b + 2] - P[a + 2];
            let X: f64 = P[c] - P[a];
            let Y: f64 = P[c + 1] - P[a + 1];
            let Z: f64 = P[c + 2] - P[a + 2];
            F.set(i * 3, y * Z - z * Y);
            F.set(i * 3 + 1, z * X - x * Z);
            F.set(i * 3 + 2, x * Y - y * X);
            for k in 0..3 {
                let v: i32 = t[i * 3 + k] * 3;
                let n: i32 = i;
                near.merge(List::of([round(P[v] / cell), round(P[v + 1] / cell), round(P[v + 2] / cell)]), arr![n], |p: &Arr<i32>, q: &Arr<i32>| {
                    let r: Arr<i32> = p.copy_of(p.len() + 1);
                    r.set(p.len(), q[0]);
                    return r.clone();
                });
            }
        }
        for i in 0..f {
            let l: f64 = Models::len(&F, i * 3);
            if l < 1e-30 { continue; }
            for k in 0..3 {
                let v: i32 = t[i * 3 + k] * 3;
                let m: Arr<f64> = Arr::<f64>::new(3);
                for q in near.get(&List::of([round(P[v] / cell), round(P[v + 1] / cell), round(P[v + 2] / cell)])).iter() {
                    let e: f64 = Models::len(&F, q * 3);
                    if e < 1e-30 { continue; }
                    let d: f64 = (F[i * 3] * F[q * 3] + F[i * 3 + 1] * F[q * 3 + 1] + F[i * 3 + 2] * F[q * 3 + 2]) / l / e;
                    if d > 0.72 {
                        for r in 0..3 { m.add(r, F[q * 3 + r]); }
                    }
                }
                let e: f64 = Models::len(&m, 0) + 1e-30;
                let u: Arr<f64> = (uv)(t[i * 3 + k]);
                o.idx(o.corner(&arr![P[v], P[v + 1], P[v + 2]], &arr![m[0] / e, m[1] / e, m[2] / e], u[0], u[1], (col)(t[i * 3 + k]), s));
            }
        }
    }
    pub fn len(v: &Arr<f64>, o: i32) -> f64 { (v[o] * v[o] + v[o + 1] * v[o + 1] + v[o + 2] * v[o + 2]).sqrt() }
    pub fn obj(f: &Path) -> Ref<Raw> {
        let P: List<Arr<f64>> = List::new();
        let T: List<Arr<f64>> = List::new();
        let C: List<Arr<f64>> = List::new();
        let skin: List<Ref<Surface>> = List::copy_all(&List::of([Surface::new()]));
        let tone: List<i32> = List::copy_all(&List::of([0xffffff]));
        let named: Map<Str, i32> = Map::new();
        let mut cur: i32 = 0;
        let tri: Map<i32, List<Arr<i32>>> = Map::linked();
        for l in Files::read_all_lines(f).iter() {
            let q: Arr<Str> = l.trim().split(&s!("\\s+"));
            match q[0].clone().as_str() {
                "v" => {
                    P.add(arr![Models::d(&q[1]), Models::d(&q[2]), Models::d(&q[3])]);
                    C.add(if q.len() >= 7 { arr![Models::d(&q[4]), Models::d(&q[5]), Models::d(&q[6])] } else { Arr::NULL });
                }
                "vt" => { T.add(arr![Models::d(&q[1]), 1. - (if q.len() > 2 { Models::d(&q[2]) } else { 0. })]); }
                "usemtl" => { cur = named.get_or_default(&l.trim().substring(6).trim(), 0); }
                "mtllib" => {
                    let m: Path = f.resolve_sibling(&l.trim().substring(6).trim()).normalize();
                    if Files::exists(&m) && m.to_absolute_path().get_parent().equals(&f.to_absolute_path().get_parent()) {
                        let mut s: Ref<Surface> = Ref::NULL;
                        for e in Files::read_all_lines(&m).iter() {
                            let w: Arr<Str> = e.trim().split(&s!("\\s+"));
                            match w[0].to_lower_case().as_str() {
                                "newmtl" => {
                                    s = Surface::new();
                                    named.put_quiet(e.trim().substring(6).trim(), skin.size());
                                    skin.add(s.clone());
                                    tone.add(0xffffff);
                                }
                                "kd" => {
                                    tone.set(skin.size() - 1, ((Models::d(&w[1]) * 255.) as i32) << 16 | ((Models::d(&w[2]) * 255.) as i32) << 8 | (Models::d(&w[3]) * 255.) as i32);
                                }
                                "ke" => {
                                    if !s.is_null() { s.shines.set(arr![Models::d(&w[1]), Models::d(&w[2]), Models::d(&w[3])]); }
                                }
                                "ns" => {
                                    if !s.is_null() { s.roughness.set((2. / (Models::d(&w[1]) + 2.)).sqrt()); }
                                }
                                "map_kd" => {
                                    let p: Path = f.resolve_sibling_path(&Path::of(&w[w.len() - 1].clone()).get_file_name());
                                    if !s.is_null() && Files::exists(&p) {
                                        s.base.set(Pic::new(&Files::read_all_bytes(&p)));
                                        tone.set(skin.size() - 1, 0xffffff);
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
                "f" => {
                    let n: i32 = q.len() - 1;
                    let c: Arr<Arr<i32>> = Arr::<Arr<i32>>::new(n);
                    for i in 0..n {
                        let w: Arr<Str> = q[i + 1].split(&s!("/"));
                        let p: i32 = parse_int(&w[0].clone());
                        let t: i32 = if w.len() > 1 && !w[1].is_empty() { parse_int(&w[1].clone()) } else { 0 };
                        c.set(i, arr![if p < 0 { P.size() + p } else { p - 1 }, if t < 0 { T.size() + t } else { t - 1 }]);
                    }
                    {
                        let mut i: i32 = 1;
                        while i + 1 < n {
                            for k in arr![0, i, i + 1].iter() {
                                tri.compute_if_absent(cur, |&z: &i32| {
                                    let z = Some(z);
                                    List::new()
                                }).add(c[k].clone());
                            }
                            i += 1;
                        }
                    }
                }
                _ => {}
            }
        }
        let o: Ref<Pile> = Pile::new();
        for e in tri.entries().iter() {
            let l: List<Arr<i32>> = e.get_value();
            let n: i32 = l.size();
            let t0: i32 = tone.get(e.get_key());
            let t: Arr<i32> = Arr::<i32>::new(n);
            let V: Arr<f64> = Arr::<f64>::new(n * 3);
            for i in 0..n {
                t.set(i, i);
                P.get(l.at(i)[0]).copy_to(0, &V, i * 3, 3);
            }
            Models::edges(&t, &V, &{
                let l = l.clone();
                let T = T.clone();
                fun!(move |i: i32| if l.at(i)[1] < 0 { arr![0.5, 0.5] } else { T.get(l.at(i)[1]) })
            }, &{
                let C = C.clone();
                let l = l.clone();
                fun!(move |i: i32| {
                    let c: Arr<f64> = C.get(l.at(i)[0]);
                    return if c.is_null() { t0 } else { ((c[0] * 255.) as i32) << 16 | ((c[1] * 255.) as i32) << 8 | (c[2] * 255.) as i32 };
                })
            }, e.get_key(), &o);
        }
        o.raw(&skin.to_arr())
    }
    pub fn d(s: &Str) -> f64 { parse_double(s) }
    // ------------------------------------------------------------------ fewer triangles
    /// The same shape with at most so many triangles: corners that lie close together, face the same way and belong to the same spot of the picture become one.
    pub fn thin(r: &Ref<Raw>, most: i32) -> Ref<Raw> {
        if r.tri.peek().len() / 3 <= most { return r.clone(); }
        let b: Arr<f32> = Models::box__2(r.v.peek(), 8);
        let big: f64 = max(b[3] - b[0], max(b[4] - b[1], b[5] - b[2])) as f64;
        let mut lo: f64 = big / 4000.;
        let mut hi: f64 = big / 24.;
        let mut best: Ref<Raw> = Ref::NULL;
        for it in 0..9 {
            let c: f64 = (lo * hi).sqrt();
            let q: Ref<Raw> = Models::merge(r, c);
            if q.tri.peek().len() / 3 > most { lo = c; } else {
                hi = c;
                best = q.clone();
            }
        }
        if best.is_null() { Models::merge(r, hi) } else { best.clone() }
    }
    pub fn merge(r: &Ref<Raw>, cell: f64) -> Ref<Raw> {
        let n: i32 = r.col.peek().len();
        let at: Map<i64, i32> = Map::with_room(n);
        let to: Arr<i32> = Arr::<i32>::new(n);
        let mut m: i32 = 0;
        let v: Arr<f32> = Arr::<f32>::new(n * 8);
        let cnt: Arr<i32> = Arr::<i32>::new(n);
        let col: Arr<i32> = Arr::<i32>::new(n);
        let mat: Arr<i32> = Arr::<i32>::new(n);
        let from: Arr<i32> = Arr::<i32>::new(n);
        for i in 0_i32..n {
            let o: i32 = i * 8;
            let ax: i32 = if r.v.peek()[o + 3].abs() > r.v.peek()[o + 4].abs() { if r.v.peek()[o + 3].abs() > r.v.peek()[o
                + 5].abs() { 0 } else { 2 } } else if r.v.peek()[o + 4].abs() > r.v.peek()[o + 5].abs() { 1 } else { 2 };
            let face: i32 = ax * 2 + (if r.v.peek()[o + 3 + ax] > 0. { 1 } else { 0 });
            let mut k: i64 = 17;
            for x in arr![round(r.v.peek()[o] as f64 / cell), round(r.v.peek()[o + 1] as f64 / cell), round(r.v.peek()[o + 2] as f64 / cell), face as i64,
                (if r.part.peek().is_null() { 0 } else { r.part.peek()[i] }) as i64, r.mat.peek()[i] as i64, ((r.v.peek()[o + 6] * 24.) as f64).floor() as i64,
                ((r.v.peek()[o + 7] * 24.) as f64).floor() as i64].iter() { k = (k ^ x) * 0x9e3779b97f4a7c15_u64 as i64 ^ (k as u64 >> 29) as i64; }
            let mut j: Option<i32> = at.get(&k);
            if j.is_none() {
                at.put_quiet(k, ({ j = Some(rt::num::inc(&mut m)); j }).unwrap_or_else(|| rt::shared::null()));
                col.set(j.unwrap_or_else(|| rt::shared::null()), r.col.peek()[i]);
                mat.set(j.unwrap_or_else(|| rt::shared::null()), r.mat.peek()[i]);
                from.set(j.unwrap_or_else(|| rt::shared::null()), i);
            }
            to.set(i, j.unwrap_or_else(|| rt::shared::null()));
            cnt.add(j.unwrap_or_else(|| rt::shared::null()), 1);
            for c in 0..8 { v.add(j.unwrap_or_else(|| rt::shared::null()) * 8 + c, r.v.peek()[o + c]); }
        }
        let floor: f32 = if r.bone.peek().is_null() { Models::box__2(r.v.peek(), 8)[1] } else { f32::NEG_INFINITY };
        if floor.is_finite() {
            for i in 0..n {
                if r.v.peek()[i * 8 + 1] == floor { v.set(to[i] * 8 + 1, floor * cnt[to[i]] as f32); }
            }
        }
        for j in 0..m {
            let l: f64 = ((v[j * 8 + 3] * v[j * 8 + 3] + v[j * 8 + 4] * v[j * 8 + 4] + v[j * 8 + 5] * v[j * 8 + 5]) as f64).sqrt() + 1e-20;
            for c in 0..8 { v.div(j * 8 + c, if c > 2 && c < 6 { l as f32 } else { cnt[j] as f32 }); }
        }
        let t: Arr<i32> = Arr::<i32>::new(r.tri.peek().len());
        let mut k: i32 = 0;
        for i in (0..t.len()).step_by(3) {
            let a: i32 = to[r.tri.peek()[i]];
            let b: i32 = to[r.tri.peek()[i + 1]];
            let c: i32 = to[r.tri.peek()[i + 2]];
            if a == b || b == c || a == c { continue; }
            t.set(rt::num::inc(&mut k), a);
            t.set(rt::num::inc(&mut k), b);
            t.set(rt::num::inc(&mut k), c);
        }
        let q: Ref<Raw> = Raw::new();
        q.name.set(r.name.get());
        q.skin.set(r.skin.get());
        q.v.set(v.copy_of(m * 8));
        q.col.set(col.copy_of(m));
        q.mat.set(mat.copy_of(m));
        q.tri.set(t.copy_of(k));
        if !r.bone.peek().is_null() {
            q.names.set(r.names.get());
            q.add.set(r.add.get());
            q.size.set(r.size.get());
            q.bone.set(Arr::<i32>::new(m));
            q.pull.set(Arr::<i32>::new(m));
            q.part.set(Arr::<i32>::new(m));
            for j in 0..m {
                q.bone.peek().set(j, r.bone.peek()[from[j]]);
                q.pull.peek().set(j, r.pull.peek()[from[j]]);
                q.part.peek().set(j, r.part.peek()[from[j]]);
            }
        }
        q
    }
    pub fn box__2(v: &Arr<f32>, step: i32) -> Arr<f32> {
        let b: Arr<f32> = arr![9e9, 9e9, 9e9, -9e9, -9e9, -9e9];
        {
            let mut i: i32 = 0;
            while i < v.len() {
                for k in 0..3 {
                    b.set(k, min(b[k], v[i + k]));
                    b.set(k + 3, max(b[k + 3], v[i + k]));
                }
                i += step;
            }
        }
        b
    }
    /// The model of this name laid onto a shape of the game (not yet drawn, or its corners are gone), which also lends it its bones. Null if there is no such
    /// model.
    pub fn fit(name: &Str, like: &Ref<bodies::Mesh>, as_: How) -> Ref<Made> { Models::fit_4(name, like, as_, 7000) }
    /// most: triangles of the simpler one.
    pub fn fit_4(name: &Str, like: &Ref<bodies::Mesh>, as_: How, most: i32) -> Ref<Made> {
        let facing: bool = as_ == How::FACING;
        let gun: bool = as_ == How::GUN;
        let how: How = if facing { How::UPRIGHT } else if gun { How::HELD } else { as_ };
        let less: f64 = if Pictures::key(name).contains(&s!("buckler")) { 0.76 } else { 1. };
        let key: Str = Pictures::key(name);
        let r: Ref<Raw> = Models::st().ALL.get(&key);
        if r.is_null() || like.v.peek().is_null() { return Ref::NULL; }
        Models::st().asked.add(key.clone());
        let n: i32 = like.v.peek().len() / 9;
        let ref_: Arr<f32> = Arr::<f32>::new(n * 3);
        for i in 0..n {
            for k in 0..3 { ref_.set(i * 3 + k, f32::from_bits(like.v.peek()[i * 9 + k] as u32)); }
        }
        let A: Arr<Arr<f64>> = Models::spots(&ref_, 3, like.i.peek(), 520);
        let B0: Arr<Arr<f64>> = Models::spots(r.v.peek(), 8, r.tri.peek(), 520);
        let rb: Arr<f64> = Models::ends(&A);
        let mut best: Arr<f64> = Arr::NULL;
        let mut least: f64 = 9e9;
        let axes: Arr<Arr<i32>> = arr![arr![0, 1, 2], arr![0, 2, 1], arr![1, 0, 2], arr![1, 2, 0], arr![2, 0, 1], arr![2, 1, 0]];
        for ax in axes.slice() {
            for sg in 0..8 {
                let m: Arr<f64> = Arr::<f64>::new(12);
                for k in 0..3 { m.set(k * 4 + ax[k], (if sg >> k & 1 == 0 { 1 } else { -1 }) as f64); }
                let det: f64 = m[0] * (m[5] * m[10] - m[6] * m[9]) - m[1] * (m[4] * m[10] - m[6] * m[8]) + m[2] * (m[4] * m[9] - m[5] * m[8]);
                if det < 0. { continue; }
                if how != How::HELD && m[5] < 0.5 || facing && m[0] < 0.5 || gun && (m[4] > -0.5 || m[9] < 0.5) { continue; }
                let B: Arr<Arr<f64>> = Models::place(&B0, &m);
                let bb: Arr<f64> = Models::ends(&B);
                let mut s: f64 = Default::default();
                let f: Arr<f64> = Arr::<f64>::new(3);
                for k in 0..3 { f.set(k, (rb[k + 3] - rb[k]) / max(1e-9, bb[k + 3] - bb[k])); }
                if how == How::HELD {
                    let mut w: i32 = 0;
                    for k in 1..3 {
                        if rb[k + 3] - rb[k] > rb[w + 3] - rb[w] { w = k; }
                    }
                    s = f[w] * less;
                } else if how == How::UPRIGHT { s = min(f[1], max(f[0], f[2]) * 1.15); } else {
                    let q: Arr<f64> = f.copy();
                    q.sort();
                    s = q[1];
                }
                for k in 0..3 {
                    let shift: f64 = if how != How::HELD && k == 1 { if how == How::UPRIGHT { rb[1] - bb[1] * s } else { (rb[4] + rb[1] - (bb[4]
                        + bb[1]) * s) / 2. } } else { (rb[k + 3] + rb[k] - (bb[k + 3] + bb[k]) * s) / 2. };
                    for c in 0..3 { m.mul(k * 4 + c, s); }
                    m.set(k * 4 + 3, shift);
                }
                let e: f64 = Models::apart(&A, &Models::place(&B0, &m)) * (if how == How::WORN && m[0] <= 0. { 1.25 } else if how == How::UPRIGHT
                    && m[0] <= 0. { 1.08 } else { 1. });
                if e < least {
                    least = e;
                    best = m.clone();
                }
            }
        }
        let m: Arr<f64> = best.clone();
        // Surface samples miss the ends of thin legs. Use exact extents for standing models.
        if how == How::UPRIGHT { m.set(7, Models::box__2(&ref_, 3)[1] as f64 - Models::box__2(r.v.peek(), 8)[1] as f64 * m[5]); }
        if how == How::HELD {
            // the grip runs through the hand: what lies at the origin along the thing is centred on what the game has there
            let B: Arr<Arr<f64>> = Models::place(&B0, &m);
            for k in 0..2 {
                let a: Arr<f64> = Models::middle(&A, k);
                let b: Arr<f64> = Models::middle(&B, k);
                if a[1] > 3. && b[1] > 3. { m.add(k * 4 + 3, a[0] - b[0]); }
            }
        }
        let near: Ref<bodies::Mesh> = Models::build(&r, &m, like, &ref_, how);
        let far: Ref<bodies::Mesh> = Models::build(&Models::thin(&r, most), &m, like, &ref_, how);
        let b: Arr<f32> = arr![9e9, 9e9, 9e9, -9e9, -9e9, -9e9];
        {
            let mut i: i32 = 0;
            while i < near.v.peek().len() {
                for k in 0..3 {
                    let c: f32 = f32::from_bits(near.v.peek()[i + k] as u32);
                    b.set(k, min(b[k], c));
                    b.set(k + 3, max(b[k + 3], c));
                }
                i += 9;
            }
        }
        Made::new(&near, &far, &b)
    }
    /// Middle of the spots near the hand and their number.
    pub fn middle(p: &Arr<Arr<f64>>, k: i32) -> Arr<f64> {
        let mut lo: f64 = 9e9;
        let mut hi: f64 = -9e9;
        let mut n: i32 = 0;
        for q in p.slice() {
            if q[2].abs() < 0.05 {
                lo = min(lo, q[k]);
                hi = max(hi, q[k]);
                n += 1;
            }
        }
        arr![(lo + hi) / 2., n as f64]
    }
    /// Spots spread evenly over a surface.
    pub fn spots(v: &Arr<f32>, step: i32, t: &Arr<i32>, n: i32) -> Arr<Arr<f64>> {
        let f: i32 = t.len() / 3;
        let sum: Arr<f64> = Arr::<f64>::new(f + 1);
        for i in 0..f {
            let a: i32 = t[i * 3] * step;
            let b: i32 = t[i * 3 + 1] * step;
            let c: i32 = t[i * 3 + 2] * step;
            let x: f64 = (v[b] - v[a]) as f64;
            let y: f64 = (v[b + 1] - v[a + 1]) as f64;
            let z: f64 = (v[b + 2] - v[a + 2]) as f64;
            let X: f64 = (v[c] - v[a]) as f64;
            let Y: f64 = (v[c + 1] - v[a + 1]) as f64;
            let Z: f64 = (v[c + 2] - v[a + 2]) as f64;
            sum.set(i + 1, sum[i] + (Models::sq(y * Z - z * Y) + Models::sq(z * X - x * Z) + Models::sq(x * Y - y * X)).sqrt());
        }
        let r: Random = Random::new(5);
        let o: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(n + 6);
        for i in 0..n {
            let mut k: i32 = sum.binary_search((i as f64 + r.next_double()) / n as f64 * sum[f]);
            if k < 0 { k = -k - 2; }
            k = max(0, min(f - 1, k));
            let mut p: f64 = r.next_double();
            let mut q: f64 = r.next_double();
            if p + q > 1. {
                p = 1. - p;
                q = 1. - q;
            }
            let a: i32 = t[k * 3] * step;
            let b: i32 = t[k * 3 + 1] * step;
            let c: i32 = t[k * 3 + 2] * step;
            o.set(i, Arr::<f64>::new(3));
            for e in 0..3 { o[i].set(e, v[a + e] as f64 + (v[b + e] - v[a + e]) as f64 * p + (v[c + e] - v[a + e]) as f64 * q); }
        }
        // and the outermost corner on every side
        for e in 0..6 {
            let mut best: i32 = t[0];
            for i in t.iter() {
                if if e < 3 { v[i * step + e] < v[best * step + e] } else { v[i * step + e - 3] > v[best * step + e - 3] } { best = i; }
            }
            o.set(n + e, arr![v[best * step] as f64, v[best * step + 1] as f64, v[best * step + 2] as f64]);
        }
        o
    }
    pub fn sq(x: f64) -> f64 { x * x }
    pub fn place(p: &Arr<Arr<f64>>, m: &Arr<f64>) -> Arr<Arr<f64>> {
        let o: Arr<Arr<f64>> = grid![f64; p.len(), 3];
        for i in 0..p.len() {
            for r in 0..3 { o[i].set(r, m[r * 4] * p[i][0] + m[r * 4 + 1] * p[i][1] + m[r * 4 + 2] * p[i][2] + m[r * 4 + 3]); }
        }
        o
    }
    pub fn ends(p: &Arr<Arr<f64>>) -> Arr<f64> {
        let b: Arr<f64> = arr![9e9, 9e9, 9e9, -9e9, -9e9, -9e9];
        for q in p.slice() {
            for k in 0..3 {
                b.set(k, min(b[k], q[k]));
                b.set(k + 3, max(b[k + 3], q[k]));
            }
        }
        b
    }
    /// Mean distance from every spot of one surface to the nearest of the other, both ways.
    pub fn apart(a: &Arr<Arr<f64>>, b: &Arr<Arr<f64>>) -> f64 {
        let mut a = a.clone();
        let mut b = b.clone();
        let mut s: f64 = 0.;
        for t in 0..2 {
            for p in a.iter() {
                let mut d: f64 = 9e9;
                for q in b.iter() { d = min(d, Models::sq(p[0] - q[0]) + Models::sq(p[1] - q[1]) + Models::sq(p[2] - q[2])); }
                s += d.sqrt();
            }
            let c: Arr<Arr<f64>> = a.clone();
            a = b.clone();
            b = c.clone();
        }
        s
    }
    pub fn build(r: &Ref<Raw>, m: &Arr<f64>, like: &Ref<bodies::Mesh>, ref_: &Arr<f32>, how: How) -> Ref<bodies::Mesh> {
        let n: i32 = r.col.peek().len();
        let v: Arr<i32> = Arr::<i32>::new(n * 9);
        let s: f64 = (Models::sq(m[0]) + Models::sq(m[4]) + Models::sq(m[8])).sqrt();
        let bones: bool = like.bones.get() > 1 && ref_.len() > 0;
        let grid: Map<i64, Arr<i32>> = Map::new();
        let cell: f64 = 0.03;
        if bones {
            for i in 0..ref_.len() / 3 {
                let k: i32 = i;
                grid.merge(Models::slot(ref_[i * 3] as f64, ref_[i * 3 + 1] as f64, ref_[i * 3 + 2] as f64, cell, 0, 0, 0), arr![i], |p: &Arr<i32>,
                    q: &Arr<i32>| {
                    let o: Arr<i32> = p.copy_of(p.len() + 1);
                    o.set(p.len(), k);
                    return o.clone();
                });
            }
        }
        List::range(0, n).parallel().for_each(|&i: &i32| {
            let o: i32 = i * 9;
            let f: i32 = i * 8;
            let p: Arr<f64> = Arr::<f64>::new(3);
            let q: Arr<f64> = Arr::<f64>::new(3);
            for k in 0..3 {
                p.set(k, m[k * 4] * r.v.peek()[f] as f64 + m[k * 4 + 1] * r.v.peek()[f + 1] as f64 + m[k * 4 + 2] * r.v.peek()[f + 2] as f64 + m[k * 4 + 3]);
                q.set(k, (m[k * 4] * r.v.peek()[f + 3] as f64 + m[k * 4 + 1] * r.v.peek()[f + 4] as f64 + m[k * 4 + 2] * r.v.peek()[f + 5] as f64) / s);
                v.set(o + k, ((p[k] as f32).to_bits() as i32));
            }
            v.set(o + 3, Sculpt::oct(q[0], q[1], q[2]));
            v.set(o + 4, r.col.peek()[i]);
            let mut part: i32 = 0;
            v.set(o + 6, 255);
            if bones {
                let b: i32 = Models::nearest(&p, ref_, &grid, cell);
                v.set(o + 5, like.v.peek()[b * 9 + 5]);
                v.set(o + 6, like.v.peek()[b * 9 + 6]);
                part = like.v.peek()[b * 9 + 7] & 31;
            }
            let z: Ref<Surface> = r.skin.peek()[r.mat.peek()[i]].clone();
            v.set(o + 7, part | (if how == How::HELD { 1_i32 << 10 } else { 0 }) | z.material.get() << 16 | z.sheet.get() << 24);
            v.set(o + 8, round_f((z.u.get() + Models::in_(r.v.peek()[f + 6] as f64) * z.w.get()) as f32 * 16384.) & 0xffff | (round_f((z.v.get()
                + Models::in_(r.v.peek()[f + 7] as f64) * z.w.get()) as f32 * 16384.) & 0xffff) << 16);
        });
        bodies::Mesh::new(&v, &r.tri.peek().copy(), like.bones.get())
    }
    /// Places outside the picture come from pictures that repeat.
    pub fn in_(u: f64) -> f64 { if u >= 0. && u <= 1. { u } else { u - u.floor() } }
    pub fn slot(x: f64, y: f64, z: f64, c: f64, i: i32, j: i32, k: i32) -> i64 {
        ((x / c).floor() as i64 + i as i64 & 0x1fffff as i64) << 42 | ((y / c).floor() as i64 + j as i64 & 0x1fffff as i64) << 21 | (z / c).floor() as i64
            + k as i64 & 0x1fffff as i64
    }
    pub fn nearest(p: &Arr<f64>, ref_: &Arr<f32>, g: &Map<i64, Arr<i32>>, c: f64) -> i32 {
        let mut best: i32 = -1;
        let mut d: f64 = 9e9;
        for R in 0_i32..7 {
            if best >= 0 && d < Models::sq((R - 1) as f64 * c) { break; }
            for i in -R..=R {
                for j in -R..=R {
                    for k in -R..=R {
                        if max(i.abs(), max(j.abs(), k.abs())) != R { continue; }
                        let l: Arr<i32> = g.get(&Models::slot(p[0], p[1], p[2], c, i, j, k));
                        if !l.is_null() {
                            for q in l.iter() {
                                let e: f64 = Models::sq(ref_[q * 3] as f64 - p[0]) + Models::sq(ref_[q * 3 + 1] as f64 - p[1]) + Models::sq(ref_[q * 3
                                    + 2] as f64 - p[2]);
                                if e < d {
                                    d = e;
                                    best = q;
                                }
                            }
                        }
                    }
                }
            }
        }
        if best < 0 {
            for q in 0..ref_.len() / 3 {
                let e: f64 = Models::sq(ref_[q * 3] as f64 - p[0]) + Models::sq(ref_[q * 3 + 1] as f64 - p[1]) + Models::sq(ref_[q * 3 + 2] as f64 - p[2]);
                if e < d {
                    d = e;
                    best = q;
                }
            }
        }
        best
    }
}

/// v: eight numbers per corner (place, normal, place in the picture); col: its colour; mat: which surface.
#[derive(Default)]
#[repr(C)]
pub struct Raw {
    pub name: Var<Str>,
    pub v: Var<Arr<f32>>,
    pub col: Var<Arr<i32>>,
    pub mat: Var<Arr<i32>>,
    pub tri: Var<Arr<i32>>,
    pub skin: Var<Arr<Ref<Surface>>>,
    /// From a .skin file beside the model (tools/bind.py): bones, weights, part and cut of every corner, the bones' names and the measures of the body.
    pub bone: Var<Arr<i32>>,
    pub pull: Var<Arr<i32>>,
    pub part: Var<Arr<i32>>,
    pub names: Var<Arr<Str>>,
    pub add: Var<Any>,
    pub size: Var<Map<Str, Any>>,
    pub joints: Var<Map<Str, Any>>,
    /// Painted nearly white, to take the whole colour of a creature.
    pub full: Var<bool>,
}
impl rt::Obj for Raw {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 19, name: "engine.anim.Models$Raw", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.v, to);
        rt::cycles::see(&self.col, to);
        rt::cycles::see(&self.mat, to);
        rt::cycles::see(&self.tri, to);
        rt::cycles::see(&self.skin, to);
        rt::cycles::see(&self.bone, to);
        rt::cycles::see(&self.pull, to);
        rt::cycles::see(&self.part, to);
        rt::cycles::see(&self.names, to);
        rt::cycles::see(&self.add, to);
        rt::cycles::see(&self.size, to);
        rt::cycles::see(&self.joints, to);
    }
}
#[allow(dead_code)]
impl Raw {
    pub fn new() -> Ref<Raw> {
        let it = Ref::<Raw>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

/// Pictures of a surface: colour, slope and shine, light. The numbers stand in for missing ones.
#[derive(Default)]
#[repr(C)]
pub struct Surface {
    pub base: Var<Ref<Pic>>,
    pub normal: Var<Ref<Pic>>,
    pub rough: Var<Ref<Pic>>,
    pub light: Var<Ref<Pic>>,
    pub roughness: Var<f64>,
    pub metal: Var<f64>,
    pub shines: Var<Arr<f64>>,
    /// Takes a colour everywhere, not only where it is metal.
    pub whole: Var<bool>,
    pub material: Var<i32>,
    pub sheet: Var<i32>,
    pub u: Var<f64>,
    pub v: Var<f64>,
    pub w: Var<f64>,
    pub size: Var<i32>,
    pub name: Var<Str>,
}
impl rt::Obj for Surface {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 20, name: "engine.anim.Models$Surface", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.base, to);
        rt::cycles::see(&self.normal, to);
        rt::cycles::see(&self.rough, to);
        rt::cycles::see(&self.light, to);
        rt::cycles::see(&self.shines, to);
    }
}
#[allow(dead_code)]
impl Surface {
    pub fn new() -> Ref<Surface> {
        let it = Ref::<Surface>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.roughness.set(0.75);
        self.shines.set(arr![0., 0., 0.]);
        self.material.set(Sculpt::PAINTED);
    }
    pub fn gutter(&self) -> i32 { max(2, min(Models::GUTTER, self.size.get() / 32)) }
}

/// A picture inside a file, unpacked only while it is needed: all of them at once would fill the memory.
#[derive(Default)]
#[repr(C)]
pub struct Pic {
    pub file: Fin<Arr<i8>>,
    pub w: Fin<i32>,
    pub h: Fin<i32>,
}
impl rt::Obj for Pic {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 21, name: "engine.anim.Models$Pic", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.file, to); }
}
#[allow(dead_code)]
impl Pic {
    pub fn new(a: &Arr<i8>) -> Ref<Pic> {
        let it = Ref::<Pic>::alloc(); it.construct(a); it
    }
    pub fn construct(&self, a: &Arr<i8>) {
        Fin::init(&self.file, a.clone());
        let in_: Buf = Buf::new(a.len());
        in_.put_bytes(a).flip();
        let x: Arr<i32> = Arr::<i32>::new(1);
        let y: Arr<i32> = Arr::<i32>::new(1);
        let c: Arr<i32> = Arr::<i32>::new(1);
        let ok: bool = pic::info(&in_, &x, &y, &c);
        ();
        if !ok { Ex::text(ExKind::Io, &s!("a picture inside is not PNG or JPEG")).throw(); }
        let s: f64 = min(1., 2048. / max(x[0], y[0]) as f64);
        Fin::init(&self.w, round(x[0] as f64 * s) as i32);
        Fin::init(&self.h, round(y[0] as f64 * s) as i32);
    }
    pub fn open(&self) -> Ref<pictures::Img> {
        {
            let end = attempt(|| -> Flow<Ref<pictures::Img>> {
                return Flow::Return(Models::picture(&self.file));
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => unreachable!(),
                Ok(Flow::Return(v)) => { return v; }
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => {
                    Log::error(&s!("picture of a model"), &e);
                    return pictures::Img::new(4, 4);
                }
                Err(e) => e.throw(),
            }
        }
    }
}

/// Collects corners.
#[derive(Default)]
#[repr(C)]
pub struct Pile {
    pub v: Var<Arr<f32>>,
    pub col: Var<Arr<i32>>,
    pub mat: Var<Arr<i32>>,
    pub tri: Var<Arr<i32>>,
    pub n: Var<i32>,
    pub t: Var<i32>,
}
impl rt::Obj for Pile {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 22, name: "engine.anim.Models$Pile", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.v, to);
        rt::cycles::see(&self.col, to);
        rt::cycles::see(&self.mat, to);
        rt::cycles::see(&self.tri, to);
    }
}
#[allow(dead_code)]
impl Pile {
    pub fn new() -> Ref<Pile> {
        let it = Ref::<Pile>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.v.set(Arr::<f32>::new(8 * 4096));
        self.col.set(Arr::<i32>::new(4096));
        self.mat.set(Arr::<i32>::new(4096));
        self.tri.set(Arr::<i32>::new(4096));
    }
    pub fn corner(&self, p: &Arr<f64>, m: &Arr<f64>, u: f64, w: f64, c: i32, s: i32) -> i32 {
        if self.n.get() == self.col.peek().len() {
            self.v.set(self.v.get().copy_of(self.v.peek().len() * 2));
            self.col.set(self.col.get().copy_of(self.n.get() * 2));
            self.mat.set(self.mat.get().copy_of(self.n.get() * 2));
        }
        let o: i32 = self.n.get() * 8;
        for k in 0..3 {
            self.v.peek().set(o + k, p[k] as f32);
            self.v.peek().set(o + 3 + k, m[k] as f32);
        }
        self.v.peek().set(o + 6, u as f32);
        self.v.peek().set(o + 7, w as f32);
        self.col.peek().set(self.n.get(), c);
        self.mat.peek().set(self.n.get(), s);
        self.n.inc()
    }
    pub fn idx(&self, i: i32) {
        if self.t.get() == self.tri.peek().len() { self.tri.set(self.tri.get().copy_of(self.t.get() * 2)); }
        self.tri.get().set(self.t.inc(), i);
    }
    pub fn raw(&self, s: &Arr<Ref<Surface>>) -> Ref<Raw> {
        let r: Ref<Raw> = Raw::new();
        r.v.set(self.v.get().copy_of(self.n.get() * 8));
        r.col.set(self.col.get().copy_of(self.n.get()));
        r.mat.set(self.mat.get().copy_of(self.n.get()));
        r.tri.set(self.tri.get().copy_of(self.t.get()));
        r.skin.set(s.clone());
        r
    }
}

pub type Spot = dyn Fn(i32) -> Arr<f64>;

pub type Tone = dyn Fn(i32) -> i32;

// ------------------------------------------------------------------ fitting
/// HELD: any way round, as long as the game's thing, with the hand where its hand is. UPRIGHT: stands as it was made, may turn about the upright axis. WORN:
/// the same, sized to cover the game's piece.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct How(pub i16);
#[derive(Default)]
pub struct HowData {}
rt::kinds!(How, HowData, HowStatics, "engine.anim.Models.How", ["HELD", "UPRIGHT", "FACING", "GUN", "WORN"]);
/// What all of `How` share.
#[derive(Default)]
pub struct HowStatics { pub all: rt::shared::Kinds<How, HowData>, }
static HOW_STATICS: rt::shared::Statics<HowStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl How {
    pub const HELD: How = How(0);
    pub const UPRIGHT: How = How(1);
    /// Like UPRIGHT, but its front is already where the game wants it.
    pub const FACING: How = How(2);
    /// Held, muzzle up and hammer to the left in the file.
    pub const GUN: How = How(3);
    pub const WORN: How = How(4);
    #[inline]
    pub fn st() -> &'static HowStatics { HOW_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static HowStatics) { st.all.make(5, How); }
    pub fn construct(self) {}
}

/// A finished mesh and its box.
#[derive(Default)]
#[repr(C)]
pub struct Made {
    pub near: Ref<bodies::Mesh>,
    pub far: Ref<bodies::Mesh>,
    pub box_: Arr<f32>,
}
impl rt::Obj for Made {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 26, name: "engine.anim.Models$Made", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.near, to);
        rt::cycles::see(&self.far, to);
        rt::cycles::see(&self.box_, to);
    }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.near, &o.near) && rt::Key::same(&self.far, &o.far) && rt::Key::same(&self.box_, &o.box_))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.near)), rt::Key::hash(&self.far)), rt::Key::hash(&self.box_)))
    }
}
#[allow(dead_code)]
impl Made {
    pub fn new(near: &Ref<bodies::Mesh>, far: &Ref<bodies::Mesh>, box_: &Arr<f32>) -> Ref<Made> { Ref::new(Made { near: near.clone(), far: far.clone(),
        box_: box_.clone() }) }
}

