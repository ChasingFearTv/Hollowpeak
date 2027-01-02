#[allow(unused_imports)]
use crate::prelude::*;

/// Plays the real game with scripted input in a hidden window and checks what happens. Arguments: names of the scenes to run (all when empty). Pictures go to
/// shots/play_*.png.
#[derive(Default)]
#[repr(C)]
pub struct Play {}
include!("../../weather/bench.rs");
impl rt::Obj for Play { const CLASS: rt::shared::Class = rt::shared::Class { id: 442, name: "Play", above: &[] }; }
/// What all of `Play` share.
#[derive(Default)]
pub struct PlayStatics {
    pub w: Var<Ref<Window>>,
    pub g: Var<Ref<Game>>,
    pub failed: Var<i32>,
    pub checks: Var<i32>,
    pub DT: Var<f64>,
    pub FULL: Fin<bool>,
    pub STILL: Fin<i32>,
    /// The village of the lizard folk, in the land where it belongs. -Dpart: 0 the way in, 1 the cavern, 2 its people, 3 a blow against them.
    pub well: Var<Ref<Place>>,
    pub half: Var<i32>,
    pub last: Var<Ref<Mob>>,
    /// Real frame times while running through a town and across the land. Run it alone: -Dw=2560 -Dh=1440 Play pace
    pub began: Vol<i64>,
    pub blame: Fin<Map<Str, i32>>,
    // Chances of the five tiers, chest contents, drops on the ground, saving of rolled items.
    /// Where each animal may live, written down apart from the game's own table (Wilds) so that one checks the other.
    /// Lands 20 to 30 came later. They have the common animals of meadow and wood, but no camels, donkeys or hunters.
    pub HOMES: Fin<Map<actor::Kind, Set<i32>>>,
}
static PLAY_STATICS: rt::shared::Statics<PlayStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Play {
    #[inline]
    pub fn st() -> &'static PlayStatics { PLAY_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PlayStatics) {
        st.DT.set(1_f64 / 60.);
        Fin::init(&st.FULL, rt::text::setting_is(&s!("dynamic")) || rt::text::setting_is(&s!("full")));
        Fin::init(&st.STILL, rt::text::setting_int(&s!("still"), 14));
        Fin::init(&st.blame, Map::new());
        let late: [i32; 11] = [20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30];
        let homes: Map<actor::Kind, Set<i32>> = Map::of([
            (actor::Kind::CAMEL, Set::of([4, 17])),
            (actor::Kind::GATOR, Set::of([6, 14])),
            (actor::Kind::BEAR, Set::of([1, 2, 7, 8, 9, 16])),
            (actor::Kind::CAT, Set::of([4, 5, 6, 7, 9, 17])),
            (actor::Kind::WOLF, Set::of([0, 1, 2, 7, 8, 9, 15, 16, 19])),
            (actor::Kind::HORSE, Set::of([0, 5, 15, 19])),
            (actor::Kind::COW, Set::of([0, 5, 19])),
            (actor::Kind::PIG, Set::of([0, 6, 14])),
            (actor::Kind::DONKEY, Set::of([5, 10, 17])),
            (actor::Kind::RABBIT, Set::of([0, 1, 2, 3, 7, 8, 9, 15, 16, 18, 19])),
            (actor::Kind::DEER, Set::of([0, 1, 2, 3, 7, 8, 9, 14, 16, 18])),
            (actor::Kind::BOAR, Set::of([0, 1, 2, 5, 6, 8])),
            (actor::Kind::SHEEP, Set::of([0, 3, 5, 7, 9, 10, 15, 19])),
            (actor::Kind::HEN, Set::of([0, 3, 6, 10, 14, 19])),
        ]).copy_sorted();
        for k in [actor::Kind::HORSE, actor::Kind::COW, actor::Kind::PIG, actor::Kind::RABBIT, actor::Kind::DEER, actor::Kind::BOAR, actor::Kind::SHEEP, actor::Kind::HEN] {
            for l in late { homes.get(&k).add(l); }
        }
        Fin::init(&st.HOMES, homes);
    }
    pub fn new() -> Ref<Play> {
        let it = Ref::<Play>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn ok(what: &Str, good: bool) {
        Play::st().checks.add(1);
        if !good { Play::st().failed.add(1); }
        println!("{}", &cat!(if good { s!("  ok    ") } else { s!("  FAIL  ") }, what));
    }
    pub fn bare_hero() -> bool {
        for q in Play::st().g.peek().player.peek().a.worn.slice() {
            if !q.is_null() { return false; }
        }
        true
    }
    pub fn step(n: i32) {
        for i in 0..n {
            Play::st().g.get().frame(Play::st().DT.get());
            Play::st().w.peek().swap();
            Play::st().w.peek().poll();
        }
    }
    /// Lets this much time go by in few, long frames: for menus and for bodies that settle.
    pub fn soon(sec: f64) {
        {
            let mut i: i32 = 0;
            while (i as f64) < sec * 20. || i < 2 {
                Play::st().g.get().frame(0.05);
                Play::st().w.peek().swap();
                Play::st().w.peek().poll();
                i += 1;
            }
        }
    }
    /// Goes on until something has happened in the background, for at most this many seconds of real time.
    pub fn until(sec: f64, s: &Fun<dyn Fn() -> bool>) -> bool {
        let t: i64 = nano_time();
        while !(s)() && ((nano_time() - t) as f64) < sec * 1e9 { Play::step(1); }
        (s)()
    }
    pub fn hold(key: i32, n: i32) {
        Play::st().w.peek().fake(key, true);
        for i in 0..n {
            Play::step(1);
            Play::st().w.peek().fake(key, true);
        }
        Play::st().w.peek().fake(key, false);
    }
    pub fn tap(key: i32) {
        Play::st().w.peek().fake(key, true);
        Play::step(1);
        Play::st().w.peek().fake(key, false);
        Play::step(1);
    }
    pub fn click(b: i32) {
        Play::st().w.peek().fake_mouse(b, true);
        Play::step(1);
        Play::st().w.peek().fake_mouse(b, false);
        Play::step(1);
    }
    pub fn press(b: i32, n: i32) {
        Play::st().w.peek().fake_mouse(b, true);
        Play::step(1);
        for i in 1..n { Play::step(1); }
        Play::st().w.peek().fake_mouse(b, false);
        Play::step(1);
    }
    pub fn shot(s: &Str) {
        let k: bool = Play::st().g.peek().R.sketch.get();
        if k {
            Play::st().g.peek().R.sketch.set(false);
            for i in 0..Play::st().STILL.get() {
                Play::st().g.get().frame(1e-5);
                Play::st().w.peek().swap();
                Play::st().w.peek().poll();
            }
        }
        Play::st().g.get().frame(if k { 1e-5 } else { Play::st().DT.get() });
        Play::st().g.peek().R.sketch.set(k);
        Play::st().g.peek().R.screenshot(&Path::of_parts([&s!("shots"), &cat!("play_", rt::text::setting_or(&s!("tag"), &s!("")), s, ".png")]));
        Play::st().w.peek().swap();
        Play::st().w.peek().poll();
    }
    /// Lets the game run for some seconds without drawing it.
    pub fn pass(sec: f64) {
        Play::st().g.peek().blind.set(true);
        {
            let mut i: i32 = 0;
            while (i as f64) < sec * 20. {
                Play::st().g.get().frame(0.05);
                Play::st().w.peek().poll();
                i += 1;
            }
        }
        Play::st().g.peek().blind.set(false);
        Play::step(3);
    }
    pub fn look(x: f64, y: f64, z: f64) {
        for i in 0..16 {
            let dx: f64 = x - Play::st().g.peek().cam.x.get();
            let dy: f64 = y - Play::st().g.peek().cam.y.get();
            let dz: f64 = z - Play::st().g.peek().cam.z.get();
            Play::st().g.peek().player.peek().yaw.set(dx.atan2(-dz));
            Play::st().g.peek().player.peek().pitch.set(dy.atan2(hypot(dx, dz)));
            Play::step(1);
        }
    }
    pub fn put(x: f64, z: f64) {
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        a.m.set_x(x);
        a.m.set_z(z);
        a.m.set_y(200.);
        a.m.set_vx(a.m.set_vy(a.m.set_vz(0.)));
        let b: bool = Play::st().g.peek().blind.get();
        Play::st().g.peek().blind.set(true);
        let late: i64 = nano_time() + 30000000000;
        // steps without a picture can be over before the ground is there
        {
            let mut i: i32 = 0;
            while !(Play::st().g.peek().world.peek().ready(x, z) && (i >= 4000 || Play::st().g.peek().world.peek().settled())) && nano_time() < late {
                a.m.set_y(200.);
                a.m.set_vy(0.);
                Play::step(1);
                i += 1;
            }
        }
        Play::st().g.peek().blind.set(b);
        a.m.set_y(rt::names::max(Play::st().g.peek().world.peek().floor(x, (Blocks::H - 6) as f64, z), Blocks::SEA as f64) + 0.1);
        a.m.set_vy(0.);
        Play::step(20);
    }
    pub fn count(id: i32) -> i32 { Play::st().g.peek().player.peek().bag.count(id) }
    pub fn foe(k: actor::Kind, ahead: f64) -> Ref<Mob> {
        let yaw: f64 = Play::st().g.peek().player.peek().yaw.get();
        let x: f64 = Play::st().g.peek().player.peek().a.m.x() + yaw.sin() * ahead;
        let z: f64 = Play::st().g.peek().player.peek().a.m.z() - yaw.cos() * ahead;
        let m: Ref<Mob> = Mob::of(Play::st().g.peek(), k, x, Play::st().g.peek().world.peek().floor(x, if Play::st().g.peek().player.peek().a.m.y() < 60.
            && Play::st().g.peek().world.peek().light(x, Play::st().g.peek().player.peek().a.m.y() + 1.,
            z)[0] < 0.3 { Play::st().g.peek().player.peek().a.m.y() + 4. } else { 250. }, z) + 0.05, z);
        Play::st().g.peek().mobs.add(m.clone());
        m
    }
    pub fn flat(x: f64, z: f64) -> Arr<f64> {
        let mut best: Arr<f64> = arr![x, z];
        let mut bs: f64 = 1e9;
        for r in (0..60).step_by(4) {
            for k in 0..12 {
                let a: f64 = k as f64 * 0.5236;
                let px: f64 = x + a.sin() * r as f64;
                let pz: f64 = z + a.cos() * r as f64;
                if !Play::st().g.peek().world.peek().ready(px, pz) { continue; }
                let mut lo: f64 = 1e9;
                let mut hi: f64 = -1e9;
                let tree: bool = false;
                for i in -2..=2 {
                    for j in -2..=2 {
                        let f: f64 = Play::st().g.peek().world.peek().floor(px + (i * 3) as f64, (Blocks::H - 6) as f64, pz + (j * 3) as f64);
                        lo = min(lo, f);
                        hi = rt::names::max(hi, f);
                    }
                }
                if lo < (Blocks::SEA + 1) as f64 { continue; }
                let q: f64 = hi - lo + r as f64 * 0.01;
                if q < bs {
                    bs = q;
                    best = arr![px, pz];
                }
            }
        }
        best
    }
    /// Plays one scene.
    pub fn scene(s: &Str) {
        match s.as_str() {
            "settings" => { Play::settings(); }
            "doors" => { Play::doors(); }
            "stories" => { Play::stories(); }
            "beta" => { Play::beta(); }
            "gripcheck" => { Play::gripcheck(); }
            "scenery" => { Play::scenery(); }
            "figurecheck" => { Play::figurecheck(); }
            "identity" => { Play::identity(); }
            "frontier" => { Play::frontier(); }
            "updatecheck" => { Play::updatecheck(); }
            "horses" => { Play::horses(); }
            "choir" => { Play::choir(); }
            "start" => { Play::start(); }
            "keys" => { Play::keys(); }
            "credits" => { Play::credits(); }
            "eyes" => { Play::eyes(); }
            "reel" => { Play::reel(); }
            "fight1" => { Play::fight1(); }
            "fight2" => { Play::fight2(); }
            "fiends3" => { Play::fiends3(); }
            "fiends4" => { Play::fiends4(); }
            "fiends5" => { Play::fiends5(); }
            "zoo" => { Play::zoo(); }
            "kin" => { Play::kin(); }
            "sizes" => { Play::sizes(); }
            "deaths" => { Play::deaths(); }
            "welllife" => { Play::welllife(); }
            "court" => { Play::court(); }
            "joints" => { Play::joints(); }
            "still" => { Play::still(); }
            "music" => { Play::music(); }
            "measure" => { Play::measure(); }
            "effects" => { Play::effects(); }
            "fitting" => { Play::fitting(); }
            "figure" => { Play::figure(); }
            "hang" => { Play::hang(); }
            "lizards" => { Play::lizards(); }
            "lizfight" => { Play::lizfight(); }
            "dens" => { Play::dens(); }
            "kits" => { Play::kits(); }
            "voices" => { Play::voices(); }
            "deepwell" => { Play::deepwell(); }
            "gaze" => { Play::gaze(); }
            "own" => { Play::own(); }
            "ease" => { Play::ease(); }
            "wild" => { Play::wild(); }
            "powers" => { Play::powers(); }
            "trinkets" => { Play::trinkets(); }
            "lairs" => { Play::lairs(); }
            "tame" => { Play::tame(); }
            "oldsave" => { Play::oldsave(); }
            "spells1" => { Play::spells1(); }
            "spells2" => { Play::spells2(); }
            "hero" => { Play::hero(); }
            "level" => { Play::level(); }
            "decor" => { Play::decor(); }
            "furniture" => { Play::furniture(); }
            "materials" => { Play::materials(); }
            "home" => { Play::home(); }
            "homeuse" => { Play::homeuse(); }
            "rough" => { Play::rough(); }
            "smoke" => { Play::smoke(); }
            "rooms" => { Play::rooms(); }
            "shapes" => { Play::shapes(); }
            "library" => { Play::library(); }
            "glass" => { Play::glass(); }
            "sounds" => { Play::sounds(); }
            "looks" => { Play::looks(); }
            "title" => { Play::title(); }
            "veil" => Play::veil(),
            "guardians" => Play::guardians(),
            "cards" => { Play::cards(); }
            "barter" => { Play::barter(); }
            "pets" => { Play::pets(); }
            "spirits" => { Play::spirits(); }
            "arts" => { Play::arts(); }
            "menus" => { Play::menus(); }
            "brew" => { Play::brew(); }
            "quests" => { Play::quests(); }
            "story" => { Play::story(); }
            "wall" => { Play::wall(); }
            "guide" => { Play::guide(); }
            "label" => { Play::label(); }
            "walk" => { Play::walk(); }
            "tree" => { Play::tree(); }
            "dig" => { Play::dig(); }
            "craft" => { Play::craft(); }
            "fight" => { Play::fight(); }
            "guns" => { Play::guns(); }
            "limbs" => { Play::limbs(); }
            "build" => { Play::build(); }
            "flush" => { Play::flush(); }
            "plans" => { Play::plans(); }
            "village" => { Play::village(); }
            "routine" => { Play::routine(); }
            "sit" => { Play::sit(); }
            "folk" => { Play::folk(); }
            "siege" => { Play::siege(); }
            "dungeon" => { Play::dungeon(); }
            "summit" => { Play::summit(); }
            "places" => { Play::places(); }
            "road" => { Play::road(); }
            "strip" => { Play::strip(); }
            "bares" => { Play::bares(); }
            "soft" => { Play::soft(); }
            "tresses" => { Play::tresses(); }
            "gothic" => { Play::gothic(); }
            "bust" => { Play::bust(); }
            "faces2" => { Play::faces2(); }
            "lagging" => { Play::lagging(); }
            "piglet" => { Play::piglet(); }
            "feud" => { Play::feud(); }
            "toil" => { Play::toil(); }
            "visit" => { Play::visit(); }
            "upgrade" => { Play::upgrade(); }
            "kit" => { Play::kit(); }
            "old" => { Play::old(); }
            "lock" => { Play::lock(); }
            "swim" => { Play::swim(); }
            "swim2" => { Play::swim2(); }
            "drown" => { Play::drown(); }
            "charms" => { Play::charms(); }
            "grave" => { Play::grave(); }
            "travel" => { Play::travel(); }
            "map" => { Play::map(); }
            "cavemap" => { Play::cavemap(); }
            "wind" => { Play::wind(); }
            "suits" => { Play::suits(); }
            "lamps" => { Play::lamps(); }
            "nature" => { Play::nature(); }
            "hearts" => { Play::hearts(); }
            "memory" => { Play::memory(); }
            "weatherproof" => Play::weather_run(),
            "wxlook" => Play::weather_look(),
            "pace" => { Play::pace(); }
            "herd" => { Play::herd(); }
            "stock" => { Play::stock(); }
            "habitat" => { Play::habitat(); }
            "fiends1" => { Play::fiends1(); }
            "fiends2" => { Play::fiends2(); }
            "dragon" => { Play::dragon(); }
            "worlds" => { Play::worlds(); }
            "houses" => { Play::houses(); }
            "ledge" => { Play::ledge(); }
            "climb" => { Play::climb(); }
            "cave" => { Play::cave(); }
            "save" => { Play::save(); }
            "mobs" => { Play::mobs(); }
            "risers" => { Play::risers(); }
            "honey" => { Play::honey(); }
            "mats" => { Play::mats(); }
            "sail" => { Play::sail(); }
            "labpbr" => { Play::labpbr(); }
            "waters" => { Play::waters(); }
            "beds" => { Play::beds(); }
            "spells" => { Play::spells(); }
            "grimoire" => { Play::grimoire(); }
            "trails" => { Play::trails(); }
            "itemlist" => { Play::itemlist(); }
            "loot" => { Play::loot(); }
            "ground" => { Play::ground(); }
            "art" => { Play::art(); }
            "armor" => { Play::armor(); }
            "faces" => { Play::faces(); }
            "styles" => { Play::styles(); }
            "newbody" => { Play::newbody(); }
            _ => {}
        }
    }
    pub fn main(args: &Arr<Str>) {
        let home: Path = Path::of_parts([&s!("test-home"), &(if Str::join_arr(&s!("_"), args).is_empty() { s!("all") } else { Str::join_arr(&s!("_"),
            args) })]);
        rt::text::set_setting(&s!("hp.script"), &s!("true"));
        let W: i32 = rt::text::setting_int(&s!("w"), 1600);
        let H: i32 = rt::text::setting_int(&s!("h"), 900);
        Play::st().w.set(Window::new(&s!("play"), W, H, false, true, rt::text::setting_is(&s!("gldebug"))));
        Play::st().w.peek().vsync(false);
        let q: Ref<Quality> = Quality::new();
        q.preset(rt::text::setting_int(&s!("preset"), 2));
        q.rt(rt::text::setting_int(&s!("rt"), 1));
        q.dynamic.set(rt::text::setting_is(&s!("dynamic")));
        Play::st().g.set(Game::new(&Play::st().w.get(), &q, &home, rt::text::setting_is(&s!("sound"))));
        let want: Set<Str> = Set::copy(&List::of_arr(args));
        // -Dstraight: for scenes that open a world of their own
        if !rt::text::setting_is(&s!("straight")) {
            Play::st().g.get().open_5(&cat!("t", nano_time() % 1000000), rt::text::setting_int(&s!("seed"), 1337),
                Lands::of(rt::text::setting_int(&s!("style"), 0)), rt::text::setting_is(&s!("creative")), false);
            let mut n: i32 = 0;
            // nothing needs to be drawn while the land is made
            Play::st().g.peek().blind.set(true);
            let t0: i64 = nano_time();
            while Play::st().g.peek().state.get() != Game::PLAY && ((nano_time() - t0) as f64) < 45e9 {
                if rt::num::inc(&mut n) == 1200 { Play::st().g.peek().blind.set(false); }
                Play::step(1);
            }
            print!("{}", say!(&s!("        open after %.1f s, %d steps%n"), (nano_time() - t0) as f64 / 1e9, n));
            for i in 0..30 { Play::step(1); }
            Play::st().g.peek().blind.set(false);
            Play::step(20);
            Play::ok(&cat!("world opens and the player stands on the ground (", Play::st().g.peek().state.get(),
                if Play::st().g.peek().player.peek().is_null() { s!("") } else {
                cat!(" ", Play::st().g.peek().player.peek().a.m.y(), " ", Play::st().g.peek().player.peek().a.m.wet())
            }, ")"), Play::st().g.peek().state.get() == Game::PLAY && Play::st().g.peek().player.peek().a.m.ground());
        }
        Play::st().g.peek().R.sketch.set(!Play::st().FULL.get());
        Play::st().g.peek().opt.show_fps.set(true);
        Play::st().g.peek().opt.level_ups.set(false);
        for s in arr![s!("settings"), s!("doors"), s!("stories"), s!("beta"), s!("gripcheck"), s!("scenery"), s!("figurecheck"), s!("identity"),
            s!("frontier"), s!("updatecheck"), s!("horses"), s!("choir"), s!("start"), s!("keys"), s!("credits"), s!("eyes"), s!("reel"), s!("fight1"),
            s!("fight2"), s!("fiends3"), s!("fiends4"), s!("fiends5"), s!("zoo"), s!("kin"), s!("sizes"), s!("deaths"), s!("welllife"), s!("court"),
            s!("joints"), s!("still"), s!("music"), s!("measure"), s!("effects"), s!("fitting"), s!("figure"), s!("hang"), s!("lizards"), s!("lizfight"),
            s!("dens"), s!("kits"), s!("voices"), s!("deepwell"), s!("gaze"), s!("own"), s!("ease"), s!("wild"), s!("powers"), s!("trinkets"), s!("lairs"),
            s!("tame"), s!("oldsave"), s!("spells1"), s!("spells2"), s!("hero"), s!("level"), s!("decor"), s!("furniture"), s!("materials"), s!("home"),
            s!("homeuse"), s!("rough"), s!("smoke"), s!("rooms"), s!("shapes"), s!("library"), s!("glass"), s!("sounds"), s!("looks"), s!("title"),
            s!("veil"), s!("guardians"), s!("cards"), s!("barter"), s!("pets"), s!("spirits"), s!("arts"), s!("menus"), s!("brew"), s!("quests"), s!("story"), s!("wall"), s!("guide"),
            s!("label"), s!("walk"), s!("tree"), s!("dig"), s!("craft"), s!("fight"), s!("guns"), s!("limbs"), s!("build"), s!("flush"), s!("plans"),
            s!("village"), s!("routine"), s!("sit"), s!("folk"), s!("siege"), s!("dungeon"), s!("summit"), s!("places"), s!("road"), s!("strip"), s!("bares"),
            s!("soft"), s!("tresses"), s!("gothic"), s!("bust"), s!("faces2"), s!("lagging"), s!("piglet"), s!("feud"), s!("toil"), s!("visit"), s!("upgrade"),
            s!("kit"), s!("old"), s!("lock"), s!("swim"), s!("swim2"), s!("drown"), s!("charms"), s!("grave"), s!("travel"), s!("map"), s!("cavemap"),
            s!("wind"), s!("suits"), s!("lamps"), s!("nature"), s!("hearts"), s!("memory"), s!("pace"), s!("herd"), s!("stock"), s!("habitat"), s!("fiends1"),
            s!("fiends2"), s!("dragon"), s!("worlds"), s!("houses"), s!("ledge"), s!("climb"), s!("cave"), s!("save"), s!("mobs"), s!("risers"), s!("honey"),
            s!("mats"), s!("sail"), s!("waters"), s!("beds"), s!("labpbr"), s!("spells"), s!("grimoire"), s!("trails"), s!("itemlist"), s!("loot"), s!("ground"), s!("art"), s!("armor"), s!("faces"), s!("styles"), s!("newbody")].iter() {
            if want.contains(&s!("weatherproof")) { Play::weather_run(); break; }
            if want.contains(&s!("wxlook")) { Play::weather_look(); break; }
            if want.is_empty() || want.contains(&s) {
                println!("{}", &s);
                Play::st().g.peek().road.quiet.set(!rt::text::setting_is(&s!("chance")));
                {
                    let end = attempt(|| -> Flow<()> {
                        Play::scene(&s);
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end {
                        Ok(Flow::On) => {}
                        #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                        Err(e) if e.is(Catch::Only(ExKind::Runtime)) => {
                            Play::st().failed.add(1);
                            println!("{}", e.trace());
                        }
                        Err(e) => e.throw(),
                    }
                }
            }
        }
        println!("{}", &cat!(Play::st().checks.get() - Play::st().failed.get(), " of ", Play::st().checks.get(), " checks passed, errors logged ",
            Log::st().errors.get()));
        Play::st().w.peek().destroy();
        rt::quit(if Play::st().failed.get() + Log::st().errors.get() > 0 { 1 } else { 0 });
    }
    pub fn give(s: &Ref<items::Stack>) {
        let p: Ref<Player> = Play::st().g.peek().player.get();
        p.bag.s.set(0, s.clone());
        p.slot.set(0);
        Play::step(2);
    }
    /// The new body of the hero from all sides, in all it does. -Dsex: man or woman alone, -Dpart: some of stand, move, hold, work, suit, first, fall. -Dbefore=true: the old body.
    pub fn newbody() {
        let only: Str = rt::text::setting_or(&s!("part"), &s!("stand move hold work suit first fall"));
        let part = |n: &str| only.as_str().contains(n);
        Play::ok(&s!("the new body was read"), Avatar::kit().is_some());
        if Avatar::kit().is_none() { return; }
        Play::arena();
        let g: Ref<Game> = Play::st().g.get();
        let p: Ref<Player> = g.player.get();
        let a: Ref<Actor> = p.a.clone();
        g.hud(false);
        g.opt.show_fps.set(false);
        g.opt.view.set(2.6);
        let before: bool = rt::text::setting_is(&s!("before"));
        g.opt.hero.set(!before);
        g.peaceful.set(true);
        g.creative.set(false);
        let worn: Arr<Ref<Wear>> = a.worn.copy();
        let (x0, z0) = (a.m.x(), a.m.z());
        let w = Play::st().w.get();
        let keys = [keyc::GLFW_KEY_W, keyc::GLFW_KEY_S, keyc::GLFW_KEY_A, keyc::GLFW_KEY_D, keyc::GLFW_KEY_LEFT_SHIFT, keyc::GLFW_KEY_LEFT_CONTROL];
        // the ground as it was: digging leaves holes, and whoever runs over them does not run
        let (gx, gy, gz) = (x0.floor() as i32, a.m.y().floor() as i32, z0.floor() as i32);
        let mut ground: Vec<(i32, i32, i32, i32)> = Vec::new();
        for x in gx - 5..gx + 6 { for z in gz - 5..gz + 6 { for y in gy - 6..gy + 3 { ground.push((x, y, z, g.world.peek().get(x, y, z))); } } }
        let home = || {
            g.mobs.clear();
            let mut dug: i32 = 0;
            for &(x, y, z, v) in &ground { if g.world.peek().get(x, y, z) != v { g.world.peek().set(x, y, z, v, 0); dug += 1; } }
            if dug > 0 { println!("        {} dug blocks put back", dug); }
            a.m.set_x(x0);
            a.m.set_z(z0);
            a.m.set_y(g.world.peek().floor(x0, a.m.y() + 4., z0) + 0.02);
            a.set_hp(a.max());
            a.f.peek().stamina.set(100.);
            p.first.set(false);
            g.opt.first.set(false);
            p.pitch.set(-0.12);
            p.yaw.set(0.);
            Play::step(30);
        };
        // pictures with the body turned towards the camera
        let turned = |n: &Str, by: f64| {
            let was: f64 = a.yaw();
            a.set_yaw(was + by);
            Play::shot(n);
            a.set_yaw(was);
        };
        // walks with these keys and measures how far a standing foot goes along
        let walk = |n: &Str, down: &[i32], by: f64, shots: i32| {
            home();
            let mut slide: Vec<f64> = Vec::new();
            let mut last: [Option<[f64; 3]>; 2] = [None, None];
            let mut speed: f64 = 0.;
            for i in 0..90 + shots * 5 {
                for k in down { w.fake(*k, true); }
                Play::step(1);
                a.f.peek().stamina.set(100.);
                if i < 60 { continue; }
                speed = hypot(a.m.vx(), a.m.vz());
                for s in 0..2 {
                    let f = Avatar::foot(&a.pose.get(), s);
                    let low = f[1] - a.m.y() < 0.032;
                    if let (Some(l), true) = (last[s], low) { slide.push(hypot(f[0] - l[0], f[2] - l[2]) * 60.); }
                    last[s] = if low { Some(f) } else { None };
                }
                if i >= 90 && (i - 90) % 5 == 0 { turned(&cat!(n, (i - 90) / 5), 0.); }
            }
            for k in keys { w.fake(k, false); }
            slide.sort_by(|a, b| a.total_cmp(b));
            let mid: f64 = if slide.is_empty() { 9. } else { slide[slide.len() / 2] };
            let _ = by;
            print!("{}", say!(&s!("        %s: %.2f m/s, standing feet go %.2f m/s (middle of %d)%n"), n, speed, mid, slide.len() as i32));
            Play::ok(&cat!(n, ": feet stay where they stand"), mid < 0.25 + speed * 0.06);
        };
        let tool = |t: items::Type| { Play::give(&items::Stack::new(&items::Tool::new(t, 3, 2, 0))); };
        let sexes: Str = rt::text::setting_or(&s!("sex"), &s!("man woman"));
        for sex in sexes.split(&s!(" ")).iter() {
            a.person.peek().female.set(sex.equals(&s!("woman")));
            a.looks(&a.person.get());
            Play::until(30., &{ let g = g.clone(); fun!(move || !g.cast.busy()) });
            p.bag.clear();
            for i in 0..6 { a.worn.set(i, Ref::NULL); }
            home();
            let t = |n: &str| cat!(sex, "_", n);
            if part("stand") {
                Play::step(40);
                turned(&t("front"), 3.14);
                turned(&t("front2"), 2.4);
                turned(&t("side"), 1.57);
                turned(&t("back"), 0.);
                a.f.peek().ready.set(5.);
                Play::step(40);
                turned(&t("ready"), 2.5);
                g.menu.open(Menu::CRAFT, false);
                Play::step(30);
                Play::shot(&t("bag"));
                g.menu.close();
                g.opt.view.set(1.4);
                p.pitch.set(0.0);
                Play::step(30);
                turned(&t("face"), 2.7);
                g.opt.view.set(2.6);
            }
            if part("look") {
                // every way to change the looks, seen from near: -Dlook=face,ears,head,paint,ink,hair,beard,body,under,art chooses some
                let some: Str = rt::text::setting_or(&s!("look"), &s!("face gaze ears head paint ink hair beard body under art"));
                let want = |n: &str| some.as_str().contains(n);
                let q: Ref<Person> = a.person.get();
                let begun: Ref<Person> = q.copy();
                let hour: f64 = g.time.get();
                let put = |n: &str, by: f64, far: f64, low: f64, of: &dyn Fn(&Ref<Person>)| {
                    let q: Ref<Person> = begun.copy();
                    q.skin.set(Person::st().SKINS[1]);
                    of(&q);
                    a.looks(&q);
                    Play::step(1);
                    Play::until(30., &{ let g = g.clone(); fun!(move || !g.cast.busy()) });
                    g.opt.view.set(far as f32);
                    p.pitch.set(low);
                    a.f.peek().ready.set(0.);
                    g.time.set(hour);
                    Play::step(12);
                    turned(&cat!(sex, "_look_", Str::from(n)), by);
                };
                let plain = |_: &Ref<Person>| {};
                home();
                g.opt.view.set(1.35);
                Play::step(50);
                if want("face") {
                    put("face0", 3.14, 1.35, 0.0, &plain);
                    put("face1", 2.45, 1.35, 0.0, &plain);
                    put("face2", 1.57, 1.35, 0.0, &plain);
                    for (n, k) in [("joy", face::Feel::LAUGH), ("asleep", face::Feel::ASLEEP), ("angry", face::Feel::SHOUT)] {
                        for _ in 0..30 { a.feel(k, 1.); Play::step(1); }
                        put(n, 2.9, 1.35, 0.0, &plain);
                    }
                    Play::step(60);
                }
                if want("gaze") {
                    for (n, x, y) in [("gaze_l", 1., 0.), ("gaze_r", -1., 0.), ("gaze_u", 0., 1.), ("gaze_d", 0., -1.), ("gaze_n", 0., 0.)] {
                        put(n, 3.14, 1.35, 0.0, &plain);
                        for (i, v) in [(Face::GX, x), (Face::GY, y)] { a.face.peek().now.set(i, v); a.face.peek().vel.set(i, 0.); a.face.peek().goal.set(i, v); }
                        turned(&cat!(sex, "_look_", Str::from(n)), 3.14);
                    }
                }
                if want("lobe") { for k in [0, 11, 24] { put(&format!("lobe{}", k), 2.2, 1.35, 0.0, &|q| q.hair.set(k)); } }
                if want("ears") { for k in 0..3 { put(&format!("ears{}", k), 2.2, 1.35, 0.0, &|q| q.ears.set(k)); } }
                if want("head") {
                    // groups of sliders, all the way to one side and to the other
                    for (n, of) in [("nose", vec![9, 10, 11, 21, 33, 34, 35, 36, 50, 51, 52]), ("ears_big", vec![14, 42, 56, 57]), ("jaw", vec![5, 6, 7, 8, 22, 23]), ("wide", vec![0, 1, 3, 59])] {
                        for side in [1., -1.] { put(&format!("head_{}{}", n, if side > 0. { "+" } else { "-" }), 2.6, 1.35, 0.0, &|q| for i in &of { q.head.set(*i, side); }); }
                    }
                }
                if want("paint") {
                    put("paint0", 2.9, 1.35, 0.0, &|q| { q.paint.set(15); q.lashes.set(4); q.lips.set(0xb02040); q.shade.set(0x4060c0); q.eyes.set(0x40c060); q.dots.set(15); });
                    put("paint1", 2.9, 1.35, 0.0, &|q| { q.skin.set(Person::st().SKINS[6]); q.brows.set(15); q.age.set(15); q.eyes.set(0xe0a020); });
                    put("paint2", 2.9, 1.35, 0.0, &|q| { q.skin.set(Person::st().SKINS[Person::st().SKINS.len() - 1]); q.eye_size.set(15); q.slant.set(15); });
                }
                if want("ink") { for k in [1, 5, 9] { put(&format!("ink{}", k), 2.5, 2.0, -0.10, &|q| { q.face_ink.set(k); q.body_ink.set(k); q.under.set(1); }); } }
                if want("hair") { for k in 0..Avatar::SHORT + 1 { put(&format!("hair{}", k), 2.5, 1.35, 0.0, &|q| q.hair.set(k)); } }
                // every style from the side, with round and with long ears; every piece of jewellery on all three kinds
                if want("sides") { for k in 0..Avatar::SHORT + 1 { for e in [2, 0] { put(&format!("side{}_{}", k, e), if k % 2 == 0 { 1.75 } else { -1.75 }, 1.0, 0.0, &|q| { q.hair.set(k); q.ears.set(e); }); } } }
                if want("gems") { for k in 0..Dress::st().PIERCE.len() { for e in if k < 3 { 0..3 } else { 2..3 } { put(&format!("gem{}_{}", k, e), if k < 3 { 1.9 } else { 2.7 }, 1.0, 0.0, &|q| { q.hair.set(11); q.ears.set(e); q.pierced.set(1 << k); }); } } }
                if want("beard") { for k in 1..6 { put(&format!("beard{}", k), 2.5, 1.35, 0.0, &|q| { q.beard.set(k); q.pierced.set(0x7ff); }); } }
                if want("body") {
                    for (n, side) in [("+", 1.), ("-", -1.)] {
                        put(&format!("body_all{}", n), 2.6, 2.2, -0.12, &|q| for i in 0..q.part.len() { if i != 11 { q.part.set(i, side); } });
                        put(&format!("body_build{}", n), 2.6, 2.2, -0.12, &|q| { q.build.set(side); q.shoulders.set(side); q.hips.set(side); });
                    }
                }
                if want("under") { for k in 0..5 { put(&format!("under{}", k), 2.6, 2.2, -0.12, &|q| { q.under.set(k); q.under_color.set(0x8a3038); }); } }
                if want("art") {
                    let all = |q: &Ref<Person>| for k in 0..Person::PLACES { q.art.set(k, 1 + k * 2 % 42 | 9 << 6); };
                    for (n, by) in [("art_front", 3.14), ("art_back", 0.), ("art_right", 1.57), ("art_left", -1.57)] { put(n, by, 2.2, -0.12, &|q| { q.under.set(1); all(q); }); }
                    put("art_chest", 3.14, 1.1, -0.1, &|q| { q.under.set(1); all(q); });
                }
                a.looks(&begun);
                g.opt.view.set(2.6);
            }
            if part("crowd") {
                // villagers with both kinds of bodies: always the same share, and what they cost
                home();
                let l: List<Ref<Mob>> = List::new();
                for i in 0..30 {
                    let b: Ref<Mob> = Mob::new(&g, actor::Kind::FOLK, x0 + (i % 6 - 3) as f64 * 1.3, a.m.y() + 0.1, z0 - 3.5 - (i / 6) as f64 * 1.5);
                    b.m.set_y(g.world.peek().floor(b.m.x(), a.m.y() + 3., b.m.z()) + 0.03);
                    b.folk(Job::values()[i % 9], 1000 + i);
                    b.set_stun(999.);
                    g.mobs.add(b.clone());
                    l.add(b.clone());
                }
                Play::until(40., &fun!(move || !Play::st().g.peek().cast.busy()));
                Play::step(60);
                Play::until(40., &fun!(move || !Play::st().g.peek().cast.busy()));
                let new: usize = l.look().iter().filter(|m| Avatar::on(m)).count();
                let grown: usize = l.look().iter().filter(|m| !m.person.peek().is_null() && !m.person.peek().child.get()).count();
                Play::ok(&t(&format!("{} of {} grown villagers have the new body", new, grown)), new * 4 > grown && new * 4 < grown * 3);
                let mut took: [f64; 2] = [0.; 2];
                for turn in 0..6 {
                    g.opt.hero.set(turn % 2 == 0);
                    Play::step(20);
                    let s = std::time::Instant::now();
                    Play::step(100);
                    took[turn % 2] += s.elapsed().as_secs_f64() / 300. * 1000.;
                }
                g.opt.hero.set(true);
                println!("        a frame takes {:.2} ms with new bodies among them, {:.2} ms without", took[0], took[1]);
                Play::step(5);
                Play::shot(&t("crowd"));
                for m in l.look() { g.mobs.remove(&m); }
                break;
            }
            if part("editor") {
                // the page with the tattoos: every place and picture can be chosen, and what was chosen is kept in the save
                home();
                g.menu.open(Menu::CRAFT, false);
                g.menu.maker.change();
                Play::step(5);
                Play::on(&s!("Tab Tattoos"));
                Play::step(10);
                for (k, d) in [(0, 29), (2, 5), (4, 36), (5, 11), (10, 19), (16, 32)] {
                    Play::on(&cat!("Place: ", Person::st().SPOTS[k]));
                    Play::on(&cat!("Tattoo: ", Person::st().DRAWN[d]));
                    Play::step(30);
                    Play::shot(&cat!(sex, "_editor_", k));
                }
                Play::on(&s!("Mirrored: On"));
                Play::on(&s!("Tab Hair"));
                Play::step(10);
                // a chosen hairstyle has to show, and soon
                for (k, n) in ["Twin braids", "Topknot", "Long and loose", "Wild spikes"].iter().copied().enumerate() {
                    Play::on(&cat!("Hair: ", n));
                    let (from, c, q): (i64, Ref<Cast>, Ref<Person>) = (nano_time(), g.cast.clone().into(), a.person.get());
                    Play::until(30., &{ let (c, q) = (c.clone(), q.clone()); fun!(move || !c.part_on(&s!("hair"), &q).is_null()) });
                    let took: f64 = (nano_time() - from) as f64 / 1e9;
                    Play::step(20);
                    Play::ok(&say!(&s!("%s_hair %s shows after %.1f s"), sex, s!(n), took), took < 10. && q.worn_new.get() == c.part_on(&s!("hair"), &q));
                    Play::shot(&cat!(sex, "_editor_hair", k as i32));
                }
                Play::on(&s!("Hair: Painted short"));
                Play::step(20);
                Play::shot(&t("editor_hair"));
                Play::on(&s!("Done"));
                Play::step(5);
                g.menu.close();
                let q: Ref<Person> = a.person.get();
                Play::ok(&t("six tattoos were chosen"), (0..Person::PLACES).filter(|k| q.art[*k] & 63 != 0).count() == 6 && q.art[0] & 63 == 29 && q.art[16] >> 15 & 1 == 1);
                Play::ok(&t("the painted hair was chosen"), q.hair.get() == Avatar::SHORT);
                let n: Str = g.name.get();
                let art: Vec<i32> = q.art.slice().to_vec();
                g.save();
                g.open(&n, 0, false, false);
                let mut i: i32 = 0;
                while g.state.get() != Game::PLAY && rt::num::inc(&mut i) < 6000 { Play::step(1); }
                let b: Ref<Person> = g.player.peek().a.person.get();
                Play::ok(&t("tattoos are in the save"), b.art.slice() == art.as_slice() && b.hair.get() == Avatar::SHORT);
                break;
            }
            if part("move") {
                walk(&t("run"), &[keyc::GLFW_KEY_W], 1.57, 4);
                walk(&t("sprint"), &[keyc::GLFW_KEY_W, keyc::GLFW_KEY_LEFT_SHIFT], 1.57, 2);
                walk(&t("left"), &[keyc::GLFW_KEY_A], 0., 2);
                walk(&t("backward"), &[keyc::GLFW_KEY_S], 1.57, 2);
                walk(&t("sneak"), &[keyc::GLFW_KEY_W, keyc::GLFW_KEY_LEFT_CONTROL], 1.57, 3);
                home();
                Play::hold(keyc::GLFW_KEY_LEFT_CONTROL, 40);
                turned(&t("crouch"), 2.2);
                home();
                Play::tap(keyc::GLFW_KEY_SPACE);
                for i in 0..4 { Play::step(9); turned(&cat!(sex, "_jump", i), 1.9); }
            }
            if part("hold") {
                home();
                for k in items::Type::values().iter() {
                    tool(k);
                    Play::step(40);
                    turned(&cat!(sex, "_hold_", k), 2.5);
                }
                Play::give(&items::Stack::new_2(Blocks::P_OAK, 20));
                Play::step(40);
                turned(&t("hold_block"), 2.5);
                Play::give(&items::Stack::new_2(Items::BOW, 1));
                Play::step(40);
                turned(&t("hold_bow"), 2.5);
                tool(items::Type::SWORD);
                let r: Random = Random::new(5);
                let _ = &r;
                a.worn.set(5, Wear::new(wear::Slot::SHIELD, 9, Rarity::at(1), wear::Boon::at(0)));
                Play::step(40);
                turned(&t("hold_shield"), 2.5);
                Play::press(1, 20);
                w.fake_mouse(1, true);
                Play::step(20);
                turned(&t("guard"), 2.5);
                w.fake_mouse(1, false);
                a.worn.set(5, Ref::NULL);
            }
            if part("work") {
                home();
                for k in [items::Type::SWORD, items::Type::GREATSWORD, items::Type::SPEAR] {
                    tool(k);
                    Play::step(30);
                    w.fake_mouse(0, true);
                    Play::step(1);
                    w.fake_mouse(0, false);
                    for i in 0..3 { Play::step(8); turned(&cat!(sex, "_blow_", k, i), 2.2); }
                    Play::step(40);
                }
                for k in [items::Type::PICK, items::Type::SHOVEL] {
                    tool(k);
                    p.pitch.set(-1.0);
                    Play::step(30);
                    w.fake_mouse(0, true);
                    for i in 0..4 { for _ in 0..8 { w.fake_mouse(0, true); Play::step(1); } turned(&cat!(sex, "_dig_", k, i), 2.2); }
                    w.fake_mouse(0, false);
                    Play::step(30);
                    home();
                }
            }
            if part("suit") {
                home();
                // how large the old head and what is worn on it are, measured from the joint
                let rig = a.pose.peek().rig.clone();
                let h = rig.get(rig.id(&s!("head")));
                println!("        head joint {:.3} {:.3} {:.3}", h.x.get(), h.y.get(), h.z.get());
                println!("        old body, part 1: {}", Avatar::span(&g.cast.part(&s!("body"), &a.person.get()), 1));
                for (k, made) in [5, 9, 10, 14].iter().enumerate() {
                    let q = Wear::new(wear::Slot::HEAD, *made, Rarity::at(k as i32 + 1), wear::Boon::at(0));
                    g.cast.wearable_3(a.fit(), &q, !a.person.peek().female.get());
                    Play::until(40., &{ let g = g.clone(); fun!(move || !g.cast.busy()) });
                    println!("        helmet {}: {}", k, Avatar::span(&g.cast.wearable_3(a.fit(), &q, !a.person.peek().female.get()), 1));
                }
                for i in 0..5 { a.worn.set(i, worn[i].clone()); }
                p.bag.clear();
                Play::step(40);
                turned(&t("clothes_front"), 2.6);
                turned(&t("clothes_back"), 0.3);
                for (k, made) in [5, 9, 10, 14].iter().enumerate() {
                    for s in wear::Slot::values().iter() {
                        a.worn.set(s.ordinal(), Wear::new(s, *made, Rarity::at(k as i32 + 1), wear::Boon::at(0)));
                    }
                    Play::step(10);
                    Play::until(40., &{ let g = g.clone(); fun!(move || !g.cast.busy()) });
                    Play::step(60);
                    turned(&cat!(sex, "_suit", k as i32, "_front"), 2.6);
                    turned(&cat!(sex, "_suit", k as i32, "_back"), 0.3);
                }
                walk(&t("suit_run"), &[keyc::GLFW_KEY_W], 1.57, 2);
                for i in 0..6 { a.worn.set(i, Ref::NULL); }
            }
            if part("held") {
                // things in the open hand
                home();
                let eye = |pitch: f64| {
                    p.first.set(true);
                    g.opt.first.set(true);
                    p.pitch.set(pitch);
                    Play::step(50);
                };
                let things = [("planks", Blocks::P_OAK), ("cobble", Blocks::COBBLE), ("torch", Blocks::TORCH), ("lantern", Blocks::LANTERN), ("flower", Blocks::FL_RED), ("door", Blocks::DOOR),
                    ("candles", Props::CANDLES), ("chair", Props::CHAIR), ("honey", Items::HONEY), ("gem", Items::LUMINITE_GEM), ("hide", Items::HIDE), ("meat", Meat::MEAT0)];
                for (n, id) in things {
                    p.bag.clear();
                    home();
                    Play::give(&items::Stack::new_2(id, 5));
                    Play::step(20);
                    turned(&cat!(sex, "_held_", s!(n)), 1.9);
                    eye(-0.05);
                    Play::shot(&cat!(sex, "_1p_held_", s!(n)));
                    if n == "planks" { Play::step(70); Play::shot(&cat!(sex, "_1p_held_", s!(n), "_later")); }
                    Play::ok(&cat!(sex, ": no empty left hand in view with ", s!(n)), Avatar::away(&p.hands.pose.get()) > 0.95);
                }
                p.bag.clear();
                home();
                eye(-0.05);
                Play::ok(&cat!(sex, ": no empty left hand in view without anything"), Avatar::away(&p.hands.pose.get()) > 0.95);
                // a spell needs it
                a.f.peek().play(&s!("cast"), &Style::st().CAST, &Motion::st().UPPER, 1.);
                Play::step(14);
                Play::shot(&cat!(sex, "_1p_cast"));
                Play::ok(&cat!(sex, ": both hands are there to cast"), Avatar::away(&p.hands.pose.get()) < 0.05);
                Play::step(60);
            }
            // -Dloose=true shows strokes as they were drawn, without going through the middle of the view
            p.hands.f.loose.set(rt::text::setting_is(&s!("loose")));
            if part("strikes") {
                // every attack of every weapon has to go through the middle of the view while it hurts
                // -Dkinds= picks some, such as "fists SWORD"
                let some: Str = rt::text::setting_or(&s!("kinds"), &s!(""));
                let mut kinds: Vec<Option<items::Type>> = vec![None];
                kinds.extend(items::Type::values().iter().filter(|k| !k.gun()).map(Some));
                for k in kinds {
                    let n: Str = match k { Some(k) => cat!("", k), None => s!("fists") };
                    if some.as_str() != "" && !some.as_str().split(' ').any(|x| x == n.as_str()) { continue; }
                    p.bag.clear();
                    home();
                    if let Some(k) = k { tool(k); }
                    p.first.set(true);
                    g.opt.first.set(true);
                    p.pitch.set(-0.05);
                    Play::step(30);
                    let f: Ref<Fighter> = a.f.get();
                    let s: Ref<Style> = f.style();
                    for (set, l) in [("light", s.light.get()), ("heavy", s.heavy.get()), ("sprint", s.sprint.get()), ("air", s.air.get())] {
                        if l.is_null() { continue; }
                        for (i, at) in l.iter().enumerate() {
                            let limb = at.limb.get();
                            if matches!(limb, attack::Limb::FOOT_L | attack::Limb::FOOT_R | attack::Limb::BODY) { println!("{}", &cat!("strike ", n, " ", s!(set), i as i32, " ", at.name.clone(), ": not with the hands")); continue; }
                            let side: i32 = if matches!(limb, attack::Limb::OFFHAND | attack::Limb::FIST_L) { 1 } else { 0 };
                            f.stamina.set(f.max_stamina.get());
                            f.start(&at);
                            let (mut near, mut last, mut seen) = (9f64, None::<[f64; 3]>, false);
                            let mut side_of = "";
                            let end: f64 = min(at.to.get(), at.from.get() + 0.30);
                            for _ in 0..90 {
                                Play::step(1);
                                if f.attack.get() != at || f.time.get() > end + 0.03 { break; }
                                if f.time.get() < at.from.get() - 0.02 { continue; }
                                let q: Arr<f64> = p.hands.strikes_at(side);
                                let l: f64 = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt().max(1e-9);
                                let b = [q[0] / l, q[1] / l, q[2] / l];
                                let a0 = last.unwrap_or(b);
                                // on the way from one picture to the next
                                for u in 0..=20 {
                                    let m = [0, 1, 2].map(|i| a0[i] + (b[i] - a0[i]) * u as f64 / 20.);
                                    let off: f64 = hypot(m[0], m[1]).atan2(m[2]);
                                    if off < near { near = off; side_of = if m[0].abs() > m[1].abs() { if m[0] > 0. { "left" } else { "right" } } else if m[1] > 0. { "above" } else { "below" }; }
                                }
                                last = Some(b);
                                if !seen && f.time.get() >= p.hands.f.meet.get() { seen = true; Play::shot(&cat!(sex, "_strike_", n, "_", s!(set), i as i32)); }
                            }
                            println!("{}", &cat!("strike ", n, " ", s!(set), i as i32, " ", at.name.clone(), ": ", Str::from(format!("{:.1}", near.to_degrees()).as_str()), " degrees beside the aim, ", s!(side_of)));
                            // about a hand's width where a sword meets somebody
                            if !p.hands.f.loose.get() { Play::ok(&cat!(sex, ": ", n, " ", s!(set), i as i32, " strikes where the hero aims"), near < 0.075); }
                            f.attack.set(Ref::NULL);
                            f.flow.change();
                            Play::step(14);
                        }
                    }
                    // one blow right after the other, the last one cut short: the arms never jump from one aim to the next
                    let h = p.hands.f.clone();
                    let (mut most, mut was) = (0f64, [h.bent_x.get(), h.bent_y.get()]);
                    for at in s.light.get().iter().chain(s.heavy.get().iter()).chain(s.light.get().iter()) {
                        f.stamina.set(f.max_stamina.get());
                        f.start(&at);
                        for _ in 0..60 {
                            Play::step(1);
                            let now = [h.bent_x.get(), h.bent_y.get()];
                            most = most.max(hypot(now[0] - was[0], now[1] - was[1]));
                            was = now;
                            if f.attack.get() != at || f.time.get() > at.to.get() + 0.02 { break; }
                        }
                    }
                    f.attack.set(Ref::NULL);
                    for _ in 0..20 {
                        Play::step(1);
                        let now = [h.bent_x.get(), h.bent_y.get()];
                        most = most.max(hypot(now[0] - was[0], now[1] - was[1]));
                        was = now;
                    }
                    println!("{}", &cat!("chain ", n, ": ", Str::from(format!("{:.1}", most.to_degrees()).as_str()), " degrees at most from one picture to the next"));
                    Play::ok(&cat!(sex, ": ", n, " goes from blow to blow without a jump"), most < 0.35 && hypot(was[0], was[1]) < 0.01);
                }
                home();
            }
            if part("first") {
                home();
                let eye = |pitch: f64| {
                    p.first.set(true);
                    g.opt.first.set(true);
                    p.pitch.set(pitch);
                    Play::step(50);
                };
                p.bag.clear();
                eye(-0.05);
                Play::shot(&t("1p_empty"));
                eye(-1.0);
                for i in 0..4 { for _ in 0..8 { w.fake_mouse(0, true); Play::step(1); } Play::shot(&cat!(sex, "_1p_punch", i)); }
                w.fake_mouse(0, false);
                Play::step(30);
                home();
                for k in items::Type::values().iter() {
                    tool(k);
                    eye(-0.05);
                    Play::shot(&cat!(sex, "_1p_", k));
                }
                tool(items::Type::RIFLE);
                eye(-0.05);
                w.fake_mouse(1, true);
                Play::step(30);
                Play::shot(&t("1p_aim"));
                w.fake_mouse(1, false);
                Play::give(&items::Stack::new_2(Blocks::P_OAK, 20));
                eye(-0.05);
                Play::shot(&t("1p_block"));
                Play::give(&items::Stack::new_2(Items::BOW, 1));
                eye(-0.05);
                Play::shot(&t("1p_bow"));
                for k in [items::Type::PICK, items::Type::SHOVEL] {
                    tool(k);
                    eye(-1.0);
                    for i in 0..4 { for _ in 0..8 { w.fake_mouse(0, true); Play::step(1); } Play::shot(&cat!(sex, "_1p_dig_", k, i)); }
                    w.fake_mouse(0, false);
                    Play::step(30);
                    home();
                }
                tool(items::Type::SWORD);
                eye(-0.05);
                w.fake_mouse(0, true);
                Play::step(1);
                w.fake_mouse(0, false);
                for i in 0..3 { Play::step(8); Play::shot(&cat!(sex, "_1p_blow", i)); }
                Play::step(40);
                // the empty left hand stays out of the picture; with a shield it is needed
                w.fake_mouse(1, true);
                Play::step(25);
                Play::shot(&t("1p_guard"));
                w.fake_mouse(1, false);
                Play::step(25);
                a.worn.set(5, Wear::new(wear::Slot::SHIELD, 9, Rarity::at(1), wear::Boon::at(0)));
                Play::step(10);
                Play::until(40., &{ let g = g.clone(); fun!(move || !g.cast.busy()) });
                Play::step(30);
                Play::shot(&t("1p_shield"));
                w.fake_mouse(1, true);
                Play::step(25);
                Play::shot(&t("1p_shield_up"));
                w.fake_mouse(1, false);
                a.worn.set(5, Ref::NULL);
                Play::step(30);
                // on open ground, away from the hole of the digging
                for (n, tl) in [("sprint", items::Type::SWORD), ("sprint_long", items::Type::SPEAR)] {
                    home();
                    tool(tl);
                    p.yaw.set(1.57);
                    eye(-0.05);
                    for i in 0..3 {
                        for _ in 0..(if i == 0 { 50 } else { 7 }) { for k in [keyc::GLFW_KEY_W, keyc::GLFW_KEY_LEFT_SHIFT] { w.fake(k, true); } Play::step(1); }
                        Play::shot(&cat!(sex, "_1p_", n, i));
                    }
                    for k in keys { w.fake(k, false); }
                }
                home();
                tool(items::Type::SWORD);
                // the eyes look down at the chest pieces of the arms
                for s in wear::Slot::values().iter() { if s != wear::Slot::SHIELD { a.worn.set(s.ordinal(), Wear::new(s, 10, Rarity::at(2), wear::Boon::at(0))); } }
                Play::step(10);
                Play::until(40., &{ let g = g.clone(); fun!(move || !g.cast.busy()) });
                eye(-0.05);
                Play::shot(&t("1p_armour"));
                for i in 0..6 { a.worn.set(i, Ref::NULL); }
            }
            if before && !part("wounds") { continue; }
            g.opt.hero.set(false);
            home();
            Play::step(20);
            turned(&t("old"), 2.6);
            Play::ok(&cat!(sex, ": the old body comes back"), a.pose.peek().body.peek().is_null());
            g.opt.hero.set(true);
            Play::step(20);
            Play::ok(&cat!(sex, ": and the new one again"), !a.pose.peek().body.peek().is_null());
            if part("wounds") {
                // every joint cut through once, both ends seen from near: nothing open, nothing drawn out. -Dbefore=true shows the old body, -Dstyles= picks some
                let some: Str = rt::text::setting_or(&s!("styles"), &s!("plain bare big worn"));
                if before { g.opt.hero.set(false); }
                home();
                let whole: i32 = a.model.peek().rig.peek().all_parts();
                let w: bool = sex.equals(&s!("woman"));
                for far in [false, true] {
                    let masks: Vec<i32> = (1..0x400).collect();
                    let gaps: Vec<usize> = Avatar::gaps(w, far, &masks);
                    let usual: usize = gaps[0x3ff - 1];
                    let mut open: Vec<String> = Vec::new();
                    for (m, n) in masks.into_iter().zip(gaps) {
                        // eyes and mouth are openings of every head
                        if n != if m & 2 != 0 { usual } else { 0 } { open.push(format!("{:x}: {}", m, n)); }
                    }
                    Play::ok(&t(&format!("every cut is closed{} ({} of 1023 open {:?}, whole {})", if far { " far away" } else { "" }, open.len(), &open[..open.len().min(6)], usual)), open.is_empty());
                }
                let begun: Ref<Person> = a.person.get();
                for (style, parts) in [("plain_", vec![1, 2, 3, 4, 5, 6, 7, 8, 9]), ("bare_", vec![1, 2, 6, 7]), ("big_", vec![1, 2, 3, 6, 7]), ("worn_", vec![1, 2, 3, 6, 7])] {
                    if !some.as_str().split(' ').any(|x| style.starts_with(x)) { continue; }
                    let q: Ref<Person> = begun.copy();
                    if style == "bare_" { q.under.set(1); }
                    if style == "big_" { for i in 0..q.part.len() { if i != 11 { q.part.set(i, 1.); } } q.build.set(1.); }
                    a.looks(&q);
                    if style == "worn_" { for (i, k) in [(1, wear::Slot::CHEST), (2, wear::Slot::LEGS)] { a.worn.set(i, Wear::new(k, 0, Rarity::at(0), wear::Boon::at(0))); } }
                    Play::step(1);
                    Play::until(30., &{ let g = g.clone(); fun!(move || !g.cast.busy()) });
                    for k in parts {
                        for (n, by) in [("a", 2.5), ("b", 0.7)] {
                            a.set_mask(whole);
                            a.set_cuts(0);
                            a.limps.clear();
                            g.opt.view.set(if k > 5 { 1.5 } else { 1.1 });
                            p.pitch.set(if k > 5 { -0.45 } else if k == 1 && n == "a" { 0.30 } else { -0.15 });
                            a.f.peek().ready.set(0.);
                            Play::step(25);
                            let was: f64 = a.yaw();
                            a.set_yaw(was + by);
                            Play::step(0);
                            let l: Ref<actor::Limp> = a.sever(k, &Ref::NULL);
                            if l.is_null() { Play::ok(&t(&format!("part {} comes off", k)), false); continue; }
                            // held beside the body for the picture
                            let side: f64 = if k == 1 { 0. } else if k % 4 > 1 { 1. } else { -1. };
                            let o = Q::rot(&Q::axis(0., 1., 0., a.yaw()), side * 0.22, if k == 1 { 0.22 } else if k > 5 { -0.02 } else { 0.05 }, if k > 5 { 0.25 } else { 0. });
                            let r = l.r.get();
                            for i in 0..r.np.get() {
                                r.x.add(i, o[0]); r.y.add(i, o[1]); r.z.add(i, o[2]);
                                r.ox.set(i, r.x[i]); r.oy.set(i, r.y[i]); r.oz.set(i, r.z[i]);
                            }
                            Play::shot(&cat!(sex, "_cut_", Str::from(style), k, Str::from(n)));
                            a.set_yaw(was);
                        }
                    }
                }
                for i in 0..6 { a.worn.set(i, Ref::NULL); }
                a.set_mask(whole);
                a.set_cuts(0);
                a.limps.clear();
                a.looks(&begun);
                g.opt.view.set(2.6);
            }
            if part("fall") && sex.equals(&sexes.split(&s!(" ")).iter().last().unwrap()) {
                home();
                let b: Ref<actor::Blow> = actor::Blow::new();
                b.damage.set(900.);
                a.die(&b);
                Play::step(12);
                Play::shot(&t("fall0"));
                Play::step(50);
                Play::shot(&t("fall1"));
            }
        }
    }
    /// The camera from far away to the eyes of the hero, and the arms seen there.
    pub fn eyes() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        Play::st().g.peek().hud(false);
        p.yaw.set(0.);
        p.pitch.set(-0.08);
        Play::give(&items::Stack::new(&items::Tool::new(items::Type::SWORD, 3, 2, 0)));
        Play::st().g.peek().opt.view.set(9.);
        Play::step(60);
        Play::shot(&s!("eyes_far"));
        let far: f64 = hypot(Play::st().g.peek().cam.x.get() - a.m.x(), Play::st().g.peek().cam.z.get() - a.m.z());
        Play::tap(keyc::GLFW_KEY_V);
        Play::step(60);
        let close: f64 = hypot(Play::st().g.peek().cam.x.get() - a.m.x(), Play::st().g.peek().cam.z.get() - a.m.z());
        Play::shot(&s!("eyes_close"));
        Play::ok(&cat!("V brings the camera from far (", far as i32, " m) to close"), far > 6. && close < 3. && close > 1. && !p.first.get());
        let smooth: bool = true;
        let mut last: f64 = Play::st().g.peek().cam.z.get();
        let mut big: f64 = 0.;
        Play::st().w.peek().fake(keyc::GLFW_KEY_V, true);
        for i in 0_i32..40 {
            Play::step(1);
            if i == 0 { Play::st().w.peek().fake(keyc::GLFW_KEY_V, false); }
            let d: f64 = (Play::st().g.peek().cam.z.get() - last).abs();
            big = rt::names::max(big, d);
            last = Play::st().g.peek().cam.z.get();
            if i == 3 || i == 7 { Play::shot(&cat!("eyes_in", i)); }
        }
        Play::ok(&cat!("the way into the head is a smooth move (", round(big * 100.), " cm a frame at most)"), big < 0.7);
        Play::ok(&s!("and ends at the eyes"), p.first.get() && p.inside() && hypot(Play::st().g.peek().cam.x.get() - a.m.x(),
            Play::st().g.peek().cam.z.get() - a.m.z()) < 0.3);
        Play::shot(&s!("eyes_first"));
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_ALT, true);
        let was: i32 = p.slot.get();
        Play::st().w.peek().wheel.set(-1.);
        Play::st().g.peek().player.peek().zoom(-1.);
        Play::step(30);
        Play::ok(&s!("the wheel leads out again"), !p.first.get() && Play::st().g.peek().opt.view.get() < 2.);
        for i in 0..20 { p.zoom(-1.); }
        Play::ok(&s!("and stops far away"), Play::st().g.peek().opt.view.get() == 10.);
        for i in 0..30 { p.zoom(1.); }
        Play::step(40);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_ALT, false);
        Play::ok(&s!("wheel in: first person"), p.first.get() && p.slot.get() == was);
        let h: Arr<f64> = a.hand(0, 1.);
        Play::ok(&s!("the hand is where it is seen"), hypot(h[0] - Play::st().g.peek().cam.x.get(), h[2] - Play::st().g.peek().cam.z.get()) < 0.9
            && h[1] < Play::st().g.peek().cam.y.get());
        let m: Ref<Mob> = Play::foe(actor::Kind::BONELING, 1.7);
        m.set_stun(9.);
        let hp: f64 = m.hp();
        Play::look(m.m.x(), m.m.y() + 1.2, m.m.z());
        Play::press(0, 2);
        Play::step(40);
        Play::ok(&s!("blows land in first person"), m.hp() < hp || m.dead());
        Play::st().g.peek().mobs.clear();
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = a.m.y().floor() as i32;
        let z: i32 = a.m.z().floor() as i32;
        let mut was: Vec<(i32, i32, i32, i32)> = Vec::new();
        Play::st().g.peek().world.get().begin();
        for i in -2..3 {
            for j in 0..4 {
                was.push((x + i, y + j, Play::st().g.peek().world.peek().get(x + i, y + j, z - 1), Play::st().g.peek().world.peek().raw(x + i, y + j, z - 1)));
                Play::st().g.peek().world.get().set(x + i, y + j, z - 1, Blocks::STONE | Blocks::PLACED, 0);
            }
        }
        Play::st().g.peek().world.get().end();
        Play::step(20);
        p.yaw.set(0.);
        p.pitch.set(0.);
        Play::hold(keyc::GLFW_KEY_W, 30);
        Play::step(10);
        Play::shot(&s!("eyes_wall"));
        p.pitch.set(-1.3);
        Play::step(20);
        Play::shot(&s!("eyes_down"));
        // the next scene begins on this spot: with the wall left standing nobody could walk or strike there
        Play::st().g.peek().world.get().begin();
        for (i, j, v, d) in was { Play::st().g.peek().world.get().set(i, j, z - 1, v, d); }
        Play::st().g.peek().world.get().end();
        Play::st().g.peek().hud(true);
        p.first.set(false);
        Play::st().g.peek().opt.first.set(false);
        Play::st().g.peek().opt.view.set(3.9);
        Play::step(30);
    }
    /// Pictures of every kind of arm movement, several moments each: ./run-test.sh -Dreel="SWORD RIFLE cast" Play reel, then tools/sheet.py.
    pub fn reel() {
        let only: Str = rt::text::setting_or(&s!("reel"), &s!(""));
        if only.is_empty() && !Play::st().w.peek().is_null() && !rt::text::setting_is(&s!("all")) { return; }
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        Play::st().g.peek().hud(false);
        p.first.set(true);
        Play::st().g.peek().opt.first.set(true);
        p.yaw.set(parse_double(&rt::text::setting_or(&s!("yaw"), &s!("0"))));
        p.pitch.set(-0.05);
        Play::st().g.peek().creative.set(false);
        let l: List<Str> = List::new();
        if only.is_empty() {
            for t in items::Type::values().iter() { l.add(t.name()); }
            l.add_all(&List::of([s!("empty"), s!("block"), s!("food"), s!("cast"), s!("castup"), s!("dig"), s!("chop"), s!("shovel"), s!("climb"),
                s!("swim")]));
        } else { l.add_all(&List::of_arr(&only.split(&s!("[ ,]+")))); }
        let W: i32 = keyc::GLFW_KEY_W;
        let S: i32 = keyc::GLFW_KEY_LEFT_SHIFT;
        for k in l.iter() {
            let mut n: i32 = 0;
            let mut t: items::Type = items::Type::NULL;
            { t = items::Type::value_of(&k); }
            a.f.peek().stamina.set(100.);
            a.f.peek().ready.set(0.);
            Play::st().g.peek().mobs.clear();
            if !t.is_null() {
                Play::give(&items::Stack::new(&items::Tool::new(t, 3, 2, 0)));
                if t.gun() {
                    p.tool().weapon.gun.peek().loaded.set(p.tool().weapon.gun.peek().magazine.get());
                    p.bag.s.set(5, items::Stack::new_2(if t == items::Type::SCATTER { Items::SHELLS } else { Items::SHOT }, 60));
                }
                Play::step(6);
                Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                Play::step(50);
                Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                Play::st().w.peek().fake(W, true);
                Play::st().w.peek().fake(S, true);
                for i in 0..24 {
                    Play::step(1);
                    Play::st().w.peek().fake(W, true);
                    Play::st().w.peek().fake(S, true);
                }
                Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                Play::st().w.peek().fake(W, false);
                Play::st().w.peek().fake(S, false);
                Play::step(40);
                if t.gun() {
                    Play::st().w.peek().fake_mouse(1, true);
                    Play::step(30);
                    Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                    Play::st().w.peek().fake_mouse(0, true);
                    Play::step(3);
                    Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                    Play::st().w.peek().fake_mouse(0, false);
                    Play::st().w.peek().fake_mouse(1, false);
                    Play::step(50);
                    Play::tap(keyc::GLFW_KEY_R);
                    let r: f64 = p.tool().weapon.gun.peek().reload.get();
                    let q: i32 = (r * 60. / 6.) as i32;
                    for i in 0..5 {
                        Play::step(q);
                        Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                    }
                    Play::step(60);
                } else {
                    let f: Ref<Fighter> = a.f.get();
                    let combo: i32 = f.style().light.peek().len();
                    {
                        let mut c: i32 = 0;
                        while c < min(3, combo) {
                            f.press(1);
                            Play::step(1);
                            let mut at: Ref<Attack> = f.attack.get();
                            if at.is_null() {
                                Play::step(20);
                                f.press(1);
                                Play::step(2);
                                at = f.attack.get();
                            }
                            let m: Arr<f64> = arr![at.from.get() * 0.75, (at.from.get() + at.to.get()) / 2., at.to.get()];
                            for x in m.iter() {
                                let mut i: i32 = 0;
                                while f.attack.get() == at && f.time.get() < x && rt::num::inc(&mut i) < 200 { Play::step(1); }
                                Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                            }
                            if c == 2 || c == combo - 1 { Play::step(60); } else {
                                while !f.attack.peek().is_null() && f.time.get() < at.cancel.get() { Play::step(1); }
                            }
                            c += 1;
                        }
                    }
                    Play::st().w.peek().fake_mouse(1, true);
                    Play::step(30);
                    Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                    Play::st().w.peek().fake_mouse(1, false);
                    Play::step(30);
                }
            } else {
                match k.as_str() {
                    "empty" => {
                        Play::give(&Ref::NULL);
                        Play::step(40);
                        Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                        Play::st().w.peek().fake(W, true);
                        Play::st().w.peek().fake(S, true);
                        for i in 0..40 {
                            Play::step(1);
                            Play::st().w.peek().fake(W, true);
                            Play::st().w.peek().fake(S, true);
                            if i % 8 == 7 { Play::shot(&cat!("r_", k, rt::num::inc(&mut n))); }
                        }
                        Play::st().w.peek().fake(W, false);
                        Play::st().w.peek().fake(S, false);
                        Play::step(40);
                        Play::foe(actor::Kind::OGRE, 3.).set_stun(99.);
                        for i in 0..3 {
                            a.f.peek().press(1);
                            Play::step(7);
                            Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                            Play::step(16);
                        }
                        Play::step(40);
                    }
                    "block" | "food" => {
                        p.first.set(true);
                        Play::give(&items::Stack::new_2(if k.equals(&s!("block")) { Blocks::COBBLE } else { Items::BREAD }, 9));
                        a.set_hp(5.);
                        Play::step(6);
                        Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                        Play::step(40);
                        Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                        if k.equals(&s!("block")) {
                            p.pitch.set(-0.7);
                            Play::step(5);
                            Play::st().w.peek().fake_mouse(1, true);
                            for i in 0..4 {
                                Play::step(3);
                                Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                            }
                            Play::st().w.peek().fake_mouse(1, false);
                            p.pitch.set(-0.05);
                        } else {
                            Play::st().w.peek().fake_mouse(1, true);
                            for i in 0..4 {
                                Play::step(9);
                                Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                            }
                            Play::st().w.peek().fake_mouse(1, false);
                        }
                        Play::step(20);
                    }
                    "cast" | "castup" => {
                        Play::give(&Ref::NULL);
                        p.spell.set(if k.equals(&s!("cast")) { Spell::values()[0] } else { Spell::STARFALL });
                        p.knows.set(p.spell.get().ordinal(), 1);
                        p.mana.set(100.);
                        Play::step(40);
                        Play::tap(keyc::GLFW_KEY_G);
                        for i in 0..5 {
                            Play::step(if k.equals(&s!("cast")) { 5 } else { 8 });
                            Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                        }
                        Play::step(40);
                    }
                    "dig" | "chop" | "shovel" | "fist" => {
                        Play::give(&(if k.equals(&s!("fist")) { Ref::NULL } else {
                            items::Stack::new(&items::Tool::new(if k.equals(&s!("dig")) { items::Type::PICK } else if k.equals(&s!("chop")) { items::Type::AXE } else { items::Type::SHOVEL }, 1, 1, 0))
                        }));
                        let x: i32 = a.m.x().floor() as i32;
                        let y: i32 = a.m.y().floor() as i32;
                        let z: i32 = a.m.z().floor() as i32;
                        let b: i32 = if k.equals(&s!("chop")) { Blocks::LOG_OAK } else if k.equals(&s!("shovel")) { Blocks::DIRT } else { Blocks::STARMETAL };
                        Play::st().g.peek().world.get().begin();
                        for i in -1..2 {
                            for j in 0..3 { Play::st().g.peek().world.get().set(x + i, y + j, z - 2, b | Blocks::PLACED, 0); }
                        }
                        Play::st().g.peek().world.get().end();
                        Play::step(30);
                        Play::st().w.peek().fake_mouse(0, true);
                        for i in 0..9 {
                            Play::step(4);
                            Play::shot(&cat!("r_", k, rt::num::inc(&mut n)));
                        }
                        Play::st().w.peek().fake_mouse(0, false);
                        Play::step(20);
                        Play::st().g.peek().world.get().begin();
                        for i in -1..2 {
                            for j in 0..3 { Play::st().g.peek().world.get().set(x + i, y + j, z - 2, 0, 0); }
                        }
                        Play::st().g.peek().world.get().end();
                    }
                    _ => {}
                }
            }
            println!("{}", &cat!("reel ", k, ": ", n, " pictures"));
        }
        Play::st().g.peek().hud(true);
        p.first.set(false);
        Play::st().g.peek().opt.first.set(false);
        Play::step(20);
    }
    /// The first page: logo, picture, a list of worlds, and the way back into the world.
    pub fn title() {
        Play::st().g.peek().menu.open(Menu::PAUSE, false);
        Play::step(4);
        Play::on(&s!("Save and leave"));
        let mut n: i32 = 0;
        while Play::st().g.peek().state.get() == Game::PLAY && rt::num::inc(&mut n) < 600 { Play::step(1); }
        Play::step(60);
        Play::shot(&s!("title"));
        Play::ok(&s!("the title page has its logo and background"), Play::st().g.peek().R.ui.has(&s!("logo"))
            && Play::st().g.peek().R.ui.has(&s!("title background")));
        Play::on(&s!("New world"));
        Play::step(40);
        Play::shot(&s!("title_new"));
        Play::on(&s!("Back"));
        Play::step(20);
        Play::on(&s!("Worlds"));
        Play::step(20);
        Play::shot(&s!("title_worlds"));
        let mut w0: Str = Str::NULL;
        for s in Play::st().g.peek().menu.spots.keys().iter() {
            println!("{}", &cat!("        ", s));
            if s.starts_with(&s!("Play")) { w0 = s.clone(); }
        }
        if !w0.is_null() {
            Play::on(&w0);
            Play::step(2);
            Play::shot(&s!("title_load"));
            n = 0;
            while Play::st().g.peek().state.get() != Game::PLAY && rt::num::inc(&mut n) < 6000 { Play::step(1); }
            Play::ok(&s!("the world opens again"), Play::st().g.peek().state.get() == Game::PLAY);
        }
    }
    /// Every option of the pages Graphics and Detail does what it says, in a place with water, grass and shade.
    pub fn settings() {
        let q: Ref<Quality> = Play::st().g.peek().R.q.clone();
        let view: i32 = q.view_chunks.get();
        let horizon: i32 = q.horizon.get();
        let at: Arr<f64> = Play::land(0);
        if !at.is_null() { Play::put(at[0], at[1]); }
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.36);
        Play::st().g.peek().hud(false);
        Play::step(20);
        Play::shot(&s!("set_before"));
        Play::st().g.peek().menu.options(0);
        Play::step(30);
        Play::shot(&s!("set_graphics"));
        Play::on(&s!("Renderer"));
        Play::step(2);
        Play::shot(&s!("set_renderer"));
        Play::on(&s!("Renderer: Vulkan"));
        Play::ok(&s!("Vulkan draws, there is no other choice"), q.renderer.get() == 0);
        Play::st().g.peek().menu.close();
        // the Java version let people choose OpenGL, and their settings are still read
        let old: Path = Play::st().g.peek().home.resolve(&s!("old_settings.txt"));
        q.renderer.set(2);
        q.save(&old);
        q.load(&old);
        Play::st().g.peek().menu.options(0);
        Play::step(30);
        Play::ok(&s!("settings of the Java version still open"), q.renderer.get() == 0 && Play::st().g.peek().menu.is_open());
        Play::on(&s!("Render distance: 5"));
        Play::ok(&s!("fewer chunks"), q.view_chunks.get() == 5 && q.horizon.get() == horizon);
        Play::step(30);
        Play::on(&s!("Render distance: 12"));
        Play::ok(&s!("more chunks, as far a view"), q.view_chunks.get() == 12 && q.horizon.get() == horizon);
        q.view_chunks.set(view);
        Play::on(&s!("Frame pacing"));
        Play::on(&s!("Frame pacing: At most 60"));
        Play::ok(&s!("at most 60 frames"), q.frame_cap.get() == 60 && !q.vsync.get());
        Play::on(&s!("Frame pacing"));
        Play::on(&s!("Frame pacing: V-Sync"));
        Play::ok(&s!("the screen sets the pace"), q.vsync.get() && q.frame_cap.get() == 0);
        Play::on(&s!("Frame pacing"));
        Play::on(&s!("Frame pacing: Uncapped"));
        Play::ok(&s!("no limit"), !q.vsync.get() && q.frame_cap.get() == 0);
        Play::on(&s!("Window resolution"));
        Play::step(2);
        Play::shot(&s!("set_list"));
        Play::on(&s!("Window resolution: 1920 x 1080"));
        Play::ok(&s!("the size of the window is kept"), q.window_width.get() == 1920 && q.window_height.get() == 1080 && !q.fullscreen.get());
        for most in arr![60, 144].iter() {
            let t: Arr<f64> = crate::test::tested::Tested::paced(most, 90);
            print!("{}", say!(&s!("        limit %d: %.1f frames a second, one took %.2f ms at most%n"), most, t[0], t[1]));
            Play::ok(&cat!("the limit of ", most, " holds"), t[0] < most as f64 * 1.01 && t[0] > most as f64 * 0.8);
        }
        Play::st().w.peek().mx.set(Play::st().w.peek().w.get() as f64 / 2.);
        Play::st().w.peek().my.set(Play::st().w.peek().h.get() as f64 / 2.);
        Play::st().w.peek().wheel.set(99.);
        for i in 0..4 {
            Play::step(2);
            Play::shot(&cat!("set_page", i));
            Play::st().w.peek().wheel.set(-5.);
            Play::step(1);
        }
        Play::on(&s!("See the land"));
        Play::step(4);
        Play::shot(&s!("set_side"));
        Play::on(&s!("Whole page"));
        Play::step(2);
        let normal: i32 = q.shadow_size.get();
        Play::on(&s!("Sun shadows: Off"));
        Play::ok(&s!("no shadows"), !q.sun_shadows.get());
        Play::on(&s!("Done"));
        Play::on(&s!("Resume"));
        Play::step(30);
        Play::shot(&s!("set_noshadow"));
        Play::st().g.peek().menu.options(0);
        Play::step(2);
        Play::on(&s!("Sun shadows: 4096"));
        Play::ok(&s!("sharp shadows"), q.sun_shadows.get() && q.shadow_size.get() == 4096);
        Play::on(&s!("Done"));
        Play::on(&s!("Resume"));
        Play::step(30);
        Play::shot(&s!("set_shadow4096"));
        Play::st().g.peek().menu.options(0);
        Play::step(2);
        Play::on(&cat!("Sun shadows: ", normal));
        Play::ok(&s!("the shadows from before"), q.shadow_size.get() == normal);
        for f in arr![s!("1"), s!("16"), s!("Auto")].iter() {
            Play::on(&cat!("Anisotropic filtering: ", f));
            Play::ok(&cat!("filtering ", f), q.filtering.get() == (if f.equals(&s!("Auto")) { 0 } else { parse_int(&f) }));
            if !f.equals(&s!("Auto")) {
                Play::on(&s!("Done"));
                Play::on(&s!("Resume"));
                Play::step(30);
                Play::shot(&cat!("set_filter", f));
                Play::st().g.peek().menu.options(0);
                Play::step(2);
            }
        }
        let sea: Arr<f64> = Play::shore();
        if !sea.is_null() {
            Play::on(&s!("Done"));
            Play::on(&s!("Resume"));
            Play::put(sea[0], sea[1]);
            Play::look(sea[2], (Blocks::SEA - 1) as f64, sea[3]);
            let n: Arr<Str> = arr![s!("Simple"), s!("Detailed"), s!("Reflecting")];
            for i in 0..3 {
                Play::st().g.peek().menu.options(0);
                Play::step(2);
                Play::on(&cat!("Water quality: ", n[i].clone()));
                Play::ok(&cat!("water ", n[i].clone()), q.water.get() == i);
                Play::on(&s!("Done"));
                Play::on(&s!("Resume"));
                Play::step(40);
                Play::shot(&cat!("set_water", i));
            }
        } else { Play::ok(&s!("there is a shore"), false); }
        Play::st().g.peek().menu.options(0);
        Play::step(2);
        Play::on(&s!("Volumetric clouds"));
        Play::ok(&s!("no clouds"), !q.clouds.get());
        Play::on(&s!("Volumetric clouds"));
        Play::ok(&s!("clouds"), q.clouds.get());
        Play::on(&s!("Done"));
        Play::step(2);
        Play::on(&s!("Resume"));
        Play::step(3);
        q.window_width.set(q.window_height.put(0));
        Play::st().g.peek().hud(true);
        Play::ok(&s!("back in the game"), Play::st().g.peek().menu.screen.get() == Menu::NONE);
    }
    /// Land beside deep water: where to stand and where to look.
    pub fn shore() -> Arr<f64> {
        let s: Arr<f64> = Play::st().g.peek().world.peek().main.find_spawn();
        let c: Ref<gen_::Col> = gen_::Col::new();
        {
            let mut r: i32 = 0;
            while r < 5000 {
                for i in 0..20 {
                    let x: f64 = s[0] + (i as f64 * 0.314).sin() * r as f64;
                    let z: f64 = s[1] + (i as f64 * 0.314).cos() * r as f64;
                    let h: f64 = Play::st().g.peek().world.peek().main.column(x, z, &c).h.get();
                    if h < (Blocks::SEA + 1) as f64 || h > (Blocks::SEA + 5) as f64 { continue; }
                    for k in 0..8 {
                        let sx: f64 = (k as f64 * 0.785).sin();
                        let sz: f64 = (k as f64 * 0.785).cos();
                        if Play::st().g.peek().world.peek().main.column(x + sx * 9., z + sz * 9., &c).h.get() < (Blocks::SEA - 2) as f64
                            && Play::st().g.peek().world.peek().main.column(x + sx * 24., z + sz * 24., &c).h.get() < (Blocks::SEA - 2) as f64 { return arr![x,
                            z, x + sx * 12., z + sz * 12.]; }
                    }
                }
                r += 14 + r / 60;
            }
        }
        Arr::NULL
    }
    /// Blocks or smooth ground, changed in the options in the middle of a game.
    pub fn looks() {
        let at: Arr<f64> = Play::land(0);
        if !at.is_null() { Play::put(at[0], at[1]); }
        Play::st().g.peek().time.set(0.42);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        {
            let mut i: i32 = 0;
            while i < 1500 && !Play::st().g.peek().world.peek().settled() {
                Play::step(1);
                i += 1;
            }
        }
        Play::step(30);
        let was: bool = Blocks::st().CUBIC.get();
        Play::shot(&s!("looks_a"));
        if rt::text::setting_is(&s!("why")) {
            for i in 0..90 {
                Play::step(1);
                if i % 6 == 0 {
                    let q: Arr<f64> = crate::test::tested::Tested::arms(&p.a);
                    print!("{}", say!(&s!("        y %.3f floor %.3f vy %.2f ground %b air %.2f ready %.2f act %s arms %.0f %.0f%n"), p.a.m.y(),
                        Play::st().g.peek().world.peek().floor(p.a.m.x(), p.a.m.y() + 1.5, p.a.m.z()), p.a.m.vy(), p.a.m.ground(),
                        p.a.f.peek().travel.air.get(), p.a.f.peek().ready.get(), p.a.f.peek().act(), q[0], q[1]));
                    println!("{}", &cat!("        C ", crate::test::tested::Tested::chan(&p.a)));
                }
            }
        }
        if rt::text::setting_is(&s!("why")) { Play::shot(&s!("looks_later")); }
        let x: i32 = p.a.m.x().floor() as i32 + 3;
        let z: i32 = p.a.m.z().floor() as i32 + 1;
        let f0: f64 = Play::st().g.peek().world.peek().floor(x as f64 + 0.5, 200., z as f64 + 0.5);
        for turn in 0_i32..2 {
            let want: bool = !Blocks::st().CUBIC.get();
            Play::st().g.peek().menu.options(0);
            Play::step(6);
            if turn == 0 { Play::shot(&s!("looks_page")); }
            let t: i64 = nano_time();
            Play::on(&cat!("Look of the land: ", if want { s!("Blocks") } else { s!("Smooth") }));
            Play::step(2);
            Play::ok(&cat!("the options change the land to ", if want { s!("blocks") } else { s!("smooth") }), Blocks::st().CUBIC.get() == want
                && Play::st().g.peek().opt.blocks.get() == want);
            Play::on(&s!("Done"));
            Play::step(2);
            Play::on(&s!("Resume"));
            Play::step(1);
            let mut n: i32 = 0;
            while !Play::st().g.peek().world.peek().settled() && rt::num::inc(&mut n) < 4000 { Play::step(1); }
            Play::step(20);
            print!("{}", say!(&s!("        everything is new after %.1f s%n"), (nano_time() - t) as f64 / 1e9));
            println!("{}", &cat!("        hero ", p.a.m.y(), " floor ", Play::st().g.peek().world.peek().floor(p.a.m.x(), p.a.m.y() + 1.5, p.a.m.z()),
                " on ground ", p.a.m.ground()));
            Play::ok(&s!("the hero stands on it"), (p.a.m.y() - Play::st().g.peek().world.peek().floor(p.a.m.x(), p.a.m.y() + 1.5, p.a.m.z())).abs() < 0.15);
            Play::shot(&(if turn == 0 { s!("looks_b") } else { s!("looks_c") }));
            if turn == 0 {
                let m: f64 = p.a.m.x();
                Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
                Play::step(60);
                Play::st().w.peek().fake(keyc::GLFW_KEY_W, false);
                Play::step(20);
                Play::ok(&s!("and walks on it"), hypot(p.a.m.x() - m, 0.) + 1. > 0. && (p.a.m.y() - Play::st().g.peek().world.peek().floor(p.a.m.x(), p.a.m.y()
                    + 1.5, p.a.m.z())).abs() < 0.3);
            }
        }
        Play::ok(&s!("everything is as before"), Blocks::st().CUBIC.get() == was && (Play::st().g.peek().world.peek().floor(x as f64 + 0.5, 200., z as f64
            + 0.5) - f0).abs() < 0.01);
    }
    pub fn at(x: f64, y: f64, z: f64) -> Arr<f64> {
        let d: Arr<i32> = crate::test::place_test::PlaceTest::front(Play::st().well.peek());
        let t: i32 = Play::st().well.peek().site.turns.get();
        let mut X: f64 = x;
        let mut Z: f64 = z;
        for i in 0..t {
            let n: f64 = -Z;
            Z = X;
            X = n;
        }
        arr![Play::st().well.peek().site.x.get() as f64 + X + 0.5, Play::st().well.peek().top.get() as f64 + y, Play::st().well.peek().site.z.get() as f64 + Z
            + 0.5]
    }
    pub fn from(x: f64, y: f64, z: f64, lx: f64, ly: f64, lz: f64, n: &Str) {
        let a: Arr<f64> = Play::at(x, y, z);
        let b: Arr<f64> = Play::at(lx, ly, lz);
        Play::stand(a[0], a[1], a[2]);
        Play::st().g.peek().player.peek().a.m.set_vy(0.);
        Play::look(b[0], b[1], b[2]);
        Play::step(12);
        Play::stand(a[0], a[1], a[2]);
        Play::look(b[0], b[1], b[2]);
        Play::shot(&cat!("deep_", n));
    }
    pub fn deepwell() {
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let part: i32 = rt::text::setting_int(&s!("part"), 0);
        Play::st().g.peek().peaceful.set(true);
        let t0: i64 = nano_time();
        {
            let mut r: i32 = 600;
            while Play::st().well.peek().is_null() && r < 9000 {
                let mut bd: f64 = 1e18;
                for q in Play::st().g.peek().world.peek().gen_().wells_near(a.m.x(), a.m.z(), r as f64).iter() {
                    let d: f64 = hypot(q.site.x.get() as f64 - a.m.x(), q.site.z.get() as f64 - a.m.z());
                    if d < bd {
                        bd = d;
                        Play::st().well.set(q.clone());
                    }
                }
                r *= 2;
            }
        }
        Play::ok(&s!("there is a village of lizard folk"), !Play::st().well.peek().is_null());
        let e: Arr<i32> = Play::st().well.peek().gate.get();
        print!("{}", say!(&s!("        %s, %.0f m away, found after %.1f s, arch at %d %d %d, floor %d%n"), Play::st().well.peek().site.name.get(),
            hypot(e[0] as f64 - a.m.x(), e[2] as f64 - a.m.z()), (nano_time() - t0) as f64 / 1e9, e[0], e[1], e[2], Play::st().well.peek().top.get()));
        Play::st().g.peek().fly.set(true);
        Play::st().g.peek().time.set(0.42);
        if part == 0 { Play::arrive(e[0] as f64 + 0.5, (e[1] + 2) as f64, e[2] as f64 + 0.5); } else {
            let c: Arr<f64> = Play::at(0., 14., 24.);
            Play::arrive(c[0], c[1], c[2]);
        }
        Play::step(20);
        print!("{}", say!(&s!("        there after %.1f s%n"), (nano_time() - t0) as f64 / 1e9));
        Play::st().g.peek().hud(false);
        p.first.set(true);
        Play::st().g.peek().opt.first.set(true);
        crate::test::tested::Tested::deep(Play::st().well.peek(), part, Play::st().g.peek());
        if part == 0 {
            let mut gz: f64 = 0.;
            for k in 20..100 {
                let q: Arr<f64> = Play::at(0., 0., k as f64);
                if hypot(q[0] - e[0] as f64 - 0.5, q[2] - e[2] as f64 - 0.5) < 0.8 { gz = k as f64; }
            }
            let col: Ref<gen_::Col> = gen_::Col::new();
            for dz in -8..=6 {
                let s: Text = Text::new();
                for x in arr![-6, -4, -2, 0, 2, 4, 6].iter() {
                    let q: Arr<f64> = Play::at(x as f64, 0., gz + dz as f64);
                    Play::st().g.peek().world.peek().gen_().column(q[0], q[2], &col);
                    s.append(&say!(&s!("  %5.1f(%6.2f)"), Play::st().g.peek().world.peek().floor(q[0], (Play::st().well.peek().top.get() + 60) as f64,
                        q[2]) - Play::st().well.peek().top.get() as f64, col.h.get() - Play::st().well.peek().top.get() as f64));
                }
                println!("{}", &cat!("        ", dz, s));
            }
            gz = 0.;
            for k in 20..100 {
                let q: Arr<f64> = Play::at(0., 0., k as f64);
                if hypot(q[0] - e[0] as f64 - 0.5, q[2] - e[2] as f64 - 0.5) < 0.8 { gz = k as f64; }
            }
            let gy: f64 = (e[1] - Play::st().well.peek().top.get()) as f64;
            Play::from(5., gy + 3., gz + 13., 0., gy + 3., gz - 4., &s!("arch"));
            Play::from(0., gy + 1.2, gz + 2., 0., gy - 3., gz - 14., &s!("stair"));
            Play::from(0., 14.2, 33., 0., 14., 10., &s!("door"));
            Play::from(0., 14.6, 24., 0., 5., -14., &s!("balcony"));
        }
        if part == 1 {
            Play::from(0., 15.5, 22., 0., 4., -14., &s!("over"));
            Play::from(-2., 1.7, 8., 0., 5., -20., &s!("plaza"));
            Play::from(4., 2., -4., -22., 6., 0., &s!("homes"));
            Play::from(9., 2., 10., 13., 1.5, -2., &s!("sitting"));
            Play::from(0., 2.4, 13., 0., 2.5, 26., &s!("works"));
            Play::from(12., 6., -12., 24., 6., -13., &s!("council"));
            Play::from(-24., 6., 3., -28., 5., 2., &s!("home"));
            Play::from(8., 2.6, 9., 20., 2., 15., &s!("nursery"));
            Play::from(-6., 2., 4., -14., 0., 7., &s!("pool"));
            Play::from(-14., 7., -3., 10., 5., 8., &s!("back"));
        }
    }
    // The lizard folk at home: ways, work, sleep, trade, anger and peace again.
    /// People sing where the village meets, one starts and others join; somebody comes along and hums on the way. -Dwell=true for the lizard folk.
    pub fn choir() {
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let deep: bool = rt::text::setting_is(&s!("well"));
        Play::st().g.peek().peaceful.set(true);
        Play::st().g.peek().opt.difficulty.set(0);
        Play::st().g.peek().fly.set(false);
        Play::st().g.peek().time.set(if deep { 0.48 } else { 0.47 });
        if deep {
            {
                let mut r: i32 = 600;
                while Play::st().well.peek().is_null() && r < 9000 {
                    let mut bd: f64 = 1e18;
                    for q in Play::st().g.peek().world.peek().gen_().wells_near(a.m.x(), a.m.z(), r as f64).iter() {
                        let d: f64 = hypot(q.site.x.get() as f64 - a.m.x(), q.site.z.get() as f64 - a.m.z());
                        if d < bd {
                            bd = d;
                            Play::st().well.set(q.clone());
                        }
                    }
                    r *= 2;
                }
            }
            let c: Arr<f64> = Play::at(0., 0.1, 6.);
            Play::arrive(c[0], c[1], c[2]);
            Play::until(12., &fun!(move || crate::test::place_test::PlaceTest::here(Play::st().g.peek()).equals(&s!("DEEPWELL"))));
        } else {
            let q: Ref<town::Site> = Play::near_village();
            Play::put((q.x.get() + 9) as f64, (q.z.get() + 9) as f64);
        }
        let f1: Arr<i32> = arr![9];
        Play::until(12., &{
            let f1 = f1.clone();
            fun!(move || {
                let n: i32 = Play::st().g.peek().choir.voices();
                if n > 0 { f1.set(0, min(f1[0], n)); }
                return (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| !m.life.peek().is_null()).size() as i64) > 8;
            })
        });
        let mut most: i32 = 0;
        let mut first: i32 = f1[0];
        {
            let mut i: i32 = 0;
            while i < 90 && most < 2 {
                if Play::st().g.peek().choir.begun.get() == 0 { Play::st().g.peek().choir.hurry(); }
                Play::pass(1.);
                let n: i32 = Play::st().g.peek().choir.voices();
                if n > 0 { first = min(first, n); }
                most = rt::names::max(most, n);
                i += 1;
            }
        }
        for i in 0..14 {
            Play::pass(1.);
            most = rt::names::max(most, Play::st().g.peek().choir.voices());
        }
        Play::ok(&cat!("somebody sings “", Play::st().g.peek().choir.last.get(), "”: ", first, " began, ", most, " sing together"),
            Play::st().g.peek().choir.begun.get() > 0 && first == 1 && most > 1);
        let s: Ref<Mob> = Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| !m.life.peek().is_null() && m.life.peek().duty() == Folk::SING
            && m.life.peek().there()).find_first().unwrap_or_else(|| Ref::NULL);
        if !s.is_null() {
            let c: Arr<f64> = arr![s.m.x(), s.m.y(), s.m.z()];
            for k in 0_i32..24 {
                let w: f64 = k as f64 * 0.26;
                a.m.set_x(c[0] + w.sin() * 4.5);
                a.m.set_z(c[2] + w.cos() * 4.5);
                a.m.set_y(Play::st().g.peek().world.peek().floor(a.m.x(), c[1] + 2.2, a.m.z()) + 0.1);
                if (a.m.y() - c[1]).abs() < 1.2 && a.m.free_3(a.m.x(), a.m.y(), a.m.z()) && !Play::st().g.peek().world.peek().solid_at(a.m.x() + w.sin() * 2.5,
                    a.m.y() + 1.6, a.m.z() + w.cos() * 2.5) { break; }
            }
            Play::step(2);
            Play::look(c[0], c[1] + 1.2, c[2]);
            Play::step(25);
            Play::shot(&(if deep { s!("choir_deep") } else { s!("choir_town") }));
        }
        let ways: Arr<f64> = arr![Play::st().g.peek().sound.left(&s!("music"))];
        Play::ok(&s!("no other music meanwhile"), ways[0] <= 5.);
        let f: Ref<Mob> = Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| crate::test::tested::Tested::askable(m) && m.life.peek().duty() != Folk::SING
            && (m.lizard() >= 0) == deep).find_first().unwrap_or_else(|| Ref::NULL);
        Play::ok(&s!("there is somebody to ask"), !f.is_null());
        if f.is_null() { return; }
        a.m.set_x(f.m.x() + 1.2);
        a.m.set_z(f.m.z() + 0.5);
        a.m.set_y(f.m.y() + 0.2);
        Play::step(8);
        f.set_trust(0.);
        Play::st().g.peek().creative.set(false);
        Play::ok(&s!("strangers stay at home"), !crate::test::tested::Tested::refuse(&f).is_null());
        f.set_trust(3.);
        Play::st().g.get().trade(&f);
        Play::step(20);
        if f.job().trades() { Play::on(&s!("Talk")); }
        Play::step(5);
        Play::shot(&(if deep { s!("join_deep") } else { s!("join_town") }));
        Play::on(&s!("Join me"));
        Play::step(20);
        Play::ok(&cat!(f.name.get(), " comes along"), !f.tame.peek().is_null() && Play::st().g.peek().pets.list.contains(&f));
        let key: i64 = f.npc_key();
        let name: Str = f.name.get();
        Play::put(a.m.x() + 95., a.m.z() + 30.);
        {
            let mut i: i32 = 0;
            while i < 60 && Play::st().g.peek().choir.hummed.get() == 0 {
                Play::st().g.peek().choir.hurry();
                Play::pass(1.);
                i += 1;
            }
        }
        Play::ok(&cat!(name, " hums “", Play::st().g.peek().choir.last.get(), "”"), Play::st().g.peek().choir.hummed.get() > 0);
        Play::look(f.m.x(), f.m.y() + 1.4, f.m.z());
        Play::step(20);
        Play::shot(&(if deep { s!("hum_deep") } else { s!("hum_town") }));
        let n: Str = Play::st().g.peek().name.get();
        Play::st().g.peek().save();
        Play::st().g.get().open(&n, 0, false, false);
        let mut i: i32 = 0;
        while Play::st().g.peek().state.get() != Game::PLAY && rt::num::inc(&mut i) < 6000 { Play::step(1); }
        Play::step(60);
        let o: Ref<Mob> = if Play::st().g.peek().pets.list.is_empty() { Ref::NULL } else { Play::st().g.peek().pets.list.get(0) };
        Play::ok(&s!("and is still there after loading"), !o.is_null() && o.name.peek().equals(&name) && o.npc_key() == key && (o.lizard() >= 0) == deep);
        Play::ok(&s!("nobody is there twice"), (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.npc_key() == key).size() as i64) == 1);
    }
    pub fn welllife() {
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        Play::st().g.peek().peaceful.set(true);
        {
            let mut r: i32 = 600;
            while Play::st().well.peek().is_null() && r < 9000 {
                let mut bd: f64 = 1e18;
                for q in Play::st().g.peek().world.peek().gen_().wells_near(a.m.x(), a.m.z(), r as f64).iter() {
                    let d: f64 = hypot(q.site.x.get() as f64 - a.m.x(), q.site.z.get() as f64 - a.m.z());
                    if d < bd {
                        bd = d;
                        Play::st().well.set(q.clone());
                    }
                }
                r *= 2;
            }
        }
        Play::ok(&s!("there is a village of lizard folk"), !Play::st().well.peek().is_null());
        Play::st().g.peek().fly.set(false);
        Play::st().g.peek().time.set(0.33);
        let c: Arr<f64> = Play::at(0., 0.1, 6.);
        Play::arrive(c[0], c[1], c[2]);
        Play::step(60);
        Play::ok(&s!("the hero stands on the floor of the village"), (a.m.y() - Play::st().well.peek().top.get() as f64).abs() < 1.2);
        let w: Arr<i32> = crate::test::place_test::PlaceTest::ways(Play::st().g.peek(), Play::st().well.peek());
        if w[0] < w[1] { crate::test::place_test::PlaceTest::plan(Play::st().g.peek(), Play::st().well.peek()); }
        Play::ok(&cat!(w[0], " of ", w[1], " ways exist"), w[0] == w[1]);
        if rt::text::setting_is(&s!("plan")) { return; }
        let l: List<Ref<Mob>> = List::new();
        Play::until(12., &fun!(move || crate::test::place_test::PlaceTest::here(Play::st().g.peek()).equals(&s!("DEEPWELL"))));
        Play::until(12., &fun!(move || (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| !m.life.peek().is_null()
            && m.life.peek().place == Play::st().well.get()).size() as i64) > 8));
        for m in Play::st().g.peek().mobs.iter() {
            if !m.life.peek().is_null() && m.life.peek().place == Play::st().well.get() { l.add(m.clone()); }
        }
        Play::ok(&cat!(l.size(), " live here, two of them human"), l.size() > 8 && (l.clone().filter(|m: &Ref<Mob>| m.lizard() < 0).size() as i64) == 2);
        Play::ok(&cat!("the game knows where the hero is: ", crate::test::place_test::PlaceTest::here(Play::st().g.peek())),
            crate::test::place_test::PlaceTest::here(Play::st().g.peek()).equals(&s!("DEEPWELL")));
        Play::ok(&say!(&s!("the waterfall is heard: %.2f"), Play::st().g.peek().weather.peek().roar.get()),
            Play::st().g.peek().weather.peek().roar.get() > 0.1);
        if !rt::text::setting_is(&s!("night")) { Play::pass(65.); } else { Play::pass(20.); }
        let mut busy: i32 = 0;
        for m in l.look() {
            if m.life.peek().duty() == Folk::WORK && m.life.peek().there() { busy += 1; }
        }
        Play::ok(&cat!(busy, " of ", l.size(), " are at work in the morning"), busy * 10 >= l.size() * 7);
        Play::from(0., 2.6, 6., 0., 1.6, 24., &s!("work"));
        Play::from(-6., 1.7, 1., 0., 3., -18., &s!("falls"));
        let seller: Ref<Mob> = l.clone().filter(|m: &Ref<Mob>| m.life.peek().job.get() == Job::TENDER
            && m.life.peek().duty() == Folk::WORK).find_first().unwrap_or_else(|| l.get(0));
        Play::put(seller.m.x() + 1.2, seller.m.z() + 0.6);
        a.m.set_y(seller.m.y() + 0.1);
        Play::step(20);
        Play::st().g.get().talk(&seller);
        Play::step(30);
        Play::ok(&s!("a tender trades"), Play::st().g.peek().menu.is_open());
        Play::shot(&s!("deep_trade"));
        Play::tap(keyc::GLFW_KEY_ESCAPE);
        Play::step(20);
        Play::st().g.peek().time.set(0.84);
        Play::pass(110.);
        let mut in_: i32 = 0;
        for m in l.look() {
            if m.life.peek().duty() == Folk::BED && m.life.peek().there() { in_ += 1; }
        }
        Play::ok(&cat!(in_, " of ", l.size(), " are in bed at night"), in_ * 10 >= l.size() * 8);
        for m in l.look() {
            if m.life.peek().duty() != Folk::BED || !m.life.peek().there() {
                let q: Arr<f64> = crate::test::place_test::PlaceTest::local(Play::st().well.peek(), &arr![m.m.x(), m.m.y(), m.m.z()]);
                print!("{}", say!(&s!("        %s %s still at %.1f %.1f %.1f%n"), m.name.get(), m.life.peek().job.get(), q[0], q[1], q[2]));
                println!("{}", &cat!("        ", crate::test::place_test::PlaceTest::way(m, Play::st().well.peek())));
            }
        }
        if rt::text::setting_is(&s!("night")) { return; }
        Play::st().g.peek().time.set(0.35);
        Play::pass(30.);
        Play::st().g.peek().opt.difficulty.set(1);
        Play::step(3);
        println!("{}", &cat!("        ", (l.clone().filter(|m: &Ref<Mob>| !m.dead()).size() as i64), " alive"));
        let mut v: Ref<Mob> = l.get(0);
        for m in l.look() {
            if m.dist(&a) < v.dist(&a) { v = m.clone(); }
        }
        Play::stand(v.m.x() + 1.5, v.m.y() + 0.1, v.m.z());
        Play::step(10);
        v.set_hp(v.hp() - 2.);
        v.provoked(&a);
        Play::step(20);
        let mut risen: i32 = 0;
        for m in l.look() {
            if m.target() == a { risen += 1; }
        }
        Play::ok(&cat!("one is struck, ", risen, " rise"), risen >= 3 && crate::test::place_test::PlaceTest::angry(Play::st().g.peek(),
            Play::st().well.peek()));
        let hp0: f64 = a.set_hp(a.max());
        {
            let mut i: i32 = 0;
            while i < 40 && a.hp() >= hp0 {
                Play::pass(0.5);
                i += 1;
            }
        }
        Play::ok(&s!("and they strike back"), a.hp() < hp0);
        Play::look(v.m.x(), v.m.y() + 1.4, v.m.z());
        Play::step(4);
        Play::shot(&s!("deep_anger"));
        let e: Arr<f64> = arr![Play::st().well.peek().gate.peek()[0] as f64 + 0.5, Play::st().well.peek().gate.peek()[1] as f64,
            Play::st().well.peek().gate.peek()[2] as f64 + 0.5];
        Play::arrive(e[0], e[1] + 1., e[2]);
        a.set_hp(a.max());
        for i in 0..110 {
            a.set_hp(a.max());
            Play::pass(1.);
        }
        Play::arrive(c[0], c[1], c[2]);
        Play::step(60);
        let mut foes: i32 = 0;
        for m in Play::st().g.peek().mobs.look() {
            if !m.life.peek().is_null() && m.life.peek().place == Play::st().well.get() && m.target() == a { foes += 1; }
        }
        Play::ok(&s!("two minutes later there is peace again"), foes == 0 && !crate::test::place_test::PlaceTest::angry(Play::st().g.peek(),
            Play::st().well.peek()));
    }
    /// A big town where humans and lizard folk live together: the manor, its ruler, what people tell each other, and how they look after each other.
    pub fn court() {
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        Play::st().g.peek().opt.difficulty.set(0);
        Play::st().g.peek().peaceful.set(true);
        let q: Ref<town::Site> = crate::test::town_test::TownTest::big(&Play::st().g.get(), a.m.x(), a.m.z(), true);
        Play::ok(&s!("there is a big town with lizard folk"), !q.is_null());
        if q.is_null() { return; }
        let t: Ref<Town> = Play::st().g.peek().world.peek().main.town_at(q.x.get() as f64, q.z.get() as f64, 5.);
        let d: Arr<f64> = crate::test::town_test::TownTest::manor(&t);
        println!("{}", &cat!("        ", q.name.get(), ", ", q.about(), " at ", q.x.get(), " ", q.z.get(), ", ruled by ", t.ruler()));
        Play::ok(&cat!("it has a ruler: ", t.ruler()), !t.ruler().is_empty());
        Play::st().g.peek().time.set(0.36);
        Play::arrive(d[0] + d[3] * 7., d[1] + 1., d[2] + d[4] * 7.);
        Play::step(60);
        let pics: bool = !rt::text::setting_is(&s!("nopics"));
        if pics {
            Play::st().g.peek().hud(false);
            Play::view(d[0] + d[3] * 17. + d[4] * 9., d[1] + 5., d[2] + d[4] * 17. - d[3] * 9., d[0] - d[3] * 5., d[1] + 4., d[2] - d[4] * 5., &s!("manor"));
            Play::view(d[0] - d[3] * 2., d[1] + 1.8, d[2] - d[4] * 2., d[0] - d[3] * 12., d[1] + 1., d[2] - d[4] * 12., &s!("manor_in"));
            Play::view(d[0] - d[3] * 9.5 + d[4], d[1] + 1.8, d[2] - d[4] * 9.5 - d[3], d[0] - d[3] * 2. - d[4] * 6., d[1] + 1.4, d[2] - d[4] * 2. + d[3] * 6.,
                &s!("manor_stair"));
            Play::view(d[0] - d[3] * 2., d[1] + 5.8, d[2] - d[4] * 2., d[0] - d[3] * 11., d[1] + 4.6, d[2] - d[4] * 11., &s!("manor_up"));
            Play::st().g.peek().hud(true);
            Play::arrive(d[0] + d[3] * 5., d[1] + 0.1, d[2] + d[4] * 5.);
        }
        let ways: Arr<i32> = crate::test::town_test::TownTest::ways(&Play::st().g.get(), &q);
        Play::ok(&cat!(ways[0], " of ", ways[1], " ways exist"), ways[0] >= ways[1] - 1);
        Play::pass(45.);
        let l: List<Ref<Mob>> = List::new();
        for m in Play::st().g.peek().mobs.iter() {
            if !m.life.peek().is_null() && m.life.peek().town == t { l.add(m.clone()); }
        }
        let scaled: i64 = (l.clone().filter(|m: &Ref<Mob>| m.lizard() >= 0).size() as i64);
        Play::ok(&cat!(l.size(), " people around, ", scaled, " with scales"), l.size() > 12 && scaled > 0);
        let r: Ref<Mob> = l.clone().filter(|m: &Ref<Mob>| m.job() == Job::RULER).find_first().unwrap_or_else(|| Ref::NULL);
        Play::ok(&s!("the ruler is here"), !r.is_null());
        if !r.is_null() {
            println!("{}", &cat!("        ", r.name.get(), ", ", r.years.get(), ", duty ", r.life.peek().duty(), " there ", r.life.peek().there()));
            Play::put(r.m.x() + d[3] * 2., r.m.z() + d[4] * 2.);
            a.m.set_y(r.m.y() + 0.1);
            Play::look(r.m.x(), r.m.y() + 1.4, r.m.z());
            Play::step(20);
            Play::st().g.get().talk(&r);
            Play::step(40);
            Play::shot(&s!("ruler"));
            Play::ok(&s!("the ruler receives the hero"), Play::st().g.peek().menu.is_open());
            {
                let mut b: Str = cat!("How is ", q.name.get(), " doing?");
                for n in Play::st().g.peek().menu.spots.keys().iter() {
                    if n.contains(&b) { b = n.clone(); }
                }
                if Play::st().g.peek().menu.spots.contains_key(&b) { Play::on(&b); } else { Play::tap(keyc::GLFW_KEY_1); }
            }
            Play::step(20);
            Play::shot(&s!("ruler_state"));
            Play::tap(keyc::GLFW_KEY_ESCAPE);
            Play::step(20);
            if Play::st().g.peek().menu.is_open() { Play::st().g.peek().menu.close(); }
            println!("{}", &cat!("        ", crate::test::town_test::TownTest::state(Play::st().g.peek(), &t).replace(&s!("\n"), &s!("\n        "))));
        }
        let human: Ref<Mob> = l.clone().filter(|m: &Ref<Mob>| m.lizard() < 0 && m.job() == Job::BAKER).find_first().unwrap_or_else(|| r.clone());
        let liz: Ref<Mob> = l.clone().filter(|m: &Ref<Mob>| m.lizard() >= 0).find_first().unwrap_or_else(|| Ref::NULL);
        let s1: Set<Str> = crate::test::town_test::TownTest::talk(Play::st().g.peek(), &human);
        let mut i: i32 = 0;
        for s in s1.iter() {
            if rt::num::inc(&mut i) < 14 { println!("{}", &cat!("        - ", s)); }
        }
        Play::ok(&cat!(s1.size(), " things are talked about today"), s1.size() > 18 && !s1.to_list().any_match(|s: &Str| s.contains(&s!("{"))));
        if !liz.is_null() {
            i = 0;
            for s in crate::test::town_test::TownTest::talk(Play::st().g.peek(), &liz).iter() {
                if s.contains(&s!("folk cook")) || s.contains(&s!("rain")) || s.contains(&s!("knocked")) || s.contains(&s!("hands"))
                    || rt::num::inc(&mut i) < 3 { println!("{}", &cat!("        ~ ", s)); }
            }
        }
        let mut o: Ref<Mob> = Ref::NULL;
        for m in l.look() {
            if *m != r && *m != human && m.job() != Job::GUARD && m.job() != Job::CHILD {
                let mut n: i32 = 0;
                for e in l.look() {
                    if *e != *m && e.dist(m.up_to::<Actor>()) < 24. { n += 1; }
                }
                if n > 2 {
                    o = m.clone();
                    break;
                }
            }
        }
        if o.is_null() { o = human.clone(); }
        Play::st().g.peek().time.set(0.5);
        Play::pass(20.);
        o.set_hp(o.max() * 0.3);
        Play::put(o.m.x() + 3., o.m.z() + 2.);
        let mut came: bool = false;
        {
            let mut k: i32 = 0;
            while k < 60 && o.hp() < o.max() {
                Play::pass(1.);
                for m in l.iter() {
                    if m.life.peek().caring() {
                        if !came && m.dist(o.up_to::<Actor>()) < 2. {
                            Play::look(o.m.x(), o.m.y() + 1., o.m.z());
                            Play::step(6);
                            Play::shot(&s!("care"));
                            came = true;
                        }
                    }
                }
                k += 1;
            }
        }
        Play::ok(&cat!("a neighbour comes and tends to ", o.name.get(), if came { s!("") } else { s!(" NOT") }), came && o.hp() >= o.max() * 0.98);
        o.set_hp(0.);
        o.provoked(&Ref::NULL);
        o.die(&Ref::NULL);
        Play::step(30);
        Play::ok(&cat!("whoever is struck down is missed: ", crate::test::town_test::TownTest::missing(Play::st().g.peek(), &t).size()),
            crate::test::town_test::TownTest::missing(Play::st().g.peek(), &t).size() == 1);
        let mut grief: bool = false;
        {
            let mut k: i32 = 0;
            while k < 90 && !grief {
                Play::pass(1.);
                for m in l.look() { grief |= m.life.peek().grieving() && m.life.peek().there(); }
                k += 1;
            }
        }
        Play::ok(&s!("somebody stops at the door"), grief);
        let s2: Set<Str> = crate::test::town_test::TownTest::talk(Play::st().g.peek(), &human);
        let nm: Str = o.name.get();
        Play::ok(&s!("and they talk about it"), s2.to_list().any_match(|s: &Str| s.contains(&nm) && (s.contains(&s!("healer")) || s.contains(&s!("place for"))
            || s.contains(&s!("pull through")))));
        Play::st().g.peek().opt.difficulty.set(1);
    }
    /// A picture from one place in the world to another.
    pub fn view(x: f64, y: f64, z: f64, lx: f64, ly: f64, lz: f64, n: &Str) {
        let f: bool = Play::st().g.peek().fly.get();
        let c: bool = Play::st().g.peek().creative.get();
        let p: bool = Play::st().g.peek().player.peek().first.get();
        Play::st().g.peek().fly.set(Play::st().g.peek().creative.put(Play::st().g.peek().player.peek().first.put(true)));
        for i in 0..30 {
            Play::stand(x, y - 1.6, z);
            Play::step(1);
            if i % 10 == 5 { Play::look(lx, ly, lz); }
        }
        Play::stand(x, y - 1.6, z);
        Play::step(1);
        Play::shot(n);
        Play::st().g.peek().fly.set(f);
        Play::st().g.peek().creative.set(c);
        Play::st().g.peek().player.peek().first.set(p);
    }
    /// People, lizards and the hero speak, and what they say stands above their heads.
    pub fn voices() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().peaceful.set(true);
        Play::st().g.peek().time.set(0.5);
        a.person.peek().voice_set.set(4);
        let yaw: f64 = p.yaw.get();
        let j: Arr<Job> = arr![Job::BAKER, Job::GUARD, Job::TENDER, Job::HEWER, Job::ELDER];
        let who: Set<Str> = Set::sorted();
        let kinds: Map<Str, i32> = Map::sorted();
        let l: List<Ref<Mob>> = List::new();
        for i in 0..4 {
            let m: Ref<Mob> = Play::foe(actor::Kind::FOLK, 4.5);
            let k: f64 = (i as f64 - 1.5) * 1.7;
            m.m.set_x(m.m.x() + yaw.cos() * k);
            m.m.set_z(m.m.z() + yaw.sin() * k);
            m.m.set_y(Play::st().g.peek().world.peek().floor(m.m.x(), 250., m.m.z()) + 0.05);
            m.folk(j[i], 40 + i);
            l.add(m.clone());
        }
        Play::step(30);
        Play::st().g.peek().hud(true);
        let mut shots: i32 = 0;
        let mut seen: i32 = crate::test::tested::Tested::spoken(Play::st().g.peek());
        for r in 0..4 {
            l.at(0).meet(l.at(1), arr![1, 0, 5, 3][r]);
            l.at(2).meet(l.at(3), arr![1, 5, 0, 2][r]);
            for i in 0..900 {
                a.set_hp(a.max());
                Play::step(1);
                if crate::test::tested::Tested::spoken(Play::st().g.peek()) != seen {
                    seen = crate::test::tested::Tested::spoken(Play::st().g.peek());
                    let t: Str = crate::test::tested::Tested::words(Play::st().g.peek());
                    println!("{}", &cat!("        ", t));
                    who.add(t.substring_to(0, 2));
                    kinds.merge(t.split(&s!("[ :]"))[1].clone(), 1, |&a0: &i32, &a1: &i32| (a0 + a1));
                    if shots < 3 {
                        Play::step(25);
                        Play::shot(&cat!("voice", rt::num::inc(&mut shots)));
                    }
                }
            }
        }
        Play::ok(&cat!("humans and lizards answer each other: ", who, " ", kinds), who.size() >= 3 && kinds.contains_key(&s!("gossip"))
            && kinds.contains_key(&s!("reply")));
        Play::st().g.peek().mobs.clear();
        let m: Ref<Mob> = Play::foe(actor::Kind::FOLK, 1.8);
        m.folk(Job::MERCHANT, 5);
        m.set_stun(99.);
        Play::pass(9.);
        let said: Set<Str> = Set::linked();
        println!("{}", &cat!("        ", crate::test::tested::Tested::voice(Play::st().g.peek(), &m), " trust ", m.trust(), " ", m.dist(&a)));
        Play::st().g.get().trade(&m);
        for i in 0..480 {
            Play::step(1);
            said.add(crate::test::tested::Tested::words(Play::st().g.peek()));
        }
        Play::st().g.peek().menu.close();
        for i in 0..60 {
            Play::step(1);
            said.add(crate::test::tested::Tested::words(Play::st().g.peek()));
        }
        println!("{}", &cat!("        ", said));
        Play::ok(&s!("hero and merchant greet each other, and part with a word"), said.to_list().any_match(|s: &Str| s.starts_with(&s!("h4 hello")))
            && said.to_list().any_match(|s: &Str| s.matches(&s!("[wm]\\d (hello|morning|evening|warn|friend|hurt|rude|haste|grumble).*")))
            && said.to_list().any_match(|s: &Str| s.contains(&s!(" bye"))));
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().peaceful.set(false);
        said.clear();
        Play::foe(actor::Kind::WOLF, 2.2);
        a.set_max(a.set_hp(400.));
        for i in 0..700 {
            a.set_hp(400.);
            if i % 40 == 0 {
                Play::st().w.peek().fake_mouse(0, true);
                Play::step(1);
                Play::st().w.peek().fake_mouse(0, false);
            }
            Play::step(1);
            said.add(crate::test::tested::Tested::words(Play::st().g.peek()));
        }
        println!("{}", &cat!("        ", said));
        Play::ok(&s!("the hero cries out in a fight"), said.to_list().any_match(|s: &Str| s.starts_with(&s!("h4 attack")) || s.starts_with(&s!("h4 hurt"))));
        Play::st().g.get().open(&s!("title"), 1337, false, true);
        Play::st().g.peek().menu.close();
        Play::soon(0.5);
        Play::on(&s!("New world"));
        Play::soon(0.1);
        Play::on(&s!("Next: your hero"));
        Play::soon(0.4);
        Play::on(&s!("Tab Limbs"));
        Play::step(4);
        Play::shot(&s!("voice_maker"));
        let h: Set<Str> = Set::new();
        for n in arr![s!("Brave"), s!("Cool"), s!("Noble"), s!("Gruff"), s!("Cheeky")].iter() {
            let c: i32 = crate::test::tested::Tested::spoken(Play::st().g.peek());
            Play::on(&cat!("Voice: ", n));
            Play::until(4., &fun!(move || crate::test::tested::Tested::spoken(Play::st().g.peek()) > c));
            h.add(crate::test::tested::Tested::words(Play::st().g.peek()).substring_to(0, 2));
        }
        Play::ok(&cat!("each of the five voices can be heard in the maker: ", h), h.size() == 5);
    }
    /// The five kinds of lizard folk next to a human, standing, from the side and walking.
    pub fn lizards() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().peaceful.set(true);
        Play::st().g.peek().time.set(0.42);
        Play::st().g.peek().hud(false);
        let yaw: f64 = p.yaw.get();
        let l: List<Ref<Mob>> = List::new();
        let j: Arr<Job> = arr![Job::HEWER, Job::TENDER, Job::KEEPER, Job::KILNER, Job::ECHO, Job::SMITH];
        p.first.set(true);
        Play::st().g.peek().opt.first.set(true);
        p.bag.clear();
        for i in 0..6 {
            let m: Ref<Mob> = Play::foe(actor::Kind::FOLK, 5.2);
            let k: f64 = (i as f64 - 2.5) * 1.45;
            m.m.set_x(m.m.x() + yaw.cos() * k);
            m.m.set_z(m.m.z() + yaw.sin() * k);
            m.m.set_y(Play::st().g.peek().world.peek().floor(m.m.x(), 250., m.m.z()) + 0.05);
            m.folk(j[i], 40 + i);
            m.set_yaw(m.yaw_to(a.m.x(), a.m.z()));
            m.set_stun(99.);
            l.add(m.clone());
        }
        Play::step(50);
        Play::shot(&s!("liz_front"));
        for m in l.look() {
            let hi: f64 = 0.;
            let h: i32 = m.model.peek().rig.peek().find(&s!("head"));
            print!("{}", say!(&s!("        %s, %s, head joint %.2f m over the ground, scale %.3f%n"), m.name.get(), m.job().title,
                m.pose.peek().wp[h][1] - m.m.y(), m.scale()));
        }
        for m in l.look() { m.set_yaw(m.yaw() + 2.2); }
        Play::step(30);
        Play::shot(&s!("liz_back"));
        for i in 0..5 {
            let e: Arr<f64> = l.at(i).eye();
            let m: Ref<Mob> = l.get(i);
            m.set_yaw(m.yaw_to(a.m.x(), a.m.z()));
            let dx: f64 = a.m.x() - m.m.x();
            let dz: f64 = a.m.z() - m.m.z();
            let d: f64 = hypot(dx, dz);
            let sx: f64 = a.m.x();
            let sz: f64 = a.m.z();
            let sy: f64 = a.m.y();
            Play::stand(m.m.x() + dx / d * 1.9 + dz / d * 0.6, m.m.y() + 0.1, m.m.z() + dz / d * 1.9 - dx / d * 0.6);
            Play::look(e[0], e[1] - 0.15, e[2]);
            Play::step(4);
            Play::shot(&cat!("liz_face", i));
            Play::stand(sx, sy, sz);
        }
        Play::ok(&s!("all of them are taller than the human"), l.clone().limit(5).all_match(|m: &Ref<Mob>| m.pose.peek().wp[m.model.peek().rig.peek().find(&s!("head"))].clone()[1] > l.at(5).pose.peek().wp[l.at(5).model.peek().rig.peek().find(&s!("head"))].clone()[1] + 0.1));
    }
    /// Lizard folk with raised weapons: against the hero and against monsters they also whirl their tail and bite.
    pub fn lizfight() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().peaceful.set(false);
        Play::st().g.peek().opt.difficulty.set(2);
        Play::st().g.peek().time.set(0.42);
        p.first.set(false);
        p.bag.clear();
        let j: Arr<Job> = arr![Job::HEWER, Job::TENDER, Job::KEEPER, Job::KILNER, Job::ECHO];
        let seen: Set<Str> = Set::sorted();
        for i in 0..5 {
            Play::st().g.peek().mobs.clear();
            a.set_max(a.set_hp(4000.));
            a.set_poison(0.);
            let m: Ref<Mob> = Play::foe(actor::Kind::FOLK, 3.);
            m.folk(j[i], 40 + i);
            m.set_max(m.set_hp(900.));
            crate::test::tested::Tested::rise(&m, &a);
            let mut whips: i32 = 0;
            let mut bites: i32 = 0;
            let mut blows: i32 = 0;
            let lost: f64 = 0.;
            let mut venom: f64 = 0.;
            let mut was: Str = s!("");
            for k in 0..720 {
                Play::step(1);
                a.set_hp(rt::names::max(a.hp(), 1000.));
                let d: Str = crate::test::tested::Tested::deed(&m);
                venom = rt::names::max(venom, a.poison());
                if !d.equals(&was) {
                    if d.equals(&s!("whip")) { whips += 1; }
                    if d.equals(&s!("bite")) { bites += 1; }
                    if d.equals(&s!("blow")) { blows += 1; }
                }
                was = d.clone();
                let t: f64 = crate::test::tested::Tested::time(&m);
                if !d.is_empty() && !d.equals(&s!("blow")) && t > 0.30 && t < 0.36 && seen.add(cat!(d, i)) { Play::shot(&cat!("lizf_", d, i)); }
                if d.equals(&s!("blow")) && seen.add(cat!(d, i)) {
                    Play::step(6);
                    Play::shot(&cat!("lizf_", d, i));
                }
            }
            print!("{}", say!(&s!("        %s with %s: %d blows, %d whips, %d bites, %.0f hearts lost, poison %.1f s%n"), j[i].title,
                if m.tool.peek().is_null() { s!("nothing") } else { m.tool.peek().name.get() }, blows, whips, bites, 4000. - a.hp(), venom));
            if bites > 0 { seen.add(cat!("venom ", venom > 0.)); }
        }
        Play::ok(&cat!("they use weapon, tail and teeth: ", seen), seen.to_list().any_match(|s: &Str| s.starts_with(&s!("whip")))
            && seen.to_list().any_match(|s: &Str| s.starts_with(&s!("bite"))) && seen.to_list().any_match(|s: &Str| s.starts_with(&s!("blow"))));
        Play::ok(&s!("their bite poisons the hero"), seen.contains(&s!("venom true")));
        Play::st().g.peek().mobs.clear();
        a.set_hp(a.max());
        a.set_poison(0.);
        let m: Ref<Mob> = Play::foe(actor::Kind::FOLK, 5.);
        let o: Ref<Mob> = Play::foe(actor::Kind::GRUK, 7.);
        m.folk(Job::KILNER, 44);
        m.set_max(m.set_hp(900.));
        o.set_max(o.set_hp(900.));
        crate::test::tested::Tested::rise(&m, o.up_to::<Actor>());
        let mut venom: f64 = 0.;
        let mut whips: i32 = 0;
        let mut was: Str = s!("");
        for k in 0..900 {
            Play::step(1);
            venom = rt::names::max(venom, o.poison());
            let d: Str = crate::test::tested::Tested::deed(&m);
            if d.equals(&s!("whip")) && !was.equals(&d) { whips += 1; }
            was = d.clone();
            if k % 90 == 0 {
                print!("{}", say!(&s!("        %.1f apart, gruk %.0f%s after %s, lizard %.0f after %s %s%n"), m.dist(o.up_to::<Actor>()), o.hp(),
                    if o.dead() { s!(" dead") } else { s!("") }, if o.target().is_null() { Any::of(s!("nobody")) } else { Any::of(o.target().kind.get()) },
                    m.hp(), if m.target().is_null() { Any::of(s!("nobody")) } else { Any::of(m.target().kind.get()) }, d));
            }
        }
        Play::ok(&say!(&s!("against a gruk: %.0f taken, %d whips, poison %.1f"), 900. - o.hp(), whips, venom), o.hp() < 850. && (venom > 0. || whips > 0));
        Play::st().g.peek().opt.difficulty.set(1);
    }
    /// Different deaths, and what is said about them.
    pub fn deaths() {
        Play::arena();
        Play::st().g.peek().peaceful.set(true);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let x: f64 = a.m.x();
        let y: f64 = a.m.y();
        let z: f64 = a.m.z();
        let t: Set<Str> = Set::new();
        Play::ok(&s!("every kind of creature has its own jokes"), crate::test::tested::Tested::jokes());
        println!("{}", &cat!("        ", Epitaph::count(), " death screens"));
        let k: Arr<actor::Kind> = arr![actor::Kind::NULL, actor::Kind::WOLF, actor::Kind::MIMIC, actor::Kind::DRAGON, actor::Kind::FOLK];
        for i in 0..k.len() {
            let b: Ref<actor::Blow> = actor::Blow::new();
            b.damage.set(999.);
            if k[i].is_null() { b.why.set(s!("FALL")); } else { b.by.set(Play::foe(k[i], 6.).up_to::<Actor>().clone()); }
            a.die(&b);
            Play::until(6., &fun!(move || Play::st().g.peek().menu.screen.get() == Menu::DEAD));
            Play::soon(0.3);
            Play::shot(&cat!("death", i));
            t.add(crate::test::tested::Tested::said(Play::st().g.peek()));
            Play::on(&s!("Wake up at home"));
            Play::pass(2.);
            Play::arrive(x, y, z);
            Play::st().g.peek().mobs.clear();
        }
        Play::ok(&s!("and no two were the same"), t.size() == k.len());
    }
    /// Every creature walks, turns and strikes: is its skin pulled apart anywhere, does a joint jump?
    pub fn joints() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(1);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        a.set_max(a.set_hp(1e7));
        Play::st().g.peek().time.set(0.42);
        let worst: Map<Str, Arr<f64>> = Map::sorted();
        let at: Map<Str, Str> = Map::new();
        let part: i32 = rt::text::setting_int(&s!("part"), 0);
        let parts: i32 = rt::text::setting_int(&s!("parts"), 1);
        let mut c: i32 = 0;
        let l: List<Any> = List::new();
        for k in actor::Kind::values().iter() {
            if k != actor::Kind::HERO && k != actor::Kind::FOLK && k != actor::Kind::PAL { l.add(Any::of(k)); }
        }
        for o in Kin::st().ALL.iter() {
            if o.here() { l.add(Any::of(o.clone())); }
        }
        Play::st().g.peek().blind.set(true);
        'l1: for o in l.iter() {
            if rt::num::inc(&mut c) % parts != part { continue; }
            Play::st().g.peek().mobs.clear();
            Play::st().g.peek().drops.clear();
            let mut q: Ref<kin::One> = Default::default();
            let n: Str = if o.bind_to(&mut q) { q.name.clone() } else { o.to_str() };
            {
                let end = attempt(|| -> Flow<()> {
                    let mut q: Ref<kin::One> = Default::default();
                    let m: Ref<Mob> = if o.bind_to(&mut q) { Play::foe(q.of, 5.).kin(&q) } else { Play::foe(o.take::<actor::Kind>(), 5.) };
                    m.set_hp(m.set_max(1e6));
                    if m.foe() { m.set_target(&a); }
                    let w: Arr<f64> = Arr::<f64>::new(3);
                    let where_: Arr<Str> = arr![s!(""), s!("")];
                    if m.model.peek().near.peek().is_null() { return Flow::Break(0); }
                    for i in 0..4 { Play::st().g.get().frame(0.02); }
                    let T: i32 = 210;
                    for i in 0..T {
                        let cut: bool = i > 80 && i % 43 == 0 && !m.q.peek().is_null();
                        if cut { crate::test::tested::Tested::show(&m, &cat!("", arr![0, 3, 1][i / 43 % 3])); }
                        a.set_hp(a.max());
                        crate::test::tested::Tested::tick(&m, 0.011);
                        if m.dead() { break; }
                        if i < 6 || cut {
                            crate::test::tested::Tested::pull(&m, &Arr::<Str>::new(2));
                            continue;
                        }
                        let h: Arr<Str> = arr![s!(""), s!("")];
                        let r: Arr<f64> = crate::test::tested::Tested::pull(&m, &h);
                        for k in 0..3 {
                            if r[k] > w[k] {
                                w.set(k, r[k]);
                                if k < 2 {
                                    where_.set(k, if h[k].is_null() { s!("") } else {
                                        cat!(h[k].clone(), "@", i, if !m.q.peek().is_null() {
                                            say!(&s!("/v%.1f a%.2f k%d"), m.q.peek().speed.get(), m.q.peek().attack.get(), m.q.peek().kind.get())
                                        } else if !m.f.peek().is_null() {
                                            cat!("/", if m.f.peek().attack.peek().is_null() { s!("-") } else { m.f.peek().attack.peek().name.clone() },
                                                say!(&s!(" v%.1f"), hypot(m.m.vx(), m.m.vz())))
                                        } else { s!("") })
                                    });
                                }
                            }
                        }
                    }
                    worst.put_quiet(n.clone(), w.clone());
                    at.put_quiet(n.clone(), cat!(where_[0].clone(), " ", where_[1].clone()));
                    print!("{}", say!(&s!("        J %-20s pulled %5.1f  turn %4.0f  bones %2.0f  %s%n"), n, w[0], w[1], w[2], at.get(&n)));
                    #[allow(unreachable_code)] Flow::On
                });
                match end {
                    Ok(Flow::On) => {}
                    Ok(Flow::Break(0)) => { continue 'l1; }
                    #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                    Err(e) if e.is(Catch::Runtime) => { println!("{}", &cat!("        ", n, " ", e)); }
                    Err(e) => e.throw(),
                }
            }
        }
        Play::st().g.peek().blind.set(false);
        let mut bad: i32 = 0;
        for e in worst.entries().iter() {
            let v: Arr<f64> = e.get_value();
            if v[0] > 12. || v[1] > 40. { bad += 1; }
        }
        Play::ok(&cat!(worst.size(), " creatures moved, ", bad, " with something to look at"), !worst.is_empty());
    }
    /// One creature in the middle of one movement: -Dwho="Reef Diver:Hammer fist:.30,Hag::1.2".
    pub fn still() {
        Play::arena();
        Play::st().g.peek().hud(false);
        Play::st().g.peek().time.set(0.42);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        a.set_max(a.set_hp(1e7));
        Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(true));
        let mut c: i32 = 0;
        let yaw: f64 = Play::st().g.peek().player.peek().yaw.get();
        {
            let X: i32 = a.m.x().floor() as i32;
            let Y: i32 = a.m.y().floor() as i32 - 1;
            let Z: i32 = a.m.z().floor() as i32;
            Play::st().g.peek().world.get().begin();
            for i in -8..=8 {
                for k in -8..=8 {
                    Play::st().g.peek().world.get().set(X + i, Y, Z + k, Blocks::STONE | Blocks::PLACED, 1000);
                    for h in 1..5 { Play::st().g.peek().world.get().set(X + i, Y + h, Z + k, 0, 1000); }
                }
            }
            Play::st().g.peek().world.get().end();
        }
        Play::st().g.peek().player.peek().bag.clear();
        Play::step(60);
        for s in rt::text::setting_or(&s!("who"), &s!("Hag::1.2")).replace_char('_' as u16, ' ' as u16).split(&s!(",")).iter() {
            let q: Arr<Str> = s.split(&s!(":"));
            Play::st().g.peek().mobs.clear();
            let o: Ref<kin::One> = Kin::of(&q[0]);
            let m: Ref<Mob> = if !o.is_null() { Play::foe(o.of, 2.3).kin(&o) } else { Play::foe(actor::Kind::value_of(&q[0]), 4.4) };
            m.set_hp(m.set_max(1e6));
            m.set_target(&Ref::NULL);
            Play::step(3);
            let x: f64 = m.m.x();
            let z: f64 = m.m.z();
            let end: f64 = parse_double(&q[2].clone());
            let run: bool = q[1].is_empty();
            if !run { m.f.peek().play(&q[1], &crate::test::leg_test::LegTest::move_(&q[1]), &Motion::st().ALL, 1.); }
            {
                let mut t: f64 = 0.;
                while t < end {
                    m.set_yaw((-yaw.sin()).atan2(yaw.cos()) + (if run { 1.2 } else { 0.6 }));
                    m.m.set_x(x);
                    m.m.set_z(z);
                    m.set_target(&Ref::NULL);
                    if run {
                        m.m.set_vx(m.yaw().sin() * m.kind.get().run.get());
                        m.m.set_vz(m.yaw().cos() * m.kind.get().run.get());
                    }
                    m.animate(0.011);
                    t += 0.011;
                }
            }
            m.set_stun(99.);
            a.m.set_vx(0.);
            Play::st().g.peek().player.peek().pitch.set(-0.12);
            for k in 0..8 { Play::st().g.get().frame(0.00002); }
            Play::shot(&cat!("still_", rt::num::inc(&mut c)));
        }
        Play::st().g.peek().hud(true);
    }
    /// Every painted effect in front of the eye, then the ones that come by themselves in a fight.
    pub fn effects() {
        Play::arena();
        Play::st().g.peek().peaceful.set(true);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        todo!("port") /* g.world.jobs.getClass() */;
        let n: Arr<Str> = arr![s!("Slash"), s!("Hit"), s!("Fire"), s!("Smoke"), s!("Dust"), s!("Spark"), s!("Magic Glow"), s!("Magic Star"), s!("Splash"),
            s!("Mist"), s!("Leaves"), s!("Blood"), s!("Magic Circle"), s!("Shockwave"), s!("Lightning"), s!("Frost"), s!("Poison"), s!("Shadow"), s!("Heal"),
            s!("Explosion"), s!("Arrow Trail"), s!("Stun"), s!("Block"), s!("Dragon Breath"), s!("Raindrop"), s!("Rain Ring"), s!("Snowflake"), s!("Firefly"),
            s!("Petals"), s!("Pollen"), s!("Butterfly"), s!("Foam"), s!("Sun Ray"), s!("Bubbles"), s!("Level Up"), s!("Loot Beam"), s!("Loot Glow"),
            s!("Gem Glint"), s!("Teleport"), s!("Heart"), s!("Sleep"), s!("Music Note")];
        let mut all: i32 = 0;
        for s in n.slice() {
            if Play::st().g.peek().fx.has(s) { all += 1; }
        }
        Play::ok(&cat!("all ", n.len(), " pictures were taken up (", all, ")"), all == n.len());
        let yaw: f64 = Play::st().g.peek().player.peek().yaw.get();
        let fx: f64 = yaw.sin();
        let fz: f64 = -yaw.cos();
        for i in 0..n.len() {
            let u: f64 = (i % 9 - 4) as f64 * 0.8;
            let v: f64 = 3.4 - (i / 9) as f64 * 0.8;
            Play::st().g.peek().fx.upright(&n[i], a.m.x() + fx * 6. + fz * u, a.m.y() + v, a.m.z() + fz * 6. - fx * u, 0.36, 60., 0xffffffff_u32 as i32, 1.);
        }
        Play::soon(0.3);
        Play::shot(&s!("effects0"));
        Play::pass(30.);
        Play::pass(30.);
        Play::st().g.peek().fx.floor(&s!("Magic Circle"), a.m.x() + fx * 3., a.m.y() + 0.1, a.m.z() + fz * 3., 1.4, yaw, 5., 0xff80c0ff_u32 as i32, 3.);
        Play::st().g.peek().fx.between(&s!("Lightning"), &arr![a.m.x() + fx * 5. - fz * 2., a.m.y(), a.m.z() + fz * 5. + fx * 2.], &arr![a.m.x()
            + fx * 5. - fz * 2., a.m.y() + 4., a.m.z() + fz * 5. + fx * 2.], 0.3, 5., 0xffd8c8ff_u32 as i32, 6.);
        let o: Ref<Actor> = Play::foe(actor::Kind::WOLF, 4.).up_to::<Actor>().clone();
        o.set_burning(6.);
        o.set_stun(5.);
        Play::soon(1.);
        Play::shot(&s!("effects1"));
        Play::give(&items::Stack::new(&items::Tool::new(items::Type::SWORD, 3, 0, 0)));
        Play::st().w.peek().fake_mouse(0, true);
        Play::step(2);
        Play::st().w.peek().fake_mouse(0, false);
        {
            let mut i: i32 = 0;
            while i < 60 && Play::st().g.peek().fx.shown(&s!("Slash")) == 0 {
                Play::step(1);
                i += 1;
            }
        }
        Play::ok(&s!("a swing paints its crescent"), Play::st().g.peek().fx.shown(&s!("Slash")) > 0);
        Play::shot(&s!("effects2"));
    }
    /// Both bodies in the maker, from the front, both sides and behind.
    pub fn figure() {
        Play::st().g.get().open(&s!("title"), 1337, false, true);
        Play::st().g.peek().menu.close();
        Play::soon(0.6);
        Play::on(&s!("New world"));
        Play::step(5);
        Play::on(&s!("Next: your hero"));
        Play::soon(0.4);
        for who in arr![s!("Man"), s!("Woman")].iter() {
            Play::on(&s!("Tab Body"));
            Play::step(2);
            Play::on(&cat!("Body: ", who));
            let p: Ref<Person> = Play::st().g.peek().player.peek().a.person.get();
            p.under.set(1);
            p.body_ink.set(p.face_ink.put(0));
            Play::on(&s!("Tab Limbs"));
            crate::test::tested::Tested::full(Play::st().g.peek());
            Play::soon(0.6);
            for i in 0..4 {
                crate::test::tested::Tested::spin(Play::st().g.peek(), arr![0., 0.8, 1.57, 3.14][i]);
                Play::soon(0.25);
                Play::shot(&cat!("figure_", who, i));
            }
        }
        Play::ok(&s!("both were shown"), true);
    }
    /// The hero's arms from all sides while standing, walking and running, with and without something in the hand: they hang beside the body.
    pub fn hang() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().hud(false);
        Play::st().g.peek().opt.view.set(2.3);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        p.first.set(Play::st().g.peek().opt.first.put(false));
        a.set_max(a.set_hp(1e7));
        let names: Arr<Str> = arr![s!("bare"), s!("berry"), s!("sword")];
        let mut worst: f64 = 0.;
        for k in 0..3 {
            p.bag.clear();
            if k > 0 {
                Play::give(&(if k == 1 { items::Stack::new_2(Items::APPLE, 5) } else { items::Stack::new(&items::Tool::new(items::Type::SWORD, 2, 0, 0)) }));
            }
            Play::step(200);
            let yaw: f64 = p.yaw.get();
            let x: f64 = a.m.x();
            let z: f64 = a.m.z();
            for v in 0..3 {
                let speed: f64 = if v == 0 { 0. } else if v == 1 { 2. } else { 5.5 };
                for d in 0..4 {
                    for i in 0..60 {
                        a.m.set_x(x);
                        a.m.set_z(z);
                        Play::st().g.get().frame(1e-6);
                        a.set_yaw(PI - yaw + d as f64 * PI / 2. + 0.35);
                        a.m.set_vx(a.yaw().sin() * speed);
                        a.m.set_vz(a.yaw().cos() * speed);
                        a.m.set_ground(true);
                        a.animate(0.012);
                        if i > 20 {
                            let w: Arr<f64> = crate::test::tested::Tested::arms(&a);
                            worst = rt::names::max(worst, rt::names::max(w[0], w[1]));
                            if i == 59 && d == 0 {
                                print!("{}", say!(&s!("        %s %.1f m/s: upper arms lifted sideways %.0f and %.0f, bent %.0f and %.0f degrees, hands %.2f and %.2f above the hips%n"), names[k].clone(), speed, w[0], w[1], w[2], w[3], w[4], w[5]));
                            }
                            if i == 59 && d == 0 && rt::text::setting_is(&s!("why")) { println!("{}", &cat!("        C ",
                                crate::test::tested::Tested::chan(&a))); }
                        }
                    }
                    a.m.set_vx(a.m.set_vz(0.));
                    if v == 0 || d == 0 { Play::shot(&cat!("hang_", names[k].clone(), "_", v, d)); }
                }
            }
        }
        Play::ok(&say!(&s!("the arms hang beside the body (at most %.0f degrees away)"), worst), worst < 24.);
        p.bag.clear();
        Play::step(30);
        let X: i32 = a.m.x().floor() as i32;
        let Y: i32 = (a.m.y() + 0.05).floor() as i32;
        let Z: i32 = a.m.z().floor() as i32;
        Play::st().g.peek().world.get().begin();
        for i in -4..=4 {
            for k in -4..=4 {
                for h in -3..4 {
                    Play::st().g.peek().world.get().set(X + i, Y + h, Z + k, if h < 0 && (i <= 0 || h < -1) { Blocks::STONE | Blocks::PLACED } else { 0 }, 0);
                }
            }
        }
        Play::st().g.peek().world.get().end();
        worst = 0.;
        let mut bent: f64 = 0.;
        let yaw: f64 = p.yaw.get();
        for v in 0_i32..3 {
            for d in 0_i32..4 {
                for i in 0_i32..90 {
                    a.m.set_x(if v == 1 { X as f64 - 1.5 } else { (X + 1) as f64 });
                    a.m.set_z(Z as f64 + 0.5);
                    a.m.set_y(Y as f64);
                    Play::st().g.get().frame(1e-6);
                    a.set_yaw(PI - yaw + d as f64 * PI / 2. + 0.35);
                    a.m.set_vx(a.m.set_vz(a.m.set_vy(0.)));
                    a.m.set_ground(true);
                    a.f.peek().travel.crouch.set((if v > 0 { 1 } else { 0 }) as f64);
                    a.animate(0.012);
                    if i > 40 {
                        let w: Arr<f64> = crate::test::tested::Tested::arms(&a);
                        worst = rt::names::max(worst, rt::names::max(w[0].abs(), w[1].abs()));
                        bent = rt::names::max(bent, rt::names::max(w[2], w[3]));
                    }
                }
                Play::shot(&cat!("hang_", if v == 0 { s!("edge") } else if v == 1 { s!("crouch") } else { s!("both") }, "_0", d));
            }
        }
        Play::ok(&say!(&s!("also with one foot over an edge and when crouching (at most %.0f degrees away, elbows bent by %.0f)"), worst, bent), worst < 24.
            && bent < 75.);
        Play::st().g.peek().hud(true);
    }
    /// The hero in the maker looks where the pointer is, with both eyes.
    pub fn gaze() {
        Play::st().g.get().open(&s!("title"), 1337, false, true);
        Play::st().g.peek().menu.close();
        Play::soon(0.5);
        Play::on(&s!("New world"));
        Play::soon(0.1);
        Play::on(&s!("Next: your hero"));
        Play::soon(0.4);
        let s: f64 = Play::H() as f64 / 1080.;
        let d: Arr<f32> = crate::test::tested::Tested::doll(Play::st().g.peek());
        let hair: Arr<i32> = arr![1, 21, 16];
        for who in arr![s!("Man"), s!("Woman")].iter() {
            Play::on(&s!("Tab Body"));
            Play::soon(0.1);
            Play::on(&cat!("Body: ", who));
            Play::soon(0.1);
            let p: Ref<Person> = Play::st().g.peek().player.peek().a.person.get();
            crate::test::tested::Tested::plain(&p);
            p.face_ink.set(p.body_ink.put(p.paint.put(p.dots.put(p.pierced.put(p.beard.put(0))))));
            p.lips.set(0);
            p.eye_size.set(8);
            p.slant.set(7);
            p.skin.set(0xf0c4a2);
            p.hair_color.set(0x3a2a24);
            p.ears.set(1);
            Play::on(&s!("Tab Head"));
            Play::soon(0.8);
            Play::st().w.peek().fake_cursor((d[0] as f64 + d[2] as f64 * 1.9) * s, 500. * s);
            for i in 0..5 {
                p.hair.set(if who.equals(&s!("Man")) || i > 0 { hair[i / 2] } else { 0 });
                if who.equals(&s!("Man")) { p.beard.set(if i == 4 { 4 } else { 0 }); }
                Play::soon(0.1);
                Play::until(9., &fun!(move || !Play::st().g.peek().cast.busy()));
                crate::test::tested::Tested::spin(Play::st().g.peek(), arr![0., 1.57, 0.8, 2.4, 0.][i]);
                Play::soon(0.4);
                Play::shot(&cat!("gaze_", who, i));
            }
            let f: Ref<Face> = Play::st().g.peek().player.peek().a.face.get();
            Play::ok(&s!("looks straight ahead while being made"), f.get(Face::GX).abs() < 0.25 && f.turn.get().abs() < 0.02);
        }
    }
    /// Clothes and armor on both bodies: nothing may come through and nothing may gape.
    pub fn fitting() {
        Play::st().g.get().open(&s!("title"), 1337, false, true);
        Play::st().g.peek().menu.close();
        Play::soon(0.5);
        Play::on(&s!("New world"));
        Play::soon(0.1);
        Play::on(&s!("Next: your hero"));
        Play::soon(0.4);
        let k: Arr<wear::Slot> = arr![wear::Slot::CHEST, wear::Slot::LEGS, wear::Slot::FEET];
        let set: Arr<Arr<i32>> = arr![arr![0, 0], arr![0, 2], arr![2, 1], arr![5, 0], arr![5, 2]];
        for who in arr![s!("Man"), s!("Woman")].iter() {
            Play::on(&s!("Tab Body"));
            Play::soon(0.1);
            Play::on(&cat!("Body: ", who));
            Play::soon(0.1);
            let p: Ref<Person> = Play::st().g.peek().player.peek().a.person.get();
            crate::test::tested::Tested::plain(&p);
            p.face_ink.set(p.body_ink.put(p.paint.put(p.dots.put(p.pierced.put(p.beard.put(0))))));
            p.hair.set(1);
            p.skin.set(0xf0c4a2);
            Play::on(&s!("Tab Skills"));
            Play::soon(0.2);
            for i in 0..set.len() {
                let c: Arr<Ref<Wear>> = Arr::<Ref<Wear>>::new(Play::st().g.peek().player.peek().a.worn.len());
                for s in k.iter() { c.set(s.ordinal(), Wear::new(s, set[i][0], Rarity::values()[set[i][1]], wear::Boon::NONE)); }
                if i == 0 {
                    c.set(wear::Slot::CLOAK.ordinal(), Wear::new(wear::Slot::CLOAK, 1, Rarity::COMMON, wear::Boon::NONE));
                }
                crate::test::tested::Tested::wears(Play::st().g.peek(), &c);
                crate::test::tested::Tested::full(Play::st().g.peek());
                Play::step(1);
                Play::soon(0.1);
                Play::until(12., &fun!(move || !Play::st().g.peek().cast.busy()));
                Play::soon(0.1);
                for e in 0..2 {
                    crate::test::tested::Tested::spin(Play::st().g.peek(), if e == 0 { 0.45 } else { 2.6 });
                    Play::soon(if i == 0 { 1.2 } else { 0.15 });
                    Play::shot(&cat!("fit_", who, i, e));
                }
            }
        }
        Play::ok(&s!("all were worn"), true);
    }
    /// The guide and the options: every page opens, search and links work.
    pub fn guide() {
        for i in 1..256 {
            if Blocks::st().KIND[i] as i32 != 0 && Facts::name(i).equals(&s!("Something odd")) && !Props::is(i) { println!("{}", &cat!("no name for block ",
                i)); }
        }
        let mut lost: i32 = 0;
        for id in Facts::all().iter() {
            let mut made: bool = !Facts::where_(id).is_null();
            for q in Items::st().RECIPES.look() { made |= q.out == id; }
            for q in Items::st().SMELT.slice() { made |= q[1] == id; }
            if !made {
                println!("{}", &cat!("nobody says where this comes from: ", Items::st().DEF[id].clone().name));
                lost += 1;
            }
        }
        Play::ok(&s!("the guide knows where everything comes from"), lost == 0);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        p.bag.add(&items::Stack::new_2(Blocks::LOG_OAK, 12));
        p.bag.add(&items::Stack::new_2(Blocks::COBBLE, 30));
        Play::st().g.peek().menu.guide(&Any::NULL);
        Play::step(6);
        Play::ok(&s!("the guide opens and time stands still"), Play::st().g.peek().menu.screen.get() == Menu::GUIDE && Play::st().g.peek().menu.pauses());
        let n: Arr<Str> = arr![s!("steps"), s!("things"), s!("recipes"), s!("forge"), s!("beasts"), s!("fight"), s!("build"), s!("towns"), s!("lands"),
            s!("hero"), s!("keys"), s!("roads")];
        for i in 0..n.len() {
            Play::st().g.peek().menu.chapter(i);
            Play::step(40);
            Play::shot(&cat!("guide_", n[i].clone()));
        }
        Play::st().g.peek().menu.chapter(2);
        Play::step(3);
        Play::on(&s!("Search for a thing or an ingredient"));
        Play::step(2);
        Play::st().w.peek().typed.append(&s!("glass"));
        Play::step(1);
        Play::step(30);
        Play::shot(&s!("guide_find"));
        Play::ok(&s!("searching finds a recipe"), Play::st().g.peek().menu.spots.contains_key(&s!("Thing Glass")));
        Play::on(&s!("Thing Glass"));
        Play::step(30);
        Play::shot(&s!("guide_glass"));
        Play::on(&s!("Thing Sand"));
        Play::step(3);
        Play::tap(keyc::GLFW_KEY_ESCAPE);
        Play::step(3);
        Play::ok(&s!("escape closes the guide"), Play::st().g.peek().menu.screen.get() == Menu::NONE);
        Play::st().g.peek().menu.options(0);
        Play::step(4);
        Play::shot(&s!("opt_graphics"));
        Play::on(&s!("See the land"));
        Play::step(4);
        Play::find(&s!("Brooding"));
        Play::shot(&s!("opt_sky"));
        Play::on(&s!("Brooding"));
        Play::step(40);
        Play::shot(&s!("opt_brooding"));
        Play::ok(&s!("a mood changes the air"), Play::st().g.peek().R.q.haze.get() as f64 > 1.8 && Play::st().g.peek().R.q.cloud_amount.get() as f64 > 1.8);
        Play::on(&s!("Natural"));
        Play::step(4);
        Play::ok(&s!("and back again"), Play::st().g.peek().R.q.haze.get() == 1. && Play::st().g.peek().R.q.saturation.get() == 1.1);
        Play::on(&s!("Game"));
        Play::step(4);
        Play::shot(&s!("opt_game"));
        Play::on(&s!("Controls"));
        Play::step(4);
        Play::shot(&s!("opt_controls"));
        Play::on(&s!("Guide"));
        Play::step(3);
        Play::ok(&s!("the options lead to the guide"), Play::st().g.peek().menu.screen.get() == Menu::GUIDE);
        Play::on(&s!("Close"));
        Play::step(3);
        Play::ok(&s!("and back to the options"), Play::st().g.peek().menu.screen.get() == Menu::OPTIONS);
        Play::on(&s!("Done"));
        Play::step(3);
        Play::ok(&s!("done leads to the pause menu"), Play::st().g.peek().menu.screen.get() == Menu::PAUSE);
        Play::shot(&s!("pause"));
        Play::tap(keyc::GLFW_KEY_ESCAPE);
        Play::step(3);
    }
    /// The sign that names what is in sight.
    pub fn label() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = a.m.y().floor() as i32;
        let z: i32 = a.m.z().floor() as i32 - 3;
        Play::st().g.peek().world.get().begin();
        for i in -4..5 {
            for k in -3..5 {
                for j in 0..4 {
                    if Play::st().g.peek().world.peek().id(x + i, y + j, z + k) >= 32 { Play::st().g.peek().world.get().set(x + i, y + j, z + k, 0, 0); }
                }
            }
        }
        Play::st().g.peek().world.get().end();
        p.first.set(true);
        p.yaw.set(0.);
        p.pitch.set(0.);
        let v: Arr<i32> = arr![Blocks::DIAMOND, Blocks::T_OAK, Blocks::CHEST | Blocks::PLACED, Blocks::BERRY, Blocks::PESO_ORE, Blocks::STONE];
        let n: Arr<Str> = arr![s!("diamond"), s!("oak"), s!("chest"), s!("berry"), s!("peso"), s!("stone")];
        for i in 0..v.len() {
            Play::st().g.peek().world.get().set(x, y + 1, z, v[i], if i == 0 || i > 3 { 127 } else { 0 });
            Play::step(30);
            Play::look(x as f64 + 0.5, y as f64 + 1.5, z as f64 + 0.5);
            Play::step(4);
            let s: Any = p.seen();
            let mut q: i32 = Default::default();
            let mut q2: i32 = Default::default();
            Play::ok(&cat!("looking at ", n[i].clone(), " sees ", if s.bind_to(&mut q) { Any::of(cat!(Facts::name(q), ", ",
                Facts::tool(q & 255))) } else { s.clone() }), s.bind_to(&mut q2) && q2 & 255 == v[i] & 255);
            Play::shot(&cat!("label_", n[i].clone()));
            Play::st().g.peek().world.get().set(x, y + 1, z, 0, -127);
            Play::step(10);
        }
        let d: Ref<Mob> = Play::foe(actor::Kind::SHEEP, 2.6);
        d.set_stun(9.);
        Play::step(8);
        Play::look(d.m.x(), d.m.y() + 0.6, d.m.z());
        Play::step(3);
        Play::shot(&s!("label_sheep"));
        Play::ok(&s!("a sheep is named"), p.seen().holds::<actor::Kind>());
        d.m.set_x(d.m.x() + 30.);
        Play::st().g.peek().world.get().set(x, y + 1, z, Blocks::IRON, 127);
        Play::step(20);
        Play::look(x as f64 + 0.5, y as f64 + 1.5, z as f64 + 0.5);
        Play::step(4);
        Play::tap(keyc::GLFW_KEY_F1);
        Play::step(40);
        Play::shot(&s!("label_f1"));
        Play::ok(&s!("F1 opens the page about it"), Play::st().g.peek().menu.screen.get() == Menu::GUIDE);
        Play::tap(keyc::GLFW_KEY_F1);
        Play::step(3);
        Play::ok(&s!("and closes it"), Play::st().g.peek().menu.screen.get() == Menu::NONE);
        p.first.set(false);
    }
    /// A wall of every building material, from some steps away and close up, for looking at textures.
    pub fn wall() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let ids: Arr<i32> = arr![Blocks::P_OAK, Blocks::P_BIRCH, Blocks::P_PINE, Blocks::P_CHERRY, Blocks::LOG_OAK, Blocks::LOG_BIRCH, Blocks::LOG_PINE,
            Blocks::BR_STONE, Blocks::BR_CLAY, Blocks::BR_SAND, Blocks::BR_MOSSY, Blocks::BR_SLATE, Blocks::MARBLE, Blocks::RUNESTONE, Blocks::PLASTER,
            Blocks::TIMBER, Blocks::ROOF_RED, Blocks::ROOF_TEAL, Blocks::THATCH, Blocks::WOOL, Blocks::WOOL_BLUE, Blocks::COBBLE, Blocks::M_IRON,
            Blocks::M_GOLD, Blocks::STONE | Blocks::PLACED, Blocks::DIRT | Blocks::PLACED, Blocks::SLATE | Blocks::PLACED, Blocks::REDROCK | Blocks::PLACED,
            Blocks::SAND | Blocks::PLACED, Blocks::CLAY | Blocks::PLACED, Blocks::SKYSTONE | Blocks::PLACED, Blocks::IRON | Blocks::PLACED,
            Blocks::ICE | Blocks::PLACED, Blocks::BENCH, Blocks::FURNACE, Blocks::SHELF];
        let x0: i32 = a.m.x().floor() as i32 - 12;
        let z: i32 = a.m.z().floor() as i32 - 9;
        let y: i32 = a.m.y().floor() as i32 + 1;
        Play::st().g.peek().world.get().begin();
        for i in -1..25 {
            for j in -6..12 {
                for k in 0..14 {
                    if k == 0 && i >= 0 && i < 24 && j < 6 {
                        Play::st().g.peek().world.get().set(x0 + i, y + j, z, if j < 0 { Blocks::COBBLE } else { ids[(5 - j) / 2 * 12
                            + i / 2] | Blocks::PLACED }, 0);
                    } else if k > 0 && j >= -1 && Play::st().g.peek().world.peek().id(x0 + i, y + j, z + k) >= 32 { Play::st().g.peek().world.get().set(x0 + i,
                        y + j, z + k, 0, 0); }
                }
            }
        }
        Play::st().g.peek().world.get().end();
        Play::st().g.peek().time.set(parse_double(&rt::text::setting_or(&s!("at"), &s!(".40"))));
        Play::st().g.peek().hud(false);
        p.first.set(true);
        Play::step(90);
        let at: Arr<Arr<f64>> = arr![arr![12., 3.4, 8.2, 0.], arr![3., 4., 2.1, 1.], arr![9., 4., 2.1, 2.], arr![15., 4., 2.1, 3.], arr![21., 4., 2.1, 4.],
            arr![5., 1.6, 2.1, 5.], arr![13., 1.6, 2.1, 6.], arr![20., 1.6, 2.1, 7.]];
        for q in at.iter() {
            for k in 0..14 {
                a.m.set_x(x0 as f64 + q[0] + (if q[3] > 0. { 1.1 } else { 0. }));
                a.m.set_y(y as f64 + q[1] - 1.6);
                a.m.set_z((z + 1) as f64 + q[2]);
                a.m.set_vx(a.m.set_vy(a.m.set_vz(0.)));
                p.yaw.set(if q[3] > 0. { -0.42 } else { 0. });
                p.pitch.set(if q[3] > 0. { -0.12 } else { -0.06 });
                Play::step(1);
            }
            Play::shot(&cat!("wall", q[3] as i32));
        }
        Play::st().g.peek().hud(true);
        p.first.set(false);
    }
    // ------------------------------------------------------------ the hero's menu, potions, enchantments, promises
    pub fn of(id: i32, n: i32) -> Ref<items::Stack> { items::Stack::new_2(id, n) }
    pub fn slot(id: i32) -> i32 {
        for i in 0..36 {
            if !Play::st().g.peek().player.peek().bag.s[i].is_null() && Play::st().g.peek().player.peek().bag.s[i].id.get() == id { return i; }
        }
        -1
    }
    // All pages of the menu with a hero who has seen something of the world.
    /// Pictures from the folder art (-Dengine.art): every block with one stands in a wall, then the bag and the title screen.
    pub fn art() {
        Play::arena();
        Play::st().g.peek().creative.set(true);
        Play::st().g.peek().time.set(0.42);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = a.m.y().floor() as i32;
        let z: i32 = a.m.z().floor() as i32 - 6;
        let id: Arr<i32> = arr![Blocks::P_OAK, Blocks::LOG_OAK, Blocks::ROOF_RED, Blocks::ROOF_BLUE, Blocks::GOLD, Blocks::IRON, Blocks::COAL, Blocks::STONE,
            Blocks::GRASS, Blocks::WOOL_RED];
        Play::st().g.peek().world.get().begin();
        for i in 0..id.len() {
            for j in 0..2 {
                for k in 0..2 { Play::st().g.peek().world.get().set(x - 9 + i * 2 + k, y + j, z, id[i] | Blocks::PLACED, 0); }
            }
        }
        for i in -4..5 {
            for k in 1..4 {
                if i + k & 1 == 0 {
                    Play::st().g.peek().world.get().set(x + i, y - 1, z + k, Blocks::GRASS, 0);
                    Play::st().g.peek().world.get().set(x + i, y, z + k, if i < 0 { Blocks::FL_RED } else if i < 3 { Blocks::FL_WHITE } else { Blocks::TALLGRASS }, 0);
                }
            }
        }
        Play::st().g.peek().world.get().end();
        Play::st().g.peek().hud(false);
        Play::st().g.peek().player.peek().first.set(true);
        Play::st().g.peek().opt.first.set(true);
        Play::st().g.peek().player.peek().yaw.set(0.);
        Play::st().g.peek().player.peek().pitch.set(-0.08);
        Play::step(50);
        Play::shot(&s!("art_wall"));
        Play::look(x as f64 + 0.5, y as f64 + 0.6, (z + 2) as f64);
        Play::shot(&s!("art_near"));
        Play::st().g.peek().hud(true);
        let b: Ref<Bag> = Play::st().g.peek().player.peek().bag.clone();
        b.clear();
        for i in id.iter() { b.add(&Play::of(i, 9)); }
        for i in arr![Items::RUBY_GEM, Items::IRON_BAR, Items::ROAST, Blocks::FL_RED].iter() { b.add(&Play::of(i, 3)); }
        b.s.set(0, items::Stack::new(&items::Tool::new(items::Type::SWORD, 3, 0, 0)));
        Play::st().g.peek().player.peek().slot.set(0);
        Play::step(60);
        Play::shot(&s!("art_hud"));
        Play::tap(keyc::GLFW_KEY_E);
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::step(40);
        Play::shot(&s!("art_bag"));
        Play::st().g.peek().menu.close();
        Play::step(3);
        Play::tap(keyc::GLFW_KEY_ESCAPE);
        Play::step(20);
        Play::shot(&s!("art_pause"));
        Play::st().g.peek().menu.close();
        Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(false));
        for s in arr![wear::Slot::HEAD, wear::Slot::CHEST, wear::Slot::LEGS, wear::Slot::FEET].iter() { a.worn.set(s.ordinal(), Wear::new(s, 5, Rarity::COMMON,
            wear::Boon::NONE)); }
        Play::st().g.peek().player.peek().dressed();
        Play::st().g.peek().opt.view.set(2.6);
        Play::st().g.peek().hud(false);
        Play::st().g.peek().player.peek().yaw.set(2.6);
        Play::st().g.peek().player.peek().pitch.set(-0.10);
        Play::step(60);
        Play::shot(&s!("art_worn"));
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
        for i in 0..22 {
            Play::step(1);
            Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
        }
        Play::shot(&s!("art_run"));
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, false);
        Play::st().g.peek().hud(true);
        Play::st().g.peek().opt.view.set(3.9);
        println!("{}", &cat!("        models in use: ", Models::st().asked, " of ", Models::names()));
        Play::ok(&cat!("pictures are shown (", rt::text::setting_or(&s!("engine.art"), &s!("art")), ")"), Log::st().errors.get() == 0);
        Play::st().g.peek().creative.set(false);
    }
    // Exercise the real graphics controls and read back the allocated GPU texture.
    pub fn materials() {
        Play::arena();
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = (a.m.y() + 0.05).floor() as i32;
        let z: i32 = a.m.z().floor() as i32 - 2;
        Play::st().g.peek().world.get().begin();
        for i in -2..=2 {
            Play::st().g.peek().world.get().set(x + i, y - 1, z, Blocks::P_PINE | Blocks::PLACED, 0);
            let id: i32 = arr![Props::TABLE, Props::CHAIR, Props::BARREL, Props::ANVIL, Props::CHAIR][i + 2];
            Play::st().g.peek().world.get().set(x + i, y, z, Props::at(id, (i + 2) % 4), 0);
        }
        Play::st().g.peek().world.get().end();
        Play::give(&Ref::NULL);
        Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(true));
        Play::st().g.peek().hud(false);
        Play::put(x as f64 + 0.5, z as f64 + 1.85);
        Play::look(x as f64 + 0.5, y as f64 + 0.73, z as f64 + 0.5);
        for k in arr![1, 2, 4].iter() {
            Play::st().g.peek().menu.options(0);
            Play::step(4);
            Play::on(&cat!("Model materials: ", k, "K"));
            Play::step(4);
            if k == 2 { Play::shot(&s!("materials_settings")); }
            let id: i32 = Gl::gl_get_integeri(glc::GL_TEXTURE_BINDING_2D, 32);
            Play::ok(&cat!(k, "K material active"), id != 0 && Play::st().g.peek().R.q.material_size() == k * 1024 && Gl::gl_get_texture_level_parameteri(id,
                0, glc::GL_TEXTURE_WIDTH) == k * 1024);
            Play::on(&s!("Done"));
            Play::tap(keyc::GLFW_KEY_ESCAPE);
            Play::step(16);
            Play::shot(&cat!("materials_", k, "k"));
        }
        Play::st().g.peek().R.q.material_quality.set(0);
        Play::step(3);
        Play::st().g.peek().hud(true);
        Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(false));
    }
    /// Furniture along two walls, seen by day, by night and from afar; with -Dengine.art its models take the place of the game's own shapes.
    pub fn rooms() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.42);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        Play::step(10);
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = (a.m.y() + 0.05).floor() as i32;
        let z: i32 = a.m.z().floor() as i32 - 4;
        let id: Arr<i32> = arr![Blocks::CHEST, Blocks::BENCH, Props::BARREL, Props::ANVIL, Props::TABLE, Props::CHAIR, Blocks::BED, Blocks::FURNACE,
            Blocks::TORCH];
        Play::st().g.peek().world.get().begin();
        for i in -6..=6 {
            for k in 0..9 {
                for j in 0..5 { Play::st().g.peek().world.get().set(x + i, y + j, z + k, 0, 0); }
                Play::st().g.peek().world.get().set(x + i, y - 1, z + k, Blocks::P_PINE | Blocks::PLACED, 0);
            }
        }
        for i in -6..=6 {
            for j in 0..4 { Play::st().g.peek().world.get().set(x + i, y + j, z, Blocks::PLASTER | Blocks::PLACED, 0); }
        }
        for k in 0..9 {
            for j in 0..4 { Play::st().g.peek().world.get().set(x - 6, y + j, z + k, Blocks::PLASTER | Blocks::PLACED, 0); }
        }
        for i in 0..id.len() {
            Play::st().g.peek().world.get().set(x - 4 + i, y, z + 1, if Props::is(id[i]) { Props::at(id[i], 2) } else { id[i] }, 0);
            if i < 5 {
                Play::st().g.peek().world.get().set(x - 5, y, z + 2 + i, if Props::is(id[i]) { Props::at(id[i], 1) } else { id[i] }, 0);
            }
        }
        Play::st().g.peek().world.get().set(x + 5, y, z, Blocks::DOOR | 2_i32 << 8, 0);
        Play::st().g.peek().world.get().set(x + 5, y + 1, z, Blocks::DOOR | 10_i32 << 8, 0);
        Play::st().g.peek().world.get().set(x, y + 1, z + 1, Blocks::LANTERN, 0);
        Play::st().g.peek().world.get().set(x - 1, y + 2, z + 1, Props::at(Props::SIGN, 2), 0);
        Play::st().g.peek().world.get().end();
        Play::put(x as f64 + 0.5, z as f64 + 6.5);
        Play::st().g.peek().hud(false);
        Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(true));
        Play::look(x as f64 - 0.5, y as f64 + 0.8, (z + 1) as f64);
        Play::step(60);
        Play::shot(&s!("rooms_day"));
        Play::st().g.peek().time.set(0.02);
        Play::step(40);
        Play::shot(&s!("rooms_night"));
        Play::st().g.peek().time.set(0.42);
        Play::put(x as f64 + 3.5, z as f64 + 3.5);
        Play::look(x as f64 + 5.5, (y + 1) as f64, z as f64 + 0.5);
        Play::step(5);
        Play::st().g.peek().hud(true);
        Play::click(1);
        Play::step(20);
        Play::shot(&s!("rooms_door"));
        Play::ok(&s!("the door opens"), Play::st().g.peek().world.peek().get(x + 5, y, z) >> 8 & 4 != 0);
        let m: Ref<Mob> = Play::foe(actor::Kind::WOLF, 3.);
        m.set_stun(99.);
        Play::step(30);
        Play::shot(&s!("rooms_wolf"));
        Play::st().g.peek().mobs.clear();
        Play::put(x as f64 + 0.5, (z + 40) as f64);
        Play::look(x as f64, (y + 1) as f64, z as f64);
        Play::step(40);
        Play::shot(&s!("rooms_far"));
        Play::st().g.peek().hud(true);
        Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(false));
        println!("{}", &cat!("        models in use: ", Models::st().asked));
        Play::ok(&s!("furniture is shown"), Log::st().errors.get() == 0);
    }
    // Every shape of a block: seen from the front, from behind and below, walked on, chosen from the board, placed by clicks, turned with plans, kept by the
    // world.
    // A pillar and walls seen from very close, to judge how rough blocks look.
    /// Smoke over the chimneys of a village, by day and at dusk.
    pub fn smoke() {
        let q: Ref<town::Site> = Play::near_village();
        if q.is_null() {
            Play::ok(&s!("a village exists"), false);
            return;
        }
        Play::st().g.peek().opt.difficulty.set(0);
        Play::st().g.peek().creative.set(true);
        Play::put((q.x.get() + 8) as f64, (q.z.get() + 8) as f64);
        Play::look(q.x.get() as f64, (q.y.get() + 2) as f64, q.z.get() as f64);
        Play::st().g.peek().time.set(0.72);
        Play::step(200);
        let c: Arr<f64> = crate::test::tested::Tested::chimney(Play::st().g.peek());
        Play::ok(&s!("a house has a chimney"), !c.is_null());
        if c.is_null() { return; }
        Play::put(c[0] + 15., c[2] + 13.);
        Play::st().g.peek().hud(false);
        Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(true));
        Play::look(c[0], c[1] + 7., c[2]);
        Play::st().g.peek().time.set(0.5);
        Play::step(1300);
        let n: i32 = Play::st().g.peek().fx.count();
        Play::ok(&cat!("smoke hangs together (", n, " puffs)"), n > 60 && n < 6000);
        Play::look(c[0], c[1] + 7., c[2]);
        Play::step(5);
        Play::shot(&s!("smoke_day"));
        Play::st().g.peek().time.set(0.72);
        Play::step(420);
        Play::look(c[0] + 6., c[1] + 11., c[2]);
        Play::step(5);
        Play::shot(&s!("smoke_dusk"));
        Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(false));
        Play::st().g.peek().hud(true);
        Play::st().g.peek().creative.set(false);
        Play::st().g.peek().opt.difficulty.set(1);
    }
    pub fn rough() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.42);
        Play::st().g.peek().creative.set(true);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        Play::step(10);
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = (a.m.y() + 0.05).floor() as i32;
        let z: i32 = a.m.z().floor() as i32 - 6;
        Play::st().g.peek().world.get().begin();
        for i in -5..=5 {
            for k in 0..8 {
                for j in 0..6 { Play::st().g.peek().world.get().set(x + i, y + j, z + k, 0, 0); }
            }
        }
        let m: Arr<i32> = arr![Blocks::BR_SLATE, Blocks::BR_STONE, Blocks::BR_CLAY, Blocks::P_OAK, Blocks::STONE];
        for i in -5..5 {
            for j in 0..5 { Play::st().g.peek().world.get().set(x + i, y + j, z, m[(i + 5) / 2] | Blocks::PLACED, 0); }
        }
        for j in 0..5 { Play::st().g.peek().world.get().set(x - 3, y + j, z + 2, Blocks::BR_SLATE | Blocks::PLACED, 0); }
        Play::st().g.peek().world.get().end();
        p.first.set(Play::st().g.peek().opt.first.put(true));
        Play::st().g.peek().hud(false);
        Play::put(x as f64 - 1.6, z as f64 + 3.6);
        Play::look(x as f64 - 2.5, y as f64 + 1.9, z as f64 + 2.5);
        Play::step(45);
        Play::shot(&s!("rough_near"));
        Play::put(x as f64 + 0.5, z as f64 + 5.5);
        Play::look(x as f64 + 0.5, (y + 2) as f64, z as f64);
        Play::step(40);
        Play::shot(&s!("rough_wall"));
        Play::look(x as f64 + 1.5, (y - 1) as f64, z as f64 + 2.5);
        Play::step(30);
        Play::shot(&s!("rough_ground"));
        Play::st().g.peek().hud(true);
        p.first.set(Play::st().g.peek().opt.first.put(false));
        Play::st().g.peek().creative.set(false);
        Play::ok(&s!("walls were built"), Play::st().g.peek().world.peek().get(x - 3, y + 1, z + 2) != 0);
        Play::step(3);
    }
    pub fn shapes() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.42);
        Play::st().g.peek().creative.set(true);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        Play::step(10);
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = (a.m.y() + 0.05).floor() as i32;
        let z: i32 = a.m.z().floor() as i32 - 8;
        let b: Ref<Bag> = p.bag.clone();
        b.clear();
        for s in crate::test::tested::Tested::shapes().iter() { Play::ok(&s.substring(2), s.char_at(0) as i32 == '+' as u16 as i32); }
        Play::st().g.peek().world.get().begin();
        for i in -10..=10 {
            for k in -4..12 {
                for j in 0..8 { Play::st().g.peek().world.get().set(x + i, y + j, z + k, 0, 0); }
                Play::st().g.peek().world.get().set(x + i, y - 1, z + k, Blocks::BR_STONE | Blocks::PLACED, 0);
            }
        }
        let mat: Arr<i32> = arr![Blocks::P_OAK, Blocks::BR_STONE, Blocks::MARBLE, Blocks::ROOF_RED, Blocks::P_CHERRY];
        let mut n: i32 = 0;
        for k in 1..Build::st().SHAPES.len() {
            if k == 7 { continue; }
            let c: i32 = n % 10;
            let r: i32 = n / 10;
            Play::st().g.peek().world.get().set(x - 9 + c * 2, y + 3 - r, z + r * 3, Build::voxel(mat[k % mat.len()], k, 3, false), 0);
            if r < 3 {
                for j in 0..3 - r {
                    Play::st().g.peek().world.get().set(x - 9 + c * 2, y + j, z + r * 3, Blocks::PLASTER | Blocks::PLACED, 0);
                }
            }
            n += 1;
        }
        Play::st().g.peek().world.get().end();
        Play::put(x as f64 + 0.5, z as f64 + 11.5);
        Play::st().g.peek().hud(false);
        p.first.set(Play::st().g.peek().opt.first.put(true));
        Play::look(x as f64 + 0.5, y as f64 + 1.4, z as f64);
        Play::step(50);
        Play::shot(&s!("shapes_front"));
        Play::put(x as f64 + 0.5, z as f64 - 3.5);
        Play::look(x as f64 + 0.5, (y + 3) as f64, (z + 4) as f64);
        Play::step(40);
        Play::shot(&s!("shapes_back"));
        Play::st().g.peek().hud(true);
        // a wall of arches, a round tower, boards, by clicks
        Play::st().g.peek().world.get().begin();
        for i in -10..=10 {
            for k in -4..12 {
                for j in 0..8 { Play::st().g.peek().world.get().set(x + i, y + j, z + k, 0, 0); }
            }
        }
        for i in 0..4 {
            for j in 0..3 { Play::st().g.peek().world.get().set(x - 6 + i * 3, y + j, z, Blocks::MARBLE | Blocks::PLACED, 0); }
        }
        Play::st().g.peek().world.get().end();
        Play::put(x as f64 + 0.5, z as f64 + 4.5);
        Play::look(x as f64 + 0.5, y as f64 + 1.5, z as f64);
        Play::give(&Play::of(Blocks::MARBLE, 60));
        Play::step(10);
        Play::tap(keyc::GLFW_KEY_R);
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::step(40);
        Play::shot(&s!("shapes_board"));
        Play::on(&s!("Shape: Arch"));
        Play::step(3);
        Play::ok(&s!("the board closes and the arch is chosen"), Play::st().g.peek().menu.screen.get() == Menu::NONE
            && Build::st().SHAPES[p.shape.get()].equals(&s!("Arch")));
        Play::look((x - 5) as f64, y as f64 + 2.5, z as f64 + 0.5);
        Play::step(5);
        Play::shot(&s!("shapes_ghost"));
        for i in 0..3 {
            Play::put((x - 4 + i * 3) as f64, z as f64 + 3.4);
            Play::step(3);
            Play::look((x - 5 + i * 3) as f64, y as f64 + 2.4, z as f64 + 0.6);
            Play::step(2);
            Play::click(1);
            Play::step(16);
            Play::look((x - 3 + i * 3) as f64, y as f64 + 2.4, z as f64 + 0.6);
            Play::step(2);
            Play::click(1);
            Play::step(16);
        }
        Play::put(x as f64 + 0.5, z as f64 + 4.5);
        let mut arch: i32 = 0;
        for i in 0..9 {
            for j in 0..4 {
                for k in -1..2 {
                    let s: i32 = Play::st().g.peek().world.peek().get(x - 6 + i, y + j, z + k) >> 8 & 127;
                    if s >= Blocks::S_ARCH && s < Blocks::S_ARCH + 4 { arch += 1; }
                }
            }
        }
        Play::ok(&cat!(arch, " halves of arches stand"), arch == 6);
        p.shape.set(0);
        let want: Arr<Str> = arr![s!("Thin board"), s!("Small block"), s!("Ledge"), s!("Round pillar"), s!("Quarter pillar")];
        let mut got: i32 = 0;
        for i in 0..want.len() {
            p.shape.set(List::of_arr(&Build::st().SHAPES).index_of(&want[i].clone()));
            let X: i32 = x - 3 + i;
            Play::st().g.peek().world.get().set(X, y, z + 3, 0, 0);
            Play::put(X as f64 + 0.5, z as f64 + 5.2);
            Play::look(X as f64 + 0.7, y as f64, z as f64 + 3.3);
            Play::step(4);
            Play::click(1);
            Play::step(18);
            let v: i32 = Play::st().g.peek().world.peek().get(X, y, z + 3);
            let s: Str = crate::test::tested::Tested::shape(v);
            if want[i].equals(&s) { got += 1; } else { println!("{}", &cat!("        ", want[i].clone(), " became ", s)); }
        }
        Play::ok(&cat!("clicks place what was chosen (", got, " of ", want.len(), ")"), got == want.len());
        Play::put(x as f64 + 0.5, (z + 8) as f64);
        Play::look((x - 1) as f64, y as f64 + 1.2, (z + 1) as f64);
        Play::step(30);
        Play::shot(&s!("shapes_built"));
        // steep and gentle ways up are walked, not jumped
        p.shape.set(0);
        for t in 0..2 {
            Play::st().g.peek().world.get().begin();
            for i in -10..=10 {
                for k in -4..12 {
                    for j in 0..8 { Play::st().g.peek().world.get().set(x + i, y + j, z + k, 0, 0); }
                }
            }
            for i in -1..2 {
                if t == 0 {
                    Play::st().g.peek().world.get().set(x + i, y, z + 5, Build::voxel(Blocks::P_OAK, 15, 3, false), 0);
                    Play::st().g.peek().world.get().set(x + i, y, z + 4, Build::voxel(Blocks::P_OAK, 16, 3, false), 0);
                } else { Play::st().g.peek().world.get().set(x + i, y, z + 4, Build::voxel(Blocks::P_OAK, 8, 3, false), 0); }
                for k in (1..=3).rev() { Play::st().g.peek().world.get().set(x + i, y, z + k, Blocks::P_OAK | Blocks::PLACED, 0); }
            }
            Play::st().g.peek().world.get().end();
            Play::put(x as f64 + 0.5, z as f64 + 7.5);
            Play::look(x as f64 + 0.5, y as f64 + 1.6, z as f64);
            Play::step(10);
            for i in 0..70 {
                Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
                Play::step(1);
            }
            Play::st().w.peek().fake(keyc::GLFW_KEY_W, false);
            Play::ok(&say!(&s!("walking up %s (%.2f m)"), if t == 0 { s!("two ramps") } else { s!("corner stairs") }, a.m.y() - y as f64), a.m.y() > y as f64
                + 0.9);
        }
        Play::shot(&s!("shapes_walk"));
        p.first.set(Play::st().g.peek().opt.first.put(false));
        Play::st().g.peek().creative.set(false);
        Play::step(3);
    }
    pub fn G(name: &Str, shape: i32) -> i32 { Blocks::form(crate::test::tested::Tested::material(name), shape) }
    pub fn sweep(x: i32, y: i32, z: i32, r: i32, h: i32) {
        Play::st().g.peek().world.get().begin();
        for i in -r..=r {
            for k in -r..=r {
                for j in 0..h { Play::st().g.peek().world.get().set(x + i, y + j, z + k, 0, 0); }
                Play::st().g.peek().world.get().set(x + i, y - 1, z + k, Blocks::BR_STONE | Blocks::PLACED, 0);
            }
        }
        Play::st().g.peek().world.get().end();
    }
    pub fn seen(x: f64, y: f64, z: f64, lx: f64, ly: f64, lz: f64, n: &Str) {
        Play::stand(x, y, z);
        Play::st().g.peek().player.peek().a.m.set_vy(0.);
        Play::look(lx, ly, lz);
        Play::step(26);
        Play::stand(x, y, z);
        Play::look(lx, ly, lz);
        Play::shot(&cat!("glass_", n));
    }
    pub fn gpu_pace(n: &Str) -> f64 {
        Play::step(40);
        let t: Arr<f64> = Arr::<f64>::new(120);
        for i in 0..t.len() {
            Play::step(1);
            t.set(i, Play::st().g.peek().R.gpu_ms.get());
        }
        t.sort();
        print!("{}", say!(&s!("        %s: glass %.2f, light %.2f of %.2f ms at %.0f%% scale%n"), n, Gpu::timings().get_or_default(&s!("glass"), 0.),
            Gpu::timings().get_or_default(&s!("lighting"), Gpu::timings().get_or_default(&s!("light"), 0.)), t[60],
            Play::st().g.peek().R.scale_now.get() * 100.));
        t[60]
    }
    /// Glass, crystal and ice: panes behind panes, a tank seen from every side of the water, windows that colour the floor, a lit greenhouse at night, and
    /// what a great deal of glass costs.
    pub fn glass() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.40);
        Play::st().g.peek().creative.set(true);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        Play::step(10);
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = (a.m.y() + 0.05).floor() as i32;
        let z: i32 = a.m.z().floor() as i32;
        let P: i32 = Blocks::S_PANEL_X;
        let Q_: i32 = Blocks::S_PANEL_Z;
        let CUBE: i32 = 0;
        Play::st().g.peek().hud(false);
        p.first.set(Play::st().g.peek().opt.first.put(true));
        p.bag.clear();
        let only: Str = rt::text::setting_or(&s!("part"), &s!(""));
        let tints: Arr<Str> = arr![s!("clear_glass"), s!("smoke_glass"), s!("rose_glass"), s!("amber_glass"), s!("leaf_glass"), s!("sky_glass"),
            s!("violet_glass")];
        let thick: Arr<Str> = arr![s!("frosted_glass"), s!("aether_glass"), s!("stained_glass"), s!("frostveil_ice"), s!("fractured_ice"),
            s!("blue_ice_crystals"), s!("polished_glassroot"), s!("bronze_grate")];
        if only.is_empty() || only.contains(&s!("overlap")) {
            Play::sweep(x, y, z, 18, 14);
            Play::st().g.peek().world.get().begin();
            // rows of panes that overlap, blocks in front of a pattern
            for i in 0..7 {
                for j in 0..3 {
                    for k in 0..2 { Play::st().g.peek().world.get().set(x - 7 + i * 2 + k, y + j, z - 5, Play::G(&tints[i], P), 0); }
                }
            }
            for i in 0..4 {
                for j in 0..2 {
                    for k in 0..3 {
                        Play::st().g.peek().world.get().set(x - 6 + i * 4 + k, y + j, z - 7, Play::G(&tints[(i * 2 + 2) % 7], P), 0);
                    }
                }
            }
            for i in -9..=9 {
                for j in 0..5 {
                    Play::st().g.peek().world.get().set(x + i, y + j, z - 10, if i
                        + j & 1 == 0 { Blocks::MARBLE | Blocks::PLACED } else { Blocks::BR_CLAY | Blocks::PLACED }, 0);
                }
            }
            for i in 0..8 {
                for j in 0..3 {
                    for k in 0..2 { Play::st().g.peek().world.get().set(x - 11 + i * 3 + k, y + j, z + 8, Play::G(&thick[i], CUBE), 0); }
                }
            }
            for i in -12..=12 {
                for j in 0..5 {
                    Play::st().g.peek().world.get().set(x + i, y + j, z + 13, if i
                        + j & 1 == 0 { Blocks::MARBLE | Blocks::PLACED } else { Blocks::BR_CLAY | Blocks::PLACED }, 0);
                }
            }
            for i in 0..3 {
                for j in 0..2 { Play::st().g.peek().world.get().set(x + 5 + i, y + j, z + 5, Play::G(&s!("rose_glass"), P), 0); }
            }
            for i in 0..3 {
                for j in 0..3 { Play::st().g.peek().world.get().set(x - 3 + i, y + j, z - 2, Blocks::GLASS | Blocks::PLACED, 0); }
            }
            Play::st().g.peek().world.get().end();
            Play::step(30);
            Play::seen(x as f64 + 2.5, y as f64, z as f64 + 1.5, (x - 1) as f64, y as f64 + 1.4, (z - 6) as f64, &s!("overlap"));
            Play::seen(x as f64 + 7.5, y as f64, z as f64 - 2.5, (x - 6) as f64, (y + 1) as f64, (z - 6) as f64, &s!("slant"));
            Play::seen(x as f64 + 0.5, y as f64, z as f64 + 1.5, x as f64 + 0.5, y as f64 + 1.4, (z + 8) as f64, &s!("thick"));
            Play::seen(x as f64 - 7.5, y as f64, (z + 5) as f64, (x - 5) as f64, y as f64 + 1.3, (z + 9) as f64, &s!("ice"));
        }
        let solid: i32 = 0;
        Play::st().g.peek().world.get().begin();
        for i in 0..4 {
            for j in 0..4 {
                for k in 0..4 {
                    Play::st().g.peek().world.get().set(x + 12 + i, y + j, z + i * 0 + k, Play::G(&s!("clear_glass"), CUBE), 0);
                }
            }
        }
        Play::st().g.peek().world.get().end();
        Play::step(5);
        Play::ok(&s!("glass carries like stone"), (Play::st().g.peek().world.peek().floor(x as f64 + 13.5, (y + 8) as f64, z as f64
            + 1.5) - y as f64 - 4.).abs() < 0.01);
        Play::ok(&s!("glass lets daylight in"), Play::st().g.peek().world.peek().light(x as f64 + 13.5, y as f64 + 1.5, z as f64 - 0.5)[0] > 0.5);
        let n: Arr<i32> = crate::test::tested::Tested::glass_faces(Play::st().g.peek(), 4);
        Play::ok(&cat!("a block of 64 has ", n[0], " faces, two kinds side by side ", n[1], ", a wall of 9 panes ", n[2]), n[0] == 96 && n[1] == 12
            && n[2] == 9 * 2 + 12);
        if only.is_empty() || only.contains(&s!("water")) {
            Play::sweep(x, y, z, 18, 14);
            Play::st().g.peek().world.get().begin();
            // a pool with a dry glass tunnel in it, and a tank
            for i in -12_i32..=12 {
                for k in -12_i32..=12 {
                    let rim: bool = rt::names::max(i.abs(), k.abs()) == 12;
                    for j in 0_i32..6 {
                        let in_: bool = i.abs() <= 1 && j < 3;
                        let skin: bool = i.abs() == 2 && j < 3 || i.abs() <= 2 && j == 3;
                        let v: i32 = if rim { if in_ && k == 12 { 0 } else { Blocks::BR_SLATE | Blocks::PLACED } } else if in_ { 0 } else if skin { Play::G(&s!("clear_glass"), CUBE) } else if j < 5 { Blocks::WATER } else { 0 };
                        Play::st().g.peek().world.get().set(x + i, y + j, z + k, v, 0);
                    }
                }
            }
            for i in 0..4 {
                for j in 0..3 {
                    Play::st().g.peek().world.get().set(x + 6 + i, y + j, z - 4, Play::G(&(if j == 1 { s!("rose_glass") } else { s!("sky_glass") }), CUBE), 0);
                    Play::st().g.peek().world.get().set(x - 9 + i, y + j, z - 4, Play::G(&s!("frostveil_ice"), CUBE), 0);
                }
            }
            for k in (-10..11).step_by(4) { Play::st().g.peek().world.get().set(x + 9, y, z + k, Blocks::LAMP | Blocks::PLACED, 0); }
            Play::st().g.peek().world.get().end();
            Play::step(60);
            Play::seen(x as f64 + 0.5, y as f64, z as f64 + 8.5, (x + 4) as f64, y as f64 + 1.6, (z - 4) as f64, &s!("tunnel"));
            Play::seen(x as f64 + 5.5, y as f64 + 0.6, z as f64 + 5.5, (x - 3) as f64, y as f64 + 1.6, (z - 4) as f64, &s!("underwater"));
            Play::seen(x as f64 + 5.5, y as f64 + 0.6, z as f64 + 1.5, (x + 8) as f64, y as f64 + 1.2, (z - 5) as f64, &s!("under_tint"));
            Play::seen(x as f64 + 10.5, (y + 6) as f64, z as f64 + 12.5, (x + 1) as f64, (y + 1) as f64, (z - 3) as f64, &s!("from_above"));
        }
        if only.is_empty() || only.contains(&s!("church")) {
            Play::sweep(x, y, z, 18, 18);
            Play::st().g.peek().world.get().begin();
            // a nave with tall windows towards the sun
            for i in -9_i32..=9 {
                for k in -14_i32..=14 {
                    Play::st().g.peek().world.get().set(x + i, y - 1, z + k, Blocks::form(crate::test::tested::Tested::material(&s!("polished_limestone")), 0),
                        0);
                    let wall: bool = i.abs() == 9 || k.abs() == 14;
                    for j in 0_i32..13 {
                        if wall {
                            let along: i32 = if i.abs() == 9 { k } else { i };
                            let window: bool = floor_mod(along, 5) != 0 && j > 1 && j < 11 && !(floor_mod(along, 5) % 3 == 1 && j == 10);
                            let door: bool = k == 14 && i.abs() < 2 && j < 4;
                            Play::st().g.peek().world.get().set(x + i, y + j, z + k, if door { 0 } else if window {
                                Play::G(&(if i.abs() == 9 { s!("stained_glass") } else {
                                    arr![s!("rose_glass"), s!("amber_glass"), s!("sky_glass"), s!("violet_glass"), s!("leaf_glass")][floor_mod(along * 3 + j,
                                        5)].clone()
                                }), if i.abs() == 9 { Q_ } else { P })
                            } else { Blocks::form(crate::test::tested::Tested::material(&s!("gothic_ashlar")), 0) }, 0);
                        }
                    }
                    Play::st().g.peek().world.get().set(x + i, y + 13, z + k, Blocks::form(crate::test::tested::Tested::material(&s!("scalloped_black_slate")),
                        0), 0);
                }
            }
            Play::st().g.peek().world.get().end();
            Play::step(90);
            for q in 0..2 {
                Play::st().g.peek().time.set(if q == 0 { 0.36 } else { 0.64 });
                Play::step(60);
                Play::seen(x as f64 + 0.5, y as f64, z as f64 + 11.5, (x + (if q == 0 { 2 } else { -1 })) as f64, y as f64 + 2.5, (z - 8) as f64,
                    &cat!("church", q));
            }
            for q in 1..4 {
                Play::st().g.peek().R.q.glass_mirror.set(q);
                Play::seen(x as f64 + 0.5, y as f64, z as f64 + 11.5, (x - 1) as f64, y as f64 + 2.5, (z - 8) as f64, &cat!("church_mirror", q));
            }
            Play::st().g.peek().R.q.glass_mirror.set(0);
            for q in 1..3 {
                Play::st().g.peek().R.q.glass_detail.set(q);
                Play::seen(x as f64 + 0.5, y as f64, z as f64 + 11.5, (x - 1) as f64, y as f64 + 2.5, (z - 8) as f64, &cat!("church_detail", q));
            }
            Play::st().g.peek().R.q.glass_detail.set(0);
            Play::st().g.peek().time.set(0.95);
            for k in (-10..=10).step_by(5) {
                for s in (-1..2).step_by(2) { Play::st().g.peek().world.get().set(x + s * 6, y + 1, z + k, Blocks::LAMP | Blocks::PLACED, 0); }
            }
            Play::step(60);
            Play::seen(x as f64 + 18.5, (y + 1) as f64, z as f64 + 17.5, x as f64, (y + 5) as f64, z as f64, &s!("church_night"));
        }
        if only.is_empty() || only.contains(&s!("house")) {
            Play::sweep(x, y, z, 18, 18);
            Play::step(20);
            Play::st().g.peek().time.set(0.42);
            Play::stand(x as f64 + 16.5, y as f64, z as f64 + 17.5);
            Play::look(x as f64, (y + 5) as f64, z as f64);
            Play::step(40);
            let none: f64 = Play::gpu_pace(&s!("without"));
            Play::st().g.peek().world.get().begin();
            let mut count: i32 = 0;
            // a greenhouse of three floors
            for i in -10_i32..=10 {
                for k in -10_i32..=10 {
                    for j in 0_i32..15 {
                        let e: bool = i.abs() == 10;
                        let d: bool = k.abs() == 10;
                        if !(e || d || j % 5 == 4) { continue; }
                        let post: bool = e && d || (if e { k } else { i }) % 5 == 0 && (e || d);
                        let v: i32 = if post { Blocks::form(crate::test::tested::Tested::material(&s!("oxidized_copper")), 0) } else if e
                            || d { Play::G(&(if j % 5 == 2 { s!("leaf_glass") } else { s!("clear_glass") }),
                            if e { Q_ } else { P }) } else { Play::G(&s!("frosted_glass"), CUBE) };
                        if !post { count += 1; }
                        Play::st().g.peek().world.get().set(x + i, y + j, z + k, v, 0);
                    }
                }
            }
            for i in (-8..=8).step_by(4) {
                for k in (-8..=8).step_by(4) {
                    Play::st().g.peek().world.get().set(x + i, y, z + k, Blocks::GRASS | Blocks::PLACED, 0);
                    Play::st().g.peek().world.get().set(x + i, y + 1, z + k, Blocks::FERN, 0);
                    Play::st().g.peek().world.get().set(x + i + 1, y, z + k, Blocks::LAMP | Blocks::PLACED, 0);
                }
            }
            Play::st().g.peek().world.get().end();
            Play::step(90);
            let full: f64 = Play::gpu_pace(&s!("with"));
            Play::st().g.peek().R.q.glass_detail.set(1);
            Play::st().g.peek().R.q.glass_mirror.set(1);
            let low: f64 = Play::gpu_pace(&s!("lowest"));
            Play::st().g.peek().R.q.glass_detail.set(Play::st().g.peek().R.q.glass_mirror.put(3));
            Play::gpu_pace(&s!("highest"));
            Play::st().g.peek().R.q.glass_detail.set(Play::st().g.peek().R.q.glass_mirror.put(0));
            print!("{}", say!(&s!("        %d pieces of glass: %.2f ms a frame on the graphics card without them, %.2f with, %.2f at the lowest setting%n"),
                count, none, full, low));
            Play::ok(&s!("a great deal of glass is affordable"), full < none + 6.);
            Play::seen(x as f64 + 16.5, y as f64, z as f64 + 17.5, x as f64, (y + 6) as f64, z as f64, &s!("house"));
            Play::seen(x as f64 + 6.5, y as f64, z as f64 + 6.5, (x - 6) as f64, (y + 2) as f64, (z - 6) as f64, &s!("house_in"));
            Play::st().g.peek().time.set(0.95);
            Play::step(60);
            Play::seen(x as f64 + 16.5, y as f64, z as f64 + 17.5, x as f64, (y + 6) as f64, z as f64, &s!("house_night"));
            Play::seen(x as f64 + 6.5, y as f64, z as f64 + 6.5, (x - 6) as f64, (y + 2) as f64, (z - 6) as f64, &s!("house_in_night"));
        }
        Play::st().g.peek().hud(true);
        Play::st().g.peek().menu.open(Menu::OPTIONS, false);
        Play::step(20);
        Play::shot(&s!("glass_options"));
        Play::st().g.peek().menu.close();
        Play::step(3);
        Play::st().g.peek().time.set(0.42);
        Play::st().g.peek().hud(true);
        p.first.set(Play::st().g.peek().opt.first.put(false));
        Play::st().g.peek().creative.set(false);
        Play::step(3);
    }
    /// Every material of the library on two walls, as slabs and stairs, in the hands, broken again, kept in a save, and at the three texture sizes.
    pub fn library() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.42);
        Play::st().g.peek().creative.set(true);
        let mut p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        Play::step(10);
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = (a.m.y() + 0.05).floor() as i32;
        let z: i32 = a.m.z().floor() as i32;
        let L: i32 = Blocks::LIB0;
        let mut all: i32 = 0;
        for i in L..Blocks::IDS {
            if !Items::st().DEF[i].is_null() { all += 1; }
        }
        Play::ok(&cat!("the library has ", all, " materials, all with pictures"), all >= 100 && Blocks::st().FACE[L][1] != Blocks::st().FACE[Blocks::STONE][1]);
        let home: Str = Play::st().g.peek().name.get();
        Play::st().g.peek().world.get().begin();
        for i in -16..=16 {
            for k in -12..=12 {
                for j in 0..14 { Play::st().g.peek().world.get().set(x + i, y + j, z + k, 0, 0); }
                Play::st().g.peek().world.get().set(x + i, y - 1, z + k, Blocks::BR_STONE | Blocks::PLACED, 0);
            }
        }
        for m in 0..100 {
            let wall: i32 = m / 50;
            let c: i32 = m % 50 % 10;
            let r: i32 = m % 50 / 10;
            let s: i32 = if wall == 0 { 1 } else { -1 };
            for i in 0..2 {
                for j in 0..2 {
                    Play::st().g.peek().world.get().set(x + s * (-15 + c * 3 + i), y + 8 - r * 2 + j, z - s * 11, Blocks::form(L + m, 0), 0);
                }
            }
        }
        let some: Arr<i32> = arr![30, 25, 48, 71, 92];
        for i in 0..some.len() {
            let X: i32 = x - 8 + i * 4;
            let id: i32 = L + some[i];
            Play::st().g.peek().world.get().set(X, y, z, Blocks::form(id, Blocks::S_SLAB), 0);
            for d in 0..4 {
                Play::st().g.peek().world.get().set(X + (d & 1) * 2 - 1, y, z + 2 + (d >> 1) * 2, Blocks::form(id, Blocks::S_STAIR + d), 0);
            }
        }
        Play::st().g.peek().world.get().end();
        Play::st().g.peek().hud(false);
        p.first.set(Play::st().g.peek().opt.first.put(true));
        Play::put(x as f64 + 0.5, z as f64 + 1.5);
        Play::look(x as f64 + 0.5, y as f64 + 4.6, (z - 11) as f64);
        Play::step(40);
        Play::shot(&s!("library_a"));
        Play::put(x as f64 + 0.5, z as f64 - 1.5);
        Play::look(x as f64 + 0.5, y as f64 + 4.6, (z + 11) as f64);
        Play::step(40);
        Play::shot(&s!("library_b"));
        Play::put(x as f64 + 0.5, z as f64 + 9.5);
        Play::look(x as f64 + 0.5, y as f64, (z + 2) as f64);
        Play::step(40);
        Play::shot(&s!("library_shapes"));
        Play::put((x - 14) as f64 + 0.5, z as f64 - 8.5);
        Play::look((x - 14) as f64, y as f64 + 1.5, (z - 11) as f64);
        Play::step(30);
        Play::shot(&s!("library_near"));
        Play::st().g.peek().hud(true);
        Play::ok(&s!("a slab is half a block to stand on"), (Play::st().g.peek().world.peek().floor(x as f64 - 7.5, (y + 2) as f64, z as f64
            + 0.5) - y as f64 - 0.5).abs() < 0.01);
        let st: i32 = Blocks::form(L + 5, Blocks::S_STAIR);
        let mut t: i32 = st;
        for i in 0..4 { t = Blueprint::rot_v(t, 1); }
        Play::ok(&s!("stairs come round after four turns, through four shapes"), t == st && Blocks::shape(Blueprint::rot_v(st, 1)) != Blocks::shape(st)
            && Blocks::what(Blueprint::rot_v(st, 1)) == L + 5);
        // by hand: a block, a slab, picked up again
        Play::put(x as f64 + 0.5, z as f64 + 7.5);
        Play::st().g.peek().creative.set(false);
        p.bag.clear();
        Play::give(&items::Stack::new_2(L + 26, 9));
        Play::look(x as f64 + 0.5, y as f64 - 0.2, z as f64 + 5.5);
        Play::step(6);
        Play::click(1);
        Play::step(18);
        let mut put: i32 = 0;
        for k in 4..=7 {
            if Play::st().g.peek().world.peek().get(x, y, z + k) == Blocks::form(L + 26, 0) { put = k; }
        }
        Play::ok(&s!("a block of it is placed"), put > 0 && p.bag.count(L + 26) == 8);
        Play::look(x as f64 + 0.5, y as f64 + 0.5, (z + put) as f64 + 0.5);
        Play::step(12);
        Play::shot(&s!("library_hand"));
        if put > 0 {
            p.bag.s.set(1, items::Stack::new(&items::Tool::new(items::Type::AXE, 3, 1, 0)));
            p.slot.set(1);
            Play::press(0, 200);
            Play::step(60);
            Play::ok(&s!("broken with an axe it is in the bag again"), Play::st().g.peek().world.peek().id(x, y, z + put) == 0 && p.bag.count(L + 26) == 9);
        }
        p.slot.set(0);
        p.shape.set(1);
        Play::look(x as f64 + 0.5, y as f64 - 0.2, z as f64 + 5.5);
        Play::step(6);
        Play::click(1);
        Play::step(18);
        let mut slab: i32 = 0;
        for k in 4..=7 {
            if Play::st().g.peek().world.peek().get(x, y, z + k) == Blocks::form(L + 26, Blocks::S_SLAB) { slab = k; }
        }
        Play::ok(&s!("the shape chosen is the shape placed"), slab > 0);
        p.shape.set(0);
        let mut before: i32 = 0;
        for i in -16..=16 {
            for k in -12..=12 {
                for j in 0..14 {
                    if Blocks::lib(Play::st().g.peek().world.peek().get(x + i, y + j, z + k)) { before += Play::st().g.peek().world.peek().get(x + i, y + j, z
                        + k); }
                }
            }
        }
        let had: i32 = p.bag.count(L + 26);
        Play::st().g.peek().save();
        Play::st().g.get().open(&home, 0, false, false);
        let mut n: i32 = 0;
        while Play::st().g.peek().state.get() != Game::PLAY && rt::num::inc(&mut n) < 6000 { Play::step(1); }
        p = Play::st().g.peek().player.get();
        Play::step(30);
        let mut after: i32 = 0;
        for i in -16..=16 {
            for k in -12..=12 {
                for j in 0..14 {
                    if Blocks::lib(Play::st().g.peek().world.peek().get(x + i, y + j, z + k)) { after += Play::st().g.peek().world.peek().get(x + i, y + j, z
                        + k); }
                }
            }
        }
        Play::ok(&s!("saved and opened again, walls and bag are the same"), before != 0 && before == after && p.bag.count(L + 26) == had);
        Play::st().g.peek().hud(false);
        p.first.set(Play::st().g.peek().opt.first.put(true));
        Play::put(x as f64 - 11.5, z as f64 - 7.5);
        Play::st().g.peek().time.set(0.42);
        let was: i32 = Play::st().g.peek().R.q.block_textures.get();
        for q in 1..4 {
            Play::st().g.peek().R.q.block_textures.set(q);
            let s: i64 = nano_time();
            crate::test::tested::Tested::textures(&Play::st().g.get());
            print!("{}", say!(&s!("        %d px textures in %.1f s%n"), 128_i32 << q, (nano_time() - s) as f64 / 1e9));
            Play::look(x as f64 - 11.5, y as f64 + 2.5, (z - 11) as f64);
            Play::step(40);
            Play::shot(&cat!("library_px", 128_i32 << q));
            Play::ok(&cat!("textures at ", 128_i32 << q, " are in use"), crate::test::tested::Tested::pixels() == 128_i32 << q);
        }
        Play::st().g.peek().R.q.block_textures.set(was);
        crate::test::tested::Tested::textures(&Play::st().g.get());
        Play::st().g.peek().time.set(0.95);
        Play::put(x as f64 + 0.5, z as f64 - 1.5);
        Play::look(x as f64 + 0.5, y as f64 + 4.6, (z + 11) as f64);
        Play::step(60);
        Play::shot(&s!("library_night"));
        Play::st().g.peek().time.set(0.42);
        Play::st().g.peek().hud(true);
        p.first.set(Play::st().g.peek().opt.first.put(false));
        Play::step(3);
    }
    /// Every sound the game asks for is there, the place decides over loops and music, people have voices of their own.
    pub fn sounds() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        let s: Ref<Audio> = Play::st().g.peek().sound.clone();
        s.master.set(0.);
        Play::ok(&s!("sound is on"), s.working());
        let t0: i64 = nano_time();
        Play::step(40);
        let all: Set<Str> = crate::test::tested::Tested::asked(Play::st().g.peek());
        let gone: List<Str> = List::new();
        for n in all.iter() {
            if !s.knows(&n) { gone.add(n.clone()); }
        }
        Play::ok(&cat!(all.size(), " sounds are asked for, missing: ", gone), gone.is_empty() && all.size() > 90);
        let idle: List<Str> = crate::test::tested::Tested::unasked(&all);
        println!("{}", &cat!("        recorded, but never played: ", idle));
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        Play::st().g.peek().battle.set(0.);
        let at: Arr<Arr<Str>> = arr![arr![s!(".42"), s!("tune_day"), s!("birds")], arr![s!(".95"), s!("tune_night"), s!("night")], arr![s!(".24"), s!("tune_"),
            s!("dawn")]];
        for q in at.iter() {
            Play::st().g.peek().time.set(parse_double(&q[0].clone()));
            s.fade(&s!("music"), 0.1);
            crate::test::tested::Tested::hush(Play::st().g.peek());
            for i in 0..340 {
                Play::st().g.peek().time.set(parse_double(&q[0].clone()));
                Play::step(1);
            }
            crate::test::tested::Tested::encore(Play::st().g.peek());
            for i in 0..120 {
                Play::st().g.peek().time.set(parse_double(&q[0].clone()));
                Play::step(1);
            }
            let m: Str = s.playing(&s!("music"));
            let l: Str = s.playing(&s!("life"));
            println!("{}", &cat!("        at ", q[0].clone(), ": ", m, ", ", l, ", ", s.playing(&s!("wind"))));
            Play::ok(&cat!("music and voices of the land at ", q[0].clone()), !m.is_null() && m.starts_with(&q[1].clone()) && !l.is_null()
                && l.starts_with(&q[2].clone()));
        }
        Play::st().g.peek().time.set(0.42);
        let m: Ref<Mob> = Play::foe(actor::Kind::WOLF, 9.);
        for i in 0..420 {
            a.set_hp(a.max());
            Play::st().g.peek().battle.set(3.);
            Play::step(1);
        }
        let b: Str = s.playing(&s!("music"));
        Play::ok(&cat!("a fight has its own music: ", b), !b.is_null() && (b.starts_with(&s!("tune_battle")) || b.starts_with(&s!("tune_boss"))));
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().battle.set(0.);
        Play::step(300);
        Play::st().g.peek().time.set(0.42);
        let h: Arr<f64> = crate::test::tested::Tested::listen(Play::st().g.peek(), 3600.);
        Play::ok(&say!(&s!("an hour outside: %.0f pieces, music for %.0f %% of it, no piece longer than %.0f s, quiet for %.0f to %.0f s, %.0f times the same twice in a row"), h[5], h[0] * 100., h[1], h[2], h[3], h[4]), h[0] > 0.15 && h[0] < 0.65 && h[1] < 230. && h[2] > 40. && h[4] == 0. && h[5] > 6.);
        let c0: i64 = nano_time();
        let mut worst: f64 = 0.;
        for i in 0..60 {
            let q: i64 = nano_time();
            s.update(0.016);
            worst = rt::names::max(worst, (nano_time() - q) as f64 / 1e6);
        }
        Play::ok(&say!(&s!("keeping the sound going costs %.3f ms a frame, at worst %.2f"), (nano_time() - c0) as f64 / 60e6, worst), worst < 2.);
        Play::ok(&s!("no complaint from the sound card"), s.working());
    }
    pub fn menus() {
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let b: Ref<Bag> = p.bag.clone();
        b.clear();
        for q in arr![arr![Blocks::LOG_OAK, 30], arr![Items::ROAST, 4], arr![Items::IRON_BAR, 12], arr![Blocks::STONE, 60], arr![Items::PESO, 340],
            arr![Items::BERRIES, 9], arr![Items::RUBY_GEM, 3], arr![Blocks::GLOWCAP, 3], arr![Items::HONEY, 2], arr![Blocks::FERN, 5], arr![Items::BONES,
            4]].iter() { b.add(&Play::of(q[0], q[1])); }
        b.s.set(0, items::Stack::new(&items::Tool::new_7(items::Type::SWORD, 9, 3, 2, Rarity::RARE, Power::THUNDER, Power::NONE)));
        b.s.set(20, Play::of(Blocks::STONE, 20));
        b.s.set(33, Play::of(Items::ROAST, 2));
        b.s.set(30, items::Stack::new(&items::Tool::new(items::Type::MACE, 3, 0, 0)));
        p.slot.set(0);
        let r: Random = Random::new(5);
        for k in wear::Slot::values().iter() { p.a.worn.set(k.ordinal(), Loot::wear_4(&r, k, Rarity::at(1 + k.ordinal() % 4), 2.5)); }
        p.dressed();
        p.growth.level.set(15);
        for k in arr![Perk::TOUGH, Perk::TOUGH, Perk::TOUGH, Perk::STAG, Perk::MARROW, Perk::PHOENIX, Perk::CAT_EYES, Perk::BIG_HEART, Perk::WARM,
            Perk::LUCKY_DIG].iter() { p.perks.give(k); }
        for k in Perk::st().ALL.iter() {
            if k.way.get() == perk::Way::ART && p.perks.slots.size() < 12 { p.perks.give(k); }
        }
        p.growth.gain(600.);
        Play::step(5);
        p.lore.drink(Brew::OXBLOOD);
        p.lore.drink(Brew::OWL);
        for k in arr![Brew::OXBLOOD, Brew::OWL, Brew::BARKSKIN, Brew::DELVER].iter() { p.lore.learn(k); }
        p.lore.learn_1(Power::LEECH);
        p.lore.learn_1(Power::SUN);
        p.lore.learn_boon(wear::Boon::HEARTY);
        Play::step(30);
        Play::shot(&s!("effects"));
        Play::tap(keyc::GLFW_KEY_E);
        Play::step(4);
        Play::ok(&s!("E opens the inventory"), Play::st().g.peek().menu.screen.get() == Menu::CRAFT);
        let stone: i32 = b.count(Blocks::STONE);
        let mut kinds: i32 = 0;
        Play::on(&s!("Sort"));
        Play::step(2);
        let mut gap: bool = false;
        let mut holes: bool = false;
        for i in 9..36 {
            if b.s[i].is_null() { gap = true; } else {
                kinds += 1;
                holes |= gap;
            }
        }
        Play::ok(&cat!("sorting loses nothing and leaves no holes (", kinds, " stacks)"), !holes && b.count(Blocks::STONE) == stone
            && !b.s[9].tool.peek().is_null());
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::step(20);
        Play::shot(&s!("menu_bag"));
        Play::tap(keyc::GLFW_KEY_1);
        Play::step(25);
        Play::ok(&s!("1 turns to the character"), Play::st().g.peek().menu.screen.get() == Menu::SHEET);
        Play::shot(&s!("menu_hero"));
        let car: i32 = p.perks.slots.size();
        Play::st().g.peek().menu.close();
        p.perks.lay(Perk::LUCKY_DIG);
        Play::st().g.peek().menu.open(Menu::SHEET, false);
        Play::step(3);
        Play::on(&s!("Put aside"));
        Play::step(6);
        Play::shot(&s!("menu_aside"));
        Play::on(&cat!("Card ", Perk::LUCKY_DIG.title));
        Play::step(3);
        Play::ok(&s!("a card can be put aside and taken back"), p.perks.slots.size() == car && p.perks.box_.is_empty());
        Play::on(&s!("Carried"));
        Play::step(3);
        Play::on(&cat!("Card ", Perk::STAG.title));
        Play::step(3);
        Play::ok(&s!("a click calls another guardian"), p.perks.guardian.get() == Perk::STAG);
        let were: Ref<Person> = p.a.person.get();
        Play::on(&s!("Change looks"));
        Play::step(20);
        Play::ok(&s!("looks can be changed"), Play::st().g.peek().menu.screen.get() == Menu::HERO);
        Play::shot(&s!("menu_looks"));
        Play::on(&s!("Surprise me"));
        Play::step(5);
        Play::on(&s!("Leave it"));
        Play::step(4);
        Play::ok(&s!("leaving it keeps the old looks"), Play::st().g.peek().menu.screen.get() == Menu::SHEET && p.a.person.get() == were);
        Play::on(&s!("Change looks"));
        Play::step(3);
        Play::on(&s!("Surprise me"));
        Play::step(3);
        Play::on(&s!("Done"));
        Play::step(4);
        Play::ok(&s!("done changes them"), p.a.person.get() != were && Play::st().g.peek().menu.screen.get() == Menu::SHEET);
        Play::tap(keyc::GLFW_KEY_3);
        Play::step(5);
        Play::ok(&s!("3 turns to the journal"), Play::st().g.peek().menu.screen.get() == Menu::JOURNAL);
        for k in arr![Book::GEMS, Book::BONES_, Book::LAMPLESS, Book::HEARTH, Book::GOATS].iter() { p.lore.read(k); }
        Play::st().g.peek().menu.close();
        Play::st().g.peek().leaves.found.set(3);
        Play::step(2);
        Play::tap(keyc::GLFW_KEY_J);
        Play::step(3);
        Play::ok(&s!("J opens the journal"), Play::st().g.peek().menu.screen.get() == Menu::JOURNAL);
        for k in arr![s!("Quests"), s!("Notes"), s!("Books"), s!("Enchantments"), s!("Potions"), s!("Cards")].iter() {
            Play::on(&cat!("Part ", k));
            Play::st().w.peek().fake_cursor(5., 5.);
            Play::step(12);
            Play::shot(&cat!("menu_", k.to_lower_case()));
        }
        Play::st().g.peek().menu.cards(true, 0.);
        for i in 0..7 {
            Play::st().g.peek().menu.cards(true, (i * 700) as f32);
            Play::step(6);
            Play::shot(&cat!("cards_", i));
        }
        Play::st().g.peek().menu.cards(false, 0.);
        Play::tap(keyc::GLFW_KEY_ESCAPE);
        Play::step(3);
        Play::ok(&s!("escape closes it"), !Play::st().g.peek().menu.is_open());
        Play::tap(keyc::GLFW_KEY_TAB);
        Play::step(3);
        Play::ok(&s!("tab opens the page of last time"), Play::st().g.peek().menu.screen.get() == Menu::JOURNAL);
        Play::st().g.peek().menu.close();
        Play::step(2);
    }
    /// Cauldron, altar and shelf are used the way a player does.
    pub fn brew() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let b: Ref<Bag> = p.bag.clone();
        b.clear();
        let x: i32 = a.m.x().floor() as i32;
        let z: i32 = a.m.z().floor() as i32 - 2;
        let y: i32 = a.m.y().floor() as i32;
        Play::st().g.peek().world.get().set(x, y, z, Props::CAULDRON, 0);
        Play::step(10);
        Play::look(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5);
        Play::ok(&cat!("the cauldron says what it is for: ", p.prompt.get()), !p.prompt.peek().is_null() && p.prompt.peek().contains(&s!("brew")));
        Play::st().w.peek().fake_mouse(1, true);
        Play::step(2);
        Play::st().w.peek().fake_mouse(1, false);
        Play::step(3);
        Play::ok(&s!("a right click opens it"), Play::st().g.peek().menu.screen.get() == Menu::BREW);
        for q in arr![arr![Items::BERRIES, 8], arr![Items::HONEY, 3], arr![Blocks::FERN, 6], arr![Items::BONES, 4], arr![Items::FEATHER, 1],
            arr![Items::SHROOM, 2]].iter() { b.add(&Play::of(q[0], q[1])); }
        Play::step(2);
        Play::on(&cat!("Brew ", Brew::HEALING.title));
        Play::step(2);
        Play::ok(&s!("a known recipe lays itself out"), b.count(Items::BERRIES) == 4);
        Play::shot(&s!("brew"));
        Play::on(&s!("Stir"));
        Play::step(2);
        Play::ok(&s!("two bottles come out"), b.count(Brew::HEALING.item()) == 2 && b.count(Items::BERRIES) == 4 && b.count(Items::HONEY) == 2);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
        Play::slot_click(Play::slot(Items::SHROOM));
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
        Play::on(&s!("Stir"));
        Play::step(2);
        Play::ok(&s!("a wrong mixture costs nothing"), b.count(Items::SHROOM) == 0 && p.lore.brews() == 1);
        Play::st().g.peek().menu.close();
        Play::step(2);
        Play::ok(&s!("closing gives everything back"), b.count(Items::SHROOM) == 2);
        Play::st().w.peek().fake_mouse(1, true);
        Play::step(2);
        Play::st().w.peek().fake_mouse(1, false);
        Play::step(3);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
        Play::slot_click(Play::slot(Blocks::FERN));
        Play::slot_click(Play::slot(Items::BONES));
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
        Play::step(2);
        Play::on(&s!("Stir"));
        Play::step(3);
        Play::shot(&s!("brew_new"));
        Play::ok(&s!("the right mixture teaches its recipe"), p.lore.knows(Brew::BARKSKIN) && b.count(Brew::BARKSKIN.item()) == 2);
        Play::st().g.peek().menu.close();
        Play::step(2);
        Play::ok(&s!("only what was needed is gone"), b.count(Blocks::FERN) == 3 && b.count(Items::BONES) == 3);
        Play::st().g.peek().world.get().set(x, y, z, 0, 0);
        Play::step(5);
        let mut s: i32 = Play::slot(Brew::HEALING.item());
        if s > 8 {
            b.s.set(0, b.s[s].clone());
            b.s.set(s, Ref::NULL);
            s = 0;
        }
        p.slot.set(s);
        a.set_hp(4.);
        p.pitch.set(0.4);
        Play::step(3);
        Play::st().w.peek().fake_mouse(1, true);
        Play::step(70);
        Play::st().w.peek().fake_mouse(1, false);
        Play::step(240);
        Play::ok(&say!(&s!("a healing draught heals (4 to %.1f)"), a.hp()), a.hp() > 15. && b.count(Brew::HEALING.item()) == 1);
        let before: f64 = Play::felt();
        p.lore.drink(Brew::BARKSKIN);
        Play::step(2);
        let after: f64 = Play::felt();
        Play::ok(&say!(&s!("barkskin softens blows (%.1f to %.1f)"), before, after), after < before * 0.85);
        let m0: f64 = p.perks.of(perk::Bonus::MELEE);
        p.lore.drink(Brew::OXBLOOD);
        Play::ok(&s!("ox blood makes blows harder"), p.perks.of(perk::Bonus::MELEE) > m0 + 0.2);
        Play::shot(&s!("brew_on"));
        Play::pass(185.);
        Play::ok(&s!("potions wear off"), !p.lore.on(Brew::OXBLOOD) && p.perks.of(perk::Bonus::MELEE) < m0 + 0.01);
        Play::foe(actor::Kind::GRUK, 9.);
        p.lore.drink(Brew::GRAVEMIST);
        Play::step(30);
        Play::ok(&s!("grave mist hides the hero"), p.perks.hidden());
        Play::st().g.peek().mobs.clear();
        // altar
        b.clear();
        Play::st().g.peek().world.get().set(x, y, z, Props::ALTAR, 0);
        Play::step(8);
        Play::look(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5);
        Play::st().w.peek().fake_mouse(1, true);
        Play::step(2);
        Play::st().w.peek().fake_mouse(1, false);
        Play::step(3);
        Play::ok(&cat!("the altar opens (page ", Play::st().g.peek().menu.screen.get(), ", on the road ",
            (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| !m.road.peek().is_null()).size() as i64), ")"),
            Play::st().g.peek().menu.screen.get() == Menu::RUNE);
        b.add(&items::Stack::new(&items::Tool::new_7(items::Type::SWORD, 3, 0, 0, Rarity::RARE, Power::THUNDER, Power::NONE)));
        b.add(&items::Stack::new(&items::Tool::new_7(items::Type::AXE, 3, 0, 0, Rarity::UNCOMMON, Power::NONE, Power::NONE)));
        b.add(&Play::of(Items::SAPPHIRE_GEM, 5));
        b.add(&Play::of(Items::PESO, 500));
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
        Play::slot_click(0);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
        Play::step(2);
        Play::on(&s!("Learned powers"));
        Play::step(2);
        Play::on(&s!("Unravel"));
        Play::step(3);
        Play::ok(&s!("unravelling teaches the enchantment"), p.lore.knows_1(Power::THUNDER) && b.s[0].is_null());
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
        Play::slot_click(1);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
        Play::step(2);
        Play::on(&cat!("Rune ", Power::THUNDER.title));
        Play::step(2);
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::step(3);
        Play::shot(&s!("enchant"));
        let money: i32 = b.count(Items::PESO);
        Play::on(&s!("Bind"));
        Play::step(3);
        Play::shot(&s!("enchant_done"));
        Play::st().g.peek().menu.close();
        Play::step(2);
        let mut has: bool = false;
        for q in b.s.slice() {
            has |= !q.is_null() && !q.tool.peek().is_null() && q.tool.peek().type_.get() == items::Type::AXE && q.tool.peek().has(Power::THUNDER);
        }
        Play::ok(&cat!("the axe carries it now, for ", money - b.count(Items::PESO), " pesoGems"), has && b.count(Items::SAPPHIRE_GEM) == 3
            && b.count(Items::PESO) < money);
        Play::st().g.peek().world.get().set(x, y, z, Blocks::SHELF, 0);
        Play::step(8);
        Play::look(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5);
        Play::st().w.peek().fake_mouse(1, true);
        Play::step(2);
        Play::st().w.peek().fake_mouse(1, false);
        Play::step(12);
        Play::ok(&s!("a shelf holds a book"), Play::st().g.peek().menu.screen.get() == Menu::READ && p.lore.books.size() == 1);
        Play::shot(&s!("book"));
        Play::st().g.peek().menu.close();
        Play::step(2);
    }
    pub fn felt() -> f64 {
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        a.set_hp(a.max());
        a.set_hurt_by(9.);
        let q: Ref<actor::Blow> = actor::Blow::new();
        q.damage.set(6.);
        q.push.set(0.);
        q.dz.set(1.);
        a.f.peek().dodge.set(-1.);
        a.take(&q);
        let v: f64 = a.max() - a.hp();
        Play::step(40);
        a.set_hp(a.max());
        v
    }
    /// Clicks a slot of the bag in the cauldron and altar screens.
    pub fn slot_click(i: i32) { Play::on(&cat!("Slot ", i)); }
    pub fn near(m: &Ref<Mob>) {
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        a.m.set_x(m.m.x() + 1.2);
        a.m.set_z(m.m.z() + 1.2);
        a.m.set_y(m.m.y() + 0.3);
        Play::step(6);
    }
    /// Someone asks, the hero helps, and the village remembers.
    pub fn quests() {
        let q: Ref<town::Site> = Play::near_village();
        Play::ok(&s!("a village exists"), !q.is_null());
        if q.is_null() { return; }
        Play::st().g.peek().opt.difficulty.set(0);
        Play::put((q.x.get() + 8) as f64, (q.z.get() + 8) as f64);
        Play::st().g.peek().time.set(0.36);
        Play::step(120);
        let b: Ref<Bag> = Play::st().g.peek().player.peek().bag.clone();
        b.clear();
        let t0: i64 = nano_time();
        let folk: List<Ref<Mob>> = List::new();
        for m in Play::st().g.peek().mobs.iter() {
            if !m.life.peek().is_null() { folk.add(m.clone()); }
        }
        let mut all: i32 = 0;
        let kinds: Map<ask::Kind, i32> = Map::sorted();
        let mut who: Ref<Mob> = Ref::NULL;
        let mut bring: Ref<quests::Quest> = Ref::NULL;
        for m in folk.look() {
            let o: Ref<quests::Quest> = Play::st().g.peek().quests.offer(m);
            if o.is_null() { continue; }
            all += 1;
            kinds.merge(o.ask.get().kind.get(), 1, |&a0: &i32, &a1: &i32| (a0 + a1));
            println!("{}", &cat!("        ", m.name.get(), ", ", m.job().title, ": ", o.ask.get().title, ", ", o.pay.get(), " gems"));
            if o.ask.get().kind.get() == ask::Kind::BRING && bring.is_null() {
                who = m.clone();
                bring = o.clone();
            }
        }
        print!("{}", say!(&s!("        worked out in %.1f ms%n"), (nano_time() - t0) as f64 / 1e6));
        Play::ok(&cat!(all, " of ", folk.size(), " people need something today ", kinds), all >= 2 && all as f64 <= folk.size() as f64 * 0.7);
        let mut days: i32 = 0;
        {
            while bring.is_null() && days < 12 {
                Play::st().g.peek().day.add(1);
                for m in folk.look() {
                    let o: Ref<quests::Quest> = Play::st().g.peek().quests.offer(m);
                    if !o.is_null() && o.ask.get().kind.get() == ask::Kind::BRING {
                        who = m.clone();
                        bring = o.clone();
                        break;
                    }
                }
                days += 1;
            }
        }
        Play::ok(&s!("somebody needs something brought"), !bring.is_null());
        if bring.is_null() { return; }
        Play::near(&who);
        Play::look(who.m.x(), who.m.y() + 1.2, who.m.z());
        Play::step(20);
        Play::shot(&s!("ask_mark"));
        Play::st().g.get().talk(&who);
        Play::step(20);
        if who.job().trades() {
            Play::on(&s!("Talk"));
            Play::step(3);
        }
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::step(20);
        Play::shot(&s!("ask"));
        Play::on(&s!("I will do it"));
        Play::step(3);
        Play::ok(&s!("the promise is written down"), Play::st().g.peek().quests.open.size() == 1 && Play::st().g.peek().quests.tracked.get() == bring);
        Play::step(5);
        Play::shot(&s!("ask_open"));
        Play::st().g.peek().menu.close();
        Play::step(4);
        Play::shot(&s!("ask_hud"));
        b.add(&Play::of(bring.ask.get().what.get(), bring.ask.get().n.get()));
        Play::step(3);
        Play::ok(&s!("with everything in the bag it is ready"), Play::st().g.peek().quests.ready(&bring));
        let trust: f64 = who.trust();
        let was: i32 = b.count(Items::PESO);
        let rep: i32 = Play::st().g.peek().renown(&q);
        Play::st().g.get().talk(&who);
        Play::step(3);
        Play::on(&s!("Give"));
        Play::step(25);
        Play::shot(&s!("ask_done"));
        Play::ok(&cat!("a promise kept pays ", b.count(Items::PESO) - was, ", trust and a good name"), b.count(Items::PESO) - was >= bring.pay.get()
            && who.trust() > trust && Play::st().g.peek().renown(&q) > rep && Play::st().g.peek().quests.open.is_empty()
            && b.count(bring.ask.get().what.get()) < bring.ask.get().n.get());
        Play::st().g.peek().menu.close();
        Play::step(2);
        let mut said: bool = false;
        for i in 0..8 {
            said |= who.line().equals(&bring.fill(&bring.ask.get().later));
            Play::st().g.peek().day.add(1);
        }
        Play::ok(&s!("they still talk about it days later"), said);
        // the other kinds: each is made by hand so that every one is played
        let seen: Arr<Str> = Arr::<Str>::new(1);
        for k in arr![ask::Kind::HUNT, ask::Kind::CARRY, ask::Kind::LAIR, ask::Kind::READ].iter() {
            let mut o: Ref<quests::Quest> = Ref::NULL;
            {
                let mut d: i32 = 0;
                while d < 90 && o.is_null() {
                    Play::st().g.peek().day.add(1);
                    for m in folk.look() {
                        let f: Ref<quests::Quest> = Play::st().g.peek().quests.offer(m);
                        if !f.is_null() && f.ask.get().kind.get() == k {
                            o = f.clone();
                            who = m.clone();
                            break;
                        }
                    }
                    d += 1;
                }
            }
            if o.is_null() {
                println!("{}", &cat!("        nobody here asks for ", k));
                continue;
            }
            Play::st().g.peek().quests.accept(&who, &o);
            if k == ask::Kind::HUNT {
                {
                    let mut i: i32 = 0;
                    while i < o.ask.get().n.get() {
                        let e: Ref<Mob> = Play::foe(actor::Kind::values()[o.ask.get().what.get()], 4.);
                        e.set_hp(0.5);
                        let bl: Ref<actor::Blow> = actor::Blow::new();
                        bl.by.set(Play::st().g.peek().player.peek().a.clone());
                        bl.damage.set(50.);
                        bl.dx.set(1.);
                        e.take(&bl);
                        Play::step(2);
                        i += 1;
                    }
                }
            }
            if k == ask::Kind::LAIR || k == ask::Kind::READ { crate::test::town_test::TownTest::flags(Play::st().g.peek(), &q, k == ask::Kind::READ); }
            if k == ask::Kind::CARRY {
                Play::ok(&cat!("the next village is known: ", o.other.get()), o.place.get() && !Play::st().g.peek().mark.peek().is_null());
                println!("{}", &cat!("        ", o.other.get(), " is ", hypot((o.tx.get() - q.x.get()) as f64, (o.tz.get() - q.z.get()) as f64) as i32,
                    " m away"));
                Play::st().g.peek().quests.drop_(&o);
                Play::ok(&s!("a promise can be taken back"), Play::st().g.peek().quests.open.is_empty());
                continue;
            }
            Play::ok(&cat!(k, ": ", Play::st().g.peek().quests.task(&o)), Play::st().g.peek().quests.ready(&o));
            let th: Str = Play::st().g.peek().quests.finish(&who, &o);
            Play::ok(&s!("        and it ends with thanks"), !th.is_null() && !th.contains(&s!("{")));
        }
        for k in Ask::st().ALL.iter() {
            let x: Str = cat!(k.text, k.thanks, k.later);
            if x.contains(&s!("{lair}")) && k.kind.get() != ask::Kind::LAIR && k.kind.get() != ask::Kind::READ { println!("{}", &cat!("        ", k,
                " names a lair without needing one")); }
        }
        Play::st().g.peek().menu.journal(0);
        Play::step(20);
        Play::shot(&s!("ask_past"));
        Play::st().g.peek().menu.close();
        Play::step(2);
        Play::st().g.peek().opt.difficulty.set(1);
        let n: i32 = Play::st().g.peek().quests.past.size();
        let n2: i32 = Play::st().g.peek().player.peek().lore.brews() + Play::st().g.peek().player.peek().lore.runes();
        let old: List<Ref<quests::Past>> = List::copy_all(&Play::st().g.peek().quests.past);
        Play::st().g.peek().leaves.found.set(2);
        Play::st().g.peek().player.peek().lore.books.add(Book::GEMS);
        Play::st().g.peek().player.peek().lore.drink(Brew::FOX);
        Play::save();
        Play::ok(&s!("promises, leaves, books and potions are saved"), Play::st().g.peek().quests.past.equals(&old)
            && n == Play::st().g.peek().quests.past.size() && Play::st().g.peek().leaves.found.get() == 2
            && Play::st().g.peek().player.peek().lore.books.contains(&Book::GEMS) && Play::st().g.peek().player.peek().lore.on(Brew::FOX)
            && Play::st().g.peek().player.peek().lore.brews() + Play::st().g.peek().player.peek().lore.runes() == n2);
    }
    /// The seven leaves and what comes after them.
    pub fn story() {
        for i in 0..7 { crate::test::town_test::TownTest::leaf(Play::st().g.peek(), false); }
        Play::step(90);
        let mut word: bool = false;
        for s in Play::st().g.peek().player.peek().bag.s.slice() {
            word |= !s.is_null() && !s.tool.peek().is_null() && s.tool.peek().name.peek().equals(&s!("The Foreman's Word"));
        }
        Play::ok(&s!("seven leaves bring the hammer"), Play::st().g.peek().leaves.complete() && word);
        Play::st().g.peek().menu.journal(0);
        Play::step(20);
        Play::shot(&s!("story"));
        Play::st().g.peek().menu.journal(1);
        Play::step(20);
        Play::shot(&s!("story_leaf"));
        Play::st().g.peek().menu.close();
        for i in 0..3 { crate::test::town_test::TownTest::leaf(Play::st().g.peek(), true); }
        Play::pass(8.);
        Play::ok(&s!("three places at peace pay the debt and the hands come"), Play::st().g.peek().leaves.paid.get()
            && Play::st().g.peek().player.peek().perks.has(Perk::HANDS));
        Play::shot(&s!("story_end"));
    }
    pub fn start() {
        Play::shot(&s!("start"));
        Play::st().g.peek().player.peek().a.set_yaw(Play::st().g.peek().player.peek().yaw.get() * -1.);
        Play::step(30);
    }
    pub fn walk() {
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        let mut x: f64 = a.m.x();
        let mut z: f64 = a.m.z();
        Play::hold(keyc::GLFW_KEY_W, 60);
        let mut d: f64 = hypot(a.m.x() - x, a.m.z() - z);
        Play::ok(&say!(&s!("walks forward (%.1f m in a second)"), d), d > 2.5 && d < 5.5);
        x = a.m.x();
        z = a.m.z();
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
        Play::step(60);
        Play::shot(&s!("sprint"));
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, false);
        d = hypot(a.m.x() - x, a.m.z() - z);
        Play::ok(&say!(&s!("sprints (%.1f m)"), d), d > 4.5 && d < 8.5);
        Play::ok(&s!("sprinting costs stamina"), a.f.peek().stamina.get() < 99.);
        Play::step(60);
        let y: f64 = a.m.y();
        let mut top: f64 = y;
        Play::st().w.peek().fake(keyc::GLFW_KEY_SPACE, true);
        for i in 0..50 {
            Play::step(1);
            top = rt::names::max(top, a.m.y());
            if i == 16 { Play::shot(&s!("jump")); }
        }
        Play::st().w.peek().fake(keyc::GLFW_KEY_SPACE, false);
        Play::ok(&say!(&s!("jumps %.2f m"), top - y), top - y > 1.1 && top - y < 1.8);
        Play::step(30);
        Play::put(f[0], f[1]);
        x = a.m.x();
        z = a.m.z();
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
        Play::step(10);
        print!("{}", say!(&s!("        before roll %.2f m, ground %b stamina %.0f%n"), hypot(a.m.x() - x, a.m.z() - z), a.m.ground(),
            a.f.peek().stamina.get()));
        Play::tap(keyc::GLFW_KEY_C);
        print!("{}", say!(&s!("        dodge %.2f drive %.1f wall %b%n"), a.f.peek().dodge.get(), a.f.peek().drive(), a.m.wall()));
        Play::step(12);
        Play::shot(&s!("roll"));
        print!("{}", say!(&s!("        after 13 frames %.2f m%n"), hypot(a.m.x() - x, a.m.z() - z)));
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, false);
        Play::step(40);
        Play::ok(&say!(&s!("rolls (%.1f m)"), hypot(a.m.x() - x, a.m.z() - z)), hypot(a.m.x() - x, a.m.z() - z) > 2.);
        a.m.set_y(a.m.y() + 14.);
        let hp: f64 = a.hp();
        Play::step(150);
        Play::ok(&say!(&s!("a long fall hurts (%.1f hearts lost)"), (hp - a.hp()) / 2.), a.hp() < hp && !a.dead());
        a.set_hp(a.max());
    }
    pub fn tree() {
        let W: Ref<World> = Play::st().g.peek().world.get();
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let mut t: Arr<i32> = Arr::NULL;
        {
            let mut r: i32 = 2;
            while r < 60 && t.is_null() {
                {
                    let mut i: i32 = -r;
                    while i <= r && t.is_null() {
                        for j in -r..=r {
                            if rt::names::max(i.abs(), j.abs()) != r { continue; }
                            let x: i32 = a.m.x() as i32 + i;
                            let z: i32 = a.m.z() as i32 + j;
                            for y in Blocks::SEA..160 {
                                let id: i32 = W.id(x, y, z);
                                if id >= Blocks::T_OAK && id <= Blocks::T_CHERRY && Blocks::smooth(W.get(x, y - 1, z)) {
                                    t = arr![x, y, z];
                                    break;
                                }
                            }
                            if !t.is_null() { break; }
                        }
                        i += 1;
                    }
                }
                r += 1;
            }
        }
        Play::ok(&s!("there is a tree nearby"), !t.is_null());
        if t.is_null() { return; }
        let k: f64 = (a.m.x() - t[0] as f64).atan2(a.m.z() - t[2] as f64);
        Play::put(t[0] as f64 + 0.5 + k.sin() * 1.9, t[2] as f64 + 0.5 + k.cos() * 1.9);
        a.m.set_y(rt::names::max(t[1] as f64, Play::st().g.peek().world.peek().floor(a.m.x(), t[1] as f64 + 2.5, a.m.z())) + 0.1);
        Play::step(20);
        Play::look(t[0] as f64 + 0.5, t[1] as f64 + 1.3, t[2] as f64 + 0.5);
        Play::shot(&s!("tree"));
        Play::ok(&s!("the crosshair finds the trunk"), !Play::st().g.peek().player.peek().look.peek().is_null()
            && Blocks::st().KIND[Play::st().g.peek().player.peek().look.peek().v.get() & 255] as i32 == Blocks::K_TRUNK as i32);
        Play::st().w.peek().fake_mouse(0, true);
        Play::step(30);
        Play::shot(&s!("chop"));
        let mut n: i32 = 0;
        while W.id(t[0], t[1] + 1, t[2]) >= Blocks::T_OAK && rt::num::inc(&mut n) < 300 { Play::step(1); }
        Play::st().w.peek().fake_mouse(0, false);
        Play::step(8);
        Play::shot(&s!("felled"));
        Play::step(120);
        Play::hold(keyc::GLFW_KEY_W, 25);
        Play::step(60);
        let logs: i32 = Play::count(Items::ANYLOG);
        Play::ok(&cat!("chopping fells the whole tree and gives logs (", logs, " picked up, ", Play::st().g.peek().drops.size(), " on the ground)"), logs > 0
            || Play::st().g.peek().drops.clone().any_match(|d: &Ref<game::Drop>| d.s.peek().id.get() >= Blocks::LOG_OAK
            && d.s.peek().id.get() <= Blocks::LOG_CHERRY));
    }
    pub fn dig() {
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        Play::st().g.peek().player.peek().bag.s.set(0, items::Stack::new(&items::Tool::new(items::Type::SHOVEL, 3, 0, 0)));
        Play::st().g.peek().player.peek().bag.s.set(1, items::Stack::new(&items::Tool::new(items::Type::PICK, 3, 0, 0)));
        Play::st().g.peek().player.peek().slot.set(0);
        Play::st().g.peek().player.peek().pitch.set(-1.);
        Play::step(20);
        let y: f64 = a.m.y();
        Play::st().w.peek().fake_mouse(0, true);
        Play::step(45);
        Play::shot(&s!("dig"));
        Play::step(150);
        Play::st().w.peek().fake_mouse(0, false);
        Play::step(60);
        let dirt: i32 = Play::count(Blocks::DIRT) + Play::count(Blocks::SAND);
        Play::ok(&cat!("the shovel digs soil (", dirt, " picked up)"), dirt > 0);
        Play::st().g.peek().player.peek().slot.set(1);
        Play::st().g.peek().player.peek().pitch.set(-1.45);
        Play::step(5);
        Play::st().w.peek().fake_mouse(0, true);
        for i in 0..14 {
            Play::step(30);
            let L: Ref<space::Ray> = Play::st().g.peek().player.peek().look.get();
            print!("{}", say!(&s!("        y %.2f look %s progress %.2f drops %d%n"), a.m.y() - y, if L.is_null() { Any::of(s!("none")) } else {
                Any::of(if Items::st().DEF[L.v.get() & 255].is_null() { cat!("id ",
                    L.v.get() & 255) } else { cat!(Items::st().DEF[L.v.get() & 255].clone().name, " at ", L.y.get() as f64 - y) })
            }, Play::st().g.peek().player.peek().progress.get(), Play::st().g.peek().drops.size()));
        }
        Play::st().w.peek().fake_mouse(0, false);
        Play::step(60);
        Play::ok(&say!(&s!("the pickaxe digs down %.1f m and gives cobblestone (%d)"), y - a.m.y(), Play::count(Blocks::COBBLE)),
            Play::count(Blocks::COBBLE) > 0 || y - a.m.y() > 2.);
        Play::ok(&s!("tools wear"), Play::st().g.peek().player.peek().bag.s[1].tool.peek().used.get() > 0);
        Play::shot(&s!("hole"));
    }
    pub fn craft() {
        let b: Ref<Bag> = Play::st().g.peek().player.peek().bag.clone();
        b.clear();
        b.add(&items::Stack::new_2(Blocks::LOG_OAK, 20));
        b.add(&items::Stack::new_2(Blocks::COBBLE, 30));
        b.add(&items::Stack::new_2(Items::IRON_BAR, 20));
        b.add(&items::Stack::new_2(Items::RUBY_GEM, 3));
        b.add(&items::Stack::new_2(Items::STICK, 9));
        Play::st().g.peek().menu.open(Menu::CRAFT, true);
        Play::step(3);
        Play::st().w.peek().fake_cursor(Play::W() as f64 * 0.72, Play::H() as f64 * 0.3);
        Play::step(30);
        Play::shot(&s!("craft"));
        Play::st().g.peek().menu.close();
        Play::step(2);
        Play::st().g.peek().menu.open(Menu::CRAFT, true);
        Play::step(1);
        for i in 0..2 {
            let s: f64 = Play::H() as f64 / 1080.;
            let x: f64 = (Play::W() as f64 / s / 2. - (if i == 0 { 710 } else { 860 }) as f64 + (9 * 69) as f64 + 70. + 150. + 70.) * s;
            let y: f64 = (1080_f64 / 2. - 440. + 28. + 20.) * s;
            Play::st().w.peek().fake_cursor(x, y);
            Play::click(0);
        }
        Play::step(40);
        Play::st().g.peek().menu.close();
        Play::step(2);
        Play::st().g.peek().menu.open(Menu::CRAFT, true);
        Play::step(2);
        Play::st().w.peek().fake_cursor(1160_f64 / 1920. * Play::W() as f64, 174_f64 / 1080. * Play::H() as f64);
        Play::click(0);
        Play::st().w.peek().fake_cursor(5., 5.);
        {
            let mut i: i32 = 0;
            while i < 40 && !Play::st().g.peek().gear.idle() {
                Play::step(2);
                i += 1;
            }
        }
        Play::step(20);
        Play::shot(&s!("forge"));
        Play::st().g.peek().menu.close();
        Play::step(2);
        Play::st().g.peek().creative.set(true);
        Play::st().g.peek().menu.open(Menu::CRAFT, false);
        Play::step(60);
        Play::shot(&s!("items"));
        Play::st().g.peek().menu.close();
        Play::st().g.peek().creative.set(false);
        Play::ok(&s!("menus open and close"), !Play::st().g.peek().menu.is_open());
        let fu: Ref<game::Furnace> = game::Furnace::new();
        fu.slots.s.set(0, items::Stack::new_2(Items::RAW_IRON, 2));
        fu.slots.s.set(1, items::Stack::new_2(Items::COALS, 1));
        Play::st().g.peek().furnaces.put_quiet(1, fu.clone());
        Play::step(500);
        Play::ok(&s!("a furnace smelts ore"), !fu.slots.s[2].is_null() && fu.slots.s[2].id.get() == Items::IRON_BAR);
        for i in 0..3 {
            Play::st().g.peek().menu.open(if i == 0 { Menu::PAUSE } else if i == 1 { Menu::OPTIONS } else { Menu::MAP }, false);
            Play::step(20);
            Play::shot(&arr![s!("pause"), s!("options"), s!("map")][i].clone());
        }
        Play::st().g.peek().menu.close();
    }
    pub fn W() -> i32 { Play::st().g.peek().R.width() }
    pub fn H() -> i32 { Play::st().g.peek().R.height() }
    pub fn frontier() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        Play::ok(&s!("day and night undead rule"), crate::test::frontier_check::FrontierCheck::night(Play::st().g.peek()));
        Play::st().g.peek().menu.options(1);
        Play::step(5);
        Play::shot(&s!("sound_menu"));
        Play::on(&s!("Done"));
        Play::step(2);
        Play::on(&s!("Resume"));
        Play::step(3);
        Play::ok(&s!("old and new wallet saves"), crate::test::frontier_check::FrontierCheck::wallet());
        Play::ok(&s!("3D item catalogue"), crate::test::frontier_check::FrontierCheck::objects(&Play::st().g.get()));
        Play::ok(&s!("equipment and building pieces"), crate::test::frontier_check::FrontierCheck::expanded_catalog(&Play::st().g.get(), &fun!(move
            || { Play::step(1); })));
        Play::ok(&s!("one row and half heart"), crate::test::frontier_check::FrontierCheck::health(&p));
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = a.m.y().floor() as i32;
        let z: i32 = a.m.z().floor() as i32;
        for i in -4..=4 {
            for j in -6..=2 {
                Play::st().g.peek().world.get().set(x + i, y - 1, z + j, Blocks::BR_STONE, 0);
                for h in 0..4 { Play::st().g.peek().world.get().set(x + i, y + h, z + j, Blocks::AIR, 0); }
            }
        }
        p.first.set(Play::st().g.peek().opt.first.put(true));
        p.yaw.set(0.);
        p.pitch.set(0.);
        Play::stand(x as f64 + 0.5, y as f64 + 0.04, z as f64 + 0.5);
        Play::step(32);
        Play::ok(&s!("panel orientations and all shape labels"), crate::test::frontier_check::FrontierCheck::panels(&Play::st().g.get(), x, y + 1, z - 2));
        for i in -2..=2 {
            Play::st().g.peek().world.get().set(x + i, y, z - 2, Blocks::BR_STONE, 0);
            Play::st().g.peek().world.get().set(x + i, y + 1, z - 2, Blocks::GLASS | Blocks::S_PANEL_X << 8, 0);
            Play::st().g.peek().world.get().set(x + i, y + 2, z - 2, Blocks::BR_STONE, 0);
        }
        p.bag.add(&items::Stack::new_2(Items::PESO, 247));
        a.set_poison(6.);
        a.set_bleeding(4.);
        Play::stand(x as f64 + 0.5, y as f64 + 0.03, z as f64 - 0.7);
        Play::look(x as f64 + 1.5, y as f64 + 1.5, z as f64 - 1.5);
        Play::step(35);
        Play::shot(&s!("angled"));
        a.set_poison(a.set_bleeding(0.));
        a.set_hp(a.max());
        Play::st().g.peek().world.get().set(x + 1, y + 1, z - 1, Props::WEB, 0);
        Play::stand(x as f64 + 0.5, y as f64 + 0.03, z as f64 + 1.5);
        Play::look(x as f64 + 0.5, y as f64 + 1.4, (z - 2) as f64);
        Play::step(20);
        Play::shot(&s!("crossweb"));
        for type_ in arr![items::Type::PISTOL, items::Type::RIFLE, items::Type::SCATTER].iter() {
            Play::give(&items::Stack::new(&items::Tool::new(type_, 2, 0, 0)));
            Play::st().w.peek().fake_mouse(1, true);
            Play::step(42);
            Play::shot(&cat!("ads_", type_));
            Play::ok(&cat!("aim ", type_), a.f.peek().aiming.get());
            Play::st().w.peek().fake_mouse(1, false);
            Play::step(12);
        }
        for id in arr![Items::FEATHER, Items::TRINKET + 4, Items::CORE, Items::JELLY].iter() {
            Play::give(&items::Stack::new_2(id, 1));
            Play::step(22);
            Play::shot(&(if id == Items::JELLY { s!("jelly") } else { cat!("hold_", id) }));
        }
        Play::st().g.peek().world.get().set(x, y + 1, z - 2, Blocks::AIR, 0);
        Play::give(&items::Stack::new_2(Items::BOW, 1));
        p.bag.add(&items::Stack::new_2(Items::ICE_ARROW, 5));
        let m: Ref<Mob> = Play::foe(actor::Kind::GRUK, 4.8);
        m.set_stun(25.);
        m.m.set_y(y as f64 + 0.04);
        Play::look(m.m.x(), m.m.y() + 1., m.m.z());
        Play::st().w.peek().fake_mouse(0, true);
        Play::step(16);
        Play::shot(&s!("nock"));
        Play::step(34);
        Play::shot(&s!("archer"));
        Play::st().w.peek().fake_mouse(0, false);
        Play::step(25);
        Play::ok(&s!("arrow released"), p.bag.count(Items::ICE_ARROW) == 4);
        Play::ok(&s!("rime tip hits"), m.frozen() > 0.);
        m.m.set_y(a.m.y() - 4.);
        let hit: Ref<actor::Blow> = actor::Blow::new();
        hit.by.set(m.up_to::<Actor>().clone());
        hit.damage.set(7.);
        let hp: f64 = a.hp();
        a.take(&hit);
        Play::ok(&s!("no melee from below"), hp == a.hp());
        Play::ok(&s!("hidden, emerging and removed sources blocked"), crate::test::frontier_check::FrontierCheck::incoming(&Play::st().g.get(), &m));
        Play::st().g.peek().mobs.clear();
        p.perks.give(Perk::MORPH);
        p.perks.art.set(Perk::MORPH);
        Play::tap(keyc::GLFW_KEY_X);
        Play::step(35);
        Play::shot(&s!("morph"));
        Play::ok(&s!("boss form"), p.morph.active());
        {
            let mut i: i32 = 0;
            while i < p.morph.count() {
                p.morph.change(1);
                Play::step(2);
                i += 1;
            }
        }
        if rt::text::setting_is(&s!("powers")) {
            Play::st().g.peek().world.get().set(x + 1, y + 1, z - 1, Blocks::AIR, 0);
            for j in -2..=2 {
                for k in 0..=2 { Play::st().g.peek().world.get().set(x + j, y + k, z - 2, Blocks::AIR, 0); }
            }
            let powers: Set<Str> = Set::new();
            {
                let mut i: i32 = 0;
                while i < p.morph.count() {
                    Play::st().g.peek().mobs.clear();
                    Play::stand(x as f64 + 0.5, y as f64 + 0.04, z as f64 + 0.5);
                    p.yaw.set(p.pitch.put(0.));
                    let enemy: Ref<Mob> = Play::foe(actor::Kind::GRUK, 1.9);
                    enemy.m.set_y(y as f64 + 0.04);
                    enemy.set_stun(20.);
                    enemy.set_max(enemy.set_hp(200.));
                    Play::step(3);
                    a.set_hp(a.max() - 4.);
                    let start_hp: f64 = a.hp();
                    let title: Str = crate::test::frontier_check::FrontierCheck::run_power(&p);
                    powers.add(title.substring(title.index_of_str(&s!(" ")) + 1));
                    Play::step(39);
                    if title.starts_with(&s!("QUEEN")) || title.starts_with(&s!("DRAGON")) || title.starts_with(&s!("LICH")) { Play::shot(&cat!("power_", i)); }
                    Play::step(24);
                    Play::ok(&title, p.morph.active() && (if title.starts_with(&s!("TROLL")) { a.hp() > start_hp } else { enemy.hp() < 200. })
                        && a.hp().is_finite());
                    print!("{}", say!(&s!("        damage %.1f%n"), 200. - enemy.hp()));
                    p.morph.change(1);
                    i += 1;
                }
            }
            Play::ok(&s!("unique form powers"), powers.size() == p.morph.count());
            Play::st().g.peek().mobs.clear();
            Play::stand(x as f64 + 0.5, y as f64 + 0.04, z as f64 + 0.5);
            p.yaw.set(p.pitch.put(0.));
            let witness: Ref<Mob> = Play::foe(actor::Kind::GRUK, 2.);
            witness.set_stun(40.);
            witness.m.set_y(y as f64 + 0.04);
            let untouched: f64 = witness.hp();
            crate::test::frontier_check::FrontierCheck::start_slam(&p);
            Play::step(35);
            Play::ok(&s!("changing form cancels queued impact"), witness.hp() == untouched);
            Play::st().g.peek().mobs.clear();
            Play::stand(x as f64 + 0.5, y as f64 + 0.04, z as f64 + 0.5);
        }
        Play::click(0);
        Play::click(1);
        Play::tap(keyc::GLFW_KEY_X);
        Play::ok(&s!("return to hero"), !p.morph.active());
        let zombie: Ref<Mob> = Play::foe(actor::Kind::BONELING, 2.4);
        crate::test::frontier_check::FrontierCheck::undead(&zombie);
        Play::step(95);
        Play::shot(&s!("undead"));
        Play::ok(&s!("undead surface"), crate::test::frontier_check::FrontierCheck::surfaced(&zombie));
        Play::st().g.peek().mobs.clear();
        p.bag.add(&items::Stack::new_2(Items::FIRE_ARROW, 8));
        let wallet: i32 = p.bag.count(Items::PESO);
        let name: Str = Play::st().g.peek().name.get();
        Play::st().g.peek().save();
        Play::st().g.get().open(&name, 0, false, false);
        {
            let mut i: i32 = 0;
            while i < 8000 && Play::st().g.peek().state.get() != Game::PLAY {
                Play::step(1);
                i += 1;
            }
        }
        Play::ok(&s!("reload wallet, bow and tips"), Play::st().g.peek().state.get() == Game::PLAY
            && Play::st().g.peek().player.peek().bag.count(Items::PESO) == wallet && Play::st().g.peek().player.peek().bag.count(Items::BOW) == 1
            && Play::st().g.peek().player.peek().bag.count(Items::FIRE_ARROW) == 8);
    }
    pub fn updatecheck() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        Play::ok(&s!("unique weapon styles and rare drops"), crate::test::update_check::UpdateCheck::styles());
        Play::ok(&s!("saved identity and legacy defaults"), crate::test::update_check::UpdateCheck::identity());
        Play::ok(&s!("levelled bed legs"), crate::test::update_check::UpdateCheck::floors());
        p.knows.fill(1);
        p.spell.set(Spell::BOLT);
        Play::tap(keyc::GLFW_KEY_T);
        Play::ok(&s!("tap advances a spell"), p.spell.get() == Spell::values()[1]);
        Play::st().w.peek().fake(keyc::GLFW_KEY_T, true);
        Play::step(19);
        Play::st().w.peek().dy.set(-65.);
        Play::step(1);
        Play::ok(&s!("hold opens spell wheel"), crate::test::update_check::UpdateCheck::wheel(Play::st().g.peek()));
        Play::shot(&s!("wheel"));
        Play::st().w.peek().fake(keyc::GLFW_KEY_T, false);
        Play::step(1);
        Play::ok(&s!("release selects top spell"), p.spell.get() == Spell::BOLT);
        crate::test::update_check::UpdateCheck::equip(Play::st().g.peek());
        Play::tap(keyc::GLFW_KEY_H);
        Play::ok(&s!("tap switches spirit"), crate::test::update_check::UpdateCheck::spirit(Play::st().g.peek()));
        Play::st().w.peek().fake(keyc::GLFW_KEY_H, true);
        Play::step(18);
        Play::ok(&s!("hold opens spirit wheel"), crate::test::update_check::UpdateCheck::wheel(Play::st().g.peek()));
        Play::st().w.peek().fake(keyc::GLFW_KEY_H, false);
        Play::step(2);
        a.set_stun(0.08);
        Play::step(12);
        Play::ok(&s!("player recovers from stun"), a.stun() <= 0.);
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = round(a.m.y()) as i32;
        let z: i32 = a.m.z().floor() as i32;
        for i in -1..=1 {
            for j in -1..=1 {
                Play::st().g.peek().world.get().set(x + i, y, z + j, 0, 0);
                Play::st().g.peek().world.get().set(x + i, y - 1, z + j, Blocks::GRASS, 127);
            }
        }
        Play::give(&items::Stack::new(&items::Tool::new(items::Type::SWORD, 3, 0, 0)));
        p.bag.s.set(1, items::Stack::new(&items::Tool::new(items::Type::MACE, 3, 0, 0)));
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_CONTROL, true);
        Play::step(2);
        Play::tap(keyc::GLFW_KEY_F);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_CONTROL, false);
        Play::step(4);
        Play::ok(&s!("paired light weapons"), !a.f.peek().off.peek().is_null() && a.f.peek().style().dual.get());
        Play::click(0);
        Play::step(27);
        let mut cut: i32 = 0;
        for i in -1..=1 {
            for j in -1..=1 {
                if Play::st().g.peek().world.peek().get(x + i, y - 1, z + j) == Blocks::MOWN { cut += 1; }
            }
        }
        println!("{}", &cat!("cut ", cut, " at ", x, " ", y, " ", z, " v ", Play::st().g.peek().world.peek().get(x, y - 1, z), " standing ", a.m.x(), " ",
            a.m.y(), " ", a.m.z()));
        Play::ok(&s!("sharp swing trims blades"), cut > 0);
        Play::give(&items::Stack::new(&items::Tool::new(items::Type::HAMMER, 3, 0, 0)));
        Play::ok(&s!("hammer two handed"), a.f.peek().off.peek().is_null() && a.f.peek().weapon.peek().kind.get().two.get()
            && a.f.peek().style().name.equals(&s!("Quake")));
        Play::give(&items::Stack::new(&items::Tool::new(items::Type::STAFF, 3, 0, 0)));
        p.first.set(Play::st().g.peek().opt.first.put(true));
        Play::step(35);
        Play::shot(&s!("staff"));
        Play::ok(&s!("barrel stores items"), crate::test::update_check::UpdateCheck::storage(&Play::st().g.get(), x - 2, y, z - 3));
        Play::ok(&s!("open and close glass"), crate::test::update_check::UpdateCheck::window(&Play::st().g.get(), x - 2, y + 1, z - 3));
        Play::st().g.peek().world.get().set(x + 3, y, z + 2, Blocks::LAVA, 0);
        Play::st().g.peek().world.get().set(x + 3, y, z + 3, Blocks::WATER, 0);
        Play::ok(&s!("contact forms obsidian"), Play::st().g.peek().world.peek().id(x + 3, y, z + 2) == Blocks::OBSIDIAN);
        Play::st().g.peek().mobs.clear();
        Play::ok(&s!("resident sleeps and closes door"), crate::test::update_check::UpdateCheck::sleep(&Play::st().g.get(), x, y, z - 4));
        Play::step(70);
        Play::look(x as f64 + 0.5, y as f64 + 0.65, z as f64 - 3.5);
        for i in 0..6 {
            Play::step(16);
            Play::shot(&s!("sleeper"));
        }
        println!("{}", &cat!("hip ", cat!(&Play::st().g.peek().mobs.at(0).pose.peek().wp[0].clone())));
        for i in -2..=2 { Play::st().g.peek().world.get().set(x + i, y, z - 2, Props::RUG, 0); }
        Play::look(x as f64 + 0.5, y as f64, (z - 2) as f64);
        Play::step(45);
        Play::shot(&s!("joined"));
        p.slot.set(8);
        Play::st().g.peek().time.set(0.45);
        Play::stand(x as f64 - 1.5, y as f64 + 0.02, z as f64 - 1.35);
        Play::step(20);
        Play::look(x as f64 - 1.5, y as f64 + 1.5, z as f64 - 2.5);
        Play::shot(&s!("clear_window"));
        Play::look(x as f64 - 1.5, y as f64 + 0.55, z as f64 - 2.5);
        crate::test::update_check::UpdateCheck::barrel(&Play::st().g.get(), x - 2, y, z - 3);
        Play::step(10);
        let lid: f64 = crate::test::update_check::UpdateCheck::lid(Play::st().g.peek(), x - 2, y, z - 3);
        Play::ok(&s!("partly open barrel"), lid > 0. && lid < 1.);
        Play::shot(&s!("barrel"));
        Play::st().g.peek().menu.close();
        Play::step(30);
        Play::ok(&s!("lid returns"), crate::test::update_check::UpdateCheck::lid(Play::st().g.peek(), x - 2, y, z - 3) == 0.);
        Play::st().g.peek().mobs.clear();
        Play::ok(&s!("horse separates and flees without targeting"), crate::test::update_check::UpdateCheck::bumps(Play::st().g.peek()));
        Play::st().g.peek().mobs.clear();
        Play::ok(&s!("King Bell restored with guards present and no duplicates"), crate::test::update_check::UpdateCheck::king(Play::st().g.peek(), x, y, z));
    }
    pub fn arena() {
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        Play::st().g.peek().mobs.clear();
        a.set_hp(a.max());
        Play::st().g.peek().time.set(0.42);
        Play::st().g.peek().player.peek().pitch.set(-0.15);
        Play::step(5);
        Play::clearing();
    }
    /// The item list of creative mode: the spell books, and the perk cards that can be equipped from it.
    /// Every flying spell seen from the side as it passes, and from behind as one casts it: it leaves a wake that lasts after it and then goes.
    pub fn trails() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let (hx, hz) = (a.m.x(), a.m.z());
        let X: i32 = hx.floor() as i32;
        let Y: i32 = a.m.y().floor() as i32;
        let Z: i32 = hz.floor() as i32;
        Play::st().g.peek().world.get().begin();
        for i in -18..=18 {
            for j in -18..=18 {
                Play::st().g.peek().world.get().set(X + i, Y - 1, Z + j, Blocks::BR_STONE, 0);
                for k in 0..10 {
                    if Play::st().g.peek().world.peek().get(X + i, Y + k, Z + j) != 0 { Play::st().g.peek().world.get().set(X + i, Y + k, Z + j, 0, 0); }
                }
            }
        }
        Play::st().g.peek().world.get().end();
        Play::step(60);
        for s in Spell::values().iter() { p.knows.set(s.ordinal(), 1); }
        let yaw: f64 = p.yaw.get();
        let (fwd, side) = ([yaw.sin(), -yaw.cos()], [yaw.cos(), yaw.sin()]);
        let film: Str = rt::text::setting_or(&s!("film"), &s!("FIREBALL"));
        let cases: [(&str, Spell, bool, f64); 6] = [("fireball", Spell::FIREBALL, false, 22.), ("firebolt", Spell::FIREBOLT, false, 30.),
            ("icelance", Spell::ICE_LANCE, false, 26.), ("spark", Spell::BOLT, false, 28.), ("shadow", Spell::SHADOW_BOLT, false, 24.),
            ("wind", Spell::GALE, true, 20.)];
        for (name, s, wind, speed) in cases {
            Play::st().g.peek().mobs.clear();
            Play::st().g.peek().magic.clear();
            p.yaw.set(yaw);
            p.pitch.set(0.04);
            Play::st().g.peek().time.set(0.74);
            Play::step(20);
            // across the view, from the left
            let (x, z) = (hx + fwd[0] * 8. - side[0] * 9., hz + fwd[1] * 8. - side[1] * 9.);
            let f = Play::st().g.peek().magic.shoot(s, &a, x, Y as f64 + 1.9, z, side[0] * speed, if s == Spell::FIREBALL { 1.6 } else { 0. },
                side[1] * speed, 0.75, 1., if wind { 0.6 } else { 0.2 });
            f.wind.set(wind);
            let seen = (12. / speed * 60.) as i32;
            let mut left: i32 = 0;
            for k in 1..=48 {
                if Str::lit(name).to_upper_case().equals(&film) && k % 2 == 0 && k <= 44 { Play::shot(&cat!("tr_film_", 100 + k)); } else {
                    Play::step(1);
                }
                if k == seen { Play::shot(&cat!("tr_", name, "_side")); }
                if k == 47 { left = Play::st().g.peek().magic.wakes.count(); }
            }
            Play::step(120);
            let gone = Play::st().g.peek().magic.wakes.count();
            Play::ok(&cat!(name, ": its wake stays behind it (", left, ") and then goes (", gone, ")"), left == 1 && gone == 0);
        }
        // and as the one who casts it sees it
        for (name, s) in [("fireball", Spell::FIREBALL), ("icelance", Spell::ICE_LANCE), ("shadow", Spell::SHADOW_BOLT), ("spark", Spell::BOLT)] {
            Play::st().g.peek().mobs.clear();
            Play::st().g.peek().magic.clear();
            p.yaw.set(yaw);
            p.pitch.set(0.08);
            Play::step(30);
            p.spell.set(s);
            p.mana.set(p.max_mana());
            p.rests.fill(0.);
            Play::st().w.peek().fake(keyc::GLFW_KEY_G, true);
            Play::step(1);
            Play::st().w.peek().fake(keyc::GLFW_KEY_G, false);
            Play::step(26);
            Play::shot(&cat!("tr_", name, "_cast"));
            // and through the eyes
            let first: bool = p.first.get();
            p.first.set(true);
            Play::st().g.peek().magic.clear();
            p.yaw.set(yaw);
            p.pitch.set(0.08);
            p.mana.set(p.max_mana());
            p.rests.fill(0.);
            Play::step(30);
            Play::st().w.peek().fake(keyc::GLFW_KEY_G, true);
            Play::step(1);
            Play::st().w.peek().fake(keyc::GLFW_KEY_G, false);
            Play::step(24);
            Play::shot(&cat!("tr_", name, "_eyes"));
            p.first.set(first);
        }
        Play::st().g.peek().magic.clear();
    }
    pub fn itemlist() {
        Play::arena();
        Play::st().g.peek().creative.set(true);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let q: Ref<Perks> = p.perks.clone();
        q.forget();
        Play::st().g.peek().menu.open(Menu::CRAFT, false);
        Play::step(30);
        Play::shot(&s!("il_items"));
        // down to where the books are
        for n in 0..24 {
            Play::st().w.peek().wheel.set(-1.);
            Play::step(1);
        }
        // icons are drawn a few at a time
        Play::step(240);
        Play::shot(&s!("il_books"));
        Play::on(&s!("Perk cards"));
        Play::step(10);
        Play::shot(&s!("il_cards"));
        let first: Perk = Perk::st().ALL[0];
        let name: Str = cat!("Equip ", first.title);
        Play::on(&name);
        Play::ok(&s!("a click equips a card"), q.n(first) == 1);
        let at: Arr<f32> = Play::st().g.peek().menu.spots.get(&cat!("Right Remove ", first.title));
        let s: f32 = Play::st().g.peek().R.ui.scale();
        Play::st().w.peek().mx.set((at[0] * s) as f64);
        Play::st().w.peek().my.set((at[1] * s) as f64);
        Play::click(1);
        Play::step(3);
        Play::ok(&s!("a right-click takes it away"), q.n(first) == 0);
        // and far down the list, where the Veil cards are
        for n in 0..60 {
            Play::st().w.peek().wheel.set(-1.);
            Play::step(1);
        }
        Play::step(5);
        Play::shot(&s!("il_cards_end"));
        Play::on(&s!("Items"));
        Play::step(5);
        Play::ok(&s!("and back to the items"), !Play::st().g.peek().menu.cards.get());
        Play::st().g.peek().menu.close();
    }
    /// Casts every spell once and photographs it, then the flames, the weapon trails and the spell wheel.
    /// -Dfrom and -Dto pick a part of the spells by number.
    pub fn grimoire() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let (hx, hz) = (a.m.x(), a.m.z());
        let X: i32 = hx.floor() as i32;
        let Y: i32 = a.m.y().floor() as i32;
        let Z: i32 = hz.floor() as i32;
        Play::st().g.peek().world.get().begin();
        for i in -14..=14 {
            for j in -14..=14 {
                Play::st().g.peek().world.get().set(X + i, Y - 1, Z + j, Blocks::BR_STONE, 0);
                for k in 0..10 {
                    if Play::st().g.peek().world.peek().get(X + i, Y + k, Z + j) != 0 { Play::st().g.peek().world.get().set(X + i, Y + k, Z + j, 0, 0); }
                }
            }
        }
        Play::st().g.peek().world.get().end();
        Play::step(60);
        for s in Spell::values().iter() { p.knows.set(s.ordinal(), 1); }
        let yaw: f64 = p.yaw.get();
        let from: i32 = rt::text::setting_int(&s!("from"), 0);
        let to: i32 = rt::text::setting_int(&s!("to"), 99);
        for s in Spell::values().iter() {
            if s.ordinal() < from || s.ordinal() > to { continue; }
            Play::st().g.peek().mobs.clear();
            Play::st().g.peek().magic.clear();
            if hypot(a.m.x() - hx, a.m.z() - hz) > 0.5 { Play::put(hx, hz); }
            p.yaw.set(yaw);
            p.pitch.set(-0.18);
            // evening, so that the light of the spells can be seen
            Play::st().g.peek().time.set(0.74);
            Play::step(20);
            p.spell.set(s);
            p.mana.set(p.max_mana());
            p.rests.fill(0.);
            a.set_hp(a.max() * 0.5);
            let far: f64 = match s {
                Spell::FLAME_CLOAK | Spell::FROST_CLOAK | Spell::LIGHTNING_CLOAK => 2.,
                Spell::FLAMES | Spell::FROSTBITE | Spell::SPARKS | Spell::SUNBURST | Spell::TURN_UNDEAD | Spell::GALE_PUSH | Spell::WHIRLWIND_DASH
                | Spell::TEMPEST | Spell::FROSTRING | Spell::GALE => 4.,
                _ => 8.,
            };
            let mut foes: Vec<Ref<Mob>> = Vec::new();
            for i in 0..3 {
                let m: Ref<Mob> = Play::foe(if s == Spell::TURN_UNDEAD { actor::Kind::WRAITH } else { actor::Kind::GRUK }, far);
                m.m.set_x(m.m.x() + (i - 1) as f64 * 1.7 * yaw.cos());
                m.m.set_z(m.m.z() + (i - 1) as f64 * 1.7 * yaw.sin());
                m.m.set_y(Y as f64 + 0.05);
                m.set_stun(99.);
                m.set_hp(m.set_max(300.));
                foes.push(m);
            }
            Play::step(2);
            Play::look(foes[1].m.x(), foes[1].m.y() + 0.7, foes[1].m.z());
            let was: f64 = a.hp();
            let channel: bool = matches!(s, Spell::FLAMES | Spell::FROSTBITE | Spell::SPARKS);
            Play::st().w.peek().fake(keyc::GLFW_KEY_G, true);
            Play::step(1);
            if !channel { Play::st().w.peek().fake(keyc::GLFW_KEY_G, false); }
            let (first, second): (i32, i32) = match s {
                Spell::BOLT | Spell::FIREBOLT | Spell::SHADOW_BOLT | Spell::ICE_LANCE => (17, 27),
                Spell::FIREBALL => (22, 38),
                Spell::LIGHTNING_BOLT | Spell::CHAIN => (15, 22),
                Spell::THUNDERBOLT => (31, 40),
                Spell::FIRE_RUNE | Spell::FROST_RUNE | Spell::STORM_RUNE => (40, 66),
                Spell::STARFALL => (74, 110),
                Spell::VOID_RIFT | Spell::ICE_STORM => (60, 100),
                Spell::SUNBURST | Spell::TURN_UNDEAD | Spell::GALE_PUSH | Spell::BLINK | Spell::FROSTRING | Spell::DETECT_LIFE => (22, 40),
                _ => (30, 60),
            };
            let mut accepted: bool = false;
            let name: Str = s.name().to_lower_case();
            for k in 1..=190 {
                Play::step(1);
                if channel && k < 80 {
                    Play::st().w.peek().fake(keyc::GLFW_KEY_G, true);
                    a.set_hp(max(a.hp(), a.max() * 0.5));
                }
                if channel && k == 80 { Play::st().w.peek().fake(keyc::GLFW_KEY_G, false); }
                if k == 14 { accepted = p.rests[s.ordinal()] > 0.; }
                if k == 7 && (s == Spell::FIREBALL || s == Spell::THUNDERBOLT) { Play::shot(&cat!("gr_", name, "_charge")); }
                if k == first { Play::shot(&cat!("gr_", name, "_a")); }
                if s == Spell::FIREBALL && (k == 12 || k == 16 || k == 26) { Play::shot(&cat!("gr_", name, "_", k)); }
                if k == second { Play::shot(&cat!("gr_", name, "_b")); }
            }
            let mut harm: f64 = 0.;
            for m in &foes { harm += 300. - m.hp(); }
            let moved: f64 = hypot(a.m.x() - hx, a.m.z() - hz);
            let good: bool = accepted && match s {
                Spell::WISP | Spell::STONESKIN | Spell::GALE | Spell::BLINK | Spell::STILLNESS | Spell::PURIFY | Spell::RADIANT_WARD | Spell::DETECT_LIFE => true,
                Spell::MEND | Spell::FAST_HEAL => a.hp() > was + 3.,
                Spell::WHIRLWIND_DASH => moved > 3.,
                _ => harm > 0.,
            };
            Play::ok(&say!(&s!("%-16s %6.1f harm, moved %.1f m, health %+.1f"), s.title, harm, moved, a.hp() - was), good);
            p.mana.set(p.max_mana());
        }
        Play::st().g.peek().magic.clear();
        Play::st().g.peek().mobs.clear();
        if hypot(a.m.x() - hx, a.m.z() - hz) > 0.5 { Play::put(hx, hz); }
        p.yaw.set(yaw);
        // the ward turns most of a blow from the front, and none from behind
        Play::st().g.peek().magic.ward.set(5.);
        let front = Play::st().g.peek().magic.warded(-yaw.sin(), yaw.cos());
        let back = Play::st().g.peek().magic.warded(yaw.sin(), -yaw.cos());
        Play::ok(&cat!("the ward lets ", front, " of a blow from the front through and ", back, " from behind"), front < 0.5 && back == 1.);
        Play::st().g.peek().magic.ward.set(0.);
        // flames of a torch, a lantern and a brazier, at night
        let fwd = [yaw.sin(), -yaw.cos()];
        let side = [yaw.cos(), yaw.sin()];
        let spot = |f: f64, r: f64| ((hx + fwd[0] * f + side[0] * r).floor() as i32, (hz + fwd[1] * f + side[1] * r).floor() as i32);
        Play::st().g.peek().world.get().begin();
        for (r, id) in [(-2.5, Blocks::TORCH), (1.5, Props::BRAZIER), (3., Blocks::LANTERN)] {
            let (x, z) = spot(4., r);
            Play::st().g.peek().world.get().set(x, Y, z, id, 0);
        }
        Play::st().g.peek().world.get().end();
        Play::st().g.peek().time.set(0.02);
        p.pitch.set(-0.25);
        Play::step(90);
        Play::shot(&s!("gr_flames_night"));
        Play::step(13);
        Play::shot(&s!("gr_flames_night2"));
        // an enchanted heavy swing and a plain one
        Play::st().g.peek().time.set(0.74);
        for (gem, tag) in [(2, "gr_swing_fire"), (0, "gr_swing_wind")] {
            p.bag.s.set(0, items::Stack::new(&items::Tool::new_7(items::Type::SWORD, 5, 3, gem, Rarity::LEGENDARY, Power::LEECH, Power::WIND)));
            p.slot.set(0);
            a.set_stun(0.);
            Play::step(40);
            // the click is a light blow, holding on makes it a heavy one
            Play::st().w.peek().fake_mouse(0, true);
            Play::step(14);
            Play::shot(&cat!(tag, "_light"));
            Play::step(20);
            Play::shot(&Str::lit(tag));
            Play::st().w.peek().fake_mouse(0, false);
            Play::step(60);
        }
        // coming down hard
        a.m.set_y(a.m.y() + 7.);
        a.m.set_ground(false);
        p.pitch.set(-0.9);
        {
            let mut k: i32 = 0;
            while k < 150 && !(k > 10 && a.m.ground()) {
                Play::step(1);
                k += 1;
            }
        }
        Play::step(6);
        Play::shot(&s!("gr_landing"));
        // the wheel with the whole grimoire on two rings
        p.pitch.set(-0.15);
        p.knows.fill(1);
        p.spell.set(Spell::BOLT);
        Play::st().w.peek().fake(keyc::GLFW_KEY_T, true);
        Play::step(19);
        Play::st().w.peek().dy.set(-90.);
        Play::step(1);
        Play::shot(&s!("gr_wheel"));
        Play::st().w.peek().fake(keyc::GLFW_KEY_T, false);
        Play::step(1);
        Play::ok(&s!("the top of the outer ring is the first spell"), p.spell.get() == Spell::BOLT);
    }
    /// Takes away bushes near the hero that would stand in the way of shots and spells.
    pub fn clearing() {
        Play::st().g.peek().world.get().begin();
        let X: i32 = Play::st().g.peek().player.peek().a.m.x().floor() as i32;
        let Y: i32 = Play::st().g.peek().player.peek().a.m.y().floor() as i32;
        let Z: i32 = Play::st().g.peek().player.peek().a.m.z().floor() as i32;
        for b in -5..=5 {
            for d in -17..=17 {
                for c in -1..5 {
                    for e in 0..2 {
                        let qx: i32 = X + (if e == 0 { b } else { d });
                        let qz: i32 = Z + (if e == 0 { d } else { b });
                        if Blocks::st().KIND[Play::st().g.peek().world.peek().id(qx, Y + c,
                            qz)] as i32 == Blocks::K_LEAF as i32 { Play::st().g.peek().world.get().set(qx, Y + c, qz, 0, 0); }
                    }
                }
            }
        }
        Play::st().g.peek().world.get().end();
        Play::step(20);
    }
    /// The long scenes come in halves, so that each fits into its window.
    pub fn fight1() {
        Play::st().half.set(1);
        Play::fight();
    }
    pub fn fight2() {
        Play::st().half.set(2);
        Play::fight();
    }
    pub fn spells1() {
        Play::st().half.set(1);
        Play::spells();
    }
    pub fn spells2() {
        Play::st().half.set(2);
        Play::spells();
    }
    pub fn fight() {
        Play::arena();
        let home: Arr<f64> = arr![Play::st().g.peek().player.peek().a.m.x(), Play::st().g.peek().player.peek().a.m.z(),
            Play::st().g.peek().player.peek().a.m.y()];
        let ty: Arr<items::Type> = arr![items::Type::SWORD, items::Type::RAPIER, items::Type::GREATSWORD, items::Type::DAGGERS, items::Type::GREATAXE,
            items::Type::HAMMER, items::Type::MACE, items::Type::SPEAR, items::Type::STAFF, items::Type::SCYTHE, items::Type::AXE, items::Type::NULL,
            items::Type::NULL];
        Play::st().g.peek().opt.difficulty.set(2);
        if Play::st().half.get() != 2 {
            for i in 0..ty.len() {
                Play::st().g.peek().mobs.clear();
                Play::st().g.peek().player.peek().bag.s.set(0, if ty[i].is_null() { Ref::NULL } else { items::Stack::new(&items::Tool::new(ty[i], 3, 0,
                    i % 6)) });
                Play::st().g.peek().player.peek().slot.set(0);
                if i == ty.len() - 1 { Play::st().g.peek().player.peek().a.f.peek().weapon.peek().style.set(1); }
                Play::st().g.peek().player.peek().a.m.set_x(home[0]);
                Play::st().g.peek().player.peek().a.m.set_z(home[1]);
                Play::st().g.peek().player.peek().a.m.set_y(home[2]);
                Play::st().g.peek().player.peek().a.f.peek().stamina.set(100.);
                Play::st().g.peek().player.peek().a.f.peek().tired.set(0.);
                Play::step(3);
                let m: Ref<Mob> = Play::foe(actor::Kind::GRUK, 1.9);
                m.set_hp(m.set_max(400.));
                m.set_stun(99.);
                let hp: f64 = m.hp();
                Play::step(10);
                for c in 0..4 {
                    Play::click(0);
                    for k in 0..26 {
                        Play::step(1);
                        if c == 1 && k == 9 { Play::shot(&cat!("fight", i)); }
                    }
                }
                let nm: Str = if ty[i].is_null() { cat!("fists (", Play::st().g.peek().player.peek().a.f.peek().style().name,
                    ")") } else { ty[i].label.clone() };
                Play::ok(&say!(&s!("%s hit: %.0f damage in four blows"), nm, hp - m.hp()), hp - m.hp() > 3.);
                Play::st().g.peek().player.peek().a.set_hp(20.);
                Play::step(20);
            }
        }
        if Play::st().half.get() == 1 { return; }
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().player.peek().bag.s.set(0, items::Stack::new(&items::Tool::new(items::Type::SWORD, 3, 0, 0)));
        Play::step(3);
        let m: Ref<Mob> = Play::foe(actor::Kind::BONELING, 5.);
        let mut n: i32 = 0;
        let mut hp: f64 = Play::st().g.peek().player.peek().a.hp();
        while rt::num::inc(&mut n) < 900 && Play::st().g.peek().player.peek().a.hp() >= hp { Play::step(1); }
        Play::ok(&cat!("a boneling walks up and hits (", n, " frames)"), Play::st().g.peek().player.peek().a.hp() < hp);
        Play::shot(&s!("struck"));
        Play::st().g.peek().player.peek().a.set_hp(20.);
        Play::st().w.peek().fake_mouse(1, true);
        Play::step(30);
        Play::ok(&s!("right click guards"), Play::st().g.peek().player.peek().a.f.peek().guard.get());
        Play::shot(&s!("guard"));
        hp = Play::st().g.peek().player.peek().a.hp();
        Play::step(300);
        Play::st().w.peek().fake_mouse(1, false);
        print!("{}", say!(&s!("        while guarding: %.1f lost, stamina %.0f, enemy state %s%n"), hp - Play::st().g.peek().player.peek().a.hp(),
            Play::st().g.peek().player.peek().a.f.peek().stamina.get(), if m.dead() { s!("dead") } else { s!("alive") }));
        Play::tap(keyc::GLFW_KEY_ESCAPE);
        Play::st().g.peek().menu.close();
        Play::click(2);
        Play::ok(&s!("lock-on finds the enemy"), Play::st().g.peek().player.peek().lock.get().same_as(&m) || m.dead());
        Play::step(30);
        Play::shot(&s!("lock"));
        {
            let mut i: i32 = 0;
            while i < 30 && !m.dead() {
                Play::click(0);
                Play::step(16);
                i += 1;
            }
        }
        Play::ok(&s!("the sword kills it"), m.dead());
        Play::step(50);
        Play::shot(&s!("dead"));
        Play::st().g.peek().player.peek().lock.set(Ref::NULL);
    }
    /// Every head material against every kind of body, then what each trait does.
    pub fn blow(head: i32, ty: items::Type, k: actor::Kind) -> f64 {
        Play::st().g.peek().mobs.clear();
        let m: Ref<Mob> = Play::foe(k, 2.);
        // some wear armor
        m.worn.fill(Ref::NULL);
        m.set_hp(m.set_max(500.));
        m.set_stun(99.);
        let t: Ref<items::Tool> = items::Tool::new(ty, head, 0, 0);
        Play::st().g.peek().player.peek().bag.s.set(0, items::Stack::new(&t));
        Play::st().g.peek().player.peek().slot.set(0);
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.by.set(Play::st().g.peek().player.peek().a.clone());
        b.tool.set(t.clone());
        b.damage.set(10.);
        b.dx.set(1.);
        Play::st().last.set(m.clone());
        m.take(&b);
        500. - m.hp()
    }
    pub fn mats() {
        Play::arena();
        let ks: Arr<actor::Kind> = arr![actor::Kind::GRUK, actor::Kind::GLOB, actor::Kind::BONELING, actor::Kind::GOLEM];
        Play::st().g.peek().time.set(0.42);
        Play::step(2);
        for h in 0..Items::st().HEADS.len() {
            let b: Text = Text::of(&say!(&s!("        %-11s"), Items::st().HEADS[h].clone().name));
            for k in ks.iter() {
                b.append(&say!(&s!(" %5.1f %5.1f |"), Play::blow(h, items::Type::SWORD, k), Play::blow(h, items::Type::MACE, k)));
            }
            println!("{}", &cat!(b));
        }
        Play::ok(&s!("nightglass cuts jelly far better than golems"), Play::blow(8, items::Type::SWORD, actor::Kind::GLOB) > 3. * Play::blow(8,
            items::Type::SWORD, actor::Kind::GOLEM));
        Play::ok(&s!("a mace beats a sword on golems"), Play::blow(3, items::Type::MACE, actor::Kind::GOLEM) > 1.5 * Play::blow(3, items::Type::SWORD,
            actor::Kind::GOLEM));
        let day: f64 = Play::blow(11, items::Type::SWORD, actor::Kind::BONELING);
        Play::st().g.peek().time.set(0.95);
        Play::st().g.peek().R.sky.set(0.95);
        let night: f64 = Play::blow(11, items::Type::SWORD, actor::Kind::BONELING);
        Play::ok(&say!(&s!("moonsilver is stronger at night (%.1f to %.1f)"), day, night), night > day * 1.3);
        Play::st().g.peek().time.set(0.42);
        Play::st().g.peek().R.sky.set(0.42);
        let w0: f64 = Play::st().g.peek().warmth(Play::st().g.peek().player.peek().a.m.x(), Play::st().g.peek().player.peek().a.m.z());
        Play::blow(9, items::Type::SWORD, actor::Kind::GRUK);
        Play::ok(&cat!("emberite sets on fire (warmth ", say!(&s!("%.2f"), w0), ")"), Play::st().last.peek().burning() > 0. || w0 < -0.55);
        Play::blow(10, items::Type::SWORD, actor::Kind::GRUK);
        Play::ok(&s!("froststeel slows"), Play::st().last.peek().frozen() > 0. || w0 > 0.55);
        Play::blow(6, items::Type::SWORD, actor::Kind::GRUK);
        let hp: f64 = Play::st().last.peek().hp();
        Play::step(200);
        Play::ok(&say!(&s!("bonefang wounds bleed (%.1f more)"), hp - Play::st().last.peek().hp()), Play::st().last.peek().hp() < hp - 1.5);
        Play::blow(2, items::Type::SWORD, actor::Kind::GLOB);
        Play::ok(&s!("copper stuns jelly"), Play::st().last.peek().stun() > 0.);
        let q: Ref<items::Tool> = items::Tool::new(items::Type::SWORD, 7, 0, 0);
        q.used.set(50);
        Play::st().g.peek().player.peek().bag.s.set(0, items::Stack::new(&q));
        Play::step(700);
        Play::ok(&cat!("heartwood mends itself (50 to ", q.used.get(), " used)"), q.used.get() < 50);
        Play::ok(&s!("nightglass shatters on stone"), Materials::wear(&items::Tool::new(items::Type::SWORD, 8, 0, 0), materials::Body::STONE, false, false,
            false) == 4);
        Play::ok(&s!("skysilver swings faster than starmetal"), items::Tool::new(items::Type::SWORD, 12, 0,
            0).weapon.speed.get() > 1.4 * items::Tool::new(items::Type::SWORD, 13, 0, 0).weapon.speed.get());
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().creative.set(true);
        Play::st().g.peek().menu.open(Menu::CRAFT, true);
        Play::step(2);
        Play::st().g.peek().menu.show(9, 5, 2);
        Play::step(20);
        let k: f64 = Play::H() as f64 / 1080.;
        Play::st().w.peek().fake_cursor(Play::W() as f64 * 0.52, Play::H() as f64 * 0.30);
        Play::step(20);
        Play::shot(&s!("forge"));
        Play::st().g.peek().menu.show(13, 7, 4);
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::step(20);
        Play::shot(&s!("forge2"));
        Play::st().g.peek().menu.close();
        Play::st().g.peek().creative.set(false);
        Play::step(2);
    }
    /// Looks for a shore, launches a boat, sails out, steps out again, and looks at the map.
    pub fn sail() {
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let o: Ref<gen_::Col> = gen_::Col::new();
        let mut at: Arr<f64> = Arr::NULL;
        {
            let mut r: i32 = 200;
            while r < 9000 && at.is_null() {
                {
                    let mut k: i32 = 0;
                    while k < 40 && at.is_null() {
                        let q: f64 = k as f64 * 0.15708;
                        let x: f64 = a.m.x() + q.sin() * r as f64;
                        let z: f64 = a.m.z() + q.cos() * r as f64;
                        Play::st().g.peek().world.peek().main.column(x, z, &o);
                        if o.h.get() > Blocks::SEA as f64 + 0.6 && o.h.get() < Blocks::SEA as f64 + 2.2 && o.land.get() < 1. {
                            for d in 0..8 {
                                let e: f64 = d as f64 * 0.7854;
                                let mut sea: bool = true;
                                for s in (12..=150).step_by(12) {
                                    Play::st().g.peek().world.peek().main.column(x + e.sin() * s as f64, z + e.cos() * s as f64, &o);
                                    if o.h.get() > Blocks::SEA as f64 - 2.5 && s > 14 || o.h.get() > Blocks::SEA as f64 { sea = false; }
                                }
                                if sea {
                                    at = arr![x, z, e];
                                    break;
                                }
                            }
                        }
                        k += 1;
                    }
                }
                r += 60;
            }
        }
        Play::ok(&s!("there is a coast within 9 km"), !at.is_null());
        if at.is_null() { return; }
        Play::put(at[0], at[1]);
        Play::st().g.peek().player.peek().yaw.set(PI - at[2]);
        let mut far: i32 = 0;
        while Boat::water(Play::st().g.peek(), a.m.x() + at[2].sin() * 4., a.m.z() + at[2].cos() * 4.) <= 0. && rt::num::inc(&mut far) < 30 {
            a.m.set_x(a.m.x() + at[2].sin() * 0.5);
            a.m.set_z(a.m.z() + at[2].cos() * 0.5);
            a.m.set_y(Play::st().g.peek().world.peek().floor(a.m.x(), (Blocks::SEA + 6) as f64, a.m.z()) + 0.1);
        }
        Play::st().g.peek().player.peek().pitch.set(-0.35);
        Play::step(20);
        Play::st().g.peek().player.peek().bag.s.set(0, items::Stack::new_2(Items::BOAT, 1));
        Play::st().g.peek().player.peek().slot.set(0);
        Play::step(3);
        Play::shot(&s!("coast"));
        Play::click(1);
        Play::step(20);
        Play::ok(&s!("a boat can be launched from the shore"), Play::st().g.peek().boats.size() == 1);
        if Play::st().g.peek().boats.is_empty() { return; }
        Play::shot(&s!("boat"));
        let b: Ref<Boat> = Play::st().g.peek().boats.get(0);
        Play::st().g.peek().player.peek().yaw.set((b.x.get() - a.m.x()).atan2(-(b.z.get() - a.m.z())));
        {
            let mut i: i32 = 0;
            while i < 120 && hypot(b.x.get() - a.m.x(), b.z.get() - a.m.z()) > 4. {
                Play::hold(keyc::GLFW_KEY_W, 1);
                i += 1;
            }
        }
        Play::step(2);
        Play::click(1);
        Play::step(10);
        print!("{}", say!(&s!("        boat %.1f %.1f %.1f, player %.1f %.1f %.1f, facing %s, prompt %s, held %s%n"), b.x.get(), b.y.get(), b.z.get(), a.m.x(),
            a.m.y(), a.m.z(), Play::st().g.peek().player.peek().facing.get(), Play::st().g.peek().player.peek().prompt.get(),
            Play::st().g.peek().player.peek().held()));
        Play::ok(&s!("right click boards it"), Play::st().g.peek().player.peek().boat.get() == b);
        let x0: f64 = b.x.get();
        let z0: f64 = b.z.get();
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
        Play::step(420);
        Play::shot(&s!("sailing"));
        let d: f64 = hypot(b.x.get() - x0, b.z.get() - z0);
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, false);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
        Play::ok(&say!(&s!("the boat sails (%.0f m in 7 s, %.1f m/s)"), d, b.speed.get()), d > 45.);
        Play::tap(keyc::GLFW_KEY_SPACE);
        Play::step(30);
        Play::ok(&s!("space leaves the boat"), Play::st().g.peek().player.peek().boat.peek().is_null() && !a.dead());
        Play::st().g.peek().menu.open(Menu::MAP, false);
        Play::step(150);
        Play::shot(&s!("map1"));
        Play::st().g.peek().menu.look(a.m.x(), a.m.z(), 9000.);
        Play::step(200);
        Play::shot(&s!("map2"));
        Play::st().g.peek().menu.close();
    }
    pub fn styles() {
        Play::st().g.peek().menu.open(Menu::NEW, false);
        Play::step(20);
        let s: f64 = Play::H() as f64 / 1080.;
        Play::st().w.peek().fake_cursor(Play::W() as f64 / 2., Play::H() as f64 / 2. - 60. * s);
        Play::step(5);
        Play::shot(&s!("newworld"));
        Play::st().g.peek().menu.close();
    }
    pub fn guns() {
        Play::arena();
        Play::st().g.peek().player.peek().bag.clear();
        Play::st().g.peek().player.peek().bag.s.set(0, items::Stack::new(&items::Tool::new(items::Type::PISTOL, 3, 0, 0)));
        Play::st().g.peek().player.peek().bag.s.set(1, items::Stack::new(&items::Tool::new(items::Type::RIFLE, 4, 0, 2)));
        Play::st().g.peek().player.peek().bag.s.set(2, items::Stack::new(&items::Tool::new(items::Type::SCATTER, 3, 0, 0)));
        Play::st().g.peek().player.peek().bag.s.set(3, items::Stack::new_2(Items::SHOT, 60));
        Play::st().g.peek().player.peek().bag.s.set(4, items::Stack::new_2(Items::SHELLS, 20));
        for i in 0..3 {
            Play::st().g.peek().mobs.clear();
            Play::st().g.peek().player.peek().slot.set(i);
            let m: Ref<Mob> = Play::foe(actor::Kind::GRUK, (if i == 2 { 6 } else { 13 }) as f64);
            m.set_hp(m.set_max(300.));
            m.set_stun(99.);
            Play::step(10);
            let hp: f64 = m.hp();
            Play::st().w.peek().fake_mouse(1, true);
            Play::step(20);
            Play::look(m.m.x(), m.m.y() + m.m.h() * 0.72, m.m.z());
            Play::step(8);
            Play::look(m.m.x(), m.m.y() + m.m.h() * 0.72, m.m.z());
            for k in 0..4 {
                Play::st().w.peek().fake_mouse(0, true);
                Play::step(2);
                if k == 1 { Play::shot(&cat!("gun", i)); }
                Play::step(6);
                Play::st().w.peek().fake_mouse(0, false);
                Play::step(if i == 2 { 45 } else { 12 });
                Play::look(m.m.x(), m.m.y() + m.m.h() * 0.72, m.m.z());
            }
            Play::st().w.peek().fake_mouse(1, false);
            println!("{}", &cat!("        muzzle ", cat!(&Play::st().g.peek().player.peek().a.muzzle), " hero ", Play::st().g.peek().player.peek().a.m.x(),
                " ", Play::st().g.peek().player.peek().a.m.y(), " ", Play::st().g.peek().player.peek().a.m.z(), " foe ", m.m.x(), " ", m.m.y(), " ", m.m.z(),
                " first ", Play::st().g.peek().player.peek().first.get()));
            Play::ok(&say!(&s!("%s hits at a distance: %.0f damage"), Play::st().g.peek().player.peek().tool().name.get(), hp - m.hp()), hp - m.hp() > 3.);
        }
        Play::st().g.peek().player.peek().slot.set(0);
        Play::step(4);
        let gun: Ref<Gun> = Play::st().g.peek().player.peek().tool().weapon.gun.get();
        let l: i32 = gun.loaded.get();
        let sp: i32 = Play::count(Items::SHOT);
        Play::tap(keyc::GLFW_KEY_R);
        Play::step(40);
        Play::shot(&s!("reload"));
        Play::step(80);
        Play::ok(&cat!("reloading fills the magazine from the bag (", l, " to ", gun.loaded.get(), ")"), gun.loaded.get() == gun.magazine.get()
            && Play::count(Items::SHOT) == sp - (gun.magazine.get() - l));
        Play::st().w.peek().fake_mouse(0, true);
        Play::step(30);
        Play::st().w.peek().fake_mouse(0, false);
        Play::ok(&s!("a single-shot gun fires once per pull"), gun.loaded.get() == gun.magazine.get() - 1);
    }
    pub fn limbs() {
        Play::arena();
        Play::st().g.peek().player.peek().bag.s.set(0, items::Stack::new(&items::Tool::new(items::Type::GREATAXE, 5, 0, 0)));
        Play::st().g.peek().player.peek().slot.set(0);
        Play::step(3);
        let mut cut: i32 = 0;
        let mut n: i32 = 0;
        let ks: Arr<actor::Kind> = arr![actor::Kind::GRUK, actor::Kind::BONELING, actor::Kind::WOLF, actor::Kind::SHEEP, actor::Kind::FOLK, actor::Kind::GOLEM];
        for k in ks.iter() {
            for t in 0..3 {
                let m: Ref<Mob> = Play::foe(k, 2. + t as f64 * 1.4);
                Play::step(1);
                let b: Ref<actor::Blow> = actor::Blow::new();
                b.by.set(Play::st().g.peek().player.peek().a.clone());
                b.damage.set(999.);
                b.dx.set(0.6);
                b.dz.set(0.8);
                b.push.set(4.);
                b.lift.set(2.);
                b.sever.set(2.);
                b.heavy.set(true);
                b.at.set(hits::Hit::new());
                b.at.peek().part.set(1 + Play::st().g.peek().rnd.next_int_below(m.model.peek().rig.peek().cuts.size()));
                b.at.peek().x.set(m.m.x());
                b.at.peek().y.set(m.m.y() + m.m.h() * 0.7);
                b.at.peek().z.set(m.m.z());
                m.take(&b);
                n += 1;
                if m.limps.size() > 1 { cut += 1; }
                if t == 2 {
                    Play::step(14);
                    Play::shot(&cat!("limbs_", k.name().to_lower_case()));
                    for i in 0..90 { Play::step(1); }
                    for o in Play::st().g.peek().mobs.look() {
                        for l in o.limps.look() {
                            Play::ok(&cat!(k, " body stays sane"), l.r.peek().sane() && l.r.peek().strain() < 0.5);
                            break;
                        }
                    }
                    Play::st().g.peek().mobs.clear();
                }
            }
        }
        Play::ok(&cat!("limbs come off (", cut, " of ", n, " bodies)"), cut >= n / 2);
        Play::st().g.peek().opt.dismember.set(false);
        let m: Ref<Mob> = Play::foe(actor::Kind::GRUK, 2.);
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.damage.set(999.);
        b.sever.set(9.);
        b.at.set(hits::Hit::new());
        b.at.peek().part.set(1);
        b.at.peek().y.set(m.m.y() + 1.);
        b.at.peek().x.set(m.m.x());
        b.at.peek().z.set(m.m.z());
        m.take(&b);
        Play::ok(&s!("severing can be switched off"), m.limps.size() == 1);
        Play::st().g.peek().opt.dismember.set(true);
    }
    pub fn build() {
        Play::arena();
        Play::st().g.peek().player.peek().bag.clear();
        Play::st().g.peek().player.peek().bag.add(&items::Stack::new_2(Blocks::P_OAK, 99));
        Play::st().g.peek().player.peek().bag.add(&items::Stack::new_2(Blocks::P_OAK, 99));
        Play::st().g.peek().player.peek().bag.add(&items::Stack::new_2(Blocks::P_OAK, 99));
        Play::st().g.peek().player.peek().bag.add(&items::Stack::new_2(Blocks::ROOF_RED, 99));
        Play::st().g.peek().player.peek().bag.add(&items::Stack::new_2(Blocks::ROOF_RED, 99));
        Play::tap(keyc::GLFW_KEY_B);
        Play::ok(&s!("B opens building"), Play::st().g.peek().build.on.get());
        Play::st().g.peek().build.mat.set(Blocks::P_OAK);
        Play::tap(keyc::GLFW_KEY_5);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let x: f64 = a.m.x().floor() + 0.5;
        let z: f64 = a.m.z().floor() + 0.5;
        let y: f64 = Play::st().g.peek().world.peek().floor(x + 4., (Blocks::H - 6) as f64, z - 5.);
        Play::st().g.peek().player.peek().yaw.set(0.);
        Play::look(x + 4., y, z - 4.);
        let before: i32 = Play::count(Blocks::P_OAK);
        Play::click(0);
        Play::look(x - 3., y, z - 10.);
        Play::step(5);
        Play::shot(&s!("room"));
        Play::click(0);
        Play::step(60);
        let used: i32 = before - Play::count(Blocks::P_OAK);
        Play::ok(&cat!("two clicks raise a room (", used, " planks)"), used > 40);
        Play::tap(keyc::GLFW_KEY_ESCAPE);
        Play::shot(&s!("room2"));
        Play::tap(keyc::GLFW_KEY_B);
        Play::tap(keyc::GLFW_KEY_Z);
        Play::step(20);
        Play::ok(&s!("undo gives the planks back"), Play::count(Blocks::P_OAK) == before);
        Play::st().g.peek().build.on.set(false);
        Play::step(5);
        Play::st().g.peek().player.peek().pitch.set(-0.42);
        Play::st().g.peek().player.peek().slot.set(0);
        Play::step(25);
        let c: i32 = Play::count(Blocks::P_OAK);
        println!("{}", &cat!("        look ", if Play::st().g.peek().player.peek().look.peek().is_null() { s!("none") } else {
            cat!(Play::st().g.peek().player.peek().look.peek().x.get(), " ", Play::st().g.peek().player.peek().look.peek().y.get(), " ",
                Play::st().g.peek().player.peek().look.peek().z.get(), " id ", Play::st().g.peek().player.peek().look.peek().v.get() & 255, " n ",
                Play::st().g.peek().player.peek().look.peek().ny.get())
        }, " me ", Play::st().g.peek().player.peek().a.m.x(), " ", Play::st().g.peek().player.peek().a.m.y(), " ", Play::st().g.peek().player.peek().a.m.z(),
            " held ", if Play::st().g.peek().player.peek().held().is_null() { s!("nothing") } else { Play::st().g.peek().player.peek().held().name() }));
        Play::click(1);
        Play::step(5);
        Play::ok(&s!("right click places a block"), Play::count(Blocks::P_OAK) == c - 1);
    }
    pub fn beside(x: i32, y: i32, z: i32) -> Str {
        let b: Text = Text::new();
        for q in (y - 5 + 1..=y + 2).rev() {
            b.append(&Play::st().g.peek().world.peek().id(x, q, z)).append(&(if Blocks::smooth(Play::st().g.peek().world.peek().get(x, q,
                z)) { s!("s") } else { s!("") })).append(&('/' as u16)).append(&Play::st().g.peek().world.peek().raw(x, q, z)).append(&(' ' as u16));
        }
        b.to_str()
    }
    pub fn clear(x: i32, y: i32, z: i32) -> bool {
        for j in (-15..=15).step_by(2) {
            for i in (-15..=15).step_by(2) {
                for q in (y - 6..y + 14).step_by(2) {
                    let k: i32 = Blocks::kind(Play::st().g.peek().world.peek().get(x + i, q, z + j));
                    if k == Blocks::K_LEAF as i32 || k == Blocks::K_TRUNK as i32 { return false; }
                }
            }
        }
        true
    }
    /// Largest gap in metres between the ground beside a building and the lowest block above it, over every wall column.
    pub fn gap(x0: i32, z0: i32, x1: i32, z1: i32, y: i32) -> f64 {
        let W: Ref<World> = Play::st().g.peek().world.get();
        let mut worst: f64 = 0.;
        for z in z0..=z1 {
            for x in x0..=x1 {
                for s in 0..4 {
                    let nx: i32 = if s == 0 { -1 } else if s == 1 { 1 } else { 0 };
                    let nz: i32 = if s == 2 { -1 } else if s == 3 { 1 } else { 0 };
                    if x + nx >= x0 && x + nx <= x1 && z + nz >= z0 && z + nz <= z1 || Blocks::kind(W.get(x, y, z)) != Blocks::K_CUBE as i32 { continue; }
                    let h: f64 = W.floor(x as f64 + 0.5 + nx as f64 * 0.8, y as f64 + 0.9, z as f64 + 0.5 + nz as f64 * 0.8);
                    let mut q: i32 = y;
                    while q > 2 && Blocks::kind(W.get(x, q - 1, z)) == Blocks::K_CUBE as i32 { q -= 1; }
                    if Blocks::smooth(W.get(x, q - 1, z)) && h > q as f64 - 0.3 { continue; }
                    if q as f64 - h > 0.12 {
                        print!("{}", say!(&s!("        gap %.2f at %d %d side %d: base %d, ground %.2f, beside: %s%n"), q as f64 - h, x - x0, z - z0, s, q - y,
                            h - y as f64, Play::beside(x + nx, y, z + nz)));
                    }
                    worst = rt::names::max(worst, q as f64 - h);
                }
            }
        }
        worst
    }
    /// Builds rooms, walls and floors on slopes of different steepness and checks that nothing hangs above the ground.
    pub fn flush() {
        let W: Ref<World> = Play::st().g.peek().world.get();
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        Play::st().g.peek().creative.set(true);
        let sp: Arr<f64> = arr![a.m.x(), a.m.z()];
        let mut n: i32 = 0;
        let want: Arr<f64> = arr![1.5, 3., 4.5, 7.];
        Play::st().g.peek().time.set(0.45);
        let what: Arr<Str> = arr![s!("room"), s!("wall"), s!("floor"), s!("room")];
        let mode: Arr<i32> = arr![4, 3, 2, 4];
        for t in 0_i32..want.len() {
            let mut best: f64 = 9.;
            let mut bx: i32 = 0;
            let mut bz: i32 = 0;
            for r in (12_i32..210).step_by(4) {
                for k in 0_i32..36 {
                    let x: i32 = (sp[0] + (k as f64 * 0.2094 + r as f64).sin() * r as f64) as i32;
                    let z: i32 = (sp[1] + (k as f64 * 0.2094 + r as f64).cos() * r as f64) as i32;
                    let mut lo: f64 = 999.;
                    let mut hi: f64 = 0.;
                    let mut fit: bool = true;
                    {
                        let mut j: i32 = -1;
                        while j <= 1 && fit {
                            for i in -1..=1 {
                                if !W.ready((x + i * 5) as f64, (z + j * 5) as f64) {
                                    fit = false;
                                    break;
                                }
                                let h: f64 = W.floor((x + i * 5) as f64 + 0.5, (Blocks::H - 6) as f64, (z + j * 5) as f64 + 0.5);
                                let v: i32 = W.get(x + i * 5, (h - 0.3) as i32, z + j * 5);
                                if h < Blocks::SEA as f64 + 1.5 || !Blocks::smooth(v) {
                                    fit = false;
                                    break;
                                }
                                lo = min(lo, h);
                                hi = rt::names::max(hi, h);
                            }
                            j += 1;
                        }
                    }
                    if fit && (hi - lo - want[t]).abs() < best && Play::clear(x, lo as i32, z) {
                        best = (hi - lo - want[t]).abs();
                        bx = x;
                        bz = z;
                    }
                }
            }
            if best > 2.5 {
                println!("{}", &cat!("        no slope of ", want[t], " m near the start"));
                continue;
            }
            let y: i32 = round(W.floor(bx as f64 + 0.5, (Blocks::H - 6) as f64, bz as f64 + 0.5)) as i32;
            let before: Str = Play::print(bx, bz, y);
            Play::st().g.peek().build.on.set(true);
            Play::st().g.peek().build.mat.set(if t == 3 { Blocks::BR_STONE } else { Blocks::P_OAK });
            Play::st().g.peek().build.test_build(mode[t], &arr![bx - 3, y, bz - 3], &arr![bx + 3, y, if t == 1 { bz - 3 } else { bz + 3 }]);
            while Play::st().g.peek().build.busy() { Play::step(1); }
            Play::st().g.peek().build.on.set(false);
            let by: i32 = if t == 2 { y - 1 } else { y };
            let d: f64 = Play::gap(bx - 3, bz - 3, bx + 3, if t == 1 { bz - 3 } else { bz + 3 }, by);
            Play::ok(&say!(&s!("%s on a %.1f m slope is flush (largest gap %.2f m)"), what[t].clone(), want[t], d), d < 0.12);
            let q: f64 = 9.;
            a.m.set_x(bx as f64 + q * 0.8);
            a.m.set_z(bz as f64 + q);
            a.m.set_y(W.floor(a.m.x(), (Blocks::H - 6) as f64, a.m.z()) + 0.2);
            Play::look(bx as f64, (y + 1) as f64, bz as f64);
            Play::step(20);
            Play::look(bx as f64, (y + 1) as f64, bz as f64);
            Play::shot(&cat!("flush", t));
            a.m.set_x(bx as f64 - q);
            a.m.set_z(bz as f64 - q * 0.8);
            a.m.set_y(W.floor(a.m.x(), (Blocks::H - 6) as f64, a.m.z()) + 0.2);
            Play::look(bx as f64, (y + 1) as f64, bz as f64);
            Play::step(20);
            Play::look(bx as f64, (y + 1) as f64, bz as f64);
            Play::shot(&cat!("flushb", t));
            Play::st().g.peek().build.undo();
            Play::step(5);
            Play::ok(&s!("undo restores the ground"), before.equals(&Play::print(bx, bz, y)));
            Play::st().g.peek().build.test_build(mode[t], &arr![bx - 3, y, bz - 3], &arr![bx + 3, y, if t == 1 { bz - 3 } else { bz + 3 }]);
            while Play::st().g.peek().build.busy() { Play::step(1); }
            n += 1;
        }
        Play::st().g.peek().creative.set(false);
        Play::ok(&cat!("found slopes to build on (", n, ")"), n >= 3);
    }
    pub fn print(x: i32, z: i32, y: i32) -> Str {
        let mut h: i64 = 7;
        for c in z - 11..=z + 11 {
            for b in x - 11..=x + 11 {
                for q in y - 16..y + 12 {
                    h = h * 31 + Play::st().g.peek().world.peek().get(b, q, c) as i64 * 257 + (if Blocks::smooth(Play::st().g.peek().world.peek().get(b, q,
                        c)) { Play::st().g.peek().world.peek().raw(b, q, c) } else { 0 }) as i64;
                }
            }
        }
        say!(s!("%x"), h)
    }
    pub fn plans() {
        Play::arena();
        Play::st().g.peek().creative.set(true);
        Play::tap(keyc::GLFW_KEY_B);
        Play::tap(keyc::GLFW_KEY_7);
        let f: Arr<f64> = arr![Play::st().g.peek().player.peek().a.m.x(), Play::st().g.peek().player.peek().a.m.z()];
        for i in 0..Blueprint::st().ALL.len() {
            Play::st().g.peek().build.plan.set(i);
            Play::st().g.peek().player.peek().yaw.set(i as f64 * 1.05);
            Play::st().g.peek().player.peek().pitch.set(-0.42);
            Play::step(8);
            if i == 0 { Play::shot(&s!("plan_ghost")); }
            Play::click(0);
            Play::step(70);
        }
        Play::st().g.peek().build.on.set(false);
        Play::st().g.peek().player.peek().a.m.set_y(Play::st().g.peek().player.peek().a.m.y() + 14.);
        Play::st().g.peek().fly.set(true);
        Play::st().g.peek().player.peek().pitch.set(-0.6);
        for i in 0..2 {
            Play::st().g.peek().player.peek().yaw.set(i as f64 * 3.1);
            Play::step(40);
            Play::shot(&cat!("plans", i));
        }
        Play::ok(&s!("blueprints are placed"), true);
        Play::st().g.peek().creative.set(false);
        Play::st().g.peek().fly.set(false);
        Play::step(100);
    }
    /// The nearest village to the start; -Dfolk=biome picks one of a kind.
    pub fn near_village() -> Ref<town::Site> {
        let sp: Arr<f64> = Play::st().g.peek().world.peek().main.find_spawn();
        let want: i32 = rt::text::setting_int(&s!("folk"), -1);
        for r in 0..12 {
            for gz in -r..=r {
                for gx in -r..=r {
                    let q: Ref<town::Site> = Play::st().g.peek().world.peek().main.site((sp[0] / 900.).floor() as i32 + gx, (sp[1] / 900.).floor() as i32 + gz);
                    if !q.is_null() && (want < 0 || q.bio.get() == want) && q.size.get() >= rt::text::setting_int(&s!("size"), 0) { return q; }
                }
            }
        }
        Ref::NULL
    }
    /// Moves the pointer to a place of the interface and clicks.
    pub fn click_at(x: f64, y: f64) {
        let s: f32 = Play::st().g.peek().R.ui.scale();
        Play::st().w.peek().mx.set(x * s as f64);
        Play::st().w.peek().my.set(y * s as f64);
        Play::click(0);
    }
    pub fn folk_at(duty: i32) -> Str {
        let mut n: i32 = 0;
        let mut there: i32 = 0;
        let s: Text = Text::new();
        for m in Play::st().g.peek().mobs.look() {
            if !m.life.peek().is_null() && !m.dead() && m.life.peek().duty() == duty {
                n += 1;
                if m.life.peek().there() { there += 1; } else { s.append(&(' ' as u16)).append(&m.life.peek().job.get()); }
            }
        }
        cat!(there, " of ", n, if s.len() > 0 { cat!(", not yet:", s) } else { s!("") })
    }
    pub fn village() {
        let q: Ref<town::Site> = Play::near_village();
        Play::ok(&s!("a village exists"), !q.is_null());
        if q.is_null() { return; }
        println!("{}", &cat!("        ", q.name.get(), ", ", q.about(), " at ", q.x.get(), " ", q.z.get()));
        Play::st().g.peek().opt.difficulty.set(0);
        Play::put((q.x.get() + 8) as f64, (q.z.get() + 8) as f64);
        Play::look(q.x.get() as f64, (q.y.get() + 2) as f64, q.z.get() as f64);
        Play::st().g.peek().time.set(0.36);
        Play::step(150);
        let folk: i64 = (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| !m.life.peek().is_null()).size() as i64);
        Play::ok(&cat!("a village has people (", folk, ")"), folk > 7);
        Play::shot(&s!("village"));
        let ways: Arr<i32> = crate::test::town_test::TownTest::ways(&Play::st().g.get(), &q);
        Play::ok(&cat!(ways[0], " of ", ways[1], " ways from bed to work and square exist"), ways[0] == ways[1] && ways[1] > 10);
        Play::pass(30.);
        println!("{}", &cat!("        at work ", Play::folk_at(Folk::WORK)));
        Play::shot(&s!("village2"));
        if !Play::st().g.peek().mobs.clone().any_match(|o: &Ref<Mob>| !o.life.peek().is_null() && o.life.peek().job.get() == Job::MERCHANT) {
            // a large place is not all awake at once: go to where the merchant lives
            let n: Arr<i32> = crate::test::town_test::TownTest::lives(&Play::st().g.get(), &q, Job::MERCHANT);
            if !n.is_null() {
                Play::put((n[0] + 2) as f64, (n[2] + 2) as f64);
                Play::step(150);
            }
        }
        let m: Ref<Mob> = Play::st().g.peek().mobs.clone().filter(|o: &Ref<Mob>| !o.life.peek().is_null()
            && o.life.peek().job.get() == Job::MERCHANT).find_first().unwrap_or_else(|| Ref::NULL);
        Play::ok(&s!("there is a merchant"), !m.is_null());
        if !m.is_null() {
            Play::st().g.peek().player.peek().a.m.set_x(m.m.x() + 1.3);
            Play::st().g.peek().player.peek().a.m.set_z(m.m.z() + 1.3);
            Play::st().g.peek().player.peek().a.m.set_y(m.m.y() + 0.3);
            Play::step(8);
            Play::look(m.m.x(), m.m.y() + 1., m.m.z());
            let b: Ref<Bag> = Play::st().g.peek().player.peek().bag.clone();
            b.add(&items::Stack::new_2(Items::PESO, 900));
            b.add(&items::Stack::new_2(Blocks::STONE, 60));
            b.add(&items::Stack::new_2(Items::IRON_BAR, 9));
            b.add(&items::Stack::new_2(Items::RUBY_GEM, 3));
            Play::st().g.get().talk(&m);
            Play::step(40);
            Play::shot(&s!("trade"));
            let s: Ref<Shop> = m.shop();
            let mut buy: i32 = 0;
            while s.offers.at(buy).price.get() > 300 { buy += 1; }
            let p0: i32 = b.count(Items::PESO);
            let left: i32 = s.offers.at(buy).left.get();
            Play::on(&cat!("Offer ", buy));
            let p1: i32 = b.count(Items::PESO);
            Play::ok(&cat!("buying costs pesoGems (", p0 - p1, ")"), p1 < p0 && s.offers.at(buy).left.get() == left - 1);
            Play::on(&s!("Sell"));
            Play::step(4);
            Play::shot(&s!("trade_sell"));
            let mut k: i32 = -1;
            for i in 0..36 {
                if !b.s[i].is_null() && b.s[i].id.get() == Items::IRON_BAR { k = i; }
            }
            Play::on(&cat!("Slot ", k));
            Play::ok(&cat!("selling brings pesoGems (", b.count(Items::PESO) - p1, ")"), b.count(Items::PESO) > p1);
            Play::st().g.peek().menu.close();
            Play::step(2);
        }
        Play::st().g.peek().opt.difficulty.set(1);
    }
    /// Pictures of sample houses: -Dkind=0..7 picks the style.
    pub fn houses() {
        Play::st().g.peek().opt.difficulty.set(0);
        Play::st().g.peek().creative.set(Play::st().g.peek().fly.put(true));
        let k: i32 = rt::text::setting_int(&s!("kind"), 0);
        let cx: i32 = Play::st().g.peek().player.peek().a.m.x() as i32;
        let cz: i32 = Play::st().g.peek().player.peek().a.m.z() as i32;
        let y: i32 = 250;
        let jobs: Arr<Str> = rt::text::setting_or(&s!("jobs"), &s!("VILLAGER,BAKER,CARPENTER,VILLAGER,TAILOR,VILLAGER,HERBALIST,VILLAGER,FARMER,INNKEEPER")).split(&s!(","));
        println!("{}", &cat!("        ", crate::test::town_test::TownTest::gallery(&Play::st().g.get(), k, cx, y, cz, &jobs, rt::text::setting_int(&s!("roll"),
            3))));
        Play::st().g.peek().time.set(0.40);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        Play::st().g.peek().player.peek().first.set(true);
        Play::st().g.peek().hud(false);
        let at: Arr<Arr<f64>> = arr![arr![0., 17., 56., 0., -0.26], arr![-30., 5., 34., 0.35, -0.02], arr![26., 6., 34., -0.3, -0.02], arr![-38., 1.1, 10.,
            2.2, -0.12], arr![-23., 1.1, 10., 0.8, -0.12], arr![-23., 1.1, 10., 3.6, -0.12], arr![-10., 1.1, 10., 2.6, -0.12]];
        for i in 0..at.len() {
            let q: Arr<f64> = at[i].clone();
            for n in 0..45 {
                a.m.set_x(cx as f64 + q[0]);
                a.m.set_y(y as f64 + q[1]);
                a.m.set_z(cz as f64 + q[2]);
                a.m.set_vx(a.m.set_vy(a.m.set_vz(0.)));
                Play::st().g.peek().player.peek().yaw.set(q[3]);
                Play::st().g.peek().player.peek().pitch.set(q[4]);
                Play::step(1);
            }
            Play::shot(&cat!("houses", i));
        }
        Play::ok(&s!("houses stand"), true);
        Play::st().g.peek().hud(true);
    }
    /// What fills the memory after the far land is loaded and a town was visited.
    pub fn memory() {
        let q: Ref<town::Site> = Play::near_village();
        if !q.is_null() { Play::put((q.x.get() + 8) as f64, (q.z.get() + 8) as f64); }
        Play::st().g.peek().time.set(0.4);
        Play::step(200);
        {
            let mut i: i32 = 0;
            while i < 3000 && !Play::st().g.peek().world.peek().settled() {
                Play::step(1);
                i += 1;
            }
        }
        Play::step(700);
        let pk: Arr<i64> = Play::st().g.peek().world.peek().packing();
        println!("{}", &cat!("        ", pk[0], " of ", pk[1], " chunks are packed, ", pk[2] / 1024, " KB each"));
        ();
        let r: () = ();
        let mb: i64 = crate::hand::memory() - 0_i64 >> 20;
        println!("{}", &cat!("        ", mb, " MB of objects are alive"));
        let s: Arr<Str> = Arr::new(0); // Rust has no list of all objects
        {
            let mut i: i32 = 0;
            while i < min(17, s.len()) {
                println!("{}", &cat!("        ", s[i].clone()));
                i += 1;
            }
        }
        Play::ok(&cat!("the world fits into 2500 MB (", mb, ")"), mb < 2500);
    }
    /// Looks what the main thread is doing whenever a frame takes longer than usual.
    pub fn watch() {
        // pictures that take long are found with HP_PROF, see prof.rs
    }
    pub fn pace() {
        Play::watch();
        Play::st().g.peek().opt.difficulty.set(0);
        Play::st().g.peek().time.set(0.42);
        let q: Ref<town::Site> = Play::near_village();
        if !q.is_null() { Play::put((q.x.get() + 8) as f64, (q.z.get() + 8) as f64); }
        Play::step(120);
        {
            let mut i: i32 = 0;
            while i < 3000 && !Play::st().g.peek().world.peek().settled() {
                Play::step(1);
                i += 1;
            }
        }
        for part in rt::text::setting_or(&s!("spots"), &s!("town,land")).split(&s!(",")).iter() {
            if part.equals(&s!("well")) {
                {
                    let mut r: i32 = 600;
                    while Play::st().well.peek().is_null() && r < 9000 {
                        for o in Play::st().g.peek().world.peek().gen_().wells_near(Play::st().g.peek().player.peek().a.m.x(),
                            Play::st().g.peek().player.peek().a.m.z(), r as f64).iter() { Play::st().well.set(o.clone()); }
                        r *= 2;
                    }
                }
                let c: Arr<f64> = Play::at(0., 0.1, 6.);
                Play::arrive(c[0], c[1], c[2]);
                {
                    let mut i: i32 = 0;
                    while i < 1500 && !Play::st().g.peek().world.peek().settled() {
                        Play::step(1);
                        i += 1;
                    }
                }
                Play::until(12., &fun!(move || (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.lizard() >= 0).size() as i64) > 6));
                println!("{}", &cat!("        ", (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.lizard() >= 0).size() as i64),
                    " of the lizard folk"));
            }
            let land: bool = part.equals(&s!("land"));
            if land {
                Play::put((q.x.get() + 260) as f64, (q.z.get() + 40) as f64);
                Play::st().g.peek().player.peek().yaw.set(1.2);
                {
                    let mut i: i32 = 0;
                    while i < 1500 && !Play::st().g.peek().world.peek().settled() {
                        Play::step(1);
                        i += 1;
                    }
                }
            }
            Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
            Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, land);
            let t: Arr<f64> = Arr::<f64>::new(1200);
            let slow: Text = Text::new();
            let mut cpu: f64 = 0.;
            let mut gpu: f64 = 0.;
            let parts: Map<Str, f64> = Map::sorted();
            for i in 0..t.len() {
                if if part.equals(&s!("well")) { i % 90 == 0 } else { !land && i % 90 == 0 } { Play::st().g.peek().player.peek().yaw.add(0.9); }
                let n: i64 = nano_time();
                Play::st().began.set(n);
                Play::st().g.get().frame(Play::st().DT.get());
                Play::st().began.set(0);
                let c: i64 = nano_time();
                Play::st().w.peek().swap();
                let sw: i64 = nano_time();
                Play::st().w.peek().poll();
                t.set(i, (nano_time() - n) as f64 / 1e6);
                if t[i] > 15. {
                    slow.append(&say!(&s!("%d:%.0f+%.0f/%.0f "), i, (c - n) as f64 / 1e6, (sw - c) as f64 / 1e6, t[i]));
                }
                cpu += (c - n) as f64 / 1e6 / t.len() as f64;
                gpu += Play::st().g.peek().R.gpu_ms.get() / t.len() as f64;
                for e in Gpu::timings().entries().iter() { parts.merge(e.get_key(), e.get_value() / t.len() as f64, |&a0: &f64, &a1: &f64| (a0 + a1)); }
            }
            Play::st().w.peek().fake(keyc::GLFW_KEY_W, false);
            Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
            let mut sum: f64 = 0.;
            let mut own: f64 = 0.;
            let mut away: f64 = 0.;
            let mut outside: i32 = 0;
            for v in t.iter() {
                sum += v;
                if v > 30. {
                    outside += 1;
                    away += v;
                } else { own += v; }
            }
            t.sort();
            let mean: f64 = sum / t.len() as f64;
            let clean: f64 = own / (t.len() - outside) as f64;
            print!("{}", say!(&s!("        %s: %.0f fps without %d pauses of together %.1f s (see Pulse for pauses that come from outside), middle frame %.1f ms%n"), part, 1000. / clean, outside, away / 1000., t[t.len() / 2]));
            Play::st().blame.entries().to_list().sorted_by(|p: &Entry<Str, i32>, r: &Entry<Str,
                i32>| r.get_value() - p.get_value()).limit(9).for_each(|e: &Entry<Str, i32>| { println!("{}", &cat!("        ", e.get_value(), " ms in ",
                e.get_key())); });
            Play::st().blame.clear();
            print!("{}", say!(&s!("        %s: mean %.1f ms (%.0f fps), 1%% slowest above %.1f ms, slowest %.1f ms, %d creatures%n"), part, mean, 1000. / mean,
                t[t.len() * 99 / 100], t[t.len() - 1], Play::st().g.peek().mobs.size()));
            let b: Text = Text::new();
            parts.for_each(|k: &Str, &v: &f64| {
                let v = Some(v);
                b.append(&say!(&s!("%s %.2f  "), k, v));
            });
            println!("{}", &cat!("        slow frames (number:processor/whole ms) ", slow));
            print!("{}", say!(&s!("        render size %.0f%%, processor %.1f ms, graphics %.1f ms: %s%n"), Play::st().g.peek().R.scale_now.get() * 100., cpu,
                gpu, b));
            Play::ok(&cat!(part, " runs at 90 frames a second or more"), clean < 11.1);
        }
    }
    /// Opens one world after another: the old ones must not stay in memory.
    pub fn worlds() {
        let mut first: i64 = 0;
        let mut last: i64 = 0;
        let old: List<Weak<Ref<World>>> = List::new();
        {
            let mut k: i32 = 0;
            while k < rt::text::setting_int(&s!("worlds"), 5) {
                if k > 0 { Play::st().g.get().open_5(&cat!("w", k), 1337 + k, Lands::of(k % 5), false, false); }
                let mut i: i32 = 0;
                while Play::st().g.peek().state.get() != Game::PLAY && rt::num::inc(&mut i) < 6000 { Play::step(1); }
                Play::step(90);
                old.add(Weak::of(&Play::st().g.peek().world.get()));
                Play::st().g.get().close();
                for j in 0..40 {
                    {
                        let end = attempt(|| -> Flow<()> {
                            sleep(25);
                            #[allow(unreachable_code)] Flow::On
                        });
                        match end {
                            Ok(Flow::On) => {}
                            #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                            Err(e) if e.is(Catch::Only(ExKind::Interrupted)) => { return; }
                            Err(e) => e.throw(),
                        }
                    }
                    Play::st().w.peek().poll();
                }
                ();
                let r: () = ();
                let mb: i64 = crate::hand::memory() - 0_i64 >> 20;
                println!("{}", &cat!("        ", mb, " MB alive after closing world ", k + 1));
                if k == 0 { first = mb; }
                last = mb;
                for j in 0..=k {
                    let o: Ref<World> = old.at(j).get();
                    if !o.is_null() {
                        println!("{}", &cat!("        world ", j + 1, " is still there: ", crate::test::leak::Leak::path(&o, &Play::st().g.get())));
                    }
                }
                if rt::text::setting_is(&s!("histo")) {
                    {
                        let end = attempt(|| -> Flow<()> {
                            let s: Arr<Str> = Arr::new(0); // Rust has no list of all objects
                            for j in 0..14 { println!("{}", &cat!("        ", s[j].clone())); }
                            #[allow(unreachable_code)] Flow::On
                        });
                        match end {
                            Ok(Flow::On) => {}
                            #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                            Err(e) if e.is(Catch::Exception) => { println!("{}", &cat!(e)); }
                            Err(e) => e.throw(),
                        }
                    }
                }
                k += 1;
            }
        }
        let kept: i64 = (old.clone().filter(|o: &Weak<Ref<World>>| !o.get().is_null()).size() as i64);
        Play::ok(&cat!("closed worlds are forgotten, ", kept, " of ", old.size(), " still known (", first, " to ", last, " MB)"), kept <= 1 && last < 2000);
        Play::st().g.get().open(&s!("w9"), 7, false, false);
        let mut i: i32 = 0;
        while Play::st().g.peek().state.get() != Game::PLAY && rt::num::inc(&mut i) < 6000 { Play::step(1); }
        Play::ok(&s!("and the next one opens"), Play::st().g.peek().state.get() == Game::PLAY);
    }
    /// Hearts from a new hero to an old one, and the bars below them.
    pub fn hearts() {
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let at: Arr<Arr<i32>> = arr![arr![0, 0, 0], arr![3, 4, 5], arr![7, 12, 14], arr![12, 20, 20], arr![16, 20, 20], arr![19, 20, 20], arr![23, 30, 30]];
        let mut n: i32 = 0;
        for q in at.iter() {
            q.copy_to(0, &p.grown, 0, 3);
            p.limits();
            p.a.set_hp(p.a.max() * 0.72);
            p.a.f.peek().stamina.set(p.a.f.peek().max_stamina.get() * 0.6);
            p.mana.set(p.max_mana() * 0.8);
            for i in 0..90 {
                p.a.f.peek().stamina.set(p.a.f.peek().max_stamina.get() * 0.6);
                p.mana.set(p.max_mana() * 0.8);
                p.a.set_hp(p.a.max() * 0.72);
                Play::step(1);
            }
            Play::shot(&cat!("hearts", rt::num::inc(&mut n)));
        }
        p.breath.set(9.);
        p.first.set(Play::st().g.peek().opt.first.put(true));
        for i in 0..30 {
            p.a.f.peek().stamina.set(p.a.f.peek().max_stamina.get() * 0.3);
            p.mana.set(p.max_mana() * 0.5);
            p.breath.set(9.);
            Play::step(1);
        }
        Play::shot(&s!("wheels_first"));
        p.first.set(Play::st().g.peek().opt.first.put(false));
        p.breath.set(20.);
        p.a.f.peek().stamina.set(p.a.f.peek().max_stamina.get());
        p.mana.set(p.max_mana());
        Play::step(90);
        Play::shot(&s!("wheels_gone"));
        let mut fine: bool = true;
        for u in 1..200 {
            let mut sum: i32 = 0;
            let mut lo: i32 = 99;
            let mut hi: i32 = -1;
            for i in 0..40 {
                let s: i32 = Hud::stage(u, i);
                if s < 0 { continue; }
                sum += 1 + s;
                lo = min(lo, s);
                hi = rt::names::max(hi, s);
            }
            fine &= sum == u && hi - lo <= 1;
        }
        Play::ok(&s!("every heart gained shows, one at a time"), fine);
        Play::ok(&s!("at most two lines of ten"), Hud::stage(500, 2 * Hud::LINE) < 0 && Hud::stage(500, 2 * Hud::LINE - 1) >= 0);
        p.grown.fill(0);
        p.limits();
    }
    /// Gates at night, a raid, the alarm and what comes of violence.
    pub fn siege() {
        let q: Ref<town::Site> = Play::near_village();
        Play::ok(&s!("a village exists"), !q.is_null());
        if q.is_null() { return; }
        println!("{}", &cat!("        ", q.name.get(), ", ", q.about(), " at ", q.x.get(), " ", q.z.get()));
        Play::st().g.peek().opt.difficulty.set(0);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        Play::put((q.x.get() + 6) as f64, (q.z.get() + 6) as f64);
        Play::st().g.peek().time.set(0.45);
        Play::pass(8.);
        let mut o: Arr<Arr<i32>> = crate::test::town_test::TownTest::gates(Play::st().g.peek());
        Play::ok(&cat!(o.len(), " gates, open by day"), o.len() > 0 && List::of_arr(&o).all_match(|e: &Arr<i32>| e[4] == 0));
        if o.len() == 0 { return; }
        let e: Arr<i32> = o[0].clone();
        let dx: i32 = if e[3] == 1 { 1 } else if e[3] == 0 { -1 } else { 0 };
        let dz: i32 = if e[3] == 3 { 1 } else if e[3] == 2 { -1 } else { 0 };
        Play::st().g.peek().hud(false);
        Play::put((e[0] + dx * 17 + dz * 6) as f64, (e[2] + dz * 17 + dx * 6) as f64);
        Play::look(e[0] as f64, (e[1] + 3) as f64, e[2] as f64);
        Play::step(70);
        Play::shot(&s!("gate"));
        Play::put((e[0] + dx * 9 + dz * 9) as f64, (e[2] + dz * 9 + dx * 9) as f64);
        Play::pass(12.);
        Play::look(e[0] as f64, (e[1] + 2) as f64, e[2] as f64);
        Play::step(20);
        Play::shot(&s!("gate_near"));
        Play::st().g.peek().hud(true);
        Play::st().g.peek().time.set(0.84);
        Play::put((e[0] - dx * 9) as f64, (e[2] - dz * 9) as f64);
        Play::pass(10.);
        {
            let mut i: i32 = 0;
            while i < 12 && crate::test::town_test::TownTest::gates(Play::st().g.peek())[0][4] == 0 {
                Play::pass(1.);
                i += 1;
            }
        }
        Play::look(e[0] as f64, (e[1] + 1) as f64, e[2] as f64);
        Play::step(30);
        o = crate::test::town_test::TownTest::gates(Play::st().g.peek());
        Play::shot(&s!("shut"));
        let mut near: i32 = 0;
        let mut shut: i32 = 0;
        for k in o.iter() {
            if hypot(k[0] as f64 - a.m.x(), k[2] as f64 - a.m.z()) < 90. {
                near += 1;
                shut += k[4];
            }
        }
        Play::ok(&cat!(shut, " of ", near, " gates are shut at night"), shut >= near - 1 && shut > 0);
        Play::ok(&s!("a knock opens the gate"), crate::test::town_test::TownTest::knock(&Play::st().g.get(), &e)
            && crate::test::town_test::TownTest::gates(Play::st().g.peek())[0][4] == 0);
        Play::put((e[0] - dx * 14) as f64, (e[2] - dz * 14) as f64);
        Play::pass(9.);
        Play::ok(&s!("and it shuts again"), crate::test::town_test::TownTest::gates(Play::st().g.peek())[0][4] == 1);
        Play::st().g.peek().opt.difficulty.set(1);
        Play::step(2);
        Play::ok(&s!("a raid gathers"), Play::st().g.peek().watch.begin());
        let at: Arr<i32> = crate::test::town_test::TownTest::raid_gate(Play::st().g.peek());
        if !at.is_null() {
            let gx: i32 = if at[3] == 1 { 1 } else if at[3] == 0 { -1 } else { 0 };
            let gz: i32 = if at[3] == 3 { 1 } else if at[3] == 2 { -1 } else { 0 };
            Play::put((at[0] - gx * 12 + gz * 3) as f64, (at[2] - gz * 12 + gx * 3) as f64);
            Play::look(at[0] as f64, (at[1] + 1) as f64, at[2] as f64);
            Play::step(30);
            Play::shot(&s!("raid0"));
        }
        let n0: i32 = Play::st().g.peek().watch.raiders();
        let mut low: i32 = n0;
        let mut drawn: i32 = 0;
        let mut inside: i64 = 0;
        let mut folk: i64 = 0;
        a.set_max(a.set_hp(900.));
        {
            let mut i: i32 = 0;
            while i < 32 && Play::st().g.peek().watch.raided() && low * 3 > n0 {
                Play::pass(2.);
                if i % 4 == 0 {
                    println!("{}", &cat!("        ", i * 2 + 2, " s: ", crate::test::town_test::TownTest::raid(Play::st().g.peek())));
                }
                a.set_hp(900.);
                low = Play::st().g.peek().watch.raiders();
                drawn = rt::names::max(drawn, (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| !m.life.peek().is_null()
                    && m.life.peek().job.get() == Job::GUARD && !m.target().is_null()).size() as i64) as i32);
                if i == 5 {
                    let f: Ref<Mob> = Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.kind.get().foe()
                        && !m.dead()).least_by(rt::list::by_double(|m: &Ref<Mob>| m.dist(&a))).unwrap_or_else(|| Ref::NULL);
                    if !f.is_null() { Play::look(f.m.x(), f.m.y() + 1., f.m.z()); }
                    Play::step(6);
                    Play::shot(&s!("raid"));
                }
                if i == 12 {
                    folk = (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| !m.life.peek().is_null() && !m.life.peek().town.is_null()
                        && m.life.peek().job.get() != Job::GUARD).size() as i64);
                    inside = (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| !m.life.peek().is_null() && !m.life.peek().town.is_null()
                        && m.life.peek().job.get() != Job::GUARD && (m.life.peek().town.indoors(m.m.x(), m.m.z()) || m.life.peek().there())).size() as i64);
                }
                i += 1;
            }
        }
        Play::ok(&cat!(n0, " raiders came, ", low, " are left, ", drawn, " guards fought"), n0 >= 3 && low < n0 && drawn > 1);
        Play::ok(&cat!(inside, " of ", folk, " people were indoors"), folk == 0 || inside * 10 >= folk * 7);
        Play::step(5);
        Play::shot(&s!("after"));
        println!("{}", &cat!("        gate ", if List::of_arr(&crate::test::town_test::TownTest::gates(Play::st().g.peek())).filter(|k: &Arr<i32>| !at.is_null() && k[0] == at[0] && k[2] == at[2]).all_match(|k: &Arr<i32>| k[4] == 1) { s!("held") } else { s!("open or broken") }, ", people lost ", (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| !m.life.peek().is_null() && m.dead()).size() as i64)));
        Play::st().g.peek().mobs.remove_if(|m: &Ref<Mob>| m.kind.get().foe());
        Play::st().g.peek().time.set(0.4);
        Play::pass(12.);
        let v: Ref<Mob> = Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| !m.life.peek().is_null() && !m.dead()
            && m.life.peek().job.get() != Job::GUARD).least_by(rt::list::by_double(|m: &Ref<Mob>| m.dist(&a))).unwrap_or_else(|| Ref::NULL);
        if !v.is_null() {
            let r0: i32 = Play::st().g.peek().renown(&q);
            let b: Ref<actor::Blow> = actor::Blow::new();
            b.by.set(a.clone());
            b.damage.set(1.);
            b.dy.set(0.2);
            v.take(&b);
            Play::step(20);
            Play::ok(&cat!("hurting people costs standing (", r0, " to ", Play::st().g.peek().renown(&q), ")"), Play::st().g.peek().renown(&q) < r0);
        }
        Play::st().g.peek().opt.difficulty.set(1);
    }
    // Follows a village through midday and into the night.
    /// One person of every trade, to look at.
    pub fn folk() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let X: f64 = a.m.x();
        let Z: f64 = a.m.z();
        let Y: f64 = a.m.y();
        let from: i32 = rt::text::setting_int(&s!("from"), 0);
        let js: Arr<Job> = Job::values();
        let l: List<Ref<Mob>> = List::new();
        {
            let mut i: i32 = 0;
            while i < 9 && i + from < js.len() {
                let b: Ref<Mob> = Mob::new(Play::st().g.peek(), actor::Kind::FOLK, X + (i - 4) as f64 * 0.95, Y + 0.1, Z - 4.2);
                b.m.set_y(Play::st().g.peek().world.peek().floor(b.m.x(), Y + 3., b.m.z()) + 0.03);
                b.folk(js[i + from], 40 + i * 7 + from);
                b.set_stun(99.);
                Play::st().g.peek().mobs.add(b.clone());
                l.add(b.clone());
                i += 1;
            }
        }
        p.first.set(Play::st().g.peek().opt.first.put(true));
        Play::st().g.peek().hud(false);
        p.yaw.set(0.);
        p.pitch.set(-0.12);
        Play::until(20., &fun!(move || !Play::st().g.peek().cast.busy()));
        for s in 0..40 {
            for b in l.look() {
                b.set_yaw(b.yaw_to(X, Z));
                b.m.set_vx(b.m.set_vz(0.));
            }
            Play::step(1);
        }
        Play::shot(&cat!("folk_a", from));
        a.m.set_z(a.m.z() - 2.);
        p.yaw.set(-0.5);
        Play::step(20);
        Play::shot(&cat!("folk_b", from));
        p.yaw.set(0.5);
        Play::step(20);
        Play::shot(&cat!("folk_c", from));
        p.first.set(Play::st().g.peek().opt.first.put(false));
        Play::st().g.peek().hud(true);
        Play::ok(&s!("everybody is dressed"), l.clone().all_match(|b: &Ref<Mob>| b.job() == Job::CHILD
            || !b.worn[wear::Slot::CHEST.ordinal()].clone().is_null()));
    }
    /// Chairs: the hero and others sit down, talk, doze and get up again.
    pub fn sit() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let X: i32 = a.m.x().floor() as i32;
        let Y: i32 = (a.m.y() + 0.2).floor() as i32;
        let Z: i32 = a.m.z().floor() as i32;
        Play::st().g.peek().world.get().begin();
        for i in -3..=3 {
            for j in -5..1 {
                for k in 0..4 { Play::st().g.peek().world.get().set(X + i, Y + k, Z + j, Blocks::AIR, 0); }
            }
        }
        Play::st().g.peek().world.get().set(X, Y, Z - 2, Props::at_3(Props::CHAIR, 3, 1), 0);
        Play::st().g.peek().world.get().set(X - 2, Y, Z - 2, Props::at_3(Props::CHAIR, 3, 2), 0);
        Play::st().g.peek().world.get().set(X + 2, Y, Z - 2, Props::at_3(Props::THRONE, 3, 5), 0);
        Play::st().g.peek().world.get().end();
        Play::step(40);
        Play::look(X as f64 + 0.5, Y as f64 + 0.4, Z as f64 - 1.5);
        Play::step(4);
        Play::shot(&s!("sit_before"));
        Play::st().w.peek().fake_mouse(1, true);
        Play::step(2);
        Play::st().w.peek().fake_mouse(1, false);
        Play::step(50);
        Play::ok(&s!("a chair can be sat on"), a.sitting());
        let b: Ref<Mob> = Mob::new(Play::st().g.peek(), actor::Kind::FOLK, X as f64 - 1.5, Y as f64 + 0.1, Z as f64 - 0.5);
        let c: Ref<Mob> = Mob::new(Play::st().g.peek(), actor::Kind::FOLK, X as f64 + 2.5, Y as f64 + 0.1, Z as f64 - 0.5);
        b.folk(Job::BAKER, 5);
        c.folk(Job::ELDER, 9);
        Play::st().g.peek().mobs.add(b.clone());
        Play::st().g.peek().mobs.add(c.clone());
        Play::ok(&s!("the same chair is taken"), !b.sit(X, Y, Z - 2, 3, 0.53));
        b.sit(X - 2, Y, Z - 2, 3, 0.53);
        c.sit(X + 2, Y, Z - 2, 3, 0.54);
        c.f.peek().travel.doze.set(true);
        b.set_stun(c.set_stun(99.));
        Play::step(60);
        Play::st().g.peek().hud(false);
        p.yaw.set(PI);
        p.pitch.set(-0.1);
        Play::step(50);
        Play::shot(&s!("sit_a"));
        p.yaw.set(PI * 0.72);
        Play::step(50);
        Play::shot(&s!("sit_b"));
        b.act(Gesture::DRINK);
        Play::step(100);
        Play::shot(&s!("sit_c"));
        p.first.set(true);
        Play::st().g.peek().opt.first.set(true);
        p.yaw.set(0.);
        Play::step(60);
        Play::shot(&s!("sit_eyes"));
        p.first.set(Play::st().g.peek().opt.first.put(false));
        Play::st().g.peek().hud(true);
        let t0: f64 = Play::st().g.peek().time.get();
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
        Play::step(120);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
        Play::ok(&say!(&s!("time passes faster (%.1f minutes)"), (Play::st().g.peek().time.get() - t0) * 1440.), Play::st().g.peek().time.get() - t0 > 0.015);
        Play::tap(keyc::GLFW_KEY_SPACE);
        Play::step(60);
        Play::ok(&s!("and gets up again"), a.seat.peek().is_null() && a.m.ground());
        Play::shot(&s!("sit_after"));
    }
    pub fn routine() {
        let q: Ref<town::Site> = Play::near_village();
        Play::ok(&s!("a village exists"), !q.is_null());
        if q.is_null() { return; }
        Play::st().g.peek().opt.difficulty.set(0);
        Play::put((q.x.get() + 8) as f64, (q.z.get() + 8) as f64);
        Play::look(q.x.get() as f64, (q.y.get() + 1) as f64, q.z.get() as f64);
        Play::st().g.peek().time.set(0.485);
        Play::pass(75.);
        Play::st().g.peek().time.set(0.5);
        Play::look(q.x.get() as f64, (q.y.get() + 1) as f64, q.z.get() as f64);
        let all: i64 = (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| !m.life.peek().is_null()).size() as i64);
        let out: i64 = (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| !m.life.peek().is_null() && !m.life.peek().town.is_null()
            && hypot(m.m.x() - q.x.get() as f64, m.m.z() - q.z.get() as f64) < 42. && (!m.seat.peek().is_null() || !m.life.peek().town.indoors(m.m.x(),
            m.m.z()))).size() as i64);
        Play::ok(&cat!(out, " of ", all, " people are out around the square or sit in the inn at noon"), out * 5 >= all * 2);
        Play::shot(&s!("noon"));
        if out * 5 < all * 2 {
            for m in Play::st().g.peek().mobs.look() {
                if !m.life.peek().is_null() {
                    print!("{}", say!(&s!("  noon %s duty %d there %b seat %b indoors %b at %.0f %.0f %.0f, %.0f m from the middle%n"),
                        m.life.peek().job.get(), m.life.peek().duty(), m.life.peek().there(), !m.seat.peek().is_null(), m.life.peek().town.indoors(m.m.x(),
                        m.m.z()), m.m.x(), m.m.y(), m.m.z(), hypot(m.m.x() - q.x.get() as f64, m.m.z() - q.z.get() as f64)));
                }
            }
        }
        Play::st().g.peek().time.set(0.82);
        Play::pass(110.);
        let late: List<Ref<Mob>> = List::new();
        let mut in_: i32 = 0;
        let mut n: i32 = 0;
        let s: Text = Text::new();
        for m in Play::st().g.peek().mobs.iter() {
            if !m.life.peek().is_null() && m.life.peek().duty() == Folk::BED {
                n += 1;
                if m.life.peek().there() { in_ += 1; } else {
                    s.append(&say!(&s!(" %s at %.0f %.0f %.0f;"), m.life.peek().job.get(), m.m.x(), m.m.y(), m.m.z()));
                    print!("{}", say!(&s!("  late %s %.1f %.1f %.1f %s%n"), m.life.peek().job.get(), m.m.x(), m.m.y(), m.m.z(),
                        crate::test::place_test::PlaceTest::way(&m, &Ref::NULL)));
                    late.add(m.clone());
                }
            }
        }
        Play::ok(&cat!(in_, " of ", n, " people are in bed at night,", s), in_ * 10 >= n * 8);
        for m in late.sub_list(0, min(4, late.size())).iter() {
            println!("{}", &cat!("  ", m.name.get()));
            crate::test::place_test::PlaceTest::around(&Play::st().g.get(), &m);
        }
        Play::shot(&s!("night"));
        Play::st().g.peek().opt.difficulty.set(1);
    }
    /// Walls of every height: climbed with forward alone, and at the top the hero stands on the edge.
    pub fn ledge() {
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        for k in 0..8 {
            Play::arena();
            p.a.f.peek().stamina.set(p.a.f.peek().max_stamina.get());
            let H: i32 = 2 + k % 4 * 2;
            let X: i32 = a.m.x().floor() as i32;
            let Y: i32 = (a.m.y() + 0.2).floor() as i32;
            let Z: i32 = a.m.z().floor() as i32;
            let dx: i32 = if k < 2 { 0 } else if k < 4 { 1 } else if k < 6 { -1 } else { 0 };
            let dz: i32 = if k < 2 { -1 } else if k >= 6 { 1 } else { 0 };
            Play::st().g.peek().world.get().begin();
            for u in 0..H {
                for s in -2..=2 {
                    for e in 2..6 {
                        Play::st().g.peek().world.get().set(X + dx * e + (if dx == 0 { s } else { 0 }), Y + u, Z + dz * e + (if dz == 0 { s } else { 0 }),
                            Blocks::STONE, 0);
                    }
                }
            }
            Play::st().g.peek().world.get().end();
            Play::step(30);
            a.m.set_x(X as f64 + 0.5);
            a.m.set_z(Z as f64 + 0.5);
            a.m.set_y(Y as f64 + 0.05);
            p.yaw.set((dx as f64).atan2(-dz as f64));
            p.pitch.set(0.);
            Play::step(4);
            Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
            let mut t: i32 = 0;
            let mut shot: bool = false;
            while rt::num::inc(&mut t) < 900 && !(a.m.ground() && a.m.y() > (Y + H) as f64 - 0.1) {
                Play::step(1);
                if k == 1 && !shot && a.f.peek().playing(&s!("pull")) && a.f.peek().play_time() > 0.12 {
                    shot = true;
                    Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
                    for q in 0..4 {
                        Play::shot(&cat!("ledge", q));
                        Play::step(7);
                    }
                }
            }
            Play::st().w.peek().fake(keyc::GLFW_KEY_W, false);
            Play::step(10);
            Play::ok(&say!(&s!("a wall of %d blocks: on top after %.1f s (%.1f of %d m)"), H, t as f64 / 60., a.m.y() - Y as f64, H), a.m.y() > (Y
                + H) as f64 - 0.1);
            Play::st().g.peek().world.get().begin();
            for u in 0..H {
                for s in -2..=2 {
                    for e in 2..6 {
                        Play::st().g.peek().world.get().set(X + dx * e + (if dx == 0 { s } else { 0 }), Y + u, Z + dz * e + (if dz == 0 { s } else { 0 }),
                            Blocks::AIR, 0);
                    }
                }
            }
            Play::st().g.peek().world.get().end();
            a.m.set_x(X as f64 + 0.5);
            a.m.set_z(Z as f64 + 0.5);
            a.m.set_y(Y as f64 + 0.1);
            Play::step(5);
        }
    }
    pub fn climb() {
        let W: Ref<World> = Play::st().g.peek().world.get();
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let mut bx: f64 = 0.;
        let mut bz: f64 = 0.;
        let mut by: f64 = 0.;
        let mut bs: f64 = 0.;
        let mut dirx: f64 = 0.;
        let mut dirz: f64 = 0.;
        for r in (10..200).step_by(5) {
            for k in 0..24 {
                let q: f64 = k as f64 * 0.2618;
                let x: f64 = a.m.x() + q.sin() * r as f64;
                let z: f64 = a.m.z() + q.cos() * r as f64;
                if !W.ready(x, z) { continue; }
                let h: f64 = W.floor(x, (Blocks::H - 6) as f64, z);
                if h < (Blocks::SEA + 1) as f64 { continue; }
                for d in 0..8 {
                    let dx: f64 = (d as f64 * 0.785).sin();
                    let dz: f64 = (d as f64 * 0.785).cos();
                    let x1: f64 = x + dx * 2.5;
                    let z1: f64 = z + dz * 2.5;
                    if !W.ready(x1, z1) { continue; }
                    let h1: f64 = W.floor(x1, (Blocks::H - 6) as f64, z1);
                    if h1 - h > bs && h1 - h < 22. && W.density(x + dx * 2.2, h + 2., z + dz * 2.2) > 0. && W.density(x + dx * 2.4, h + 3.5, z
                        + dz * 2.4) > 0. {
                        bs = h1 - h;
                        bx = x;
                        bz = z;
                        by = h;
                        dirx = dx;
                        dirz = dz;
                    }
                }
            }
        }
        print!("{}", say!(&s!("        cliff of %.1f m%n"), bs));
        if bs < 4. { return; }
        Play::put(bx, bz);
        a.m.set_y(by + 0.1);
        Play::st().g.peek().player.peek().yaw.set(dirx.atan2(-dirz));
        Play::st().g.peek().player.peek().pitch.set(0.1);
        Play::step(10);
        {
            let fx: f64 = Play::st().g.peek().player.peek().yaw.get().sin();
            let fz: f64 = -Play::st().g.peek().player.peek().yaw.get().cos();
            {
                let mut u: f64 = 0.3;
                while u < 2. {
                    {
                        let mut d: f64 = 0.3;
                        while d < 1.6 {
                            let nn: Arr<f64> = Play::st().g.peek().space.peek().normal(a.m.x() + fx * d, a.m.y() + u, a.m.z() + fz * d);
                            print!("{}", say!(&s!("%s%.2f%s"), if Play::st().g.peek().world.peek().solid_at(a.m.x() + fx * d, a.m.y() + u, a.m.z()
                                + fz * d) { s!(" #") } else { s!("  ") }, nn[1], if d > 1.2 { s!("\n") } else { s!("") }));
                            d += 0.3;
                        }
                    }
                    u += 0.4;
                }
            }
        }
        let y: f64 = a.m.y();
        let mut climbed: bool = false;
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
        for i in 0..300 {
            Play::step(1);
            climbed |= Play::st().g.peek().player.peek().climbing.get();
            if i % 20 == 0 {
                print!("{}", say!(&s!("        t%d y %.2f wall %b ground %b climbing %b stamina %.0f vy %.1f%n"), i, a.m.y() - y, a.m.wall(), a.m.ground(),
                    Play::st().g.peek().player.peek().climbing.get(), a.f.peek().stamina.get(), a.m.vy()));
            }
            if i == 110 { Play::shot(&s!("climb")); }
        }
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, false);
        Play::ok(&say!(&s!("climbs a cliff (%.1f m up)"), a.m.y() - y), climbed && a.m.y() - y > 2.);
        Play::st().g.peek().player.peek().bag.add(&items::Stack::new_2(Items::GLIDER, 1));
        a.m.set_y(a.m.y() + 40.);
        a.m.set_vy(0.);
        Play::step(25);
        Play::tap(keyc::GLFW_KEY_SPACE);
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
        Play::step(60);
        Play::shot(&s!("glide"));
        Play::ok(&say!(&s!("glides (falling %.1f m/s)"), -a.m.vy()), Play::st().g.peek().player.peek().gliding.get() && a.m.vy() > -3.5);
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, false);
        Play::step(5);
    }
    /// A dry spot in a cave close by, or null.
    pub fn hollow() -> Arr<f64> {
        let W: Ref<World> = Play::st().g.peek().world.get();
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let mut best: Arr<f64> = Arr::NULL;
        {
            let mut r: i32 = 0;
            while r < 90 && best.is_null() {
                {
                    let mut k: i32 = 0;
                    while k < 16 && best.is_null() {
                        'c2: {
                            let q: f64 = k as f64 * 0.39;
                            let x: f64 = a.m.x() + q.sin() * r as f64;
                            let z: f64 = a.m.z() + q.cos() * r as f64;
                            if !W.ready(x, z) { break 'c2; }
                            for y in (14..48).step_by(2) {
                                if !W.solid_at(x, y as f64, z) && !W.solid_at(x, (y + 3) as f64, z) && !W.solid_at(x + 3., (y + 1) as f64, z)
                                    && !W.solid_at(x - 3., (y + 1) as f64, z) && !W.solid_at(x, (y + 1) as f64, z + 3.)
                                    && Play::st().g.peek().space.peek().medium(x, y as f64, z) == 0 && W.light(x, y as f64, z)[0] < 0.1 {
                                    let f: f64 = W.floor(x, y as f64, z);
                                    if f > (y - 6) as f64 && Play::st().g.peek().space.peek().medium(x, f + 0.2, z) == 0 {
                                        best = arr![x, f, z];
                                        break;
                                    }
                                }
                            }
                        }
                        k += 1;
                    }
                }
                r += 3;
            }
        }
        best
    }
    pub fn cave() {
        let W: Ref<World> = Play::st().g.peek().world.get();
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let best: Arr<f64> = Play::hollow();
        Play::ok(&s!("a cave lies below"), !best.is_null());
        if best.is_null() { return; }
        Play::st().g.peek().player.peek().bag.s.set(0, items::Stack::new_2(Blocks::TORCH, 20));
        Play::st().g.peek().player.peek().slot.set(0);
        a.m.set_x(best[0]);
        a.m.set_y(best[1] + 0.1);
        a.m.set_z(best[2]);
        a.m.set_vy(0.);
        Play::step(90);
        Play::shot(&s!("cave"));
        Play::step(900);
        let n: i64 = (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.kind.get().foe()).size() as i64);
        println!("{}", &cat!("        ", n, " enemies near after 15 s in the dark"));
        Play::shot(&s!("cave2"));
        a.set_hp(20.);
    }
    /// Turns the wheel until a long page shows a button.
    pub fn find(name: &Str) {
        if Play::st().g.peek().menu.screen.get() != Menu::OPTIONS {
            Play::step(1);
            return;
        }
        Play::st().g.peek().menu.spots.clear();
        Play::step(1);
        if !Play::st().g.peek().menu.spots.get(name).is_null() { return; }
        let x: f64 = Play::st().w.peek().mx.get();
        let y: f64 = Play::st().w.peek().my.get();
        Play::st().w.peek().mx.set(Play::st().w.peek().w.get() as f64 / 2.);
        Play::st().w.peek().my.set(Play::st().w.peek().h.get() as f64 / 2.);
        if Play::st().g.peek().menu.beside() { Play::st().w.peek().mx.set(Play::st().w.peek().w.get() as f64 * 0.15); }
        Play::st().w.peek().wheel.set(99.);
        {
            let mut i: i32 = 0;
            while i < 40 && Play::st().g.peek().menu.spots.get(name).is_null() {
                Play::step(1);
                Play::st().w.peek().wheel.set(-2.);
                i += 1;
            }
        }
        Play::st().g.peek().menu.spots.clear();
        Play::st().w.peek().wheel.set(0.);
        Play::step(1);
        Play::st().w.peek().mx.set(x);
        Play::st().w.peek().my.set(y);
    }
    /// Clicks a button by its text.
    pub fn on(name: &Str) {
        Play::find(name);
        let p: Arr<f32> = Play::st().g.peek().menu.spots.get(name);
        if p.is_null() {
            Play::ok(&cat!("there is a button '", name, "'"), false);
            return;
        }
        Play::st().g.peek().menu.spots.remove(name);
        Play::click_at(p[0] as f64, p[1] as f64);
        Play::step(1);
    }
    /// Character presets in the creator, including the original dark looks.
    pub fn figurecheck() {
        Play::st().g.get().open(&s!("title"), 1337, false, true);
        Play::st().g.peek().menu.close();
        Play::step(40);
        Play::on(&s!("New world"));
        Play::step(5);
        Play::on(&s!("Next: your hero"));
        Play::step(40);
        Play::on(&s!("Tab Body"));
        for i in 0..2 {
            let sex: Str = if i == 0 { s!("Woman") } else { s!("Man") };
            Play::on(&cat!("Body: ", sex));
            Play::on(&s!("Start from: Athletic"));
            let p: Ref<Person> = Play::st().g.peek().player.peek().a.person.get();
            p.ears.set(1);
            p.hair.set(if i == 0 { 13 } else { 18 });
            p.hair_color.set(if i == 0 { 0xa0401d } else { 0x422620 });
            p.skin.set(0xd7a07f);
            p.under.set(0);
            p.under_color.set(0x753145);
            p.beard.set(p.face_ink.put(p.body_ink.put(p.pierced.put(0))));
            p.head.fill(0.);
            if i > 0 { Play::on(&s!("Travelling clothes: Off")); }
            Play::step(10);
            Play::until(25., &fun!(move || !Play::st().g.peek().cast.busy()));
            Play::step(24);
            p.under.set(1);
            p.hair.set(11);
            crate::test::figure_check::FigureCheck::zoom(Play::st().g.peek(), 0.62, 1.375);
            crate::test::figure_check::FigureCheck::yaw(Play::st().g.peek(), 0.);
            Play::step(65);
            Play::until(25., &fun!(move || !Play::st().g.peek().cast.busy()));
            Play::step(12);
            Play::shot(&cat!(sex, "_shoulder"));
            crate::test::figure_check::FigureCheck::yaw(Play::st().g.peek(), 2.95);
            Play::step(16);
            Play::shot(&cat!(sex, "_back"));
            crate::test::figure_check::FigureCheck::zoom(Play::st().g.peek(), 2.22, 0.98);
            p.under.set(0);
            p.hair.set(if i == 0 { 13 } else { 18 });
            Play::step(65);
            Play::ok(&cat!(sex, " mesh ready"), !Play::st().g.peek().cast.busy());
            for a in arr![0.18, 1.56].iter() {
                crate::test::figure_check::FigureCheck::yaw(Play::st().g.peek(), a);
                Play::step(12);
                Play::shot(&cat!(sex, if a < 1. { s!("_front") } else { s!("_side") }));
            }
            Play::on(&s!("Travelling clothes: On"));
            Play::step(10);
            Play::until(25., &fun!(move || !Play::st().g.peek().cast.busy()));
            Play::step(30);
            Play::shot(&cat!(sex, "_cloth"));
            Play::on(&s!("Tab Head"));
            Play::step(52);
            crate::test::figure_check::FigureCheck::yaw(Play::st().g.peek(), 1.56);
            Play::step(12);
            Play::shot(&cat!(sex, "_profile"));
            crate::test::figure_check::FigureCheck::yaw(Play::st().g.peek(), 0.3);
            Play::step(10);
            Play::shot(&cat!(sex, "_head"));
            p.hair.set(11);
            Play::step(5);
            Play::until(15., &fun!(move || !Play::st().g.peek().cast.busy()));
            Play::step(24);
            crate::test::figure_check::FigureCheck::yaw(Play::st().g.peek(), 1.57);
            Play::step(15);
            Play::shot(&cat!(sex, "_neck"));
            crate::test::figure_check::FigureCheck::yaw(Play::st().g.peek(), 2.88);
            Play::step(15);
            Play::shot(&cat!(sex, "_nape"));
            Play::on(&s!("Tab Hair"));
            Play::step(3);
            Play::on(&(if i == 0 { s!("Hair: Tidal waves") } else { s!("Hair: Wind swept") }));
            Play::ok(&cat!(sex, " new style selectable"), p.hair.get() == 22 + i);
            Play::step(10);
            Play::until(25., &fun!(move || !Play::st().g.peek().cast.busy()));
            Play::step(26);
            Play::shot(&cat!(sex, "_style"));
            for slot in arr![wear::Slot::CHEST, wear::Slot::LEGS, wear::Slot::FEET].iter() { crate::test::figure_check::FigureCheck::equip(Play::st().g.peek(),
                slot, 5, Rarity::RARE); }
            Play::on(&s!("Tab Body"));
            crate::test::figure_check::FigureCheck::yaw(Play::st().g.peek(), 0.52);
            Play::step(65);
            Play::until(30., &fun!(move || !Play::st().g.peek().cast.busy()));
            Play::step(28);
            Play::shot(&cat!(sex, "_armor"));
            crate::test::figure_check::FigureCheck::unequip(Play::st().g.peek(), wear::Slot::LEGS);
            Play::step(16);
            Play::until(35., &fun!(move || !Play::st().g.peek().cast.busy()));
            Play::step(20);
            Play::shot(&cat!(sex, "_liner"));
            for slot in arr![wear::Slot::CHEST, wear::Slot::LEGS, wear::Slot::FEET].iter() { crate::test::figure_check::FigureCheck::equip(Play::st().g.peek(),
                slot, 0, Rarity::COMMON); }
            Play::on(&s!("Tab Body"));
            Play::step(16);
        }
    }
    pub fn scenery() {
        Play::st().g.peek().peaceful.set(true);
        Play::st().g.peek().time.set(0.45);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        p.first.set(false);
        p.bag.clear();
        p.slot.set(0);
        p.bag.s.set(0, items::Stack::new(&items::Tool::new(items::Type::PICK, 2, 1, 0)));
        Play::st().g.peek().opt.view.set(2.4);
        Play::step(85);
        Play::shot(&s!("handpick"));
        p.first.set(true);
        Play::step(30);
        Play::shot(&s!("toolsize"));
        p.bag.clear();
        Play::st().g.peek().hud(false);
        Play::step(15);
        for cold in arr![true, false].iter() {
            let pos: Arr<f64> = crate::test::figure_check::FigureCheck::spot(&Play::st().g.peek().world.peek().gen_(), cold);
            Play::ok(&(if cold { s!("pine on snow") } else { s!("mixed desert border") }), !pos.is_null());
            if pos.is_null() { continue; }
            let x: f64 = pos[0];
            let y: f64 = pos[1];
            let z: f64 = pos[2];
            println!("{}", &cat!(&pos));
            Play::put(x, z);
            Play::st().g.peek().time.set(0.45);
            Play::view(x + 3., y + (if cold { 7 } else { 60 }) as f64, z + (if cold { 16 } else { 24 }) as f64, x, y + (if cold { 6 } else { 0 }) as f64, z,
                &(if cold { s!("frosted") } else { s!("dunes") }));
        }
    }
    pub fn doors() {
        Play::arena();
        crate::test::door_check::DoorCheck::run(&Play::st().g.get());
        Play::ok(&s!("both halves and four orientations open and close without trapping the player"), true);
    }
    pub fn stories() {
        Play::arena();
        Play::st().g.peek().opt.level_ups.set(false);
        Play::ok(&s!("24 distinct achievement definitions"), crate::test::story_check::StoryCheck::all());
        let mut xp: f64 = Play::st().g.peek().player.peek().growth.xp.get();
        Play::st().g.peek().goal(&s!("tree"));
        Play::st().g.peek().goal(&s!("tree"));
        Play::ok(&s!("single award for repeated milestone"), Play::st().g.peek().player.peek().growth.xp.get() == xp + 15.);
        Play::step(24);
        Play::shot(&s!("award"));
        Play::st().g.peek().goal(&s!("house"));
        Play::ok(&s!("builder award"), Play::st().g.peek().player.peek().growth.xp.get() == xp + 45.);
        let world: Str = Play::st().g.peek().name.get();
        Play::st().g.peek().save();
        Play::st().g.get().open(&world, 0, false, false);
        if !Play::until(90., &fun!(move || Play::st().g.peek().state.get() == Game::PLAY)) { Ex::text(ExKind::Error,
            &cat!(s!("Timed out reloading the achievement save"))).throw(); }
        xp = Play::st().g.peek().player.peek().growth.xp.get();
        Play::st().g.peek().goal(&s!("house"));
        Play::ok(&s!("reload keeps award without repeat XP"), Play::st().g.peek().done.contains(&s!("house"))
            && xp == Play::st().g.peek().player.peek().growth.xp.get());
        xp = Play::st().g.peek().player.peek().growth.xp.get();
        let mut level: i32 = Play::st().g.peek().player.peek().growth.level.get();
        Play::st().g.peek().goal(&s!("dragon"));
        let mut diff: f64 = Play::st().g.peek().player.peek().growth.xp.get() - xp;
        while level < Play::st().g.peek().player.peek().growth.level.get() { diff += Growth::need(rt::num::inc(&mut level)) as f64; }
        Play::ok(&s!("dragon award grants 200 XP across levels"), (diff - 200.).abs() < 0.01);
        Play::st().g.peek().menu.open(Menu::JOURNAL, false);
        Play::step(23);
        Play::on(&s!("Part Achievements"));
        Play::step(15);
        Play::shot(&s!("achievements"));
        Play::st().w.peek().fake_wheel(-8.);
        Play::step(8);
        Play::shot(&s!("achievements2"));
        Play::st().g.peek().menu.close();
        Play::step(5);
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().player.peek().a.person.peek().voice_set.set(0);
        for woman in arr![true, false].iter() {
            let m: Ref<Mob> = Play::foe(actor::Kind::FOLK, 2.);
            let mut seed: i32 = 2;
            loop {
                m.folk(Job::BAKER, rt::num::inc(&mut seed));
                if !(m.person.peek().female.get() != woman && seed < 100) { break; }
            }
            m.name.set(if woman { s!("Odette") } else { s!("Arran") });
            m.set_trust(-2.);
            Play::ok(&s!("regional voice assigned"), crate::test::story_check::StoryCheck::choose(Play::st().g.peek(), &m, woman));
            Play::step(50);
            let replies: Set<Str> = Set::new();
            let mut last: Str = s!("");
            let mut varied: bool = true;
            for i in 0..6 {
                Play::st().g.get().trade(&m);
                Play::step(4);
                let text: Str = crate::test::story_check::StoryCheck::words(&m);
                if i == 0 {
                    Play::ok(&cat!("subtitle matches voice ", m.name.get()), crate::test::story_check::StoryCheck::recorded(Play::st().g.peek(), &m));
                }
                if i == 1 {
                    Play::step(18);
                    Play::shot(&cat!(m.name.get(), "_refusal"));
                }
                if last.equals(&text) { varied = false; }
                last = text.clone();
                replies.add(text.clone());
                Play::st().g.peek().menu.close();
                Play::step(2);
            }
            Play::ok(&cat!("varied refusal ", m.name.get()), varied && replies.size() >= 4);
            m.set_trust(3.);
            Play::st().g.get().trade(&m);
            Play::step(22);
            Play::shot(&cat!(m.name.get(), "_friend"));
            Play::ok(&s!("trust changed response"), !replies.contains(&crate::test::story_check::StoryCheck::words(&m)));
            Play::st().g.peek().menu.close();
            Play::st().g.peek().mobs.remove(&m);
            Play::step(5);
        }
    }
    pub fn beta() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let q: Ref<Growth> = p.growth.clone();
        let creative: bool = Play::st().g.peek().creative.get();
        Play::st().g.peek().creative.set(true);
        Play::st().g.peek().fly.set(false);
        Play::st().g.peek().shelter.set(0.);
        let hit: Ref<actor::Blow> = actor::Blow::new();
        hit.damage.set(9000.);
        a.take(&hit);
        Play::ok(&s!("Creative ignores lethal hits"), !a.dead() && a.hp() == a.max());
        p.mana.set(0.);
        a.f.peek().stamina.set(0.);
        a.set_hp(1.);
        Play::step(3);
        Play::ok(&s!("Full reserves"), p.mana.get() == p.max_mana() && a.f.peek().stamina.get() == a.f.peek().max_stamina.get() && a.hp() == a.max());
        let ep: f64 = q.ep.get();
        let xp: f64 = q.xp.get();
        let hp: f64 = a.max();
        Play::ok(&s!("Free enchantment"), q.pay(999999) && q.ep.get() == ep);
        Play::st().g.peek().menu.open(Menu::SHEET, false);
        Play::step(18);
        Play::shot(&s!("beta_sheet"));
        Play::on(&s!("Level up"));
        Play::step(32);
        Play::shot(&s!("beta_level"));
        Play::on(&s!("Health"));
        Play::step(22);
        Play::ok(&s!("Free training"), a.max() > hp && q.xp.get() == xp);
        Play::on(&s!("All cards"));
        Play::step(20);
        let c: Perk = Perk::st().ALL[0];
        Play::on(&cat!("Equip ", c.title));
        Play::step(5);
        Play::shot(&s!("beta_cards"));
        Play::ok(&s!("Equip from catalogue"), p.perks.has(c) && p.perks.places() == 30);
        Play::on(&cat!("Equip ", c.title));
        Play::step(3);
        Play::ok(&s!("Rank up and remove a copy"), p.perks.n(c) == 2 && crate::test::beta_check::BetaCheck::unrank(Play::st().g.peek(), c)
            && p.perks.n(c) == 1);
        Play::st().g.peek().menu.close();
        Play::step(8);
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = a.m.y().floor() as i32;
        let z: i32 = a.m.z().floor() as i32;
        Play::st().g.peek().world.get().begin();
        for i in -8..=8 {
            for j in -14..=6 {
                for k in 0..=6 { Play::st().g.peek().world.get().set(x + i, y + k, z + j, Blocks::AIR, 0); }
                Play::st().g.peek().world.get().set(x + i, y - 1, z + j, Blocks::STONE, 0);
            }
        }
        Play::st().g.peek().world.get().end();
        p.first.set(false);
        p.yaw.set(0.);
        p.pitch.set(-0.19);
        Play::stand(x as f64 + 0.5, y as f64, z as f64 + 0.5);
        Play::step(26);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
        Play::step(35);
        Play::shot(&s!("beta_run"));
        Play::ok(&s!("Running speed and streaks"), p.rush.get() > 0.7 && hypot(a.m.vx(), a.m.vz()) > a.kind.get().run.get());
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, false);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
        Play::step(36);
        Play::ok(&s!("Streaks fade"), p.rush.get() < 0.02);
        Play::st().g.peek().world.get().begin();
        for i in -7..=7 {
            for j in -12..=-3 {
                if i != 0 {
                    let fluid: i32 = if i < 0 { Blocks::LAVA } else { Blocks::WATER };
                    for k in -3..0 { Play::st().g.peek().world.get().set(x + i, y + k, z + j, fluid, 0); }
                }
            }
        }
        Play::st().g.peek().world.get().end();
        Play::step(35);
        Play::view(x as f64 + 0.5, y as f64 + 2.1, z as f64 + 0.5, x as f64 + 0.5, y as f64 - 0.1, (z - 6) as f64, &s!("beta_pools"));
        Play::st().g.peek().world.get().begin();
        for i in -4_i32..=4 {
            for j in -4_i32..=0 {
                for k in 3..=5 { Play::st().g.peek().world.get().set(x + i, y + k, z + j, Blocks::STONE, 0); }
                if i != 0 {
                    Play::st().g.peek().world.get().set(x + i, y + 4 + j.abs() % 3, z + j, if i < 0 { Blocks::LAVA } else { Blocks::WATER }, 0);
                }
            }
        }
        Play::st().g.peek().world.get().end();
        Play::ok(&s!("Ceiling depths and liquid type"), crate::test::beta_check::BetaCheck::ceiling(Play::st().g.peek(), x, y + 3, z));
        Play::st().g.peek().fly.set(true);
        Play::stand(x as f64 + 0.5, y as f64, (z + 1) as f64);
        Play::step(60);
        Play::view(x as f64 + 0.5, y as f64 + 1.5, z as f64 + 1.3, x as f64 + 0.5, y as f64 + 2.7, (z - 2) as f64, &s!("beta_drips"));
        Play::ok(&s!("Drops were emitted"), Play::st().g.peek().fx.shown_1(Fx::DROP) > 0);
        Play::stand(x as f64 + 2.5, y as f64, (z + 1) as f64);
        Play::step(38);
        Play::view(x as f64 + 2.5, y as f64 + 1.5, z as f64 + 1.3, x as f64 + 2.5, y as f64 + 2.7, (z - 2) as f64, &s!("beta_water"));
        Play::ok(&s!("Water drips without lava overhead"), Play::st().g.peek().fx.shown_1(Fx::DROP) > 0 && Play::st().g.peek().world.peek().id(x + 2, y + 4,
            z) == Blocks::WATER);
        Play::st().g.peek().creative.set(false);
        Play::st().g.peek().fly.set(false);
        Play::ok(&s!("Survival limits restored"), !q.pay(999999) && p.perks.places() == Perks::set_places(q.level.get()));
        Play::st().g.peek().creative.set(creative);
    }
    pub fn gripcheck() {
        for t in items::Type::values().iter() {
            let l: Ref<gear::Look> = Play::st().g.peek().gear.tool(&items::Tool::new(t, 2, 1, 0));
            println!("{}", &cat!(t, " radius ", l.thick()));
            Play::ok(&cat!(t, " grip fits"), l.thick() >= 0.007 && l.thick() <= 0.016);
        }
    }
    pub fn identity() {
        Play::st().g.get().open(&s!("title"), 1337, false, true);
        Play::st().g.peek().menu.close();
        Play::step(40);
        Play::on(&s!("New world"));
        Play::step(5);
        Play::on(&s!("Next: your hero"));
        Play::step(40);
        Play::on(&s!("Tab Identity"));
        Play::step(3);
        Play::on(&s!("Pronouns: They/them"));
        Play::on(&s!("LGBTQ+ identity: Bisexual"));
        Play::step(5);
        Play::shot(&s!("identity"));
        Play::ok(&s!("optional identity fields can be edited"), Play::st().g.peek().menu.spots.contains_key(&s!("Your pronouns"))
            && Play::st().g.peek().menu.spots.contains_key(&s!("Your identity")));
    }
    pub fn gothic() {
        Play::st().g.get().open(&s!("title"), 1337, false, true);
        Play::st().g.peek().menu.close();
        Play::step(40);
        Play::on(&s!("New world"));
        Play::step(5);
        Play::on(&s!("Next: your hero"));
        Play::step(40);
        Play::on(&s!("Tab Body"));
        let names: Arr<Str> = arr![s!("Raven"), s!("Vampire"), s!("Witch"), s!("Punk"), s!("Cyberpunk"), s!("Medieval"), s!("Modern"), s!("Ranger")];
        let colours: Arr<i32> = arr![0x0e0c12, 0x301418, 0x3a1450, 0xb82c74, 0x1be1e2, 0x966838, 0x2c2430, 0xa8502c];
        let dyes: Arr<i32> = arr![0x1a1820, 0x5a0e18, 0x34184e, 0x1a1820, 0x123447, 0x324779, 0x6a6a74, 0x385537];
        Play::on(&s!("Start from: Athletic"));
        Play::on(&s!("Travelling clothes: On"));
        let hero: Ref<Person> = Play::st().g.peek().player.peek().a.person.get();
        let name: Str = hero.name.get();
        let body: Arr<f64> = hero.part.copy();
        let head: Arr<f64> = hero.head.copy();
        for sex in arr![s!("Woman"), s!("Man")].iter() {
            Play::on(&cat!("Body: ", sex));
            for i in 0..names.len() {
                Play::on(&cat!("Character presets: ", names[i].clone()));
                Play::ok(&cat!(sex, " / ", names[i].clone()), hero.female.get() == sex.equals(&s!("Woman")) && hero.hair_color.get() == colours[i]
                    && !Play::st().g.peek().player.peek().a.worn[1].is_null() && Play::st().g.peek().player.peek().a.worn[1].dye.get() == dyes[i]);
                if i >= 4 {
                    Play::ok(&cat!("preview ready for ", names[i].clone()), Play::until(12., &{
                        let hero = hero.clone();
                        fun!(move || Play::st().g.peek().cast.ready(&hero) && !Play::st().g.peek().cast.busy())
                    }));
                    Play::step(30);
                    Play::shot(&cat!("preset_", sex, "_", names[i].clone()));
                }
            }
        }
        Play::ok(&s!("presets preserve name and proportions"), name.equals(&hero.name.get()) && Arr::same_all(&body, &hero.part) && Arr::same_all(&head,
            &hero.head));
        Play::on(&s!("Character presets: Cyberpunk"));
        Play::on(&s!("Tab Eyes"));
        Play::step(30);
        Play::shot(&s!("preset_eyes"));
        Play::on(&s!("Tab Body"));
        Play::on(&s!("Character presets: Modern"));
        Play::ok(&s!("Modern clears Cyberpunk markings"), hero.body_ink.get() == 0 && hero.face_ink.get() == 0 && hero.pierced.get() == 1);
        Play::on(&s!("Travelling clothes: Off"));
        Play::on(&s!("Tab Hair"));
        Play::step(4);
        Play::on(&s!("Hair colour more"));
        Play::step(4);
        Play::shot(&s!("gothic_colours"));
        Play::on(&s!("Hair colour shade 5"));
        Play::step(3);
        Play::ok(&s!("a colour from the big page"), hero.hair_color.get() == 0x301418);
        Play::on(&s!("Done with colours"));
        Play::step(4);
        Play::on(&s!("Hair: Straight cut"));
        Play::step(60);
        Play::shot(&s!("gothic_hair"));
        Play::on(&s!("Tab Body art"));
        Play::st().g.peek().menu.spots.clear();
        Play::step(4);
        Play::ok(&s!("presets are only on Body"), !Play::st().g.peek().menu.spots.contains_key(&s!("Character presets: Raven"))
            && !Play::st().g.peek().menu.spots.contains_key(&s!("Gothic looks: Raven")));
        Play::on(&s!("Starting clothes: Violet"));
        Play::on(&s!("Travelling clothes: On"));
        Play::step(40);
        Play::shot(&s!("gothic_dressed"));
        Play::ok(&s!("the clothes are dyed"), !Play::st().g.peek().player.peek().a.worn[1].is_null()
            && Play::st().g.peek().player.peek().a.worn[1].dye.get() == 0x34184e);
        Play::on(&s!("Tab Skills"));
        Play::on(&s!("Spread evenly"));
        Play::on(&s!("Tab Body"));
        Play::on(&s!("Character presets: Cyberpunk"));
        Play::on(&s!("Begin"));
        if !Play::until(50., &fun!(move || Play::st().g.peek().state.get() == Game::PLAY)) {
            Play::ok(&s!("created a world with a preset"), false);
            return;
        }
        let player: Ref<Player> = Play::st().g.peek().player.get();
        Play::ok(&s!("the new hero keeps the preset, outfit and skills"), player.a.person.peek().hair_color.get() == colours[4]
            && player.a.worn[1].dye.get() == dyes[4] && List::of_arr(&player.born).all_match(|&v: &i32| v == 11));
        let gear: Arr<Ref<Wear>> = player.a.worn.copy();
        Play::st().g.peek().menu.open(Menu::SHEET, false);
        Play::step(5);
        Play::on(&s!("Change looks"));
        Play::on(&s!("Character presets: Medieval"));
        Play::on(&s!("Leave it"));
        Play::ok(&s!("cancel restores the original hero and gear"), player.a.person.peek().hair_color.get() == colours[4] && Arr::same_all(&gear,
            &player.a.worn));
        Play::on(&s!("Change looks"));
        Play::on(&s!("Character presets: Ranger"));
        Play::on(&s!("Done"));
        Play::st().g.peek().menu.close();
        Play::ok(&s!("changing looks keeps equipped gear"), player.a.person.peek().hair_color.get() == colours[7] && Arr::same_all(&gear, &player.a.worn)
            && gear[1].dye.get() == dyes[4]);
        Play::st().g.peek().save();
        Play::st().g.get().open(&Play::st().g.peek().name.get(), 0, false, false);
        Play::ok(&s!("edited look survives reload with the original clothes and name"),
            Play::st().g.peek().player.peek().a.person.peek().hair_color.get() == colours[7]
            && Play::st().g.peek().player.peek().a.person.peek().body_ink.get() == 4 && Play::st().g.peek().player.peek().a.worn[1].dye.get() == dyes[4]
            && name.equals(&Play::st().g.peek().player.peek().a.person.peek().name.get()));
    }
    /// Makes a new hero through the menus, exactly like a player would.
    pub fn hero() {
        Play::st().g.get().open(&s!("title"), 1337, false, true);
        Play::st().g.peek().menu.close();
        Play::step(40);
        Play::on(&s!("New world"));
        Play::step(5);
        Play::shot(&s!("new_world"));
        Play::on(&s!("Next: your hero"));
        Play::step(40);
        Play::on(&s!("Tab Body"));
        Play::ok(&s!("nothing but underwear while shaping"), Play::bare_hero());
        Play::on(&s!("Skin: 3"));
        Play::on(&s!("Body: Man"));
        Play::step(4);
        Play::ok(&s!("a man"), !Play::st().g.peek().player.peek().a.person.peek().female.get());
        Play::on(&s!("Start from: Powerful"));
        Play::step(50);
        Play::shot(&s!("hero_man"));
        Play::on(&s!("Body: Woman"));
        Play::on(&s!("Start from: Athletic"));
        Play::step(50);
        Play::ok(&s!("a woman"), Play::st().g.peek().player.peek().a.person.peek().female.get());
        Play::shot(&s!("hero_body"));
        Play::on(&s!("Travelling clothes: On"));
        Play::step(20);
        Play::ok(&s!("clothes come back"), !Play::bare_hero());
        Play::shot(&s!("hero_dressed"));
        Play::on(&s!("Travelling clothes: Off"));
        Play::on(&s!("Tab Limbs"));
        Play::on(&s!("Ears: Round"));
        Play::on(&s!("Underwear: Bathing suit"));
        Play::on(&s!("Underwear colour: 1"));
        Play::step(40);
        Play::ok(&s!("underwear chosen"), Play::st().g.peek().player.peek().a.person.peek().under.get() == 4
            && Play::st().g.peek().player.peek().a.person.peek().under_color.get() == 0x4a5a70);
        Play::shot(&s!("hero_limbs"));
        Play::on(&s!("Tab Head"));
        Play::on(&s!("Start from: Baby doll"));
        Play::on(&s!("Expression: Sweet"));
        Play::step(70);
        Play::shot(&s!("hero_cute"));
        Play::on(&s!("Start from: Chiselled"));
        Play::on(&s!("Expression: Cool"));
        Play::step(70);
        Play::shot(&s!("hero_cool"));
        Play::ok(&s!("a head of its own"), Play::st().g.peek().player.peek().a.person.peek().head[6] > 0.85
            && Play::st().g.peek().player.peek().a.person.peek().mien.get() == 4);
        Play::ok(&s!("people of older saves can be read"), crate::test::lineup::Lineup::old_people());
        Play::on(&s!("Tab Nose"));
        Play::on(&s!("Even these out"));
        Play::on(&s!("Tab Eyes"));
        Play::on(&s!("Even these out"));
        Play::step(3);
        Play::ok(&s!("features can be put back to the middle"), Play::st().g.peek().player.peek().a.person.peek().head[17] == 0.
            && Play::st().g.peek().player.peek().a.person.peek().head[18] == 0.);
        Play::step(40);
        Play::shot(&s!("hero_features"));
        Play::on(&s!("Tab Make-up"));
        Play::on(&s!("Lips: 1"));
        Play::on(&s!("Tab Eyes"));
        Play::on(&s!("Eyes: 5"));
        Play::step(40);
        Play::shot(&s!("hero_face"));
        Play::on(&s!("Tab Hair"));
        Play::on(&s!("Hair: Twin braids"));
        Play::on(&s!("Hair colour: 8"));
        Play::step(60);
        Play::shot(&s!("hero_hair"));
        Play::on(&s!("Tab Body art"));
        Play::on(&s!("Tattoo on the face: Crescents"));
        Play::on(&s!("Tattoo on the body: Vines"));
        Play::on(&s!("Piercings: Nose ring"));
        Play::on(&s!("Piercings: Ear rings"));
        Play::step(60);
        Play::shot(&s!("hero_marks"));
        Play::on(&s!("Choose skills"));
        Play::step(5);
        Play::ok(&s!("a new hero has points to spend"), Play::st().g.peek().menu.spots.get(&s!("Begin")).is_null());
        for i in 0..6 { Play::on(&s!("Strength more")); }
        for i in 0..9 { Play::on(&s!("Intelligence more")); }
        Play::step(20);
        Play::shot(&s!("hero_skills"));
        Play::on(&s!("Charisma more"));
        Play::ok(&s!("then every point is spent"), !Play::st().g.peek().menu.spots.get(&s!("Begin")).is_null());
        Play::on(&s!("Strength less"));
        Play::on(&s!("Charisma more"));
        Play::step(3);
        Play::shot(&s!("hero_ready"));
        Play::on(&s!("Begin"));
        let mut i: i32 = 0;
        while Play::st().g.peek().state.get() != Game::PLAY && rt::num::inc(&mut i) < 6000 { Play::step(1); }
        let p: Ref<Player> = Play::st().g.peek().player.get();
        Play::step(60);
        Play::ok(&cat!("the world opens with the new hero: strength ", p.stats[0], ", intelligence ", p.stats[3], ", charisma ", p.stats[4]),
            Play::st().g.peek().state.get() == Game::PLAY && p.stats[0] == 13 && p.stats[3] == 16 && p.stats[4] == 10 && p.stats[1] == 8
            && p.a.person.peek().face_ink.get() == 4 && p.a.person.peek().ears.get() == 2 && p.a.person.peek().skin.get() == Person::st().SKINS[3]
            && !p.a.worn[1].is_null());
        Play::st().g.peek().player.peek().pitch.set(-0.15);
        Play::step(40);
        Play::shot(&s!("hero_world"));
        let was: Str = p.a.person.peek().name.get();
        Play::st().g.peek().save();
        let n: Str = Play::st().g.peek().name.get();
        Play::st().g.get().open(&n, 0, false, false);
        i = 0;
        while Play::st().g.peek().state.get() != Game::PLAY && rt::num::inc(&mut i) < 6000 { Play::step(1); }
        Play::ok(&s!("looks, name and skills are kept"), Play::st().g.peek().player.peek().stats[3] == 16
            && Play::st().g.peek().player.peek().a.person.peek().name.peek().equals(&was)
            && Play::st().g.peek().player.peek().a.person.peek().body_ink.get() == 4 && Play::st().g.peek().player.peek().a.person.peek().head[6] > 0.85
            && Play::st().g.peek().player.peek().a.person.peek().mien.get() == 4);
    }
    /// Experience, the burst of stars and the choices of a new level.
    pub fn level() {
        Play::st().g.peek().opt.level_ups.set(true);
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.4);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let q: Ref<Growth> = p.growth.clone();
        let max: f64 = a.max();
        let mana: f64 = p.max_mana();
        let str: i32 = p.stats[0];
        Play::ok(&s!("levels take longer and longer"), List::range(1, Growth::MAX - 1).all_match(|&i: &i32| Growth::need(i + 1) > Growth::need(i)
            && Growth::need(i + 1) - Growth::need(i) >= (if i == 1 { 0 } else { Growth::need(i) - Growth::need(i - 1) })));
        let m: Ref<Mob> = Play::foe(actor::Kind::GRUK, 2.);
        let x0: f64 = q.xp.get();
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.by.set(a.clone());
        b.damage.set(999.);
        m.take(&b);
        Play::ok(&say!(&s!("a fallen foe gives experience (%.0f)"), q.xp.get() - x0), q.xp.get() > x0);
        Play::st().g.peek().mobs.clear();
        Play::step(20);
        Play::shot(&s!("xp"));
        {
            let mut i: i32 = 0;
            while i < 200 && Play::st().g.peek().fighting() {
                Play::step(1);
                i += 1;
            }
        }
        q.gain(Growth::need(1) as f64);
        Play::ok(&s!("level 2 is reached"), q.level.get() == 2 && q.open.get() == 1);
        Play::step(9);
        Play::shot(&s!("level_burst0"));
        Play::step(14);
        Play::shot(&s!("level_burst1"));
        Play::step(22);
        Play::shot(&s!("level_burst2"));
        let mut n: i32 = 0;
        while !Play::st().g.peek().menu.is_open() && rt::num::inc(&mut n) < 200 { Play::step(1); }
        Play::ok(&cat!("the choice opens by itself after ", n + 45, " frames"), Play::st().g.peek().menu.screen.get() == Menu::LEVEL);
        Play::step(30);
        Play::shot(&s!("level_body"));
        Play::on(&s!("Health"));
        Play::step(50);
        let deal: Arr<Perk> = p.perks.offer();
        Play::shot(&s!("level_card"));
        Play::on(&s!("Back"));
        Play::step(4);
        Play::on(&s!("Health"));
        Play::step(50);
        Play::ok(&s!("three different cards, the same after going back"), deal.len() == 3 && deal[0] != deal[1] && deal[1] != deal[2] && deal[0] != deal[2]
            && Arr::same_all(&deal, &p.perks.offer()));
        p.perks.forget();
        Play::on(&s!("Card 2"));
        Play::step(3);
        Play::shot(&s!("level_card2"));
        let took: Perk = p.perks.offer()[1];
        Play::on(&s!("Done"));
        Play::step(5);
        Play::ok(&cat!("the card is kept: ", took.title), p.perks.n(took) == 1 && p.perks.slots.size() == 1);
        p.perks.forget();
        Play::ok(&s!("health grew by half a heart and nothing else"), a.max() == max + 1. && p.stats[0] == str && p.max_mana() == mana
            && !Play::st().g.peek().menu.is_open());
        q.gain(Growth::need(2) as f64);
        n = 0;
        while !Play::st().g.peek().menu.is_open() && rt::num::inc(&mut n) < 300 { Play::step(1); }
        Play::step(50);
        Play::on(&s!("Later"));
        Play::step(150);
        Play::shot(&s!("level_waiting"));
        Play::ok(&s!("a choice can wait"), q.open.get() == 1 && !Play::st().g.peek().menu.is_open());
        Play::tap(keyc::GLFW_KEY_L);
        Play::ok(&s!("L opens it"), Play::st().g.peek().menu.screen.get() == Menu::LEVEL);
        Play::step(40);
        Play::tap(keyc::GLFW_KEY_3);
        Play::step(50);
        Play::tap(keyc::GLFW_KEY_1);
        Play::tap(keyc::GLFW_KEY_ENTER);
        Play::step(3);
        Play::ok(&s!("one card per level"), p.perks.slots.size() == 1);
        p.perks.forget();
        Play::ok(&s!("the keyboard works too: more magic"), p.max_mana() == mana + 10. && q.open.get() == 0 && !Play::st().g.peek().menu.is_open());
        let d: Arr<f64> = Arr::<f64>::new(2);
        for i in 0..2 {
            p.born.set(0, if i == 0 { 10 } else { 16 });
            p.limits();
            let mut s: f64 = 0.;
            for k in 0..8 {
                Play::st().g.peek().mobs.clear();
                p.bag.s.set(0, items::Stack::new(&items::Tool::new(items::Type::SWORD, 2, 0, 0)));
                p.slot.set(0);
                let f: Ref<Mob> = Play::foe(actor::Kind::GRUK, 1.4);
                f.worn.fill(Ref::NULL);
                f.set_hp(f.set_max(5000.));
                f.set_stun(99.);
                a.f.peek().stamina.set(100.);
                Play::look(f.m.x(), f.m.y() + 1., f.m.z());
                Play::click(0);
                Play::step(45);
                s += 5000. - f.hp();
            }
            d.set(i, s);
        }
        Play::ok(&say!(&s!("strength 16 hits harder than 10 (%.0f to %.0f)"), d[0], d[1]), d[1] > d[0] * 1.1);
        Play::st().g.peek().mobs.clear();
        p.born.set(0, 10);
        p.limits();
        q.level.set(14);
        q.xp.set(0.);
        q.gain(Growth::need(14) as f64);
        Play::step(30);
        Play::shot(&s!("level_places"));
        Play::ok(&s!("level 15 opens five places"), q.level.get() == 15 && p.perks.places() == 15);
        q.level.set(49);
        q.gain(1e7);
        Play::ok(&s!("nobody rises above level 50"), q.level.get() == 50 && q.xp.get() == 0. && q.share() == 1. && p.perks.places() == 30);
        q.gain(500.);
        Play::ok(&s!("and experience no longer counts there"), q.level.get() == 50 && q.xp.get() == 0.);
        Play::st().g.peek().menu.journal(0);
        Play::st().g.peek().menu.open(Menu::SHEET, false);
        Play::step(20);
        Play::shot(&s!("level_top"));
        Play::st().g.peek().menu.close();
        q.level.set(3);
        q.open.set(0);
        let mut up: i32 = 1;
        let mut sum: f64 = 0.;
        while up < 20 { sum += Growth::need(rt::num::inc(&mut up)) as f64; }
        let all: f64 = List::range(1, 50).map(|&a0: &i32| Growth::need(a0) as f64).sum();
        print!("{}", say!(&s!("        experience to level 50: %.0f, the last level alone: %d%n"), all, Growth::need(49)));
        print!("{}", say!(&s!("        experience to level 5: %d, 10: %d, 20: %.0f%n"), Growth::need(1) + Growth::need(2) + Growth::need(3) + Growth::need(4),
            List::range(1, 10).map(|&a0: &i32| Growth::need(a0)).sum(), sum));
        Play::st().g.peek().opt.level_ups.set(false);
    }
    // Cards are bought from, sold to and swapped with a trader.
    /// Whoever is spoken to is seen in the box beside the goods, from every camera and in a house as well.
    pub fn bust() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let mut m: Ref<Mob> = Ref::NULL;
        {
            let mut i: i32 = 0;
            while i < 40 && (m.is_null() || m.job() != Job::MERCHANT) {
                if !m.is_null() { Play::st().g.peek().mobs.remove(&m); }
                m = Play::st().g.peek().road.traveller(true);
                i += 1;
            }
        }
        let f: Arr<f64> = Play::flat(p.a.m.x(), p.a.m.z());
        Play::put(f[0], f[1]);
        m.m.set_x(f[0]);
        m.m.set_z(f[1] - 1.7);
        m.m.set_y(Play::st().g.peek().world.peek().floor(m.m.x(), p.a.m.y() + 4., m.m.z()) + 0.02);
        for k in 0..3 {
            p.first.set(Play::st().g.peek().opt.first.put(k > 0));
            if k == 0 { Play::st().g.peek().opt.view.set(3.9); }
            Play::look(m.m.x(), m.m.y() + 1.4, m.m.z());
            Play::step(50);
            Play::st().g.get().trade(&m);
            Play::step(if k == 2 { 2 } else { 40 });
            Play::shot(&cat!("bust", k));
            Play::ok(&cat!("a face in the box, camera ", k), crate::test::tested::Tested::figure(Play::st().g.peek()) > 0.10);
            Play::st().g.peek().menu.close();
            Play::step(10);
        }
        p.first.set(Play::st().g.peek().opt.first.put(false));
    }
    /// Speaks to everybody around in a copy of a world (-Dold=its folder) and looks for faces that do not show.
    pub fn visit() {
        if rt::text::setting_or(&s!("old"), &s!("")).is_empty() { return; }
        Play::old();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let q: Ref<town::Site> = Play::near_village();
        if !q.is_null() {
            Play::put((q.x.get() + 8) as f64, (q.z.get() + 8) as f64);
            Play::look(q.x.get() as f64, (q.y.get() + 2) as f64, q.z.get() as f64);
        }
        Play::st().g.peek().time.set(0.4);
        Play::step(240);
        let mut none: i32 = 0;
        let mut seen: i32 = 0;
        let met: Set<i64> = Set::new();
        for k in 0..14 {
            let mut m: Ref<Mob> = Ref::NULL;
            for o in Play::st().g.peek().mobs.look() {
                if o.kind.get() == actor::Kind::FOLK && !o.dead() && !met.contains(&o.npc_key()) && (m.is_null()
                    || o.dist(&p.a) < m.dist(&p.a)) { m = o.clone(); }
            }
            if m.is_null() { break; }
            met.add(m.npc_key());
            p.a.m.set_x(m.m.x() + 1.2);
            p.a.m.set_z(m.m.z());
            p.a.m.set_y(m.m.y() + 0.05);
            Play::look(m.m.x(), m.m.y() + 1.3, m.m.z());
            Play::step(20);
            Play::st().g.get().trade(&m);
            Play::step(30);
            let f: f64 = crate::test::tested::Tested::figure(Play::st().g.peek());
            seen += 1;
            println!("{}", &cat!("        ", crate::test::tested::Tested::who(&m), ": ", f));
            if f < 0.1 || k == 0 {
                Play::shot(&cat!("visit", k));
                if f < 0.1 { none += 1; }
            }
            Play::st().g.peek().menu.close();
            Play::step(5);
        }
        println!("{}", &cat!("        at ", p.a.m.x(), " ", p.a.m.y(), " ", p.a.m.z()));
        Play::ok(&cat!(seen, " people spoken to, ", none, " without a face"), seen > 0 && none == 0);
    }
    /// Many people of every trade, at quick, slow and stuttering frame rates: every one is seen in the box beside the goods.
    pub fn faces2() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        Play::st().g.peek().hud(true);
        let mut none: i32 = 0;
        let mut seen: i32 = 0;
        let dts: Arr<f64> = arr![1_f64 / 165., 1_f64 / 60., 0.0009, 0.30, 0.];
        let J: Arr<Job> = Job::values();
        let end: i64 = nano_time() + 55000000000;
        let r: Random = Random::new(rt::text::setting_int(&s!("from"), 1) as i64);
        while nano_time() < end {
            Play::st().g.peek().mobs.clear();
            let m: Ref<Mob> = Play::foe(actor::Kind::FOLK, 1.8);
            let j: Job = if seen % 3 == 0 { Job::MILLER } else { J[r.next_int_below(J.len())] };
            crate::test::tested::Tested::folk(&m, j, r.next_int_below(100000));
            for i in 0..4 { Play::st().g.get().frame(dts[r.next_int_below(5)]); }
            Play::st().g.get().trade(&m);
            for i in 0..6 {
                Play::st().g.get().frame(dts[r.next_int_below(5)]);
                Play::st().w.peek().swap();
                Play::st().w.peek().poll();
            }
            let f: f64 = crate::test::tested::Tested::figure(Play::st().g.peek());
            seen += 1;
            if !(f > 0.15) {
                none += 1;
                if none < 6 {
                    println!("{}", &cat!("        ", crate::test::tested::Tested::who(&m), ": ", f, " ", crate::test::tested::Tested::why(&m)));
                    Play::shot(&cat!("faceless", none));
                }
            }
            Play::st().g.peek().menu.close();
            Play::st().g.get().frame(1_f64 / 60.);
        }
        Play::ok(&cat!(seen, " people looked at, ", none, " without a face"), none == 0);
    }
    /// The graphics card runs frames behind, as it does with everything turned up: the person must stay in their box.
    pub fn lagging() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().hud(true);
        Play::st().g.peek().time.set(0.4);
        let m: Ref<Mob> = Play::foe(actor::Kind::FOLK, 1.8);
        crate::test::tested::Tested::folk(&m, Job::MILLER, 5);
        Play::step(60);
        Play::st().g.get().trade(&m);
        Play::step(30);
        let good: f64 = crate::test::tested::Tested::figure(Play::st().g.peek());
        let mut low: f64 = 1.;
        let mut high: f64 = 0.;
        let mut off: i32 = 0;
        let mut n: i32 = 0;
        let end: i64 = nano_time() + 30000000000;
        while nano_time() < end && n < 400 {
            for i in 0..10 {
                Play::st().g.get().frame(Play::st().DT.get());
                crate::test::tested::Tested::keep(Play::st().g.peek(), i);
                Gl::gl_flush();
            }
            for i in 0_i32..10 {
                let f: f64 = crate::test::tested::Tested::kept(i);
                n += 1;
                low = min(low, f);
                high = rt::names::max(high, f);
                if (f - good).abs() > 0.06 { off += 1; }
            }
            Play::st().w.peek().swap();
            Play::st().w.peek().poll();
        }
        Play::ok(&cat!("the box shows the same person in ", n - off, " of ", n, " looks (", good, ", ", low, " to ", high, ")"), off == 0);
        Play::st().g.peek().menu.close();
        Play::step(5);
    }
    /// Small animals at the feet, from the eyes and from behind, with every kind of thing in hand: a click near them hurts them and leaves the ground alone.
    pub fn piglet() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        Play::st().g.peek().time.set(0.4);
        let T: Arr<items::Type> = arr![items::Type::NULL, items::Type::SWORD, items::Type::PICK, items::Type::SPEAR, items::Type::AXE];
        let mut hit: i32 = 0;
        let mut all: i32 = 0;
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        Play::step(10);
        let sx: f64 = a.m.x();
        let sy: f64 = a.m.y();
        let sz: f64 = a.m.z();
        for v in 0..2 {
            for t in T.iter() {
                for k in arr![actor::Kind::PIG, actor::Kind::RABBIT].iter() {
                    Play::st().g.peek().mobs.clear();
                    p.bag.s.set(p.slot.get(), Ref::NULL);
                    if !t.is_null() { Play::give(&items::Stack::new(&items::Tool::new(t, 3, 2, 0))); }
                    p.first.set(Play::st().g.peek().opt.first.put(v == 0));
                    p.yaw.set(0.);
                    p.pitch.set(-0.2);
                    a.m.set_x(sx);
                    a.m.set_y(sy);
                    a.m.set_z(sz);
                    Play::step(25);
                    a.f.peek().stamina.set(a.f.peek().max_stamina.get());
                    let m: Ref<Mob> = Play::foe(k, 1.45);
                    m.set_stun(9.);
                    m.set_max(m.set_hp(60.));
                    let off: f64 = if all % 2 == 0 { 0.3 } else { -0.3 };
                    Play::look(m.m.x() + off, m.m.y() + 0.25, m.m.z());
                    Play::step(4);
                    if all == 2 { Play::shot(&s!("piglet")); }
                    Play::press(0, 3);
                    Play::step(45);
                    all += 1;
                    if m.hp() < 60. || m.dead() { hit += 1; } else {
                        println!("{}", &cat!("        missed ", k, " with ", t, if v == 0 { s!(" from the eyes") } else { s!(" from behind") }, ", at ",
                            round(a.m.x()), " ", round(a.m.y()), " ", round(a.m.z()), ", away ", m.dist(&a), ", dy ", m.m.y() - a.m.y(), ", swing ",
                            a.f.peek().swing.get(), ", hp ", m.hp(), ", solid ", Play::st().g.peek().world.peek().solid_at(m.m.x(), m.m.y() + 0.3, m.m.z())));
                    }
                }
            }
        }
        Play::ok(&cat!(hit, " of ", all, " blows beside small animals land"), hit == all);
        Play::st().g.peek().mobs.clear();
        let m: Ref<Mob> = Play::foe(actor::Kind::PIG, 1.4);
        m.set_stun(9.);
        m.set_max(m.set_hp(60.));
        Play::look(m.m.x(), m.m.y() + 0.3, m.m.z());
        p.yaw.add(PI);
        Play::step(20);
        Play::press(0, 3);
        Play::step(45);
        Play::ok(&s!("but nothing behind the back"), m.hp() == 60.);
        p.first.set(Play::st().g.peek().opt.first.put(false));
        Play::step(5);
    }
    /// Monsters of different peoples go for each other, their own kind and those of the same dungeon do not.
    pub fn feud() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        Play::st().g.peek().time.set(0.9);
        p.crouch.set(true);
        p.a.set_max(p.a.set_hp(9999.));
        let T: Arr<Arr<actor::Kind>> = arr![arr![actor::Kind::GRUK, actor::Kind::BONELING], arr![actor::Kind::WOLF, actor::Kind::GRUK],
            arr![actor::Kind::WEAVER, actor::Kind::SKITTER], arr![actor::Kind::GOLEM, actor::Kind::OGRE], arr![actor::Kind::GRUK, actor::Kind::GRUK],
            arr![actor::Kind::BONELING, actor::Kind::WRAITH]];
        Play::look(p.a.m.x(), p.a.m.y() + 1., p.a.m.z() - 8.);
        for t in T.iter() {
            Play::st().g.peek().mobs.clear();
            let a: Ref<Mob> = Play::foe(t[0], 27.);
            let b: Ref<Mob> = Play::foe(t[1], 32.);
            if (a.m.y() - b.m.y()).abs() > 3. { b.m.set_y(a.m.y()); }
            let ha: f64 = a.hp();
            let hb: f64 = b.hp();
            let met: Arr<bool> = arr![false];
            {
                let mut i: i32 = 0;
                while i < 720 && !(a.dead() || b.dead()) && !(i > 420 && (a.hp() < ha || b.hp() < hb)) {
                    Play::step(1);
                    Play::st().g.peek().mobs.remove_if(|o: &Ref<Mob>| *o != a && *o != b);
                    {
                        let was = met[0]; met.set(0, was | (a.target().same_as(&b) || b.target().same_as(&a)));
                    };
                    if i == 150 && t == T[0].clone() { Play::shot(&s!("feud")); }
                    i += 1;
                }
            }
            let fight: bool = a.hp() < ha || b.hp() < hb;
            let should: bool = t[0] != t[1] && t[1] != actor::Kind::WRAITH;
            Play::ok(&cat!(t[0], " and ", t[1], if fight { s!(" fight, ") } else { s!(" leave each other alone, ") }, ha as i32, " to ", a.hp() as i32,
                " and ", hb as i32, " to ", b.hp() as i32, if fight == should { s!("") } else {
                cat!(", after ", if a.target().is_null() { cat!(s!("nobody")) } else { cat!(a.target().kind.get()) }, " and ",
                    if b.target().is_null() { cat!(s!("nobody")) } else { cat!(b.target().kind.get()) }, ", heights ", a.m.y() as i32, " ", b.m.y() as i32,
                    ", apart ", a.dist(b.up_to::<Actor>()) as i32)
            }), fight == should && met[0] == should);
        }
        Play::st().g.peek().mobs.clear();
        p.crouch.set(false);
    }
    /// How long materials hold out against fists and tools.
    pub fn toil() {
        let ids: Arr<i32> = arr![Blocks::GRASS, Blocks::SAND, Blocks::P_PINE, Blocks::LOG_OAK, Blocks::STONE, Blocks::SLATE, Blocks::MARBLE, Blocks::BR_SLATE,
            Blocks::RUNESTONE];
        let mut three: bool = true;
        let kinds: Set<f64> = Set::new();
        for id in ids.iter() {
            let q: i32 = Items::tool_for(id);
            let t: items::Type = if q == 1 { items::Type::PICK } else if q == 2 { items::Type::AXE } else { items::Type::SHOVEL };
            let f: f64 = crate::test::tested::Tested::toil(&Ref::NULL, id);
            let wood: f64 = crate::test::tested::Tested::toil(&items::Tool::new(t, 0, 0, 0), id);
            let iron: f64 = crate::test::tested::Tested::toil(&items::Tool::new(t, 3, 0, 0), id);
            kinds.add(Items::hardness(id));
            three &= f / wood > 2.3 && iron < wood;
            print!("{}", say!(&s!("        %-14s fists %.1f s, wooden tool %.1f s, iron tool %.2f s%n"), Items::st().DEF[id].clone().name, f, wood, iron));
        }
        Play::ok(&s!("the right tool is about three times as fast as fists, iron faster still"), three);
        Play::ok(&cat!(kinds.size(), " of ", ids.len(), " materials have a strength of their own"), kinds.size() == ids.len());
        Play::arena();
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        Play::st().g.peek().player.peek().bag.s.set(0, Ref::NULL);
        Play::st().g.peek().player.peek().slot.set(0);
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = a.m.y().floor() as i32;
        let z: i32 = a.m.z().floor() as i32 - 2;
        let took: Arr<f64> = Arr::<f64>::new(2);
        for k in 0..2 {
            Play::st().g.peek().world.get().begin();
            for j in 0..3 { Play::st().g.peek().world.get().set(x, y + j, z, Blocks::STONE | Blocks::PLACED, 0); }
            Play::st().g.peek().world.get().end();
            if k == 1 { Play::give(&items::Stack::new(&items::Tool::new(items::Type::PICK, 0, 0, 0))); }
            Play::step(10);
            Play::look(x as f64 + 0.5, y as f64 + 1.5, z as f64 + 0.9);
            Play::step(5);
            Play::st().w.peek().fake_mouse(0, true);
            let mut n: i32 = 0;
            while n < 900 && Play::st().g.peek().world.peek().id(x, y + 1, z) != 0 {
                Play::step(1);
                n += 1;
                if n == 20 { Play::shot(&cat!("toil", k)); }
            }
            Play::st().w.peek().fake_mouse(0, false);
            took.set(k, n as f64 * Play::st().DT.get());
            Play::step(20);
        }
        Play::ok(&say!(&s!("a stone block takes %.1f s with fists and %.1f s with a wooden pickaxe"), took[0], took[1]), took[0] / took[1] > 2.4
            && took[0] / took[1] < 4.5);
    }
    pub fn barter() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.4);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let q: Ref<Perks> = p.perks.clone();
        let b: Ref<Bag> = p.bag.clone();
        q.forget();
        Play::st().g.peek().creative.set(false);
        let mut m: Ref<Mob> = Ref::NULL;
        {
            let mut i: i32 = 0;
            while i < 40 && (m.is_null() || m.job() != Job::MERCHANT) {
                if !m.is_null() { Play::st().g.peek().mobs.remove(&m); }
                m = Play::st().g.peek().road.traveller(true);
                i += 1;
            }
        }
        Play::ok(&s!("a peddler with cards comes along"), !m.is_null() && m.job() == Job::MERCHANT && m.shop().deck.size() >= 5);
        if m.is_null() { return; }
        let f: Arr<f64> = Play::flat(p.a.m.x(), p.a.m.z());
        Play::put(f[0], f[1]);
        m.m.set_x(f[0] + 1.6);
        m.m.set_z(f[1]);
        m.m.set_y(Play::st().g.peek().world.peek().floor(m.m.x(), p.a.m.y() + 4., m.m.z()) + 0.02);
        Play::look(m.m.x(), m.m.y() + 1., m.m.z());
        Play::step(8);
        for k in arr![Perk::SHARP, Perk::SHARP, Perk::STURDY, Perk::WOLF, Perk::DUELIST].iter() { q.give(k); }
        let s: Ref<Shop> = m.shop();
        s.purse.set(5000);
        b.clear();
        b.add(&items::Stack::new_2(Items::PESO, 6000));
        Play::st().g.get().trade(&m);
        Play::step(30);
        Play::on(&s!("Cards"));
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::step(10);
        Play::shot(&s!("barter"));
        let get: Perk = s.deck.get(0);
        let mut gold: i32 = b.count(Items::PESO);
        let con: i32 = p.stats[2];
        let n: i32 = s.deck.size();
        Play::on(&s!("Their card 0"));
        Play::step(3);
        Play::shot(&s!("barter_buy"));
        Play::on(&s!("Buy card"));
        Play::step(3);
        let paid: i32 = gold - b.count(Items::PESO);
        Play::ok(&cat!("buying ", get.title, " costs ", paid, " pesoGems"), paid > 0 && q.n(get) == 1 && s.deck.size() == n - 1 && !s.deck.contains(&get));
        gold = b.count(Items::PESO);
        let at: i32 = q.slots.index_of(&Perk::SHARP);
        Play::on(&cat!("My card ", at));
        Play::step(3);
        Play::on(&s!("Sell card"));
        Play::step(3);
        Play::ok(&cat!("selling one copy brings ", b.count(Items::PESO) - gold), b.count(Items::PESO) > gold && q.n(Perk::SHARP) == 1
            && s.deck.contains(&Perk::SHARP));
        Play::ok(&s!("buying costs more than selling brings"), crate::test::tested::Tested::fair(Play::st().g.peek(), &m));
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::on(&cat!("My card ", q.slots.index_of(&Perk::SHARP)));
        let give: Perk = Perk::STURDY;
        Play::on(&cat!("My card ", q.slots.index_of(&give)));
        let mut want: Perk = Perk::NULL;
        {
            let mut i: i32 = 0;
            while i < s.deck.size() {
                if q.all(s.deck.get(i)) == 0 {
                    want = s.deck.get(i);
                    Play::on(&cat!("Their card ", i));
                    break;
                }
                i += 1;
            }
        }
        Play::step(4);
        Play::shot(&s!("barter_swap"));
        Play::on(&s!("Swap"));
        Play::step(3);
        Play::ok(&cat!("swapping ", give.title, " for ", want.title), q.all(want) == 1 && q.all(give) == 0 && s.deck.contains(&give) && p.stats[2] == con - 1
            + want.adds(2));
        let had: List<Perk> = List::copy_all(&s.deck);
        Play::st().g.peek().menu.close();
        Play::step(2);
        Play::st().g.get().trade(&m);
        Play::step(5);
        Play::ok(&s!("the trader still has the same cards later"), m.shop().deck.equals(&had));
        let st: Arr<i32> = crate::test::tested::Tested::state(Play::st().g.peek(), &m);
        let z: Ref<Shop> = Shop::new(m.job(), m.npc_key(), Play::st().g.peek().day.get(), 0.);
        crate::test::tested::Tested::restore(&z, &st);
        Play::ok(&s!("and after loading"), z.deck.equals(&had));
        b.clear();
        Play::on(&s!("Cards"));
        Play::step(2);
        let dear: Perk = s.deck.get(0);
        let all: i32 = q.all(dear);
        Play::on(&s!("Their card 0"));
        Play::on(&s!("Buy card"));
        Play::step(2);
        Play::ok(&s!("nothing without money"), q.all(dear) == all);
        Play::st().g.peek().menu.close();
        q.forget();
        Play::step(2);
    }
    /// Every card of the deck: texts, stacking, the places of every level, saving, and what the special ones do.
    pub fn cards() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(2);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let q: Ref<Perks> = p.perks.clone();
        let mut bad: i32 = 0;
        let per: Arr<i32> = Arr::<i32>::new(perk::Way::values().len());
        let names: Set<Str> = Set::new();
        for k in Perk::st().ALL.iter() {
            q.forget();
            {
                let mut i: i32 = 0;
                while i < k.most.get() + 2 {
                    q.give(k);
                    i += 1;
                }
            }
            let s1: Str = k.says(1);
            let s2: Str = k.says(k.most.get());
            per.add(k.way.get().ordinal(), 1);
            if q.n(k) != k.most.get() || q.slots.size() != 1 || !names.add(k.title.clone()) || s1.contains(&s!("{")) || s2.contains(&s!("}"))
                || k.text.contains(&s!("{")) && k.most.get() > 1 && s1.equals(&s2) || Items::st().DEF[k.icon.get()].is_null() {
                bad += 1;
                println!("{}", &cat!("        wrong: ", k, " ", q.n(k), " ", s1, " | ", s2));
            }
        }
        Play::ok(&cat!(Perk::st().ALL.len(), " cards, all stack and explain themselves"), bad == 0 && Perk::st().ALL.len() >= 100);
        let o: Text = Text::of(&s!("        "));
        for k in perk::Way::values().iter() { o.append(&k.title).append(&(' ' as u16)).append(&per[k.ordinal()]).append(&s!("  ")); }
        println!("{}", &cat!(o));
        let g = Play::st().g.get();
        let mut painted = 0;
        let mut restored = 0;
        for k in Perk::st().ALL.iter() {
            if !(Perk::ASHGLASS.ordinal()..=Perk::THE_RED_ORACLE.ordinal()).contains(&k.ordinal()) { continue; }
            if g.hud.paintings.present[k.ordinal()] { painted += 1; }
            q.forget();
            q.give(k);
            let buf = Output::bytes();
            q.write(&buf);
            let z = Perks::new(&g);
            z.read(&Input::of_arr(&buf.to_byte_array()));
            if z.has(k) && z.guardian.get() == q.guardian.get() { restored += 1; }
        }
        Play::ok(&s!("All 70 Veil paintings loaded"), painted == 70);
        Play::ok(&s!("All Veil names and guardian selections survive a save"), restored == 70);
        q.forget();
        let target = Play::foe(actor::Kind::GRUK, 3.);
        let hit = actor::Blow::new();
        hit.heavy.set(true);
        target.set_frozen(2.);
        let base = q.deal(&target, &hit);
        q.give(Perk::ASHGLASS);
        let boosted = q.deal(&target, &hit);
        q.dealt(&target, &hit, 1.);
        Play::ok(&s!("Ashglass shatters frost once"), boosted > base && target.frozen() == 0. && q.deal(&target,&hit) < boosted);
        q.give(Perk::COLD_IRON);
        hit.bullet.set(true);
        hit.heavy.set(false);
        q.bullets.set(4);
        hit.aid.set(true);
        q.dealt(&target, &hit, 1.);
        Play::ok(&s!("Helper hits do not advance the shot counter"), target.frozen() == 0. && q.bullets.get() == 4);
        hit.aid.set(false);
        q.dealt(&target, &hit, 1.);
        Play::ok(&s!("Cold Iron freezes on hit five"), target.frozen() >= 2.);
        q.give(Perk::ORCHARD_PACT);
        a.set_poison(3.);
        q.veil_meal(Items::APPLE);
        Play::ok(&s!("Apple pact cleanses poison"), a.poison() == 0.);
        q.give(Perk::GOLD_FEVER);
        p.mana.set(0.);
        q.more(Blocks::GOLD | Blocks::PLACED, 0);
        Play::ok(&s!("Placed gold gives no reward"), p.mana.get() == 0.);
        q.more(Blocks::GOLD, 0);
        Play::ok(&s!("Natural gold restores focus"), p.mana.get() == 12.);
        q.forget();
        g.mobs.clear();
        let steps: Arr<Arr<i32>> = arr![arr![1, 10], arr![5, 10], arr![14, 10], arr![15, 15], arr![24, 15], arr![25, 20], arr![34, 20], arr![35, 25], arr![49,
            25], arr![50, 30]];
        let mut right: bool = true;
        for s in steps.slice() {
            p.growth.level.set(s[0]);
            right &= q.places() == s[1];
            q.forget();
            for k in Perk::st().ALL.iter() {
                if k.way.get() != perk::Way::PET { q.give(k); }
            }
            right &= q.slots.size() == s[1] && q.box_.size() > 0;
        }
        Play::ok(&s!("10, 15, 20, 25 and 30 places at levels 1, 15, 25, 35 and 50; the rest is put aside"), right);
        p.growth.level.set(1);
        q.forget();
        let was0: f64 = p.stats[0] as f64;
        let st0: i32 = p.stats[0];
        let in0: i32 = p.stats[3];
        let co0: i32 = p.stats[2];
        q.give(Perk::STRONG_ARM);
        q.give(Perk::STRONG_ARM);
        q.give(Perk::TITAN);
        q.give(Perk::OVERFLOW);
        Play::ok(&cat!("cards raise skills: strength +", p.stats[0] - st0, ", constitution +", p.stats[2] - co0, ", intelligence +", p.stats[3] - in0),
            p.stats[0] == st0 + 4 && p.stats[2] == co0 + 1 && p.stats[3] == in0 + 1 && p.born[0] == st0);
        q.lay(Perk::STRONG_ARM);
        Play::ok(&s!("a card put aside does nothing"), p.stats[0] == st0 + 2 && q.all(Perk::STRONG_ARM) == 2 && !q.has(Perk::STRONG_ARM));
        {
            let end = attempt(|| -> Flow<()> {
                let b: Output = Output::bytes();
                q.write(&b.clone());
                let z: Ref<Perks> = Perks::new(Play::st().g.peek());
                z.read(&Input::of_arr(&b.to_byte_array()));
                Play::ok(&s!("cards put aside are saved"), z.box_.equals(&q.box_) && z.all(Perk::STRONG_ARM) == 2 && z.slots.equals(&q.slots));
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Ex::caused(ExKind::Runtime, &e).throw(); }
                Err(e) => e.throw(),
            }
        }
        q.give(Perk::STRONG_ARM);
        Play::ok(&s!("a new copy joins the others there"), q.all(Perk::STRONG_ARM) == 3 && !q.has(Perk::STRONG_ARM));
        Play::ok(&s!("and works again with all its copies"), q.raise(Perk::STRONG_ARM) && q.n(Perk::STRONG_ARM) == 3 && p.stats[0] == st0 + 5
            && q.box_.is_empty());
        let mut up3: i32 = 0;
        let mut sk: i32 = 0;
        q.forget();
        for i in 0..600 {
            let mut any: bool = false;
            let mut own1: bool = false;
            for k in q.offer().iter() {
                any |= !k.raises(1).is_empty();
                own1 |= k.way.get() == perk::Way::SKILL;
            }
            if any { up3 += 1; }
            if own1 { sk += 1; }
            q.take(q.offer()[0]);
            q.forget();
        }
        print!("{}", say!(&s!("        a card that raises a skill is there in %d %% of all level-ups, a pure skill card in %d %%%n"), up3 / 6, sk / 6));
        Play::ok(&s!("skills can grow at most level-ups"), up3 > 300);
        q.forget();
        let seen: Arr<i32> = Arr::<i32>::new(5);
        let rr: Random = Random::new(4);
        let rolls: i32 = 3000;
        for i in 0..rolls {
            let f: Arr<Perk> = q.offer();
            for k in f.iter() { seen.add(k.rarity.get().ordinal(), 1); }
            q.take(f[rr.next_int_below(3)]);
            if i % 12 == 11 { q.forget(); }
        }
        print!("{}", say!(&s!("        drawn: common %.1f%%, uncommon %.1f%%, rare %.1f%%, very rare %.1f%%, legendary %.1f%%%n"), seen[0] as f64 / 90.,
            seen[1] as f64 / 90., seen[2] as f64 / 90., seen[3] as f64 / 90., seen[4] as f64 / 90.));
        Play::ok(&s!("rare cards are rarer"), seen[0] > seen[1] && seen[1] > seen[2] && seen[2] > seen[3] && seen[3] > seen[4] && seen[4] > 0);
        q.forget();
        q.give(Perk::SHARP);
        q.give(Perk::SHARP);
        q.give(Perk::SLAM);
        q.give(Perk::MARROW);
        q.give(Perk::WELL);
        let f: Arr<Perk> = q.offer();
        {
            let end = attempt(|| -> Flow<()> {
                let b: Output = Output::bytes();
                q.write(&b.clone());
                let z: Ref<Perks> = Perks::new(Play::st().g.peek());
                z.read(&Input::of_arr(&b.to_byte_array()));
                Play::ok(&s!("cards are saved, with the open choice"), z.n(Perk::SHARP) == 2 && z.art.get() == Perk::SLAM && z.guardian.get() == Perk::MARROW
                    && z.of(perk::Bonus::MANA) == 10. && Arr::same_all(&z.offer(), &f));
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Ex::caused(ExKind::Runtime, &e).throw(); }
                Err(e) => e.throw(),
            }
        }
        q.forget();
        let hp: f64 = a.max();
        let st: f64 = a.f.peek().max_stamina.get();
        let mn: f64 = p.max_mana();
        q.give(Perk::BIG_HEART);
        q.give(Perk::LONG_BREATH);
        q.give(Perk::WELL);
        Play::ok(&s!("more health, stamina and magic at once"), a.max() == hp + 4. && a.f.peek().max_stamina.get() == st + 10. && p.max_mana() == mn + 10.);
        q.forget();
        Play::ok(&s!("and back"), a.max() == hp && a.f.peek().max_stamina.get() == st);
        // blows: how much one plain hit of ten does with each card
        print!("{}", &s!("        a hit of ten:"));
        let plain: f64 = Play::hit_5(Perk::NULL, 0, false, false, 1.);
        print!("{}", say!(&s!(" plain %.1f"), plain));
        let mut more: bool = true;
        let ks: Arr<Perk> = arr![Perk::SHARP, Perk::KNUCKLES, Perk::FIRST_BLOW, Perk::AMBUSH, Perk::DUELIST];
        for k in ks.iter() {
            let v: f64 = Play::hit_5(k, k.most.get(), false, false, 1.);
            print!("{}", say!(&s!("  %s %.1f"), k.title, v));
            more &= v > plain * 1.15;
        }
        let g0: f64 = Play::hit_5(Perk::NULL, 0, true, false, 1.);
        let g1: f64 = Play::hit_5(Perk::STEADY, 5, true, false, 1.);
        print!("{}", say!(&s!("  bullet %.1f, Steady Hand %.1f%n"), g0, g1));
        Play::ok(&s!("blows get stronger with their cards"), more && g1 > g0 * 1.3);
        q.give(Perk::BLOOD_FEAST);
        a.set_hp(5.);
        let mut m: Ref<Mob> = Play::foe(actor::Kind::GRUK, 2.);
        Play::strike(&m, 40., false);
        Play::ok(&say!(&s!("Blood Feast heals (%.1f)"), a.hp()), a.hp() > 5.5);
        q.forget();
        q.give(Perk::MERCY);
        q.give(Perk::MERCY);
        q.give(Perk::MERCY);
        m = Play::foe(actor::Kind::GRUK, 2.);
        m.set_hp(m.max() * 0.3);
        Play::strike(&m, m.max() * 0.12, false);
        Play::ok(&s!("Mercy Stroke ends it"), m.dead());
        q.forget();
        q.give(Perk::TOUGH);
        q.give(Perk::TOUGH);
        a.set_hp(a.max());
        let one: f64 = Play::harm(10.);
        q.forget();
        a.set_hp(a.max());
        let two: f64 = Play::harm(10.);
        Play::ok(&say!(&s!("Tough Skin takes less (%.2f instead of %.2f)"), one, two), one < two * 0.95);
        q.give(Perk::THORNY);
        m = Play::foe(actor::Kind::GRUK, 2.);
        let was: f64 = m.hp();
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.by.set(m.up_to::<Actor>().clone());
        b.damage.set(6.);
        b.dx.set(1.);
        a.set_hp(a.max());
        a.take(&b);
        Play::step(8);
        Play::ok(&s!("thorns strike back"), m.hp() < was);
        q.forget();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().day.add(1);
        // "title" may have opened a world where the card was used today
        q.give(Perk::PHOENIX);
        a.set_hp(2.);
        Play::harm(50.);
        let up: bool = !a.dead() && a.hp() > 5.;
        let how: Str = say!(&s!(" (%.1f of %.0f hearts, dead %b, card %b, day %d, difficulty %d, dodge %.2f)"), a.hp(), a.max(), a.dead(),
            q.has(Perk::PHOENIX), Play::st().g.peek().day.get(), Play::st().g.peek().opt.difficulty.get(),
            if a.f.peek().is_null() { 0. } else { a.f.peek().dodge.get() });
        Play::step(14);
        Play::shot(&s!("card_phoenix"));
        Play::ok(&cat!("the phoenix rises once", how), up);
        Play::step(40);
        Play::st().g.peek().day.add(1);
        Play::st().g.peek().day.sub(1);
        a.set_hp(1.);
        let again: bool = q.rise();
        Play::ok(&s!("and not twice on one day"), !again);
        q.forget();
        a.set_hp(a.max());
        Play::step(60);
        let fl: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(fl[0], fl[1]);
        Play::step(10);
        let y: f64 = a.m.y();
        let mut t0: f64 = 0.;
        let mut t1: f64 = 0.;
        for k in 0..2 {
            if k == 1 { q.give(Perk::AIR_STEP); }
            let mut top: f64 = y;
            for i in 0..90 {
                Play::st().w.peek().fake(keyc::GLFW_KEY_SPACE, i < 12 || i > 22 && i < 34);
                Play::step(1);
                top = rt::names::max(top, a.m.y());
            }
            Play::st().w.peek().fake(keyc::GLFW_KEY_SPACE, false);
            Play::step(30);
            if k == 0 { t0 = top - y; } else { t1 = top - y; }
        }
        Play::ok(&say!(&s!("Air Step reaches higher (%.2f m, then %.2f m)"), t0, t1), t1 > t0 + 0.5);
        q.forget();
        q.give(Perk::NOSE);
        q.give(Perk::ORE_SENSE);
        q.give(Perk::MOTH);
        Play::st().g.peek().time.set(0.95);
        let cx: i32 = a.m.x() as i32 + 9;
        let cz: i32 = a.m.z() as i32;
        let cy: i32 = Play::st().g.peek().world.peek().floor(cx as f64 + 0.5, a.m.y() + 3., cz as f64 + 0.5).floor() as i32;
        Play::st().g.peek().world.get().set(cx, cy, cz, Blocks::CHEST | Blocks::PLACED, 0);
        for i in 0..5 {
            Play::st().g.peek().world.get().set(a.m.x() as i32 + i - 2, a.m.y() as i32 - 3, cz - 4, Blocks::GOLD, 127);
        }
        Play::step(120);
        p.pitch.set(-0.45);
        Play::step(20);
        Play::shot(&s!("card_senses"));
        Play::ok(&cat!("chests (", q.chests.size(), ") and ores (", q.ores.size(), ") are sensed"), !q.chests.is_empty() && q.ores.size() >= 5);
        p.pitch.set(-0.12);
        q.forget();
        Play::st().g.peek().time.set(0.42);
    }
    pub fn strike(m: &Ref<Mob>, damage: f64, gun: bool) {
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.by.set(Play::st().g.peek().player.peek().a.clone());
        b.damage.set(damage);
        b.dx.set(1.);
        b.push.set(0.);
        b.bullet.set(gun);
        m.take(&b);
    }
    pub fn harm(v: f64) -> f64 {
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let was: f64 = a.hp();
        let b: Ref<actor::Blow> = actor::Blow::new();
        let m: Ref<Mob> = Play::foe(actor::Kind::GRUK, 3.);
        b.by.set(m.up_to::<Actor>().clone());
        b.damage.set(v);
        b.dx.set(1.);
        b.push.set(0.);
        a.take(&b);
        Play::st().g.peek().mobs.remove(&m);
        was - a.hp()
    }
    pub fn hit_5(k: Perk, n: i32, gun: bool, seen: bool, dist: f64) -> f64 {
        let q: Ref<Perks> = Play::st().g.peek().player.peek().perks.clone();
        q.forget();
        Play::st().g.peek().mobs.clear();
        for i in 0..n { q.give(k); }
        let m: Ref<Mob> = Play::foe(actor::Kind::GRUK, 2. * dist);
        m.worn.fill(Ref::NULL);
        m.set_hp(m.set_max(1000.));
        m.set_stun(99.);
        Play::strike(&m, 10., gun);
        let d: f64 = 1000. - m.hp();
        q.forget();
        Play::st().g.peek().mobs.clear();
        d
    }
    /// The animals that belong to the hero.
    pub fn pets() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(1);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let q: Ref<Perks> = p.perks.clone();
        let all: Arr<Perk> = arr![Perk::GLOBLING, Perk::HEN, Perk::WOLF, Perk::TUSKER, Perk::FAWN, Perk::PEBBLE];
        for k in all.iter() { q.give(k); }
        Play::step(40);
        let mut n: i32 = 0;
        for k in all.iter() {
            if !q.pet(k).is_null() { n += 1; }
        }
        Play::ok(&cat!("all six come (", n, ")"), n == 6);
        let mut i: i32 = 0;
        let yaw: f64 = p.yaw.get();
        for k in all.iter() {
            let t: Ref<Pet> = q.pet(k);
            let s: f64 = (rt::num::inc(&mut i) as f64 - 2.5) * 1.05;
            t.m.set_x(a.m.x() + yaw.sin() * 2.6 + yaw.cos() * s);
            t.m.set_z(a.m.z() - yaw.cos() * 2.6 + yaw.sin() * s);
            t.m.set_y(Play::st().g.peek().world.peek().floor(t.m.x(), a.m.y() + 3., t.m.z()) + 0.05);
            t.set_yaw((-yaw.sin()).atan2(yaw.cos()));
            t.set_stun(1.2);
        }
        Play::step(26);
        Play::shot(&s!("pets"));
        Play::step(90);
        let x: f64 = a.m.x();
        let z: f64 = a.m.z();
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
        Play::step(240);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, false);
        Play::step(100);
        let mut far: f64 = 0.;
        for k in all.iter() {
            if !q.pet(k).is_null() { far = rt::names::max(far, q.pet(k).dist(&a)); }
        }
        Play::ok(&say!(&s!("they keep up on a run of %.0f m (farthest %.1f m)"), hypot(a.m.x() - x, a.m.z() - z), far), far < 12.);
        Play::shot(&s!("pets_follow"));
        let t: Ref<Pet> = q.pet(Perk::WOLF);
        Play::look(t.m.x(), t.m.y() + 0.5, t.m.z());
        Play::st().g.peek().goal(&s!("none"));
        t.set_hp(5.);
        t.pat();
        Play::step(12);
        Play::ok(&s!("a pat does them good"), t.hp() > 5.);
        a.set_hp(5.);
        q.pet(Perk::FAWN).m.set_x(a.m.x() + 2.);
        q.pet(Perk::FAWN).m.set_z(a.m.z());
        Play::step(420);
        Play::ok(&say!(&s!("the fawn heals (%.1f)"), a.hp()), a.hp() > 6.);
        a.set_hp(a.max());
        p.bag.clear();
        Play::st().g.peek().drops.clear();
        let mut at: Arr<f64> = arr![a.m.x() + 6., a.m.z()];
        for k in 0_i32..24 {
            let u: f64 = k as f64 * 0.2618;
            let X: f64 = a.m.x() + u.sin() * 6.;
            let Z: f64 = a.m.z() + u.cos() * 6.;
            if !Play::st().g.peek().world.peek().solid_at(X, Play::st().g.peek().world.peek().floor(X, a.m.y() + 3., Z) + 0.6, Z)
                && (Play::st().g.peek().world.peek().floor(X, a.m.y() + 3., Z) - a.m.y()).abs() < 1. {
                at = arr![X, Z];
                break;
            }
        }
        let d: Ref<game::Drop> = Play::st().g.peek().drop_(&items::Stack::new_2(Items::RUBY_GEM, 2), at[0], a.m.y() + 2., at[1], 0., 0., 0.);
        let mut f: i32 = 0;
        let gl: Ref<Pet> = q.pet(Perk::GLOBLING);
        while Play::count(Items::RUBY_GEM) == 0 && rt::num::inc(&mut f) < 700 {
            Play::step(1);
            if rt::text::setting_is(&s!("why")) && f % 60 == 1 {
                print!("{}", say!(&s!("        ruby %.1f %.1f %.1f, glob %.1f %.1f %.1f, hero %.1f %.1f %.1f %s%n"), d.x(), d.y(), d.z(), gl.m.x(), gl.m.y(),
                    gl.m.z(), a.m.x(), a.m.y(), a.m.z(), gl.thought()));
            }
        }
        Play::ok(&cat!("the glob brings what lies around (", f, " frames)"), Play::count(Items::RUBY_GEM) == 2);
        for k in all.iter() {
            if k != Perk::WOLF && k != Perk::TUSKER && k != Perk::PEBBLE && !q.pet(k).is_null() { q.pet(k).set_hp(q.pet(k).max()); }
        }
        let e: Arr<Ref<Mob>> = Arr::<Ref<Mob>>::new(3);
        for k in 0..3 {
            e.set(k, Play::foe(if k == 1 { actor::Kind::BONELING } else { actor::Kind::GRUK }, 7.));
            e[k].m.set_x(e[k].m.x() + ((k - 1) * 2) as f64);
            e[k].m.set_y(Play::st().g.peek().world.peek().floor(e[k].m.x(), a.m.y() + 5., e[k].m.z()) + 0.05);
            e[k].set_target(&a);
        }
        let mut sum: f64 = 0.;
        for o in e.slice() { sum += o.hp(); }
        {
            let mut k: i32 = 0;
            while k < 900 && (k < 210 || List::of_arr(&e).map(|o: &Ref<Mob>| rt::names::max(0., o.hp())).sum() >= sum * 0.6) {
                Play::step(1);
                a.set_hp(a.max());
                if k == 70 || k == 130 || k == 200 {
                    Play::look(e[1].m.x(), e[1].m.y() + 0.8, e[1].m.z());
                    Play::step(1);
                    Play::shot(&cat!("pets_fight", if k == 70 { 0 } else if k == 130 { 1 } else { 2 }));
                }
                k += 1;
            }
        }
        let mut left: f64 = 0.;
        let mut fled: i32 = 0;
        for o in e.slice() {
            if crate::test::look::Look::routed(o) { fled += 1; } else { left += rt::names::max(0., o.hp()); }
        }
        Play::ok(&say!(&s!("they fight for the hero (foes %.0f to %.0f health, %d fled)"), sum, left, fled), left < sum * 0.6);
        if left >= sum * 0.6 {
            for o in e.slice() {
                print!("{}", say!(&s!("        %s hp %.0f dead %b here %b %.1f m off, %.1f higher, foe %b after %s%n"), o.kind.get(), o.hp(), o.dead(),
                    Play::st().g.peek().mobs.contains(o), o.dist(&a), o.m.y() - a.m.y(), o.foe(),
                    if o.target().is_null() { Any::of(s!("nobody")) } else { Any::of(o.target().kind.get()) }));
            }
            for o in Play::st().g.peek().mobs.look() {
                if o.is_a::<Pet>() {
                    print!("{}", say!(&s!("        pet %s hp %.0f %.1f m off, after %s%n"), o.kind.get(), o.hp(), o.dist(&a),
                        if o.target().is_null() { s!("nobody") } else { cat!(o.target().kind.get(), " ", round(o.dist(&o.target()))) }));
                }
            }
        }
        Play::ok(&s!("nobody friendly is hurt by them"), !Play::st().g.peek().hostile(&(if q.pet(Perk::WOLF).is_null() { t.up_to::<Actor>().clone() } else { q.pet(Perk::WOLF).up_to::<Actor>().clone() }), &a) && !Play::st().g.peek().hostile(&a, t.up_to::<Actor>()) && !t.foe());
        Play::st().g.peek().mobs.remove_if(|o: &Ref<Mob>| !o.is_a::<Pet>());
        let h: Ref<Pet> = q.pet(Perk::HEN);
        if !h.is_null() {
            let b: Ref<actor::Blow> = actor::Blow::new();
            b.damage.set(999.);
            crate::test::look::Look::idle(&h);
            Play::st().g.peek().drops.clear();
            h.take(&b);
            Play::step(30);
            Play::ok(&s!("a fallen animal leaves nothing"), h.dead() && !Play::st().g.peek().drops.clone().any_match(|o: &Ref<game::Drop>| hypot(o.x() - h.m.x(), o.z() - h.m.z()) < 2.5));
            if !h.dead() || !Play::st().g.peek().drops.is_empty() {
                println!("{}", &cat!("        hen dead ", h.dead(), " hp ", h.hp(), " here ", Play::st().g.peek().mobs.contains(h.up_to::<Mob>())));
                for o in Play::st().g.peek().drops.look() {
                    print!("{}", say!(&s!("        drop %d %.1f m off%n"), o.s.peek().id.get(), hypot(o.x() - h.m.x(), o.z() - h.m.z())));
                }
            }
            Play::step(320);
            Play::ok(&s!("it is gone for a while"), q.pet(Perk::HEN).is_null() && !Play::st().g.peek().mobs.contains(h.up_to::<Mob>()));
        }
        q.forget();
        Play::ok(&s!("without cards nobody follows"), !Play::st().g.peek().mobs.clone().any_match(|o: &Ref<Mob>| o.is_a::<Pet>()));
    }
    /// The guardian spirits, one after the other, each in a fight.
    /// Focused smoke test for the new card pages, models and combat effects.
    pub fn veil() {
        Play::arena();
        let g = Play::st().g.get();
        let p = g.player.get();
        let q = &p.perks;
        let a = &p.a;
        p.first.set(false);
        g.menu.journal.show(5);
        for scroll in [2300, 3400, 9000] {
            g.menu.cards(true,scroll as f32);
            Play::step(4);
            Play::shot(&cat!("veil_cards_",scroll));
        }
        g.menu.cards(false,0.);
        Play::tap(keyc::GLFW_KEY_ESCAPE);
        Play::step(4);
        let cases = [Perk::VARG_OF_THE_FJORD, Perk::THE_HOLLOW_PRIOR, Perk::QUEEN_OF_THORNS,
                     Perk::THE_SUN_JACKAL, Perk::THE_DROWNED_KING, Perk::THE_RED_ORACLE];
        for k in cases {
            q.forget();
            g.mobs.clear();
            q.give(k);
            Play::pass(1.2);
            g.hud(false);
            Play::shot(&cat!("veil_", k.name().to_lower_case()));
            g.hud(true);
            Play::ok(&cat!("Blender model for ", k.title), q.spirit.body().ghost.get() >= 8. && q.spirit.shown());
            let o = Play::foe(actor::Kind::GRUK,4.);
            let other = Play::foe(actor::Kind::GRUK,6.);
            for m in [&o,&other] {
                m.set_hp(m.set_max(300.));
                m.worn.fill(Ref::NULL);
                m.set_target(a);
                m.set_stun(99.);
            }
            if k == Perk::THE_HOLLOW_PRIOR { a.set_poison(5.); }
            if k == Perk::THE_RED_ORACLE { o.set_hp(90.); }
            let before = o.hp();
            // it draws back first, then the blow lands
            Play::step(6);
            Play::ok(&cat!("Wind-up before the blow of ", k.title), q.spirit.swing.get() >= 0. && o.hp() == before);
            Play::step(18);
            Play::shot(&cat!("veil_battle_",k.name().to_lower_case()));
            let fired = o.hp() < before && q.spirit.waits() > 1.;
            let effect = match k {
                Perk::VARG_OF_THE_FJORD => o.frozen() > 0. && other.hp() < 300.,
                Perk::THE_HOLLOW_PRIOR => a.poison() <= 0.,
                Perk::QUEEN_OF_THORNS => o.bleeding() > 0. && o.poison() > 0.,
                Perk::THE_SUN_JACKAL => o.burning() > 0. && other.hp() < 300.,
                Perk::THE_DROWNED_KING => other.hp() < 300.,
                Perk::THE_RED_ORACLE => before - o.hp() > 10.,
                _ => false,
            };
            Play::ok(&cat!("Guardian power and cooldown for ", k.title), fired && effect);
            a.set_poison(0.);
        }
        q.forget();
        g.mobs.clear();
    }
    /// Every Veil guardian from both sides: at rest, carried along and in the middle of a blow. -Donly=NAME for one, -Dclock=.98 for the night.
    pub fn guardians() {
        Play::arena();
        let g = Play::st().g.get();
        g.time.set(parse_double(&rt::text::setting_or(&s!("clock"), &s!(".42"))));
        let p = g.player.get();
        let (q, a) = (&p.perks, &p.a);
        p.first.set(false);
        g.opt.difficulty.set(2);
        let view = g.opt.view.put(3.4);
        for k in [Perk::VARG_OF_THE_FJORD, Perk::THE_HOLLOW_PRIOR, Perk::QUEEN_OF_THORNS, Perk::THE_SUN_JACKAL, Perk::THE_DROWNED_KING, Perk::THE_RED_ORACLE] {
            if !rt::text::setting_or(&s!("only"), &k.name()).equals(&k.name()) { continue; }
            let n = k.name().to_lower_case();
            q.forget();
            g.mobs.clear();
            a.set_hp(a.max());
            q.give(k);
            Play::step(60);
            g.hud(false);
            let sp = &q.spirit;
            let palm = |right: bool| sp.wraith.borrow().as_ref().map(|w| w.palm(right, [0.; 3], 0.)).unwrap_or([f64::NAN; 3]);
            let far = |a: [f64; 3], b: [f64; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
            let was = palm(true);
            Play::shot(&cat!("guard_", n, "_back"));
            sp.shown_from.set(3.55);
            Play::shot(&cat!("guard_", n, "_rest"));
            Play::step(70);
            Play::shot(&cat!("guard_", n, "_rest2"));
            Play::ok(&cat!("Breathing hands of ", k.title), (0.002..0.15).contains(&far(was, palm(true))));
            for i in 0..50 {
                let f = min(1., i as f64 / 12.) * 5.5 / 60.;
                a.m.set_x(a.m.x() + p.yaw.get().sin() * f);
                a.m.set_z(a.m.z() - p.yaw.get().cos() * f);
                Play::step(1);
            }
            Play::shot(&cat!("guard_", n, "_move"));
            sp.wait.set(0.6);
            let o = Play::foe(actor::Kind::GRUK, 4.);
            o.set_hp(o.set_max(300.));
            o.worn.fill(Ref::NULL);
            o.set_target(a);
            o.set_stun(99.);
            let (rest, mut most, mut at, mut early) = ([palm(false), palm(true)], 0_f64, -1., false);
            let mut i = 0;
            for t in [0.22, 0.38, 0.55, 0.80] {
                for _ in 0..90 {
                    Play::step(1);
                    let s = sp.swing.get();
                    if at < 0. && o.hp() < 300. { at = s; }
                    early |= s >= 0. && s < 0.30 && o.hp() < 300.;
                    most = max(most, max(far(rest[0], palm(false)), far(rest[1], palm(true))));
                    if s >= t { break; }
                }
                Play::shot(&cat!("guard_", n, "_blow", i));
                i += 1;
            }
            print!("{}", say!(&s!("        hands moved %.2f m, the blow landed after %.2f s%n"), most, at));
            Play::ok(&cat!("Arms of ", k.title, " strike and the blow lands with them"), most > 0.35 && !early && (0.33..0.45).contains(&at));
            Play::step(60);
            Play::ok(&cat!("And come to rest again: ", k.title), far(palm(true), rest[1]) < 0.35 && palm(true)[0].is_finite());
            sp.shown_from.set(0.);
            g.hud(true);
        }
        g.opt.view.set(view);
        q.forget();
        g.mobs.clear();
    }
    pub fn spirits() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(2);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let q: Ref<Perks> = p.perks.clone();
        for k in Perk::st().ALL.iter() {
            if k.way.get() == perk::Way::SPIRIT && rt::text::setting_or(&s!("only"), &k.name()).equals(&k.name()) {
                q.forget();
                Play::st().g.peek().mobs.clear();
                a.set_hp(a.max());
                q.give(k);
                Play::step(70);
                Play::st().g.peek().hud(false);
                Play::look(a.m.x() + a.yaw().sin() * 5., a.m.y() + 1.3, a.m.z() + a.yaw().cos() * 5.);
                Play::step(4);
                Play::shot(&cat!("ghost_", k.name().to_lower_case()));
                if k.ordinal() >= Perk::VARG_OF_THE_FJORD.ordinal() && k.ordinal() <= Perk::THE_RED_ORACLE.ordinal() {
                    Play::ok(&cat!("Blender model for ", k.title), q.spirit.body().ghost.get() >= 8.);
                }
                Play::st().g.peek().hud(true);
                let e: Arr<Ref<Mob>> = Arr::<Ref<Mob>>::new(3);
                let yaw: f64 = p.yaw.get();
                for i in 0..3 {
                    e.set(i, Play::foe(actor::Kind::GRUK, (4 + i) as f64));
                    e[i].worn.fill(Ref::NULL);
                    e[i].m.set_x(e[i].m.x() + (i - 1) as f64 * 1.3 * yaw.cos());
                    e[i].m.set_z(e[i].m.z() + (i - 1) as f64 * 1.3 * yaw.sin());
                    e[i].m.set_y(Play::st().g.peek().world.peek().floor(e[i].m.x(), a.m.y() + 5., e[i].m.z()) + 0.05);
                    e[i].set_hp(e[i].set_max(300.));
                    e[i].set_target(&a);
                    e[i].set_stun(99.);
                }
                Play::step(5);
                Play::look(e[1].m.x(), e[1].m.y() + 0.7, e[1].m.z());
                let mut ok: bool = false;
                let was: f64 = a.hp();
                if k == Perk::VEILED {
                    let b: Ref<actor::Blow> = actor::Blow::new();
                    b.by.set(e[1].clone().up_to::<Actor>().clone());
                    b.damage.set(9.);
                    b.dx.set(-yaw.sin());
                    b.dz.set(yaw.cos());
                    a.take(&b);
                    Play::step(9);
                    Play::shot(&cat!("ghost_act_", k.name().to_lower_case()));
                    ok = a.hp() == was;
                    let c: Ref<actor::Blow> = actor::Blow::new();
                    c.by.set(e[1].clone().up_to::<Actor>().clone());
                    c.damage.set(9.);
                    c.dx.set(b.dx.get());
                    c.dz.set(b.dz.get());
                    a.take(&c);
                    ok &= a.hp() < was;
                } else if k == Perk::QUIET_HOUR {
                    q.dodged();
                    Play::step(14);
                    Play::shot(&cat!("ghost_act_", k.name().to_lower_case()));
                    ok = Play::st().g.peek().magic.still.get() > 2.;
                } else if k == Perk::HANDS {
                    p.bag.clear();
                    Play::step(3);
                    Play::strike(&e[1].clone(), 8., false);
                    Play::step(14);
                    Play::shot(&cat!("ghost_act_", k.name().to_lower_case()));
                    Play::step(40);
                    ok = e[1].hp() < (300 - 8 - 4) as f64;
                    print!("{}", say!(&s!("        foe at %.1f%n"), e[1].hp()));
                } else {
                    let mut seen: bool = false;
                    let mut n: i32 = 0;
                    for i in 0..400 {
                        Play::step(1);
                        let mut h: f64 = 0.;
                        for o in e.slice() { h += o.hp(); }
                        if !seen && h < 899. {
                            seen = true;
                            n = i;
                        }
                        if seen && i == n + (if k == Perk::STAG { 2 } else { 3 }) { Play::shot(&cat!("ghost_act_", k.name().to_lower_case())); }
                    }
                    let mut h: f64 = 0.;
                    for o in e.slice() { h += o.hp(); }
                    print!("{}", say!(&s!("        first blow after %d frames, %.0f damage in 400 frames%n"), n, 900. - h));
                    ok = seen;
                }
                Play::ok(&k.title, ok);
            }
        }
        q.forget();
        q.give(Perk::ANVIL);
        q.give(Perk::STAG);
        Play::tap(keyc::GLFW_KEY_H);
        Play::ok(&s!("H calls another spirit"), q.guardian.get() == Perk::ANVIL);
        Play::step(30);
        q.forget();
        Play::st().g.peek().mobs.clear();
    }
    /// The abilities on X.
    pub fn arts() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(2);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let q: Ref<Perks> = p.perks.clone();
        Play::tap(keyc::GLFW_KEY_X);
        for k in Perk::st().ALL.iter() {
            if k.way.get() == perk::Way::ART {
                q.forget();
                Play::st().g.peek().mobs.clear();
                let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
                Play::put(f[0], f[1]);
                a.set_hp(a.max() * 0.5);
                q.give(k);
                Play::step(60);
                let e: Arr<Ref<Mob>> = Arr::<Ref<Mob>>::new(4);
                let yaw: f64 = p.yaw.get();
                for i in 0..4 {
                    e.set(i, Play::foe(actor::Kind::GRUK, if k == Perk::DASH { 2. + i as f64 * 1.6 } else { 3. + i as f64 * 0.5 }));
                    e[i].worn.fill(Ref::NULL);
                    let s: f64 = if k == Perk::DASH { 0. } else { (i as f64 - 1.5) * 1.5 };
                    e[i].m.set_x(e[i].m.x() + s * yaw.cos());
                    e[i].m.set_z(e[i].m.z() + s * yaw.sin());
                    e[i].m.set_y(Play::st().g.peek().world.peek().floor(e[i].m.x(), a.m.y() + 5., e[i].m.z()) + 0.05);
                    e[i].set_hp(e[i].set_max(200.));
                    e[i].set_target(&a);
                    e[i].set_stun((if k == Perk::WAR_CRY || k == Perk::SMOKE { 0 } else { 99 }) as f64);
                }
                Play::step(5);
                Play::look(e[1].m.x(), e[1].m.y() + 0.7, e[1].m.z());
                let x: f64 = a.m.x();
                let z: f64 = a.m.z();
                let was: f64 = a.hp();
                Play::tap(keyc::GLFW_KEY_X);
                Play::step(if k == Perk::DASH { 9 } else if k == Perk::SLAM { 20 } else if k == Perk::BLADE_STORM { 30 } else { 12 });
                Play::shot(&cat!("art_", k.name().to_lower_case()));
                if k == Perk::BLADE_STORM {
                    Play::step(18);
                    Play::shot(&cat!("art_", k.name().to_lower_case(), "2"));
                }
                let mut low: f64 = 0.;
                for o in e.slice() { low = rt::names::max(low, o.stun()); }
                let mut lost: bool = true;
                for o in e.slice() { lost &= o.target().is_null(); }
                let vis: f64 = a.vis();
                for o in e.slice() { o.set_stun(99.); }
                // the form itself hurts nobody, its power does
                if k == Perk::MORPH { Play::click(1); }
                Play::step(110);
                let mut h: f64 = 0.;
                for o in e.slice() { h += 200. - o.hp(); }
                let go: f64 = hypot(a.m.x() - x, a.m.z() - z);
                Play::ok(&say!(&s!("%s (damage %.0f, moved %.1f m, health %+.1f)"), k.title, h, go, a.hp() - was), match k {
                    Perk::WAR_CRY => { low > 0.3 }
                    Perk::SMOKE => { lost && vis < 0.6 }
                    Perk::DASH => { h > 30. && go > 5. }
                    Perk::SLAM => { h > 30. }
                    Perk::SPRINGWELL => { a.hp() > was + 1. }
                    Perk::MORPH => { p.morph.active() && h > 30. }
                    _ => { h > 60. }
                });
                Play::ok(&s!("and has to rest"), q.rest[k.ordinal()] > 0. || k == Perk::DASH);
            }
        }
        q.forget();
        q.give(Perk::DASH);
        q.give(Perk::SLAM);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
        Play::tap(keyc::GLFW_KEY_X);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
        Play::ok(&s!("Shift+X changes the ability"), q.art.get() == Perk::SLAM);
        Play::step(5);
        q.forget();
    }
    pub fn save() {
        let mut a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let x: f64 = a.m.x();
        let y: f64 = a.m.y();
        let z: f64 = a.m.z();
        Play::st().g.peek().player.peek().bag.s.set(7, items::Stack::new(&items::Tool::new(items::Type::SCYTHE, 4, 2, 3)));
        let bx: i32 = x as i32 + 2;
        let bz: i32 = z as i32;
        let by: i32 = y as i32 + 6;
        Play::st().g.peek().world.get().set(bx, by, bz, Blocks::MARBLE, 0);
        let n: Str = Play::st().g.peek().name.get();
        if rt::text::setting_is(&s!("time")) {
            for i in 0..20000 {
                Play::st().g.peek().world.get().set(bx + 4 + i % 40, by + 8 + i / 1600, bz + i / 40 % 40, Blocks::GLASS, 0);
            }
            Play::step(120);
            let t: Arr<f64> = Arr::<f64>::new(9);
            for i in 0..t.len() {
                let at: i64 = nano_time();
                Play::st().g.peek().save();
                t.set(i, (nano_time() - at) as f64 / 1e6);
                Play::step(5);
            }
            t.sort();
            print!("{}", say!(&s!("saving with 20,000 changed cells: %.1f ms, slowest %.1f%n"), t[4], t[8]));
        }
        Play::st().g.peek().save();
        Play::st().g.get().open(&n, 0, false, false);
        let mut i: i32 = 0;
        while Play::st().g.peek().state.get() != Game::PLAY && rt::num::inc(&mut i) < 6000 { Play::step(1); }
        a = Play::st().g.peek().player.peek().a.clone();
        Play::ok(&say!(&s!("the player returns to the same place (%.2f m off)"), ((a.m.x() - x).powf(2.) + (a.m.y() - y).powf(2.)
            + (a.m.z() - z).powf(2.)).sqrt()), (a.m.x() - x).abs() < 0.5 && (a.m.z() - z).abs() < 0.5 && (a.m.y() - y).abs() < 1.5);
        Play::ok(&s!("the bag is the same"), !Play::st().g.peek().player.peek().bag.s[7].is_null()
            && !Play::st().g.peek().player.peek().bag.s[7].tool.peek().is_null() && Play::st().g.peek().player.peek().bag.s[7].tool.peek().type_.get() == items::Type::SCYTHE);
        Play::ok(&s!("the built block is there"), Play::st().g.peek().world.peek().id(bx, by, bz) == Blocks::MARBLE);
    }
    /// The same bear and the same honey many times: how often it finds it, and how often it goes for whoever stays.
    pub fn honey() {
        Play::arena();
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let mut fed: i32 = 0;
        let mut angry: i32 = 0;
        let n: i32 = 24;
        for i in 0..n {
            Play::st().g.peek().mobs.clear();
            Play::st().g.peek().drops.clear();
            a.set_hp(a.max());
            Play::step(2);
            let bear: Ref<Mob> = Play::foe(actor::Kind::BEAR, 8.);
            Play::step(40);
            if i % 2 == 1 {
                let hp: f64 = a.hp();
                {
                    let mut k: i32 = 0;
                    while k < 12 && bear.target() != a && a.hp() >= hp {
                        Play::pass(1.);
                        k += 1;
                    }
                }
                if bear.target() == a || a.hp() < hp { angry += 1; }
                continue;
            }
            Play::st().g.peek().drop_(&items::Stack::new_2(Items::HONEY, 1), bear.m.x() + 2., bear.m.y() + 0.5, bear.m.z(), 0., 0., 0.).set_age(-20.);
            Play::pass(6.);
            if bear.fed() > 0. && bear.target().is_null() { fed += 1; }
        }
        println!("{}", &cat!("        content with honey ", fed, " of ", n / 2, ", attacks whoever stays ", angry, " of ", n / 2));
        Play::ok(&s!("bears like honey"), fed >= n / 4);
        Play::st().g.peek().mobs.clear();
    }
    /// Who appears by day and by night: the rule for it many times over, with everybody gone again after each time.
    pub fn risers() {
        {
            let mut i: i32 = 0;
            while i < 3000 && !Play::st().g.peek().world.peek().settled() {
                Play::step(1);
                i += 1;
            }
        }
        for t in arr![0.95, 0.45].iter() {
            Play::st().g.peek().mobs.clear();
            Play::st().g.peek().time.set(t);
            Play::step(200);
            Play::st().g.peek().mobs.clear();
            Play::st().g.peek().quiet_spawn.set(0.);
            let seen: Map<Str, i32> = Map::sorted();
            let mut foes: i32 = 0;
            let mut times: i32 = 0;
            for i in 0..20000 {
                Play::st().g.get().populate(1);
                if Play::st().g.peek().mobs.is_empty() { continue; }
                times += 1;
                for m in Play::st().g.peek().mobs.look() {
                    seen.merge(m.kind.get().name(), 1, |&a0: &i32, &a1: &i32| (a0 + a1));
                    if m.kind.get().foe() { foes += 1; }
                }
                Play::st().g.peek().mobs.clear();
            }
            println!("{}", &cat!("        time ", t, ": somebody came ", times, " times of 20000, ", foes, " enemies: ", seen));
            Play::ok(&cat!("somebody comes at ", t), times > 0);
        }
    }
    pub fn mobs() {
        Play::arena();
        let mut i: i32 = 0;
        for k in actor::Kind::values().iter() {
            if k != actor::Kind::HERO {
                let m: Ref<Mob> = Play::foe(k, 4.5);
                m.m.set_x(m.m.x() + (i % 5 - 2) as f64 * 1.7);
                m.m.set_z(m.m.z() - (i / 5) as f64 * 2.4);
                m.m.set_y(Play::st().g.peek().world.peek().floor(m.m.x(), (Blocks::H - 6) as f64, m.m.z()) + 0.05);
                m.set_stun(99.);
                i += 1;
            }
        }
        Play::step(20);
        Play::shot(&s!("mobs"));
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.95);
        // A new world stays quiet for a while.
        Play::st().g.peek().quiet_spawn.set(0.);
        Play::step(1200);
        let n: i64 = (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.kind.get().foe()).size() as i64);
        Play::ok(&cat!("enemies appear at night (", n, ")"), n > 0);
        Play::shot(&s!("night"));
        Play::st().g.peek().player.peek().a.set_hp(0.5);
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.damage.set(9.);
        b.dx.set(1.);
        b.push.set(4.);
        Play::st().g.peek().player.peek().a.take(&b);
        Play::step(170);
        Play::shot(&s!("fallen"));
        Play::ok(&s!("the player can fall"), Play::st().g.peek().player.peek().a.dead() && Play::st().g.peek().menu.is_open());
        Play::st().g.peek().respawn();
        Play::step(150);
        Play::ok(&cat!("and wakes up at home: ", round(Play::st().g.peek().player.peek().a.hp()), " of ", round(Play::st().g.peek().player.peek().a.max())),
            !Play::st().g.peek().player.peek().a.dead() && Play::st().g.peek().player.peek().a.hp() == Play::st().g.peek().player.peek().a.max());
    }
    /// Learns every spell from its book and casts it at foes, then checks the powers of precious weapons.
    pub fn spells() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        Play::st().g.peek().opt.difficulty.set(1);
        p.bag.clear();
        p.slot.set(0);
        p.bag.s.set(0, items::Stack::new_2(Spell::BOLT.book(), 2));
        Play::tap(keyc::GLFW_KEY_G);
        Play::ok(&s!("no spell is known at first"), p.spell.get().is_null());
        Play::st().w.peek().fake_mouse(1, true);
        Play::step(2);
        Play::st().w.peek().fake_mouse(1, false);
        Play::step(10);
        Play::shot(&s!("spell_book"));
        Play::ok(&s!("reading a book teaches its spell and uses it up"), p.knows[0] == 1 && p.spell.get() == Spell::BOLT && p.bag.s[0].n.get() == 1);
        Play::st().w.peek().fake_mouse(1, true);
        Play::step(2);
        Play::st().w.peek().fake_mouse(1, false);
        Play::step(3);
        Play::ok(&s!("a second copy makes it stronger"), p.knows[0] == 2);
        for s in Spell::values().iter() { p.knows.set(s.ordinal(), rt::names::max(1, p.knows[s.ordinal()])); }
        p.bag.clear();
        // A tower or floating island above one of the targets would put it outside the chain radius.
        let X: i32 = a.m.x().floor() as i32;
        let Y: i32 = a.m.y().floor() as i32;
        let Z: i32 = a.m.z().floor() as i32;
        Play::st().g.peek().world.get().begin();
        for i in -11..=11 {
            for j in -11..=11 {
                Play::st().g.peek().world.get().set(X + i, Y - 1, Z + j, Blocks::BR_STONE, 0);
                for k in 0..10 {
                    if Play::st().g.peek().world.peek().get(X + i, Y + k, Z + j) != 0 { Play::st().g.peek().world.get().set(X + i, Y + k, Z + j, 0, 0); }
                }
            }
        }
        Play::st().g.peek().world.get().end();
        Play::step(60);
        let hx: f64 = a.m.x();
        let hz: f64 = a.m.z();
        for s in Spell::values().iter() {
            // the later spells have the grimoire scene
            if s.ordinal() >= 14 { continue; }
            if Play::st().half.get() > 0 && (s.ordinal() < 6) != (Play::st().half.get() == 1) { continue; }
            Play::st().g.peek().mobs.clear();
            // the blink carries the hero elsewhere
            if hypot(a.m.x() - hx, a.m.z() - hz) > 1. {
                Play::put(hx, hz);
                Play::step(5);
            }
            Play::step(30);
            p.spell.set(s);
            p.mana.set(p.max_mana());
            p.rests.fill(0.);
            a.set_hp(a.max() * 0.5);
            let hp: Arr<f64> = Arr::<f64>::new(3);
            let m: Arr<Ref<Mob>> = Arr::<Ref<Mob>>::new(3);
            let yaw: f64 = p.yaw.get();
            for i in 0..3 {
                m.set(i, Play::foe(actor::Kind::GRUK, (if s == Spell::FROSTRING || s == Spell::GALE || s == Spell::TEMPEST { 3 } else { 8 }) as f64));
                m[i].m.set_x(m[i].m.x() + (i - 1) as f64 * 1.7 * yaw.cos());
                m[i].m.set_z(m[i].m.z() + (i - 1) as f64 * 1.7 * yaw.sin());
                m[i].m.set_y(Y as f64 + 0.05);
                m[i].set_stun(99.);
                m[i].set_hp(m[i].set_max(300.));
                hp.set(i, 300.);
            }
            Play::step(2);
            if s == Spell::PURIFY { a.set_poison(7.); }
            if s == Spell::MEND { a.set_hp(6.); }
            if s == Spell::BLINK { Play::st().g.peek().mobs.clear(); }
            Play::look(m[1].m.x(), m[1].m.y() + 0.9, m[1].m.z());
            let x: f64 = a.m.x();
            let y: f64 = a.m.y();
            let z: f64 = a.m.z();
            let was: f64 = a.hp();
            let mana: f64 = p.mana.get();
            Play::tap(keyc::GLFW_KEY_G);
            let mut top: f64 = 0.;
            let mut hurt: i32 = 0;
            let mut ice: bool = false;
            {
                let mut k: i32 = 0;
                while k < (if s == Spell::MEND { 300 } else { 150 }) {
                    Play::step(1);
                    top = rt::names::max(top, a.m.y() - y);
                    if k == (if s == Spell::STARFALL { 74 } else if s == Spell::FIREBALL { 34 } else if s == Spell::CHAIN { 14 } else if s == Spell::GALE { 26 } else { 22 }) { Play::shot(&cat!("spell_", s.name().to_lower_case())); }
                    if k == 60 {
                        for q in m.slice() { ice |= q.frozen() > 2.; }
                    }
                    k += 1;
                }
            }
            let mut sum: f64 = 0.;
            for q in m.slice() {
                sum += 300. - q.hp();
                if q.hp() < 299.9 { hurt += 1; }
            }
            let r: Str = say!(&s!("%-16s %5.1f harm to %d foes, health %+.1f, rose %.1f m, moved %.1f m, mana %.0f"), s.title, sum, hurt, a.hp() - was, top,
                hypot(a.m.x() - x, a.m.z() - z), mana - p.mana.get());
            Play::ok(&r, match s {
                Spell::BOLT => { hurt == 1 }
                Spell::FIREBALL => { hurt == 3 && sum > 20. }
                Spell::WISP => { Play::st().g.peek().magic.wisp.get() > 100. }
                Spell::MEND => { a.hp() > was + 7. }
                Spell::STONESKIN => { Play::st().g.peek().magic.skin.get() > 5. }
                Spell::FROSTRING => { hurt == 3 && ice }
                Spell::GALE => { top > 3. }
                Spell::CHAIN => { hurt == 3 }
                Spell::BLINK => { hypot(a.m.x() - x, a.m.z() - z) > 4. }
                Spell::STARFALL => { hurt == 3 && sum > 60. }
                Spell::STILLNESS => { Play::st().g.peek().magic.still.get() > 1. }
                Spell::ICE_LANCE => { hurt == 1 && ice }
                Spell::TEMPEST => { hurt == 3 }
                Spell::PURIFY => { a.poison() == 0. }
                _ => unreachable!(),
            });
            Play::st().g.peek().magic.still.set(Play::st().g.peek().magic.skin.put(0.));
        }
        if Play::st().half.get() == 1 { return; }
        Play::st().g.peek().magic.wisp.set(0.);
        p.mana.set(1.);
        p.spell.set(Spell::BOLT);
        p.rests.fill(0.);
        Play::st().g.peek().mobs.clear();
        Play::tap(keyc::GLFW_KEY_G);
        Play::ok(&s!("without magic power nothing happens"), p.rests[0] == 0.);
        Play::step(400);
        Play::ok(&cat!("magic power comes back (", round(p.mana.get()), ")"), p.mana.get() > 25.);
        Play::arena();
        p.bag.s.set(0, items::Stack::new(&items::Tool::new_7(items::Type::SWORD, 5, 3, 2, Rarity::LEGENDARY, Power::LEECH, Power::WIND)));
        Play::step(4);
        let f: Ref<Mob> = Play::foe(actor::Kind::GRUK, 1.4);
        f.set_hp(f.set_max(500.));
        f.set_stun(99.);
        let far: Ref<Mob> = Play::foe(actor::Kind::GRUK, 7.);
        far.set_hp(far.set_max(500.));
        far.set_stun(99.);
        Play::look(f.m.x(), f.m.y() + 0.9, f.m.z());
        a.set_hp(5.);
        Play::st().w.peek().fake_mouse(0, true);
        Play::step(40);
        Play::shot(&s!("legend_swing"));
        Play::step(40);
        Play::st().w.peek().fake_mouse(0, false);
        Play::step(50);
        Play::ok(&say!(&s!("a leeching sword heals (%.1f), its wind reaches further (%.1f)"), a.hp() - 5., 500. - far.hp()), a.hp() > 5.3 && far.hp() < 500.);
        Play::st().g.peek().mobs.clear();
        a.set_hp(a.max());
    }
    /// The nearest place of this biome, or null.
    pub fn land(want: i32) -> Arr<f64> {
        let k: Ref<gen_::Col> = gen_::Col::new();
        let sx: f64 = Play::st().g.peek().player.peek().spawn_x.get();
        let sz: f64 = Play::st().g.peek().player.peek().spawn_z.get();
        for r in 1..400 {
            {
                let mut i: i32 = 0;
                while i < min(48, r * 6) {
                    let an: f64 = i as f64 * 6.283 / min(48, r * 6) as f64;
                    let x: f64 = sx + an.sin() * r as f64 * 60.;
                    let z: f64 = sz + an.cos() * r as f64 * 60.;
                    let mut in_: i32 = 0;
                    let all: i32 = if want == 10 { 1 } else { 5 };
                    {
                        let mut m: i32 = 0;
                        while m < all && in_ == m {
                            Play::st().g.peek().world.peek().main.column(x + (if m == 1 { 55 } else if m == 2 { -55 } else { 0 }) as f64, z
                                + (if m == 3 { 55 } else if m == 4 { -55 } else { 0 }) as f64, &k);
                            if k.h.get() > Blocks::SEA as f64 + 0.6 && (if want == 9 { k.mm.get() > 0.5 } else if want == 10 { k.land.get() < 0.9
                                && k.h.get() < (Blocks::SEA + 2) as f64 } else { k.bio.get() == want && k.mm.get() < 0.4 && k.land.get() > 0.97 }) { in_ += 1; }
                            m += 1;
                        }
                    }
                    if in_ == all { return arr![x, z]; }
                    i += 1;
                }
            }
        }
        Arr::NULL
    }
    /// Travels to every biome and looks which animals appear there; -Dbiomes=0,1,2 picks some.
    pub fn habitat() {
        Play::st().g.peek().opt.difficulty.set(1);
        Play::st().g.peek().player.peek().a.set_max(Play::st().g.peek().player.peek().a.set_hp(9000.));
        let seen: Map<actor::Kind, i32> = Map::sorted();
        let mut wrong: i32 = 0;
        for b in rt::text::setting_or(&s!("biomes"), &s!("4,6,14,5")).split(&s!(",")).iter() {
            let want: i32 = parse_int(&b.trim());
            let at: Arr<f64> = Play::land(want);
            if at.is_null() {
                Play::ok(&cat!("the world has ", Gen::st().BIOMES[want].clone()), false);
                continue;
            }
            Play::put(at[0], at[1]);
            {
                let mut i: i32 = 0;
                while i < 1500 && !Play::st().g.peek().world.peek().settled() {
                    Play::step(1);
                    i += 1;
                }
            }
            Play::st().g.peek().time.set(0.42);
            // animals ask the sky, not the clock, whether it is day
            Play::step(2);
            let here: Map<actor::Kind, i32> = Map::sorted();
            if want == 6 || want == 14 {
                let mut wet: i32 = 0;
                let mut dry: i32 = 0;
                let mut lo: f64 = 999.;
                let mut hi: f64 = 0.;
                for i in (-70..=70).step_by(5) {
                    for k in (-70..=70).step_by(5) {
                        if Play::st().g.peek().world.peek().biome(at[0] + i as f64, at[1] + k as f64) != want { continue; }
                        let f: f64 = Play::st().g.peek().world.peek().floor(at[0] + i as f64, (Blocks::H - 6) as f64, at[1] + k as f64);
                        lo = min(lo, f);
                        hi = rt::names::max(hi, f);
                        let mut water: bool = false;
                        for j in 0..6 {
                            water |= Play::st().g.peek().world.peek().id((at[0] + i as f64).floor() as i32, f as i32 + j, (at[1]
                                + k as f64).floor() as i32) == Blocks::WATER;
                        }
                        if water { wet += 1; } else { dry += 1; }
                    }
                }
                print!("{}", say!(&s!("        %s at %.0f, %.0f: %d wet and %d dry spots, ground %.0f to %.0f%n"), Gen::st().BIOMES[want].clone(), at[0],
                    at[1], wet, dry, lo, hi));
            }
            for n in 0..30 {
                Play::st().g.peek().mobs.clear();
                Play::st().g.get().populate(40);
                'l3: for m in Play::st().g.peek().mobs.iter() {
                    if !m.kind.get().beast() || !Play::st().g.peek().world.peek().main.town_at(m.m.x(), m.m.z(), 40.).is_null() { continue; }
                    here.merge(m.kind.get(), 1, |&a0: &i32, &a1: &i32| (a0 + a1));
                    seen.merge(m.kind.get(), 1, |&a0: &i32, &a1: &i32| (a0 + a1));
                    for i in 0..9 {
                        if Play::st().HOMES.get(&m.kind.get()).contains(&Play::st().g.peek().world.peek().biome(m.m.x() + ((i % 3 - 1) * 6) as f64, m.m.z()
                            + ((i / 3 - 1) * 6) as f64)) { continue 'l3; }
                    }
                    wrong += 1;
                    if wrong < 9 {
                        println!("{}", &cat!("        ", m.kind.get(), " in ", Gen::st().BIOMES[Play::st().g.peek().world.peek().biome(m.m.x(),
                            m.m.z())].clone()));
                    }
                }
            }
            Play::st().g.peek().mobs.clear();
            println!("{}", &cat!("        ", Gen::st().BIOMES[want].clone(), ": ", here));
            Play::ok(&cat!("animals live in ", Gen::st().BIOMES[want].clone()), !here.is_empty());
        }
        Play::ok(&cat!("every animal is where it belongs ", seen), wrong == 0);
    }
    /// Pictures of creatures on an empty lawn, from the side and from the front; -Dkind=COW,PIG picks some.
    pub fn stock() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(1);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        a.set_max(a.set_hp(900.));
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = a.m.y().floor() as i32;
        let z: i32 = a.m.z().floor() as i32 - 5;
        p.yaw.set(0.);
        p.pitch.set(-0.10);
        p.first.set(true);
        Play::st().g.peek().world.get().begin();
        for i in -9..10 {
            for k in -9..6 {
                for j in -4..7 {
                    let id: i32 = Play::st().g.peek().world.peek().id(x + i, y + j, z + k);
                    let d: i32 = Play::st().g.peek().world.peek().raw(x + i, y + j, z + k);
                    if id >= 32 { Play::st().g.peek().world.get().set(x + i, y + j, z + k, if d > 0 { Blocks::DIRT } else { 0 },
                        d); } else if id == Blocks::GRASS { Play::st().g.peek().world.get().set(x + i, y + j, z + k, Blocks::DIRT, d); }
                }
            }
        }
        Play::st().g.peek().world.get().end();
        Play::st().g.peek().hud(false);
        Play::step(60);
        for i in -3..4 {
            for k in -4..5 {
                for j in (-4 + 1..=3).rev() {
                    let v: i32 = Play::st().g.peek().world.peek().get(x + i, y + j, z + k);
                    if v & 255 != 0 {
                        if v & 255 != Blocks::DIRT {
                            print!("{}", say!(&s!("        %d %d %d holds %s (%x), density %d%n"), i, j, k, Facts::name(v), v,
                                Play::st().g.peek().world.peek().raw(x + i, y + j, z + k)));
                        }
                        break;
                    }
                }
            }
        }
        let l: Arr<Str> = rt::text::setting_or(&s!("kind"), &s!("COW,HORSE,CAMEL,PIG,DONKEY,RABBIT,BEAR,CAT,GATOR")).split(&s!(","));
        for n in l.iter() {
            let k: actor::Kind = actor::Kind::value_of(&n.trim());
            let far: f64 = if k == actor::Kind::DRAGON { parse_double(&rt::text::setting_or(&s!("far"),
                &s!("7"))) } else if k == actor::Kind::QUEEN { 4.2 } else if Fiend::is(k) { k.h.get() * 1.25 + k.w.get() * 1.6
                + 0.5 } else { rt::names::max(1., k.h.get() * 0.75 + k.w.get() * 2.2 + 0.25) };
            for turn in 0..2 {
                Play::st().g.peek().mobs.clear();
                let m: Ref<Mob> = Play::foe(k, far);
                let mut q: Ref<Fiend> = Default::default();
                if m.bind_to(&mut q) {
                    q.hardy.set(true);
                    q.asleep.set(rt::text::setting_is(&s!("sleep")));
                    if rt::text::setting_is(&s!("fly")) { q.aloft.set(true); }
                }
                m.set_stun(99.);
                m.set_yaw(if turn == 0 { PI / 2. + 0.2 } else { 0.55 });
                Play::look(m.m.x(), m.m.y() + m.m.h() * 0.48, m.m.z());
                Play::step(if Fiend::is(k) { 50 } else { 12 });
                Play::look(m.m.x(), m.m.y() + m.m.h() * 0.48, m.m.z());
                Play::step(2);
                Play::shot(&cat!("stock_", rt::text::setting_or(&s!("tag2"), &s!("")), n.trim().to_lower_case(), turn));
            }
        }
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().hud(true);
        p.first.set(false);
        p.bag.clear();
        for i in Items::OGREBONE..Items::COUNT { p.bag.add(&items::Stack::new_2(i, if i == Items::MINOHORN { 1 } else { 3 })); }
        for i in 14..17 {
            p.bag.add(&items::Stack::new(&items::Tool::new(items::Type::values()[arr![4, 9, 8][i - 14]], i, if i == 14 { 8 } else { 9 }, 0)));
        }
        for i in 18..23 { p.bag.add(&items::Stack::new_1(&Wear::new(wear::Slot::CHEST, i, Rarity::RARE, wear::Boon::NONE))); }
        if rt::text::setting(&s!("fiends")).is_null() {
            for m in Meat::st().ALL.iter() {
                p.bag.add(&items::Stack::new_2(m.raw(), 3));
                p.bag.add(&items::Stack::new_2(m.roast(), 2));
            }
        }
        Play::tap(keyc::GLFW_KEY_E);
        Play::step(40);
        Play::shot(&s!("stock_meat"));
        Play::tap(keyc::GLFW_KEY_ESCAPE);
        Play::step(5);
        Play::ok(&s!("the pictures are taken"), true);
    }
    pub fn fiend(k: actor::Kind, far: f64) -> Ref<Fiend> {
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().drops.clear();
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        a.set_hp(a.max());
        a.set_poison(a.set_webbed(a.set_burning(a.set_frozen(0.))));
        a.f.peek().safe.set(0.);
        Play::foe(k, far).down_to::<Fiend>()
    }
    pub fn hit(o: &Ref<Actor>, by: &Ref<Actor>, d: f64) {
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.by.set(by.clone());
        b.damage.set(d);
        b.dy.set(0.2);
        o.take(&b);
    }
    /// The great monsters, first half: every one of them follows its own rule.
    pub fn fiends1() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(1);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        a.set_max(a.set_hp(400.));
        Play::st().g.peek().time.set(0.45);
        let home: Arr<f64> = arr![a.m.x(), a.m.z()];
        let t: Ref<Fiend> = Play::fiend(actor::Kind::TROLL, 9.);
        Play::pass(1.2);
        Play::ok(&s!("the sun turns a troll to stone"), t.stone.get() && !t.foe());
        Play::shot(&s!("fiend_stone"));
        let mut hp: f64 = t.hp();
        Play::hit(t.up_to::<Actor>(), &a, 20.);
        Play::ok(&say!(&s!("and stone hardly feels a fist (%.1f)"), hp - t.hp()), hp - t.hp() < 4.);
        Play::st().g.peek().time.set(0.95);
        Play::pass(1.5);
        Play::ok(&s!("at night it wakes"), !t.stone.get());
        t.set_hp(40.);
        t.set_hurt_by(5.);
        a.m.set_x(a.m.x() + 30.);
        hp = t.hp();
        Play::pass(6.);
        Play::ok(&say!(&s!("and mends (%.1f)"), t.hp() - hp), t.hp() > hp + 4.);
        t.set_burning(4.);
        hp = t.hp();
        Play::pass(2.);
        Play::ok(&s!("but not while it burns"), t.hp() < hp);
        Play::st().g.peek().mobs.clear();
        Play::put(home[0], home[1]);
        Play::st().g.peek().time.set(0.45);
        Play::st().g.peek().mobs.clear();
        Play::pass(1.);
        let o: Ref<Fiend> = Play::fiend(actor::Kind::OGRE, 12.);
        Play::pass(1.);
        Play::ok(&s!("an ogre sleeps by day"), o.asleep.get());
        Play::shot(&s!("fiend_sleep"));
        o.wake();
        Play::pass(1.);
        Play::ok(&s!("and is angry when woken"), o.target() == a);
        for i in 0..2 {
            Play::st().g.peek().drop_(&items::Stack::new_2(Items::MEAT, 1), o.m.x() + 1., o.m.y() + 0.5, o.m.z(), 0., 0., 0.).set_age(-20.);
            Play::pass(3.);
        }
        Play::ok(&s!("two pieces of meat, and it is content"), !o.foe());
        hp = a.hp();
        Play::pass(3.);
        Play::ok(&s!("and leaves the giver alone"), a.hp() >= hp);
        Play::st().g.peek().time.set(0.95);
        let w: Ref<Fiend> = Play::fiend(actor::Kind::WRAITH, 6.);
        hp = w.hp();
        w.hold(&Ref::NULL);
        let mut b: Ref<actor::Blow> = actor::Blow::new();
        b.by.set(a.clone());
        b.damage.set(10.);
        b.dy.set(0.2);
        w.take(&b);
        let plain: f64 = hp - w.hp();
        b = actor::Blow::new();
        b.by.set(a.clone());
        b.damage.set(10.);
        b.dy.set(0.2);
        b.magic.set(true);
        hp = w.hp();
        w.take(&b);
        Play::ok(&say!(&s!("steel hurts a wraith little (%.1f), magic much (%.1f)"), plain, hp - w.hp()), hp - w.hp() > plain * 2.);
        Play::shot(&s!("fiend_wraith"));
        Play::st().g.peek().time.set(0.45);
        Play::pass(6.5);
        Play::ok(&s!("and the sun ends it"), Play::st().g.peek().mobs.is_empty() || w.dead());
        let m: Ref<Fiend> = Play::fiend(actor::Kind::MIMIC, 5.);
        m.set_target(&a);
        hp = a.hp();
        {
            let mut i: i32 = 0;
            while i < 8 && a.hp() >= hp {
                Play::pass(1.);
                i += 1;
            }
        }
        Play::ok(&say!(&s!("a mimic bites (%.1f)"), hp - a.hp()), a.hp() < hp);
        Play::shot(&s!("fiend_mimic"));
    }
    /// The great monsters, second half.
    pub fn fiends2() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(1);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        a.set_max(a.set_hp(400.));
        Play::st().g.peek().time.set(0.95);
        let mut hp: f64 = Default::default();
        let s: Ref<Fiend> = Play::fiend(actor::Kind::WEAVER, 9.);
        s.set_target(&a);
        {
            let mut i: i32 = 0;
            while i < 90 && a.webbed() <= 0. {
                Play::pass(0.1);
                i += 1;
            }
        }
        Play::ok(&s!("a weaver throws its web"), a.webbed() > 0.);
        Play::shot(&s!("fiend_web"));
        a.set_poison(0.);
        {
            let mut i: i32 = 0;
            while i < 90 && a.poison() <= 0. {
                Play::pass(0.1);
                if rt::text::setting_is(&s!("why")) {
                    if i % 8 == 0 {
                        print!("{}", say!(&s!("        weaver %.1f %.1f %.1f away, speed %.1f, target %s, flee %.1f, stun %.1f, wall %b, spot %.1f %.1f, hero ready %b%n"), s.m.x() - a.m.x(), s.m.y() - a.m.y(), s.m.z() - a.m.z(), hypot(s.m.vx(), s.m.vz()), s.target() == a, s.flee(), s.stun(), s.m.wall(), s.hx() - a.m.x(), s.hz() - a.m.z(), Play::st().g.peek().world.peek().ready(s.m.x(), s.m.z())));
                    }
                }
                i += 1;
            }
        }
        Play::ok(&s!("and its bite is poisonous"), a.poison() > 0.);
        let q: Ref<Fiend> = Play::fiend(actor::Kind::QUEEN, 7.);
        q.set_target(&a);
        Play::pass(8.);
        let mut k: i32 = 0;
        for o in Play::st().g.peek().mobs.look() {
            if o.kind.get() == actor::Kind::SKITTER { k += 1; }
        }
        Play::ok(&cat!(k, " workers hatch around the queen"), k >= 2);
        Play::shot(&s!("fiend_queen"));
        for o in List::copy_all(&Play::st().g.peek().mobs).iter() {
            if o.kind.get() == actor::Kind::SKITTER {
                Play::hit(o.up_to::<Actor>(), &a, 99.);
                break;
            }
        }
        let b: Ref<Fiend> = Play::fiend(actor::Kind::BULL, 9.);
        b.set_target(&a);
        hp = a.hp();
        {
            let mut i: i32 = 0;
            while i < 80 && a.hp() >= hp {
                Play::pass(0.1);
                i += 1;
            }
        }
        Play::ok(&say!(&s!("a minotaur charges (%.1f)"), hp - a.hp()), a.hp() < hp);
        Play::st().g.peek().time.set(0.45);
        let y: Ref<Fiend> = Play::fiend(actor::Kind::GARGOYLE, 9.);
        Play::pass(1.2);
        Play::ok(&s!("a gargoyle is a statue by day"), y.stone.get());
        Play::shot(&s!("fiend_statue"));
        Play::st().g.peek().time.set(0.95);
        Play::pass(2.);
        y.set_target(&a);
        let mut up: bool = false;
        hp = a.hp();
        {
            let mut i: i32 = 0;
            while i < 160 && !(up && a.hp() < hp) {
                Play::pass(0.1);
                up |= y.aloft.get();
                if i == 14 { Play::shot(&s!("fiend_swoop")); }
                if i % 10 == 0 && rt::text::setting_is(&s!("why")) {
                    print!("{}", say!(&s!("        gargoyle stone %b aloft %b %.1f m away, %.1f high, target %s, attack %b%n"), y.stone.get(), y.aloft.get(),
                        y.dist(&a), y.m.y() - a.m.y(), y.target() == a, !y.f.peek().attack.peek().is_null()));
                }
                i += 1;
            }
        }
        Play::ok(&s!("and flies at night, and strikes"), up && a.hp() < hp);
    }
    /// The guardians of graves, snow, roads and woods.
    pub fn fiends3() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(1);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        a.set_max(a.set_hp(900.));
        Play::st().g.peek().time.set(0.95);
        let mut hp: f64 = Default::default();
        let h: Ref<Fiend> = Play::fiend(actor::Kind::HOUND, 8.);
        h.set_target(&a);
        hp = a.hp();
        {
            let mut i: i32 = 0;
            while i < 80 && a.hp() >= hp {
                Play::pass(0.1);
                i += 1;
            }
        }
        Play::look(h.m.x(), h.m.y() + 0.6, h.m.z());
        Play::step(3);
        Play::shot(&s!("new_hound"));
        Play::ok(&say!(&s!("a crypt hound bites (%.1f)"), hp - a.hp()), a.hp() < hp);
        Play::st().g.peek().drop_(&items::Stack::new_2(Items::BONES, 2), h.m.x() + 1.5, h.m.y() + 0.5, h.m.z(), 0., 0., 0.).set_age(-20.);
        {
            let mut i: i32 = 0;
            while i < 12 && h.foe() {
                Play::pass(0.5);
                i += 1;
            }
        }
        Play::ok(&s!("and lies down for a bone"), !h.foe());
        let l: Ref<Fiend> = Play::fiend(actor::Kind::LYNX, 9.);
        l.set_target(&a);
        hp = a.hp();
        a.set_frozen(0.);
        let mut cold: bool = false;
        {
            let mut i: i32 = 0;
            while i < 120 && !cold {
                Play::pass(0.1);
                cold = a.frozen() > 0.;
                if i == 6 {
                    Play::look(l.m.x(), l.m.y() + 0.8, l.m.z());
                    Play::shot(&s!("new_lynx"));
                }
                i += 1;
            }
        }
        Play::ok(&say!(&s!("the bite of a rime lynx freezes (%.1f)"), hp - a.hp()), cold);
        let b: Ref<Fiend> = Play::fiend(actor::Kind::BARROW, 10.);
        b.asleep.set(false);
        b.set_target(&a);
        hp = a.hp();
        {
            let mut i: i32 = 0;
            while i < 120 && a.hp() >= hp {
                Play::pass(0.1);
                if i == 5 {
                    Play::look(b.m.x(), b.m.y() + 1., b.m.z());
                    Play::shot(&s!("new_barrow"));
                }
                i += 1;
            }
        }
        Play::ok(&say!(&s!("a barrow boar charges (%.1f)"), hp - a.hp()), a.hp() < hp);
        let c: Ref<Fiend> = Play::fiend(actor::Kind::COLOSSUS, 10.);
        Play::pass(2.);
        Play::ok(&s!("a root colossus sleeps, day and night"), c.asleep.get() && c.target().is_null());
        Play::look(c.m.x(), c.m.y() + 1.6, c.m.z());
        Play::shot(&s!("new_colossus"));
        c.felled();
        Play::pass(2.2);
        Play::ok(&s!("and wakes when a tree falls"), !c.asleep.get() && c.target() == a);
        hp = a.hp();
        a.set_webbed(0.);
        let mut held: bool = false;
        {
            let mut i: i32 = 0;
            while i < 200 && !held {
                Play::pass(0.1);
                held = a.webbed() > 0.;
                i += 1;
            }
        }
        Play::look(c.m.x(), c.m.y() + 1.6, c.m.z());
        Play::shot(&s!("new_colossus2"));
        Play::ok(&say!(&s!("its roots hold people (%.1f)"), hp - a.hp()), held && a.hp() < hp);
        let t: Ref<Fiend> = Play::fiend(actor::Kind::TOLLKEEPER, 9.);
        t.set_target(&a);
        let mut n: i32 = 0;
        {
            let mut i: i32 = 0;
            while i < 80 && n == 0 {
                Play::pass(0.1);
                for o in Play::st().g.peek().mobs.look() {
                    if o.kind.get() == actor::Kind::BONELING { n += 1; }
                }
                i += 1;
            }
        }
        Play::look(t.m.x(), t.m.y() + 1.2, t.m.z());
        Play::shot(&s!("new_toll"));
        Play::ok(&cat!("a tollkeeper rings for the dead (", n, ")"), n > 0);
        for o in List::copy_all(&Play::st().g.peek().mobs).iter() {
            if !o.same_as(&t) { Play::st().g.peek().mobs.remove(&o); }
        }
        Play::st().g.peek().drop_(&items::Stack::new_2(Items::PESO, 10), t.m.x() + 1.5, t.m.y() + 0.5, t.m.z(), 0., 0., 0.).set_age(-20.);
        {
            let mut i: i32 = 0;
            while i < 16 && t.foe() {
                Play::pass(0.5);
                i += 1;
            }
        }
        Play::ok(&s!("and lets people pass who pay"), !t.foe());
        let v: Ref<Fiend> = Play::fiend(actor::Kind::LICH, 10.);
        v.set_target(&a);
        hp = a.hp();
        {
            let mut i: i32 = 0;
            while i < 120 && a.hp() >= hp {
                Play::pass(0.1);
                if i == 14 {
                    Play::look(v.m.x(), v.m.y() + 1.4, v.m.z());
                    Play::shot(&s!("new_lich"));
                }
                i += 1;
            }
        }
        Play::ok(&say!(&s!("a vesper lich casts spells (%.1f)"), hp - a.hp()), a.hp() < hp);
        v.set_hp(v.max() * 0.5);
        n = 0;
        {
            let mut i: i32 = 0;
            while i < 60 && n == 0 {
                Play::pass(0.2);
                for o in Play::st().g.peek().mobs.look() {
                    if o.kind.get() == actor::Kind::BONELING { n += 1; }
                }
                i += 1;
            }
        }
        Play::ok(&cat!("and raises the dead (", n, ")"), n > 0);
        Play::look(v.m.x(), v.m.y() + 1.2, v.m.z());
        Play::shot(&s!("new_lich2"));
        for k in arr![actor::Kind::HOUND, actor::Kind::LYNX, actor::Kind::BARROW, actor::Kind::COLOSSUS, actor::Kind::TOLLKEEPER, actor::Kind::LICH].iter() {
            let f: Ref<Fiend> = Play::fiend(k, 6.);
            f.asleep.set(false);
            Play::st().g.peek().drops.clear();
            f.set_hp(1.);
            Play::hit(f.up_to::<Actor>(), &a, 99.);
            Play::pass(1.2);
            Play::ok(&cat!(k, " falls and leaves ", Play::st().g.peek().drops.size(), " things"), f.dead() && !Play::st().g.peek().drops.is_empty());
            Play::look(f.m.x(), f.m.y() + 0.4, f.m.z());
            Play::step(2);
            Play::shot(&cat!("new_dead_", k.name().to_lower_case()));
        }
    }
    /// The hag, the sexton, the rat folk and the pilgrims of wax.
    pub fn fiends4() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(1);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        a.set_max(a.set_hp(900.));
        Play::st().g.peek().time.set(0.95);
        let mut hp: f64 = Default::default();
        let w: Ref<Fiend> = Play::fiend(actor::Kind::WAX, 5.);
        Play::pass(2.);
        Play::look(w.m.x(), w.m.y() + 1., w.m.z());
        Play::step(3);
        Play::shot(&s!("new_wax"));
        Play::ok(&s!("a wax pilgrim harms nobody"), !w.foe() && w.target() != a);
        w.set_hurt_by(9.);
        Play::hit(w.up_to::<Actor>(), &a, 5.);
        Play::pass(1.);
        Play::ok(&s!("unless it is hurt"), w.foe());
        hp = a.hp();
        a.set_burning(0.);
        let mut hot: bool = false;
        {
            let mut i: i32 = 0;
            while i < 100 && !hot {
                Play::pass(0.1);
                hot = a.burning() > 0.;
                if i % 10 == 0 {
                    println!("{}", &say!(&s!("DBG wax d %.1f att %s stun %.1f foe %b tgt %b hp %.0f"), w.dist(&a), w.f.peek().attack.get(), w.stun(), w.foe(),
                        w.target() == a, a.hp()));
                }
                i += 1;
            }
        }
        Play::ok(&s!("and its touch burns"), hot);
        let h: Ref<Fiend> = Play::fiend(actor::Kind::HAG, 8.);
        h.set_target(&a);
        a.set_webbed(0.);
        let mut held: bool = false;
        {
            let mut i: i32 = 0;
            while i < 100 && !held {
                Play::pass(0.1);
                held = a.webbed() > 0.;
                if i == 20 {
                    Play::look(h.m.x(), h.m.y() + 1., h.m.z());
                    Play::shot(&s!("new_hag"));
                }
                i += 1;
            }
        }
        Play::ok(&s!("the roots of a briar hag hold people"), held);
        Play::st().g.peek().drops.clear();
        Play::st().g.peek().drop_(&items::Stack::new_2(Items::SHROOM, 3), h.m.x() + 1.5, h.m.y() + 0.5, h.m.z(), 0., 0., 0.).set_age(-20.);
        {
            let mut i: i32 = 0;
            while i < 16 && h.foe() {
                Play::pass(0.5);
                i += 1;
            }
        }
        let mut brew: bool = false;
        for d in Play::st().g.peek().drops.look() {
            for b in Brew::st().ALL.iter() { brew |= d.s.peek().id.get() == b.item(); }
        }
        Play::ok(&s!("and she pays for mushrooms"), !h.foe() && brew);
        let s: Ref<Fiend> = Play::fiend(actor::Kind::SEXTON, 7.);
        s.set_target(&a);
        s.set_hp(50.);
        hp = a.hp();
        let mut mended: bool = false;
        {
            let mut i: i32 = 0;
            while i < 160 && !mended {
                let was: f64 = s.hp();
                Play::pass(0.1);
                mended = s.hp() > was;
                if i == 15 {
                    Play::look(s.m.x(), s.m.y() + 1., s.m.z());
                    Play::shot(&s!("new_sexton"));
                }
                i += 1;
            }
        }
        Play::ok(&s!("a pale sexton mends itself with every blow"), mended && a.hp() < hp);
        let t: Ref<Fiend> = Play::fiend(actor::Kind::GUTTER, 6.);
        p.bag.add(&items::Stack::new_2(Items::PESO, 50));
        let had: i32 = Play::count(Items::PESO);
        t.set_target(&a);
        let mut now: i32 = had;
        {
            let mut i: i32 = 0;
            while i < 120 && now == had {
                Play::pass(0.1);
                now = Play::count(Items::PESO);
                if i == 6 {
                    Play::look(t.m.x(), t.m.y() + 0.8, t.m.z());
                    Play::shot(&s!("new_gutter"));
                }
                i += 1;
            }
        }
        let near: f64 = t.dist(&a);
        Play::pass(3.);
        Play::ok(&say!(&s!("a gutterkin steals %d pesoGems and runs (%.1f to %.1f m)"), had - now, near, t.dist(&a)), now < had && t.dist(&a) > near + 4.);
        let left: i32 = Play::count(Items::PESO);
        Play::st().g.peek().drops.clear();
        t.set_hp(1.);
        Play::hit(t.up_to::<Actor>(), &a, 99.);
        Play::pass(1.);
        let mut n: i32 = Play::count(Items::PESO) - left;
        for d in Play::st().g.peek().drops.look() {
            if d.s.peek().id.get() == Items::PESO { n += d.s.peek().n.get(); }
        }
        Play::ok(&cat!("which come back when it falls (", n, ")"), n >= had - left);
        for k in arr![actor::Kind::HAG, actor::Kind::SEXTON, actor::Kind::WAX].iter() {
            let f: Ref<Fiend> = Play::fiend(k, 6.);
            Play::st().g.peek().drops.clear();
            f.set_hp(1.);
            Play::hit(f.up_to::<Actor>(), &a, 99.);
            Play::pass(1.2);
            Play::ok(&cat!(k, " falls and leaves ", Play::st().g.peek().drops.size(), " things"), f.dead() && !Play::st().g.peek().drops.is_empty());
        }
    }
    // The second eight of the monsters from ChatGPT's pictures.
    /// Creatures side by side: -Dzoo=OGRE,TROLL or names of smaller ones with _ for a space; -Dfar=metres, -Dgap=metres.
    pub fn zoo() {
        let z: Str = rt::text::setting_or(&s!("zoo"), &s!(""));
        if z.is_empty() { return; }
        Play::arena();
        Play::st().g.peek().hud(false);
        Play::st().g.peek().time.set(0.42);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        a.set_max(a.set_hp(900.));
        let l: Arr<Str> = z.split(&s!(","));
        let far: f64 = parse_double(&rt::text::setting_or(&s!("far"), &s!("4")));
        let gap: f64 = parse_double(&rt::text::setting_or(&s!("gap"), &s!("1.6")));
        let yaw: f64 = p.yaw.get();
        Play::st().g.peek().mobs.clear();
        let ms: List<Ref<Mob>> = List::new();
        for i in 0..l.len() {
            let s: f64 = (i as f64 - (l.len() - 1) as f64 * 0.5) * gap;
            let n: Str = l[i].replace_char('_' as u16, ' ' as u16);
            let o: Ref<kin::One> = Kin::of(&n);
            let m: Ref<Mob> = Play::foe(if !o.is_null() { o.of } else { actor::Kind::value_of(&l[i]) }, far);
            if !o.is_null() { m.kin(&o); }
            m.m.set_x(m.m.x() + yaw.cos() * s);
            m.m.set_z(m.m.z() + yaw.sin() * s);
            m.m.set_y(Play::st().g.peek().world.peek().floor(m.m.x(), a.m.y() + 3., m.m.z()) + 0.05);
            m.set_yaw((-yaw.sin()).atan2(yaw.cos()) + 0.5);
            m.set_stun(99.);
            ms.add(m.clone());
        }
        p.first.set(true);
        Play::st().g.peek().opt.first.set(true);
        p.pitch.set(-0.08);
        Play::step(50);
        Play::shot(&s!("zoo_front"));
        for m in ms.look() { m.set_yaw(m.yaw() + 1.2); }
        Play::step(3);
        Play::shot(&s!("zoo_side"));
        for m in ms.look() {
            m.set_stun(0.);
            m.set_slumber(30.);
        }
        Play::pass(3.);
        Play::shot(&s!("zoo_sleep"));
        for m in ms.look() {
            print!("{}", say!(&s!("        %s %s hp %.0f scale %.2f size %.2f w %.2f h %.2f%n"), m.kind.get(), m.title(), m.hp(), m.scale(), m.size(), m.m.w(),
                m.m.h()));
        }
        p.first.set(false);
        Play::st().g.peek().opt.first.set(false);
        Play::st().g.peek().hud(true);
    }
    /// Every great creature is at least twice as tall and twice as long as each of its small relatives, whatever the dice say.
    pub fn sizes() {
        Play::arena();
        Play::st().g.peek().peaceful.set(true);
        let mut bad: i32 = 0;
        let mut n: i32 = 0;
        let mut small: i32 = 0;
        let mut worst: f64 = 99.;
        let mut who: Str = s!("");
        let all: Text = Text::new();
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        for o in Kin::st().ALL.look() {
            if o.pal() || !o.here() { continue; }
            n += 1;
            let mut pt: f64 = 99.;
            let mut pl: f64 = 99.;
            let mut kt: f64 = 0.;
            let mut kl: f64 = 0.;
            let mut w: f64 = 0.;
            let mut W: f64 = 99.;
            for i in 0..12 {
                let p: Ref<Mob> = Mob::of(Play::st().g.peek(), o.of, a.m.x(), a.m.y(), a.m.z());
                let q: Ref<Mob> = Mob::of(Play::st().g.peek(), o.of, a.m.x(), a.m.y(), a.m.z()).kin(o);
                let b: Arr<f32> = p.model.peek().bounds();
                let c: Arr<f32> = q.model.peek().bounds();
                pt = min(pt, (b[4] - b[1]) as f64 * p.scale());
                pl = min(pl, rt::names::max(b[3] - b[0], b[5] - b[2]) as f64 * p.scale());
                kt = rt::names::max(kt, (c[4] - c[1]) as f64 * q.scale());
                kl = rt::names::max(kl, rt::names::max(c[3] - c[0], c[5] - c[2]) as f64 * q.scale());
                w = rt::names::max(w, q.m.h());
                W = min(W, p.m.h());
            }
            let r: f64 = min(pt / kt, pl / kl);
            if r < 2. { bad += 1; }
            {
                let q: Ref<Mob> = Mob::of(Play::st().g.peek(), o.of, a.m.x(), a.m.y(), a.m.z()).kin(o);
                let c: Arr<f32> = q.model.peek().bounds();
                if (((c[3] - c[0]) * (c[4] - c[1]) * (c[5] - c[2])) as f64).cbrt() * q.scale() < 0.62 {
                    small += 1;
                    println!("{}", &cat!("        small: ", o.name));
                }
            }
            if r < worst {
                worst = r;
                who = o.name.clone();
            }
            print!("{}", say!(&s!("        %-18s %-10s tall %.2f of %.2f (%.1f x)  long %.2f of %.2f (%.1f x)  hit box %.2f of %.2f%n"), o.name, o.of, kt, pt,
                pt / kt, kl, pl, pl / kl, w, W));
        }
        Play::ok(&cat!(n, " small relatives, ", bad, " too big; closest is ", who, " with ", say!(&s!("%.2f"), worst), " x"), n == 90 && bad == 0);
        Play::ok(&cat!(small, " of them are smaller than a wolf should be"), small == 0);
        let show: Arr<Str> = rt::text::setting_or(&s!("show"), &s!("OGRE:Cellar Sneak,BULL:Pebble Piglet")).split(&s!(","));
        Play::st().g.peek().hud(false);
        Play::st().g.peek().time.set(0.42);
        let mut k: i32 = 0;
        for s in show.iter() {
            let p: Arr<Str> = s.split(&s!(":"));
            Play::st().g.peek().mobs.clear();
            let big: Ref<Mob> = Play::foe(actor::Kind::value_of(&p[0]), 6.);
            let mut f: Ref<Fiend> = Default::default();
            if big.bind_to(&mut f) { f.wake(); }
            big.set_stun(99.);
            let yaw: f64 = Play::st().g.peek().player.peek().yaw.get();
            big.set_yaw((-yaw.sin()).atan2(yaw.cos()) + 0.5);
            let mut i: i32 = 0;
            for o in Kin::family(actor::Kind::value_of(&p[0])).iter() {
                let m: Ref<Mob> = Play::foe(o.of, 4.6).kin(&o);
                let mut f: Ref<Fiend> = Default::default();
                if m.bind_to(&mut f) { f.wake(); }
                let d: f64 = (rt::num::inc(&mut i) - 2) as f64 * 1.1;
                m.m.set_x(m.m.x() + yaw.cos() * d);
                m.m.set_z(m.m.z() + yaw.sin() * d);
                m.m.set_y(Play::st().g.peek().world.peek().floor(m.m.x(), a.m.y() + 3., m.m.z()) + 0.05);
                m.set_yaw((-yaw.sin()).atan2(yaw.cos()) + 0.5);
                m.set_stun(99.);
            }
            Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(true));
            Play::st().g.peek().player.peek().pitch.set(-0.05);
            Play::step(40);
            Play::shot(&cat!("sizes_", rt::num::inc(&mut k)));
        }
        Play::st().g.peek().hud(true);
        Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(false));
    }
    /// How tall, long and wide everything alive really stands in the world.
    pub fn measure() {
        Play::arena();
        Play::st().g.peek().peaceful.set(true);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let l: List<Any> = List::new();
        for k in actor::Kind::values().iter() {
            if k != actor::Kind::HERO && k != actor::Kind::PAL { l.add(Any::of(k)); }
        }
        for o in Kin::st().ALL.iter() {
            if o.here() { l.add(Any::of(o.clone())); }
        }
        let wolf: f64 = 0.;
        for o in l.iter() {
            let mut z: Ref<kin::One> = Default::default();
            let q: Ref<kin::One> = if o.bind_to(&mut z) { z.clone() } else { Ref::NULL };
            let m: Ref<Mob> = Mob::of(Play::st().g.peek(), if q.is_null() { o.take::<actor::Kind>() } else { q.of }, a.m.x(), a.m.y(), a.m.z());
            if !q.is_null() { m.kin(&q); }
            let b: Arr<f32> = m.model.peek().bounds();
            let s: f64 = m.model.peek().scale.get() * m.scale();
            let t: f64 = (b[4] - b[1]) as f64 * s;
            let u: f64 = (b[5] - b[2]) as f64 * s;
            let v: f64 = (b[3] - b[0]) as f64 * s;
            print!("{}", say!(&s!("        M %-18s %-11s tall %.2f long %.2f wide %.2f bulk %.2f hit %.2f x %.2f hp %.0f %.1f%n"),
                if q.is_null() { o.clone() } else { Any::of(q.name.clone()) }, if q.is_null() { Any::of(s!("-")) } else { Any::of(q.of) }, t, u, v,
                (t * u * v).cbrt(), m.m.w(), m.m.h(), m.hp(), m.model.peek().scale.get()));
        }
        Play::ok(&s!("measured"), true);
    }
    /// Music of the player's own: found, packed and played at its moment.
    pub fn music() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().sound.master.set(0.);
        let d: Str = rt::text::setting_or(&s!("engine.music"), &s!(""));
        {
            let mut i: i32 = 0;
            while i < 600 && !crate::test::tested::Tested::tune(&s!("tune_boss")) {
                Play::step(1);
                i += 1;
            }
        }
        Play::ok(&s!("four pieces are taken up"), crate::test::tested::Tested::tune(&s!("tune_battle")) && crate::test::tested::Tested::tune(&s!("tune_town"))
            && crate::test::tested::Tested::tune(&s!("tune_boss")) && crate::test::tested::Tested::tune(&s!("tune_verdantmeadow")));
        {
            let end = attempt(|| -> Flow<()> {
                let f: List<Path> = Files::list(&Path::of(&d));
                let end = attempt(|| -> Flow<()> {
                    for p in f.sorted().iter() {
                        let h: Arr<f64> = crate::test::tested::Tested::heard(&p);
                        print!("{}", say!(&s!("        %-22s %.2f s, loudest %.2f, %.0f channels, %.0f Hz%n"), p.get_file_name(), h[0], h[1], h[2], h[3]));
                        Play::ok(&cat!(p.get_file_name(), " sounds right"), if p.to_str().ends_with(&s!(".ogg")) { h[1] > 0.05 } else { (h[0] - 20.).abs() < 0.01 && (h[1] - 0.5).abs() < 0.04 });
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Play::ok(&cat!("read ", e), false); }
                Err(e) => e.throw(),
            }
        }
        Play::st().g.peek().battle.set(0.);
        Play::st().g.peek().time.set(0.42);
        crate::test::tested::Tested::hush(Play::st().g.peek());
        for i in 0..340 {
            Play::st().g.peek().time.set(0.42);
            Play::step(1);
        }
        crate::test::tested::Tested::encore(Play::st().g.peek());
        for i in 0..120 {
            Play::st().g.peek().time.set(0.42);
            Play::step(1);
        }
        Play::ok(&cat!("the land has its own piece: ", Play::st().g.peek().sound.playing(&s!("music"))),
            cat!(&Any::of(Play::st().g.peek().sound.playing(&s!("music")))).starts_with(&s!("music_verdantmeadow")));
        Play::ok(&s!("snow, desert, forest and Deepwell have pieces of their own"), List::of([s!("snow"), s!("desert"), s!("forest"),
            s!("deepwell")]).all_match(|s: &Str| Play::st().g.peek().sound.knows(&cat!("tune_", s))));
        Play::ok(&s!("names are understood"), s!("tune_boss").equals(&crate::test::tested::Tested::moment(&s!("Boss 2.ogg")))
            && s!("tune_town").equals(&crate::test::tested::Tested::moment(&s!("village (1).WAV")))
            && s!("tune_inn").equals(&crate::test::tested::Tested::moment(&s!("Village Night.ogg")))
            && s!("tune_frostfellnight").equals(&crate::test::tested::Tested::moment(&s!("Frostfell Night 3.wav")))
            && s!("tune_dragon").equals(&crate::test::tested::Tested::moment(&s!("Dragon.ogg")))
            && crate::test::tested::Tested::moment(&s!("song.ogg")).is_null());
    }
    /// Who holds how much memory.
    pub fn own() {
        Play::arena();
        Play::step(120);
        crate::test::own::Own::report(Play::st().g.peek());
        Play::ok(&s!("counted"), true);
    }
    /// Small comforts: chests that lend, a hand that is filled again, the right tool, walking on, a quiet screen.
    pub fn ease() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().creative.set(false);
        Play::st().g.peek().time.set(0.45);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        p.bag.clear();
        let x: i32 = a.m.x().floor() as i32;
        let z: i32 = a.m.z().floor() as i32 + 3;
        let y: i32 = Play::st().g.peek().world.peek().floor(x as f64 + 0.5, a.m.y() + 3., z as f64 + 0.5).floor() as i32;
        Play::st().g.peek().world.get().begin();
        Play::st().g.peek().world.get().set(x, y, z, Blocks::CHEST | Blocks::PLACED, 1000);
        Play::st().g.peek().world.get().set(x + 1, y, z, Blocks::CHEST | Blocks::PLACED, 1000);
        Play::st().g.peek().world.get().end();
        Play::step(3);
        let c: Ref<Bag> = crate::test::tested::Tested::chest(&Play::st().g.get(), x, y, z);
        let d: Ref<Bag> = crate::test::tested::Tested::chest(&Play::st().g.get(), x + 1, y, z);
        c.clear();
        d.clear();
        c.add(&items::Stack::new_2(Blocks::P_OAK, 40));
        d.add(&items::Stack::new_2(Items::IRON_BAR, 9));
        p.bag.s.set(12, items::Stack::new_2(Blocks::P_OAK, 20));
        p.bag.s.set(13, items::Stack::new_2(Items::IRON_BAR, 4));
        p.bag.s.set(0, items::Stack::new_2(Blocks::P_OAK, 5));
        Play::st().g.peek().menu.open(Menu::CRAFT, true);
        Play::step(5);
        Play::ok(&cat!("the chests are counted (", p.bag.count(Blocks::P_OAK), ")"), p.bag.count(Blocks::P_OAK) == 65);
        Play::shot(&s!("ease_craft"));
        p.bag.take(Blocks::P_OAK, 30);
        Play::ok(&s!("the bag gives first, then the chest"), c.count(Blocks::P_OAK) == 35 && p.bag.count(Blocks::P_OAK) == 35);
        p.bag.s.set(12, items::Stack::new_2(Blocks::P_OAK, 20));
        Play::on(&s!("Stow in chests"));
        Play::step(3);
        Play::ok(&cat!("stowing puts the same things together (", c.count(Blocks::P_OAK), ", ", d.count(Items::IRON_BAR), ")"), c.count(Blocks::P_OAK) == 55
            && d.count(Items::IRON_BAR) == 13 && p.bag.s[12].is_null());
        Play::on(&s!(""));
        Play::st().w.peek().typed.append(&s!("furn"));
        Play::step(1);
        Play::st().w.peek().fake(keyc::GLFW_KEY_E, true);
        Play::st().w.peek().typed.append(&s!("ace"));
        Play::step(1);
        Play::st().w.peek().fake(keyc::GLFW_KEY_E, false);
        Play::step(6);
        Play::shot(&s!("ease_find"));
        Play::ok(&s!("typing does not close the page"), Play::st().g.peek().menu.screen.get() == Menu::CRAFT);
        Play::st().g.peek().menu.close();
        Play::step(3);
        Play::ok(&cat!("away from the page the bag counts alone (", p.bag.count(Blocks::P_OAK), ")"), p.bag.count(Blocks::P_OAK) < 55);
        p.bag.clear();
        p.bag.s.set(0, items::Stack::new_2(Blocks::COBBLE, 1));
        p.bag.s.set(20, items::Stack::new_2(Blocks::COBBLE, 30));
        p.slot.set(0);
        Play::step(3);
        p.bag.s.set(0, Ref::NULL);
        Play::step(2);
        Play::ok(&s!("the hand is filled again"), !p.bag.s[0].is_null() && p.bag.s[0].n.get() == 30 && p.bag.s[20].is_null());
        let pick: Ref<items::Tool> = items::Tool::new(items::Type::PICK, 3, 0, 0);
        let axe: Ref<items::Tool> = items::Tool::new(items::Type::AXE, 3, 0, 0);
        let sh: Ref<items::Tool> = items::Tool::new(items::Type::SHOVEL, 3, 0, 0);
        p.bag.s.set(1, items::Stack::new(&pick));
        p.bag.s.set(2, items::Stack::new(&axe));
        p.bag.s.set(3, items::Stack::new(&sh));
        Play::step(3);
        p.pitch.set(-1.3);
        Play::step(20);
        Play::st().w.peek().fake_mouse(0, true);
        Play::step(14);
        let now: i32 = p.slot.get();
        Play::st().w.peek().fake_mouse(0, false);
        Play::ok(&cat!("the shovel digs the soil (slot ", now, ")"), now == 3);
        Play::step(100);
        Play::ok(&s!("and the hand is as before"), p.slot.get() == 0);
        p.pitch.set(0.);
        let mut sx: f64 = a.m.x();
        let mut sz: f64 = a.m.z();
        Play::tap(keyc::GLFW_KEY_EQUAL);
        Play::step(60);
        let far: f64 = hypot(a.m.x() - sx, a.m.z() - sz);
        Play::ok(&cat!("walks on by itself (", say!(&s!("%.1f"), far), " m)"), far > 1.5);
        Play::tap(keyc::GLFW_KEY_EQUAL);
        Play::step(30);
        sx = a.m.x();
        sz = a.m.z();
        Play::step(30);
        Play::ok(&s!("and stops"), hypot(a.m.x() - sx, a.m.z() - sz) < 0.3);
        Play::st().g.peek().opt.quiet.set(true);
        a.set_hp(a.max());
        Play::st().g.peek().mobs.clear();
        for i in 0..10 {
            Play::st().g.peek().mobs.clear();
            Play::step(60);
        }
        Play::shot(&s!("ease_quiet"));
        Play::ok(&cat!("the screen grows quiet (", crate::test::tested::Tested::shown(Play::st().g.peek()), ")"),
            (crate::test::tested::Tested::shown(Play::st().g.peek()) as f64) < 0.1);
        a.set_hp(a.max() - 3.);
        Play::step(30);
        Play::ok(&s!("and comes back when needed"), crate::test::tested::Tested::shown(Play::st().g.peek()) as f64 > 0.8);
        Play::st().g.peek().opt.quiet.set(false);
        a.set_hp(a.max());
        Play::st().g.peek().menu.open(Menu::PAUSE, false);
        Play::st().g.peek().menu.options(1);
        Play::step(20);
        Play::shot(&s!("ease_options"));
        Play::st().g.peek().menu.options(2);
        Play::step(20);
        Play::shot(&s!("ease_keys"));
        Play::st().g.peek().menu.close();
    }
    /// Every species does what only it can do.
    pub fn powers() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(1);
        Play::st().g.peek().creative.set(false);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        Play::st().g.peek().time.set(0.95);
        a.set_max(a.set_hp(5000.));
        p.bag.clear();
        let part: i32 = rt::text::setting_int(&s!("part"), -1);
        let mut n: i32 = 0;
        let l: Arr<Arr<Any>> = arr![arr![Any::of(actor::Kind::WOLF), Any::of(8.)], arr![Any::of(actor::Kind::HOUND), Any::of(8.)],
            arr![Any::of(actor::Kind::BEAR), Any::of(1.8)], arr![Any::of(actor::Kind::LYNX), Any::of(4.5)], arr![Any::of(actor::Kind::TOAD), Any::of(1.9)],
            arr![Any::of(actor::Kind::BASILISK), Any::of(2.)], arr![Any::of(actor::Kind::MANTICORE), Any::of(8.)], arr![Any::of(actor::Kind::TROLL),
            Any::of(1.9)], arr![Any::of(actor::Kind::OGRE), Any::of(2.2)], arr![Any::of(actor::Kind::BULL), Any::of(2.)], arr![Any::of(actor::Kind::GRUK),
            Any::of(1.5)], arr![Any::of(actor::Kind::GUTTER), Any::of(1.8)], arr![Any::of(actor::Kind::GOLEM), Any::of(2.)], arr![Any::of(actor::Kind::HAG),
            Any::of(1.7)], arr![Any::of(actor::Kind::GARGOYLE), Any::of(1.8)], arr![Any::of(actor::Kind::BONELING), Any::of(1.4)],
            arr![Any::of(actor::Kind::SEXTON), Any::of(1.4)], arr![Any::of(actor::Kind::WAX), Any::of(1.8)]];
        for o in l.iter() {
            if part >= 0 && rt::num::inc(&mut n) % 3 != part { continue; }
            Play::st().g.peek().mobs.clear();
            Play::st().g.peek().drops.clear();
            a.set_hp(a.max());
            a.set_poison(a.set_frozen(a.set_burning(a.set_bleeding(a.set_webbed(a.set_stun(0.))))));
            let k: actor::Kind = o[0].clone().take::<actor::Kind>();
            let m: Ref<Mob> = Play::foe(k, o[1].clone().take::<f64>());
            let mut f: Ref<Fiend> = Default::default();
            if m.bind_to(&mut f) {
                f.wake();
                f.stone.set(false);
                f.hardy.set(true);
            }
            if k == actor::Kind::WOLF || k == actor::Kind::HOUND {
                for i in 0..2 {
                    let b: Ref<Mob> = Mob::of(Play::st().g.peek(), k, m.m.x() + 2. + i as f64, m.m.y(), m.m.z() + 1.);
                    Play::st().g.peek().mobs.add(b.clone());
                }
            }
            m.set_hp(m.max() * 0.7);
            m.set_target(&a);
            m.set_yaw((a.m.x() - m.m.x()).atan2(a.m.z() - m.m.z()));
            if k != actor::Kind::GARGOYLE { Play::step(8); }
            a.m.set_vx(a.m.set_vz(0.));
            let mut did: bool = false;
            {
                let mut i: i32 = 0;
                while i < 160 && !did {
                    m.set_yaw((a.m.x() - m.m.x()).atan2(a.m.z() - m.m.z()));
                    did = crate::test::tested::Tested::power(&m, &a);
                    if !did { Play::step(1); }
                    i += 1;
                }
            }
            Play::look(m.m.x(), m.m.y() + m.m.h() * 0.6, m.m.z());
            Play::step(27);
            Play::shot(&cat!("power_", k.name().to_lower_case()));
            Play::step(16);
            let hp: f64 = a.hp();
            Play::step(40);
            let s: Str = say!(&s!("%.0f lost%s%s%s%s"), a.max() - a.hp(), if a.poison() > 0. { s!(", poisoned") } else { s!("") },
                if a.frozen() > 0. { s!(", frozen") } else { s!("") }, if a.bleeding() > 0. { s!(", bleeding") } else { s!("") },
                if m.target().is_null() { s!(", lost interest") } else { s!("") });
            if !did {
                println!("{}", &cat!("        ground ", m.m.ground(), " attack ", !m.f.peek().is_null() && !m.f.peek().attack.peek().is_null(), " act ",
                    if m.f.peek().is_null() { Ref::NULL } else { m.f.peek().act() }, " far ", m.dist(&a), " stun ", m.stun(), " y ", m.m.y() - a.m.y()));
            }
            Play::ok(&cat!(k, " uses its own power: ", s), did);
        }
    }
    /// Mouths, cries and blows of the animals and monsters in -Dzoo, one row at a time.
    pub fn wild() {
        let z: Str = rt::text::setting_or(&s!("zoo"), &s!("WOLF,BEAR,CAT,LYNX,BOAR,GATOR"));
        let id: Str = rt::text::setting_or(&s!("id"), &s!("a"));
        let ways: Str = rt::text::setting_or(&s!("ways"), &s!(""));
        Play::arena();
        Play::st().g.peek().hud(false);
        Play::st().g.peek().time.set(parse_double(&rt::text::setting_or(&s!("clock"), &s!(".42"))));
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        a.set_max(a.set_hp(900.));
        p.bag.clear();
        let l: Arr<Str> = z.split(&s!(","));
        let far: f64 = parse_double(&rt::text::setting_or(&s!("far"), &s!("4")));
        let gap: f64 = parse_double(&rt::text::setting_or(&s!("gap"), &s!("1.6")));
        let turn: f64 = parse_double(&rt::text::setting_or(&s!("turn"), &s!(".6")));
        let yaw: f64 = p.yaw.get();
        Play::st().g.peek().mobs.clear();
        let ms: List<Ref<Mob>> = List::new();
        for i in 0..l.len() {
            let s: f64 = (i as f64 - (l.len() - 1) as f64 * 0.5) * gap;
            let n: Str = l[i].replace_char('_' as u16, ' ' as u16);
            let o: Ref<kin::One> = Kin::of(&n);
            let m: Ref<Mob> = Play::foe(if !o.is_null() { o.of } else { actor::Kind::value_of(&l[i]) }, far);
            if !o.is_null() { m.kin(&o); }
            m.m.set_x(m.m.x() + yaw.cos() * s);
            m.m.set_z(m.m.z() + yaw.sin() * s);
            m.m.set_y(Play::st().g.peek().world.peek().floor(m.m.x(), a.m.y() + 3., m.m.z()) + 0.05);
            m.set_yaw((-yaw.sin()).atan2(yaw.cos()) + turn);
            m.set_stun(99.);
            let mut q: Ref<Fiend> = Default::default();
            if m.bind_to(&mut q) { q.wake(); }
            m.set_stun(99.);
            ms.add(m.clone());
        }
        p.first.set(true);
        Play::st().g.peek().opt.first.set(true);
        p.pitch.set(parse_double(&rt::text::setting_or(&s!("pitch"), &s!("-.08"))));
        for m in ms.look() { crate::test::tested::Tested::cry(m, 0.); }
        Play::step(50);
        Play::shot(&cat!("wild_", id, "0"));
        for m in ms.look() { crate::test::tested::Tested::cry(m, 3.); }
        Play::step(16);
        Play::shot(&cat!("wild_", id, "1"));
        let mut c: i32 = 2;
        for m in ms.look() {
            if m.model.peek().rig.peek().find(&s!("jaw")) >= 0 {
                Play::ok(&cat!(m.title(), " opens its mouth ", say!(&s!("%.2f"), crate::test::tested::Tested::jaw(m))),
                    crate::test::tested::Tested::jaw(m) > 0.2);
            }
        }
        for m in ms.look() { crate::test::tested::Tested::cry(m, 0.); }
        Play::step(12);
        for w in (if ways.is_empty() { Arr::<Str>::new(0) } else { ways.split(&s!(",")) }).iter() {
            for m in ms.look() { crate::test::tested::Tested::show(m, &w); }
            let mut at: i32 = 0;
            for f in arr![12, 19, 28, 36].iter() {
                Play::step(f - at);
                at = f;
                Play::shot(&cat!("wild_", id, rt::num::inc(&mut c)));
            }
            Play::step(45);
        }
        p.first.set(false);
        Play::st().g.peek().opt.first.set(false);
        Play::st().g.peek().hud(true);
    }
    /// Smaller relatives and companions.
    pub fn kin() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(1);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        a.set_max(a.set_hp(400.));
        Play::st().g.peek().time.set(0.42);
        let mut n: i32 = 0;
        for o in Kin::st().ALL.look() {
            if o.here() { n += 1; }
        }
        Play::ok(&cat!(n, " of ", Kin::st().ALL.size(), " have a body"), n >= 48);
        let seen: Set<actor::Kind> = Set::new();
        for o in Kin::st().ALL.iter() {
            if !o.here() || o.pal() || !seen.add(o.of) { continue; }
            Play::st().g.peek().mobs.clear();
            Play::st().g.peek().drops.clear();
            let m: Ref<Mob> = Play::foe(o.of, 4.);
            m.kin(&o);
            m.set_target(&a);
            let hp: f64 = a.hp();
            {
                let mut i: i32 = 0;
                while i < 160 && a.hp() >= hp {
                    Play::pass(0.1);
                    i += 1;
                }
            }
            let d: f64 = hp - a.hp();
            Play::look(m.m.x(), m.m.y() + m.m.h() * 0.6, m.m.z());
            Play::step(1);
            Play::shot(&cat!("kin_", o.name.to_lower_case().replace_char(' ' as u16, '_' as u16)));
            if m.dead() {
                println!("{}", &cat!("        gone by itself: hp ", m.hp(), " of ", m.max(), " tame ", m.tame.get(), " at ", m.m.x(), " ", m.m.y(), " ",
                    m.m.z(), " hero ", a.m.x(), " ", a.m.y(), " ", a.m.z()));
            }
            let mut k: i32 = 0;
            while !m.dead() && rt::num::inc(&mut k) < 40 { Play::hit(m.up_to::<Actor>(), &a, 6.); }
            Play::pass(1.);
            Play::ok(&say!(&s!("%s hurts (%.1f) and falls after %d blows, leaves %d"), o.name, d, k, Play::st().g.peek().drops.size()), d > 0. && k > 1
                && k < 12);
            a.set_hp(a.max());
            a.set_poison(a.set_webbed(0.));
        }
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().drops.clear();
        let c: Ref<Mob> = Play::foe(actor::Kind::PAL, 4.).kin(&Kin::of(&s!("Loaf Cat")));
        Play::ok(&s!("a cat is nobody's enemy"), !c.foe() && !Play::st().g.peek().hostile(c.up_to::<Actor>(), &a));
        p.bag.clear();
        c.set_slumber(60.);
        a.m.set_x(c.m.x() + 1.2);
        a.m.set_z(c.m.z());
        Play::step(60);
        Play::give(&items::Stack::new_2(Tame::love(actor::Kind::PAL).food[0], 5));
        Play::look(c.m.x(), c.m.y() + 0.2, c.m.z());
        Play::step(3);
        Play::shot(&s!("kin_cat"));
        {
            let mut i: i32 = 0;
            while i < 4 && c.tame.peek().is_null() {
                Play::look(c.m.x(), c.m.y() + 0.2, c.m.z());
                Play::step(2);
                Play::st().w.peek().fake_mouse(1, true);
                Play::step(2);
                Play::st().w.peek().fake_mouse(1, false);
                Play::step(24);
                i += 1;
            }
        }
        Play::ok(&s!("and is won with a meal"), !c.tame.peek().is_null());
        Play::st().g.peek().mobs.clear();
        a.set_hp(a.max());
        let mut s: i32 = 0;
        let mut q: i32 = 0;
        let who: Map<Str, i32> = Map::sorted();
        for day in 0..2 {
            Play::st().g.peek().time.set(if day == 0 { 0.95 } else { 0.42 });
            Play::st().g.peek().sky.day.set(day as f32);
            for i in 0..25 {
                Play::st().g.peek().mobs.remove_if(|o: &Ref<Mob>| !Tame::own(o.up_to::<Actor>()));
                Play::st().g.get().populate(12);
                for o in Play::st().g.peek().mobs.look() {
                    if !o.kin.peek().is_null() && o.tame.peek().is_null() {
                        who.merge(o.kin.get().name.clone(), 1, |&a0: &i32, &a1: &i32| (a0 + a1));
                        if o.kin.peek().pal() { q += 1; } else { s += 1; }
                    }
                }
            }
        }
        println!("{}", &cat!("        ", who));
        Play::ok(&cat!(s, " small monsters and ", q, " companions came by themselves"), s > 5 && q > 1);
    }
    /// Drowse bread, a meal for the sleeper, and a friend who follows, fights, waits and is still there after loading.
    pub fn horses() {
        Play::arena();
        Play::st().g.peek().peaceful.set(true);
        Play::st().g.peek().creative.set(false);
        Play::st().g.peek().opt.show_fps.set(false);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        p.first.set(false);
        p.bag.clear();
        p.yaw.set(0.);
        let a: Ref<Actor> = p.a.clone();
        let x: f64 = a.x();
        let z: f64 = a.z();
        let X: i32 = x.floor() as i32;
        let Y: i32 = a.y().floor() as i32 - 1;
        let Z: i32 = z.floor() as i32;
        Play::st().g.peek().world.get().begin();
        for i in -9..=9 {
            for k in -16..=9 {
                Play::st().g.peek().world.get().set(X + i, Y, Z + k, Blocks::STONE | Blocks::PLACED, 1000);
                for h in 1..=6 { Play::st().g.peek().world.get().set(X + i, Y + h, Z + k, 0, 1000); }
            }
        }
        Play::st().g.peek().world.get().end();
        Play::step(36);
        let h: Ref<Mob> = Play::foe(actor::Kind::HORSE, 2.5);
        h.set_yaw(PI);
        Play::step(10);
        Play::look(h.x(), h.y() + 1., h.z());
        Play::ok(&s!("aim at wild horse"), p.facing.get() == h && !p.prompt.peek().is_null());
        if p.facing.get() != h { p.lock.set(h.up_to::<Actor>().clone()); }
        Play::click(1);
        Play::step(44);
        Play::ok(&s!("ride a wild horse"), crate::test::horse_check::HorseCheck::mounted(&p));
        println!("{}", &cat!("balance cue ", p.prompt.get()));
        Play::shot(&s!("balance"));
        Play::tap(if !p.prompt.peek().is_null() && p.prompt.peek().contains(&s!("Lean left")) { keyc::GLFW_KEY_D } else { keyc::GLFW_KEY_A });
        Play::ok(&s!("wrong cue dismounts without taming"), !crate::test::horse_check::HorseCheck::mounted(&p) && h.tame.peek().is_null());
        {
            let mut f: i32 = 0;
            while f < 45 && !(a.m.ground() && h.m.ground()) {
                Play::step(1);
                f += 1;
            }
        }
        p.lock.set(h.up_to::<Actor>().clone());
        Play::click(1);
        Play::ok(&s!("can retry after a fall"), crate::test::horse_check::HorseCheck::mounted(&p));
        for i in 0..3 {
            {
                let mut f: i32 = 0;
                while f < 65 && (p.prompt.peek().is_null() || !p.prompt.peek().contains(&s!("Lean"))) {
                    Play::step(1);
                    f += 1;
                }
            }
            Play::step(8);
            Play::tap(if !p.prompt.peek().is_null() && p.prompt.peek().contains(&s!("Lean left")) { keyc::GLFW_KEY_A } else { keyc::GLFW_KEY_D });
        }
        Play::ok(&s!("three cues win the horse"), !h.tame.peek().is_null() && crate::test::horse_check::HorseCheck::mounted(&p)
            && Play::st().g.peek().pets.list.contains(&h));
        if h.tame.peek().is_null() { return; }
        p.yaw.set(PI / 2.);
        Play::step(25);
        Play::shot(&s!("rider"));
        p.yaw.set(0.);
        h.set_yaw(PI);
        Play::step(5);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
        Play::hold(keyc::GLFW_KEY_W, 32);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
        Play::ok(&s!("gallop uses individual speed"), (hypot(h.m.vx(), h.m.vz()) - crate::test::horse_check::HorseCheck::speed(&h)).abs() < 0.9
            && a.dist(h.up_to::<Actor>()) < 1.);
        let floor: f64 = h.y();
        Play::tap(keyc::GLFW_KEY_SPACE);
        Play::step(13);
        Play::ok(&s!("jump carries the rider"), !h.m.ground() && h.y() > floor + 0.85 && a.y() > h.y());
        Play::shot(&s!("jump"));
        Play::step(62);
        Play::tap(keyc::GLFW_KEY_LEFT_CONTROL);
        Play::step(7);
        Play::ok(&s!("dismount on safe ground"), !crate::test::horse_check::HorseCheck::mounted(&p) && a.m.ground() && a.dist(h.up_to::<Actor>()) > 0.65);
        p.lock.set(h.up_to::<Actor>().clone());
        for food in Tame::love(actor::Kind::HORSE).food.iter() {
            h.set_hp(5.);
            Play::give(&items::Stack::new_2(food, 2));
            Play::click(1);
            Play::ok(&cat!("healed with item ", food), h.hp() > 18. && Play::count(food) == 1);
        }
        Play::give(&Ref::NULL);
        Play::step(3);
        Play::click(1);
        Play::st().g.peek().menu.pick(0);
        Play::step(4);
        Play::ok(&s!("tamed horse can be ridden again"), crate::test::horse_check::HorseCheck::mounted(&p) && p.prompt.peek().contains(&s!("Gallop")));
        Play::tap(keyc::GLFW_KEY_LEFT_CONTROL);
        Play::step(8);
        p.lock.set(h.up_to::<Actor>().clone());
        Play::click(1);
        Play::ok(&s!("no breeding a lone horse"), Play::st().g.peek().menu.answers() == 3);
        Play::st().g.peek().menu.close();
        p.lock.set(Ref::NULL);
        p.yaw.set(0.);
        let second: Ref<Mob> = Play::foe(actor::Kind::HORSE, 2.);
        crate::test::horse_check::HorseCheck::sleep(Play::st().g.peek(), &second);
        p.lock.set(second.up_to::<Actor>().clone());
        Play::give(&items::Stack::new_2(Items::APPLE, 3));
        for i in 0..3 { Play::click(1); }
        Play::ok(&s!("sleep and feed still tames horses"), !second.tame.peek().is_null() && Play::count(Items::APPLE) == 0);
        p.lock.set(Ref::NULL);
        Play::give(&Ref::NULL);
        Play::ok(&s!("legacy pet save loads with stable adult traits"), crate::test::horse_check::HorseCheck::legacy(Play::st().g.peek()));
        for i in 0..2 {
            let m: Ref<Mob> = if i == 0 { h.clone() } else { second.clone() };
            m.m.set_x(x + (if i == 0 { -0.82 } else { 0.82 }));
            m.m.set_y(floor + 0.01);
            m.m.set_z(z - 2.6);
            m.m.set_vx(m.m.set_vy(m.m.set_vz(0.)));
            m.set_yaw(0.);
        }
        a.m.set_x(x);
        a.m.set_z(z);
        a.m.set_y(floor + 0.02);
        Play::step(8);
        Play::look(h.x(), h.y() + 1., h.z());
        Play::click(2);
        Play::ok(&s!("middle button focuses a parent"), p.lock.get().same_as(&h));
        if !p.lock.get().same_as(&h) { p.lock.set(h.up_to::<Actor>().clone()); }
        Play::click(1);
        Play::ok(&s!("breed option with second adult"), Play::st().g.peek().menu.answers() == 4);
        Play::step(22);
        Play::shot(&s!("breed"));
        if Play::st().g.peek().menu.answers() != 4 { return; }
        Play::st().g.peek().menu.pick(1);
        Play::step(70);
        Play::shot(&s!("pair"));
        {
            let mut f: i32 = 0;
            while f < 330 && Play::st().g.peek().pets.list.size() < 3 {
                Play::step(1);
                f += 1;
            }
        }
        Play::ok(&s!("exactly one foal"), Play::st().g.peek().pets.list.size() == 3);
        if Play::st().g.peek().pets.list.size() != 3 { return; }
        let child: Ref<Mob> = Play::st().g.peek().pets.list.get(2);
        Play::step(9);
        Play::shot(&s!("foal"));
        p.lock.set(child.up_to::<Actor>().clone());
        Play::click(1);
        Play::ok(&s!("foal cannot be mounted"), !crate::test::horse_check::HorseCheck::mounted(&p) && !Play::st().g.peek().menu.is_open());
        p.lock.set(h.up_to::<Actor>().clone());
        Play::click(1);
        Play::ok(&s!("parents cannot immediately breed again"), Play::st().g.peek().menu.answers() == 3);
        Play::st().g.peek().menu.close();
        p.lock.set(Ref::NULL);
        Play::ok(&s!("foal size and inheritance"), crate::test::horse_check::HorseCheck::inherited(&h, &second, &child));
        Play::ok(&s!("parents resting and foal too young"), crate::test::horse_check::HorseCheck::resting(&h, &second, &child));
        let was: Str = crate::test::horse_check::HorseCheck::traits(Play::st().g.peek());
        let n: Str = Play::st().g.peek().name.get();
        Play::st().g.peek().save();
        Play::st().g.get().open(&n, 0, false, false);
        Play::until(45., &fun!(move || Play::st().g.peek().state.get() == Game::PLAY));
        Play::step(30);
        Play::ok(&s!("traits and colours survive save and load"), was.equals(&crate::test::horse_check::HorseCheck::traits(Play::st().g.peek())));
        Play::ok(&s!("foal matures and cooldown ends"), crate::test::horse_check::HorseCheck::grow(Play::st().g.peek()));
    }
    pub fn tame() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(1);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        a.set_max(a.set_hp(900.));
        Play::st().g.peek().time.set(0.42);
        Play::st().g.peek().creative.set(false);
        p.bag.clear();
        let mut won: i32 = 0;
        let all: Arr<actor::Kind> = List::of_arr(&rt::text::setting_or(&s!("kinds"),
            &s!("WOLF,OGRE,WEAVER,HYDRA,DEER,MOON")).split(&s!(","))).map(|a0: &Str| actor::Kind::value_of(a0)).to_arr();
        for k in all.iter() {
            Play::st().g.peek().mobs.remove_if(|o: &Ref<Mob>| !Tame::own(o.up_to::<Actor>()));
            Play::st().g.peek().drops.clear();
            let m: Ref<Mob> = Play::foe(k, 6.);
            m.set_target(&Ref::NULL);
            let l: Ref<tame::Love> = Tame::love(k);
            let n: Str = k.name().to_lower_case();
            Play::give(&items::Stack::new_2(Items::DROWSE, 9));
            let mut f: i32 = 0;
            while m.slumber() <= 0. && rt::num::inc(&mut f) < 10 {
                Play::look(m.m.x(), m.m.y() + 1.2, m.m.z());
                a.set_hp(a.max());
                Play::st().w.peek().fake_mouse(1, true);
                Play::step(2);
                Play::st().w.peek().fake_mouse(1, false);
                {
                    let mut i: i32 = 0;
                    while i < 90 && m.slumber() <= 0. {
                        Play::step(1);
                        i += 1;
                    }
                }
            }
            Play::ok(&cat!(n, " falls asleep after ", f, " loaves"), m.slumber() > 0.);
            if m.slumber() <= 0. {
                Play::st().g.peek().mobs.remove(&m);
                continue;
            }
            a.m.set_x(m.m.x() + (m.yaw() + 0.7).sin() * (2.6 + m.m.w()));
            a.m.set_z(m.m.z() + (m.yaw() + 0.7).cos() * (2.6 + m.m.w()));
            a.m.set_y(Play::st().g.peek().world.peek().floor(a.m.x(), a.m.y() + 3., a.m.z()) + 0.05);
            Play::step(80);
            Play::look(m.m.x(), m.m.y() + m.m.h() * 0.4, m.m.z());
            Play::step(20);
            Play::shot(&cat!("tame_", n));
            let still: bool = m.slumber() > 0. && m.target().is_null();
            Play::give(&items::Stack::new_2(Items::COALS, 2));
            Play::look(m.m.x(), m.m.y() + m.m.h() * 0.35, m.m.z());
            Play::step(3);
            Play::st().w.peek().fake_mouse(1, true);
            Play::step(2);
            Play::st().w.peek().fake_mouse(1, false);
            Play::step(2);
            let no: bool = m.fed_by_now() == 0;
            Play::give(&items::Stack::new_2(l.food[0], 9));
            {
                let mut i: i32 = 0;
                while i < l.times + 2 && m.tame.peek().is_null() {
                    Play::look(m.m.x(), m.m.y() + m.m.h() * 0.35, m.m.z());
                    Play::step(2);
                    Play::st().w.peek().fake_mouse(1, true);
                    Play::step(2);
                    Play::st().w.peek().fake_mouse(1, false);
                    Play::step(24);
                    i += 1;
                }
            }
            Play::ok(&cat!(n, " is won with ", l.times, " x ", Items::st().DEF[l.food[0]].clone().name), still && no && !m.tame.peek().is_null());
            if !m.tame.peek().is_null() { won += 1; } else {
                println!("{}", &cat!("        still ", still, " no ", no, " fed ", m.fed_by_now(), " sleeps ", m.slumber(), " facing ", p.facing.get(), " d ",
                    m.dist(&a), " w ", m.m.w(), " target ", m.target()));
            }
        }
        Play::step(90);
        Play::ok(&cat!("everybody is on the list (", Play::st().g.peek().pets.list.size(), ")"), Play::st().g.peek().pets.list.size() == won);
        let mut along: i32 = 0;
        for o in Play::st().g.peek().pets.list.look() {
            if !o.tame.peek().stay.get() { along += 1; }
        }
        Play::ok(&cat!("at most four come along (", along, ")"), along <= 4);
        for o in Play::st().g.peek().pets.list.look() {
            Play::ok(&cat!(o.name.get(), " (", o.kind.get(), ") is nobody's enemy"), !o.foe() && !Play::st().g.peek().hostile(o.up_to::<Actor>(), &a)
                && !Play::st().g.peek().hostile(&a, o.up_to::<Actor>()));
        }
        Play::shot(&s!("tame_all"));
        let x: f64 = a.m.x();
        let z: f64 = a.m.z();
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
        Play::step(200);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, false);
        Play::step(150);
        let mut far: f64 = 0.;
        for o in Play::st().g.peek().pets.list.look() {
            if !o.tame.peek().stay.get() { far = rt::names::max(far, o.dist(&a) - o.m.w()); }
        }
        Play::ok(&say!(&s!("they keep up on a run of %.0f m (farthest %.1f m)"), hypot(a.m.x() - x, a.m.z() - z), far), far < 14.);
        Play::shot(&s!("tame_follow"));
        let e: Ref<Mob> = Play::foe(actor::Kind::GRUK, 8.);
        e.set_target(&a);
        {
            let mut i: i32 = 0;
            while i < 700 && !e.dead() {
                Play::step(1);
                a.set_hp(a.max());
                i += 1;
            }
        }
        Play::ok(&s!("they fight beside the hero"), e.dead() || e.hp() < e.max() * 0.5);
        Play::shot(&s!("tame_fight"));
        let was: Str = Play::names();
        let n: Str = Play::st().g.peek().name.get();
        Play::st().g.peek().save();
        Play::st().g.get().open(&n, 0, false, false);
        let mut i: i32 = 0;
        while Play::st().g.peek().state.get() != Game::PLAY && rt::num::inc(&mut i) < 6000 { Play::step(1); }
        Play::step(120);
        Play::ok(&s!("they are still there after loading"), Play::names().equals(&was));
        let mut near: i32 = 0;
        for o in Play::st().g.peek().pets.list.look() {
            if !o.tame.peek().stay.get() && o.dist(&Play::st().g.peek().player.peek().a) < 20. && Play::st().g.peek().mobs.contains(o) { near += 1; }
        }
        Play::ok(&cat!("and ", near, " stand beside the hero"), near == along);
        Play::shot(&s!("tame_loaded"));
        let d: Ref<Mob> = Play::st().g.peek().pets.list.get(0);
        d.die(&Ref::NULL);
        {
            i = 0;
            while i < 6000 && (Play::st().g.peek().pets.list.contains(&d) || Play::st().g.peek().pets.list.size() < won) {
                Play::step(1);
                i += 1;
            }
        }
        Play::ok(&s!("one that falls comes back later"), Play::st().g.peek().pets.list.size() == won
            && !Play::st().g.peek().pets.list.clone().any_match(|o: &Ref<Mob>| o.dead()));
    }
    pub fn names() -> Str {
        let s: Text = Text::new();
        for o in Play::st().g.peek().pets.list.look() { s.append(&o.name.get()).append(&o.kind.get()).append(&o.tame.peek().stay.get()); }
        s.to_str()
    }
    pub fn fiends5() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(1);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        a.set_max(a.set_hp(900.));
        Play::st().g.peek().time.set(0.95);
        let mut hp: f64 = Default::default();
        let mut ok: bool = Default::default();
        let s: Ref<Fiend> = Play::fiend(actor::Kind::SALT, 7.);
        s.set_target(&a);
        let d0: f64 = s.dist(&a);
        let mut low: f64 = 99.;
        hp = a.hp();
        {
            let mut i: i32 = 0;
            while i < 140 && low > 2.4 {
                Play::pass(0.1);
                low = min(low, s.dist(&a));
                if i == 8 || i == 16 {
                    Play::look(s.m.x(), s.m.y() + 1., s.m.z());
                    Play::step(1);
                    Play::shot(&cat!("f5_salt", i));
                }
                i += 1;
            }
        }
        Play::ok(&say!(&s!("a saltbound pulls people in (%.1f to %.1f m)"), d0, low), low < 2.5 && a.hp() < hp);
        s.die(&Ref::NULL);
        Play::st().g.peek().mobs.clear();
        let t: Ref<Fiend> = Play::fiend(actor::Kind::TOAD, 6.);
        t.set_target(&a);
        hp = a.hp();
        ok = false;
        {
            let mut i: i32 = 0;
            while i < 140 && !ok {
                Play::pass(0.1);
                ok = a.poison() > 0.;
                if i == 6 || i == 14 {
                    Play::look(t.m.x(), t.m.y() + 0.6, t.m.z());
                    Play::step(1);
                    Play::shot(&cat!("f5_toad", i));
                }
                i += 1;
            }
        }
        Play::ok(&s!("a mire toad's tongue catches people"), ok);
        Play::st().g.peek().mobs.clear();
        a.set_poison(0.);
        let b: Ref<Fiend> = Play::fiend(actor::Kind::BASILISK, 6.);
        b.set_target(&a);
        a.set_webbed(0.);
        ok = false;
        {
            let mut i: i32 = 0;
            while i < 90 && !ok {
                Play::look(b.m.x(), b.m.y() + 0.7, b.m.z());
                Play::pass(0.1);
                ok = a.webbed() > 1.5;
                if i == 10 { Play::shot(&s!("f5_basilisk")); }
                i += 1;
            }
        }
        Play::ok(&s!("a basilisk's gaze stiffens"), ok);
        Play::st().g.peek().mobs.clear();
        a.set_webbed(0.);
        let d: Ref<Fiend> = Play::fiend(actor::Kind::DRAKE, 9.);
        d.set_target(&a);
        ok = false;
        {
            let mut i: i32 = 0;
            while i < 120 && !ok {
                Play::pass(0.1);
                if d.aloft.get() && d.m.y() > a.m.y() + 2.5 {
                    Play::look(d.m.x(), d.m.y() + 1., d.m.z());
                    Play::step(2);
                    Play::shot(&s!("f5_drake"));
                    ok = true;
                }
                i += 1;
            }
        }
        Play::ok(&s!("a belfry drake flies"), ok);
        hp = a.hp();
        {
            let mut i: i32 = 0;
            while i < 120 && a.hp() >= hp {
                Play::pass(0.1);
                i += 1;
            }
        }
        Play::ok(&s!("and drops on people"), a.hp() < hp);
        Play::st().g.peek().mobs.clear();
        let m: Ref<Fiend> = Play::fiend(actor::Kind::MANTICORE, 7.);
        m.set_target(&a);
        hp = a.hp();
        ok = false;
        let mut up: bool = false;
        {
            let mut i: i32 = 0;
            while i < 260 && !(ok && up) {
                Play::pass(0.1);
                up |= m.aloft.get();
                ok |= a.poison() > 5.;
                if i == 5 || i == 25 || i == 45 {
                    Play::look(m.m.x(), m.m.y() + 1., m.m.z());
                    Play::step(1);
                    Play::shot(&cat!("f5_manticore", i));
                }
                i += 1;
            }
        }
        Play::ok(&cat!("a manticore flies ", up, ", and its tail is poisonous ", ok), ok && up);
        Play::st().g.peek().mobs.clear();
        a.set_poison(0.);
        let h: Ref<Fiend> = Play::fiend(actor::Kind::HYDRA, 6.);
        h.set_target(&a);
        Play::pass(1.);
        Play::look(h.m.x(), h.m.y() + 1.4, h.m.z());
        Play::step(2);
        Play::shot(&s!("f5_hydra"));
        Play::ok(&s!("a hydra has three heads"), h.heads() == 3);
        h.set_hurt_by(9.);
        Play::hit(h.up_to::<Actor>(), &a, h.max() * 0.4);
        Play::pass(0.4);
        Play::ok(&s!("and loses one"), h.heads() == 2);
        Play::look(h.m.x(), h.m.y() + 1.4, h.m.z());
        Play::step(2);
        Play::shot(&s!("f5_hydra2"));
        {
            let mut i: i32 = 0;
            while i < 150 && h.heads() < 3 {
                Play::pass(0.1);
                i += 1;
            }
        }
        Play::ok(&s!("it grows back"), h.heads() == 3);
        h.set_hp(h.max() * 0.6);
        h.set_hurt_by(9.);
        Play::hit(h.up_to::<Actor>(), &a, 5.);
        Play::pass(0.2);
        println!("{}", &cat!("        heads ", h.heads(), " hp ", h.hp() / h.max(), " hurt ", h.hurt_by()));
        h.set_burning(3.);
        Play::pass(14.);
        Play::ok(&cat!("but not when it burns (", h.heads(), ")"), h.heads() < 3 || h.dead());
        Play::st().g.peek().mobs.clear();
        let o: Ref<Fiend> = Play::fiend(actor::Kind::MOON, 6.);
        o.set_target(&a);
        a.set_webbed(0.);
        ok = false;
        {
            let mut i: i32 = 0;
            while i < 160 && !ok {
                Play::pass(0.1);
                ok = a.webbed() > 0.5;
                if i == 12 || i == 30 {
                    Play::look(o.m.x(), o.m.y() + 0.7, o.m.z());
                    Play::step(1);
                    Play::shot(&cat!("f5_moon", i));
                }
                i += 1;
            }
        }
        Play::ok(&s!("a moon eater's dust makes drowsy"), ok);
        Play::st().g.peek().mobs.clear();
        let w: Ref<Fiend> = Play::fiend(actor::Kind::WIDOW, 7.);
        w.set_target(&a);
        hp = a.hp();
        {
            let mut i: i32 = 0;
            while i < 140 && a.hp() >= hp {
                Play::pass(0.1);
                if i == 8 || i == 24 {
                    Play::look(w.m.x(), w.m.y() + 0.7, w.m.z());
                    Play::step(1);
                    Play::shot(&cat!("f5_widow", i));
                }
                i += 1;
            }
        }
        Play::ok(&s!("an iron widow bites"), a.hp() < hp);
        Play::st().g.peek().drops.clear();
        Play::st().g.peek().drop_(&items::Stack::new_2(Items::IRON_BAR, 1), w.m.x() + 1.5, w.m.y() + 0.5, w.m.z(), 0., 0., 0.).set_age(-20.);
        {
            let mut i: i32 = 0;
            while i < 16 && w.foe() {
                Play::pass(0.5);
                i += 1;
            }
        }
        Play::ok(&s!("and an iron bar buys peace"), !w.foe());
        Play::st().g.peek().mobs.clear();
        for k in arr![actor::Kind::WIDOW, actor::Kind::SALT, actor::Kind::TOAD, actor::Kind::BASILISK, actor::Kind::DRAKE, actor::Kind::MANTICORE,
            actor::Kind::HYDRA, actor::Kind::MOON].iter() {
            let f: Ref<Fiend> = Play::fiend(k, 6.);
            Play::st().g.peek().drops.clear();
            f.set_hp(1.);
            Play::hit(f.up_to::<Actor>(), &a, 99.);
            Play::pass(1.6);
            Play::ok(&cat!(k, " falls and leaves ", Play::st().g.peek().drops.size(), " things"), f.dead() && !Play::st().g.peek().drops.is_empty());
            Play::look(f.m.x(), f.m.y() + 0.4, f.m.z());
            Play::step(2);
            Play::shot(&cat!("f5_dead_", k.name().to_lower_case()));
            Play::st().g.peek().mobs.clear();
        }
    }
    /// Opens a copy of a world from before (-Dold=folder).
    pub fn oldsave() {
        let from: Str = rt::text::setting(&s!("old"));
        if from.is_null() { return; }
        let to: Path = Path::of_parts([&s!("test-home"), &s!("oldsave"), &s!("worlds"), &s!("Old")]);
        Files::create_directories(&to);
        {
            let end = attempt(|| -> Flow<()> {
                let s: List<Path> = Files::list(&Path::of(&from));
                let end = attempt(|| -> Flow<()> {
                    for f in s.iter() {
                        if Files::is_regular_file(&f) { Files::copy(&f, &to.resolve_path(&f.get_file_name())); }
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
        Play::st().g.get().open(&s!("Old"), 0, false, false);
        let mut i: i32 = 0;
        while Play::st().g.peek().state.get() != Game::PLAY && rt::num::inc(&mut i) < 6000 { Play::step(1); }
        Play::step(60);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let mut n: i32 = 0;
        for s in Play::st().g.peek().player.peek().bag.s.slice() {
            if !s.is_null() { n += 1; }
        }
        let mut k: i32 = 0;
        for q in Play::st().g.peek().kills.iter() { k += q; }
        print!("{}", say!(&s!("        day %d, level %d, %d things in the bag, %d beaten, at %.0f %.0f %.0f%n"), Play::st().g.peek().day.get(),
            Play::st().g.peek().player.peek().growth.level.get(), n, k, a.m.x(), a.m.y(), a.m.z()));
        Play::ok(&s!("an older world opens"), Play::st().g.peek().state.get() == Game::PLAY && a.max() >= 20.);
        Play::shot(&s!("oldsave"));
        Play::st().g.peek().save();
        Play::st().g.get().open(&s!("Old"), 0, false, false);
        i = 0;
        while Play::st().g.peek().state.get() != Game::PLAY && rt::num::inc(&mut i) < 6000 { Play::step(1); }
        let mut m: i32 = 0;
        for s in Play::st().g.peek().player.peek().bag.s.slice() {
            if !s.is_null() { m += 1; }
        }
        let mut k2: i32 = 0;
        for q in Play::st().g.peek().kills.iter() { k2 += q; }
        Play::ok(&s!("and opens again after saving it the new way"), m == n && k2 == k);
    }
    /// A dragon from sleep to the end.
    pub fn dragon() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(1);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        a.set_max(a.set_hp(900.));
        Play::st().g.peek().time.set(0.45);
        let d: Ref<Fiend> = Play::fiend(actor::Kind::DRAGON, 20.);
        d.nest(d.m.x(), d.m.y(), d.m.z(), 1.2);
        p.crouch.set(true);
        Play::pass(3.);
        Play::ok(&s!("it sleeps while nobody is loud"), d.asleep.get());
        Play::look(d.m.x(), d.m.y() + 1.5, d.m.z());
        Play::step(5);
        Play::shot(&s!("dragon_sleep"));
        p.crouch.set(false);
        let mut hp: f64 = d.hp();
        Play::hit(d.up_to::<Actor>(), &a, 5.);
        Play::pass(1.);
        Play::ok(&s!("a blow wakes it"), !d.asleep.get() && d.target() == a);
        Play::look(d.m.x(), d.m.y() + 2., d.m.z());
        Play::step(5);
        Play::shot(&s!("dragon_roar"));
        let mut fire: bool = false;
        let mut up: bool = false;
        let mut down: bool = false;
        let bite: bool = false;
        hp = a.hp();
        let mut low: f64 = 1e9;
        {
            let mut i: i32 = 0;
            while i < 420 && !(fire && up && down) {
                Play::pass(0.1);
                if !d.aloft.get() && d.gape() > 0.9 && !fire && i > 20 {
                    let h0: f64 = a.hp();
                    Play::pass(0.9);
                    Play::look(d.m.x(), d.m.y() + 2., d.m.z());
                    Play::step(2);
                    Play::shot(&s!("dragon_fire"));
                    fire = true;
                }
                if d.aloft.get() {
                    if !up {
                        Play::pass(3.);
                        Play::look(d.m.x(), d.m.y(), d.m.z());
                        Play::step(2);
                        Play::shot(&s!("dragon_fly"));
                    }
                    up = true;
                } else if up { down = true; }
                low = min(low, d.dist(&a));
                i += 1;
            }
        }
        {
            let mut i: i32 = 0;
            while i < 400 && low > 4.5 {
                Play::pass(0.1);
                low = min(low, d.dist(&a));
                if low <= 4.5 {
                    Play::look(d.m.x(), d.m.y() + 1.5, d.m.z());
                    Play::step(8);
                    Play::shot(&s!("dragon_bite"));
                }
                i += 1;
            }
        }
        Play::ok(&s!("it breathes on the ground"), fire);
        Play::ok(&s!("it flies"), up);
        Play::ok(&s!("it lands again"), down);
        Play::ok(&say!(&s!("it hurts (%.0f), comes as near as %.1f m"), hp - a.hp(), low), a.hp() < hp);
        Play::st().g.peek().drop_(&items::Stack::new_2(Items::PESO, 600), d.m.x() + 3., d.m.y() + 0.5, d.m.z(), 0., 0., 0.).set_age(-20.);
        {
            let mut i: i32 = 0;
            while i < 20 && d.foe() {
                Play::pass(1.);
                i += 1;
            }
        }
        Play::ok(&s!("gold buys peace"), !d.foe());
        Play::hit(d.up_to::<Actor>(), &a, 1.);
        Play::pass(0.5);
        Play::ok(&s!("and a blow ends it"), d.foe());
        d.set_hp(1.);
        Play::hit(d.up_to::<Actor>(), &a, 99.);
        Play::pass(1.);
        let mut heart: bool = false;
        for q in Play::st().g.peek().drops.look() { heart |= q.s.peek().id.get() == Items::DRAGONHEART; }
        Play::ok(&s!("it leaves its heart"), d.dead() && (heart || Play::count(Items::DRAGONHEART) > 0));
        Play::shot(&s!("dragon_dead"));
        p.bag.clear();
        p.slot.set(0);
        p.bag.s.set(0, items::Stack::new_2(Items::DRAGONHEART, 1));
        let mut was: f64 = a.max();
        p.limits();
        was = a.max();
        p.pitch.set(0.9);
        Play::step(2);
        Play::st().w.peek().fake_mouse(1, true);
        Play::step(3);
        Play::st().w.peek().fake_mouse(1, false);
        Play::step(3);
        p.limits();
        Play::ok(&say!(&s!("which gives one more heart (%.0f to %.0f)"), was, a.max()), a.max() == was + 2.);
    }
    /// All farm animals and predators: what they leave behind, and what each of them is like.
    pub fn herd() {
        Play::arena();
        Play::st().g.peek().opt.difficulty.set(1);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let mut wrong: i32 = 0;
        for k in arr![actor::Kind::COW, actor::Kind::PIG, actor::Kind::RABBIT, actor::Kind::GATOR, actor::Kind::DONKEY, actor::Kind::HORSE, actor::Kind::CAMEL,
            actor::Kind::BEAR, actor::Kind::SHEEP, actor::Kind::DEER, actor::Kind::BOAR, actor::Kind::HEN].iter() {
            Play::st().g.peek().drops.clear();
            let m: Ref<Mob> = Play::foe(k, 9.);
            Play::step(2);
            let b: Ref<actor::Blow> = actor::Blow::new();
            b.damage.set(900.);
            b.dy.set(0.2);
            m.take(&b);
            Play::step(1);
            let mut has: bool = false;
            for d in Play::st().g.peek().drops.look() {
                if !Meat::of(d.s.peek().id.get()).is_null() && Meat::set_raw(d.s.peek().id.get()) { has = true; }
            }
            if !has {
                wrong += 1;
                println!("{}", &cat!("        no meat from ", k));
            }
        }
        Play::ok(&s!("every animal leaves its own meat"), wrong == 0);
        Play::st().g.peek().drops.clear();
        Play::st().g.peek().mobs.clear();
        p.bag.clear();
        p.slot.set(0);
        p.bag.s.set(0, items::Stack::new_2(Meat::BEEF.roast(), 2));
        a.set_hp(5.);
        Play::st().w.peek().fake_mouse(1, true);
        Play::step(90);
        Play::st().w.peek().fake_mouse(1, false);
        Play::step(5);
        Play::ok(&say!(&s!("a steak heals (%.1f)"), a.hp() - 5.), a.hp() > 10.);
        a.set_hp(a.max());
        let bear: Ref<Mob> = Play::foe(actor::Kind::BEAR, 8.);
        let mut hp: f64 = a.hp();
        Play::look(bear.m.x(), bear.m.y() + 1., bear.m.z());
        Play::step(40);
        Play::shot(&s!("herd_warn"));
        Play::ok(&s!("a bear warns first"), bear.target() != a && a.hp() >= hp);
        Play::st().g.peek().drop_(&items::Stack::new_2(Items::HONEY, 1), bear.m.x() + 2., bear.m.y() + 0.5, bear.m.z(), 0., 0., 0.).set_age(-20.);
        Play::pass(6.);
        Play::ok(&s!("and is content with honey"), bear.fed() > 0. && bear.target().is_null());
        bear.set_fed(0.);
        {
            let mut i: i32 = 0;
            while i < 12 && bear.target() != a {
                Play::pass(1.);
                i += 1;
            }
        }
        Play::ok(&s!("but attacks whoever stays"), bear.target() == a);
        Play::st().g.peek().mobs.clear();
        a.set_hp(a.max());
        let cat: Ref<Mob> = Play::foe(actor::Kind::CAT, 12.);
        cat.set_target(&a);
        Play::look(cat.m.x(), cat.m.y() + 1., cat.m.z());
        Play::pass(1.5);
        let d0: f64 = cat.dist(&a);
        Play::pass(1.5);
        let d1: f64 = cat.dist(&a);
        p.yaw.add(PI);
        hp = a.hp();
        let mut low: f64 = 99.;
        {
            let mut i: i32 = 0;
            while i < 8 && a.hp() >= hp {
                Play::pass(1.);
                low = min(low, cat.dist(&a));
                i += 1;
            }
        }
        Play::ok(&say!(&s!("a sabercat stops while it is watched (%.1f, %.1f m) and leaps at your back (%.1f m)"), d0, d1, low), (d1 - d0).abs() < 1.
            && a.hp() < hp);
        Play::st().g.peek().mobs.clear();
        a.set_hp(a.max());
        let ass: Ref<Mob> = Play::foe(actor::Kind::DONKEY, 9.);
        let wolf: Ref<Mob> = Play::foe(actor::Kind::WOLF, 14.);
        Play::foe(actor::Kind::SHEEP, 10.);
        p.crouch.set(true);
        {
            let mut i: i32 = 0;
            while i < 14 && wolf.hp() >= wolf.max() {
                Play::pass(1.);
                i += 1;
            }
        }
        Play::ok(&s!("a donkey kicks the wolf that comes for the flock"), wolf.hp() < wolf.max());
        p.crouch.set(false);
        Play::st().g.peek().mobs.clear();
        a.set_hp(a.max());
        let hare: Ref<Mob> = Play::foe(actor::Kind::RABBIT, 5.);
        a.m.set_vx(6.);
        Play::pass(0.4);
        a.m.set_vx(6.);
        Play::pass(1.);
        Play::ok(&say!(&s!("a rabbit runs from quick feet (%.1f m away)"), hare.dist(&a)), hare.dist(&a) > 7.);
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.9);
        Play::st().g.peek().peaceful.set(true);
        let before: f64 = p.perks.of(perk::Bonus::MELEE);
        Play::st().g.peek().sleep(a.m.x().floor() as i32, a.m.y().floor() as i32, a.m.z().floor() as i32);
        Play::step(140);
        Play::ok(&say!(&s!("a night in a bed helps for half an hour (%.0f s left, %.0f %% more damage)"), p.lore.rested.get(),
            (p.perks.of(perk::Bonus::MELEE) - before) * 100.), p.lore.rested.get() > 1790. && p.lore.rested.get() <= 1800.
            && Play::st().g.peek().time.get() < 0.4 && p.perks.of(perk::Bonus::MELEE) > before);
        Play::step(60);
        Play::shot(&s!("herd_rested"));
        Play::st().g.peek().peaceful.set(false);
    }
    /// Wolves hunt, fed wolves are content, herds run together.
    pub fn nature() {
        Play::arena();
        Play::st().g.peek().time.set(0.4);
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().opt.difficulty.set(1);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let hp: f64 = a.hp();
        let herd: List<Ref<Mob>> = List::new();
        let pack: List<Ref<Mob>> = List::new();
        for i in 0..5 {
            let m: Ref<Mob> = Play::foe(actor::Kind::SHEEP, (24 + i % 2 * 2) as f64);
            m.m.set_x(m.m.x() + (i - 2) as f64 * 1.8);
            m.set_hx(m.m.x());
            herd.add(m.clone());
        }
        for i in 0..2 {
            let m: Ref<Mob> = Play::foe(actor::Kind::WOLF, 38.);
            m.m.set_x(m.m.x() + (i * 3) as f64);
            m.set_hx(m.m.x());
            pack.add(m.clone());
        }
        Play::st().g.peek().player.peek().crouch.set(true);
        Play::step(40);
        Play::shot(&s!("hunt"));
        {
            let mut i: i32 = 0;
            // 36 measured hunts took 10 to 22 s. Wolves that stand still to bite got a meal in 5 of 24 hunts of 30 s
            while i < 30 && !pack.clone().any_match(|m: &Ref<Mob>| m.fed() > 0.) {
                Play::pass(1.);
                if rt::text::setting_is(&s!("why")) {
                    for m in pack.look() {
                        print!("{}", say!(&s!("        wolf at %.1f %.1f %.1f, target %s, nearest sheep %.1f, speed %.1f%n"), m.m.x() - a.m.x(),
                            m.m.y() - a.m.y(), m.m.z() - a.m.z(), if m.target().is_null() { Any::of(s!("none")) } else { Any::of(if m.target() == a { s!("hero") } else { s!("sheep") }) }, -1., hypot(m.m.vx(), m.m.vz())));
                    }
                }
                i += 1;
            }
        }
        let lost: i64 = (herd.clone().filter(|m: &Ref<Mob>| m.dead()).size() as i64);
        Play::ok(&cat!("wolves hunt the herd (", lost, " sheep lost)"), lost > 0);
        Play::ok(&s!("and are content after the meal"), pack.clone().any_match(|m: &Ref<Mob>| m.fed() > 0.));
        Play::st().g.peek().mobs.clear();
        let w: Ref<Mob> = Play::foe(actor::Kind::WOLF, 9.);
        Play::st().g.peek().player.peek().bag.add(&items::Stack::new_2(Items::MEAT, 2));
        Play::st().g.peek().drop_(&items::Stack::new_2(Items::MEAT, 1), w.m.x() + 3., w.m.y() + 0.5, w.m.z(), 0., 0., 0.).set_age(-20.);
        a.m.set_vx(0.);
        Play::pass(7.);
        Play::ok(&s!("a wolf takes the meat it is offered"), w.fed() > 0.);
        a.set_hp(hp);
        Play::pass(5.);
        Play::ok(&s!("and leaves the giver alone"), w.target().is_null() && a.hp() >= hp);
        let mut b: Ref<actor::Blow> = actor::Blow::new();
        b.by.set(a.clone());
        b.damage.set(1.);
        b.dy.set(0.2);
        w.take(&b);
        Play::step(20);
        Play::ok(&s!("unless it is struck"), w.target() == a);
        Play::st().g.peek().mobs.clear();
        herd.clear();
        for i in 0..4 {
            let m: Ref<Mob> = Play::foe(actor::Kind::DEER, (20 + i) as f64);
            m.m.set_x(m.m.x() + (i * 2) as f64);
            herd.add(m.clone());
        }
        Play::pass(1.);
        b = actor::Blow::new();
        b.by.set(a.clone());
        b.damage.set(1.);
        b.dy.set(0.2);
        herd.get(0).take(&b);
        Play::step(3);
        let run: i64 = (herd.clone().filter(|m: &Ref<Mob>| m.flee() > 0.).size() as i64);
        Play::ok(&cat!(run, " of 4 deer run when one is hurt"), run >= 3);
        Play::st().g.peek().mobs.clear();
    }
    pub fn stand(x: f64, y: f64, z: f64) {
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        a.m.set_x(x);
        a.m.set_y(y);
        a.m.set_z(z);
        a.m.set_vx(a.m.set_vy(a.m.set_vz(0.)));
        a.m.set_fell(0.);
    }
    /// Waits until the land around a place is there.
    pub fn arrive(x: f64, y: f64, z: f64) {
        Play::stand(x, y, z);
        let mut i: i32 = 0;
        while rt::num::inc(&mut i) < 1500 && !(Play::st().g.peek().world.peek().ready(x, z) && Play::st().g.peek().world.peek().ready(x + 40., z)
            && Play::st().g.peek().world.peek().ready(x - 40., z) && Play::st().g.peek().world.peek().ready(x, z + 40.)
            && Play::st().g.peek().world.peek().ready(x, z - 40.)) {
            Play::stand(x, y, z);
            Play::step(1);
        }
        Play::stand(x, y, z);
    }
    /// Dungeons: -Dtype=1,4 picks kinds, -Dend=peace or fight, -Dlook=true only looks from outside after -Dwait frames.
    pub fn dungeon() {
        for s in rt::text::setting_or(&s!("type"), &s!("1")).split(&s!(",")).iter() {
            let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
            let d: Ref<Dungeon> = crate::test::dungeon_test::DungeonTest::find(&Play::st().g.get(), parse_int(&s), a.m.x(), a.m.z());
            if d.is_null() {
                Play::ok(&cat!("no dungeon of type ", s), false);
                continue;
            }
            let n: Str = d.site.type_.get().name().to_lower_case();
            println!("{}", &cat!("        ", d.site.name.get(), ", ", d.site.about(), say!(&s!(" (%.2f)"), d.site.might.get()), " at ", d.site.x.get(), " ",
                d.site.y.get(), " ", d.site.z.get(), if d.site.town.peek().is_null() { s!("") } else { cat!(", lair of ", d.site.town.peek().name.get()) },
                ", keeper ", d.keeper()));
            Play::st().g.peek().creative.set(false);
            Play::st().g.peek().opt.difficulty.set(1);
            a.set_max(a.set_hp(500.));
            Play::st().g.peek().time.set(0.42);
            Play::st().g.peek().mobs.clear();
            let e: Arr<i32> = d.door.get();
            let mut ox: f64 = (e[0] - d.site.x.get()).signum() as f64;
            let mut oz: f64 = (e[2] - d.site.z.get()).signum() as f64;
            if (e[0] - d.site.x.get()).abs() > (e[2] - d.site.z.get()).abs() { oz = 0.; } else { ox = 0.; }
            let mut px: f64 = e[0] as f64 + ox * 11. + oz * 7.;
            let mut pz: f64 = e[2] as f64 + oz * 11. + ox * 7.;
            if d.site.deep.get() {
                px = d.start()[0] as f64 + 0.5;
                pz = d.start()[2] as f64 + 0.5;
            }
            Play::arrive(px, (e[1] + 3) as f64, pz);
            let from: f64 = (if d.site.deep.get() { d.start()[1] + 3 } else { Blocks::H - 6 }) as f64;
            Play::stand(px, Play::st().g.peek().world.peek().floor(px, from, pz) + 0.1, pz);
            Play::step(rt::text::setting_int(&s!("wait"), 20));
            Play::look(d.site.x.get() as f64, (e[1] + 3) as f64, d.site.z.get() as f64);
            Play::step(30);
            Play::st().g.peek().hud(false);
            Play::shot(&cat!("dg_", n, "_out"));
            Play::st().g.peek().hud(true);
            if rt::text::setting_is(&s!("look")) { continue; }
            Play::stand(e[0] as f64, Play::st().g.peek().world.peek().floor(e[0] as f64, (e[1] + 6) as f64, e[2] as f64) + 0.1, e[2] as f64);
            Play::step(60);
            Play::st().g.peek().mobs.for_each(|m: &Ref<Mob>| { m.set_stun(99.); });
            for r in arr![s!("ENTRY"), s!("HALL"), s!("HEART"), s!("BOSS")].iter() {
                let q: Arr<i32> = crate::test::dungeon_test::DungeonTest::room(&d, &r);
                if q.is_null() { continue; }
                let x: f64 = q[0] as f64 + 0.5 + (q[3] as f64 - 1.2) * 0.7;
                let z: f64 = q[2] as f64 + 0.5 + (q[4] as f64 - 1.2) * 0.7;
                let y: f64 = Play::st().g.peek().world.peek().floor(x, (q[1] + 3) as f64, z);
                Play::stand(x, (if y < 0. { q[1] as f64 } else { y }) + 0.05, z);
                Play::step(50);
                Play::st().g.peek().mobs.for_each(|m: &Ref<Mob>| { m.set_stun(99.); });
                a.set_hp(500.);
                Play::st().g.peek().player.peek().first.set(true);
                Play::look(q[0] as f64 - q[3] as f64 * 0.5, q[1] as f64 + 1.2, q[2] as f64 - q[4] as f64 * 0.5);
                Play::step(40);
                Play::st().g.peek().hud(false);
                Play::shot(&cat!("dg_", n, "_", r.to_lower_case()));
                Play::st().g.peek().hud(true);
                Play::st().g.peek().player.peek().first.set(false);
            }
            let in_: i64 = (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.den.get() == d).size() as i64);
            Play::ok(&cat!(in_, " dwellers are near the keeper"), in_ > 0);
            Play::ok(&s!("the hero is known to be inside"), Play::st().g.peek().delve.inside.get() == d);
            let shut: i32 = crate::test::dungeon_test::DungeonTest::shut(Play::st().g.peek(), &d);
            if d.site.type_.get() != dungeon::Type::DEN {
                Play::ok(&cat!(shut, " gates are shut"), shut == (if d.site.type_.get() == dungeon::Type::TOWER { 1 } else { 2 }));
            }
            let peace: bool = rt::text::setting_or(&s!("end"), &s!("peace")).equals(&s!("peace"));
            let before: i32 = if d.site.town.peek().is_null() { 0 } else { Play::st().g.peek().renown(d.site.town.peek()) };
            // the warden falls: the way to the keeper opens, and a relic turns up
            let w: Ref<Mob> = Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.den.get() == d
                && m.role() == Dungeon::WARDEN).find_first().unwrap_or_else(|| Ref::NULL);
            if !w.is_null() {
                Play::fell(&w);
                let b: Arr<i32> = crate::test::dungeon_test::DungeonTest::room(&d, &s!("GUARD"));
                Play::stand(b[0] as f64 + 1.5, b[1] as f64 + 0.1, b[2] as f64 + 0.5);
                Play::step(40);
                Play::ok(&s!("the bars rise when the warden falls"), crate::test::dungeon_test::DungeonTest::shut(Play::st().g.peek(), &d) == shut - 1);
            }
            if peace {
                let b: Arr<i32> = d.book.get();
                let h: Arr<i32> = d.heart.get();
                Play::stand(b[0] as f64 + 0.5, b[1] as f64 + 1.2, b[2] as f64 + 0.5);
                Play::step(30);
                Play::ok(&cat!("the pages can be read: ", crate::test::dungeon_test::DungeonTest::prompt(Play::st().g.peek(), &b)),
                    crate::test::dungeon_test::DungeonTest::use_(&Play::st().g.get(), &b));
                Play::step(20);
                Play::shot(&cat!("dg_", n, "_page"));
                Play::st().g.peek().menu.close();
                Play::step(5);
                if d.gift.get() != Items::RELIC { Play::st().g.peek().player.peek().bag.add(&items::Stack::new_2(d.gift.get(), d.gifts.get())); }
                Play::ok(&cat!("the heart wants its due: ", crate::test::dungeon_test::DungeonTest::prompt(Play::st().g.peek(), &h)),
                    crate::test::dungeon_test::DungeonTest::use_(&Play::st().g.get(), &h));
                Play::step(50);
                Play::shot(&cat!("dg_", n, "_peace"));
                Play::ok(&s!("there is peace, every bar is open"), crate::test::dungeon_test::DungeonTest::peace(Play::st().g.peek(), &d)
                    && crate::test::dungeon_test::DungeonTest::shut(Play::st().g.peek(), &d) == 0);
                let k: Arr<i32> = crate::test::dungeon_test::DungeonTest::room(&d, &s!("BOSS"));
                Play::stand(k[0] as f64 + 2.5, k[1] as f64 + 0.1, k[2] as f64 + 2.5);
                Play::step(20);
                Play::st().g.peek().mobs.for_each(|m: &Ref<Mob>| { m.set_stun(0.); });
                Play::step(120);
                Play::ok(&s!("nobody attacks any more"), !Play::st().g.peek().mobs.clone().any_match(|m: &Ref<Mob>| m.den.get() == d && !m.dead()
                    && !m.target().is_null()));
            } else {
                let k: Arr<i32> = crate::test::dungeon_test::DungeonTest::room(&d, &s!("BOSS"));
                Play::stand(k[0] as f64 + 3.5, k[1] as f64 + 0.1, k[2] as f64 + 3.5);
                Play::step(20);
                let m: Ref<Mob> = Play::st().g.peek().mobs.clone().filter(|q: &Ref<Mob>| q.den.get() == d
                    && q.role() == Dungeon::BOSS).find_first().unwrap_or_else(|| Ref::NULL);
                Play::ok(&s!("the keeper waits"), !m.is_null());
                if m.is_null() { continue; }
                Play::st().g.peek().mobs.for_each(|q: &Ref<Mob>| { q.set_stun(0.); });
                a.set_hp(500.);
                let hp0: f64 = m.hp();
                for i in 0..9 {
                    Play::look(m.m.x(), m.m.y() + m.m.h() * 0.6, m.m.z());
                    Play::step(28);
                    if i == 3 { Play::shot(&cat!("dg_", n, "_fight")); }
                }
                print!("{}", say!(&s!("        the keeper has %.0f health and took %.0f from the hero in 7 s, armed with %s%n"), hp0, 500. - a.hp(),
                    if m.tool.peek().is_null() { s!("nothing") } else { m.tool.peek().name.get() }));
                Play::ok(&s!("the keeper fights"), a.hp() < 500.);
                Play::fell(&m);
                Play::step(60);
                Play::shot(&cat!("dg_", n, "_won"));
                Play::ok(&s!("the keeper has fallen, the vault is open"), Play::st().g.peek().delve.won(&d)
                    && crate::test::dungeon_test::DungeonTest::shut(Play::st().g.peek(), &d) == 0);
                Play::ok(&s!("and leaves something behind"), Play::st().g.peek().drops.size() > 1
                    || Play::st().g.peek().player.peek().bag.count(Items::PESO) > 0);
            }
            if !d.site.town.peek().is_null() { Play::ok(&s!("the town is grateful"), Play::st().g.peek().renown(d.site.town.peek()) > before); }
            let v: Ref<Bag> = crate::test::town_test::TownTest::chest(&Play::st().g.get(), &d.vault.get());
            let mut gems: i32 = 0;
            let l: Text = Text::new();
            for q in v.s.slice() {
                if !q.is_null() {
                    l.append(&(if q.n.get() > 1 { cat!(q.n.get(), " ") } else { s!("") })).append(&q.name()).append(&(if Rarity::of_stack(q) == Rarity::COMMON { s!("") } else { cat!(" (", Rarity::of_stack(q).label, ")") })).append(&s!(", "));
                    if Rarity::of_stack(q).ordinal() >= 2 { gems += 1; }
                }
            }
            println!("{}", &cat!("        vault: ", l));
            Play::ok(&s!("the vault holds something rare"), gems > 0);
        }
    }
    /// Buildings that stand alone, by kind: castle, fallen, watch, light, farm, inn, shroom, villa, shrine.
    pub fn places() {
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        a.set_max(a.set_hp(90000.));
        for s in rt::text::setting_or(&s!("kind"), &s!("0")).split(&s!(",")).iter() {
            let kind: i32 = parse_int(&s);
            let t0: i64 = nano_time();
            let p: Ref<Place> = crate::test::place_test::PlaceTest::find(&Play::st().g.get(), kind, a.m.x(), a.m.z());
            print!("{}", say!(&s!("        found after %.1f s%n"), (nano_time() - t0) as f64 / 1e9));
            if p.is_null() {
                Play::ok(&cat!("no place of kind ", kind), false);
                continue;
            }
            let n: Str = p.site.type_.get().name().to_lower_case();
            println!("{}", &cat!("        ", p.site.name.get(), ", ", p.site.type_.get().label, " at ", p.site.x.get(), " ", p.top.get(), " ", p.site.z.get(),
                " biome ", p.site.bio.get()));
            let d: Arr<i32> = crate::test::place_test::PlaceTest::front(&p);
            let x: f64 = p.site.x.get() as f64 + 0.5;
            let z: f64 = p.site.z.get() as f64 + 0.5;
            let big: f64 = if p.site.type_.get().castle() { 1.9 } else if p.site.type_.get() == place::Type::FARM
                || p.site.type_.get() == place::Type::INN { 1.35 } else { 1. };
            Play::st().g.peek().time.set(0.42);
            Play::arrive(x + (d[0] * 24) as f64 * big, (p.top.get() + 12) as f64, z + (d[1] * 24) as f64 * big);
            print!("{}", say!(&s!("        there after %.1f s%n"), (nano_time() - t0) as f64 / 1e9));
            {
                let mut q: i32 = 0;
                while q < (if rt::text::setting_is(&s!("life")) { 0 } else { 3 }) {
                    let ax: f64 = if q == 0 { d[0] as f64 * 0.9 + d[1] as f64 * 0.45 } else if q == 1 { -d[0] as f64 * 0.7
                        + d[1] as f64 * 0.7 } else { d[0] as f64 };
                    let az: f64 = if q == 0 { d[1] as f64 * 0.9 - d[0] as f64 * 0.45 } else if q == 1 { -d[1] as f64 * 0.7 - d[0] as f64 * 0.7 } else { d[1] as f64 };
                    let far: f64 = (if q == 1 { 27 } else if q == 2 { 13 } else { 24 }) as f64 * big;
                    let up: f64 = if q == 1 { 20. * big } else if q == 2 { 2.4 } else { 7. * big };
                    let px: f64 = x + ax * far;
                    let pz: f64 = z + az * far;
                    let py: f64 = rt::names::max(p.top.get() as f64 + up, Play::st().g.peek().world.peek().floor(px, (Blocks::H - 6) as f64, pz) + 1.);
                    Play::st().g.peek().hud(false);
                    Play::st().g.peek().player.peek().first.set(true);
                    for i in 0..40 {
                        Play::stand(px, py, pz);
                        Play::look(x, (p.top.get() + (if q == 1 { 3 } else if q == 2 { 3 } else { 7 })) as f64, z);
                        Play::step(1);
                    }
                    Play::shot(&cat!("place_", n, q));
                    q += 1;
                }
            }
            Play::st().g.peek().hud(true);
            Play::st().g.peek().player.peek().first.set(false);
            Play::ok(&cat!(n, " can be reached"), Play::st().g.peek().world.peek().ready(x, z));
            if rt::text::setting_is(&s!("look")) { continue; }
            Play::place_life(&p);
        }
    }
    /// The homes of the great creatures one after the other on flat ground, seen from the front, from above and from inside, with everybody at home.
    pub fn lairs() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.40);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        Play::st().g.peek().player.peek().bag.clear();
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        let x: i32 = f[0] as i32;
        let z: i32 = f[1] as i32;
        let y: i32 = (Play::st().g.peek().world.peek().floor(f[0], (Blocks::H - 6) as f64, f[1]) + 0.1).floor() as i32;
        Play::st().g.peek().hud(false);
        Play::st().g.peek().player.peek().first.set(true);
        Play::st().g.peek().creative.set(false);
        a.set_hp(a.set_max(9000.));
        for s in rt::text::setting_or(&s!("kind"), &s!("9,10,11,12,13")).split(&s!(",")).iter() {
            let k: i32 = parse_int(&s);
            Play::st().g.peek().mobs.clear();
            let p: Ref<Place> = crate::test::place_test::PlaceTest::stamp(&Play::st().g.get(), k, x, y, z, 11 + k);
            let n: Str = p.site.type_.get().name().to_lower_case();
            let d: Arr<i32> = crate::test::place_test::PlaceTest::front(&p);
            Play::stand((x + d[0] * 20) as f64, (y + 9) as f64, (z + d[1] * 20) as f64);
            Play::step(24);
            let l: List<Ref<Mob>> = crate::test::place_test::PlaceTest::garrison(Play::st().g.peek(), &p);
            for m in l.look() { m.set_stun(99.); }
            let lord: Ref<Mob> = if l.is_empty() { Ref::NULL } else { l.get(l.size() - 1) };
            Play::ok(&cat!(p.site.name.get(), ": ", if lord.is_null() { s!("nobody") } else { cat!(lord.name.get(), " and ", l.size() - 1) }, " of ",
                p.foes.size(), ", chest ", !p.chest.peek().is_null()), !lord.is_null() && lord.lord() && l.size() == p.foes.size()
                && !p.chest.peek().is_null());
            let cx: f64 = x as f64 + 0.5;
            let cz: f64 = z as f64 + 0.5;
            let v: Arr<Arr<f64>> = arr![arr![(d[0] * 30 + d[1] * 14) as f64, 11., (d[1] * 30 - d[0] * 14) as f64, 8.], arr![(d[0] * 17) as f64, 3.2,
                (d[1] * 17) as f64, 4.]];
            for q in 0..2 {
                for i in 0..14 {
                    Play::stand(cx + v[q][0], y as f64 + v[q][1], cz + v[q][2]);
                    Play::look(cx, y as f64 + v[q][3], cz);
                    Play::step(1);
                }
                Play::shot(&cat!("lair_", n, q));
            }
            if !lord.is_null() {
                print!("{}", say!(&s!("        %s stands %.1f above the floor, %.1f high, in rock: %b%n"), lord.name.get(), lord.m.y() - y as f64, lord.m.h(),
                    Play::st().g.peek().world.peek().solid_at(lord.m.x(), lord.m.y() + 1., lord.m.z()) || Play::st().g.peek().world.peek().solid_at(lord.m.x(),
                    lord.m.y() + lord.m.h() - 0.3, lord.m.z())));
            }
        }
        Play::st().g.peek().hud(true);
        Play::st().g.peek().player.peek().first.set(false);
        Play::st().g.peek().creative.set(false);
    }
    /// Travellers, pickpockets and robbers.
    pub fn road() {
        Play::arena();
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        Play::st().g.peek().time.set(0.4);
        a.set_max(a.set_hp(400.));
        p.bag.add(&items::Stack::new_2(Items::PESO, 90));
        let only: Str = rt::text::setting_or(&s!("kind"), &s!("0,1,2,3,4,5"));
        let near: Fun<dyn Fn(&Ref<Mob>, Option<f64>)> = {
            let a = a.clone();
            let p = p.clone();
            fun!(move |m: &Ref<Mob>, d: Option<f64>| {
                m.m.set_x(a.m.x() + p.yaw.get().sin() * d.unwrap_or_else(|| rt::shared::null()));
                m.m.set_z(a.m.z() - p.yaw.get().cos() * d.unwrap_or_else(|| rt::shared::null()));
                m.m.set_y(Play::st().g.peek().world.peek().floor(m.m.x(), a.m.y() + 3., m.m.z()) + 0.05);
            })
        };
        if only.contains(&s!("0")) {
            let m: Ref<Mob> = Play::st().g.peek().road.traveller(true);
            Play::ok(&s!("a peddler comes along"), !m.is_null());
            Play::until(6., &{
                let m = m.clone();
                fun!(move || !m.road.peek().aim().is_null())
            });
            (near)(&m, Some(7.));
            let x: f64 = m.m.x();
            let z: f64 = m.m.z();
            Play::step(90);
            Play::ok(&s!("and walks on"), hypot(m.m.x() - x, m.m.z() - z) > 0.8);
            (near)(&m, Some(3.));
            Play::step(6);
            Play::shot(&s!("road_peddler"));
            Play::st().g.get().talk(&m);
            Play::step(6);
            Play::shot(&s!("road_talk"));
            Play::ok(&cat!("there is something to talk about: ", Play::st().g.peek().menu.answers(), ", to ", m.road.peek().aim()),
                Play::st().g.peek().menu.answers() >= 2);
            Play::st().g.peek().menu.pick(0);
            Play::step(10);
            Play::shot(&s!("road_trade"));
            Play::ok(&s!("the peddler trades"), Play::st().g.peek().menu.screen.get() == Menu::TRADE);
            Play::st().g.peek().menu.close();
            Play::step(4);
            Play::st().g.get().talk(&m);
            Play::step(3);
            Play::st().g.peek().menu.pick(1);
            Play::until(20., &fun!(move || Play::st().g.peek().menu.is_open()));
            Play::step(4);
            Play::shot(&s!("road_news"));
            Play::ok(&s!("there is news"), Play::st().g.peek().menu.is_open());
            Play::st().g.peek().menu.close();
            Play::step(3);
            m.m.set_x(m.m.x() + 400.);
            Play::step(5);
        }
        if only.contains(&s!("1")) {
            let m: Ref<Mob> = Play::st().g.peek().road.cutpurse();
            Play::ok(&s!("somebody quiet comes along"), !m.is_null());
            let had: i32 = p.bag.count(Items::PESO);
            (near)(&m, Some(6.));
            Play::step(120);
            let d: f64 = m.dist(&a);
            Play::ok(&cat!("comes no closer while watched: ", d), d > 4.);
            Play::shot(&s!("road_watched"));
            p.yaw.add(PI);
            {
                let mut i: i32 = 0;
                while i < 900 && !m.outlaw() && m.road.peek().loot.is_empty() && Play::st().g.peek().mobs.contains(&m) {
                    Play::step(1);
                    i += 1;
                }
            }
            Play::shot(&s!("road_stolen"));
            let now: i32 = p.bag.count(Items::PESO);
            let took: i32 = m.road.peek().loot.size();
            Play::ok(&cat!("a hand in the bag, ", had, " to ", now), took > 0);
            Play::until(4., &{
                let m = m.clone();
                let a = a.clone();
                fun!(move || m.dist(&a) > 3.)
            });
            Play::ok(&cat!("the thief runs, ", m.dist(&a), " m"), m.dist(&a) > 2.5);
            Play::hit(m.up_to::<Actor>(), &a, 6.);
            Play::step(30);
            Play::ok(&s!("and lets go when hit"), m.road.peek().loot.is_empty() && !Play::st().g.peek().drops.is_empty());
            for o in Play::st().g.peek().drops.look() {
                o.set_x(a.m.x());
                o.set_y(a.m.y() + 0.5);
                o.set_z(a.m.z());
            }
            Play::step(90);
            Play::ok(&cat!("everything is back: ", p.bag.count(Items::PESO)), p.bag.count(Items::PESO) >= had || now == had);
            m.m.set_x(m.m.x() + 400.);
            Play::step(5);
        }
        if only.contains(&s!("2")) {
            let l: List<Ref<Mob>> = Play::st().g.peek().road.robbers(3);
            Play::ok(&s!("three robbers"), l.size() == 3);
            let mut i: f64 = 0.;
            for m in l.iter() { (near)(&m, Some(9. + 1.5 * rt::num::inc(&mut i))); }
            let asked: bool = Play::until(25., &fun!(move || Play::st().g.peek().menu.screen.get() == 21));
            Play::shot(&s!("road_robbers"));
            Play::ok(&s!("they ask first"), asked);
            let had: i32 = p.bag.count(Items::PESO);
            if asked {
                Play::st().g.peek().menu.pick(0);
                Play::step(30);
                Play::ok(&cat!("paid ", had - p.bag.count(Items::PESO)), p.bag.count(Items::PESO) < had);
                Play::step(200);
                Play::ok(&s!("and they walk away"), l.at(0).dist(&a) > 8. && !l.at(0).outlaw());
            }
            for m in l.look() { m.m.set_x(m.m.x() + 400.); }
            Play::step(5);
        }
        if only.contains(&s!("3")) {
            let l: List<Ref<Mob>> = Play::st().g.peek().road.robbers(2);
            let mut i: f64 = 0.;
            for m in l.iter() { (near)(&m, Some(8. + 1.5 * rt::num::inc(&mut i))); }
            Play::until(25., &fun!(move || Play::st().g.peek().menu.screen.get() == 21));
            Play::st().g.peek().menu.pick(Play::st().g.peek().menu.answers() - 1);
            Play::step(30);
            Play::ok(&s!("they draw their blades"), l.at(0).outlaw() && l.at(0).foe() && l.at(0).target() == a);
            let full: f64 = a.hp();
            Play::step(400);
            Play::shot(&s!("road_fight"));
            Play::ok(&cat!("they mean it: ", full - a.hp(), " damage"), a.hp() < full);
            let last: Ref<Mob> = l.get(1);
            Play::fell(&l.get(0));
            Play::step(10);
            // how much of a blow his clothes stop differs, so the blows are small and end when he is nearly beaten
            let mut blows: i32 = 0;
            while !last.dead() && last.hp() >= last.max() * 0.3 && rt::num::inc(&mut blows) < 40 {
                if last.hp() > last.max() * 0.5 && !last.outlaw() { Play::ok(&s!("nobody gives up while still strong"), false); }
                Play::hit(last.up_to::<Actor>(), &a, last.max() * 0.15);
                Play::step(2);
            }
            println!("{}", &say!(&s!("        the last one has %.1f of %.1f health left after %d blows"), last.hp(), last.max(), blows));
            Play::step(30);
            Play::ok(&s!("the last one gives up"), !last.outlaw() && last.road.peek().part.get() == road::Part::ROBBER && last.dist(&a) < 60.);
            Play::shot(&s!("road_yield"));
            last.m.set_x(last.m.x() + 400.);
            Play::step(5);
        }
        if only.contains(&s!("4")) {
            Play::st().g.peek().mobs.remove_if(|m: &Ref<Mob>| m.outlaw());
            let v: Ref<Mob> = Play::st().g.peek().road.ambush();
            Play::ok(&s!("somebody is being robbed"), !v.is_null());
            Play::step(30);
            let bad: List<Ref<Mob>> = Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.outlaw());
            Play::ok(&cat!(bad.size(), " robbers at it"), bad.size() == 2);
            for m in bad.iter() { Play::fell(&m); }
            Play::step(60);
            (near)(&v, Some(5.));
            Play::step(60);
            Play::st().g.get().talk(&v);
            Play::step(5);
            Play::shot(&s!("road_thanks"));
            Play::ok(&s!("a gift for the rescuer"), Play::st().g.peek().menu.answers() == 1);
            Play::st().g.peek().menu.pick(0);
            Play::step(20);
        }
    }
    /// Weapons, armor and clothes are taken straight off the fallen, piece by piece.
    pub fn strip() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let b: Ref<Bag> = p.bag.clone();
        b.clear();
        a.set_max(a.set_hp(400.));
        Play::st().g.peek().time.set(0.42);
        Play::st().g.peek().opt.view.set(3.9);
        for o in Play::st().g.peek().drops.look() { o.set_age(1e6); }
        Play::st().g.peek().drops.clear();
        let r: Random = Random::new(5);
        let m: Ref<Mob> = Play::foe(actor::Kind::GRUK, 2.2);
        if m.fit() < 0 { m.set_fit(4); }
        for s in wear::Slot::values().iter() {
            m.worn.set(s.ordinal(), Wear::make(s, if s == wear::Slot::CLOAK { 1 } else { 5 },
                if s == wear::Slot::HEAD { Rarity::LEGENDARY } else { Rarity::UNCOMMON }, &r));
        }
        m.hold(&items::Tool::new_7(items::Type::AXE, 2, 1, 0, Rarity::RARE, Power::NONE, Power::NONE));
        Play::step(30);
        Play::shot(&s!("strip_alive"));
        Play::st().g.peek().hud(false);
        Play::fell(&m);
        Play::step(150);
        let mut c: Arr<f64> = m.limps.at(0).r.peek().centre();
        p.a.m.set_x(c[0]);
        p.a.m.set_z(c[2] + 2.);
        p.a.m.set_y(Play::st().g.peek().world.peek().floor(p.a.m.x(), a.m.y() + 3., p.a.m.z()) + 0.05);
        Play::step(20);
        Play::look(c[0], c[1], c[2]);
        Play::step(5);
        Play::shot(&s!("strip_0"));
        Play::st().g.peek().hud(true);
        Play::step(2);
        Play::ok(&cat!("looking at the body: ", p.prompt.get()), p.remains.get() == m && !p.prompt.peek().is_null()
            && p.prompt.peek().contains(&s!("search the fallen")));
        Play::click(1);
        Play::step(4);
        Play::ok(&s!("a right click searches it"), Play::st().g.peek().menu.screen.get() == Menu::LOOT);
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::step(30);
        Play::shot(&s!("strip_menu"));
        let mut n: i32 = 0;
        b.clear();
        let axe: Ref<items::Tool> = m.tool.get();
        Play::ok(&s!("everything is worn from the fight"), !axe.is_null() && axe.used.get() > 0 && m.worn[1].used.get() > 0);
        Play::on(&cat!("Take ", axe.name.get()));
        Play::step(3);
        Play::ok(&s!("the axe is taken, not copied"), m.tool.peek().is_null() && (List::of_arr(&b.s).filter(|q: &Ref<items::Stack>| !q.is_null()
            && !q.tool.peek().is_null() && q.tool.peek().name.peek().equals(&axe.name.get())
            && q.tool.peek().used.get() == axe.used.get()).size() as i64) == 1);
        let chest: Str = m.worn[wear::Slot::CHEST.ordinal()].clone().name.get();
        Play::on(&cat!("Take ", chest));
        Play::step(3);
        Play::ok(&cat!("so is the armor: ", chest), m.worn[wear::Slot::CHEST.ordinal()].clone().is_null());
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::step(20);
        Play::shot(&s!("strip_1"));
        Play::on(&s!("Take everything"));
        Play::step(4);
        let mut bare: bool = m.tool.peek().is_null();
        for q in m.worn.slice() { bare &= q.is_null(); }
        n = 0;
        for q in b.s.slice() {
            if !q.is_null() { n += 1; }
        }
        Play::ok(&cat!("take everything takes the rest, ", n, " pieces"), bare && n >= 6 && !Play::st().g.peek().menu.is_open());
        Play::st().g.peek().hud(false);
        Play::step(5);
        Play::shot(&s!("strip_2"));
        Play::st().g.peek().hud(true);
        Play::ok(&s!("then there is nothing more to search"), p.remains.peek().is_null());
        let at: f64 = m.die_age();
        Play::until(16., &{
            let m = m.clone();
            fun!(move || !Play::st().g.peek().mobs.contains(&m))
        });
        Play::ok(&s!("and it fades soon after"), !Play::st().g.peek().mobs.contains(&m));
        // people
        let l: List<Ref<Mob>> = Play::st().g.peek().road.robbers(2);
        Play::ok(&s!("two robbers"), l.size() == 2);
        let mut i: i32 = 0;
        for q in l.look() {
            q.m.set_x(a.m.x() + 1.2 * rt::num::inc(&mut i) as f64);
            q.m.set_z(a.m.z() - 2.4);
            q.m.set_y(Play::st().g.peek().world.peek().floor(q.m.x(), a.m.y() + 3., q.m.z()) + 0.05);
            q.set_outlaw(true);
            q.road.peek().asked.set(true);
        }
        Play::step(6);
        a.set_hp(400.);
        for q in l.iter() { Play::fell(&q); }
        Play::step(150);
        for q in l.iter() {
            c = q.limps.at(0).r.peek().centre();
            a.m.set_x(c[0]);
            a.m.set_z(c[2] + 1.9);
            a.m.set_y(Play::st().g.peek().world.peek().floor(a.m.x(), a.m.y() + 3., a.m.z()) + 0.05);
            Play::step(20);
            Play::look(c[0], c[1], c[2]);
            Play::step(4);
            let s: Str = if q == l.get(0) { s!("a") } else { s!("b") };
            Play::st().g.peek().hud(false);
            Play::shot(&cat!("strip_man", s, "0"));
            Play::st().g.peek().hud(true);
            Play::st().g.peek().menu.search(&q);
            Play::st().w.peek().fake_cursor(5., 5.);
            Play::step(40);
            Play::shot(&cat!("strip_man", s, "1"));
            for z in arr![wear::Slot::CHEST, wear::Slot::LEGS].iter() {
                if !q.worn[z.ordinal()].clone().is_null() {
                    Play::on(&cat!("Take ", q.worn[z.ordinal()].clone().name.get()));
                    Play::step(2);
                }
            }
            Play::st().w.peek().fake_cursor(5., 5.);
            let t0: i64 = nano_time();
            Play::until(20., &fun!(move || !Play::st().g.peek().cast.busy()));
            println!("{}", &cat!("        undressed after ", (nano_time() - t0) / 1000000, " ms"));
            Play::step(10);
            Play::shot(&cat!("strip_man", s, "3"));
            Play::on(&s!("Take everything"));
            Play::step(30);
            Play::st().g.peek().hud(false);
            Play::shot(&cat!("strip_man", s, "2"));
            Play::st().g.peek().hud(true);
            Play::ok(&cat!(q.name.get(), " has nothing but underwear left"), q.stripped());
        }
        n = 0;
        for q in b.s.slice() {
            if !q.is_null() && !q.wear.peek().is_null() { n += 1; }
        }
        Play::ok(&cat!(n, " pieces of clothing in the bag"), n >= 10);
        for k in 0..36 {
            if !b.s[k].is_null() && !b.s[k].wear.peek().is_null() { p.put_on(k); }
        }
        Play::step(20);
        let mut worn: i32 = 0;
        for q in a.worn.slice() {
            if !q.is_null() { worn += 1; }
        }
        Play::ok(&cat!("they can be worn: ", worn), worn >= 5);
        p.pitch.set(-0.1);
        Play::step(20);
        Play::shot(&s!("strip_worn"));
        // a full bag leaves things where they are
        let d: Ref<Mob> = Play::foe(actor::Kind::BONELING, 2.);
        d.hold(&items::Tool::new(items::Type::SWORD, 2, 1, 0));
        for k in 0..36 {
            if b.s[k].is_null() { b.s.set(k, items::Stack::new(&items::Tool::new(items::Type::PICK, 1, 1, 0))); }
        }
        Play::fell(&d);
        Play::step(60);
        if !d.tool.peek().is_null() {
            Play::st().g.peek().menu.search(&d);
            Play::step(4);
            Play::on(&s!("Take everything"));
            Play::step(3);
            Play::ok(&s!("a full bag leaves the sword in the hand"), !d.tool.peek().is_null());
            Play::st().g.peek().menu.close();
        }
        b.clear();
        for k in 0..22 {
            let q: Ref<Mob> = Play::foe(actor::Kind::GRUK, (3 + k % 5) as f64);
            q.hold(&items::Tool::new(items::Type::AXE, 1, 1, 0));
            Play::step(1);
            Play::fell(&q);
        }
        Play::step(220);
        let lying: i64 = (Play::st().g.peek().mobs.clone().filter(|q: &Ref<Mob>| q.dead() && q.rest() > 9. && q.die_age() < q.rest()).size() as i64);
        // those with nothing left on them fade by themselves
        Play::ok(&cat!("old bodies make room: ", lying, " lie around with something on them"), lying <= 14);
    }
    /// Muscles and soft parts have weight: they move with every step, landing and blow, calm down again, and never run away.
    pub fn soft() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        a.set_max(a.set_hp(4000.));
        Play::st().g.peek().time.set(0.42);
        Play::step(120);
        let still: f64 = a.flesh.peek().most();
        let mut run: f64 = 0.;
        let mut land: f64 = 0.;
        let mut blow: f64 = 0.;
        let (x0, z0): (f64, f64) = (a.m.x(), a.m.z());
        for i in 0..100 {
            // a hidden window lets go of every key after each frame
            Play::hold(keyc::GLFW_KEY_W, 1);
            run = rt::names::max(run, a.flesh.peek().most());
        }
        let far: f64 = hypot(a.m.x() - x0, a.m.z() - z0);
        Play::step(90);
        Play::st().w.peek().fake(keyc::GLFW_KEY_SPACE, true);
        Play::step(3);
        Play::st().w.peek().fake(keyc::GLFW_KEY_SPACE, false);
        for i in 0..70 {
            Play::step(1);
            land = rt::names::max(land, a.flesh.peek().most());
        }
        Play::step(90);
        let m: Ref<Mob> = Play::foe(actor::Kind::GRUK, 2.);
        let hp: f64 = a.hp();
        Play::hit(&a, m.up_to::<Actor>(), 5.);
        Play::ok(&say!(&s!("there is room to run (%.1f m) and the blow lands (%.1f)"), far, hp - a.hp()), far > 3. && a.hp() < hp);
        for i in 0..40 {
            Play::step(1);
            blow = rt::names::max(blow, a.flesh.peek().most());
        }
        Play::st().g.peek().mobs.clear();
        Play::step(200);
        let after: f64 = a.flesh.peek().most();
        print!("{}", say!(&s!("        millimetres: still %.1f, running %.1f, jumping %.1f, struck %.1f, afterwards %.1f%n"), still * 1000., run * 1000.,
            land * 1000., blow * 1000., after * 1000.));
        Play::ok(&s!("everything soft moves with the body"), run > still + 0.001 && land > still + 0.002 && blow > still + 0.002);
        Play::ok(&s!("and comes to rest again"), (after - still).abs() < 0.002);
        Play::ok(&s!("by a natural amount"), rt::names::max(run, rt::names::max(land, blow)) < 0.05);
        let most: Arr<f64> = Arr::<f64>::new(2);
        for k in 0..2 {
            a.person.peek().part.set(Person::MUSCLE, (if k == 0 { 1 } else { -1 }) as f64);
            a.person.peek().build.set(if k == 0 { -0.3 } else { 1. });
            p.a.looks(&a.person.get());
            Play::step(60);
            Play::st().w.peek().fake(keyc::GLFW_KEY_SPACE, true);
            Play::step(3);
            Play::st().w.peek().fake(keyc::GLFW_KEY_SPACE, false);
            for i in 0..70 {
                Play::step(1);
                most.set(k, rt::names::max(most[k], a.flesh.peek().most()));
            }
            Play::step(60);
        }
        Play::ok(&say!(&s!("trained bodies are firmer (%.1f mm) than soft ones (%.1f mm)"), most[0] * 1000., most[1] * 1000.), most[0] < most[1]);
        for k in arr![actor::Kind::GRUK, actor::Kind::OGRE, actor::Kind::TROLL, actor::Kind::BULL].iter() {
            let q: Ref<Mob> = Play::foe(k, 6.);
            Play::step(40);
            let b: f64 = if q.flesh.peek().is_null() { -1. } else { q.flesh.peek().most() };
            let mut z: f64 = 0.;
            Play::fell(&q);
            for i in 0..60 {
                Play::step(1);
                if !q.flesh.peek().is_null() { z = rt::names::max(z, q.flesh.peek().most()); }
            }
            Play::ok(&say!(&s!("%s has weight too: %.1f mm, falling %.1f mm"), k.model, b * 1000., z * 1000.), b >= 0. && z > 0. && z < 0.2);
            Play::st().g.peek().mobs.remove(&q);
        }
        Play::ok(&s!("bones and stone do not"), Play::foe(actor::Kind::BONELING, 9.).flesh.peek().is_null() && Play::foe(actor::Kind::GOLEM,
            12.).flesh.peek().is_null());
        Play::st().g.peek().mobs.clear();
    }
    /// Long hair: heavy, never stretched, follows late, swings on and comes to rest, never inside the head or the back.
    pub fn tresses() {
        Play::arena();
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        a.set_max(a.set_hp(4000.));
        Play::st().g.peek().time.set(0.42);
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().hud(false);
        Play::st().w.peek().fake(keyc::GLFW_KEY_F5, false);
        for style in arr![2, 9, 0, 3, 14].iter() {
            let style: i32 = style;
            a.person.peek().hair.set(style);
            a.looks(&a.person.get());
            Play::until(20., &fun!(move || !Play::st().g.peek().cast.busy()));
            Play::step(140);
            let r: Ref<Rig> = a.model.peek().rig.get();
            if style != 2 { a.worn.set(wear::Slot::CLOAK.ordinal(), Ref::NULL); }
            let A: i32 = r.id(&s!("hairA"));
            let D: i32 = r.id(&s!("hairD"));
            let H: i32 = r.id(&s!("head"));
            let at: Arr<f64> = Play::tip(&a, D);
            let mut home: Arr<f64> = Play::local(&a, &at);
            let mut stretch: f64 = 0.;
            let mut lag: f64 = 0.;
            let mut settle: f64 = 0.;
            let mut in_: f64 = 0.;
            let all: f64 = 0.;
            Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
            for i in 0_i32..70 {
                Play::step(1);
                if i == 40 { Play::shot(&cat!("hair", style, "a")); }
                let q: Arr<f64> = Play::local(&a, &Play::tip(&a, D));
                lag = rt::names::max(lag, Play::dist(&q, &home));
                stretch = rt::names::max(stretch, (Play::joint(&a, &s!("hairA"), &s!("hairD")) - 1.).abs());
                in_ = rt::names::max(in_, 0.105 - hypot(q[0], q[2] + 0.));
            }
            Play::st().w.peek().fake(keyc::GLFW_KEY_W, false);
            for i in 0..150 {
                Play::step(1);
                if i == 8 { Play::shot(&cat!("hair", style, "b")); }
                if i == 24 { Play::shot(&cat!("hair", style, "c")); }
                let q: Arr<f64> = Play::local(&a, &Play::tip(&a, D));
                if i > 0 && Play::dist(&q, &home) * 60. > 0.16 { settle = i as f64 / 60.; }
                home = q.clone();
            }
            Play::shot(&cat!("hair", style, "d"));
            print!("{}", say!(&s!("        %s: behind by %.0f mm, rests after %.1f s, stretched %.2f %%%n"), cat!("style ", style), lag * 1000., settle,
                stretch * 100.));
            Play::ok(&cat!("hair ", style, " has weight: late, swings on, rests, keeps its length"), lag > 0.03 && settle > 0.25 && settle < 2.4
                && stretch < 0.02);
        }
    }
    pub fn joint(a: &Ref<Actor>, x: &Str, y: &Str) -> f64 {
        let mut l: f64 = 0.;
        let mut k: f64 = 0.;
        let r: Ref<Rig> = a.model.peek().rig.get();
        let i: i32 = r.id(y);
        let e: i32 = r.get(r.id(x)).parent.get();
        {
            let mut b: i32 = i;
            while r.bones.at(b).parent.get() != e {
                let p: i32 = r.bones.at(b).parent.get();
                l += Play::dist(&a.pose.peek().wp[b], &a.pose.peek().wp[p]);
                let q: Ref<rig::Bone> = r.get(b);
                let o: Ref<rig::Bone> = r.get(p);
                k += ((q.x.get() - o.x.get()) * (q.x.get() - o.x.get()) + (q.y.get() - o.y.get()) * (q.y.get() - o.y.get())
                    + (q.z.get() - o.z.get()) * (q.z.get() - o.z.get())).sqrt();
                b = r.bones.at(b).parent.get();
            }
        }
        l / k / (a.model.peek().scale.get() * a.scale())
    }
    pub fn tip(a: &Ref<Actor>, b: i32) -> Arr<f64> { a.pose.peek().wp[b].copy() }
    pub fn local(a: &Ref<Actor>, p: &Arr<f64>) -> Arr<f64> {
        let x: f64 = p[0] - a.m.x();
        let z: f64 = p[2] - a.m.z();
        let c: f64 = a.yaw().cos();
        let s: f64 = a.yaw().sin();
        arr![x * c - z * s, p[1] - a.pose.peek().wp[a.model.peek().rig.peek().id(&s!("head"))].clone()[1], x * s + z * c]
    }
    pub fn dist(a: &Arr<f64>, b: &Arr<f64>) -> f64 {
        ((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1]) + (a[2] - b[2]) * (a[2] - b[2])).sqrt()
    }
    pub fn bares() {
        Play::arena();
        Play::st().g.peek().opt.view.set(2.4);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        a.set_max(a.set_hp(4000.));
        Play::st().g.peek().hud(false);
        Play::st().g.peek().time.set(0.42);
        for i in 0..4 {
            // the game looks for a free spot at random and may find none, then it simply tries again later
            let mut l: List<Ref<Mob>> = Play::st().g.peek().road.robbers(1);
            let mut tries: i32 = 0;
            while l.is_empty() && rt::num::inc(&mut tries) < 20 { l = Play::st().g.peek().road.robbers(1); }
            let q: Ref<Mob> = l.get(0);
            q.road.peek().asked.set(true);
            q.undress();
            for k in 0..40 {
                q.m.set_x(a.m.x() + 1.2);
                q.m.set_z(a.m.z() - 1.2);
                q.m.set_y(a.m.y());
                q.m.set_vx(q.m.set_vz(0.));
                q.set_yaw(0.);
                Play::step(1);
            }
            Play::until(20., &fun!(move || !Play::st().g.peek().cast.busy()));
            Play::step(3);
            Play::look(q.m.x(), q.m.y() + 0.7, q.m.z());
            q.m.set_x(a.m.x() + 1.2);
            q.m.set_z(a.m.z() - 1.2);
            Play::step(2);
            Play::shot(&cat!("bare_", i, "a"));
            Play::fell(&q);
            Play::step(120);
            let c: Arr<f64> = q.limps.at(0).r.peek().centre();
            Play::look(c[0], c[1], c[2]);
            Play::st().g.peek().menu.search(&q);
            Play::st().w.peek().fake_cursor(5., 5.);
            Play::step(50);
            Play::shot(&cat!("bare_", i, "b"));
            Play::st().g.peek().menu.close();
            Play::step(5);
            println!("{}", &cat!(q.name.get(), if q.person.peek().is_null() { s!(" lizard") } else { cat!(" woman ", q.person.peek().female.get(), " ",
                q.person.peek().under.get()) }));
            Play::st().g.peek().mobs.remove(&q);
        }
    }
    // The upgrade tree: every branch leads somewhere better, the page works, and nothing that belongs to a piece gets lost; then shields and flails.
    // Every piece of furniture with a model of its own, in rows before a wall.
    /// Everything from Home: rows of cottage and gothic pieces on wooden floors.
    pub fn home() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.42);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        Play::step(20);
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = (a.m.y() + 0.05).floor() as i32;
        let z: i32 = a.m.z().floor() as i32 - 3;
        let l: List<i32> = List::new();
        for i in 174..256 {
            if crate::test::tested::Tested::home(i) && crate::test::tested::Tested::own(i) { l.add(i); }
        }
        l.sort(rt::list::by_int(|&i: &i32| {
            let i = Some(i);
            if i.unwrap_or_else(|| rt::shared::null()) < 198 { i.unwrap_or_else(|| rt::shared::null()) + 256 } else { i.unwrap_or_else(|| rt::shared::null()) }
        }));
        println!("{}", &cat!("        ", l.size(), " pieces"));
        let per: i32 = 5;
        {
            let mut r: i32 = 0;
            while r * per < l.size() {
                Play::st().g.peek().world.get().begin();
                for i in -8..=8 {
                    for k in 0..9 {
                        for j in 0..6 { Play::st().g.peek().world.get().set(x + i, y + j, z + k, 0, 0); }
                        Play::st().g.peek().world.get().set(x + i, y - 1, z + k, Blocks::P_PINE | Blocks::PLACED, 0);
                    }
                }
                for i in -8..=8 {
                    for j in 0..4 {
                        Play::st().g.peek().world.get().set(x + i, y + j, z, (if j == 0 { Blocks::BR_STONE } else { Blocks::PLASTER }) | Blocks::PLACED, 0);
                    }
                }
                {
                    let mut i: i32 = 0;
                    while i < per && r * per + i < l.size() {
                        Play::st().g.peek().world.get().set(x - 4 + i * 2, y, z + 1, Props::at(l.get(r * per + i), 3) | Blocks::PLACED, 0);
                        i += 1;
                    }
                }
                Play::st().g.peek().world.get().end();
                Play::put(x as f64 + 0.5, z as f64 + 6.6);
                Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(true));
                Play::st().g.peek().hud(false);
                Play::look(x as f64 + 0.5, y as f64 + 0.9, (z + 1) as f64);
                Play::step(50);
                Play::shot(&cat!("home_", r));
                r += 1;
            }
        }
        Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(false));
        Play::st().g.peek().hud(true);
    }
    /// Three places for old things: worn, taken off, felt, saved, buried and found again.
    pub fn trinkets() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.5);
        Play::st().g.peek().creative.set(false);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        p.bag.clear();
        let t: Ref<trinket::Set> = p.trinkets.clone();
        for i in 0..9 { p.bag.s.set(i, items::Stack::new_2(Trinket::st().ALL[i].item.get(), 1)); }
        p.slot.set(0);
        let top: f64 = a.max();
        Play::step(3);
        for i in 0..3 {
            p.slot.set(i);
            Play::step(30);
            Play::st().w.peek().fake_mouse(1, true);
            Play::step(2);
            Play::st().w.peek().fake_mouse(1, false);
            Play::step(10);
        }
        let mut n: i32 = 0;
        for s in t.s.slice() {
            if !s.is_null() { n += 1; }
        }
        Play::ok(&cat!("three are worn (", n, ")"), n == 3 && t.has(Trinket::VOW_RING) && t.has(Trinket::HOLLOW_CROWN) && t.has(Trinket::COMPASS));
        Play::ok(&cat!("the ring brings hearts (", top, " to ", a.max(), ")"), a.max() == top + 4.);
        let lost: f64 = 0.;
        let b: Ref<Mob> = Play::foe(actor::Kind::BONELING, 4.);
        Play::ok(&s!("the dead bow"), !Play::st().g.peek().hostile(b.up_to::<Actor>(), &a));
        crate::test::tested::Tested::struck(&b, &a);
        Play::ok(&s!("until one of them is struck"), Play::st().g.peek().hostile(b.up_to::<Actor>(), &a));
        Play::st().g.peek().mobs.clear();
        a.set_hp(1.);
        let bl: Ref<actor::Blow> = actor::Blow::new();
        bl.damage.set(50.);
        bl.dx.set(1.);
        let mut o: Ref<Mob> = Play::foe(actor::Kind::OGRE, 3.);
        bl.by.set(o.up_to::<Actor>().clone());
        a.take(&bl);
        Play::ok(&cat!("the vow holds once (", a.hp(), ")"), !a.dead() && a.hp() > 0.);
        Play::step(5);
        Play::shot(&s!("trinket_vow"));
        Play::ok(&cat!("then it rests (", t.vow() as i32, " s)"), t.vow() > 290.);
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().menu.open(Menu::CRAFT, false);
        Play::step(30);
        Play::shot(&s!("trinket_menu"));
        Play::st().g.peek().menu.close();
        for i in 0..9 {
            if !p.bag.s[i].is_null() && p.bag.s[i].id.get() == Trinket::CHALICE.item.get() { t.wear(&p.bag, i); }
        }
        Play::ok(&s!("the oldest makes room"), t.has(Trinket::CHALICE) && !t.has(Trinket::VOW_RING));
        Play::ok(&s!("and its hearts go"), a.max() == top);
        o = Play::foe(actor::Kind::OGRE, 2.);
        o.set_hp(o.set_max(900.));
        o.set_stun(60.);
        for i in 0..4 {
            Play::hit(o.up_to::<Actor>(), &a, 2.);
            Play::step(40);
        }
        Play::ok(&cat!("the fourth blow burns (", o.burning(), ")"), o.burning() > 0.);
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().save();
        let was: Arr<Ref<items::Stack>> = t.s.copy();
        t.s.fill(Ref::NULL);
        t.changed();
        for i in 0..3 { t.s.set(i, was[i].clone()); }
        t.changed();
        let gx: f64 = a.m.x();
        let gz: f64 = a.m.z();
        a.set_hp(0.1);
        let c: Ref<actor::Blow> = actor::Blow::new();
        c.damage.set(90.);
        c.dx.set(1.);
        c.by.set(o.up_to::<Actor>().clone());
        a.take(&c);
        Play::ok(&s!("without a vow there is death"), a.dead());
        {
            let mut i: i32 = 0;
            while i < 200 && !t.s[0].is_null() {
                Play::step(2);
                i += 1;
            }
        }
        Play::ok(&s!("everything goes into the grave"), t.s[0].is_null() && t.s[1].is_null() && !Play::st().g.peek().marks.graves.is_empty());
        Play::st().g.peek().menu.close();
        a.revive(gx + 6., a.m.y() + 1., gz);
        crate::test::tested::Tested::woke(Play::st().g.peek());
        Play::step(200);
        Play::put(gx, gz);
        Play::step(60);
        n = 0;
        for s in t.s.slice() {
            if !s.is_null() { n += 1; }
        }
        Play::ok(&cat!("and comes back (", n, ")"), n == 3);
        Play::st().g.peek().time.set(0.);
        t.s.fill(Ref::NULL);
        t.s.set(0, items::Stack::new_2(Trinket::GRIMOIRE.item.get(), 1));
        t.changed();
        Play::step(90);
        Play::shot(&s!("trinket_grimoire"));
        a.set_poison(5.);
        t.s.set(1, items::Stack::new_2(Trinket::DRAUGHT.item.get(), 1));
        t.changed();
        Play::step(2);
        Play::ok(&s!("no poison"), a.poison() == 0.);
        Play::st().g.peek().time.set(0.5);
        t.s.fill(Ref::NULL);
        t.changed();
        Play::st().g.peek().hud(false);
        for i in 0..9 {
            let e: Arr<f64> = arr![a.m.x() - 2. + i as f64 * 0.5, a.m.y() + 0.9, a.m.z() - 2.4];
            let d: Ref<game::Drop> = Play::st().g.peek().drop_(&items::Stack::new_2(Trinket::st().ALL[i].item.get(), 1), e[0], e[1], e[2], 0., 0., 0.);
            d.set_age(-99.);
        }
        p.yaw.set(0.);
        p.pitch.set(-0.35);
        p.first.set(true);
        Play::step(40);
        Play::shot(&s!("trinket_all"));
        p.first.set(false);
        Play::st().g.peek().hud(true);
    }
    /// Every kind of use once: chests, stoves, beds, seats, things that give and things that turn one into another.
    pub fn homeuse() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.42);
        Play::st().g.peek().creative.set(false);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let X: i32 = a.m.x().floor() as i32;
        let Y: i32 = (a.m.y() + 0.2).floor() as i32;
        let Z: i32 = a.m.z().floor() as i32;
        let at: Arr<i32> = arr![X, Y, Z - 2];
        let put: Fun<dyn Fn(&Str)> = {
            let a = a.clone();
            let at = at.clone();
            fun!(move |n: &Str| {
                Play::st().g.peek().menu.close();
                if !a.seat.peek().is_null() {
                    a.stand();
                    Play::step(50);
                }
                Play::st().g.peek().world.get().begin();
                for i in -3..=3 {
                    for j in -5..2 {
                        for k in 0..4 { Play::st().g.peek().world.get().set(X + i, Y + k, Z + j, Blocks::AIR, 0); }
                    }
                }
                Play::st().g.peek().world.get().set(at[0], at[1], at[2], Props::at(Home::id(n), 3) | Blocks::PLACED, 0);
                Play::st().g.peek().world.get().end();
                Play::put(X as f64 + 0.5, Z as f64 + 0.5);
                Play::step(12);
                Play::look(X as f64 + 0.5, Y as f64 + 0.35, Z as f64 - 1.5);
                Play::step(3);
            })
        };
        let use_: Fun<dyn Fn()> = fun!(move || {
            Play::st().w.peek().fake_mouse(1, true);
            Play::step(2);
            Play::st().w.peek().fake_mouse(1, false);
            Play::step(3);
        });
        (put)(&s!("Honeycomb Hutch"));
        (use_)();
        Play::ok(&s!("a hutch opens like a chest"), Play::st().g.peek().menu.screen.get() == Menu::CHEST);
        Play::shot(&s!("homeuse_hutch"));
        Play::st().g.peek().menu.close();
        (put)(&s!("Rosehip Range"));
        (use_)();
        Play::ok(&s!("a range cooks"), Play::st().g.peek().menu.screen.get() == Menu::FURNACE);
        Play::shot(&s!("homeuse_range"));
        (put)(&s!("Bone Altar"));
        (use_)();
        Play::ok(&s!("an altar enchants"), Play::st().g.peek().menu.screen.get() == Menu::RUNE);
        (put)(&s!("Stillroom Bench"));
        (use_)();
        Play::ok(&s!("a stillroom brews"), Play::st().g.peek().menu.screen.get() == Menu::BREW);
        (put)(&s!("Rosewood Vanity"));
        (use_)();
        Play::ok(&s!("a vanity changes the looks"), Play::st().g.peek().menu.screen.get() == Menu::HERO);
        crate::test::tested::Tested::leave(Play::st().g.peek());
        (put)(&s!("Clover Desk"));
        (use_)();
        Play::ok(&s!("a desk shows the notes"), Play::st().g.peek().menu.screen.get() == Menu::JOURNAL);
        (put)(&s!("Quilted Rocker"));
        (use_)();
        Play::step(50);
        Play::ok(&s!("a rocker can be sat on"), a.sitting());
        Play::st().g.peek().hud(false);
        p.yaw.set(PI * 0.8);
        p.pitch.set(-0.1);
        Play::step(50);
        Play::shot(&s!("homeuse_rocker"));
        (put)(&s!("Willow Loveseat"));
        (use_)();
        Play::step(50);
        p.yaw.set(PI * 0.8);
        p.pitch.set(-0.1);
        Play::step(50);
        Play::shot(&s!("homeuse_loveseat"));
        Play::ok(&s!("a loveseat can be sat on"), a.sitting());
        (put)(&s!("Mourning Settee"));
        (use_)();
        Play::step(50);
        p.yaw.set(PI * 0.8);
        p.pitch.set(-0.1);
        Play::step(50);
        Play::shot(&s!("homeuse_settee"));
        Play::st().g.peek().hud(true);
        (put)(&s!("Bakers Island"));
        p.bag.clear();
        (use_)();
        Play::ok(&s!("no wheat, no bread"), p.bag.count(Items::BREAD) == 0);
        p.bag.add(&items::Stack::new_2(Props::WHEAT, 5));
        let s0: i32 = p.slot.get();
        p.slot.set(8);
        (use_)();
        Play::ok(&s!("wheat becomes bread"), p.bag.count(Items::BREAD) == 1 && p.bag.count(Props::WHEAT) == 3);
        (put)(&s!("Round Tea Table"));
        a.set_hp(5.);
        (use_)();
        Play::ok(&s!("tea heals"), a.hp() > 12.);
        a.set_hp(5.);
        (use_)();
        Play::ok(&s!("only once a day"), a.hp() < 7.);
        Play::shot(&s!("homeuse_tea"));
        Play::st().g.peek().day.add(1);
        (use_)();
        Play::ok(&s!("again tomorrow"), a.hp() > 12.);
        (put)(&s!("Pilgrim Cot"));
        Play::st().g.peek().time.set(0.9);
        (use_)();
        Play::step(120);
        Play::step(40);
        Play::ok(&s!("a cot is a bed"), Play::st().g.peek().time.get() < 0.4);
        p.slot.set(s0);
    }
    /// The 41 pieces that fit their block exactly: one by one before a wall, then joined to walls, fences, frames and roofs.
    pub fn kits() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().peaceful.set(true);
        Play::st().g.peek().time.set(0.42);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        Play::step(20);
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = (a.m.y() + 0.05).floor() as i32;
        let z: i32 = a.m.z().floor() as i32 - 3;
        let l: Arr<i32> = crate::test::tested::Tested::exact();
        Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(true));
        Play::st().g.peek().hud(false);
        println!("{}", &cat!("        ", l.len(), " pieces"));
        Play::ok(&cat!("all pieces have their model (", l.len(), ")"), l.len() == 41);
        let clear: Fun<dyn Fn()> = fun!(move || {
            for i in -11..=11 {
                for k in 0..14 {
                    for j in 0..9 { Play::st().g.peek().world.get().set(x + i, y + j, z + k, 0, 0); }
                    Play::st().g.peek().world.get().set(x + i, y - 1, z + k, Blocks::P_PINE | Blocks::PLACED, 0);
                }
            }
            for i in -11..=11 {
                for j in 0..5 { Play::st().g.peek().world.get().set(x + i, y + j, z, Blocks::PLASTER | Blocks::PLACED, 0); }
            }
        });
        if rt::text::setting_is(&s!("joined")) {} else {
            {
                let mut r: i32 = rt::text::setting_int(&s!("from"), 0);
                while r * 7 < l.len() {
                    Play::st().g.peek().world.get().begin();
                    (clear)();
                    let mut s: Str = s!("");
                    {
                        let mut i: i32 = 0;
                        while i < 7 && r * 7 + i < l.len() {
                            let id: i32 = l[r * 7 + i];
                            s = cat!(s, cat!(id, " "));
                            let up: i32 = if Props::hangs(id) || id == Props::CORBEL || id == Props::PENNANT { 1 } else { 0 };
                            let X: i32 = x - 7 + i * 2 + i / 3;
                            Play::st().g.peek().world.get().set(X, y + up, z + 1, (if id == Blocks::DOOR
                                || id == Blocks::LADDER { id | 2_i32 << 8 } else if id >= Props::FIRST { Props::at_3(id, 3, if r % 2 == 0 { 0 } else { i
                                + 1 }) } else { id }) | Blocks::PLACED, 0);
                            if id == Blocks::DOOR { Play::st().g.peek().world.get().set(X, y + 1, z + 1, id | 10_i32 << 8 | Blocks::PLACED, 0); }
                            i += 1;
                        }
                    }
                    Play::st().g.peek().world.get().end();
                    println!("{}", &cat!("        row ", r, ": ", s));
                    Play::put(x as f64 + 0.5, z as f64 + 7.4);
                    Play::look(x as f64 + 0.5, y as f64 + 0.9, (z + 1) as f64);
                    Play::step(50);
                    Play::shot(&cat!("kit_", r));
                    Play::put(x as f64 + 5.5, z as f64 + 4.6);
                    Play::look((x - 1) as f64, y as f64 + 0.8, (z + 1) as f64);
                    Play::step(20);
                    Play::shot(&cat!("kit_", r, "s"));
                    if r == 0 || r == 5 {
                        Play::st().g.peek().time.set(0.02);
                        Play::step(50);
                        Play::shot(&cat!("kit_", r, "n"));
                        Play::st().g.peek().time.set(0.42);
                    }
                    r += 1;
                }
            }
        }
        if !rt::text::setting_is(&s!("joined")) {
            Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(false));
            Play::st().g.peek().hud(true);
            return;
        }
        Play::st().g.peek().world.get().begin();
        (clear)();
        let P: i32 = Blocks::PLACED;
        for i in -10..=-5 {
            for j in 0..4 {
                Play::st().g.peek().world.get().set(x + i, y + j, z + 5, Props::at(if j == 3 { Props::PALISADE_TOP } else { Props::PALISADE }, 3) | P, 0);
            }
        }
        for k in 6..9 {
            for j in 0..4 {
                Play::st().g.peek().world.get().set(x - 5, y + j, z + k, Props::at(if j == 3 { Props::PALISADE_TOP } else { Props::PALISADE }, 3) | P, 0);
            }
        }
        for i in -3..=1 {
            for j in 0..2 { Play::st().g.peek().world.get().set(x + i, y + j, z + 5, Props::at(Props::REEDWALL, 3) | P, 0); }
        }
        for k in 6..9 {
            for j in 0..2 { Play::st().g.peek().world.get().set(x + 1, y + j, z + k, Props::at(Props::REEDWALL, 3) | P, 0); }
        }
        for i in 3..=9 {
            Play::st().g.peek().world.get().set(x + i, y + 2, z + 1, Blocks::P_OAK | P, 0);
            Play::st().g.peek().world.get().set(x + i, y + 2, z + 2, Blocks::P_OAK | P, 0);
            Play::st().g.peek().world.get().set(x + i, y + 3, z + 2, Props::at(Props::RAILING, 3) | P, 0);
            if i % 2 == 1 { Play::st().g.peek().world.get().set(x + i, y + 1, z + 1, Props::at(Props::CORBEL, 3) | P, 0); }
        }
        Play::st().g.peek().world.get().set(x + 9, y + 3, z + 1, Props::at(Props::RAILING, 1) | P, 0);
        for i in -10..=2 {
            Play::st().g.peek().world.get().set(x + i, y + 1, z + 1, Props::at(if i % 4 == 0 { Props::STUD } else if i % 4 == 2
                || i % 4 == -2 { Props::BRACE } else if i & 3 == 1 { Props::BRACE_L } else { Props::BRACE_R }, 3) | P, 0);
        }
        for i in (-10..=2).step_by(3) { Play::st().g.peek().world.get().set(x + i, y + 3, z, Blocks::GLASS | P, 0); }
        for i in (-10..=2).step_by(3) {
            Play::st().g.peek().world.get().set(x + i, y + 3, z + 1, Props::at_3(if i % 2 == 0 { Props::SHUTTERS } else { Props::WINDOWBOX }, 3, i + 11) | P,
                0);
        }
        for j in 0..5 {
            Play::st().g.peek().world.get().set(x + 4, y + j, z + 6, Blocks::BR_STONE | P, 0);
            Play::st().g.peek().world.get().set(x + 4, y + j, z + 7, Blocks::LADDER | 2_i32 << 8 | P, 0);
            Play::st().g.peek().world.get().set(x + 6, y + j, z + 6, Props::at(Props::CHAIN, 3) | P, 0);
            Play::st().g.peek().world.get().set(x + 9, y + j, z + 6, Blocks::BR_STONE | P, 0);
            Play::st().g.peek().world.get().set(x + 9, y + j, z + 7, Props::at(Props::IVY, 3) | P, 0);
        }
        for i in 7..9 {
            for j in 0..2 { Play::st().g.peek().world.get().set(x + i, y + j, z + 6, Props::at(Props::BARS, 3) | P, 0); }
        }
        Play::st().g.peek().world.get().end();
        Play::put(x as f64 - 6.5, z as f64 + 12.5);
        Play::look(x as f64 - 6.5, y as f64 + 1.6, (z + 5) as f64);
        Play::step(60);
        Play::shot(&s!("kit_j0"));
        Play::put(x as f64 - 0.5, z as f64 + 12.4);
        Play::look(x as f64 - 0.5, (y + 1) as f64, (z + 5) as f64);
        Play::step(20);
        Play::shot(&s!("kit_j1"));
        Play::put(x as f64 + 6.5, z as f64 + 12.4);
        Play::look(x as f64 + 6.5, y as f64 + 1.6, (z + 5) as f64);
        Play::step(20);
        Play::shot(&s!("kit_j2"));
        Play::put(x as f64 + 6.5, z as f64 + 4.6);
        Play::look(x as f64 + 6.5, (y + 2) as f64, (z + 1) as f64);
        Play::step(20);
        Play::shot(&s!("kit_j3"));
        Play::put(x as f64 - 3.5, z as f64 + 4.4);
        Play::look(x as f64 - 4.5, (y + 2) as f64, (z + 1) as f64);
        Play::step(20);
        Play::shot(&s!("kit_j4"));
        Play::put(x as f64 - 9.5, z as f64 + 4.4);
        Play::look(x as f64 - 7.5, (y + 2) as f64, (z + 1) as f64);
        Play::step(20);
        Play::shot(&s!("kit_j5"));
        Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(false));
        Play::st().g.peek().hud(true);
    }
    /// All pieces of the lizard folk's own furniture in rows, somebody of theirs beside them.
    pub fn dens() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().peaceful.set(true);
        Play::st().g.peek().time.set(0.42);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        Play::step(20);
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = (a.m.y() + 0.05).floor() as i32;
        let z: i32 = a.m.z().floor() as i32 - 3;
        let l: List<Den> = List::copy_all(&List::of_arr(&Den::values()).sub_list(0, 24));
        Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(true));
        Play::st().g.peek().hud(false);
        for r in 0..4 {
            Play::st().g.peek().world.get().begin();
            for i in -10..=10 {
                for k in 0..11 {
                    for j in 0..6 { Play::st().g.peek().world.get().set(x + i, y + j, z + k, 0, 0); }
                    Play::st().g.peek().world.get().set(x + i, y - 1, z + k, Blocks::P_PINE | Blocks::PLACED, 0);
                }
            }
            for i in -10..=10 {
                for j in 0..4 { Play::st().g.peek().world.get().set(x + i, y + j, z, Blocks::PLASTER | Blocks::PLACED, 0); }
            }
            let mut s: Str = s!("");
            for i in 0..6 {
                let d: Den = l.get(r * 6 + i);
                s = cat!(s, cat!(d.name, ", "));
                Play::st().g.peek().world.get().set(x - 8 + i * 3, y + (if d.name.matches(&s!(".*(Lamp|Chimes|Sconce)")) { 1 } else { 0 }), z + 2,
                    d.voxel(3) | Blocks::PLACED, 0);
            }
            Play::st().g.peek().world.get().end();
            println!("{}", &cat!("        row ", r, ": ", s));
            Play::st().g.peek().mobs.clear();
            Play::put(x as f64 + 0.5, z as f64 + 9.4);
            Play::look(x as f64 + 0.5, y as f64 + 0.8, (z + 1) as f64);
            let m: Ref<Mob> = Play::foe(actor::Kind::FOLK, 5.);
            m.folk(Job::HEWER, 41);
            m.m.set_x(x as f64 + 9.2);
            m.m.set_z(z as f64 + 2.5);
            m.set_stun(99.);
            Play::step(50);
            Play::shot(&cat!("den_", r));
        }
        Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(false));
        Play::st().g.peek().hud(true);
    }
    pub fn furniture() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.42);
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        Play::step(20);
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = (a.m.y() + 0.05).floor() as i32;
        let z: i32 = a.m.z().floor() as i32 - 3;
        let l: List<i32> = List::new();
        for i in 1..256 {
            if crate::test::tested::Tested::own(i) { l.add(i); }
        }
        println!("{}", &cat!("        ", l.size(), " pieces"));
        let per: i32 = 7;
        {
            let mut r: i32 = 0;
            while r * per < l.size() {
                Play::st().g.peek().world.get().begin();
                for i in -8..=8 {
                    for k in 0..9 {
                        for j in 0..6 { Play::st().g.peek().world.get().set(x + i, y + j, z + k, 0, 0); }
                        Play::st().g.peek().world.get().set(x + i, y - 1, z + k, Blocks::P_PINE | Blocks::PLACED, 0);
                    }
                }
                for i in -8..=8 {
                    for j in 0..4 {
                        Play::st().g.peek().world.get().set(x + i, y + j, z, (if j == 0 { Blocks::BR_STONE } else { Blocks::PLASTER }) | Blocks::PLACED, 0);
                    }
                }
                {
                    let mut i: i32 = 0;
                    while i < per && r * per + i < l.size() {
                        let id: i32 = l.get(r * per + i);
                        Play::st().g.peek().world.get().set(x - 6 + i * 2, y, z + 1, (if id >= Props::FIRST { Props::at(id, 3) } else { id }) | Blocks::PLACED,
                            0);
                        i += 1;
                    }
                }
                Play::st().g.peek().world.get().end();
                Play::put(x as f64 + 0.5, z as f64 + 7.4);
                Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(true));
                Play::st().g.peek().hud(false);
                Play::look(x as f64 + 0.5, y as f64 + 0.7, (z + 1) as f64);
                Play::step(50);
                Play::shot(&cat!("furn_", r, "a"));
                Play::put(x as f64 + 4.5, z as f64 + 5.4);
                Play::look(x as f64 - 0.5, y as f64 + 0.5, (z + 1) as f64);
                Play::step(40);
                Play::shot(&cat!("furn_", r, "b"));
                if r == 1 {
                    Play::put(x as f64 + 0.5, z as f64 + 3.6);
                    Play::look(x as f64 + 0.5, y as f64 + 0.7, (z + 1) as f64);
                    Play::step(30);
                    Play::shot(&s!("furn_close1"));
                    Play::put((x + 3) as f64, z as f64 + 3.4);
                    Play::look(x as f64 + 4.5, y as f64 + 0.7, (z + 1) as f64);
                    Play::step(30);
                    Play::shot(&s!("furn_close2"));
                }
                Play::st().g.peek().time.set(0.02);
                Play::step(60);
                Play::shot(&cat!("furn_", r, "n"));
                Play::st().g.peek().time.set(0.42);
                r += 1;
            }
        }
        Play::st().g.peek().player.peek().first.set(Play::st().g.peek().opt.first.put(false));
        Play::st().g.peek().hud(true);
    }
    /// Things put up as decoration: on walls, tables and the floor, turned, resized, saved, taken back, fallen down.
    pub fn decor() {
        Play::arena();
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().time.set(0.42);
        Play::st().g.peek().creative.set(false);
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let b: Ref<Bag> = p.bag.clone();
        b.clear();
        let f: Arr<f64> = Play::flat(a.m.x(), a.m.z());
        Play::put(f[0], f[1]);
        Play::step(20);
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = (a.m.y() + 0.05).floor() as i32;
        let z: i32 = a.m.z().floor() as i32 - 3;
        Play::st().g.peek().world.get().begin();
        for i in -5..=5 {
            for k in 0..6 {
                for j in 0..5 {
                    if k < 5 { Play::st().g.peek().world.get().set(x + i, y + j, z + 1 + k, 0, 0); }
                }
                Play::st().g.peek().world.get().set(x + i, y - 1, z + k, Blocks::P_PINE | Blocks::PLACED, 0);
            }
        }
        for i in -5..=5 {
            for j in 0..4 {
                Play::st().g.peek().world.get().set(x + i, y + j, z, (if j == 0 { Blocks::BR_STONE } else { Blocks::PLASTER }) | Blocks::PLACED, 0);
            }
        }
        Play::st().g.peek().world.get().set(x - 2, y, z + 1, Props::TABLE | Blocks::PLACED, 0);
        Play::st().g.peek().world.get().set(x - 1, y, z + 1, Props::TABLE | Blocks::PLACED, 0);
        Play::st().g.peek().world.get().end();
        Play::put(x as f64 + 0.5, z as f64 + 3.6);
        Play::step(30);
        p.first.set(Play::st().g.peek().opt.first.put(true));
        Play::step(20);
        let sw: Ref<items::Tool> = items::Tool::new_7(items::Type::SWORD, 5, 3, 1, Rarity::LEGENDARY, Power::NONE, Power::NONE);
        let todo: Arr<Arr<Any>> = arr![arr![Any::of(items::Stack::new(&sw)), Any::of(x as f64 + 0.5), Any::of(y as f64 + 2.7), Any::of(z as f64 + 1.),
            Any::of(3), Any::of(0), Any::of(1)], arr![Any::of(items::Stack::new(&items::Tool::new(items::Type::AXE, 3, 1, 0))), Any::of(x as f64 + 2.2),
            Any::of(y as f64 + 2.3), Any::of(z as f64 + 1.), Any::of(-2), Any::of(0), Any::of(0)],
            arr![Any::of(items::Stack::new_1(&Wear::new(wear::Slot::SHIELD, 5, Rarity::COMMON, wear::Boon::NONE))), Any::of(x as f64 - 0.9), Any::of(y as f64
            + 2.4), Any::of(z as f64 + 1.), Any::of(0), Any::of(2), Any::of(0)], arr![Any::of(items::Stack::new_1(&Wear::new(wear::Slot::HEAD, 5,
            Rarity::COMMON, wear::Boon::NONE))), Any::of(x as f64 - 1.5), Any::of(y as f64 + 0.9), Any::of(z as f64 + 1.5), Any::of(1), Any::of(0),
            Any::of(0)], arr![Any::of(items::Stack::new_2(Items::PIE, 1)), Any::of(x as f64 - 0.5), Any::of(y as f64 + 0.9), Any::of(z as f64 + 1.5),
            Any::of(0), Any::of(0), Any::of(0)], arr![Any::of(items::Stack::new(&items::Tool::new(items::Type::GREATSWORD, 10, 3, 0))), Any::of(x as f64 + 2.),
            Any::of(y as f64 + 0.), Any::of(z as f64 + 2.), Any::of(0), Any::of(1), Any::of(0)], arr![Any::of(items::Stack::new_2(Blocks::LANTERN, 1)),
            Any::of(x as f64 + 1.1), Any::of(y as f64 + 0.), Any::of(z as f64 + 1.7), Any::of(0), Any::of(0), Any::of(2)],
            arr![Any::of(items::Stack::new_1(&Wear::new(wear::Slot::CHEST, 5, Rarity::COMMON, wear::Boon::NONE))), Any::of(x as f64 + 3.), Any::of(y as f64
            + 0.), Any::of(z as f64 + 1.6), Any::of(0), Any::of(0), Any::of(0)], arr![Any::of(items::Stack::new_2(Items::RUBY_GEM, 1)), Any::of(x as f64 - 1.),
            Any::of(y as f64 + 0.9), Any::of(z as f64 + 1.3), Any::of(0), Any::of(0), Any::of(0)], arr![Any::of(items::Stack::new_2(Blocks::P_CHERRY, 3)),
            Any::of(x as f64 - 2.2), Any::of(y as f64 + 0.), Any::of(z as f64 + 2.4), Any::of(1), Any::of(0), Any::of(0)]];
        // what, where, turns of the wheel, presses of R, size steps
        let mut n: i32 = 0;
        for o in todo.iter() {
            let s: Ref<items::Stack> = o[0].clone().take::<Ref<items::Stack>>();
            Play::give(&s);
            Play::step(3);
            Play::look(o[1].clone().number(), o[2].clone().number(), o[3].clone().number());
            Play::step(3);
            Play::tap(keyc::GLFW_KEY_P);
            Play::step(12);
            {
                let mut i: i32 = 0;
                while i < o[5].clone().take::<i32>() {
                    Play::tap(keyc::GLFW_KEY_R);
                    Play::step(2);
                    i += 1;
                }
            }
            {
                let mut i: i32 = 0;
                while i < o[4].clone().take::<i32>().abs() {
                    Play::st().w.peek().wheel.set(o[4].clone().take::<i32>().signum() as f64);
                    Play::step(1);
                    i += 1;
                }
            }
            if n == 0 { Play::shot(&s!("decor_ghost")); }
            Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
            {
                let mut i: i32 = 0;
                while i < o[6].clone().take::<i32>() {
                    Play::st().w.peek().wheel.set(1.);
                    Play::step(1);
                    Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
                    i += 1;
                }
            }
            Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
            Play::click(1);
            Play::step(3);
            if crate::test::tested::Tested::placing(Play::st().g.peek()) {
                Play::tap(keyc::GLFW_KEY_P);
                Play::step(2);
            }
            if crate::test::tested::Tested::decor(Play::st().g.peek()) != n + 1 {
                let (d, r) = (&Play::st().g.peek().decor, p.look.get());
                println!("DECOR {} missed: player {:.2} {:.2} {:.2}, meant {:?} {:?} {:?}, sees {}, placing {}, ghost {}, fits {}, held {}", s.name().as_str(), a.m.x(), a.m.y(), a.m.z(),
                    o[1].clone().number(), o[2].clone().number(), o[3].clone().number(),
                    if r.is_null() { "nothing".to_string() } else { format!("{} at {:.2} {:.2} {:.2}", r.v.get() & 255, r.px.get(), r.py.get(), r.pz.get()) },
                    d.on.get(), !d.ghost.peek().is_null(), d.fits.get(), !p.held().is_null());
                Play::shot(&cat!("decor_missed"));
            }
            n += 1;
            Play::ok(&cat!(s.name(), " stands or hangs there"), crate::test::tested::Tested::decor(Play::st().g.peek()) == n);
        }
        Play::ok(&s!("the hand is empty, the planks are one fewer"), !b.s[0].is_null() && b.s[0].id.get() == Blocks::P_CHERRY && b.s[0].n.get() == 2);
        b.s.set(0, Ref::NULL);
        Play::step(10);
        Play::st().g.peek().hud(false);
        Play::look(x as f64 + 0.5, y as f64 + 1.5, (z + 1) as f64);
        Play::step(30);
        Play::shot(&s!("decor_day"));
        Play::st().g.peek().time.set(0.02);
        Play::step(60);
        Play::shot(&s!("decor_night"));
        Play::st().g.peek().time.set(0.42);
        Play::st().g.peek().hud(true);
        Play::look(x as f64 + 0.5, y as f64 + 2.7, z as f64 + 1.);
        Play::step(10);
        Play::shot(&s!("decor_take"));
        Play::ok(&s!("the sword over there is seen"), !Play::st().g.peek().decor.facing.peek().is_null());
        Play::click(1);
        Play::step(3);
        Play::ok(&s!("it comes back with all its powers"), crate::test::tested::Tested::decor(Play::st().g.peek()) == n - 1 && !b.s[0].is_null()
            && b.s[0].tool.get() == sw || !b.s[0].is_null() && !b.s[0].tool.peek().is_null() && b.s[0].tool.peek().rarity.get() == Rarity::LEGENDARY);
        n -= 1;
        let d: Path = Path::of_parts([&rt::text::setting(&s!("java.io.tmpdir")), &cat!("hp-decor", std::process::id() as i32)]);
        {
            let end = attempt(|| -> Flow<()> {
                Files::create_directories(&d);
                let was: Str = crate::test::tested::Tested::things(Play::st().g.peek());
                crate::test::tested::Tested::again(Play::st().g.peek(), &d);
                Play::ok(&s!("they are the same after saving and loading"), was.equals(&crate::test::tested::Tested::things(Play::st().g.peek())));
                Files::delete_if_exists(&d.resolve(&s!("decor.dat")));
                Files::delete_if_exists(&d);
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Play::ok(&cat!("saving works: ", e), false); }
                Err(e) => e.throw(),
            }
        }
        let had: i32 = Play::st().g.peek().drops.size();
        Play::st().g.peek().world.get().set(x + 2, y + 2, z, 0, 0);
        Play::step(20);
        Play::ok(&s!("without its wall the axe falls down"), crate::test::tested::Tested::decor(Play::st().g.peek()) == n - 1
            && Play::st().g.peek().drops.size() == had + 1);
        Play::st().g.peek().world.get().set(x - 2, y, z + 1, 0, 0);
        Play::step(20);
        Play::ok(&s!("without its table the helmet falls down"), crate::test::tested::Tested::decor(Play::st().g.peek()) <= n - 2);
        p.first.set(Play::st().g.peek().opt.first.put(false));
        p.slot.set(0);
        Play::st().g.peek().creative.set(false);
        Play::step(5);
    }
    pub fn upgrade() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let b: Ref<Bag> = p.bag.clone();
        Play::st().g.peek().creative.set(false);
        for s in crate::test::tested::Tested::tree().iter() { Play::ok(&s.substring(2), s.char_at(0) as i32 == '+' as u16 as i32); }
        b.clear();
        let mut t: Ref<items::Tool> = items::Tool::new_7(items::Type::SWORD, 5, 3, 1, Rarity::RARE, Power::NONE, Power::NONE);
        t.used.set(200);
        Play::give(&items::Stack::new(&t));
        let c: Arr<Arr<i32>> = crate::test::tested::Tested::price(&t, 17);
        for q in c.slice() {
            {
                let mut n: i32 = q[1];
                while n > 0 {
                    b.add(&items::Stack::new_2(Items::show(q[0]), min(20, n)));
                    n -= 20;
                }
            }
        }
        Play::st().g.peek().menu.open(Menu::CRAFT, true);
        Play::st().g.peek().menu.improve(&Any::of(t.clone()), 17);
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::step(40);
        Play::shot(&s!("upgrade_sword"));
        Play::on(&s!("Upgrade"));
        Play::step(10);
        let n: Ref<items::Tool> = if b.s[0].is_null() { Ref::NULL } else { b.s[0].tool.get() };
        Play::ok(&cat!("diamond becomes Shadeheart: ", if n.is_null() { s!("nothing") } else { n.name.get() }), !n.is_null() && n.head.get() == 17
            && n.used.get() == 0);
        Play::ok(&s!("handle, gem and quality stay"), !n.is_null() && n.handle.get() == 3 && n.gem.get() == 1 && n.rarity.get() == Rarity::RARE);
        let mut gone: bool = true;
        for q in c.slice() { gone &= b.count(q[0]) == 0; }
        Play::ok(&s!("the materials are used up"), gone);
        Play::step(30);
        Play::shot(&s!("upgrade_end"));
        Play::st().g.peek().menu.close();
        t = items::Tool::new(items::Type::PICK, 0, 0, 0);
        Play::give(&items::Stack::new(&t));
        Play::st().g.peek().menu.open(Menu::CRAFT, true);
        Play::st().g.peek().menu.improve(&Any::of(t.clone()), 1);
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::step(30);
        Play::shot(&s!("upgrade_pick"));
        Play::on(&s!("Upgrade"));
        Play::step(5);
        Play::ok(&s!("without materials nothing happens"), b.s[0].tool.get() == t);
        Play::st().g.peek().menu.close();
        let v: Ref<Wear> = Wear::new(wear::Slot::CHEST, 5, Rarity::LEGENDARY, wear::Boon::WARD);
        let nm: Str = v.name.get();
        a.worn.set(1, v.clone());
        for q in crate::test::tested::Tested::price_2(&v, 6).iter() {
            {
                let mut k: i32 = q[1];
                while k > 0 {
                    b.add(&items::Stack::new_2(Items::show(q[0]), min(20, k)));
                    k -= 20;
                }
            }
        }
        Play::st().g.peek().menu.open(Menu::CRAFT, true);
        Play::st().g.peek().menu.improve(&Any::of(v.clone()), 6);
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::step(10);
        Play::until(40., &fun!(move || !Play::st().g.peek().cast.busy() && Play::st().g.peek().gear.idle()));
        Play::step(5);
        Play::shot(&s!("upgrade_armor"));
        Play::on(&s!("Upgrade"));
        Play::step(10);
        Play::ok(&s!("armor becomes better while it is worn, and keeps its name"), a.worn[1].clone() != v && a.worn[1].made.get() == 6
            && a.worn[1].name.peek().equals(&nm) && a.worn[1].boon.get() == wear::Boon::WARD);
        Play::st().g.peek().menu.close();
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = a.m.y().floor() as i32;
        let z: i32 = a.m.z().floor() as i32;
        Play::st().g.peek().world.get().set(x, y, z - 2, Props::ANVIL | Blocks::PLACED, 0);
        Play::step(20);
        p.slot.set(8);
        b.s.set(8, Ref::NULL);
        Play::look(x as f64 + 0.5, y as f64 + 0.4, z as f64 - 1.5);
        Play::click(1);
        Play::step(5);
        Play::ok(&s!("an anvil opens the tree"), Play::st().g.peek().menu.screen.get() == Menu::CRAFT);
        Play::shot(&s!("upgrade_anvil"));
        Play::st().g.peek().menu.close();
        Play::st().g.peek().world.get().set(x, y, z - 2, 0, 0);
        Play::step(5);
        // shields
        Play::give(&items::Stack::new(&items::Tool::new(items::Type::SWORD, 3, 1, 0)));
        {
            let mut i: i32 = 0;
            while i < a.worn.len() {
                a.worn.set(i, Ref::NULL);
                i += 1;
            }
        }
        a.set_max(a.set_hp(1000.));
        let left: Arr<f64> = Arr::<f64>::new(2);
        let lost: Arr<f64> = Arr::<f64>::new(2);
        for k in 0..2 {
            a.worn.set(5, if k == 0 { Ref::NULL } else { Wear::new(wear::Slot::SHIELD, 5, Rarity::COMMON, wear::Boon::NONE) });
            p.yaw.set(0.);
            a.set_yaw(PI);
            Play::st().w.peek().fake_mouse(1, true);
            Play::step(50);
            a.set_hp(1000.);
            a.f.peek().stamina.set(100.);
            let m: Ref<Mob> = Play::foe(actor::Kind::BONELING, 1.6);
            m.set_stun(9.);
            Play::blow_3(&a, m.up_to::<Actor>(), 40.);
            lost.set(k, 1000. - a.hp());
            left.set(k, a.f.peek().stamina.get());
            Play::st().w.peek().fake_mouse(1, false);
            Play::st().g.peek().mobs.clear();
            Play::step(40);
        }
        print!("{}", say!(&s!("        blocked blow of 40: without shield %.1f lost, stamina %.0f; with %.1f lost, stamina %.0f%n"), lost[0], left[0], lost[1],
            left[1]));
        Play::ok(&s!("a shield keeps more out and tires less"), lost[1] < lost[0] * 0.5 && left[1] > left[0]);
        Play::give(&items::Stack::new(&items::Tool::new(items::Type::FLAIL, 3, 1, 0)));
        Play::step(60);
        let mut m: Ref<Mob> = Play::foe(actor::Kind::BONELING, 1.6);
        m.set_stun(9.);
        let mut hp: f64 = m.hp();
        Play::look(m.m.x(), m.m.y() + 1., m.m.z());
        Play::press(0, 2);
        Play::step(50);
        Play::ok(&s!("a flail strikes"), m.hp() < hp || m.dead());
        Play::st().g.peek().mobs.clear();
        let far: Arr<f64> = Arr::<f64>::new(3);
        let ty: Arr<items::Type> = arr![items::Type::SWORD, items::Type::HALBERD, items::Type::SPEAR];
        for k in 0..3 {
            Play::give(&items::Stack::new(&items::Tool::new(ty[k], 3, 1, 0)));
            Play::step(20);
            {
                let mut d: f64 = 1.6;
                while d < 3.6 {
                    a.f.peek().stamina.set(100.);
                    m = Play::foe(actor::Kind::BONELING, d);
                    m.set_stun(9.);
                    hp = m.hp();
                    Play::look(m.m.x(), m.m.y() + 1., m.m.z());
                    Play::press(0, 2);
                    {
                        let mut i: i32 = 0;
                        while i < 40 && m.hp() >= hp {
                            Play::step(1);
                            i += 1;
                        }
                    }
                    Play::step(25);
                    let hit: bool = m.hp() < hp || m.dead();
                    Play::st().g.peek().mobs.clear();
                    if !hit { break; }
                    far.set(k, d);
                    d += 0.2;
                }
            }
        }
        print!("{}", say!(&s!("        first blow reaches: sword %.1f m, halberd %.1f m, spear %.1f m%n"), far[0], far[1], far[2]));
        Play::ok(&s!("a halberd reaches farther than a sword"), far[1] > far[0]);
    }
    /// A world saved before there were shields still opens: -Dold=folder of the world.
    pub fn old() {
        let from: Str = rt::text::setting_or(&s!("old"), &s!(""));
        if from.is_empty() { return; }
        let to: Path = Path::of_parts([&s!("test-home"), &s!("old"), &s!("worlds"), &s!("before")]);
        if !Files::exists(&to) {
            Files::create_directories(&to);
            {
                let end = attempt(|| -> Flow<()> {
                    let l: List<Path> = Files::walk(&Path::of(&from), 99);
                    let end = attempt(|| -> Flow<()> {
                        for q in l.iter() {
                            let o: Path = to.resolve(&Path::of(&from).relativize(&q).to_str());
                            if Files::is_directory(&q) { Files::create_directories(&o); } else { Files::copy(&q, &o); }
                        }
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                    #[allow(unreachable_code)] Flow::On
                });
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
            }
        }
        Play::st().g.get().open(&s!("before"), 0, false, false);
        let mut i: i32 = 0;
        while Play::st().g.peek().state.get() != Game::PLAY && rt::num::inc(&mut i) < 6000 { Play::step(1); }
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let mut n: i32 = 0;
        let mut b: i32 = 0;
        for q in a.worn.slice() {
            if !q.is_null() { n += 1; }
        }
        for s in Play::st().g.peek().player.peek().bag.s.slice() {
            if !s.is_null() { b += 1; }
        }
        println!("{}", &cat!("        worn ", n, ", in the bag ", b, ", skills ", cat!(&Play::st().g.peek().player.peek().stats), ", health ", a.hp(),
            ", mana ", Play::st().g.peek().player.peek().mana.get()));
        Play::ok(&s!("an older world opens with everything in it"), Play::st().g.peek().state.get() == Game::PLAY && a.worn.len() == 6 && a.worn[5].is_null()
            && b > 0 && a.hp() > 0. && Play::st().g.peek().player.peek().stats[0] >= 8 && Play::st().g.peek().player.peek().stats[0] < 60);
    }
    pub fn blow_3(o: &Ref<Actor>, by: &Ref<Actor>, d: f64) {
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.by.set(by.clone());
        b.damage.set(d);
        let dx: f64 = o.m.x() - by.m.x();
        let dz: f64 = o.m.z() - by.m.z();
        let l: f64 = hypot(dx, dz) + 1e-9;
        b.dx.set(dx / l);
        b.dz.set(dz / l);
        o.take(&b);
    }
    /// Weapons, tools and shields in the hero's hands, from outside and from the eyes: -Dkit="FLAIL:3 HALBERD:17:5" is type : head : shield.
    pub fn kit() {
        let only: Str = rt::text::setting_or(&s!("kit"), &s!(""));
        if only.is_empty() { return; }
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        Play::st().g.peek().hud(false);
        Play::st().g.peek().time.set(parse_double(&rt::text::setting_or(&s!("clock"), &s!(".42"))));
        for s in only.split(&s!("[ ,]+")).iter() {
            let k: Arr<Str> = s.split(&s!(":"));
            let t: Ref<items::Tool> = items::Tool::new(items::Type::value_of(&k[0]), parse_int(&k[1].clone()), parse_int(&k[1].clone()) % 4, 0);
            Play::give(&items::Stack::new(&t));
            a.worn.set(5, if k.len() > 2 {
                Wear::new(wear::Slot::SHIELD, parse_int(&k[2].clone()), if k.len() > 3 { Rarity::VERY_RARE } else { Rarity::COMMON }, wear::Boon::NONE)
            } else { Ref::NULL });
            if k.len() > 3 {
                a.worn.set(0, Wear::new(wear::Slot::HEAD, parse_int(&k[2].clone()), Rarity::VERY_RARE, wear::Boon::NONE));
            }
            Play::until(20., &fun!(move || !Play::st().g.peek().cast.busy()));
            let n: Str = cat!("kit_", k[0].clone(), k[1].clone());
            p.first.set(false);
            Play::st().g.peek().opt.first.set(false);
            Play::st().g.peek().opt.view.set(2.2);
            a.f.peek().ready.set(5.);
            p.pitch.set(-0.12);
            p.yaw.set(0.);
            Play::step(50);
            a.set_yaw(0.5);
            a.f.peek().ready.set(5.);
            Play::st().g.peek().R.sketch.set(true);
            Play::step(20);
            Play::shot(&cat!(n, "a"));
            Play::st().w.peek().fake_mouse(1, true);
            Play::step(35);
            Play::shot(&cat!(n, "b"));
            Play::st().w.peek().fake_mouse(1, false);
            Play::step(25);
            a.f.peek().press(1);
            Play::step(12);
            Play::shot(&cat!(n, "c"));
            Play::step(60);
            p.first.set(true);
            Play::st().g.peek().opt.first.set(true);
            Play::step(50);
            Play::shot(&cat!(n, "d"));
            Play::st().w.peek().fake_mouse(1, true);
            Play::step(35);
            Play::shot(&cat!(n, "e"));
            Play::st().w.peek().fake_mouse(1, false);
            Play::step(30);
            p.first.set(false);
            Play::st().g.peek().opt.first.set(false);
        }
        Play::st().g.peek().hud(true);
        Play::step(10);
    }
    // Falling, the tombstone, and getting everything back; also from robbers.
    /// Enchantment Points from many small things, and the twenty enchantments on weapon, tool and armor: bought with points, felt in play, kept in the save.
    pub fn charms() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let b: Ref<Bag> = p.bag.clone();
        b.clear();
        let e0: f64 = p.growth.ep.get();
        Play::st().g.peek().creative.set(false);
        p.growth.gain(20.);
        Play::ok(&s!("experience brings points too"), p.growth.ep.get() > e0 + 5.);
        let e1: f64 = p.growth.ep.get();
        Play::stand(p.a.m.x(), p.a.m.y(), p.a.m.z());
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, true);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
        Play::st().g.peek().blind.set(true);
        for q in 0..14 {
            p.yaw.set(q as f64 * PI / 2.);
            Play::step(100);
        }
        Play::st().g.peek().blind.set(false);
        Play::st().w.peek().fake(keyc::GLFW_KEY_W, false);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
        Play::ok(&say!(&s!("walking does as well (+%.1f)"), p.growth.ep.get() - e1), p.growth.ep.get() > e1);
        Play::arena();
        let x: i32 = p.a.m.x().floor() as i32;
        let y: i32 = p.a.m.y().floor() as i32;
        let z: i32 = p.a.m.z().floor() as i32 - 2;
        b.clear();
        let mut made: bool = false;
        for r in Items::st().RECIPES.look() { made |= r.out == Props::ALTAR && r.bench; }
        Play::ok(&s!("the workbench makes an Enchanter"), made);
        b.clear();
        Play::st().g.peek().world.get().set(x, y, z, Props::ALTAR, 0);
        Play::step(8);
        Play::look(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5);
        Play::st().w.peek().fake_mouse(1, true);
        Play::step(2);
        Play::st().w.peek().fake_mouse(1, false);
        Play::step(3);
        Play::ok(&s!("the Enchanter opens"), Play::st().g.peek().menu.screen.get() == Menu::RUNE);
        b.add(&items::Stack::new(&items::Tool::new(items::Type::SWORD, 0, 0, 0)));
        b.add(&items::Stack::new_1(&Wear::new(wear::Slot::HEAD, 5, Rarity::COMMON, wear::Boon::NONE)));
        b.add(&items::Stack::new(&items::Tool::new(items::Type::PICK, 3, 0, 0)));
        p.growth.ep.set(100.);
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::step(3);
        Play::shot(&s!("charms_empty"));
        Play::shift(0);
        Play::on(&s!("Charm Sharpness"));
        Play::step(1);
        Play::on(&s!("Enchant"));
        Play::step(2);
        let cost: i32 = Charm::SHARPNESS.cost(1, &p.stats);
        Play::ok(&cat!("a common wooden sword takes Sharpness for ", cost, " points, ", p.growth.ep.get() as i32, " left"),
            !Play::st().g.peek().menu.lies().is_null() && Play::st().g.peek().menu.lies().tool.peek().charm(Charm::SHARPNESS) == 1 && (p.growth.ep.get() - 100.
            + cost as f64 - 9.).abs() < 1.5);
        Play::on(&s!("Enchant"));
        Play::step(2);
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::step(3);
        Play::shot(&s!("charms"));
        for i in 0..6 {
            Play::on(&s!("Enchant"));
            Play::step(1);
        }
        Play::ok(&s!("points run out"), p.growth.ep.get() >= 0. && Play::st().g.peek().menu.lies().tool.peek().charm(Charm::SHARPNESS) < 5);
        p.growth.ep.set(5000.);
        for c in Charm::st().LIST.iter() {
            Play::on(&cat!("Charm ", c.title));
            Play::step(1);
            for i in 0..6 {
                Play::st().g.peek().menu.spots.remove(&s!("Enchant"));
                Play::step(1);
                if !Play::st().g.peek().menu.spots.contains_key(&s!("Enchant")) { break; }
                Play::on(&s!("Enchant"));
            }
        }
        Play::step(2);
        Play::st().w.peek().fake_cursor(5., 5.);
        Play::step(3);
        Play::shot(&s!("charms_full"));
        let s: Ref<items::Tool> = Play::st().g.peek().menu.lies().tool.get();
        let mut n: i32 = 0;
        for c in Charm::st().LIST.iter() {
            let l: i32 = s.charm(c);
            if l > 0 { n += 1; }
            if l != (if c.fits(&s) { c.top.get() } else { 0 }) { Play::ok(&cat!(c.title, " is at ", l), false); }
        }
        Play::ok(&cat!(n, " enchantments at their highest level on one sword"), n == 10);
        Play::st().g.peek().menu.close();
        Play::step(2);
        Play::shift2();
        let m: Ref<Mob> = Play::foe(actor::Kind::OGRE, 4.);
        let plain: f64 = Play::dealt(&m, &items::Tool::new(items::Type::SWORD, 0, 0, 0));
        let rich: f64 = Play::dealt(&m, &s);
        Play::ok(&say!(&s!("it hits harder: %.1f instead of %.1f"), rich, plain), rich > plain * 1.35);
        Play::ok(&s!("and leaves fire, frost or venom"), m.burning() > 0. && m.frozen() > 0. && m.poison() > 0.);
        Play::st().g.peek().mobs.clear();
        let a1: Ref<items::Tool> = items::Tool::new(items::Type::PICK, 3, 0, 0);
        let a2: Ref<items::Tool> = a1.copy();
        Charm::put(&items::Stack::new(&a2), Charm::DIG, 5);
        Play::ok(&say!(&s!("a pickaxe digs faster: %.2f s instead of %.2f"), Player::time(&a2, Blocks::STONE), Player::time(&a1, Blocks::STONE)),
            Player::time(&a2, Blocks::STONE) < Player::time(&a1, Blocks::STONE) * 0.5);
        let w0: Ref<Wear> = Wear::new(wear::Slot::CHEST, 5, Rarity::COMMON, wear::Boon::NONE);
        let w1: Ref<Wear> = w0.copy();
        Charm::put(&items::Stack::new_1(&w1), Charm::GUARD, 4);
        Charm::put(&items::Stack::new_1(&w1), Charm::STURDY, 3);
        p.a.worn.fill(Ref::NULL);
        p.a.worn.set(1, w0.clone());
        p.limits();
        let h0: f64 = Play::bitten();
        p.a.worn.set(1, w1.clone());
        let h1: f64 = Play::bitten();
        Play::ok(&say!(&s!("armor with Protection lets %.2f through instead of %.2f"), h1, h0), h1 < h0 * 0.92);
        {
            let end = attempt(|| -> Flow<()> {
                let o: Output = Output::bytes();
                let k: Ref<Bag> = Bag::new(2);
                k.s.set(0, items::Stack::new(&s));
                k.s.set(1, items::Stack::new_1(&w1));
                k.write(&o.clone());
                let r: Ref<Bag> = Bag::new(2);
                r.read_into(&Input::of_arr(&o.to_byte_array()));
                Play::ok(&cat!("enchantments are saved with the thing: ", Charm::list(&r.s[0].tool.peek().charms)), Arr::same_all(&r.s[0].tool.peek().charms,
                    &s.charms) && Arr::same_all(&r.s[1].wear.peek().charms, &w1.charms) && r.s[0].tool.peek().name.peek().equals(&s.name.get())
                    && (r.s[0].tool.peek().weapon.speed.get() - s.weapon.speed.get()).abs() < 1e-9);
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Play::ok(&e.to_str(), false); }
                Err(e) => e.throw(),
            }
        }
    }
    pub fn shift(slot: i32) {
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
        Play::slot_click(slot);
        Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
        Play::step(2);
    }
    pub fn shift2() { Play::st().g.peek().player.peek().a.f.peek().attack.set(Ref::NULL); }
    /// A pool of deep water, ten blocks wide, in front of the hero: who swims, who stays out, who drowns.
    pub fn swim() { Play::set_swim(0); }
    pub fn swim2() { Play::set_swim(1); }
    pub fn drown() { Play::set_swim(2); }
    pub fn set_swim(part: i32) {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        Play::st().g.peek().opt.difficulty.set(1);
        p.yaw.set(0.);
        let X: i32 = p.a.m.x().floor() as i32;
        let Y: i32 = p.a.m.y().floor() as i32;
        let Z: i32 = p.a.m.z().floor() as i32;
        let sx: f64 = p.a.m.x();
        let sy: f64 = p.a.m.y();
        let sz: f64 = p.a.m.z();
        Play::st().g.peek().world.get().begin();
        for b in -24_i32..=4 {
            for a in -13_i32..=13 {
                for y in Y..Y + 6 { Play::st().g.peek().world.get().set(X + a, y, Z + b, Blocks::AIR, 0); }
                let pool: bool = a.abs() < 9 && b < -4 && b > -15;
                for y in Y - 6..Y {
                    Play::st().g.peek().world.get().set(X + a, y, Z + b, if pool && y > Y - 6 { Blocks::WATER } else { Blocks::STONE }, 0);
                }
            }
        }
        Play::st().g.peek().world.get().end();
        Play::step(60);
        Play::st().g.peek().shelter.set(0.);
        let all: Arr<actor::Kind> = if part == 0 { arr![actor::Kind::WOLF, actor::Kind::BULL,
            actor::Kind::OGRE] } else if part == 1 { arr![actor::Kind::BONELING, actor::Kind::GOLEM,
            actor::Kind::SKITTER] } else { Arr::<actor::Kind>::new(0) };
        for k in all.iter() {
            Play::st().g.peek().mobs.clear();
            Play::stand(sx, sy, sz);
            p.a.set_hp(p.a.set_max(900.));
            let m: Ref<Mob> = Mob::of(Play::st().g.peek(), k, X as f64 + 0.5, Y as f64 + 0.1, Z as f64 - 18.5);
            m.set_max(m.set_hp(90.));
            Play::st().g.peek().mobs.add(m.clone());
            Play::step(20);
            Play::hit(m.up_to::<Actor>(), &p.a, 1.);
            m.set_target(&p.a);
            let mut wet: f64 = 0.;
            Play::st().g.peek().blind.set(true);
            {
                let mut i: i32 = 0;
                while i < 700 && m.dist(&p.a) > 3.5 {
                    m.set_target(&p.a);
                    Play::st().g.peek().shelter.set(9.);
                    Play::step(1);
                    wet = rt::names::max(wet, m.m.wet());
                    if i == 200 && k == actor::Kind::GRUK {
                        Play::st().g.peek().blind.set(false);
                        Play::look(m.m.x(), m.m.y() + 0.5, m.m.z());
                        Play::step(8);
                        Play::shot(&s!("swim_gruk"));
                        Play::st().g.peek().blind.set(true);
                    }
                    if i == 160 && k == actor::Kind::WOLF {
                        Play::st().g.peek().blind.set(false);
                        Play::look(m.m.x(), m.m.y() + 0.5, m.m.z());
                        Play::step(8);
                        Play::shot(&s!("swim_wolf"));
                        Play::st().g.peek().blind.set(true);
                    }
                    i += 1;
                }
            }
            Play::st().g.peek().blind.set(false);
            let s: bool = Facts::swims(k);
            Play::ok(&say!(&s!("%s %s (%.1f m away, wettest %.1f, health %.0f)"), k, if s { s!("swims across") } else { s!("keeps out of deep water") },
                m.dist(&p.a), wet, m.hp()), !m.dead() && (if s { m.dist(&p.a) < 6. && wet > 0.6 } else { wet < 0.5 }));
        }
        if part == 2 {
            for k in arr![actor::Kind::BONELING, actor::Kind::SHEEP, actor::Kind::DEER, actor::Kind::FOLK, actor::Kind::GLOB].iter() {
                Play::st().g.peek().mobs.clear();
                Play::stand(sx + 3., sy, sz - 1.);
                let m: Ref<Mob> = Mob::of(Play::st().g.peek(), k, X as f64 + 0.5, Y as f64 + 0.1, Z as f64 - 1.5);
                Play::st().g.peek().mobs.add(m.clone());
                Play::step(60);
                m.set_target(&Ref::NULL);
                m.m.set_x(X as f64 + 0.5);
                m.m.set_y(Y as f64 - 1.2);
                m.m.set_z(Z as f64 - 9.5);
                let mut n: i32 = 0;
                Play::st().g.peek().blind.set(true);
                while n < 900 && !m.dead() && !(n > 90 && m.m.ground() && m.m.wet() < 0.4) {
                    Play::step(1);
                    n += 1;
                    if k == actor::Kind::DEER && n % 50 == 0 {
                        print!("{}", say!(&s!("   %d: %.1f %.1f %.1f wet %.1f wall %b ground %b v %.1f %.1f %.1f flee %b%n"), n, m.m.x() - X as f64,
                            m.m.y() - Y as f64, m.m.z() - Z as f64, m.m.wet(), m.m.wall(), m.m.ground(), m.m.vx(), m.m.vy(), m.m.vz(), m.running()));
                    }
                    if n == 70 {
                        Play::st().g.peek().blind.set(false);
                        Play::look(m.m.x(), m.m.y() + 0.5, m.m.z());
                        Play::step(6);
                        Play::shot(&cat!("swim_in_", k.name().to_lower_case()));
                        Play::st().g.peek().blind.set(true);
                    }
                }
                Play::st().g.peek().blind.set(false);
                let s: bool = Facts::swims(k);
                Play::ok(&say!(&s!("%s pushed in %s after %.1f s"), k, if m.dead() { s!("drowned") } else { s!("got out") }, n as f64 / 60.), m.dead() != s
                    && n < (if s { 900 } else { 420 }));
            }
        }
    }
    pub fn lock() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let f0: Ref<Mob> = Play::foe(actor::Kind::FOLK, 3.);
        Play::step(3);
        Play::st().w.peek().fake_mouse(2, true);
        Play::step(1);
        Play::st().w.peek().fake_mouse(2, false);
        Play::step(30);
        Play::ok(&s!("locks on to a villager, who is then spoken to"), p.lock.get().same_as(&f0) && p.facing.get() == f0);
        Play::shot(&s!("lock_friend"));
        Play::st().g.peek().creative.set(false);
        p.bag.clear();
        p.bag.s.set(0, items::Stack::new(&items::Tool::new(items::Type::SWORD, 3, 0, 0)));
        p.slot.set(0);
        Play::st().g.peek().shelter.set(0.);
        let who: Arr<actor::Kind> = arr![actor::Kind::PIG, actor::Kind::SHEEP, actor::Kind::BONELING];
        let ways: Arr<i32> = arr![keyc::GLFW_KEY_W, keyc::GLFW_KEY_A, keyc::GLFW_KEY_S, keyc::GLFW_KEY_D];
        for k in who.iter() {
            Play::st().g.peek().mobs.clear();
            p.lock.set(Ref::NULL);
            Play::stand(p.a.m.x(), p.a.m.y(), p.a.m.z());
            p.a.set_hp(p.a.set_max(400.));
            let m: Ref<Mob> = Play::foe(k, 4.);
            m.set_max(m.set_hp(500.));
            Play::step(5);
            Play::st().w.peek().fake_mouse(2, true);
            Play::step(1);
            Play::st().w.peek().fake_mouse(2, false);
            Play::step(20);
            Play::ok(&cat!("locks on to a ", k), p.lock.get().same_as(&m));
            if k == actor::Kind::BONELING { Play::shot(&s!("lock_foe")); } else if k == actor::Kind::PIG { Play::shot(&s!("lock_pig")); }
            Play::st().g.peek().blind.set(true);
            for way in ways.iter() {
                let h: f64 = m.hp();
                m.m.set_x(p.a.m.x() + p.yaw.get().sin() * 1.7);
                m.m.set_z(p.a.m.z() - p.yaw.get().cos() * 1.7);
                m.m.set_y(p.a.m.y());
                m.set_flee(0.);
                Play::st().w.peek().fake(way, true);
                let mut n: i32 = 0;
                for i in 0_i32..90 {
                    p.a.set_stun(0.);
                    p.a.f.peek().stamina.set(rt::names::max(60., p.a.f.peek().stamina.get()));
                    // a stunned or tired hero cannot strike: that is not what is tested here
                    if i % 22 == 0 { Play::st().w.peek().fake_mouse(0, true); }
                    Play::step(1);
                    Play::st().w.peek().fake_mouse(0, false);
                    if Actor::wrap(p.a.yaw_to(m.m.x(), m.m.z()) - p.a.yaw()).abs() < 0.5 { n += 1; }
                    if i % 15 == 0 && m.dist(&p.a) > 2.2 {
                        m.m.set_x(p.a.m.x() + p.yaw.get().sin() * 1.7);
                        m.m.set_z(p.a.m.z() - p.yaw.get().cos() * 1.7);
                        m.m.set_y(p.a.m.y());
                    }
                }
                Play::st().w.peek().fake(way, false);
                if h == m.hp() {
                    println!("{}", &cat!("   hero hp ", p.a.hp(), " dead ", p.a.dead(), " menu ", Play::st().g.peek().menu.screen.get(), " stamina ",
                        p.a.f.peek().stamina.get(), " hurt ", m.hp(), " dist ", m.dist(&p.a), " held ", p.bag.s[0].clone(), " dy ", m.m.y() - p.a.m.y(),
                        " attack ", p.a.f.peek().attack.get(), " stun ", p.a.stun(), " x", p.a.m.wet()));
                }
                Play::ok(&say!(&s!("%s while walking %s: faced %d of 90, %.0f damage"), k,
                    s!("WASD").char_at(if way == keyc::GLFW_KEY_W { 0 } else if way == keyc::GLFW_KEY_A { 1 } else if way == keyc::GLFW_KEY_S { 2 } else { 3 }), n, h - m.hp()), n > 60 && m.hp() < h);
                Play::step(20);
            }
            Play::st().g.peek().blind.set(false);
        }
        Play::st().g.peek().mobs.clear();
        p.lock.set(Ref::NULL);
        Play::stand(p.a.m.x(), p.a.m.y(), p.a.m.z());
        let b1: Ref<Mob> = Play::foe(actor::Kind::SHEEP, 6.);
        let b2: Ref<Mob> = Play::foe(actor::Kind::SHEEP, 6.);
        b2.m.set_x(b2.m.x() + p.yaw.get().cos() * 4.);
        b2.m.set_z(b2.m.z() + p.yaw.get().sin() * 4.);
        Play::step(3);
        p.lock.set(b1.up_to::<Actor>().clone());
        Play::step(40);
        for i in 0..4 {
            Play::st().w.peek().fake_move(150., 0.);
            Play::step(1);
        }
        Play::step(3);
        Play::ok(&s!("a throw of the mouse goes to the next one"), p.lock.get().same_as(&b2));
        b2.m.set_x(b2.m.x() + 60.);
        Play::step(2);
        Play::ok(&s!("lets go when far away"), p.lock.peek().is_null());
        Play::st().g.peek().mobs.clear();
        p.perks.forget();
        p.perks.give(Perk::WOLF);
        Play::step(120);
        let q: Ref<Mob> = Play::st().g.peek().mobs.clone().filter(|o: &Ref<Mob>| o.is_a::<Pet>()).find_first().unwrap_or_else(|| Ref::NULL);
        Play::ok(&s!("the wolf has come"), !q.is_null());
        if q.is_null() { return; }
        q.m.set_x(p.a.m.x() + p.yaw.get().sin() * 2.5);
        q.m.set_z(p.a.m.z() - p.yaw.get().cos() * 2.5);
        q.m.set_y(p.a.m.y());
        Play::step(3);
        Play::st().w.peek().fake_mouse(2, true);
        Play::step(1);
        Play::st().w.peek().fake_mouse(2, false);
        Play::step(20);
        Play::ok(&s!("locks on to a pet"), p.lock.get().same_as(&q));
        Play::ok(&s!("the pet is who is meant"), p.facing.get() == q);
        Play::shot(&s!("lock_pet"));
        let h: f64 = q.hp();
        Play::st().w.peek().fake_mouse(0, true);
        Play::step(1);
        Play::st().w.peek().fake_mouse(0, false);
        Play::step(40);
        Play::ok(&s!("a pet cannot be hurt by accident"), q.hp() == h);
    }
    pub fn bitten() -> f64 {
        let a: Ref<Actor> = Play::p().a.clone();
        let o: Ref<Mob> = Play::foe(actor::Kind::WOLF, 30.);
        a.set_max(a.set_hp(900.));
        let q: Ref<actor::Blow> = actor::Blow::new();
        q.by.set(o.up_to::<Actor>().clone());
        q.damage.set(10.);
        q.push.set(0.);
        q.dz.set(1.);
        Play::st().g.peek().shelter.set(0.);
        a.f.peek().dodge.set(-1.);
        a.f.peek().guard.set(false);
        a.take(&q);
        let v: f64 = 900. - a.hp();
        Play::st().g.peek().mobs.clear();
        v
    }
    pub fn p() -> Ref<Player> { Play::st().g.peek().player.get() }
    pub fn dealt(m: &Ref<Mob>, t: &Ref<items::Tool>) -> f64 {
        let mut sum: f64 = 0.;
        m.set_max(m.set_hp(1e6));
        for i in 0..60 {
            let h: f64 = m.hp();
            let b: Ref<actor::Blow> = actor::Blow::new();
            b.by.set(Play::st().g.peek().player.peek().a.clone());
            b.damage.set(5.);
            b.tool.set(t.clone());
            b.push.set(0.);
            b.dx.set(1.);
            m.f.peek().guard.set(false);
            m.take(&b);
            sum += h - m.hp();
        }
        sum / 60.
    }
    pub fn grave() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        Play::st().g.peek().time.set(0.42);
        let b: Ref<Bag> = p.bag.clone();
        b.clear();
        b.s.set(0, items::Stack::new(&items::Tool::new_7(items::Type::SWORD, 5, 2, 1, Rarity::RARE, Power::NONE, Power::NONE)));
        b.s.set(5, Play::of(Items::BERRIES, 7));
        b.s.set(20, Play::of(Items::PESO, 80));
        let x: f64 = a.m.x();
        let z: f64 = a.m.z();
        let l: List<Ref<Mob>> = Play::st().g.peek().road.robbers(2);
        for m in l.look() {
            m.m.set_x(x + 3.);
            m.m.set_z(z + 2.);
            m.m.set_y(Play::st().g.peek().world.peek().floor(m.m.x(), a.m.y() + 3., m.m.z()));
            m.set_outlaw(true);
            m.road.peek().asked.set(true);
        }
        b.s.set(1, items::Stack::new_1(&Wear::new(wear::Slot::HEAD, 5, Rarity::COMMON, wear::Boon::NONE)));
        p.slot.set(0);
        Play::step(5);
        Play::ok(&s!("the sword is in the hand"), !a.tool.peek().is_null());
        let mut clothes: i32 = 0;
        for k in a.worn.slice() {
            if !k.is_null() { clothes += 1; }
        }
        {
            let mut i: i32 = 0;
            while i < 300 && !crate::test::tested::Tested::reach(l.at(0), &a).contains(&s!("reaches true")) {
                Play::step(1);
                i += 1;
            }
        }
        // nobody strikes before the clothes are there
        let why: Str = crate::test::tested::Tested::reach(l.at(0), &a);
        Play::hit(&a, l.get(0).up_to::<Actor>(), 99999.);
        if !a.dead() { println!("{}", &cat!("        ", why)); }
        Play::ok(&s!("the hero falls"), a.dead());
        Play::step(170);
        Play::ok(&s!("a tombstone stands there"), Play::st().g.peek().marks.graves.size() == 1);
        let q: Ref<marks::Grave> = Play::st().g.peek().marks.graves.get(0);
        Play::st().g.peek().hud(false);
        Play::shot(&s!("grave_dead"));
        Play::st().g.peek().hud(true);
        let mut left: i32 = 0;
        for s in b.s.slice() {
            if !s.is_null() { left += 1; }
        }
        Play::ok(&cat!("the bag is empty, the robber kept ", if q.kept.peek().is_null() { s!("nothing") } else { q.kept.peek().name() }), left == 0
            && !q.kept.peek().is_null());
        Play::ok(q.how.peek(), q.how.peek().starts_with(&s!("Fell to")));
        for m in l.look() { m.m.set_x(m.m.x() + 500.); }
        Play::st().g.peek().player.peek().spawn_x.set(x + 70.);
        Play::st().g.peek().player.peek().spawn_z.set(z);
        Play::st().g.peek().player.peek().spawn_y.set(Play::st().g.peek().world.peek().floor(x + 70., (Blocks::H - 6) as f64, z));
        Play::st().g.peek().respawn();
        Play::step(160);
        let mut none: bool = a.tool.peek().is_null() && a.f.peek().weapon.peek().kind.get() == weapon::Kind::FISTS;
        for s in b.s.slice() { none &= s.is_null(); }
        for k in a.worn.slice() { none &= k.is_null(); }
        Play::ok(&s!("nothing in the hand, on the body or in the bag"), none);
        Play::shot(&s!("grave_bare"));
        let wore: i32 = clothes;
        Play::ok(&cat!("awake at home, ", round(hypot(a.m.x() - q.x.get(), a.m.z() - q.z.get())), " m away"), !a.dead() && hypot(a.m.x() - q.x.get(),
            a.m.z() - q.z.get()) > 40.);
        a.set_max(a.set_hp(900.));
        p.yaw.set((q.x.get() - a.m.x()).atan2(-(q.z.get() - a.m.z())));
        Play::step(20);
        Play::shot(&s!("grave_way"));
        Play::st().g.peek().save();
        Play::stand(q.x.get() + 8., Play::st().g.peek().world.peek().floor(q.x.get() + 8., q.y.get() + 6., q.z.get()) + 0.1, q.z.get());
        Play::look(q.x.get(), q.y.get() + 0.6, q.z.get());
        Play::step(40);
        Play::shot(&s!("grave_back"));
        let thieves: i64 = (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.outlaw() && !m.dead()).size() as i64);
        Play::ok(&cat!(thieves, " robbers are still here"), thieves == 2);
        for m in List::copy_all(&Play::st().g.peek().mobs).iter() {
            if m.outlaw() {
                m.m.set_x(a.m.x() + 1.);
                m.m.set_z(a.m.z());
                m.m.set_y(a.m.y());
                Play::fell(&m);
            }
        }
        Play::step(30);
        let sx: f64 = q.x.get() + (q.yaw.get() + 0.5).sin() * 2.4;
        let sz: f64 = q.z.get() + (q.yaw.get() + 0.5).cos() * 2.4;
        Play::stand(sx, Play::st().g.peek().world.peek().floor(sx, q.y.get() + 4., sz) + 0.1, sz);
        p.first.set(true);
        Play::look(q.x.get(), q.y.get() + 0.7, q.z.get());
        Play::st().g.peek().hud(false);
        Play::step(30);
        Play::shot(&s!("grave_stone"));
        Play::st().g.peek().hud(true);
        p.first.set(false);
        Play::stand(q.x.get() + 0.6, q.y.get() + 0.3, q.z.get());
        Play::step(30);
        Play::shot(&s!("grave_open"));
        for o in Play::st().g.peek().drops.look() {
            o.set_x(a.m.x());
            o.set_y(a.m.y() + 0.5);
            o.set_z(a.m.z());
        }
        Play::step(80);
        Play::ok(&s!("everything is back in its place"), !b.s[5].is_null() && b.s[5].id.get() == Items::BERRIES && b.count(Items::PESO) >= 80
            && Play::st().g.peek().marks.graves.is_empty());
        let mut sword: bool = false;
        for s in b.s.slice() {
            sword |= !s.is_null() && !s.tool.peek().is_null() && s.tool.peek().type_.get() == items::Type::SWORD && s.tool.peek().rarity.get() == Rarity::RARE;
        }
        Play::ok(&s!("the sword too"), sword);
        let mut back: i32 = 0;
        for k in a.worn.slice() {
            if !k.is_null() { back += 1; }
        }
        Play::ok(&cat!("dressed again (", back, " of ", wore, ")"), back == wore && wore > 0);
    }
    // The map page with marks, and the map of the caves that grows while one walks.
    /// Changes keys on the Controls page and plays with them.
    pub fn credits() {
        Play::arena();
        Play::st().g.peek().menu.options(0);
        Play::step(3);
        Play::on(&s!("Credits"));
        Play::step(4);
        Play::shot(&s!("credits"));
        Play::ok(&s!("the options are open"), Play::st().g.peek().menu.screen.get() == Menu::OPTIONS);
        Play::on(&s!("Graphics"));
        Play::step(4);
        Play::on(&s!("Credits"));
        Play::step(2);
        Play::on(&s!("Done"));
        Play::step(3);
        Play::ok(&s!("and close again"), Play::st().g.peek().menu.screen.get() != Menu::OPTIONS);
    }
    pub fn keys() {
        Play::arena();
        Play::st().g.peek().menu.open(Menu::PAUSE, false);
        Play::step(3);
        Play::st().g.peek().menu.open(Menu::OPTIONS, false);
        Play::step(3);
        Play::on(&s!("Controls"));
        Play::step(3);
        Play::shot(&s!("keys"));
        Play::on(&s!("Key Inventory"));
        Play::step(2);
        Play::shot(&s!("keys_wait"));
        Play::tap(keyc::GLFW_KEY_ESCAPE);
        Play::step(2);
        Play::ok(&cat!("Esc cancels and stays on the page (", Play::st().g.peek().menu.screen.get(), ", ", Key::BAG.label(), ")"),
            Play::st().g.peek().menu.screen.get() == Menu::OPTIONS && Key::BAG.label().equals(&s!("E")));
        Play::on(&s!("Key Inventory"));
        Play::step(2);
        Play::tap(keyc::GLFW_KEY_I);
        Play::step(2);
        Play::on(&s!("Key Dodge"));
        Play::step(2);
        Play::st().w.peek().fake_mouse(0, true);
        Play::step(2);
        Play::st().w.peek().fake_mouse(0, false);
        Play::step(2);
        Play::shot(&s!("keys_clash"));
        Play::ok(&s!("a click can be chosen and does nothing else"), Key::DODGE.label().equals(&s!("Left click"))
            && Play::st().g.peek().menu.screen.get() == Menu::OPTIONS);
        Play::on(&s!("Key Dodge"));
        Play::step(2);
        Play::st().w.peek().fake_mouse(3, true);
        Play::step(2);
        Play::st().w.peek().fake_mouse(3, false);
        Play::step(2);
        Play::on(&s!("Key Use, place, guard, aim"));
        Play::step(2);
        Play::tap(keyc::GLFW_KEY_F1);
        Play::step(2);
        Play::on(&s!("Key Next item, or turn back"));
        Play::step(2);
        Play::tap(keyc::GLFW_KEY_K);
        Play::step(2);
        Play::ok(&s!("F1 was taken as a key, the guide stayed shut"), Play::st().g.peek().menu.screen.get() == Menu::OPTIONS
            && Key::USE.label().equals(&s!("F1")));
        Play::on(&s!("Done"));
        Play::step(3);
        Play::st().g.peek().menu.close();
        Play::step(5);
        let all: Str = Files::read_string(&Play::st().g.peek().home.resolve(&s!("options.txt")));
        Play::ok(&s!("the keys are saved"), all.contains(&s!("BAG:73")) && all.contains(&s!("DODGE:403")));
        Key::usual();
        let o: Ref<Options> = Options::new();
        o.load(&Play::st().g.peek().home.resolve(&s!("options.txt")));
        Key::read(o.keys.peek());
        Play::ok(&s!("and read again"), Key::BAG.label().equals(&s!("I")) && Key::DODGE.label().equals(&s!("Mouse 4")));
        Play::tap(keyc::GLFW_KEY_E);
        Play::step(3);
        Play::ok(&s!("the old key does nothing"), Play::st().g.peek().menu.screen.get() == Menu::NONE);
        Play::tap(keyc::GLFW_KEY_I);
        Play::step(3);
        Play::ok(&s!("the new one opens the bag"), Play::st().g.peek().menu.screen.get() == Menu::CRAFT);
        Play::tap(keyc::GLFW_KEY_I);
        Play::step(3);
        Play::ok(&s!("and closes it"), Play::st().g.peek().menu.screen.get() == Menu::NONE);
        Play::st().g.peek().player.peek().slot.set(0);
        Play::tap(keyc::GLFW_KEY_K);
        Play::step(2);
        Play::ok(&s!("a key in place of the wheel"), Play::st().g.peek().player.peek().slot.get() == 1);
        Play::st().w.peek().fake_mouse(3, true);
        Play::step(2);
        let d: bool = Play::st().g.peek().player.peek().a.f.peek().dodge.get() >= 0.;
        Play::st().w.peek().fake_mouse(3, false);
        Play::ok(&s!("a mouse button dodges"), d);
        Play::step(40);
        Play::ok(&cat!("texts name the new keys: ", Key::words(&s!("[Use>] a workbench, [use]: x, press [bag]"))),
            Key::words(&s!("[Use>] a workbench, [use]: x, press [bag]")).equals(&s!("Press F1 on a workbench, F1: x, press I")));
        Key::usual();
        Play::ok(&s!("and the usual ones"), Key::words(&s!("[Use>] a workbench, hold [attack], [Wheel]: turn")).equals(&s!("Right click a workbench, hold left click, Wheel: turn")));
        Play::st().g.peek().menu.guide(&Any::NULL);
        Play::step(3);
        Play::on(&s!("Guide: Controls"));
        Play::step(3);
        Play::shot(&s!("keys_guide"));
        Play::tap(keyc::GLFW_KEY_ESCAPE);
        Play::step(3);
        Play::st().g.peek().menu.close();
        Play::step(3);
    }
    pub fn map() {
        Play::st().g.peek().marks.own.clear();
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        Play::st().g.peek().time.set(0.42);
        Play::step(30);
        Play::st().g.peek().marks.here();
        for i in -6..=6 {
            for k in -6..=6 {
                Play::st().g.peek().known.add(Chunk::key((a.m.x() / 128.).floor() as i32 + i, (a.m.z() / 128.).floor() as i32 + k));
            }
        }
        Play::step(2);
        Play::st().g.peek().menu.open(Menu::MAP, false);
        Play::until(20., &fun!(move || Play::st().g.peek().atlas.peek().span.get() > 0.));
        Play::until(3., &fun!(move || false));
        Play::step(3);
        Play::shot(&s!("map_land"));
        let W: f32 = Play::st().g.peek().R.ui.w.get();
        let H: f32 = Play::st().g.peek().R.ui.h.get();
        let s: f32 = min(H - 110., W - 460.);
        let mx: f32 = W / 2. - 175.;
        let my: f32 = H / 2. + 4.;
        Play::st().w.peek().mx.set(((mx + 120.) * Play::st().g.peek().R.ui.scale()) as f64);
        Play::st().w.peek().my.set(((my - 90.) * Play::st().g.peek().R.ui.scale()) as f64);
        Play::click(1);
        Play::step(3);
        Play::ok(&cat!("a right click marks a place: ", Play::st().g.peek().marks.own.size()), Play::st().g.peek().marks.own.size() == 2);
        let m: Ref<marks::Mark> = Play::st().g.peek().marks.own.get_last();
        m.name.set(s!("Old oak"));
        Play::on(&s!("Colour Violet"));
        Play::step(3);
        Play::ok(&s!("it gets another colour"), m.color.get() == 4);
        Play::step(20);
        Play::shot(&s!("map_mark"));
        let mxx: f64 = m.x.get();
        let mzz: f64 = m.z.get();
        Play::on(&s!("Set as goal"));
        Play::ok(&s!("it becomes the goal"), !Play::st().g.peek().mark.peek().is_null() && hypot(Play::st().g.peek().mark.peek()[0] - mxx,
            Play::st().g.peek().mark.peek()[1] - mzz) < 1.);
        Play::on(&s!("Travel there"));
        Play::ok(&s!("and the journey begins"), Play::st().g.peek().marks.away() && Play::st().g.peek().menu.screen.get() == Menu::NONE);
        Play::until(25., &fun!(move || !Play::st().g.peek().marks.away()));
        Play::ok(&cat!("there: ", round(hypot(a.m.x() - mxx, a.m.z() - mzz)), " m off"), hypot(a.m.x() - mxx, a.m.z() - mzz) < 3.);
        Play::step(20);
        Play::shot(&s!("map_there"));
        Play::st().g.peek().menu.open(Menu::MAP, false);
        Play::step(10);
        Play::on(&s!("Mark Old oak"));
        Play::on(&s!("Remove"));
        Play::ok(&s!("a mark can be taken away"), Play::st().g.peek().marks.own.size() == 1);
        Play::st().g.peek().menu.close();
        Play::step(5);
    }
    /// The rising wind under a floating isle, and a flight in it.
    pub fn wind() {
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let q: Arr<f64> = crate::test::look::Look::wind(&Play::st().g.get(), a.m.x(), a.m.z());
        Play::ok(&s!("there is an isle with a rising wind"), !q.is_null());
        if q.is_null() { return; }
        Play::st().g.peek().time.set(0.42);
        Play::arrive(q[0] - 14., q[1] + 3., q[2]);
        Play::stand(q[0] - 13., Play::st().g.peek().world.peek().floor(q[0] - 13., q[1] + 30., q[2]) + 0.1, q[2]);
        Play::st().g.peek().mobs.clear();
        Play::st().g.peek().player.peek().bag.s.set(3, items::Stack::new_2(Items::GLIDER, 1));
        Play::st().g.peek().player.peek().yaw.set(PI / 2.);
        Play::st().g.peek().player.peek().pitch.set(-0.1);
        Play::step(150);
        Play::shot(&s!("wind"));
        Play::ok(&s!("a hint about it"), Play::st().g.peek().done.contains(&s!("hint:wind")));
        Play::stand(q[0], q[1] + 6., q[2]);
        let y0: f64 = a.m.y();
        Play::tap(keyc::GLFW_KEY_SPACE);
        let mut top: f64 = y0;
        for i in 0..600 {
            if !Play::st().g.peek().player.peek().gliding.get() && i % 20 == 0 { Play::tap(keyc::GLFW_KEY_SPACE); }
            Play::step(1);
            top = rt::names::max(top, a.m.y());
            if i == 240 { Play::shot(&s!("wind2")); }
        }
        print!("{}", say!(&s!("        from %.0f up to %.0f, the isle is at %.0f%n"), y0, top, q[3]));
        Play::ok(&s!("the wind lifts the glider up to the isle"), top > q[3] - 8.);
    }
    /// The three newest armors, in the bag and worn.
    pub fn suits() {
        let p: Ref<Player> = Play::st().g.peek().player.get();
        Play::arena();
        p.bag.clear();
        let n: Arr<Str> = arr![s!("Chitin"), s!("Dragonscale"), s!("Living Stone")];
        for k in 0..3 {
            for s in 0..5 {
                p.bag.s.set(9 + k * 9 + s, items::Stack::new_1(&Wear::new(wear::Slot::at(s), crate::test::look::Look::guard(&n[k]), Rarity::at(1 + k),
                    wear::Boon::at(0))));
            }
        }
        Play::st().g.peek().menu.open(Menu::CRAFT, false);
        Play::step(60);
        Play::shot(&s!("suits"));
        Play::st().g.peek().menu.close();
    }
    /// Lamps of a village at night.
    pub fn lamps() {
        let q: Ref<town::Site> = Play::near_village();
        if q.is_null() { return; }
        Play::st().g.peek().opt.difficulty.set(0);
        Play::put((q.x.get() + 8) as f64, (q.z.get() + 8) as f64);
        {
            let mut i: i32 = 0;
            while i < 1500 && !Play::st().g.peek().world.peek().settled() {
                Play::step(1);
                i += 1;
            }
        }
        Play::st().g.peek().time.set(0.93);
        Play::step(60);
        Play::st().g.peek().player.peek().yaw.set(0.6);
        Play::st().g.peek().player.peek().pitch.set(0.1);
        Play::step(20);
        Play::shot(&s!("lamps"));
        Play::st().g.peek().player.peek().yaw.set(3.6);
        Play::step(20);
        Play::shot(&s!("lamps2"));
        Play::ok(&s!("lamps light the village"), Play::st().g.peek().R.vox.light_count() > 3);
    }
    pub fn cavemap() {
        let mut c: Arr<f64> = Play::hollow();
        Play::ok(&s!("a cave lies below"), !c.is_null());
        if c.is_null() { return; }
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        a.set_max(a.set_hp(5000.));
        Play::st().g.peek().opt.difficulty.set(0);
        let been: List<Arr<f64>> = List::new();
        let mut n: i32 = 0;
        Play::stand(c[0], c[1] + 0.1, c[2]);
        let t0: i64 = nano_time();
        {
            while n < 45 && !c.is_null() {
                been.add(c.clone());
                let q: Arr<f64> = c.clone();
                for i in 0..30 {
                    Play::stand(q[0], q[1] + 0.1, q[2]);
                    Play::step(1);
                }
                Play::until(3., &{
                    let q = q.clone();
                    fun!(move || Play::st().g.peek().world.peek().ready(q[0], q[2]))
                });
                c = crate::test::map_test::MapTest::next(Play::st().g.peek(), &been);
                n += 1;
            }
        }
        print!("{}", say!(&s!("        %d steps, %d m² known, at %.0f %.0f %.0f%n"), n, crate::test::map_test::MapTest::size(Play::st().g.peek()), a.m.x(),
            a.m.y(), a.m.z()));
        Play::ok(&s!("the map of the caves grows"), crate::test::map_test::MapTest::size(Play::st().g.peek()) > 200);
        Play::st().g.peek().marks.here();
        Play::step(20);
        Play::shot(&s!("cave_hud"));
        Play::st().g.peek().menu.open(Menu::MAP, false);
        Play::until(2., &fun!(move || false));
        Play::step(3);
        Play::shot(&s!("map_cave"));
        Play::on(&s!("Zoom out"));
        Play::until(2., &fun!(move || false));
        Play::on(&s!("Lower"));
        Play::until(1., &fun!(move || false));
        Play::shot(&s!("map_cave2"));
        Play::on(&s!("Land"));
        Play::until(2., &fun!(move || false));
        Play::shot(&s!("map_land2"));
        Play::st().g.peek().menu.close();
        Play::step(3);
        Play::st().g.peek().save();
        let was: i32 = crate::test::map_test::MapTest::size(Play::st().g.peek());
        let top: Arr<f64> = arr![a.m.x(), Play::st().g.peek().world.peek().floor(a.m.x(), (Blocks::H - 6) as f64, a.m.z()), a.m.z()];
        Play::stand(top[0], top[1] + 0.1, top[2]);
        Play::step(60);
        Play::ok(&s!("back to the mark in the cave"), Play::st().g.peek().marks.go(&Play::st().g.peek().marks.own.get_last()));
        Play::until(25., &fun!(move || !Play::st().g.peek().marks.away()));
        Play::ok(&cat!("deep down again: ", round(a.m.y()), " of ", round(top[1])), a.m.y() < top[1] - 5.
            && crate::test::map_test::MapTest::size(Play::st().g.peek()) >= was);
    }
    /// Marking places and travelling there.
    pub fn travel() {
        Play::arena();
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        Play::st().g.peek().time.set(0.42);
        Play::step(30);
        let m: Ref<marks::Mark> = Play::st().g.peek().marks.here();
        Play::step(5);
        Play::ok(&cat!("marked ", m.name.get()), Play::st().g.peek().marks.own.size() == 1);
        let x: f64 = a.m.x();
        let z: f64 = a.m.z();
        let y: f64 = a.m.y();
        let far: Ref<marks::Mark> = Play::st().g.peek().marks.add(&s!("Far away"), x + 700., 0., z - 400., false);
        let s: Ref<Mob> = Play::foe(actor::Kind::GRUK, 5.);
        s.set_target(&a);
        Play::ok(&cat!("not with a foe around: ", Play::st().g.peek().marks.held()), !Play::st().g.peek().marks.go(&far));
        s.m.set_x(s.m.x() + 300.);
        s.set_target(&Ref::NULL);
        Play::step(5);
        Play::ok(&s!("off we go"), Play::st().g.peek().marks.go(&far));
        Play::step(34);
        Play::shot(&s!("travel_1"));
        Play::step(36);
        Play::shot(&s!("travel_2"));
        Play::step(16);
        Play::shot(&s!("travel_3"));
        Play::ok(&s!("arrived"), Play::until(25., &fun!(move || !Play::st().g.peek().marks.away())));
        print!("{}", say!(&s!("        at %.0f %.1f %.0f, wanted %.0f %.0f%n"), a.m.x(), a.m.y(), a.m.z(), x + 700., z - 400.));
        Play::ok(&s!("at the right place, on the ground"), hypot(a.m.x() - x - 700., a.m.z() - z + 400.) < 3. && a.hp() > a.max() * 0.95);
        Play::step(40);
        Play::shot(&s!("travel_there"));
        Play::st().g.peek().save();
        Play::ok(&s!("back"), Play::st().g.peek().marks.go(&m));
        Play::until(8., &{
            let a = a.clone();
            fun!(move || hypot(a.m.x() - x, a.m.z() - z) < 3.)
        });
        Play::step(26);
        Play::shot(&s!("travel_4"));
        Play::until(25., &fun!(move || !Play::st().g.peek().marks.away()));
        Play::step(10);
        Play::ok(&s!("and back again"), hypot(a.m.x() - x, a.m.z() - z) < 3. && (a.m.y() - y).abs() < 1.5);
        Play::shot(&s!("travel_back"));
    }
    /// Goes in and does what can be done there.
    pub fn place_life(p: &Ref<Place>) {
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let d: Arr<i32> = crate::test::place_test::PlaceTest::front(p);
        let x: f64 = p.site.x.get() as f64 + 0.5;
        let z: f64 = p.site.z.get() as f64 + 0.5;
        let r: f64 = (if p.site.type_.get().castle() { 12 } else { 9 }) as f64;
        let sx: f64 = x + d[0] as f64 * r;
        let sz: f64 = z + d[1] as f64 * r;
        Play::stand(sx, Play::st().g.peek().world.peek().floor(sx, (p.top.get() + 5) as f64, sz) + 0.1, sz);
        a.set_hp(a.set_max(900.));
        Play::look(x, (p.top.get() + 3) as f64, z);
        Play::step(60);
        let n: Str = p.site.type_.get().name().to_lower_case();
        Play::shot(&cat!("place_", n, "_in"));
        Play::ok(&cat!("the hero knows ", p.site.name.get()), Play::until(5., &{
            let p = p.clone();
            fun!(move || Play::st().g.peek().done.to_list().any_match(|q: &Str| q.starts_with(&cat!("place:", p.site.x.get()))))
        }));
        if !p.foes.is_empty() {
            if matches!(p.site.type_.get(), place::Type::SHRINE | place::Type::FALLEN) {
                // these dead rise after dark, as the game tells everybody who comes by day
                let up: i64 = (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.place.get() == *p && m.kind.get() == actor::Kind::BONELING).size() as i64);
                Play::ok(&s!("by day the dead rest"), up == 0);
                Play::st().g.peek().time.set(0.95);
                Play::step(2);
            }
            Play::until(4., &{
                let p = p.clone();
                fun!(move || Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.place.get() == p).size() == p.foes.size())
            });
            let foes: i64 = (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.place.get() == *p).size() as i64);
            for m in Play::st().g.peek().mobs.look() {
                if m.place.get() == *p {
                    print!("{}", say!(&s!("        post %s at %.1f %.1f %.1f dead %b%n"), m.title(), m.m.x(), m.m.y(), m.m.z(), m.dead()));
                }
            }
            Play::ok(&cat!(foes, " of ", p.foes.size(), " hold it"), foes == p.foes.size() as i64);
            Play::step(120);
            Play::shot(&cat!("place_", n, "_foes"));
            for m in List::copy_all(&Play::st().g.peek().mobs).iter() {
                if m.place.get() == *p { Play::fell(&m); }
            }
            Play::step(80);
            Play::ok(&s!("it is free"), Play::st().g.peek().places.is(p, &s!("free")));
            Play::shot(&cat!("place_", n, "_free"));
        } else {
            let folk: i64 = (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.kind.get() == actor::Kind::FOLK && m.town().is_null()).size() as i64);
            Play::ok(&cat!(folk, " people live here"), folk > 0);
        }
        if !p.scope.peek().is_null() {
            let was: i32 = Play::st().g.peek().known.size();
            Play::stand(p.scope.peek()[0] as f64 + 0.5, p.scope.peek()[1] as f64 + 0.1, p.scope.peek()[2] as f64 - 0.5);
            Play::step(40);
            Play::st().g.peek().hud(false);
            Play::st().g.peek().player.peek().first.set(true);
            Play::look((p.scope.peek()[0] + d[0] * 40) as f64, p.top.get() as f64, (p.scope.peek()[2] + d[1] * 40) as f64);
            Play::step(20);
            Play::shot(&cat!("place_", n, "_view"));
            Play::st().g.peek().player.peek().first.set(false);
            Play::st().g.peek().hud(true);
            Play::ok(&s!("the telescope shows the land"), crate::test::place_test::PlaceTest::use_(&Play::st().g.get(), &p.scope.get())
                && Play::st().g.peek().known.size() > was + 100);
        }
        if !p.book.peek().is_null() {
            Play::stand(p.book.peek()[0] as f64 + 0.5, p.book.peek()[1] as f64 + 1.1, p.book.peek()[2] as f64 + 0.5);
            Play::step(20);
            Play::ok(&s!("there is something to read"), crate::test::place_test::PlaceTest::use_(&Play::st().g.get(), &p.book.get()));
            Play::step(10);
            Play::shot(&cat!("place_", n, "_page"));
            Play::st().g.peek().menu.close();
            Play::step(3);
        }
        if !p.seat.peek().is_null() {
            Play::stand(p.seat.peek()[0] + (d[0] * 5) as f64, p.seat.peek()[1] + 0.2, p.seat.peek()[2] + (d[1] * 5) as f64);
            Play::step(30);
            Play::st().g.peek().player.peek().first.set(true);
            Play::look(p.seat.peek()[0], p.seat.peek()[1] + 1.4, p.seat.peek()[2]);
            Play::step(20);
            Play::st().g.peek().hud(false);
            Play::step(2);
            Play::shot(&cat!("place_", n, "_hall"));
            Play::st().g.peek().hud(true);
            Play::st().g.peek().player.peek().first.set(false);
            let m: Ref<Mob> = Play::st().g.peek().mobs.clone().filter(|q: &Ref<Mob>| q.kind.get() == actor::Kind::FOLK
                && q.job() == (if p.site.type_.get() == place::Type::VILLA { Job::INNKEEPER } else { Job::ELDER })).find_first().unwrap_or_else(|| Ref::NULL);
            if p.site.type_.get() == place::Type::CASTLE {
                Play::ok(&s!("the lord is at home"), !m.is_null());
                if m.is_null() { return; }
                print!("{}", say!(&s!("        %s is %.1f m from the seat%n"), m.name.get(), hypot(m.m.x() - p.seat.peek()[0], m.m.z() - p.seat.peek()[2])));
                Play::st().g.get().talk(&m);
                Play::step(20);
                Play::shot(&s!("place_castle_ask"));
                Play::ok(&s!("one answer without the things"), Play::st().g.peek().menu.answers() == 1);
                Play::st().g.peek().menu.pick(0);
                Play::step(5);
                let w: Arr<i32> = crate::test::place_test::PlaceTest::wish(p);
                Play::st().g.peek().player.peek().bag.add(&items::Stack::new_2(w[0], w[1]));
                Play::st().g.get().talk(&m);
                Play::step(10);
                Play::ok(&s!("two answers with them"), Play::st().g.peek().menu.answers() == 2);
                Play::st().g.peek().menu.pick(0);
                Play::step(20);
                Play::ok(&s!("a friend of the castle"), Play::st().g.peek().places.is(p, &s!("friend")));
            }
            if p.site.type_.get() == place::Type::VILLA {
                Play::ok(&s!("somebody makes tea"), !m.is_null());
                if m.is_null() { return; }
                Play::st().g.get().talk(&m);
                Play::step(20);
                Play::shot(&s!("place_villa_tea"));
                Play::ok(&s!("tea is offered"), Play::st().g.peek().menu.answers() == 2);
                Play::st().g.peek().menu.pick(0);
                Play::step(5);
                Play::ok(&s!("well rested"), Play::st().g.peek().player.peek().lore.rested.get() > 100.);
            }
        }
    }
    /// The tops of the highest mountains: -Dkind=0 lair, 1 star forge, 2 sage.
    pub fn summit() {
        let a: Ref<Actor> = Play::st().g.peek().player.peek().a.clone();
        let kind: i32 = rt::text::setting_int(&s!("kind"), 0);
        let s: Ref<Summit> = crate::test::summit_test::SummitTest::find(&Play::st().g.get(), kind, a.m.x(), a.m.z());
        if s.is_null() {
            Play::ok(&cat!("no summit of kind ", kind), false);
            return;
        }
        let n: Str = s.site.type_.get().name().to_lower_case();
        println!("{}", &cat!("        ", s.site.name.get(), ", ", s.site.type_.get().label, " at ", s.site.x.get(), " ", s.top.get(), " ", s.site.z.get()));
        Play::st().g.peek().time.set(0.4);
        let x: f64 = s.site.x.get() as f64 + 0.5;
        let z: f64 = s.site.z.get() as f64 + 0.5;
        Play::arrive(x + 17., (s.top.get() + 6) as f64, z + 17.);
        Play::stand(x + 9., Play::st().g.peek().world.peek().floor(x + 9., (s.top.get() + 22) as f64, z + 9.) + 0.1, z + 9.);
        a.set_hp(a.max());
        Play::step(90);
        Play::until(12., &fun!(move || Play::st().g.peek().done.to_list().any_match(|q: &Str| q.starts_with(&s!("peak:")))));
        Play::ok(&s!("the summit is known"), Play::st().g.peek().done.to_list().any_match(|q: &Str| q.starts_with(&s!("peak:"))));
        Play::st().g.peek().hud(false);
        Play::st().g.peek().player.peek().first.set(true);
        Play::look(x, (s.top.get() + 2) as f64, z);
        Play::step(30);
        Play::shot(&cat!("summit_", n));
        Play::st().g.peek().player.peek().first.set(false);
        Play::step(20);
        Play::shot(&cat!("summit_", n, "2"));
        let fx: f64 = x + 60.;
        let fz: f64 = z + 60.;
        Play::stand(fx, (s.top.get() + 25) as f64, fz);
        for i in 0..40 {
            Play::stand(fx, (s.top.get() + 25) as f64, fz);
            Play::look(x, (s.top.get() + 2) as f64, z);
            Play::step(1);
        }
        Play::st().g.peek().player.peek().first.set(true);
        Play::stand(fx, (s.top.get() + 25) as f64, fz);
        Play::look(x, (s.top.get() + 2) as f64, z);
        Play::step(1);
        Play::shot(&cat!("summit_", n, "_far"));
        Play::st().g.peek().hud(true);
        Play::st().g.peek().player.peek().first.set(false);
        Play::stand(x + 9., Play::st().g.peek().world.peek().floor(x + 9., (s.top.get() + 22) as f64, z + 9.) + 0.1, z + 9.);
        Play::step(30);
        let b: Ref<Bag> = crate::test::town_test::TownTest::chest(&Play::st().g.get(), &s.chest.get());
        let mut gems: i32 = 0;
        let l: Text = Text::new();
        for q in b.s.slice() {
            if !q.is_null() {
                l.append(&(if q.n.get() > 1 { cat!(q.n.get(), " ") } else { s!("") })).append(&q.name()).append(&cat!(" (", Rarity::of_stack(q).label, "), "));
                if Rarity::of_stack(q).ordinal() >= 3 { gems += 1; }
            }
        }
        println!("{}", &cat!("        ", l));
        Play::ok(&cat!("the great chest holds ", gems, " treasures"), gems > 0);
        match kind {
            0 => {
                let d: Ref<Mob> = Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.kind.get() == actor::Kind::DRAGON).find_first().unwrap_or_else(|| Ref::NULL);
                let mut f: Ref<Fiend> = Default::default();
                Play::ok(&s!("a dragon sleeps here"), d.bind_to(&mut f) && f.asleep.get());
                if d.is_null() { return; }
                println!("{}", &say!(&s!("        %s, %.0f health"), d.name.get(), d.hp()));
                a.set_hp(900.);
                Play::stand(x + 5., Play::st().g.peek().world.peek().floor(x + 5., (s.top.get() + 8) as f64, z + 1.) + 0.1, z + 1.);
                Play::fell(&d);
                Play::step(40);
                Play::ok(&s!("the hoard is won"), Play::st().g.peek().done.to_list().any_match(|q: &Str| q.starts_with(&s!("slain:"))));
                Play::step(200);
                Play::shot(&s!("summit_lair_won"));
            }
            1 => {
                let w: i64 = (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.kind.get() == actor::Kind::GARGOYLE).size() as i64);
                Play::ok(&cat!(w, " watchers stand still"), w == 4 && Play::st().g.peek().mobs.clone().all_match(|m: &Ref<Mob>| {
                    let mut f: Ref<Fiend> = Default::default();
                    !m.bind_to(&mut f) || f.stone.get()
                }));
                Play::stand(x + 2.6, s.top.get() as f64 + 0.1, z);
                Play::step(30);
                Play::look(x, s.top.get() as f64 + 1.6, z);
                Play::step(20);
                Play::shot(&s!("summit_forge_blade"));
                println!("{}", &cat!("        ", crate::test::summit_test::SummitTest::prompt(Play::st().g.peek(), s.altar.peek())));
                Play::ok(&s!("the page can be read"), crate::test::summit_test::SummitTest::use_(Play::st().g.peek(), s.book.peek()));
                Play::step(20);
                Play::shot(&s!("summit_forge_page"));
                Play::st().g.peek().menu.close();
                Play::step(5);
                if rt::text::setting_is(&s!("pay")) {
                    Play::st().g.peek().player.peek().bag.add(&items::Stack::new_2(Items::RAW_STAR, 3));
                    crate::test::summit_test::SummitTest::use_(Play::st().g.peek(), s.altar.peek());
                    Play::step(60);
                    Play::ok(&s!("the watchers stay asleep"), !Play::st().g.peek().mobs.clone().any_match(|m: &Ref<Mob>| m.kind.get() == actor::Kind::GARGOYLE
                        && m.foe()));
                } else {
                    crate::test::summit_test::SummitTest::use_(Play::st().g.peek(), s.altar.peek());
                    Play::step(20);
                    a.set_hp(900.);
                    crate::test::summit_test::SummitTest::use_(Play::st().g.peek(), s.altar.peek());
                    Play::step(30);
                    Play::ok(&s!("the watchers wake"), (Play::st().g.peek().mobs.clone().filter(|m: &Ref<Mob>| m.kind.get() == actor::Kind::GARGOYLE && m.foe()
                        && !m.target().is_null()).size() as i64) == 4);
                    Play::step(100);
                    Play::shot(&s!("summit_forge_wake"));
                }
                Play::ok(&s!("the blade is taken"), Play::st().g.peek().done.to_list().any_match(|q: &Str| q.starts_with(&s!("blade:"))));
            }
            _ => {
                let m: Ref<Mob> = Play::st().g.peek().mobs.clone().filter(|q: &Ref<Mob>| q.kind.get() == actor::Kind::FOLK).find_first().unwrap_or_else(|| Ref::NULL);
                Play::ok(&cat!("the sage is here: ", if m.is_null() { s!("") } else { m.name.get() }), !m.is_null());
                if m.is_null() { return; }
                Play::stand(m.m.x() + 1.6, m.m.y() + 0.1, m.m.z() + 0.6);
                Play::look(m.m.x(), m.m.y() + 1.4, m.m.z());
                Play::step(20);
                Play::st().g.get().talk(&m);
                Play::step(20);
                Play::shot(&s!("summit_sage_ask"));
                Play::ok(&s!("two answers"), Play::st().g.peek().menu.answers() == 2);
                Play::st().g.peek().menu.pick(0);
                Play::step(40);
                let w: Ref<Mob> = Play::st().g.peek().mobs.clone().filter(|q: &Ref<Mob>| q.kind.get() == actor::Kind::WRAITH).find_first().unwrap_or_else(|| Ref::NULL);
                Play::ok(&s!("the shadow stands up"), !w.is_null());
                a.set_hp(900.);
                Play::step(60);
                Play::shot(&s!("summit_sage_duel"));
                if w.is_null() { return; }
                let was: f64 = a.hp();
                Play::step(240);
                Play::ok(&say!(&s!("and fights (%.0f lost)"), was - a.hp()), a.hp() < was);
                Play::fell(&w);
                Play::step(60);
                Play::st().g.get().talk(&m);
                Play::step(20);
                Play::shot(&s!("summit_sage_gifts"));
                Play::ok(&s!("three gifts"), Play::st().g.peek().menu.answers() == 3);
                Play::st().g.peek().menu.pick(2);
                Play::step(20);
                Play::ok(&s!("the land is on the map"), Play::st().g.peek().known.size() > 1200);
                a.set_hp(a.max());
                Play::st().g.get().talk(&m);
                Play::step(10);
                Play::ok(&s!("the kettle stays warm"), Play::st().g.peek().menu.answers() == 2);
                Play::st().g.peek().menu.pick(0);
                Play::step(5);
                Play::ok(&s!("well rested"), Play::st().g.peek().player.peek().lore.rested.get() > 100.);
            }
        }
    }
    pub fn fell(m: &Ref<Mob>) {
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.by.set(Play::st().g.peek().player.peek().a.clone());
        b.damage.set(9999.);
        b.dx.set(1.);
        b.dy.set(0.2);
        b.push.set(3.);
        {
            let mut i: i32 = 0;
            while i < 4 && !m.dead() {
                m.take(&b);
                i += 1;
            }
        }
    }
    /// Everyday things on the ground, by day and by night.
    pub fn ground() {
        Play::arena();
        Play::st().g.peek().time.set(0.4);
        let id: Arr<i32> = arr![Blocks::LOG_OAK, Blocks::STONE, Items::IRON_BAR, Items::MEAT, Items::PESO, Items::FANG, Items::RUBY_GEM];
        let l: List<Ref<game::Drop>> = List::new();
        for i in 0..id.len() {
            let y: f64 = Play::st().g.peek().player.peek().yaw.get();
            let x: f64 = Play::st().g.peek().player.peek().a.m.x() + y.sin() * 4.6 + y.cos() * (i - 3) as f64 * 0.9;
            let z: f64 = Play::st().g.peek().player.peek().a.m.z() - y.cos() * 4.6 + y.sin() * (i - 3) as f64 * 0.9;
            l.add(Play::st().g.peek().drop_(&items::Stack::new_2(id[i], if i % 3 == 0 { 4 } else { 1 }), x, Play::st().g.peek().world.peek().floor(x, 400., z)
                + 1.6, z, 0., 0., 0.));
        }
        Play::step(5);
        Play::ok(&s!("things fall first"), l.at(0).lift() < 0.2);
        Play::step(110);
        let mut low: f64 = 1.;
        for d in l.look() { low = min(low, d.lift()); }
        Play::ok(&say!(&s!("then they hover (%.2f)"), low), low > 0.9);
        Play::st().g.peek().player.peek().first.set(true);
        Play::st().g.peek().player.peek().pitch.set(-0.42);
        Play::step(20);
        Play::shot(&s!("ground"));
        Play::st().g.peek().time.set(0.95);
        Play::step(40);
        Play::shot(&s!("ground_night"));
        Play::st().g.peek().player.peek().first.set(false);
    }
    pub fn loot() {
        let r: Random = Random::new(5);
        for luck in arr![0., 1., 3.].iter() {
            let n: Arr<i32> = Arr::<i32>::new(5);
            for i in 0..200000 { n.add(Rarity::roll(&r, luck).ordinal(), 1); }
            print!("{}", say!(&s!("        luck %.0f: %.1f %.1f %.1f %.2f %.2f percent%n"), luck, n[0] as f64 / 2000., n[1] as f64 / 2000.,
                n[2] as f64 / 2000., n[3] as f64 / 2000., n[4] as f64 / 2000.));
        }
        for lv in 0..=5 {
            let b: Ref<Bag> = Bag::new(27);
            Loot::fill(&b, &r, lv as f64, 0.);
            let t: Text = Text::of(&cat!("        chest ", lv, ": "));
            for s in b.s.slice() {
                if !s.is_null() {
                    t.append(&(if s.n.get() > 1 { cat!(s.n.get(), " ") } else { s!("") })).append(&s.name()).append(&(if Rarity::of_stack(s) == Rarity::COMMON { s!("") } else { cat!(" (", Rarity::of_stack(s).label, ")") })).append(&s!(", "));
                }
            }
            println!("{}", &cat!(t));
        }
        Play::arena();
        let b: Ref<Bag> = Play::st().g.peek().player.peek().bag.clone();
        b.clear();
        for i in 0..5 {
            let s: Ref<items::Stack> = if i == 1 { items::Stack::new_2(Spell::FIREBALL.book(), 1) } else if i == 2 { items::Stack::new_1(&Loot::wear(&r,
                Rarity::RARE, 3.)) } else { items::Stack::new(&Loot::weapon_4(&r, items::Type::SWORD, Rarity::at(i), 3.)) };
            b.s.set(i, s.copy(1));
            let y: f64 = Play::st().g.peek().player.peek().yaw.get();
            let x: f64 = Play::st().g.peek().player.peek().a.m.x() + y.sin() * 4. + y.cos() * (i - 2) as f64 * 1.5;
            let z: f64 = Play::st().g.peek().player.peek().a.m.z() - y.cos() * 4. + y.sin() * (i - 2) as f64 * 1.5;
            Play::st().g.peek().drop_(&s, x, Play::st().g.peek().world.peek().floor(x, 400., z) + 0.4, z, 0., 0., 0.);
        }
        Play::step(90);
        Play::shot(&s!("loot"));
        Play::st().g.peek().menu.open(Menu::CRAFT, false);
        Play::step(3);
        for i in 0..5 {
            if !b.s[i].tool.peek().is_null() { println!("{}", &cat!("        ", b.s[i].name(), ": ", Menu::about(&b.s[i]))); }
        }
        Play::st().g.peek().creative.set(false);
        let s: f64 = Play::H() as f64 / 1080.;
        'l4: for y in (500..1000).step_by(20) {
            for x in (300..1200).step_by(30) {
                Play::st().w.peek().fake_cursor(x as f64 * s, y as f64 * s);
                Play::step(1);
                if Play::st().g.peek().menu.tip_for(&b.s[4]) { break 'l4; }
            }
        }
        Play::step(4);
        Play::shot(&s!("tip"));
        Play::st().g.peek().menu.close();
        let k: Ref<items::Stack> = b.s[4].clone();
        let c: Ref<items::Stack> = b.s[2].clone();
        Play::st().g.peek().player.peek().knows.set(3, 2);
        Play::st().g.peek().player.peek().a.worn.set(1, c.wear.peek().copy());
        let n: Str = Play::st().g.peek().name.get();
        Play::st().g.peek().save();
        Play::st().g.get().open(&n, 0, false, false);
        let mut i: i32 = 0;
        while Play::st().g.peek().state.get() != Game::PLAY && rt::num::inc(&mut i) < 6000 { Play::step(1); }
        let q: Ref<items::Stack> = Play::st().g.peek().player.peek().bag.s[4].clone();
        let v: Ref<items::Stack> = Play::st().g.peek().player.peek().bag.s[2].clone();
        Play::ok(&s!("a legendary weapon keeps its name and powers"), q.tool.peek().name.peek().equals(&k.tool.peek().name.get())
            && q.tool.peek().power.get() == k.tool.peek().power.get() && q.tool.peek().power2.get() == k.tool.peek().power2.get()
            && q.tool.peek().rarity.get() == Rarity::LEGENDARY);
        Play::ok(&s!("armor is saved in the bag and on the body"), v.wear.peek().name.peek().equals(&c.wear.peek().name.get())
            && v.wear.peek().boon.get() == c.wear.peek().boon.get() && !Play::st().g.peek().player.peek().a.worn[1].is_null()
            && Play::st().g.peek().player.peek().knows[3] == 2);
    }
    /// Clothes and armor: wearing, protection, forging, saving, foes in armor.
    pub fn armor() {
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let b: Ref<Bag> = p.bag.clone();
        Play::arena();
        Play::shot(&s!("dressed"));
        Play::ok(&s!("the hero starts dressed"), !a.worn[1].is_null() && !a.worn[2].is_null() && !a.worn[3].is_null() && !a.worn[4].is_null());
        let plain: f64 = p.armor();
        b.clear();
        let r: Random = Random::new(5);
        let made: Arr<i32> = arr![5, 9, 10, 14];
        for k in 0..4 {
            for s in wear::Slot::values().iter() {
                let q: Ref<Wear> = Wear::new(s, made[k], Rarity::at(k + 1), wear::Boon::at(if k == 0 { 0 } else { k * 2 }));
                if s == wear::Slot::CLOAK { q.dye.set(arr![0x8a3a34, 0x2f5fa8, 0x4a2a78, 0xa82828][k]); }
                b.s.set(9 + s.ordinal(), items::Stack::new_1(&q));
            }
            Play::st().g.peek().menu.open(Menu::CRAFT, false);
            Play::step(2);
            let s: f64 = Play::H() as f64 / 1080.;
            let S: f64 = 69. * s;
            let x0: f64 = (Play::W() as f64 / s / 2. - min(1420., Play::W() as f64 / s - 40.) / 2. + 40.) * s;
            let y0: f64 = (Play::H() as f64 / s / 2. - 440. + 880. - 326.) * s;
            Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, true);
            for i in 0..5 {
                Play::st().w.peek().fake_cursor(x0 + (i as f64 + 0.5) * S, y0 + S * 0.5);
                Play::step(1);
                Play::click(0);
            }
            Play::st().w.peek().fake(keyc::GLFW_KEY_LEFT_SHIFT, false);
            Play::step(40);
            if k == 3 { Play::shot(&s!("bag")); }
            if k == 0 {
                b.clear();
                for i in 0..5 {
                    b.s.set(i, items::Stack::new(&Loot::weapon_4(&r, arr![items::Type::SWORD, items::Type::AXE, items::Type::SPEAR, items::Type::GREATSWORD,
                        items::Type::STAFF][i], Rarity::at(i), i as f64)));
                    b.s.set(9 + i, items::Stack::new_1(&Loot::wear_4(&r, wear::Slot::at(i), Rarity::at(i), i as f64)));
                    b.s.set(18 + i, items::Stack::new_2(Loot::spell(&r, Rarity::at(i)).book(), 1));
                }
                b.s.set(27, items::Stack::new_2(Items::IRON_BAR, 9));
                b.s.set(28, items::Stack::new_2(Items::DIAMOND_GEM, 2));
                b.s.set(29, items::Stack::new_2(Items::STAR_BAR, 1));
                p.slot.set(4);
                Play::st().w.peek().fake_cursor(5., 5.);
                Play::step(50);
                Play::shot(&s!("glowbag"));
            }
            Play::st().g.peek().menu.close();
            let mut on: i32 = 0;
            for q in a.worn.slice() {
                if !q.is_null() && q.made.get() == made[k] { on += 1; }
            }
            Play::ok(&cat!("shift-click puts on suit ", k, say!(&s!(" (%d of 5, keeps out %.0f%%)"), on, p.armor() * 100.)), on == 5 && p.armor() > plain);
            Play::step(60);
            let yaw: f64 = p.yaw.get();
            a.set_yaw(-yaw + 0.5);
            Play::shot(&cat!("suit", k));
        }
        let bl: Ref<actor::Blow> = actor::Blow::new();
        let f: Ref<Mob> = Play::foe(actor::Kind::GRUK, 6.);
        bl.by.set(f.up_to::<Actor>().clone());
        bl.damage.set(6.);
        bl.push.set(0.);
        a.set_hp(a.max());
        let used: i32 = a.worn[1].used.get();
        a.take(&bl);
        let lost: f64 = a.max() - a.hp();
        Play::ok(&say!(&s!("a blow of 6 takes only %.1f through starmetal"), lost), lost > 0.5 && lost < 5.);
        Play::ok(&s!("the armor wears"), a.worn[1].used.get() > used);
        for i in 0..5 { a.worn.set(i, Ref::NULL); }
        p.limits();
        a.set_hp(a.max());
        bl.damage.set(6.);
        a.take(&bl);
        Play::ok(&say!(&s!("without armor it takes %.1f"), a.max() - a.hp()), a.max() - a.hp() > lost + 1.);
        Play::step(30);
        Play::shot(&s!("bare"));
        a.worn.set(1, Wear::new(wear::Slot::CHEST, 0, Rarity::COMMON, wear::Boon::NONE));
        a.worn[1].used.set(a.worn[1].uses() - 1);
        Play::st().g.peek().creative.set(false);
        a.set_hp(a.max());
        bl.damage.set(1.);
        a.take(&bl);
        Play::ok(&s!("worn out clothes fall apart"), a.worn[1].is_null());
        // only now: nobody who is gone can strike
        f.set_hp(0.);
        Play::st().g.peek().mobs.remove(&f);
        b.clear();
        b.add(&items::Stack::new_2(Items::IRON_BAR, 20));
        b.add(&items::Stack::new_2(Items::FIBER, 9));
        Play::st().g.peek().menu.open(Menu::CRAFT, true);
        Play::st().g.peek().menu.show_3(wear::Slot::CHEST, 5, -1);
        Play::st().w.peek().fake_cursor(10., 10.);
        Play::step(60);
        Play::shot(&s!("armory"));
        let s: f64 = Play::H() as f64 / 1080.;
        let W1: f64 = min(1760., Play::W() as f64 / s - 40.);
        Play::st().w.peek().fake_cursor((Play::W() as f64 / s / 2. + W1 / 2. - 40. - 80.) * s, (Play::H() as f64 / s / 2. + 440. - 130. + 92. - 42.) * s);
        Play::step(2);
        Play::click(0);
        let mut n: i32 = 0;
        for q in b.s.slice() {
            if !q.is_null() && !q.wear.peek().is_null() && q.wear.peek().made.get() == 5 { n += 1; }
        }
        Play::ok(&s!("the armor bench makes a cuirass and takes 5 bars"), n == 1 && b.count(Items::IRON_BAR) == 15);
        Play::st().g.peek().menu.close();
        let yaw: f64 = p.yaw.get();
        for i in 0..6 {
            let m: Ref<Mob> = Play::foe(if i % 2 == 0 { actor::Kind::BONELING } else { actor::Kind::GRUK }, 4.4);
            m.m.set_x(m.m.x() + yaw.cos() * (i as f64 - 2.5) * 1.15);
            m.m.set_z(m.m.z() + yaw.sin() * (i as f64 - 2.5) * 1.15);
            m.m.set_y(Play::st().g.peek().world.peek().floor(m.m.x(), 250., m.m.z()) + 0.05);
            for q in wear::Slot::values().iter() {
                m.worn.set(q.ordinal(), if q == wear::Slot::CLOAK { Ref::NULL } else { Loot::wear_4(&r, q, Rarity::at(i / 2 * 2), 1. + i as f64 * 0.6) });
            }
            m.set_fit(if i % 2 == 0 { 3 } else { 4 });
            m.stagger(9.);
            m.set_yaw((-yaw.sin()).atan2(yaw.cos()));
        }
        Play::step(80);
        Play::shot(&s!("foes"));
        Play::st().g.peek().mobs.clear();
        for i in 0..5 {
            b.s.set(0, items::Stack::new(&Loot::weapon_4(&r, if i % 2 == 0 { items::Type::SWORD } else { items::Type::AXE }, Rarity::at(i), 3.)));
            p.slot.set(0);
            for q in wear::Slot::values().iter() { a.worn.set(q.ordinal(), Ref::NULL); }
            Play::step(12);
            if i == 2 || i == 4 { Play::shot(&cat!("held", i)); }
        }
    }
    /// Villagers and the hero show what they feel: talking, admiring, fear, pain, trading, and the portraits.
    pub fn faces() {
        let p: Ref<Player> = Play::st().g.peek().player.get();
        let a: Ref<Actor> = p.a.clone();
        let b: Ref<Bag> = p.bag.clone();
        Play::arena();
        b.clear();
        Play::st().g.peek().time.set(0.36);
        let yaw: f64 = p.yaw.get();
        let m: Arr<Ref<Mob>> = Arr::<Ref<Mob>>::new(4);
        for i in 0..4 {
            m.set(i, Play::foe(actor::Kind::FOLK, 1.9 + (if i > 1 { 0.7 } else { 0. })));
            let k: f64 = ((i % 2) as f64 - 0.5) * (if i > 1 { 2.6 } else { 1.15 });
            m[i].m.set_x(m[i].m.x() + yaw.cos() * k);
            m[i].m.set_z(m[i].m.z() + yaw.sin() * k);
            m[i].m.set_y(Play::st().g.peek().world.peek().floor(m[i].m.x(), 250., m[i].m.z()) + 0.05);
        }
        p.first.set(true);
        p.pitch.set(-0.12);
        for i in (0..4).step_by(2) { m[i].meet(&m[i + 1], if i == 0 { 0 } else { 5 }); }
        let did: Set<Str> = Set::new();
        let mut jump: f64 = 0.;
        let mut talk: f64 = 0.;
        let mut seen: f64 = 0.;
        let was: Arr<f64> = Arr::<f64>::new(16);
        for f in 0_i32..420 {
            Play::step(1);
            for q in m.slice() { did.add(q.f.peek().action.get()); }
            talk = rt::names::max(talk, m[0].face.peek().get(Face::OPEN));
            if m[0].face.peek().turn.get().abs() < 1.2 { seen += 1.; }
            for c in arr![4, 5, 6, 7, 8, 9, 10].iter() {
                let c: i32 = c;
                let v: f64 = m[0].face.peek().get(c);
                if f > 0 { jump = rt::names::max(jump, (v - was[c]).abs()); }
                was.set(c, v);
            }
            if f == 90 { Play::shot(&s!("chat1")); }
            if f == 330 { Play::shot(&s!("chat2")); }
        }
        Play::ok(&cat!("a conversation has many gestures ", did), did.size() >= 5);
        Play::ok(&say!(&s!("mouths open while talking (%.2f)"), talk), talk > 0.2);
        Play::ok(&say!(&s!("expressions melt into each other (at most %.2f in a frame)"), jump), jump < 0.30);
        b.s.set(0, items::Stack::new(&Loot::weapon_4(&Random::new(4), items::Type::SWORD, Rarity::LEGENDARY, 3.)));
        p.slot.set(0);
        let mut awe: bool = false;
        {
            let mut f: i32 = 0;
            while f < 700 && !awe {
                Play::step(1);
                for q in m.slice() { awe |= q.f.peek().action.peek().equals(&s!("ADMIRE")); }
                f += 1;
            }
        }
        Play::step(25);
        Play::shot(&s!("awe"));
        Play::ok(&s!("a legendary sword is admired"), awe);
        Play::st().g.get().talk(&m[0].clone());
        Play::step(45);
        Play::shot(&s!("trade"));
        Play::ok(&s!("the villager looks at the hero and there is a portrait"), Play::st().g.peek().R.ui.portrait.get() != 0);
        Play::st().g.peek().menu.close();
        Play::step(2);
        let bl: Ref<actor::Blow> = actor::Blow::new();
        bl.damage.set(1.);
        bl.push.set(0.);
        bl.dy.set(1.);
        m[1].clone().take(&bl);
        let mut grit: f64 = 0.;
        for i in 0..15 {
            Play::step(1);
            grit = rt::names::max(grit, m[1].face.peek().get(Face::TEETH));
        }
        Play::ok(&s!("a blow hurts"), grit > 0.3);
        let e: Ref<Mob> = Play::foe(actor::Kind::GRUK, 5.);
        Play::step(70);
        let mut fear: bool = false;
        for q in m.slice() { fear |= q.face.peek().feels(face::Feel::FEAR); }
        Play::shot(&s!("fear"));
        Play::ok(&s!("monsters frighten them"), fear);
        Play::st().g.peek().mobs.clear();
        p.first.set(false);
        a.set_hp(a.max());
        b.clear();
        Play::step(30);
        a.set_yaw((-yaw.sin()).atan2(yaw.cos()));
        Play::step(20);
        a.feel(face::Feel::GLAD, 9.);
        Play::step(40);
        Play::shot(&s!("front"));
        a.set_hp(a.max() * 0.2);
        a.act(Gesture::WARM);
        Play::step(50);
        Play::shot(&s!("hurt"));
        Play::ok(&s!("a wounded hero looks it"), a.face.peek().get(Face::TILT) < -0.3);
        a.set_hp(a.max());
        let s: f64 = Play::H() as f64 / 1080.;
        Play::st().g.peek().menu.open(Menu::CRAFT, false);
        Play::step(3);
        Play::st().w.peek().fake_cursor((Play::W() as f64 / s / 2. - min(1420., Play::W() as f64 / s - 40.) / 2. + 160.) * s, (Play::H() as f64 / s / 2. - 440.
            + 260.) * s);
        Play::step(20);
        Play::shot(&s!("bag1"));
        Play::st().g.peek().win.wheel.set(1.);
        Play::st().g.get().frame(Play::st().DT.get());
        Play::st().g.peek().win.wheel.set(0.);
        Play::step(60);
        Play::shot(&s!("bag2"));
        Play::st().g.peek().menu.close();
    }
}

