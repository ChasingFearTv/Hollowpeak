//! How the rooms of the deep places lie: two route graphs for each family. All of it is measured from the way in, which looks to -z, and is
//! turned and mirrored for the place it is built at.
//! r name deck x z half-width half-depth height; w name from-deck to-deck x z side-of-the-upper-landing side-of-the-lower (deck -1 is the
//! land above); l one other; g one other gate.
use crate::build::ids::Den as D;

pub const CRYPT: [&str; 2] = [
    "w in -1 0 0 0 2 3
r narthex 0 0 17 5 4 5
r scriptorium 0 -17 17 5 4 5
r bell_loft 0 17 17 5 5 6
r nave 0 0 39 5 11 9
r west_chapel 0 -16 33 4 5 6
r east_chapel 0 16 36 4 5 6
r choir 0 0 62 6 5 7
w down 0 1 17 62 2 3
r undercroft 1 0 62 6 5 6
r ossuary 1 17 80 5 5 5
r reliquary 1 0 80 5 4 6
r vault 1 -17 80 4 4 5
r return_gallery 1 -17 62 4 6 5
w back 0 1 -15 47 2 3
l in narthex
l narthex scriptorium
l narthex bell_loft
l narthex nave
l nave west_chapel
l nave east_chapel
l east_chapel bell_loft
g nave choir 1
l choir down
l down undercroft
l down ossuary
l ossuary reliquary
l undercroft reliquary
l reliquary vault
l vault return_gallery
l return_gallery back
g back nave 2",
    "w in -1 0 0 0 2 3
r narthex 0 0 17 4 4 5
r scriptorium 0 -17 16 5 4 5
r nave 0 -8 35 13 5 9
r east_chapel 0 17 35 5 4 6
r west_chapel 0 -17 53 5 5 6
r choir 0 1 53 6 5 7
r bell_loft 0 18 53 4 5 6
w down 0 1 1 71 2 3
r undercroft 1 -20 73 10 4 6
r ossuary 1 17 73 5 5 5
r reliquary 1 1 89 5 4 6
r vault 1 17 90 4 4 5
r return_gallery 1 -30 55 4 5 5
w back 0 1 -30 36 2 3
l in narthex
l narthex scriptorium
l narthex nave
l scriptorium nave
l nave east_chapel
l nave west_chapel
l east_chapel bell_loft
g nave choir 1
l choir down
l down undercroft
l down ossuary
l down reliquary
l ossuary vault
l reliquary vault
l undercroft return_gallery
l return_gallery back
g back nave 2",
];
pub const ABBEY: [&str; 2] = [
    "w in -1 0 0 0 2 3
r gatehouse 0 0 17 5 4 5
r cloister 0 0 42 12 12 5
r garden 0 0 42 7 7 9
r east_wing 0 27 42 7 7 6
r west_wing 0 -27 42 7 7 6
r refectory 0 25 22 7 5 6
r dormitory 0 -25 22 7 5 5
r kitchen 0 25 62 5 4 5
r infirmary 0 -25 62 5 5 5
r chapter_house 0 0 67 6 5 7
w cellar 0 1 4 42 2 3
r root_cellar 1 -6 42 4 6 6
r cistern 1 -25 42 5 5 5
r seed_vault 1 -6 62 4 4 5
w back 0 1 14 68 3 2
l in gatehouse
l gatehouse cloister
l gatehouse refectory
l gatehouse dormitory
l refectory east_wing
l dormitory west_wing
l cloister east_wing
l cloister west_wing
l east_wing kitchen
l west_wing infirmary
l infirmary chapter_house
l cloister chapter_house
g cloister garden 1
l garden cellar
l cellar root_cellar
l root_cellar cistern
l root_cellar seed_vault
l seed_vault back
g back chapter_house 2",
    "w in -1 0 0 0 2 3
r gatehouse 0 0 17 4 4 5
r library 0 -18 17 6 5 5
r dormitory 0 18 17 6 5 5
r west_wing 0 -24 40 7 7 6
r east_wing 0 24 40 7 7 6
r refectory 0 0 36 7 5 6
r cloister 0 0 64 12 12 5
r garden 0 0 64 7 7 9
r infirmary 0 -27 64 6 5 5
r kitchen 0 27 64 6 5 5
w cellar 0 1 4 64 2 3
r root_cellar 1 -6 64 4 6 6
r cistern 1 -25 64 5 5 5
r seed_vault 1 -6 85 4 4 5
w back 0 1 10 87 2 3
l in gatehouse
l gatehouse library
l gatehouse refectory
l library west_wing
l dormitory east_wing
l refectory west_wing
l refectory east_wing
l west_wing infirmary
l east_wing kitchen
l infirmary cloister
l kitchen cloister
g cloister garden 1
l garden cellar
l cellar root_cellar
l root_cellar cistern
l root_cellar seed_vault
l seed_vault back
g back cloister 2",
];
pub const MINT: [&str; 2] = [
    "w in -1 0 0 0 2 3
r gate_hall 0 0 17 5 4 5
r clerks_office 0 -17 17 5 4 5
r guard_room 0 17 17 4 4 5
r accounting_hall 0 0 36 6 7 7
r east_floor 0 18 36 8 7 7
r west_floor 0 -18 36 8 7 7
r sluice_works 0 0 56 5 5 6
r assay_office 0 18 56 5 5 5
r counting_room 0 35 56 4 4 5
r melting_house 0 -18 56 5 5 6
r paymasters_lodge 0 -35 56 4 4 5
w down 0 1 0 74 2 3
r strongroom 1 0 91 6 5 6
r vault 1 17 91 4 4 5
r return_gallery 1 -18 91 5 4 5
w back 0 1 -18 74 2 3
l in gate_hall
l gate_hall clerks_office
l gate_hall guard_room
l gate_hall accounting_hall
l accounting_hall east_floor
l accounting_hall west_floor
l accounting_hall sluice_works
l sluice_works assay_office
l sluice_works melting_house
g assay_office counting_room 3
l melting_house paymasters_lodge
g sluice_works down 1
l down strongroom
l strongroom vault
l strongroom return_gallery
l return_gallery back
g back melting_house 2",
    "w in -1 0 0 0 2 3
r gate_hall 0 0 17 4 4 5
r paymasters_lodge 0 17 16 5 4 5
r counting_room 0 34 16 4 4 5
r accounting_hall 0 0 36 6 7 7
r east_floor 0 18 36 8 7 7
r west_floor 0 -18 36 8 7 7
r sluice_works 0 0 57 5 5 6
r clerks_office 0 -20 57 6 5 5
r guard_room 0 -38 57 5 4 5
r assay_office 0 20 57 5 5 5
r melting_house 0 20 75 5 5 6
w down 0 1 -20 77 2 3
r strongroom 1 0 80 6 5 6
r vault 1 0 97 4 4 5
r return_gallery 1 18 80 4 5 5
w back 0 1 36 78 3 2
l in gate_hall
l gate_hall paymasters_lodge
g paymasters_lodge counting_room 3
l gate_hall accounting_hall
l accounting_hall east_floor
l accounting_hall west_floor
l accounting_hall sluice_works
l sluice_works clerks_office
l clerks_office guard_room
l sluice_works assay_office
l assay_office melting_house
g clerks_office down 1
l down strongroom
l strongroom vault
l strongroom return_gallery
l return_gallery back
g back melting_house 2",
];
pub const REFUGE: [&str; 2] = [
    "w in -1 0 0 0 2 3
r vestibule 0 0 16 4 4 4
r locker_room 0 -16 16 4 4 4
r clinic 0 16 16 5 4 4
r inspection 0 0 31 4 4 4
r security 0 -16 31 4 4 4
r reception 0 16 31 5 4 4
r orientation_theater 0 -8 47 12 5 5
r stair_hall 0 16 47 5 5 5
w one 0 1 31 47 2 3
r commons 1 12 47 8 5 5
r dormitory 1 -14 47 9 5 4
r kitchen 1 0 31 4 4 4
r nursery 1 -16 31 5 4 4
r laundry 1 16 31 5 4 4
r infirmary 1 -16 16 4 4 4
r observation_gallery 1 0 16 5 4 4
r records 1 17 16 5 4 4
w two 1 2 31 29 2 3
r maintenance 2 16 31 5 4 4
r generator 2 16 47 5 5 5
r pump_room 2 0 47 5 5 5
r filtration 2 -16 47 5 5 5
r shelter_control 2 0 31 5 4 4
r cold_store 2 -16 31 5 4 4
r reserve_vault 2 0 16 5 4 7
r escape_stair 2 17 16 4 4 5
w out -1 2 31 8 2 3
l in vestibule
l vestibule locker_room
l vestibule inspection
l locker_room security
l inspection reception
l inspection security
l reception clinic
l inspection orientation_theater
l reception stair_hall
l orientation_theater stair_hall
l stair_hall one
l one commons
l commons dormitory
l commons laundry
l laundry kitchen
l kitchen nursery
l kitchen observation_gallery
l dormitory nursery
l nursery infirmary
l infirmary observation_gallery
l observation_gallery records
l records laundry
l laundry two
l two maintenance
l maintenance generator
l maintenance shelter_control
l generator pump_room
l pump_room shelter_control
l pump_room filtration
l filtration cold_store
l cold_store shelter_control
g shelter_control reserve_vault 1
g reserve_vault escape_stair 1
l escape_stair out",
    "w in -1 0 0 0 2 3
r vestibule 0 0 16 4 4 4
r security 0 16 16 4 4 4
r inspection 0 -16 16 4 4 4
r clinic 0 -16 31 5 4 4
r locker_room 0 0 31 4 4 4
r reception 0 16 31 5 4 4
r stair_hall 0 -14 47 5 5 5
r orientation_theater 0 9 47 11 5 5
w one 0 1 -30 47 2 3
r commons 1 -11 47 8 5 5
r dormitory 1 13 47 9 5 4
r laundry 1 16 31 5 4 4
r kitchen 1 -16 31 5 4 4
r infirmary 1 0 31 4 4 4
r records 1 -17 16 5 4 4
r observation_gallery 1 0 16 5 4 4
r nursery 1 17 16 5 4 4
w two 1 2 -31 29 2 3
r maintenance 2 -16 31 5 4 4
r cold_store 2 -16 47 5 5 4
r pump_room 2 0 47 5 5 5
r generator 2 16 47 5 5 5
r filtration 2 16 31 5 4 4
r shelter_control 2 0 31 5 4 4
r reserve_vault 2 0 16 5 4 7
r escape_stair 2 -17 16 4 4 5
w out -1 2 -31 8 2 3
l in vestibule
l vestibule security
l vestibule inspection
l security reception
l inspection clinic
l clinic locker_room
l locker_room reception
l clinic stair_hall
l stair_hall orientation_theater
l orientation_theater reception
l stair_hall one
l one commons
l commons dormitory
l commons kitchen
l kitchen infirmary
l dormitory laundry
l laundry infirmary
l infirmary observation_gallery
l observation_gallery records
l records kitchen
l observation_gallery nursery
l nursery laundry
l kitchen two
l two maintenance
l maintenance cold_store
l cold_store pump_room
l maintenance shelter_control
l shelter_control pump_room
l pump_room generator
l generator filtration
l filtration shelter_control
g shelter_control reserve_vault 1
g reserve_vault escape_stair 1
l escape_stair out",
];
pub const EMBER: [&str; 2] = [
    "w in -1 0 0 0 2 3
r loading_bay 0 0 17 6 4 6
r tally_office 0 -18 17 5 4 5
r ore_store 0 18 17 5 4 5
r sorting_floor 0 0 34 6 5 6
r kiln_room 0 -18 34 5 5 6
r valve_school 0 18 34 5 5 5
r canteen 0 0 51 6 5 5
r washroom 0 -18 51 5 4 5
r bunks 0 18 51 5 5 5
w one 0 1 0 66 2 2
r gauge_hall 1 0 49 6 5 7
r second_feed 1 -18 49 5 5 6
r third_feed 1 18 49 5 5 6
r fourth_feed 1 -18 32 5 5 6
r bypass 1 18 32 5 5 6
r coal_store 1 -35 49 4 5 5
r engine_room 1 35 49 4 5 6
r foundry 1 0 29 6 8 8
r casting_house 1 0 11 6 4 6
r foremans_vault 1 -18 12 5 4 5
r freight_return 1 18 12 5 4 5
w out -1 1 34 10 2 3
l in loading_bay
l loading_bay tally_office
l loading_bay ore_store
l loading_bay sorting_floor
l tally_office kiln_room
l sorting_floor kiln_room
l sorting_floor valve_school
l sorting_floor canteen
l canteen washroom
l canteen bunks
l valve_school bunks
l canteen one
l one gauge_hall
l gauge_hall second_feed
l gauge_hall third_feed
l second_feed fourth_feed
l third_feed bypass
l second_feed coal_store
l third_feed engine_room
g gauge_hall foundry 1
l foundry casting_house
l casting_house foremans_vault
l casting_house freight_return
l freight_return out",
    "w in -1 0 0 0 2 3
r loading_bay 0 0 17 5 4 6
r ore_store 0 -17 17 5 4 5
r tally_office 0 17 17 5 4 5
r kiln_room 0 -17 34 5 5 6
r sorting_floor 0 0 34 5 5 6
r bunks 0 17 34 5 5 5
r valve_school 0 -17 51 5 5 5
r canteen 0 0 51 5 5 5
r washroom 0 17 51 5 4 5
w one 0 1 34 34 2 3
r gauge_hall 1 17 34 6 5 7
r second_feed 1 17 17 5 5 6
r third_feed 1 17 51 5 5 6
r bypass 1 34 16 5 5 6
r fourth_feed 1 34 52 5 5 6
r coal_store 1 0 16 5 4 5
r engine_room 1 0 52 5 5 6
r foundry 1 -4 34 8 6 8
r casting_house 1 -23 34 5 5 6
r foremans_vault 1 -23 52 5 5 5
r freight_return 1 -23 16 5 4 5
w out -1 1 -39 15 2 3
l in loading_bay
l loading_bay ore_store
l loading_bay sorting_floor
l ore_store kiln_room
l sorting_floor kiln_room
l tally_office bunks
l sorting_floor bunks
l kiln_room valve_school
l sorting_floor canteen
l canteen valve_school
l canteen washroom
l bunks one
l one gauge_hall
l gauge_hall second_feed
l gauge_hall third_feed
l second_feed bypass
l third_feed fourth_feed
l second_feed coal_store
l third_feed engine_room
g gauge_hall foundry 1
l foundry casting_house
l casting_house foremans_vault
l casting_house freight_return
l freight_return out",
];
pub const SIGNAL: [&str; 2] = [
    "w in -1 0 0 0 2 3
r hatch_room 0 0 16 4 4 4
r radio_store 0 -17 16 5 4 4
r weather_office 0 17 16 5 4 4
r communications 0 0 32 5 4 5
r mess 0 -17 32 5 4 4
r sleeping_quarters 0 17 32 5 4 4
r map_room 0 0 49 5 5 5
r battery_room 0 -17 49 5 5 4
r captains_cabin 0 17 49 4 4 4
w one 0 1 0 66 2 2
r listening_array 1 0 47 7 6 8
r west_antenna 1 -20 47 5 5 7
r east_antenna 1 20 47 5 5 7
r far_antenna 1 -20 64 5 5 7
r tone_laboratory 1 -20 30 5 5 5
r cable_vault 1 20 30 5 5 5
r signal_archive 1 0 28 5 6 6
r record_vault 1 0 11 5 4 5
r ridge_stair 1 18 12 4 4 5
w out -1 1 33 10 2 3
l in hatch_room
l hatch_room radio_store
l hatch_room weather_office
l hatch_room communications
l communications mess
l communications sleeping_quarters
l radio_store mess
l communications map_room
l map_room battery_room
l map_room captains_cabin
l sleeping_quarters captains_cabin
l map_room one
l one listening_array
l listening_array west_antenna
l listening_array east_antenna
l west_antenna far_antenna
l west_antenna tone_laboratory
l east_antenna cable_vault
g listening_array signal_archive 1
l signal_archive record_vault
l record_vault ridge_stair
l ridge_stair out",
    "w in -1 0 0 0 2 3
r hatch_room 0 0 16 4 4 4
r sleeping_quarters 0 -17 16 5 4 4
r map_room 0 17 15 5 5 5
r mess 0 -17 32 5 4 4
r communications 0 0 32 5 4 5
r weather_office 0 17 32 5 4 4
r battery_room 0 -17 48 5 4 4
r radio_store 0 0 48 5 4 4
r captains_cabin 0 17 48 4 4 4
w one 0 1 -34 32 2 3
r listening_array 1 -14 34 8 6 8
r west_antenna 1 -14 53 5 5 7
r east_antenna 1 -14 15 5 5 7
r far_antenna 1 4 15 5 5 7
r tone_laboratory 1 -32 54 5 5 5
r cable_vault 1 -32 13 5 5 5
r signal_archive 1 8 34 5 6 6
r record_vault 1 8 52 5 5 5
r ridge_stair 1 25 34 4 4 5
w out -1 1 40 32 2 3
l in hatch_room
l hatch_room sleeping_quarters
l hatch_room map_room
l hatch_room communications
l sleeping_quarters mess
l communications mess
l communications weather_office
l map_room weather_office
l communications radio_store
l radio_store battery_room
l mess battery_room
l weather_office captains_cabin
l mess one
l one listening_array
l listening_array west_antenna
l listening_array east_antenna
l east_antenna far_antenna
l west_antenna tone_laboratory
l east_antenna cable_vault
g listening_array signal_archive 1
l signal_archive record_vault
l signal_archive ridge_stair
l ridge_stair out",
];

