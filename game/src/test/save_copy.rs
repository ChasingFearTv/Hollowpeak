#[allow(unused_imports)]
use crate::prelude::*;

/// Opens every world in a home folder and saves it at once, without playing, and reads and writes the options. Two versions of the game must leave the same
/// behind. Pass copies.
pub struct SaveCopy;
#[allow(dead_code)]
impl SaveCopy {
    pub fn main(args: &Arr<Str>) {
        let home: Path = Path::of(&args[0].clone());
        rt::text::set_setting(&s!("hp.script"), &s!("true"));
        let win: Ref<Window> = Window::new(&s!("Saves"), 960, 540, false, true, false);
        win.vsync(false);
        let q: Ref<Quality> = Quality::new();
        q.load(&home.resolve(&s!("graphics.txt")));
        q.save(&home.resolve(&s!("graphics.txt")));
        let g: Ref<Game> = Game::new(&win, &q, &home, false);
        g.opt.save(&home.resolve(&s!("options.txt")));
        {
            let end = attempt(|| -> Flow<()> {
                let dirs: List<Path> = Files::list(&home.resolve(&s!("worlds")));
                let end = attempt(|| -> Flow<()> {
                    for world in dirs.sorted().iter() {
                        g.open(&world.get_file_name().to_str(), 0, false, false);
                        g.save();
                        println!("{}", &cat!(world.get_file_name(), " seed ", g.seed.get(), " day ", g.day.get(), " level ",
                            g.player.peek().growth.level.get(), " at ", g.player.peek().a.m.x(), " ", g.player.peek().a.m.y(), " ", g.player.peek().a.m.z(),
                            ", ", g.chests.size(), " chests, ", g.world.peek().edits().size(), " changed chunks, ", g.done.size(), " done, errors ",
                            Log::st().errors.get()));
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
        g.close();
        g.sound.close();
        g.jobs.close();
        win.destroy();
        std::process::exit(if Log::st().errors.get() > 0 { 1 } else { 0 });
    }
}

