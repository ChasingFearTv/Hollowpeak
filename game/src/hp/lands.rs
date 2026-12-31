#[allow(unused_imports)]
use crate::prelude::*;

/// The kinds of world a player can choose. Each one bends climate, mountains, landmarks and weather; the seed decides everything else. Order matters: worlds
/// are saved by number.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Lands(pub i16);
#[derive(Default)]
pub struct LandsData {
    pub title: Fin<Str>,
    pub like: Fin<Str>,
    pub about: Fin<Str>,
    pub color: Fin<i32>,
    /// Climate: middle and spread of temperature, moisture and variety.
    pub t0: Var<f64>,
    pub t1: Var<f64>,
    pub h0: Var<f64>,
    pub h1: Var<f64>,
    pub v0: Var<f64>,
    pub v1: Var<f64>,
    /// How much of the land is mountain (added to the threshold), how tall, how strong the swells of the lowlands, trees.
    pub ranges: Var<f64>,
    pub tall: Var<f64>,
    pub swell: Var<f64>,
    pub trees: Var<f64>,
    /// Share of cells with floating isles, extra crystal spires, ruins, ancient trees and villages (tries), springs.
    pub isles: Var<f64>,
    pub spires: Var<f64>,
    pub ruins: Var<f64>,
    pub giants: Var<f64>,
    pub wet: Var<f64>,
    pub villages: Var<i32>,
    /// Weather: clouds, haze and valley mist compared with normal.
    pub cloud: Var<f64>,
    pub haze: Var<f64>,
    pub mist: Var<f64>,
}
rt::kinds!(Lands, LandsData, LandsStatics, "hp.Lands", ["WILD", "GREEN", "NORTH", "CRYSTAL", "RIVERS"]);
/// What all of `Lands` share.
#[derive(Default)]
pub struct LandsStatics { pub all: rt::shared::Kinds<Lands, LandsData>, }
static LANDS_STATICS: rt::shared::Statics<LandsStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Lands {
    pub const WILD: Lands = Lands(0);
    pub const GREEN: Lands = Lands(1);
    pub const NORTH: Lands = Lands(2);
    pub const CRYSTAL: Lands = Lands(3);
    pub const RIVERS: Lands = Lands(4);
    #[inline]
    pub fn st() -> &'static LandsStatics { LANDS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static LandsStatics) {
        st.all.make(5, Lands);
        Lands::WILD.construct(&s!("Random"), &s!(""), &s!("Every kind of land, a surprise each time."), 0x5fc8b8);
        Lands::GREEN.construct(&s!("Greenreach"), &s!("Like Hyrule Field"), &s!("Wide rolling meadows, lone hills, old ruins, blue sky and far mountains."),
            0x86c85a);
        Lands::NORTH.construct(&s!("Frosthold"), &s!("Like Skyrim"), &s!("Cold rugged peaks, dark pine valleys, snow, long nights under grey skies."),
            0x9cc4e8);
        Lands::CRYSTAL.construct(&s!("Aetherwild"), &s!("Like Final Fantasy"), &s!("Floating islands everywhere, crystal spires, glowing groves, giant mountains."), 0xc08af0);
        Lands::RIVERS.construct(&s!("Oldvale"), &s!("Like Baldur's Gate"), &s!("Ancient forests, river valleys, misty marshes and many villages."), 0xd8a850);
        {
            Lands::GREEN.t0.set(0.09);
            Lands::GREEN.t1.set(0.34);
            Lands::GREEN.h0.set(-0.10);
            Lands::GREEN.h1.set(0.50);
            Lands::GREEN.v0.set(0.08);
            Lands::GREEN.v1.set(0.85);
            Lands::GREEN.ranges.set(0.06);
            Lands::GREEN.tall.set(0.92);
            Lands::GREEN.swell.set(1.05);
            Lands::GREEN.trees.set(0.7);
            Lands::GREEN.isles.set(0.34);
            Lands::GREEN.ruins.set(0.95);
            Lands::GREEN.cloud.set(-0.10);
            Lands::GREEN.haze.set(0.8);
            Lands::GREEN.mist.set(0.8);
            Lands::NORTH.t0.set(-0.50);
            Lands::NORTH.t1.set(0.42);
            Lands::NORTH.h0.set(0.06);
            Lands::NORTH.h1.set(0.75);
            Lands::NORTH.v0.set(-0.08);
            Lands::NORTH.v1.set(0.75);
            Lands::NORTH.ranges.set(-0.13);
            Lands::NORTH.tall.set(1.10);
            Lands::NORTH.swell.set(1.35);
            Lands::NORTH.trees.set(1.05);
            Lands::NORTH.isles.set(0.10);
            Lands::NORTH.ruins.set(0.9);
            Lands::NORTH.cloud.set(0.14);
            Lands::NORTH.haze.set(1.35);
            Lands::NORTH.mist.set(1.3);
            Lands::CRYSTAL.t0.set(0.12);
            Lands::CRYSTAL.t1.set(0.62);
            Lands::CRYSTAL.h0.set(0.30);
            Lands::CRYSTAL.h1.set(0.62);
            Lands::CRYSTAL.v0.set(0.42);
            Lands::CRYSTAL.v1.set(0.70);
            Lands::CRYSTAL.ranges.set(-0.05);
            Lands::CRYSTAL.tall.set(1.18);
            Lands::CRYSTAL.swell.set(1.2);
            Lands::CRYSTAL.isles.set(0.82);
            Lands::CRYSTAL.spires.set(0.65);
            Lands::CRYSTAL.giants.set(0.5);
            Lands::CRYSTAL.cloud.set(-0.02);
            Lands::CRYSTAL.haze.set(1.1);
            Lands::CRYSTAL.mist.set(1.2);
            Lands::RIVERS.t0.set(0.02);
            Lands::RIVERS.t1.set(0.42);
            Lands::RIVERS.h0.set(0.40);
            Lands::RIVERS.h1.set(0.48);
            Lands::RIVERS.v0.set(0.);
            Lands::RIVERS.v1.set(0.95);
            Lands::RIVERS.ranges.set(0.09);
            Lands::RIVERS.tall.set(0.62);
            Lands::RIVERS.swell.set(0.95);
            Lands::RIVERS.trees.set(1.2);
            Lands::RIVERS.isles.set(0.16);
            Lands::RIVERS.ruins.set(0.85);
            Lands::RIVERS.giants.set(0.75);
            Lands::RIVERS.wet.set(1.35);
            Lands::RIVERS.villages.set(34);
            Lands::RIVERS.cloud.set(0.05);
            Lands::RIVERS.haze.set(1.15);
            Lands::RIVERS.mist.set(1.7);
        }
    }
    pub fn construct(self, t: &Str, l: &Str, a: &Str, c: i32) {
        self.t0.set(0.);
        self.t1.set(1.);
        self.h0.set(0.);
        self.h1.set(1.);
        self.v0.set(0.);
        self.v1.set(1.);
        self.ranges.set(0.);
        self.tall.set(1.);
        self.swell.set(1.);
        self.trees.set(1.);
        self.isles.set(0.46);
        self.spires.set(0.);
        self.ruins.set(0.7);
        self.giants.set(0.3);
        self.wet.set(1.);
        self.villages.set(14);
        self.cloud.set(0.);
        self.haze.set(1.);
        self.mist.set(1.);
        Fin::init(&self.title, t.clone());
        Fin::init(&self.like, l.clone());
        Fin::init(&self.about, a.clone());
        Fin::init(&self.color, c);
    }
    pub fn of(i: i32) -> Lands {
        let v: Arr<Lands> = Lands::values();
        if i < 0 || i >= v.len() { Lands::WILD } else { v[i] }
    }
}