pub struct Box2 {
    pub name: &'static str,
    /// Of the rooms; wells have one as well, for the upper end.
    pub deck: i32,
    /// Of a well: the lower end.
    pub to: i32,
    pub x: i32,
    pub z: i32,
    pub hx: i32,
    pub hz: i32,
    pub h: i32,
    /// Sides of the landings of a well.
    pub ends: [i32; 2],
    pub well: bool,
}
pub struct Tie {
    pub a: usize,
    pub b: usize,
    pub gate: i32,
}
pub struct Lattice {
    pub boxes: Vec<Box2>,
    pub ties: Vec<Tie>,
    /// From one deck to the next.
    pub drop: i32,
}
pub fn sheets(kind: D) -> (&'static [&'static str; 2], i32) {
    match kind {
        D::Abbey => (&ABBEY, 10),
        D::Mint => (&MINT, 13),
        D::Refuge => (&REFUGE, 8),
        D::Ember => (&EMBER, 11),
        D::Signal => (&SIGNAL, 11),
        _ => (&CRYPT, 10),
    }
}
pub fn read(kind: D, graph: usize) -> Lattice {
    let (l, drop) = sheets(kind);
    parse(l[graph & 1], drop)
}
pub fn parse(text: &'static str, drop: i32) -> Lattice {
    let mut o = Lattice { boxes: vec![], ties: vec![], drop };
    for line in text.lines() {
        let w: Vec<&'static str> = line.split_whitespace().collect();
        let n = |i: usize| w[i].parse::<i32>().unwrap();
        let find = |o: &Lattice, s: &str| o.boxes.iter().position(|b| b.name == s).unwrap_or_else(|| panic!("no room {s}"));
        match w[0] {
            "r" => o.boxes.push(Box2 { name: w[1], deck: n(2), to: n(2), x: n(3), z: n(4), hx: n(5), hz: n(6), h: n(7), ends: [0; 2], well: false }),
            "w" => o.boxes.push(Box2 { name: w[1], deck: n(2), to: n(3), x: n(4), z: n(5), hx: 2, hz: 0, h: 4, ends: [n(6), n(7)], well: true }),
            "l" => o.ties.push(Tie { a: find(&o, w[1]), b: find(&o, w[2]), gate: 0 }),
            _ => o.ties.push(Tie { a: find(&o, w[1]), b: find(&o, w[2]), gate: n(3) }),
        }
    }
    o
}
