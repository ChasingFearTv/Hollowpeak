#[allow(unused_imports)]
use crate::prelude::*;

/// Source textures are shared between block faces and the continuous terrain.
/// The normal block and ground overrides still have final say.
pub struct Surfaces;
/// What all of `Surfaces` share.
#[derive(Default)]
pub struct SurfacesStatics {
    pub LAND: Fin<Arr<Str>>,
    pub files: Fin<Map<Str, Path>>,
}
static SURFACES_STATICS: rt::shared::Statics<SurfacesStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Surfaces {
    // RG = signed tangent normal XY, B = perceptual roughness, A = emission mask.
    // Keep this array at 256 even with 1K overrides. The height channel stays at full resolution.
    pub const RES: i32 = 256;
    #[inline]
    pub fn st() -> &'static SurfacesStatics { SURFACES_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static SurfacesStatics) {
        Fin::init(&st.LAND, arr![s!("Turf"), s!("Soil"), s!("Sand"), s!("Snow"), s!("Stone"), s!("Slate"), s!("Red Rock"), s!("Clay"), s!("Moss"), s!("Ice"),
            s!("Skystone"), s!("Gravel"), s!("Oak Bark"), Str::NULL, s!("Honeycomb")]);
        Fin::init(&st.files, Pictures::list(&arr![s!("materials")]));
    }
    pub fn revision() -> i64 {
        // A ZIP extraction can change the file times. Hash the sorted asset names and bytes.
        let crc: Crc = Crc::new();
        let buf: Arr<i8> = Arr::<i8>::new(65536);
        for file in Surfaces::st().files.values().iter() {
            {
                let end = attempt(|| -> Flow<()> {
                    let in_: Input = Input::open(&file);
                    let end = attempt(|| -> Flow<()> {
                        crc.update(&file.get_file_name().to_str().get_bytes());
                        crc.update_one(0);
                        {
                            let mut n: i32 = Default::default();
                            while ({ n = in_.read(&buf); n }) > 0 { crc.update_part(&buf, 0, n); }
                        }
                        #[allow(unreachable_code)] Flow::On
                    });
                    in_.close();
                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                    #[allow(unreachable_code)] Flow::On
                });
                match end {
                    Ok(Flow::On) => {}
                    #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                    Err(e) if e.is(Catch::Io) => { Ex::both(ExKind::UncheckedIo, &cat!("Cannot read material ", file), &e).throw(); }
                    Err(e) => e.throw(),
                }
            }
        }
        crc.get_value()
    }
    pub fn fixture(l: i32) -> Str {
        match l {
            Blocks::X_LOGTOP => { s!("Endgrain") }
            Blocks::X_CACTUS => { s!("Cactus") }
            Blocks::X_BARK_PALM => { s!("Palm") }
            Blocks::X_CRYSTAL => { s!("Crystal") }
            Blocks::X_FURN_FRONT => { s!("Furnace") }
            Blocks::X_CHEST_SIDE => { s!("Chest") }
            Blocks::X_CHEST_TOP => { s!("Chest Lid") }
            Blocks::X_SHELF => { s!("Bookshelf") }
            Blocks::X_BENCH_TOP => { s!("Workbench Top") }
            Blocks::X_BENCH_SIDE => { s!("Workbench") }
            Blocks::X_TIMBER => { s!("Timber") }
            Blocks::X_COMB => { s!("Honeycomb") }
            Blocks::X_RUNE => { s!("Runestone") }
            Blocks::X_LAMP => { s!("Lamp") }
            Blocks::X_CAP => { s!("Cap") }
            Blocks::X_STEM => { s!("Stem") }
            _ => { Str::NULL }
        }
    }
    pub fn sample(l: i32) -> Str {
        match l {
            Blocks::X_BARK_OAK => { s!("Oak Bark") }
            Blocks::X_BARK_BIRCH => { s!("Birch Bark") }
            Blocks::X_BARK_PINE | Blocks::X_BARK_CHERRY => { s!("Pine Bark") }
            Blocks::X_BARK_ANCIENT => { s!("Heartwood") }
            Blocks::X_P_OAK | Blocks::X_BENCH_TOP | Blocks::X_BENCH_SIDE | Blocks::X_CHEST_TOP | Blocks::X_CHEST_SIDE | Blocks::X_DOOR_LO | Blocks::X_DOOR_HI | Blocks::X_BED_SIDE => { s!("Oak") }
            Blocks::X_P_BIRCH => { s!("Birch") }
            Blocks::X_P_PINE | Blocks::X_P_PALM => { s!("Pine") }
            Blocks::X_P_CHERRY => { s!("Cherry") }
            Blocks::X_BR_STONE | Blocks::X_FURN_SIDE => { s!("Stone Bricks") }
            Blocks::X_BR_CLAY => { s!("Clay Bricks") }
            Blocks::X_BR_SAND => { s!("Sandstone Bricks") }
            Blocks::X_BR_MOSSY => { s!("Mossy Bricks") }
            Blocks::X_BR_SLATE => { s!("Slate Bricks") }
            Blocks::X_COBBLE => { s!("Cobblestone") }
            Blocks::X_THATCH => { s!("Thatch") }
            Blocks::X_PLASTER | Blocks::X_TIMBER => { s!("Plaster") }
            Blocks::X_MARBLE => { s!("Marble") }
            Blocks::X_METAL => { s!("Iron") }
            Blocks::X_ROOF => { s!("Shingles") }
            Blocks::X_WOOL | Blocks::X_BED_TOP => { s!("Wool") }
            Blocks::X_STONE | Blocks::X_ORE | Blocks::X_DEEPORE | Blocks::X_BEDROCK | Blocks::X_RUNE => { s!("Stone") }
            Blocks::X_DIRT | Blocks::X_TILTH => { s!("Soil") }
            Blocks::X_REDROCK => { s!("Red Rock") }
            Blocks::X_SAND => { s!("Sand") }
            Blocks::X_SNOW => { s!("Snow") }
            Blocks::X_SLATE => { s!("Slate") }
            Blocks::X_CLAY => { s!("Clay") }
            Blocks::X_ICE => { s!("Ice") }
            Blocks::X_MOSS => { s!("Moss") }
            Blocks::X_SKYSTONE => { s!("Skystone") }
            Blocks::X_TURF_TOP => { s!("Turf") }
            Blocks::X_PATH => { s!("Gravel") }
            _ => { Str::NULL }
        }
    }
    pub fn read(name: &Str, repeat: bool) -> Ref<Tile> {
        if name.is_null() { return Ref::NULL; }
        let f: Path = Surfaces::st().files.get(&Pictures::key(name));
        if f.is_null() { return Ref::NULL; }
        let src: Ref<pictures::Img> = Pictures::load(&f);
        if src.is_null() { return Ref::NULL; }
        let square: Ref<pictures::Img> = Pictures::square(&src);
        let im: Ref<pictures::Img> = Pictures::scale(&(if repeat { Pictures::even(&Pictures::seamless(&square), 0.58) } else { square.clone() }), 512, 512);
        Tile::new(&im.p, &Pictures::height(&im), &Pictures::mean(&im))
    }
    pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
    pub fn sat(x: f32) -> f32 { min(1., max(0., x)) }
    pub fn pack(f: f32) -> i8 { round_f(255. * Surfaces::sat(f)) as i8 }
    pub fn value(pixel: i32, k: i32) -> f32 { (pixel >> 16 - 8 * k & 255) as f32 / 255. }
    pub fn relative(tile: &Ref<Tile>, i: i32, k: i32) -> f32 { ((Surfaces::value(tile.color[i], k) * 255.) as f64 / max(tile.mean[k], 15.)) as f32 }
    pub fn terrain(l: i32, r: &Arr<f32>, g: &Arr<f32>, b: &Arr<f32>, h: &Arr<f32>) {
        let tile: Ref<Tile> = if l < Surfaces::st().LAND.len() { Surfaces::read(&Surfaces::st().LAND[l], true) } else { Ref::NULL };
        if tile.is_null() { return; }
        let strength: f32 = match l {
            Grounds::SNOW | Grounds::ICE | Grounds::SAND => { 0.38 }
            Grounds::TURF | Grounds::MOSS => { 0.54 }
            _ => { 0.82 }
        };
        let channels: Arr<Arr<f32>> = arr![r.clone(), g.clone(), b.clone()];
        for i in 0..h.len() {
            for k in 0..3 {
                channels[k].clone().set(i, Surfaces::mix(channels[k][i], Surfaces::relative(&tile, i, k), strength));
            }
            h.set(i, Surfaces::mix(h[i], (tile.height[i] as i32 & 255) as f32 / 255., strength * 0.84));
        }
    }
    pub fn brightness(d: &Arr<i8>) -> f32 {
        let mut s: f64 = 0.;
        let mut n: f64 = 0.;
        for i in (0..d.len()).step_by(4) {
            let a: i32 = d[i + 3] as i32 & 255;
            if a < 128 { continue; }
            s += (d[i] as i32 & 255) as f64 * 0.28 + (d[i + 1] as i32 & 255) as f64 * 0.59 + (d[i + 2] as i32 & 255) as f64 * 0.13;
            n += 255.;
        }
        if n == 0. { 0.6 } else { (s / n) as f32 }
    }
    pub fn brightness_1(m: &Ref<pictures::Img>) -> f32 {
        let mut s: f64 = 0.;
        let mut n: f64 = 0.;
        for c in m.p.iter() {
            if ((c as u32 >> 24) as i32) < 128 { continue; }
            s += 0.14 + 0.98 * (Surfaces::value(c, 0) as f64 * 0.28 + Surfaces::value(c, 1) as f64 * 0.59 + Surfaces::value(c, 2) as f64 * 0.13);
            n += 1.;
        }
        if n == 0. { 0.6 } else { (s / n) as f32 }
    }
    /// One picture of a plant becomes a low bunch of small ones: a single flower as large as a block looks wrong.
    pub fn bunch(a: &Ref<pictures::Img>) -> Ref<pictures::Img> {
        let mut a = a.clone();
        a = Pictures::trim(&a);
        let o: Ref<pictures::Img> = pictures::Img::new(512, 512);
        for q in arr![arr![0.27, 0.50], arr![0.73, 0.46], arr![0.50, 0.56], arr![0.17, 0.36], arr![0.84, 0.35], arr![0.52, 0.40]].iter() {
            let s: f64 = min(512. * q[1] / a.h.get() as f64, 512_f64 * 0.40 / a.w.get() as f64);
            let b: Ref<pictures::Img> = Pictures::scale(&a, max(1, (a.w.get() as f64 * s) as i32), max(1, (a.h.get() as f64 * s) as i32));
            Pictures::put(&o, &b, max(0, min(512 - b.w.get(), (512. * q[0]) as i32 - b.w.get() / 2)), 512 - b.h.get());
        }
        o
    }
    pub fn foliage(l: i32, d: &Arr<i8>) -> bool {
        let name: Str = match l {
            Blocks::X_FL_RED => { s!("Poppy") }
            Blocks::X_FL_YELLOW => { s!("Sunbloom") }
            Blocks::X_FL_BLUE => { s!("Skybell") }
            Blocks::X_FL_WHITE => { s!("Daisy") }
            Blocks::X_REED => { s!("Reeds") }
            Blocks::X_FERN => { s!("Fern") }
            Blocks::X_DEADBUSH => { s!("Dry grass") }
            Blocks::X_TALLGRASS => { s!("Tall grass") }
            Blocks::X_SAPLING => { s!("Sapling") }
            Blocks::X_LILY => { s!("Lily") }
            Blocks::X_MOONBLOOM => { s!("Moonbloom") }
            Blocks::X_HEATHER => { s!("Heather") }
            Blocks::X_LEAF | Blocks::X_LEAFB | Blocks::X_LEAFCUBE => { s!("Oak leaves") }
            Blocks::X_NEEDLE | Blocks::X_NEEDLEB => { s!("Pine needles") }
            Blocks::X_BLOSSOM | Blocks::X_BLOSSOMB => { s!("Blossoms") }
            Blocks::X_FROND => { s!("Frond") }
            _ => { Str::NULL }
        };
        if name.is_null() { return false; }
        let path: Path = Surfaces::st().files.get(&Pictures::key(&name));
        if path.is_null() { return false; }
        let source: Ref<pictures::Img> = Pictures::load(&path);
        if source.is_null() { return false; }
        let cluster: bool = l == Blocks::X_LEAFB || l == Blocks::X_NEEDLEB || l == Blocks::X_BLOSSOMB || l == Blocks::X_LEAFCUBE;
        let tinted: bool = cluster || l == Blocks::X_LEAF || l == Blocks::X_NEEDLE || l == Blocks::X_BLOSSOM || l == Blocks::X_FROND || l == Blocks::X_FERN
            || l == Blocks::X_TALLGRASS;
        let im: Ref<pictures::Img> = if l >= Blocks::X_FL_RED && l <= Blocks::X_FL_WHITE
            || l == Blocks::X_MOONBLOOM { Surfaces::bunch(&source) } else { Pictures::scale(&source, 512, 512) };
        // Leaves take their colour from the tree and the land, so they have to be as bright as the painted ones were.
        let even: f32 = if tinted && l != Blocks::X_LEAFCUBE { Surfaces::brightness(d) / max(0.05, Surfaces::brightness_1(&im)) } else { 1. };
        for y in 0..512 {
            for x in 0..512 {
                let i: i32 = x + y * 512;
                let mut c: i32 = im.p[i];
                if cluster {
                    // Rotate and interleave the branches to keep the voxel canopy dense.
                    for k in 1..=4 {
                        let a: i32 = x * 2 + k * 207 & 511;
                        let b: i32 = y * 2 + k * 91 & 511;
                        let q: i32 = im.p[match k {
                            1 => { a + 512 * b }
                            2 => { b + 512 * (511 - a) }
                            3 => { 511 - a + 512 * (511 - b) }
                            _ => { 511 - b + 512 * a }
                        }];
                        if (q as u32 >> 24) as i32 > (c as u32 >> 24) as i32 { c = q; }
                    }
                }
                let grey: f32 = 0.14 + 0.98 * (Surfaces::value(c, 0) * 0.28 + Surfaces::value(c, 1) * 0.59 + Surfaces::value(c, 2) * 0.13);
                if l == Blocks::X_LEAFCUBE {
                    for ch in 0..3 {
                        d.set(i * 4 + ch, Surfaces::pack((d[i * 4 + ch] as i32 & 255) as f32 / 255. * (0.68 + 0.65 * grey)));
                    }
                    continue;
                }
                for ch in 0..3 { d.set(i * 4 + ch, Surfaces::pack(if tinted { grey * even } else { Surfaces::value(c, ch) })); }
                d.set(i * 4 + 3, (c as u32 >> 24) as i32 as i8);
            }
        }
        true
    }
    pub fn edge(l: i32, d: &Arr<i8>) {
        let sub: Ref<Tile> = Surfaces::read(&(if l == Blocks::X_MOSS_SIDE { s!("Stone") } else { s!("Soil") }), true);
        let top: Ref<Tile> = Surfaces::read(&(if l == Blocks::X_MOSS_SIDE { s!("Moss") } else if l == Blocks::X_SNOW_SIDE { s!("Snow") } else { s!("Turf") }),
            true);
        if sub.is_null() || top.is_null() { return; }
        for i in 0..512 * 512 {
            let j: i32 = i * 4;
            let cover: f32 = (d[j + 3] as i32 & 255) as f32 / 255.;
            let t: f32 = if l == Blocks::X_TURF_SIDE { cover } else { Surfaces::sat((cover - 0.22) * 2.) };
            for k in 0..3 {
                let tex: f32 = Surfaces::mix(Surfaces::relative(&sub, i, k), Surfaces::relative(&top, i, if l == Blocks::X_TURF_SIDE { 1 } else { k }), t);
                d.set(j + k, Surfaces::pack((d[j + k] as i32 & 255) as f32 / 255. * (0.28 + 0.72 * tex)));
            }
            if l != Blocks::X_TURF_SIDE {
                d.set(j + 3, Surfaces::pack(0.62 * cover + 0.38 * Surfaces::mix((sub.height[i] as i32 & 255) as f32 / 255.,
                    (top.height[i] as i32 & 255) as f32 / 255., t)));
            }
        }
    }
    pub fn face(l: i32, d: &Arr<i8>) {
        if Surfaces::foliage(l, d) { return; }
        if l == Blocks::X_TURF_SIDE || l == Blocks::X_SNOW_SIDE || l == Blocks::X_MOSS_SIDE {
            Surfaces::edge(l, d);
            return;
        }
        if l == Blocks::X_GLASS || l == Blocks::X_LADDER {
            let oak: Ref<Tile> = Surfaces::read(&s!("Oak"), true);
            if !oak.is_null() {
                for i in 0_i32..512 * 512 {
                    let p: i32 = i * 4;
                    if d[p + 3] as i32 == 0 { continue; }
                    let post: bool = if l == Blocks::X_LADDER { (i % 512 - 256).abs() > 126 } else { (i % 512 - 256).abs() > 227 };
                    let uv: i32 = if post { (i >> 9) + 512 * (511 - (i & 511)) } else { i };
                    for k in 0..3 {
                        d.set(p + k, Surfaces::pack((d[p + k] as i32 & 255) as f32 / 255. * (0.19 + 0.81 * Surfaces::relative(&oak, uv, k))));
                    }
                }
            }
            return;
        }
        let detail: Ref<Tile> = Surfaces::read(&Surfaces::fixture(l), l == Blocks::X_CACTUS || l == Blocks::X_BARK_PALM || l == Blocks::X_CRYSTAL
            || l == Blocks::X_CAP || l == Blocks::X_STEM);
        if !detail.is_null() {
            {
                let mut i: i32 = 0;
                while i < detail.color.len() {
                    let p: i32 = i * 4;
                    let c: i32 = detail.color[i];
                    let r: f32 = Surfaces::value(c, 0);
                    let g: f32 = Surfaces::value(c, 1);
                    let b: f32 = Surfaces::value(c, 2);
                    let mut h: f32 = (detail.height[i] as i32 & 255) as f32 / 255.;
                    if l == Blocks::X_BENCH_TOP { h = 0.49 + 0.02 * h; }
                    if l == Blocks::X_RUNE { h = Surfaces::mix(h, 0.17, Surfaces::sat((b - r - 0.08) * 4.)); }
                    if l == Blocks::X_LAMP { h = Surfaces::mix(0.62 + 0.22 * h, 0.35, Surfaces::sat((g - r) * 3.)); }
                    if l == Blocks::X_FURN_FRONT && r - b > 0.25 { h *= 0.34; }
                    if l == Blocks::X_TIMBER { h = Surfaces::mix(0.43 + 0.15 * h, 0.78, Surfaces::sat((0.57 - g) * 4.)); }
                    d.set(p, Surfaces::pack(r));
                    d.set(p + 1, Surfaces::pack(g));
                    d.set(p + 2, Surfaces::pack(b));
                    d.set(p + 3, Surfaces::pack(h));
                    i += 1;
                }
            }
            return;
        }
        let tile: Ref<Tile> = Surfaces::read(&Surfaces::sample(l), true);
        if tile.is_null() { return; }
        let neutral: bool = l == Blocks::X_ROOF || l == Blocks::X_METAL || l == Blocks::X_WOOL || l == Blocks::X_TURF_TOP;
        let pattern: bool = l >= Blocks::X_BR_STONE && l <= Blocks::X_BR_SLATE || l == Blocks::X_COBBLE || l == Blocks::X_FURN_SIDE || l == Blocks::X_ROOF
            || l == Blocks::X_WOOL || l == Blocks::X_THATCH || l >= Blocks::X_BARK_OAK && l <= Blocks::X_BARK_ANCIENT;
        let timber: bool = l >= Blocks::X_P_OAK && l <= Blocks::X_P_CHERRY;
        let fixture: bool = l == Blocks::X_TIMBER || l == Blocks::X_TILTH || l == Blocks::X_METAL || l == Blocks::X_RUNE || l == Blocks::X_BED_TOP
            || l == Blocks::X_BED_SIDE || l == Blocks::X_BENCH_TOP || l == Blocks::X_BENCH_SIDE || l == Blocks::X_CHEST_TOP || l == Blocks::X_CHEST_SIDE
            || l == Blocks::X_DOOR_LO || l == Blocks::X_DOOR_HI;
        {
            let mut i: i32 = 0;
            while i < tile.color.len() {
                'c1: {
                    let p: i32 = i * 4;
                    let z: f32 = (d[p + 3] as i32 & 255) as f32 / 255.;
                    let mut v: f32 = (tile.height[i] as i32 & 255) as f32 / 255.;
                    if l == Blocks::X_BR_CLAY {
                        // Pale mortar is brighter than the red clay, but sits behind its face.
                        let red: f32 = Surfaces::value(tile.color[i], 0) - Surfaces::value(tile.color[i], 1);
                        v = Surfaces::mix(0.20, v, Surfaces::sat((red - 0.04) * 7.));
                    }
                    let amount: f32 = if pattern { 0.94 } else if fixture { 0.37 } else if timber { 0.78 * Surfaces::sat(2. * z) } else { 0.68 };
                    if l == Blocks::X_RUNE && d[p + 1] as i32 & 255 > 194 { break 'c1; }
                    for k in 0..3 {
                        let a: f32 = (d[p + k] as i32 & 255) as f32 / 255.;
                        let rel: f32 = Surfaces::relative(&tile, i, if neutral { 1 } else { k });
                        let mut scan: f32 = if neutral { rel * (if l == Blocks::X_ROOF { 0.62 } else { 0.74 }) } else { Surfaces::value(tile.color[i], k) };
                        if l == Blocks::X_DEEPORE || l == Blocks::X_BEDROCK || l == Blocks::X_BARK_CHERRY || l == Blocks::X_P_PALM { scan = a * rel; }
                        if fixture { scan = a * rel; }
                        d.set(p + k, Surfaces::pack(Surfaces::mix(a, scan, amount)));
                    }
                    if l >= Blocks::X_BR_STONE && l <= Blocks::X_BR_SLATE {
                        let row: i32 = i / 512;
                        let edge: f32 = Surfaces::sat((4 - min(row, 511 - row)) as f32 * 0.26);
                        v = Surfaces::mix(v, 0.14, edge);
                        for k in 0..3 { d.set(p + k, Surfaces::pack((d[p + k] as i32 & 255) as f32 / 255. * (1. - 0.39 * edge))); }
                    }
                    d.set(p + 3, Surfaces::pack(if fixture || timber { z + (v - 0.55) * amount * 0.65 } else { Surfaces::mix(z, v, amount) }));
                }
                i += 1;
            }
        }
    }
    /// near: size of the array, RES or twice as much; more: how many materials of the library follow, with maps of their own.
    pub fn upload(baked: &Arr<Arr<i8>>, overrides: &Arr<Arr<Arr<i8>>>, levels: i32, looks: &Arr<i32>, near: i32, more: i32) -> i32 {
        let layers: i32 = overrides.len();
        let id: i32 = Gpu::tex3(glc::GL_TEXTURE_2D_ARRAY, glc::GL_RGBA8, near, near, layers + more, 1 + trailing_zeros(near), glc::GL_LINEAR, glc::GL_REPEAT);
        let maps: Arr<Arr<i8>> = Arr::<Arr<i8>>::new(layers);
        List::range(0, layers).parallel().for_each(|&l: &i32| {
            let rgba: Arr<i8> = if !overrides[l].is_null() { overrides[l].clone()[trailing_zeros(Art::N / Surfaces::RES)].clone() } else { baked[l * levels
                + 1].clone() };
            maps.set(l, Surfaces::map(l, &rgba, looks[l]));
            {
                let mut s: i32 = Surfaces::RES;
                while s < near {
                    maps.set(l, Textures::twice(&maps[l]));
                    s *= 2;
                }
            }
        });
        let b: Buf = Buf::new_big(near * near * 4);
        for l in 0..layers {
            b.clear();
            b.put_bytes(&maps[l].clone()).flip();
            Gl::gl_texture_sub_image3_d(id, 0, 0, 0, l, near, near, 1, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &b);
        }
        for from in (0..more).step_by(16) {
            let o: i32 = from;
            let some: Arr<Arr<i8>> = Arr::<Arr<i8>>::new(min(16, more - o));
            List::range(0, some.len()).parallel().for_each(|&k: &i32| { some.set(k, Library::surface(o + k, near)); });
            for k in 0..some.len() {
                b.clear();
                b.put_bytes(&some[k].clone()).flip();
                Gl::gl_texture_sub_image3_d(id, 0, 0, 0, layers + o + k, near, near, 1, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &b);
            }
        }
        Gl::gl_generate_texture_mipmap(id);
        Gl::gl_texture_parameterf(id, glc::GL_TEXTURE_MAX_ANISOTROPY, 4.);
        id
    }
    pub fn height(d: &Arr<i8>, x: i32, y: i32) -> f32 { (d[4 * ((x & 255) + (y & 255) * Surfaces::RES) + 3] as i32 & 255) as f32 / 255. }
    pub fn map(l: i32, d: &Arr<i8>, look: i32) -> Arr<i8> {
        let out: Arr<i8> = Arr::<i8>::new(d.len());
        let shine: f32 = (look & 255) as f32 / 255.;
        let mut slope: f32 = match l {
            Blocks::X_METAL | Blocks::X_MARBLE | Blocks::X_BED_TOP | Blocks::X_WOOL | Blocks::X_LAMP => { 0.65 }
            Blocks::X_BR_STONE | Blocks::X_BR_CLAY | Blocks::X_BR_MOSSY | Blocks::X_BR_SAND | Blocks::X_BR_SLATE | Blocks::X_COBBLE | Blocks::X_FURN_SIDE => { 2.7 }
            _ => { 2.3 }
        };
        if Art::holes(l) || l == Blocks::X_TURF_SIDE { slope = 0.; }
        for y in 0..Surfaces::RES {
            for x in 0..Surfaces::RES {
                let i: i32 = 4 * (x + Surfaces::RES * y);
                let r: f32 = (d[i] as i32 & 255) as f32 / 255.;
                let g: f32 = (d[i + 1] as i32 & 255) as f32 / 255.;
                let b: f32 = (d[i + 2] as i32 & 255) as f32 / 255.;
                let z: f32 = Surfaces::height(d, x, y);
                let dx: f32 = slope * (Surfaces::height(d, x - 1, y) - Surfaces::height(d, x + 1, y));
                let dy: f32 = slope * (Surfaces::height(d, x, y - 1) - Surfaces::height(d, x, y + 1));
                let nz: f32 = (1. / ((1. + dx * dx + dy * dy) as f64).sqrt()) as f32;
                let burnish: f32 = Surfaces::sat(0.45 + z * 0.64 + (r + g + b - 1.5) * 0.16 - (1. - nz) * 0.5);
                let mut emission: f32 = 0.;
                if look & Renderer::GLOW_RUNE != 0 { emission = Surfaces::sat((b - r - 0.10) * 4.5) * Surfaces::sat((b - 0.38) * 3.2); } else if look & Renderer::GLOW_FIRE != 0 { emission = Surfaces::sat((r - b - 0.24) * 3.5) * Surfaces::sat((r - 0.49) * 3.); } else if l == Blocks::X_LAMP { emission = Surfaces::sat((g - r - 0.04) * 3.1) * Surfaces::sat((b - 0.29) * 2.5); } else if look & Renderer::CRYSTAL != 0 { emission = Surfaces::sat((r - 0.38) * 1.7); } else if l == Blocks::X_CAP { emission = Surfaces::sat((g - 0.30) * 2.); }
                out.set(i, Surfaces::pack(0.5 + 0.5 * dx * nz));
                out.set(i + 1, Surfaces::pack(0.5 + 0.5 * dy * nz));
                out.set(i + 2, Surfaces::pack(1. - shine * (0.36 + 0.73 * burnish)));
                out.set(i + 3, Surfaces::pack(emission));
            }
        }
        out
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Tile {
    pub color: Arr<i32>,
    pub height: Arr<i8>,
    pub mean: Arr<f64>,
}
impl rt::Obj for Tile {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 397, name: "hp.Surfaces$Tile", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.color, to);
        rt::cycles::see(&self.height, to);
        rt::cycles::see(&self.mean, to);
    }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.color, &o.color) && rt::Key::same(&self.height, &o.height) && rt::Key::same(&self.mean, &o.mean))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.color)), rt::Key::hash(&self.height)), rt::Key::hash(&self.mean)))
    }
}
#[allow(dead_code)]
impl Tile {
    pub fn new(color: &Arr<i32>, height: &Arr<i8>, mean: &Arr<f64>) -> Ref<Tile> { Ref::new(Tile { color: color.clone(), height: height.clone(),
        mean: mean.clone() }) }
}

