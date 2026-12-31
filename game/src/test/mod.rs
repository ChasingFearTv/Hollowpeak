pub mod play;
pub mod frontier_check;
pub mod place_test;
pub mod tested;
pub mod town_test;
pub mod update_check;
pub mod beta_check;
pub mod door_check;
pub mod dungeon_test;
pub mod figure_check;
pub mod horse_check;
pub mod lineup;
pub mod leak;
pub mod look;
pub mod map_test;
pub mod own;
pub mod story_check;
pub mod summit_test;
pub mod leg_test;
pub mod arm_test;
pub mod arm_body;
pub mod installer_check;
pub mod launcher_check;
/// Runs one of them by its name.
pub fn run(name: &str, args: &rt::Arr<rt::Str>) {
    match name {
        "Play" => play::Play::main(args),
        "FrontierCheck" => frontier_check::FrontierCheck::main(args),
        "PlaceTest" => place_test::PlaceTest::main(args),
        "Tested" => tested::Tested::main(args),
        "TownTest" => town_test::TownTest::main(args),
        "DungeonTest" => dungeon_test::DungeonTest::main(args),
        "StoryCheck" => story_check::StoryCheck::main(args),
        "SummitTest" => summit_test::SummitTest::main(args),
        "LegTest" => leg_test::LegTest::main(args),
        "ArmTest" => arm_test::ArmTest::main(args),
        "InstallerCheck" => installer_check::InstallerCheck::main(args),
        "LauncherCheck" => launcher_check::LauncherCheck::main(args),
        _ => panic!("no check is called {name}"),
    }
}
