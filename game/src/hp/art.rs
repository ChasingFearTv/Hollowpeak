#[allow(unused_imports)]
use crate::prelude::*;

/// The pictures in the folder art, and what in the game they belong to. Whatever has no picture keeps the look the game paints itself. Names are those shown
/// in the game: blocks/oak planks.png,
/// blocks/oak log top.png, ground/stone.png, items/iron sword.png, gui/button.png.
pub struct Art;
/// What all of `Art` share.
#[derive(Default)]
pub struct ArtStatics {
    /// Pictures by texture layer; layers from Blocks.LAYERS on were added for blocks that shared one before.
    pub px: Fin<Arr<Arr<i8>>>,
    pub from: Fin<Arr<i32>>,
    pub layers: Var<i32>,
    /// Close-up pictures of natural ground, and the colour of each.
    pub land: Fin<Arr<Arr<i8>>>,
    pub tone: Fin<Arr<i32>>,
    pub items: Var<Map<Str, Path>>,
    pub charms: Var<Map<Str, Path>>,
    pub open: Fin<Map<Str, rt::names::Task<Arr<i8>>>>,
    /// Files nothing in the game is called after.
    pub strange: Fin<List<Str>>,
    pub used: Var<i32>,
    pub ALSO: Fin<Map<i32, Arr<Str>>>,
    /// Things that are cut out: their layer, whether they stand on the ground (1 one plant, 2 a bunch of small ones), and names.
    pub CUT: Fin<Arr<Arr<Any>>>,
    /// Layers that are painted grey and take the colour of the block or the land.
    pub GREY: Fin<Set<i32>>,
    /// Pictures of one whole thing, which do not run on into their neighbours.
    pub FACES: Fin<Set<i32>>,
    // ------------------------------------------------------------------ pictures of the interface
    pub GUI: Fin<Arr<Arr<Str>>>,
}
static ART_STATICS: rt::shared::Statics<ArtStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Art {
    pub const N: i32 = 1024;
    // ------------------------------------------------------------------ pictures of items
    pub const ICON: i32 = Renderer::ICO;
    #[inline]
    pub fn st() -> &'static ArtStatics { ART_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static ArtStatics) {
        Fin::init(&st.px, Arr::<Arr<i8>>::new(128));
        Fin::init(&st.from, Arr::<i32>::new(128));
        st.layers.set(Blocks::LAYERS);
        Fin::init(&st.land, Arr::<Arr<i8>>::new(Grounds::COUNT));
        Fin::init(&st.tone, Arr::<i32>::new(Grounds::COUNT));
        st.items.set(Map::linked());
        st.charms.set(Map::linked());
        Fin::init(&st.open, Map::new());
        Fin::init(&st.strange, List::new());
        Fin::init(&st.ALSO, Map::new());
        {
            Art::also(Blocks::GRASS, &arr![s!("grass"), s!("grass block")]);
            Art::also(Blocks::DIRT, &arr![s!("dirt")]);
            Art::also(Blocks::REDROCK, &arr![s!("red stone")]);
            Art::also(Blocks::MOSS, &arr![s!("moss"), s!("mossy stone")]);
            Art::also(Blocks::PATH, &arr![s!("path"), s!("road"), s!("dirt path")]);
            Art::also(Blocks::TILTH, &arr![s!("farmland"), s!("tilled soil")]);
            Art::also(Blocks::COMB, &arr![s!("honeycomb"), s!("wax comb")]);
            Art::also(Blocks::HOARD, &arr![s!("coins"), s!("gold coins"), s!("treasure")]);
            Art::also(Blocks::COAL, &arr![s!("coal ore")]);
            Art::also(Blocks::COPPER, &arr![s!("copper ore")]);
            Art::also(Blocks::IRON, &arr![s!("iron ore")]);
            Art::also(Blocks::GOLD, &arr![s!("gold ore")]);
            Art::also(Blocks::RUBY, &arr![s!("ruby ore")]);
            Art::also(Blocks::SAPPHIRE, &arr![s!("sapphire ore")]);
            Art::also(Blocks::DIAMOND, &arr![s!("diamond ore")]);
            Art::also(Blocks::LUMINITE, &arr![s!("luminite ore")]);
            Art::also(Blocks::AMBER, &arr![s!("amber ore")]);
            Art::also(Blocks::NIGHTGLASS, &arr![s!("nightglass ore"), s!("nightglass")]);
            Art::also(Blocks::EMBERITE, &arr![s!("emberite ore")]);
            Art::also(Blocks::FROSTSTEEL, &arr![s!("froststeel ore")]);
            Art::also(Blocks::MOONSILVER, &arr![s!("moonsilver ore")]);
            Art::also(Blocks::SKYSILVER, &arr![s!("skysilver ore")]);
            Art::also(Blocks::STARMETAL, &arr![s!("starmetal ore")]);
            Art::also(Blocks::PESO_ORE, &arr![s!("peso gem ore"), s!("pesogems ore"), s!("pesogem ore")]);
            Art::also(Blocks::BEDROCK, &arr![s!("bedrock")]);
            Art::also(Blocks::SHELF, &arr![s!("book shelf")]);
            Art::also(Blocks::BENCH, &arr![s!("crafting table"), s!("work bench")]);
            Art::also(Art::CLAYBRICK(), &arr![s!("bricks"), s!("red bricks")]);
            Art::also(Blocks::COBBLE, &arr![s!("cobble stone")]);
            Art::also(Blocks::ROOF_RED, &arr![s!("red roof"), s!("roof")]);
            Art::also(Blocks::ROOF_BLUE, &arr![s!("blue roof")]);
            Art::also(Blocks::ROOF_TEAL, &arr![s!("teal roof"), s!("green roof")]);
            Art::also(Blocks::LAMP, &arr![s!("crystal lamp")]);
            Art::also(Blocks::WOOL, &arr![s!("white wool")]);
            Art::also(Blocks::WOOL_GOLD, &arr![s!("gold wool"), s!("yellow wool")]);
        }
        Fin::init(&st.CUT, arr![arr![Any::of(Blocks::X_LEAFB), Any::of(0), Any::of(s!("oak leaves")), Any::of(s!("leaves"))], arr![Any::of(Blocks::X_NEEDLEB),
            Any::of(0), Any::of(s!("pine leaves")), Any::of(s!("pine needles")), Any::of(s!("needles"))], arr![Any::of(Blocks::X_BLOSSOMB), Any::of(0),
            Any::of(s!("cherry leaves")), Any::of(s!("cherry blossom")), Any::of(s!("blossom")), Any::of(s!("blossoms"))], arr![Any::of(Blocks::X_GLASS),
            Any::of(0), Any::of(s!("glass"))], arr![Any::of(Blocks::X_LADDER), Any::of(0), Any::of(s!("ladder"))], arr![Any::of(Blocks::X_TALLGRASS),
            Any::of(1), Any::of(s!("tall grass")), Any::of(s!("grass blades"))], arr![Any::of(Blocks::X_FL_RED), Any::of(2), Any::of(s!("poppy")),
            Any::of(s!("red flower"))], arr![Any::of(Blocks::X_FL_YELLOW), Any::of(2), Any::of(s!("sunbloom")), Any::of(s!("yellow flower"))],
            arr![Any::of(Blocks::X_FL_BLUE), Any::of(2), Any::of(s!("skybell")), Any::of(s!("blue flower"))], arr![Any::of(Blocks::X_FL_WHITE), Any::of(2),
            Any::of(s!("daisy")), Any::of(s!("white flower"))], arr![Any::of(Blocks::X_REED), Any::of(1), Any::of(s!("reeds")), Any::of(s!("reed"))],
            arr![Any::of(Blocks::X_FERN), Any::of(1), Any::of(s!("fern"))], arr![Any::of(Blocks::X_DEADBUSH), Any::of(1), Any::of(s!("dead bush"))],
            arr![Any::of(Blocks::X_SAPLING), Any::of(1), Any::of(s!("sapling"))], arr![Any::of(Blocks::X_LILY), Any::of(0), Any::of(s!("lily pad"))],
            arr![Any::of(Blocks::X_MOONBLOOM), Any::of(2), Any::of(s!("moonbloom"))], arr![Any::of(Blocks::X_HEATHER), Any::of(1), Any::of(s!("heather"))]]);
        Fin::init(&st.GREY, Set::of([Blocks::X_LEAFB, Blocks::X_NEEDLEB, Blocks::X_BLOSSOMB, Blocks::X_TALLGRASS, Blocks::X_FERN]));
        Fin::init(&st.FACES, Set::of([Blocks::X_BENCH_TOP, Blocks::X_BENCH_SIDE, Blocks::X_FURN_FRONT, Blocks::X_CHEST_SIDE, Blocks::X_CHEST_TOP,
            Blocks::X_BED_TOP, Blocks::X_BED_SIDE, Blocks::X_LAMP, Blocks::X_SHELF, Blocks::X_LOGTOP, Blocks::X_TIMBER, Blocks::X_RUNE, Blocks::X_METAL]));
        Fin::init(&st.GUI, arr![arr![s!("window"), s!("panel"), s!("frame"), s!("menu"), s!("menu window"), s!("menu panel"), s!("window frame")],
            arr![s!("button"), s!("button normal")], arr![s!("button hover"), s!("button lit"), s!("button highlighted")], arr![s!("button off"),
            s!("button disabled")], arr![s!("button on"), s!("button selected"), s!("button pressed")], arr![s!("slot"), s!("item slot"),
            s!("inventory slot")], arr![s!("slot on"), s!("slot selected"), s!("item slot selected"), s!("selected slot")], arr![s!("tab")], arr![s!("tab on"),
            s!("tab selected")], arr![s!("tooltip"), s!("tool tip")], arr![s!("heart"), s!("heart full"), s!("full heart"), s!("health heart")],
            arr![s!("heart empty"), s!("empty heart")], arr![s!("heart metal"), s!("heart silver"), s!("metal heart"), s!("silver heart")],
            arr![s!("heart gold"), s!("gold heart"), s!("golden heart")], arr![s!("bar"), s!("bar frame"), s!("bar empty"), s!("empty bar")],
            arr![s!("stamina bar"), s!("stamina"), s!("stamina fill")], arr![s!("mana bar"), s!("mana"), s!("mana fill")], arr![s!("logo"), s!("title"),
            s!("title logo"), s!("game logo"), s!("hollowpeak")], arr![s!("title background"), s!("main menu background"), s!("background")]]);
    }
    pub fn also(id: i32, n: &Arr<Str>) { Art::st().ALSO.put_quiet(id, n.clone()); }
    pub fn CLAYBRICK() -> i32 {
        for i in 1..256 {
            if !Items::st().DEF[i].is_null() && s!("Clay Bricks").equals(&items::Stack::new_2(i, 1).name()) { return i; }
        }
        0
    }
    /// Finds the pictures and gives blocks their new layers. Call before the textures are built. means: the mean colour of every layer as the game paints it.
    pub fn load(means: &Arr<Arr<i32>>) {
        let all: Map<Str, Path> = Pictures::list(&arr![s!("blocks"), s!("ground")]);
        Art::st().items.set(Pictures::list(&arr![s!("items")]));
        Art::st().charms.set(Pictures::list(&arr![s!("enchantments")]));
        if all.is_empty() { return; }
        let left: Set<Str> = Set::copy(&all.keys());
        let todo: List<Ref<Task>> = List::new();
        let given: Map<Str, i32> = Map::new();
        let k: Arr<i32> = Textures::set_looks(false);
        let owner: Arr<i32> = Arr::<i32>::new(128);
        // Freestanding light sources already have 3D geometry. Use the transparent
        // artwork for their item view and keep the existing emissive geometry.
        let icons: Map<Str, Path> = Art::st().items.get().copy();
        for id in arr![Blocks::TORCH, Blocks::LANTERN, Blocks::GLOWCAP, Blocks::GLOWFRUIT].iter() {
            if Items::st().DEF[id].is_null() { continue; }
            let key: Str = Pictures::key(&items::Stack::new_2(id, 1).name());
            if all.contains_key(&key) {
                icons.put_if_absent(key.clone(), all.get(&key));
                left.remove(&key);
            }
        }
        Art::st().items.set(icons.clone());
        for id in 1..128 {
            if !Blocks::st().FACE[id].is_null() && Art::names(id).len() > 0 {
                for f in 0..3 {
                    if owner[Blocks::st().FACE[id][f]] == 0 { owner.set(Blocks::st().FACE[id][f], id); }
                }
            }
        }
        for id in 1..256 {
            let F: Arr<i32> = Blocks::st().FACE[id].clone();
            if F.is_null() { continue; }
            let was: Arr<i32> = F.copy();
            let p: Arr<Path> = Arr::<Path>::new(4);
            let part: Arr<Str> = arr![s!("top"), s!("side"), s!("bottom"), s!("")];
            for n in Art::names(id).iter() {
                for f in 0..4 {
                    let q: Str = Pictures::key(&cat!(n, part[f].clone()));
                    if p[f].is_null() && all.contains_key(&q) {
                        p.set(f, all.get(&q));
                        left.remove(&q);
                    }
                }
            }
            let g: i32 = if id == Blocks::BEDROCK { -1 } else { (k[was[0]] as u32 >> 24) as i32 - 1 };
            if g >= 0 {
                let q: Path = if !p[0].is_null() { p[0].clone() } else { p[3].clone() };
                if !q.is_null() { todo.add(Task::new(-1, g, &q, 0)); }
                if !p[1].is_null() {
                    Log::info(&cat!("picture not needed, the game lets the top hang over the side: ", p[1].get_file_name()));
                }
                continue;
            }
            for f in 0..3 {
                let q: Path = if !p[f].is_null() { p[f].clone() } else if was[f] == was[1] { p[3].clone() } else { Path::NULL };
                if q.is_null() { continue; }
                let src: i32 = was[f];
                let own: bool = was[3] == 0xffffff && owner[src] == id && src != Blocks::X_ORE && src != Blocks::X_LOGTOP;
                let mut l: Option<i32> = given.get(&cat!(q, "/", src));
                if l.is_none() {
                    l = Some(if own { src } else if Art::st().layers.get() < 128 { Art::st().layers.inc() } else { -1 });
                    if l.unwrap_or_else(|| rt::shared::null()) < 0 {
                        Log::info(&cat!("no room left for picture ", q.get_file_name()));
                        continue;
                    }
                    Art::st().from.set(l.unwrap_or_else(|| rt::shared::null()), src);
                    Mesher::st().TURNS.set(l.unwrap_or_else(|| rt::shared::null()), Mesher::st().TURNS[src]);
                    given.put_quiet(cat!(q, "/", src), l.unwrap_or_else(|| rt::shared::null()));
                    todo.add(Task::new(l.unwrap_or_else(|| rt::shared::null()), -1, &q, 0));
                }
                F.set(f, l.unwrap_or_else(|| rt::shared::null()));
            }
            if F[0] != was[0] && F[1] != was[1] || Art::st().from[was[1]] == was[1] && F[1] == was[1] && was[1] != 0 { F.set(3, if was[3] == 0xffffff
                || F[1] != was[1] { 0xffffff } else { was[3] }); }
        }
        for c in Art::st().CUT.slice() {
            for i in 2..c.len() {
                let q: Str = Pictures::key(&c[i].clone().take::<Str>());
                if all.contains_key(&q) {
                    left.remove(&q);
                    Art::st().from.set(c[0].clone().take::<i32>(), c[0].clone().take::<i32>());
                    todo.add(Task::new(c[0].clone().take::<i32>(), -1, &all.get(&q), 1 + min(1, c[1].clone().take::<i32>())));
                    break;
                }
            }
        }
        if all.contains_key(&s!("door")) {
            left.remove(&s!("door"));
            Art::st().from.set(Blocks::X_DOOR_HI, Blocks::X_DOOR_HI);
            Art::st().from.set(Blocks::X_DOOR_LO, Blocks::X_DOOR_LO);
            todo.add(Task::new(Blocks::X_DOOR_HI, -1, &all.get(&s!("door")), 4));
            todo.add(Task::new(Blocks::X_DOOR_LO, -1, &all.get(&s!("door")), 5));
        }
        todo.parallel().for_each(|t: &Ref<Task>| {
            let a: Ref<pictures::Img> = Pictures::load(&t.file);
            if a.is_null() { return; }
            if t.ground >= 0 { Art::ground(t.ground, &a); } else {
                Art::st().px.set(t.layer, if t.how == 0 {
                    Art::whole(&Pictures::square(&a), &means[Art::st().from[t.layer]], !Art::st().FACES.contains(&Art::st().from[t.layer]))
                } else if t.how > 3 { Art::half(&a, t.how == 5) } else {
                    Art::cut(&a, t.how - 1, &(if Art::st().GREY.contains(&t.layer) { means[t.layer].clone() } else { Arr::NULL }))
                });
            }
        });
        for id in 1..256 {
            if !Blocks::st().FACE[id].is_null() {
                let g: i32 = (k[Blocks::st().FACE[id][0]] as u32 >> 24) as i32 - 1;
                if g > 0 && !Art::st().land[g].is_null() && Blocks::st().FACE[id][0] != Blocks::X_BEDROCK {
                    Blocks::st().MAT.set(id, arr![Art::st().tone[g] >> 16 & 255, Art::st().tone[g] >> 8 & 255, Art::st().tone[g] & 255]);
                } else if Blocks::st().FACE[id][0] < 128 && !Art::st().px[Blocks::st().FACE[id][0]].is_null() && id < 128 {
                    let d: Arr<i8> = Art::st().px[Blocks::st().FACE[id][0]].clone();
                    let m: Arr<i64> = Arr::<i64>::new(3);
                    let mut n: i32 = 0;
                    {
                        let mut i: i32 = 0;
                        while i < d.len() {
                            n += 1;
                            for c in 0..3 { m.add(c, (d[i + c] as i32 & 255) as i64); }
                            i += 4 * 61;
                        }
                    }
                    if Blocks::st().FACE[id][3] == 0xffffff {
                        Blocks::st().MAT.set(id, arr![(m[0] / n as i64) as i32, (m[1] / n as i64) as i32, (m[2] / n as i64) as i32]);
                    }
                }
            }
        }
        Art::st().used.set(all.size() - left.size());
        Art::st().strange.add_all(&left.to_list());
        Log::info(&cat!(Art::st().used.get(), " pictures for blocks and ground in use"));
        for s in left.iter() { Log::info(&cat!("no block is called like this picture: ", all.get(&s).get_file_name())); }
    }
    pub fn names(id: i32) -> Arr<Str> {
        let l: List<Str> = List::new();
        if !Items::st().DEF[id].is_null() { l.add(items::Stack::new_2(id, 1).name()); }
        if Art::st().ALSO.contains_key(&id) { l.add_all(&List::of_arr(&Art::st().ALSO.get(&id))); }
        l.to_arr()
    }
    pub fn bytes(a: &Ref<pictures::Img>, h: &Arr<i8>) -> Arr<i8> {
        let d: Arr<i8> = Arr::<i8>::new(a.p.len() * 4);
        {
            let mut i: i32 = 0;
            while i < a.p.len() {
                let c: i32 = a.p[i];
                d.set(i * 4, (c >> 16) as i8);
                d.set(i * 4 + 1, (c >> 8) as i8);
                d.set(i * 4 + 2, c as i8);
                d.set(i * 4 + 3, if h.is_null() { (c as u32 >> 24) as i32 as i8 } else { h[i] });
                i += 1;
            }
        }
        d
    }
    pub fn whole(a: &Ref<pictures::Img>, mean: &Arr<i32>, runs: bool) -> Arr<i8> {
        let mut a = a.clone();
        if runs { a = Pictures::even(&Pictures::seamless(&a), 0.55); }
        a = Pictures::scale(&a, Art::N, Art::N);
        Art::bytes(&a, &Pictures::height(&a))
    }
    pub fn half(a: &Ref<pictures::Img>, low: bool) -> Arr<i8> {
        let mut a = a.clone();
        a = Pictures::scale(&Pictures::trim(&Pictures::clear(&a)), Art::N, Art::N * 2);
        a = Pictures::cut(&a, 0, if low { Art::N } else { 0 }, Art::N, Art::N);
        {
            let mut i: i32 = 0;
            while i < a.p.len() {
                a.p.or(i, 0xff000000_u32 as i32);
                i += 1;
            }
        }
        Art::bytes(&a, &Pictures::height(&a))
    }
    /// Factors around one half: the picture divided by its own mean colour, so that it keeps every change of colour within it.
    pub fn ground(g: i32, a: &Ref<pictures::Img>) {
        let mut a = a.clone();
        a = Pictures::scale(&Pictures::even(&Pictures::seamless(&Pictures::square(&a)), 0.85), Art::N, Art::N);
        let m: Arr<f64> = Pictures::mean(&a);
        let h: Arr<i8> = Pictures::height(&a);
        let d: Arr<i8> = Arr::<i8>::new(Art::N * Art::N * 4);
        for i in 0..Art::N * Art::N {
            for c in 0..3 {
                d.set(i * 4 + c, min(255., (a.p[i] >> 16 - c * 8 & 255) as f64 / max(8., m[c]) * 127.5) as i32 as i8);
            }
            d.set(i * 4 + 3, h[i]);
        }
        Art::st().tone.set(g, (m[0] as i32) << 16 | (m[1] as i32) << 8 | m[2] as i32);
        Art::st().land.set(g, d.clone());
    }
    /// how: 0 fills the block, 1 stands on the ground, 2 becomes a bunch of small ones, because one flower as large as a block looks wrong.
    pub fn cut(a: &Ref<pictures::Img>, how: i32, mean: &Arr<i32>) -> Arr<i8> {
        let mut a = a.clone();
        a = Pictures::clear(&a);
        if how == 0 { a = Pictures::scale(&Pictures::square(&a), Art::N, Art::N); } else {
            a = Pictures::trim(&a);
            let o: Ref<pictures::Img> = pictures::Img::new(Art::N, Art::N);
            let at: Arr<Arr<f64>> = if how == 1 { arr![arr![0.5, 0.98]] } else {
                arr![arr![0.30, 0.50], arr![0.70, 0.46], arr![0.48, 0.58], arr![0.20, 0.36], arr![0.80, 0.34], arr![0.52, 0.40]]
            };
            for q in at.slice() {
                let s: f64 = min(Art::N as f64 * q[1] / a.h.get() as f64, Art::N as f64 * (if how == 1 { 0.98 } else { 0.36 }) / a.w.get() as f64);
                let b: Ref<pictures::Img> = Pictures::scale(&a, max(1, (a.w.get() as f64 * s) as i32), max(1, (a.h.get() as f64 * s) as i32));
                Pictures::put(&o, &b, (Art::N as f64 * q[0]) as i32 - b.w.get() / 2, Art::N - b.h.get());
            }
            a = o.clone();
        }
        if !mean.is_null() {
            let m: Arr<f64> = Pictures::mean(&a);
            {
                let mut i: i32 = 0;
                while i < a.p.len() {
                    let c: i32 = a.p[i];
                    let mut r: i32 = c & 0xff000000_u32 as i32;
                    for j in 0..3 {
                        r |= (min(255., (c >> 16 - j * 8 & 255) as f64 / max(8., m[j]) * mean[j] as f64) as i32) << 16 - j * 8;
                    }
                    a.p.set(i, r);
                    i += 1;
                }
            }
        }
        Art::bytes(&a, &Arr::NULL)
    }
    /// How the new layers behave: like the ones they stand for, but nothing is painted over them.
    pub fn looks(k: &Arr<i32>) {
        for l in 0..128 {
            if !Art::st().px[l].is_null() { k.set(l, k[Art::st().from[l]] & 0xffff & !(Renderer::EDGE_TINT | Renderer::FULL_TINT)); }
        }
        for l in 0..128 {
            let g: i32 = (k[l] as u32 >> 24) as i32 - 1;
            if g > 0 && !Art::st().land[g].is_null() && l != Blocks::X_BEDROCK { k.set(256 + l, Art::st().tone[g]); }
        }
    }
    /// Whether a layer has holes.
    pub fn holes(l: i32) -> bool {
        let s: i32 = if l >= Blocks::LAYERS { Art::st().from[l] } else { l };
        s >= Blocks::X_GLASS && s != Blocks::X_DOOR_LO && s != Blocks::X_DOOR_HI && s < Blocks::X_PATH
    }
    /// The painted picture of an item, or null if there is none: its full name, then what it is made of and its kind.
    pub fn item(s: &Ref<items::Stack>) -> rt::names::Task<Arr<i8>> {
        if Art::st().items.peek().is_empty() { return rt::names::Task::NULL; }
        let n: Arr<Str> = if !s.tool.peek().is_null() {
            arr![s.tool.peek().name.get(), cat!(Items::st().HEADS[s.tool.peek().head.get()].clone().name, s.tool.peek().type_.get().label)]
        } else if !s.wear.peek().is_null() {
            arr![s.wear.peek().name.get(), Wear::new(s.wear.peek().slot.get(), s.wear.peek().made.get(), Rarity::COMMON, wear::Boon::NONE).name.get()]
        } else if s.id.get() < 256 && Art::st().ALSO.contains_key(&s.id.get()) { arr![s.name(),
            Art::st().ALSO.get(&s.id.get())[0].clone()] } else { arr![s.name()] };
        for q in n.slice() {
            let key: Str = Pictures::key(q);
            let p: Path = Art::st().items.peek().get(&key);
            if !p.is_null() {
                return Art::st().open.compute_if_absent(key.clone(), |z: &Str| rt::names::Task::start("pictures", {
                    let p = p.clone();
                    fun!(move || Art::icon(&p))
                }));
            }
        }
        rt::names::Task::NULL
    }
    /// The picture of an enchantment, or null while there is none.
    pub fn charm(c: Charm) -> rt::names::Task<Arr<i8>> {
        let key: Str = Pictures::key(&c.title);
        let p: Path = Art::st().charms.peek().get(&key);
        if p.is_null() { rt::names::Task::NULL } else {
            Art::st().open.compute_if_absent(cat!("charm ", key), |z: &Str| rt::names::Task::start("pictures", {
                let p = p.clone();
                fun!(move || Art::icon(&p))
            }))
        }
    }
    // Lift the midtones of low-key paintings once at icon import. Leave ink
    // black, highlights and the alpha silhouette intact on the dark slot.
    pub fn slot_contrast(a: &Ref<pictures::Img>) {
        let bins: Arr<i32> = Arr::<i32>::new(256);
        let mut count: i32 = 0;
        for v in a.p.iter() {
            if (v as u32 >> 24) as i32 >= 128 {
                bins.add((30 * (v >> 16 & 255) + 59 * (v >> 8 & 255) + 11 * (v & 255)) / 100, 1);
                count += 1;
            }
        }
        let mut mid: i32 = 0;
        let mut left: i32 = count * 2 / 5;
        while mid < 64 && ({ left -= bins[mid]; left }) > 0 { mid += 1; }
        if mid >= 64 || count == 0 { return; }
        let gamma: f64 = max(0.55, (64_f64 / 255.).ln() / (max(1, mid) as f64 / 255.).ln());
        let lift: Arr<i32> = Arr::<i32>::new(256);
        for i in 0..256 { lift.set(i, round(255. * (i as f64 / 255.).powf(gamma)) as i32); }
        {
            let mut i: i32 = 0;
            while i < a.p.len() {
                let v: i32 = a.p[i];
                a.p.set(i, v & 0xff000000_u32 as i32 | lift[v >> 16 & 255] << 16 | lift[v >> 8 & 255] << 8 | lift[v & 255]);
                i += 1;
            }
        }
    }
    pub fn icon(p: &Path) -> Arr<i8> {
        let mut a: Ref<pictures::Img> = Pictures::load(p);
        if a.is_null() { return Arr::<i8>::new(Art::ICON * Art::ICON * 4); }
        a = Pictures::trim(&Pictures::clear(&a));
        let s: f64 = Art::ICON as f64 * 0.92 / max(a.w.get(), a.h.get()) as f64;
        a = Pictures::scale(&a, max(1, (a.w.get() as f64 * s) as i32), max(1, (a.h.get() as f64 * s) as i32));
        Art::slot_contrast(&a);
        let o: Ref<pictures::Img> = pictures::Img::new(Art::ICON, Art::ICON);
        Pictures::put(&o, &a, (Art::ICON - a.w.get()) / 2, (Art::ICON - a.h.get()) / 2);
        // the sheet of icons has its first row at the bottom
        let f: Ref<pictures::Img> = pictures::Img::new(Art::ICON, Art::ICON);
        for y in 0..Art::ICON { o.p.copy_to(y * Art::ICON, &f.p, (Art::ICON - 1 - y) * Art::ICON, Art::ICON); }
        Art::bytes(&f, &Arr::NULL)
    }
    pub fn gui(u: &Ref<Ui>) {
        let m: Map<Str, Path> = Pictures::list(&arr![s!("gui")]);
        if m.is_empty() { return; }
        let n: List<Str> = List::new();
        let f: List<Path> = List::new();
        let left: Set<Str> = Set::copy(&m.keys());
        for g in Art::st().GUI.slice() {
            for a in g.slice() {
                if m.contains_key(&Pictures::key(a)) {
                    left.remove(&Pictures::key(a));
                    n.add(g[0].clone());
                    f.add(m.get(&Pictures::key(a)));
                    break;
                }
            }
        }
        let p: List<Ref<pictures::Img>> = f.parallel().map(|q: &Path| {
            let a: Ref<pictures::Img> = Pictures::load(q);
            return if a.is_null() { pictures::Img::new(1, 1) } else { Pictures::trim(&Pictures::clear(&a)) };
        });
        u.skin(&n, &p);
        Art::st().used.set(Art::st().used.get() + n.size());
        Art::st().strange.add_all(&left.to_list());
        Log::info(&cat!(n.size(), " pictures for the interface in use"));
        for s in left.iter() {
            Log::info(&cat!("nothing in the interface is called like this picture: ", m.get(&s).get_file_name()));
        }
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Task {
    pub layer: i32,
    pub ground: i32,
    pub file: Path,
    pub how: i32,
}
impl rt::Obj for Task {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 133, name: "hp.Art$Task", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.file, to); }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.layer, &o.layer) && rt::Key::same(&self.ground, &o.ground) && rt::Key::same(&self.file, &o.file) && rt::Key::same(&self.how,
            &o.how))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.layer)), rt::Key::hash(&self.ground)), rt::Key::hash(&self.file)),
            rt::Key::hash(&self.how)))
    }
}
#[allow(dead_code)]
impl Task {
    pub fn new(layer: i32, ground: i32, file: &Path, how: i32) -> Ref<Task> { Ref::new(Task { layer, ground, file: file.clone(), how }) }
}

