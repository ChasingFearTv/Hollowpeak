#[allow(unused_imports)]
use crate::prelude::*;

/// Pass a worlds directory. The game only opens temporary copies, never the originals.
pub struct WorldUpgradeCheck;
#[allow(dead_code)]
impl WorldUpgradeCheck {
    pub fn enter(game: &Ref<Game>, win: &Ref<Window>) {
        let limit: i64 = nano_time() + 90000000000;
        while game.state.get() == Game::LOADING && nano_time() < limit {
            game.frame(1_f64 / 60.);
            win.swap();
            win.poll();
        }
        if game.state.get() != Game::PLAY || Log::st().errors.get() != 0 { Ex::text(ExKind::Error, &cat!(s!("Could not enter world"))).throw(); }
        for i in 0..5 {
            game.frame(1_f64 / 60.);
            win.swap();
            win.poll();
        }
    }
    pub fn inventory(g: &Ref<Game>) -> Arr<i8> {
        let bytes: Output = Output::bytes();
        {
            let end = attempt(|| -> Flow<()> {
                let out: Output = bytes.clone();
                let end = attempt(|| -> Flow<()> {
                    g.player.peek().bag.write(&out);
                    for key in Set::copy_sorted(&g.chests.keys()).iter() {
                        out.write_long(key);
                        g.chests.get(&key).write(&out);
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                out.close();
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
        bytes.to_byte_array()
    }
    pub fn round_trip(g: &Ref<Game>, w: &Ref<Window>, folder: &Path) {
        let mut seed: i32 = Default::default();
        let mut version: i32 = Default::default();
        {
            let end = attempt(|| -> Flow<()> {
                let in_: Input = Input::open(&folder.resolve(&s!("player.dat"))).unpacked();
                let end = attempt(|| -> Flow<()> {
                    version = in_.read_int();
                    seed = in_.read_int();
                    println!("{}", &cat!("Reading save format ", say!(s!("%x"), version)));
                    #[allow(unreachable_code)] Flow::On
                });
                in_.close();
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
        let name: Str = folder.get_file_name().to_str();
        g.open(&name, !seed, false, false);
        if g.seed.get() != seed || Log::st().errors.get() != 0 { Ex::text(ExKind::Error, &cat!(s!("Save did not load"))).throw(); }
        WorldUpgradeCheck::enter(g, w);
        println!("{}", &s!("World entered"));
        let edits: Map<i64, Map<i32, i32>> = g.world.peek().edits();
        let done: Set<Str> = Set::copy(&g.done.to_list());
        let items: Arr<i8> = WorldUpgradeCheck::inventory(g);
        let lands: Lands = g.lands.get();
        let generation: gen_::Generation = g.world.peek().shared.generation.get();
        let expected: gen_::Generation = if version == 0x48505041 { gen_::Generation::TIDES } else if version == 0x48505039 { gen_::Generation::VAST } else if version == 0x48505038 { gen_::Generation::REALMS } else if version == 0x48505036 { gen_::Generation::WILDS } else if version == 0x48505035 { gen_::Generation::ECOLOGY } else if Files::exists(&folder.resolve(&s!("frontier.v1"))) { gen_::Generation::FRONTIER } else { gen_::Generation::CLASSIC };
        if generation != expected { Ex::text(ExKind::Error, &cat!(cat!("Wrong generator ", generation))).throw(); }
        let mut probe: Ref<Chunk> = Chunk::new(-7, 3);
        g.world.peek().main.generate(&probe);
        let original: i64 = crate::test::legacy_terrain_check::LegacyTerrainCheck::checksum(&probe);
        let creative: bool = g.creative.get();
        let frontier: bool = g.world.peek().shared.frontier.get();
        let level: i32 = g.player.peek().growth.level.get();
        let day: i32 = g.day.get();
        let x: f64 = g.player.peek().a.m.x();
        let y: f64 = g.player.peek().a.m.y();
        let z: f64 = g.player.peek().a.m.z();
        g.save();
        g.open(&name, !seed, !creative, false);
        if Log::st().errors.get() != 0 || g.seed.get() != seed || g.lands.get() != lands || g.creative.get() != creative
            || g.world.peek().shared.generation.get() != generation || g.world.peek().shared.frontier.get() != frontier || g.day.get() != day
            || g.player.peek().growth.level.get() != level || x != g.player.peek().a.m.x() || y != g.player.peek().a.m.y() || z != g.player.peek().a.m.z()
                || !g.done.equals(&done) || !g.world.peek().edits().equals(&edits) || !Arr::same_all(&items,
                    &WorldUpgradeCheck::inventory(g)) { Ex::text(ExKind::Error, &cat!(s!("World or character changed on reload"))).throw(); }
        probe = Chunk::new(-7, 3);
        g.world.peek().main.generate(&probe);
        if original != crate::test::legacy_terrain_check::LegacyTerrainCheck::checksum(&probe) { Ex::text(ExKind::Error,
            &cat!(s!("Terrain changed after reload"))).throw(); }
        WorldUpgradeCheck::enter(g, w);
        if Log::st().errors.get() != 0 { Ex::text(ExKind::Error, &cat!(s!("Errors after reload"))).throw(); }
        WorldUpgradeCheck::library(g, w, folder, generation);
        println!("{}", &cat!("Round trip passed, frontier=", frontier, ", edited chunks=", edits.size()));
    }
    pub fn number(folder: &Path) -> i32 {
        {
            let end = attempt(|| -> Flow<i32> {
                let in_: Input = Input::open(&folder.resolve(&s!("player.dat"))).unpacked();
                let end = attempt(|| -> Flow<i32> {
                    return Flow::Return(in_.read_int());
                    #[allow(unreachable_code)] Flow::On
                });
                in_.close();
                match end {
                    Ok(Flow::On) => unreachable!(),
                    Ok(Flow::Return(v)) => { return Flow::Return(v); }
                    #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                    Err(e) => e.throw(),
                }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => unreachable!(),
                Ok(Flow::Return(v)) => { return v; }
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) => e.throw(),
            }
        }
    }
    /// An older world with a block of the material library in it, or an item, gets a number that older versions refuse, until the last of them is gone.
    pub fn library(g: &Ref<Game>, w: &Ref<Window>, folder: &Path, generation: gen_::Generation) {
        let wilds: bool = generation == gen_::Generation::WILDS;
        let tides: bool = generation == gen_::Generation::TIDES;
        let vast: bool = tides || generation == gen_::Generation::VAST;
        let realms: bool = vast || generation == gen_::Generation::REALMS;
        let before: i32 = WorldUpgradeCheck::number(folder);
        let marked: i32 = if tides { 0x48505041 } else if vast { 0x48505039 } else if realms { 0x48505038 } else if wilds { 0x48505036 } else { 0x48505037 };
        if before != (if tides { 0x48505041 } else if vast { 0x48505039 } else if realms { 0x48505038 } else if wilds { 0x48505036 } else if generation == gen_::Generation::ECOLOGY { 0x48505035 } else { 0x48505034 }) { Ex::text(ExKind::Error, &cat!(s!("Marked without cause"))).throw(); }
        let x: i32 = g.player.peek().a.m.x().floor() as i32;
        let y: i32 = g.player.peek().a.m.y().floor() as i32 + 4;
        let z: i32 = g.player.peek().a.m.z().floor() as i32;
        let old: i32 = g.world.peek().get(x, y, z);
        let v: i32 = Blocks::form(Blocks::LIB0 + 57, Blocks::S_STAIR + 3);
        let density: i32 = g.world.peek().raw(x, y, z);
        g.world.get().set(x, y, z, v, 0);
        g.save();
        if WorldUpgradeCheck::number(folder) != marked { Ex::text(ExKind::Error, &cat!(s!("A library block did not mark the save"))).throw(); }
        g.open(&folder.get_file_name().to_str(), 0, false, false);
        WorldUpgradeCheck::enter(g, w);
        if Log::st().errors.get() != 0 || g.world.peek().shared.generation.get() != generation || g.world.peek().get(x, y, z) != v { Ex::text(ExKind::Error,
            &cat!(s!("Library block or generator lost"))).throw(); }
        g.world.get().set(x, y, z, old, density);
        g.player.peek().bag.s.set(30, items::Stack::new_2(Blocks::LIB0 + 99, 3));
        g.save();
        if WorldUpgradeCheck::number(folder) != marked { Ex::text(ExKind::Error, &cat!(s!("A library item did not mark the save"))).throw(); }
        g.player.peek().bag.s.set(30, Ref::NULL);
        g.save();
        if WorldUpgradeCheck::number(folder) != before { Ex::text(ExKind::Error, &cat!(s!("The mark stayed without cause"))).throw(); }
    }
    pub fn main(args: &Arr<Str>) {
        if args.len() != 1 { Ex::text(ExKind::IllegalArgument, &s!("Pass a worlds directory")).throw(); }
        let source: Path = Path::of(&args[0]).to_absolute_path();
        let home: Path = crate::hand::temp_folder(&s!("hollowpeak-compat-"));
        let mut total: i32 = 0;
        {
            let end = attempt(|| -> Flow<()> {
                let worlds: Path = Files::create_directories(&home.resolve(&s!("worlds")));
                {
                    let end = attempt(|| -> Flow<()> {
                        let dirs: List<Path> = Files::list(&source);
                        let end = attempt(|| -> Flow<()> {
                            for old in dirs.sorted().iter() {
                                if !Files::is_regular_file(&old.resolve(&s!("player.dat"))) { continue; }
                                let copy: Path = Files::create_directories(&worlds.resolve(&cat!("test-", { total += 1; total })));
                                {
                                    let end = attempt(|| -> Flow<()> {
                                        let files: List<Path> = Files::list(&old);
                                        let end = attempt(|| -> Flow<()> {
                                            for f in files.clone().iter() {
                                                if Files::is_regular_file(&f) { Files::copy(&f, &copy.resolve_path(&f.get_file_name())); }
                                            }
                                            #[allow(unreachable_code)] Flow::On
                                        });
                                        match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                                        #[allow(unreachable_code)] Flow::On
                                    });
                                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                                }
                            }
                            #[allow(unreachable_code)] Flow::On
                        });
                        match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                }
                if total == 0 { Ex::text(ExKind::Error, &cat!(s!("No saves found"))).throw(); }
                rt::text::set_setting(&s!("hp.script"), &s!("true"));
                let win: Ref<Window> = Window::new(&s!("World compatibility"), 960, 540, false, true, false);
                win.vsync(false);
                let q: Ref<Quality> = Quality::new();
                q.preset(0);
                q.rt(0);
                let g: Ref<Game> = Game::new(&win, &q, &home, false);
                {
                    let end = attempt(|| -> Flow<()> {
                        for i in 1..=total { WorldUpgradeCheck::round_trip(&g, &win, &worlds.resolve(&cat!("test-", i))); }
                        g.open_5(&s!("wilds"), -62819, Lands::CRYSTAL, false, false);
                        if g.world.peek().shared.generation.get() != gen_::Generation::newest() { Ex::text(ExKind::Error,
                            &cat!(s!("New world version"))).throw(); }
                        WorldUpgradeCheck::enter(&g, &win);
                        g.save();
                        WorldUpgradeCheck::round_trip(&g, &win, &worlds.resolve(&s!("wilds")));
                        println!("{}", &cat!(total, " existing worlds and one new world saved and reopened"));
                        #[allow(unreachable_code)] Flow::On
                    });
                    g.close();
                    g.sound.close();
                    g.jobs.close();
                    win.destroy();
                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                }
                #[allow(unreachable_code)] Flow::On
            });
            {
                let end = attempt(|| -> Flow<()> {
                    let files: List<Path> = Files::walk(&home, 99);
                    let end = attempt(|| -> Flow<()> {
                        for f in files.sorted_by(|a, b| rt::Key::order(b, a)).iter() { Files::delete_if_exists(&f); }
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                    #[allow(unreachable_code)] Flow::On
                });
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
            }
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
    }
}

