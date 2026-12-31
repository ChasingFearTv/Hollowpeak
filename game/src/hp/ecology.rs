#[allow(unused_imports)]
use crate::prelude::*;

/// Sampling rules for new worlds. Climate IDs remain owned by Gen, including the five overlays.
/// Species in a guild have a 60/26/14 split before local shelter and moisture are considered.
pub struct Ecology;
/// What all of `Ecology` share.
#[derive(Default)]
pub struct EcologyStatics {
    pub HABITATS: Fin<Arr<Ref<Profile>>>,
    /// Woods of the WILDS generator by biome: chance of a tree at each of the ten places in a 16 m cell,
    /// how strongly groves and clearings alternate (0 even, 1 open land with groves), and how closely crowns stand.
    pub WOODS: Fin<Arr<Arr<f64>>>,
}
static ECOLOGY_STATICS: rt::shared::Statics<EcologyStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Ecology {
    #[inline]
    pub fn st() -> &'static EcologyStatics { ECOLOGY_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static EcologyStatics) {
        Fin::init(&st.HABITATS, arr![Profile::new(&s!("oak"), &s!("birch"), &s!("oak"), Blocks::STONE, Blocks::FL_WHITE, Blocks::FL_YELLOW, Blocks::TALLGRASS,
            0.18, 0.37), Profile::new(&s!("oak"), &s!("birch"), &s!("oak"), Blocks::STONE, Blocks::TALLGRASS, Blocks::FERN, Blocks::MUSHROOM, 0.23, 0.78),
            Profile::new(&s!("autumn"), &s!("autumn"), &s!("birch"), Blocks::STONE, Blocks::FL_YELLOW, Blocks::FL_RED, Blocks::MUSHROOM, 0.19, 0.49),
            Profile::new(&s!("cherry"), &s!("cherry"), &s!("birch"), Blocks::STONE, Blocks::FL_WHITE, Blocks::FL_RED, Blocks::FERN, 0.24, 0.56),
            Profile::new(&s!("cactus"), &s!("cactus"), &s!("acacia"), Blocks::REDROCK, Blocks::DEADBUSH, Blocks::DEADBUSH, Blocks::DEADBUSH, 0.025, 0.04),
            Profile::new(&s!("acacia"), &s!("acacia"), &s!("acacia"), Blocks::STONE, Blocks::TALLGRASS, Blocks::FL_YELLOW, Blocks::DEADBUSH, 0.25, 0.19),
            Profile::new(&s!("joak"), &s!("jungle"), &s!("giant"), Blocks::STONE, Blocks::TALLGRASS, Blocks::FERN, Blocks::FERN, 0.34, 1.06),
            Profile::new(&s!("pine"), &s!("pine"), &s!("pine"), Blocks::SLATE, Blocks::HEATHER, Blocks::DEADBUSH, Blocks::HEATHER, 0.026, 0.42),
            Profile::new(&s!("pine"), &s!("pine"), &s!("birch"), Blocks::SLATE, Blocks::TALLGRASS, Blocks::FERN, Blocks::MUSHROOM, 0.16, 0.73),
            Profile::new(&s!("pine"), &s!("pine"), &s!("pine"), Blocks::SLATE, Blocks::HEATHER, Blocks::FL_WHITE, Blocks::FERN, 0.048, 0.32),
            Profile::new(&s!("palm"), &s!("palm"), &s!("palm"), Blocks::STONE, Blocks::TALLGRASS, Blocks::FL_WHITE, Blocks::FERN, 0.11, 0.53),
            Profile::new(&Str::NULL, &Str::NULL, &Str::NULL, Blocks::SLATE, Blocks::FERN, Blocks::GLOWCAP, Blocks::BIGGLOW, 0.08, 1.2),
            Profile::new(&Str::NULL, &Str::NULL, &Str::NULL, Blocks::STONE, Blocks::STALAG, Blocks::STALAC, Blocks::GLOWCAP, 0.04, 0.63),
            Profile::new(&s!("birch"), &s!("oak"), &s!("cherry"), Blocks::STONE, Blocks::FL_WHITE, Blocks::FL_BLUE, Blocks::MOONBLOOM, 0.19, 0.26),
            Profile::new(&s!("willow"), &s!("willow"), &s!("birch"), Blocks::STONE, Blocks::TALLGRASS, Blocks::REED, Blocks::FERN, 0.31, 1.56),
            Profile::new(&s!("pine"), &s!("pine"), &s!("pine"), Blocks::SLATE, Blocks::HEATHER, Blocks::HEATHER, Blocks::TALLGRASS, 0.32, 0.84),
            Profile::new(&s!("joak"), &s!("giant"), &s!("oak"), Blocks::STONE, Blocks::FERN, Blocks::FERN, Blocks::MOONBLOOM, 0.25, 1.03),
            Profile::new(&s!("cactus"), &s!("acacia"), &s!("cactus"), Blocks::REDROCK, Blocks::DEADBUSH, Blocks::DEADBUSH, Blocks::DEADBUSH, 0.042, 0.08),
            Profile::new(&s!("shroom"), &s!("shroom"), &s!("birch"), Blocks::STONE, Blocks::MOONBLOOM, Blocks::GLOWCAP, Blocks::MUSHROOM, 0.26, 1.08),
            Profile::new(&s!("birch"), &s!("oak"), &s!("cherry"), Blocks::STONE, Blocks::FL_YELLOW, Blocks::FL_WHITE, Blocks::FL_BLUE, 0.35, 0.33),
            Profile::new(&s!("birch"), &s!("oak"), &s!("oak"), Blocks::STONE, Blocks::TALLGRASS, Blocks::FERN, Blocks::MUSHROOM, 0.18, 0.6),
            Profile::new(&s!("oak"), &s!("pine"), &s!("oak"), Blocks::SLATE, Blocks::HEATHER, Blocks::HEATHER, Blocks::GLOWCAP, 0.19, 1.23),
            Profile::new(&s!("cherry"), &s!("birch"), &s!("oak"), Blocks::STONE, Blocks::FL_WHITE, Blocks::FL_YELLOW, Blocks::FL_RED, 0.36, 0.44),
            Profile::new(&s!("oak"), &s!("birch"), &s!("pine"), Blocks::STONE, Blocks::TALLGRASS, Blocks::TALLGRASS, Blocks::FL_WHITE, 0.23, 0.48),
            Profile::new(&s!("willow"), &s!("joak"), &s!("birch"), Blocks::SLATE, Blocks::FERN, Blocks::MOONBLOOM, Blocks::GLOWCAP, 0.23, 1.19),
            Profile::new(&s!("acacia"), &s!("cactus"), &s!("acacia"), Blocks::REDROCK, Blocks::DEADBUSH, Blocks::DEADBUSH, Blocks::DEADBUSH, 0.046, 0.13),
            Profile::new(&s!("birch"), &s!("willow"), &s!("cherry"), Blocks::STONE, Blocks::MOONBLOOM, Blocks::FL_BLUE, Blocks::GLOWCAP, 0.21, 0.98),
            Profile::new(&s!("oak"), &s!("joak"), &s!("giant"), Blocks::STONE, Blocks::FERN, Blocks::HEATHER, Blocks::BERRY, 0.34, 0.95),
            Profile::new(&s!("birch"), &s!("acacia"), &s!("birch"), Blocks::STONE, Blocks::FL_WHITE, Blocks::FL_WHITE, Blocks::FL_YELLOW, 0.15, 0.32),
            Profile::new(&s!("pine"), &s!("pine"), &s!("pine"), Blocks::SLATE, Blocks::HEATHER, Blocks::FL_WHITE, Blocks::HEATHER, 0.05, 0.62),
            Profile::new(&s!("acacia"), &s!("cactus"), &s!("acacia"), Blocks::STONE, Blocks::FL_YELLOW, Blocks::DEADBUSH, Blocks::TALLGRASS, 0.122, 0.21)]);
        Fin::init(&st.WOODS, Arr::<Arr<f64>>::new(31));
        {
            let rows: Arr<Arr<f64>> = arr![arr![0., 0.20, 1., 0.62], arr![1., 1., 0.26, 0.44], arr![2., 1., 0.36, 0.45], arr![3., 0.8, 0.66, 0.5], arr![5.,
                0.105, 1., 0.66], arr![6., 1., 0.1, 0.38], arr![7., 0.05, 1., 0.66], arr![8., 1., 0.18, 0.40], arr![14., 0.55, 0.7, 0.54], arr![15., 0.045, 1.,
                0.66], arr![16., 0.92, 0.4, 0.5], arr![18., 0.62, 0.72, 0.6], arr![19., 0.3, 1., 0.62], arr![20., 0.6, 0.8, 0.52], arr![21., 0.17, 1., 0.62],
                arr![22., 0.52, 0.86, 0.54], arr![23., 0.3, 1., 0.56], arr![24., 0.66, 0.74, 0.52], arr![26., 0.62, 0.72, 0.52], arr![27., 1., 0.2, 0.42],
                arr![28., 0.11, 1., 0.62], arr![29., 0.17, 1., 0.6]];
            for r in rows.iter() { Ecology::st().WOODS.set(r[0] as i32, arr![r[1], r[2], r[3]]); }
        }
    }
    // Peaks, coast, deep hollow, caverns, sky isle
    // Frontier, in persistent ID order
    pub fn of(id: i32) -> Ref<Profile> { Ecology::st().HABITATS[id].clone() }
    pub fn woods(bio: i32) -> Arr<f64> { Ecology::st().WOODS[bio].clone() }
    pub fn pack(bio: i32) -> f64 { if Ecology::st().WOODS[bio].is_null() { 0.66 } else { Ecology::st().WOODS[bio][2] } }
    /// Hollows of Glassroot Basin: above .3 lies a pool, the ring from .08 to .3 is its raised rim, where the crystals stand.
    pub fn hollow(n: &Ref<Noise>, x: f64, z: f64) -> f64 {
        0.86 * n.n2(x * 0.0118 + 311., z * 0.0118 - 87.) + 0.10 * n.n2(x * 0.047 - 19., z * 0.047 + 140.)
    }
    pub fn basin(n: &Ref<Noise>, x: f64, z: f64, mut h: f64, share: f64) -> f64 {
        let k: f64 = Ecology::hollow(n, x, z);
        let rim: f64 = Noise::ss(0.04, 0.16, k) * (1. - Noise::ss(0.18, 0.32, k));
        h += share * rim * 2.6;
        Noise::lerp(h, min(h, Blocks::SEA as f64 - 2.1), share * Noise::ss(0.22, 0.56, k))
    }
    /// Frostveil's steps: level benches with short risers. A third of the country keeps its natural slope, so there is always a way up.
    pub fn benches(n: &Ref<Noise>, x: f64, z: f64, h: f64, share: f64) -> f64 {
        let warp: f64 = 2.4 * n.n2(x * 0.0105 + 64., z * 0.0105 - 31.);
        let u: f64 = (h - Blocks::SEA as f64 + warp) / 7.;
        let floor: f64 = u.floor();
        let step: f64 = Blocks::SEA as f64 - warp + 7. * (floor + Noise::ss(0.80, 1., u - floor));
        Noise::lerp(h, step, share * Noise::ss(-0.30, 0.05, n.n2(x * 0.0061 - 140., z * 0.0061 + 52.)))
    }
    // Reuse Gen's continuous regional pigment and forest fields. Never call column() from land().
    // ecology.rs does the same as climate and banks: change both.
    pub fn climate(o: &Ref<gen_::Col>, field: f64, pigment: f64, local_trees: f64, blended_trees: f64, abundance: f64, wilds: bool) {
        o.bank.set(0.);
        o.patch.set(pigment * 9.);
        o.exposure.set(Noise::clamp(0.18 + 0.46 * o.mm.get() + (o.h.get() - Blocks::SEA as f64 - 25.) / 230. + 0.32 * field - 0.19 * o.Hu.get(), 0., 1.));
        o.habitat.set(Ecology::of(if o.mm.get() > 0.32 { 9 } else { o.surface_bio.get() }));
        o.moisture.set(Noise::clamp(0.37 + 0.61 * o.Hu.get() - 0.19 * o.T.get() - 0.32 * o.exposure.get() + 0.22 * o.patch.get(), 0., 1.));
        let grove: f64 = Noise::ss(-0.43, 0.34, field + 0.21 * o.patch.get());
        o.tree.set(Noise::clamp((0.62 * local_trees + 0.38 * blended_trees) * (0.055 + 1.58 * grove) * (1. - 0.72 * o.exposure.get()), 0., 0.97));
        let wood: Arr<f64> = if wilds { Ecology::st().WOODS[o.surface_bio.get()].clone() } else { Arr::NULL };
        if !wood.is_null() {
            let open: f64 = 1.9 * Noise::ss(-0.30, 0.48, field + 0.17 * o.patch.get());
            o.tree.set(Noise::clamp((0.84 * wood[0] * abundance + 0.16 * blended_trees) * Noise::lerp(1., open, wood[1]) * (1. - 0.34 * o.exposure.get()), 0.,
                1.));
        }
        if o.mm.get() > 0.25 {
            o.tree.set(Noise::lerp(o.tree.get(), 0.28 * grove * (1. - o.exposure.get()), Noise::ss(0.25, 0.45, o.mm.get())));
        }
        o.tree.set(o.tree.get() * (1. - Noise::ss((Blocks::SEA + 86) as f64 + 35. * o.T.get(), (Blocks::SEA + 158) as f64 + 35. * o.T.get(), o.h.get())));
    }
    /// Post-hydrology only. A nearby deeply incised river does not irrigate the cliff above it.
    pub fn banks(o: &Ref<gen_::Col>, wilds: bool) {
        let fresh: f64 = if o.near.get() > 0. { (1. - Noise::ss(0., 12., o.edge.get())) * (1. - Noise::ss(1., 8., o.h.get() - o.near.get())) } else { 0. };
        let sea: f64 = if o.land.get() < 0.98 { 1. - Noise::ss(Blocks::SEA as f64, (Blocks::SEA + 4) as f64, o.h.get()) } else { 0. };
        o.bank.set(max(fresh, sea));
        // the pools of the marsh and of Glassroot lie at sea level far inland
        if wilds && o.land.get() >= 0.98 && (o.surface_bio.get() == 24 || o.surface_bio.get() == Gen::MARSH) {
            o.bank.set(max(o.bank.get(), 1. - Noise::ss(Blocks::SEA as f64 + 0.6, Blocks::SEA as f64 + 3.4, o.h.get())));
        }
        o.moisture.set(Noise::lerp(o.moisture.get(), 1., o.bank.get()));
        if sea > 0.4 && o.mm.get() < 0.2 {
            o.habitat.set(Ecology::of(10));
            o.tree.set(if o.T.get() > 0.24 { 0.145 * sea } else { 0. });
        } else if fresh > 0. && o.T.get() > -0.4 { o.tree.set(Noise::lerp(o.tree.get(), 0.18, fresh * 0.7)); }
        if o.wl.get() >= 0. || o.edge.get() < 1.6 || o.h.get() < Blocks::SEA as f64 + 1.1 || o.scar.get() > 0.5 { o.tree.set(0.); }
    }
    pub fn species(o: &Ref<gen_::Col>, r: f64, wilds: bool) -> Str {
        let b: i32 = o.surface_bio.get();
        if wilds && o.mm.get() <= 0.32 {
            if b == 24 && r > 0.965 { return s!("giant"); }
            if b == 2 && r > 0.80 && r < 0.90 { return s!("oak"); }
        }
        if o.mm.get() > 0.32 { return s!("pine"); }
        if o.T.get() > 0.25 && o.bank.get() > 0.37 && (o.habitat.get() == Ecology::of(10) || b == 4 || b == 30 || b == 6) { return s!("palm"); }
        if o.bank.get() > 0.42 && o.T.get() > -0.28 && o.T.get() < 0.46 && r < 0.55 { return s!("willow"); }
        if b == 8 && o.T.get() < -0.53 || b == 23 && o.exposure.get() > 0.38 { return s!("pine"); }
        if (b == 24 || b == 26) && o.moisture.get() < 0.64 { return if r > 0.65 { s!("joak") } else { s!("birch") }; }
        if b == 6 && r > 0.90 { return s!("jungle"); }
        if b == 27 && r > 0.89 { return s!("oak"); }
        o.habitat.peek().pick(r)
    }
    pub fn leaf(species: &Str) -> i32 {
        match species.as_str() {
            "pine" => { Blocks::L_PINE }
            "birch" => { Blocks::L_BIRCH }
            "autumn" => { Blocks::L_AUTUMN }
            "cherry" => { Blocks::L_CHERRY }
            "jungle" | "joak" | "palm" => { Blocks::L_JUNGLE }
            "acacia" | "cactus" => { Blocks::L_ACACIA }
            "willow" => { Blocks::L_WILLOW }
            "giant" => { Blocks::L_ELDER }
            _ => { Blocks::L_OAK }
        }
    }
    pub fn snow(o: &Ref<gen_::Col>, y: f64, grain: f64, wilds: bool) -> f64 {
        if o.scar.get() > 0.5 || y < (Blocks::SEA + 1) as f64 || o.wl.get() >= 0. { return 0.; }
        // Altitude snowline, then cold climate benches and scoured gaps between drifts.
        let high: f64 = Noise::ss((Blocks::SEA + 146) as f64 + o.T.get() * 60., (Blocks::SEA + 193) as f64 + o.T.get() * 60., y - grain * 10.);
        // Glassroot and Gloam are cool, wet lowlands. Their moisture feeds moss,
        // not the permanent firn reserved for the cold steppe and high country.
        let mut winter: f64 = Noise::ss(0.52, 0.79, -o.T.get() + 0.04 * o.moisture.get());
        if o.surface_bio.get() == 24 || o.surface_bio.get() == 21 { winter *= 0.16; }
        if o.surface_bio.get() == 29 || o.surface_bio.get() == 7 { winter = max(0.81, winter); }
        if o.surface_bio.get() == 8 {
            if wilds {
                return max(high, Noise::clamp(0.37 + 0.26 * Noise::ss(0.55, 0.95, -o.T.get()) + 0.24 * grain + 0.26 * o.patch.get() - 0.26 * o.exposure.get(),
                    0., 1.));
            }
            winter = max(0.35, winter * 0.73);
        }
        max(high, Noise::clamp(winter + 0.26 * grain + 0.21 * o.patch.get() - 0.26 * o.exposure.get(), 0., 1.))
    }
    pub fn surface(o: &Ref<gen_::Col>, ny: f64, y: f64, grain: f64, wilds: bool) -> i32 {
        let bio: i32 = o.surface_bio.get();
        let fleck: f64 = grain + 0.48 * o.patch.get();
        let rock: i32 = o.habitat.peek().stone;
        if o.scar.get() > 0.5 { return if grain > 0.1 { Blocks::SLATE } else { Blocks::STONE }; }
        if ny < 0.53 + 0.07 * grain {
            if ny > 0.43 && Ecology::snow(o, y, grain, wilds) > 0.84 { return Blocks::SNOW; }
            if o.mm.get() > 0.28 { return if fleck > 0.01 { Blocks::SLATE } else { Blocks::STONE }; }
            if rock == Blocks::REDROCK && fleck < -0.28 { return if bio == 25 { Blocks::SLATE } else { Blocks::CLAY }; }
            return rock;
        }
        // bare slate shows on the risers between Frostveil's snowy benches
        if wilds && bio == 29 && ny < 0.85 + 0.05 * grain && y > (Blocks::SEA + 2) as f64 { return if fleck > 0.42 { Blocks::STONE } else { Blocks::SLATE }; }
        if wilds && bio == 24 && y < Blocks::SEA as f64 - 0.45 { return if fleck > 0.12 { Blocks::CLAY } else { Blocks::SLATE }; }
        if o.edge.get() < 1.25 || o.wl.get() >= 0. {
            if o.foam.get() > 0.26 || o.fx.get() * o.fx.get() + o.fz.get() * o.fz.get() > 1.5 || o.mm.get() > 0.26 { return rock; }
            return if fleck + (o.moisture.get() - 0.6) * 0.6 > 0.31 { Blocks::CLAY } else { Blocks::SAND };
        }
        if y < Blocks::SEA as f64 - 0.45 {
            return if bio == Gen::MARSH { if fleck > 0. { Blocks::CLAY } else { Blocks::DIRT } } else if fleck > 0.43 { Blocks::CLAY } else { Blocks::SAND };
        }
        if o.land.get() < 0.98 && y < Blocks::SEA as f64 + 1.7 { return if ny < 0.76 { Blocks::STONE } else { Blocks::SAND }; }
        if Ecology::snow(o, y, grain, wilds) > 0.52 { return Blocks::SNOW; }
        if o.mm.get() > 0.38 && ny < 0.78 + 0.15 * o.exposure.get() { return if fleck < 0. { Blocks::STONE } else { Blocks::SLATE }; }
        if o.bank.get() > 0.49 && o.moisture.get() > 0.7 && fleck > 0.18 { return if bio == Gen::MARSH { Blocks::CLAY } else { Blocks::MOSS }; }
        match bio {
            4 => {
                if o.bank.get() > 0.42 { Blocks::GRASS } else if fleck < -0.58 { Blocks::REDROCK } else { Blocks::SAND }
            }
            6 | 16 | 18 | 20 | 27 => { if fleck + 0.46 * o.moisture.get() > 0.47 { Blocks::MOSS } else { Blocks::GRASS } }
            7 | 29 => { if fleck < -0.26 { Blocks::SLATE } else { Blocks::GRASS } }
            14 => { if fleck > 0.42 { Blocks::CLAY } else if fleck < -0.26 { Blocks::MOSS } else { Blocks::GRASS } }
            15 | 21 => { if fleck > 0.48 { Blocks::SLATE } else { Blocks::GRASS } }
            17 => { if fleck > 0.08 { Blocks::REDROCK } else if fleck > -0.32 { Blocks::SAND } else { Blocks::GRASS } }
            24 => { if fleck < -0.48 { Blocks::SLATE } else if fleck > 0.15 { Blocks::MOSS } else { Blocks::GRASS } }
            25 => { if fleck < -0.44 { Blocks::SLATE } else if fleck < -0.16 { Blocks::GRASS } else { Blocks::REDROCK } }
            26 => { if fleck > 0.4 { Blocks::MOSS } else { Blocks::GRASS } }
            28 => { if fleck > 0.52 { Blocks::STONE } else if fleck > 0.32 { Blocks::SAND } else { Blocks::GRASS } }
            30 => { if o.bank.get() > 0.32 || fleck < 0.04 { Blocks::GRASS } else { Blocks::SAND } }
            _ => { Blocks::GRASS }
        }
    }
    /// Regolith follows the slope, deeper beds follow a dipping world-space horizon.
    pub fn layer(o: &Ref<gen_::Col>, top: i32, y: i32, depth: i32, dip: f64) -> i32 {
        let soil: f64 = Noise::clamp(2.6 + 1.6 * o.moisture.get() + o.patch.get() - 2. * o.s.get() - o.exposure.get(), 0., 4.);
        if depth as f64 <= soil {
            if top == Blocks::GRASS || top == Blocks::MOSS { return if o.bank.get() > 0.66 && depth >= 2 { Blocks::CLAY } else { Blocks::DIRT }; }
            if top == Blocks::SNOW { return if depth == 1 && o.s.get() < 0.36 { Blocks::SNOW } else { Blocks::DIRT }; }
            if top == Blocks::SAND || top == Blocks::CLAY { return top; }
        }
        let seam: i32 = floor_mod((y as f64 + dip * 7. + o.patch.get() * 2.).floor() as i32, 13);
        if o.surface_bio.get() == 17 { return if seam < 2 { Blocks::CLAY } else if seam == 6 { Blocks::SAND } else { Blocks::REDROCK }; }
        if o.surface_bio.get() == 25 { return if seam < 4 { Blocks::SLATE } else { Blocks::REDROCK }; }
        if o.habitat.peek().stone == Blocks::SLATE || o.mm.get() > 0.24 { return if seam < 5 { Blocks::STONE } else { Blocks::SLATE }; }
        o.habitat.peek().stone
    }
    pub fn ground(o: &Ref<gen_::Col>, soil: i32, shade: f64, colony: f64, roll: f64, variety: f64, sky: bool) -> i32 {
        let p: Ref<Profile> = if sky { Ecology::of(13) } else { o.habitat.get() };
        if soil != Blocks::GRASS && soil != Blocks::MOSS && soil != Blocks::CLAY && soil != Blocks::SAND && soil != Blocks::REDROCK { return Blocks::AIR; }
        let damp: bool = !sky && o.bank.get() > 0.53 && o.foam.get() < 0.1 && o.T.get() > -0.27;
        if damp && roll < 0.18 + 0.18 * colony { return Blocks::REED; }
        if soil == Blocks::CLAY && !damp || soil == Blocks::REDROCK || soil == Blocks::SAND {
            return if !damp && o.moisture.get() < 0.55 && roll < p.cover * 0.42 { Blocks::DEADBUSH } else { Blocks::AIR };
        }
        let abundance: f64 = p.cover * Noise::clamp(1. + colony * 1.5, 0.16, 2.);
        if roll > abundance { return Blocks::AIR; }
        if shade > 0.62 && !sky {
            if p.shade == Blocks::BERRY && variety > 0.055 { return Blocks::FERN; }
            if p.shade == Blocks::MUSHROOM && variety > 0.24 { return Blocks::FERN; }
            if p.shade == Blocks::MOONBLOOM && variety > 0.14 { return Blocks::FERN; }
            return p.shade;
        }
        if !sky && o.moisture.get() > 0.45 && shade > 0.14 && shade < 0.52 && variety < 0.032 { return Blocks::BERRY; }
        if p.margin == Blocks::REED && !damp { return if shade > 0.3 { Blocks::FERN } else { Blocks::TALLGRASS }; }
        if sky && variety < 0.11 { return Blocks::MOONBLOOM; }
        if shade > 0.32 || variety < 0.25 + 0.3 * colony { return p.margin; }
        if variety > 0.83 && soil == Blocks::GRASS && p.sunny != Blocks::DEADBUSH { return Blocks::TALLGRASS; }
        p.sunny
    }
    pub fn cavern(blocks: &Arr<i16>, i: i32, y: i32, hollow: bool, n: &Ref<Noise>, x: i32, z: i32) {
        let floor: bool = blocks[i + 1] as i32 == Blocks::AIR && blocks[i + 2] as i32 == Blocks::AIR;
        let roof: bool = blocks[i - 1] as i32 == Blocks::AIR && blocks[i - 2] as i32 == Blocks::AIR;
        if !floor && !roof { return; }
        let p: Ref<Profile> = Ecology::of(if hollow { 11 } else { 12 });
        let drip: f64 = n.n2(x as f64 * 0.066 + 81., z as f64 * 0.066 - 23.);
        if floor {
            let roll: f64 = n.hash(x * 3 + y, z, 51);
            if hollow && drip > 0.18 && roll < 0.021 && blocks[i + 3] as i32 == Blocks::AIR && blocks[i + 4] as i32 == Blocks::AIR && blocks[i
                + 5] as i32 == Blocks::AIR { blocks.set(i + 1, p.shade as i16); } else if roll < p.cover * (if drip > 0.03 { 1.8 } else { 0.12 }) { blocks.set(i + 1, (if hollow { p.margin } else { p.shade }) as i16); } else if roll > 0.94 && drip > 0.16 { blocks.set(i + 1, p.sunny as i16); }
        }
        if roof && drip > 0.19 && n.hash(x, z * 3 + y, 52) < 0.095 { blocks.set(i - 1, Ecology::of(12).margin as i16); }
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Profile {
    pub dominant: Str,
    pub companion: Str,
    pub rare: Str,
    pub stone: i32,
    pub sunny: i32,
    pub margin: i32,
    pub shade: i32,
    pub cover: f64,
    pub mist: f64,
}
impl rt::Obj for Profile {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 209, name: "hp.Ecology$Profile", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.dominant, &o.dominant) && rt::Key::same(&self.companion, &o.companion) && rt::Key::same(&self.rare, &o.rare)
            && rt::Key::same(&self.stone, &o.stone) && rt::Key::same(&self.sunny, &o.sunny) && rt::Key::same(&self.margin, &o.margin)
            && rt::Key::same(&self.shade, &o.shade) && rt::Key::same(&self.cover, &o.cover) && rt::Key::same(&self.mist, &o.mist))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0,
            rt::Key::hash(&self.dominant)), rt::Key::hash(&self.companion)), rt::Key::hash(&self.rare)), rt::Key::hash(&self.stone)),
            rt::Key::hash(&self.sunny)), rt::Key::hash(&self.margin)), rt::Key::hash(&self.shade)), rt::Key::hash(&self.cover)), rt::Key::hash(&self.mist)))
    }
}
#[allow(dead_code)]
impl Profile {
    pub fn new(dominant: &Str, companion: &Str, rare: &Str, stone: i32, sunny: i32, margin: i32, shade: i32, cover: f64, mist: f64) -> Ref<Profile> {
        Ref::new(Profile {
            dominant: dominant.clone(), companion: companion.clone(), rare: rare.clone(), stone, sunny, margin, shade, cover, mist
        })
    }
    pub fn pick(&self, r: f64) -> Str {
        if r < 0.60 { self.dominant.clone() } else if r < 0.86 { self.companion.clone() } else { self.rare.clone() }
    }
}

