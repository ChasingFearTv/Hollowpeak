#[global_allocator]
static HEAP: rt::heap::Heap = rt::heap::Heap;

fn main() {
    game::hand::began();
    game::prof::begin();
    #[cfg(feature = "census")]
    let _ = rt::census::NAMES.set(game::prof::name_of);
    let a: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with("-D")).collect();
    let all = |l: &[String]| rt::Arr::from_vec(l.iter().map(|s| rt::Str::from(s.as_str())).collect());
    // a build out of the source folder never touches the worlds of the installed game by accident
    let own = std::env::current_exe().is_ok_and(|p| p.components().any(|c| c.as_os_str() == "target"));
    if own && rt::text::setting(&rt::Str::from("hp.home")).is_null() {
        rt::text::set_setting(&rt::Str::from("hp.home"), &rt::Str::from("test-home/built"));
    }
    if a.first().is_some_and(|a| a == "--run") {
        #[cfg(feature = "tests")]
        return game::test::run(&a[1], &all(&a[2..]));
        #[cfg(not(feature = "tests"))]
        {
            eprintln!("this build has no checks: cargo build --features tests");
            std::process::exit(2);
        }
    }
    game::hp::main::Main::main(&all(&a))
}
