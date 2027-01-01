// the finished game opens no black window for text
#![cfg_attr(not(feature = "tests"), windows_subsystem = "windows")]
#[global_allocator]
static HEAP: rt::heap::Heap = rt::heap::Heap;

/// The finished game keeps its files in the folder "app" beside the program, wherever it was started from. "app/Hollowpeak.cfg" can hold
/// more settings, one name=value in each line; $ROOTDIR is the folder of the program. What was said at the start goes first.
fn beside() {
    let Some(root) = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.to_path_buf())) else { return };
    let app = root.join("app");
    if !app.join("res/version.txt").is_file() {
        return;
    }
    let say = |k: &str, v: &str| {
        let k = rt::Str::from(k);
        if rt::text::setting(&k).is_null() {
            rt::text::set_setting(&k, &rt::Str::from(v));
        }
    };
    for l in std::fs::read_to_string(app.join("Hollowpeak.cfg")).unwrap_or_default().lines() {
        if let Some((k, v)) = l.split_once('=').filter(|_| !l.starts_with('#')) {
            say(k.trim(), &v.trim().replace("$ROOTDIR", &root.to_string_lossy()))
        }
    }
    for k in ["res", "art", "made", "spirv"] {
        say(&format!("engine.{k}"), &app.join(k).to_string_lossy())
    }
}

/// The updater of an older version starts the game with pipes for what it says, and ends at once. Printing into a closed pipe would stop the game.
fn quiet() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetStdHandle(which: u32, h: usize) -> i32;
    }
    if std::env::var_os("HOLLOWPEAK_PREVIOUS").is_some() {
        unsafe {
            SetStdHandle(-11i32 as u32, 0);
            SetStdHandle(-12i32 as u32, 0);
        }
    }
}

fn main() {
    quiet();
    game::hand::began();
    game::prof::begin();
    #[cfg(feature = "census")]
    let _ = rt::census::NAMES.set(game::prof::name_of);
    beside();
    let a: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with("-D")).collect();
    let all = |l: &[String]| rt::Arr::from_vec(l.iter().map(|s| rt::Str::from(s.as_str())).collect());
    // a build out of the source folder never touches the worlds of the installed game by accident
    let own = std::env::current_exe().is_ok_and(|p| p.components().any(|c| c.as_os_str() == "target"));
    if own && rt::text::setting(&rt::Str::from("hp.home")).is_null() {
        rt::text::set_setting(&rt::Str::from("hp.home"), &rt::Str::from("test-home/built"));
    }
    if a.first().is_some_and(|a| a == "--run") {
        #[cfg(feature = "tests")]
        {
            let end = rt::attempt(|| game::test::run(&a[1], &all(&a[2..])));
            if let Err(e) = &end {
                println!("{}", e.trace());
            }
            rt::quit(end.is_err() as i32)
        }
        #[cfg(not(feature = "tests"))]
        {
            eprintln!("this build has no checks: cargo build --features tests");
            rt::quit(2);
        }
    }
    game::hp::main::Main::main(&all(&a));
    rt::quit(0)
}
