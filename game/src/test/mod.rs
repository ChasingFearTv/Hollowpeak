pub mod play;
pub mod frontier_check;
pub mod place_test;
pub mod tested;
pub mod town_test;
pub mod update_check;
mod labs;
mod waters;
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
pub mod audio_device_check;
pub mod installer_check;
pub mod launcher_check;
pub mod grip_check;
pub mod stride_test;
pub mod realm_test;
pub mod bounds;
pub mod gen_test;
pub mod river_test;
pub mod ore_test;
pub mod isle_test;
pub mod model_test;
pub mod legacy_terrain_check;
pub mod realm_play;
pub mod world_upgrade_check;
pub mod ecology_check;
pub mod ecology_bench;
pub mod startup_check;
pub mod save_copy;
pub mod material_check;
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
        "AudioDeviceCheck" => audio_device_check::AudioDeviceCheck::main(args),
        "SummitTest" => summit_test::SummitTest::main(args),
        "LegTest" => leg_test::LegTest::main(args),
        "ArmTest" => arm_test::ArmTest::main(args),
        "InstallerCheck" => installer_check::InstallerCheck::main(args),
        "LauncherCheck" => launcher_check::LauncherCheck::main(args),
        "GripCheck" => grip_check::GripCheck::main(args),
        "StrideTest" => stride_test::StrideTest::main(args),
        "Bounds" => bounds::Bounds::main(args),
        "GenTest" => gen_test::GenTest::main(args),
        "RiverTest" => river_test::RiverTest::main(args),
        "OreTest" => ore_test::OreTest::main(args),
        "IsleTest" => isle_test::IsleTest::main(args),
        "ModelTest" => model_test::ModelTest::main(args),
        "LegacyTerrainCheck" => legacy_terrain_check::LegacyTerrainCheck::main(args),
        "RealmPlay" => realm_play::RealmPlay::main(args),
        "WorldUpgradeCheck" => world_upgrade_check::WorldUpgradeCheck::main(args),
        "EcologyCheck" => ecology_check::EcologyCheck::main(args),
        "EcologyBench" => ecology_bench::EcologyBench::main(args),
        "StartupCheck" => startup_check::StartupCheck::main(args),
        "SaveCopy" => save_copy::SaveCopy::main(args),
        "MaterialCheck" => material_check::MaterialCheck::main(args),
        _ => panic!("no check is called {name}"),
    }
}
