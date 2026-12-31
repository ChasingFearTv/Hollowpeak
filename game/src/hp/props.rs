#[allow(unused_imports)]
use crate::prelude::*;

/// Furnishings: anvils, looms, stalls, banners, coffins and everything else that is more than a cube. Each one is a list of
/// simple parts inside a cell (some reach beyond it) that looks towards +z. A voxel's shape bits hold the side it faces
/// (0 -x, 1 +x, 2 -z, 3 +z) and one of 16 dyes. The same parts are used for the world, for icons and for collisions.
pub struct Props;
/// What all of `Props` share.
#[derive(Default)]
pub struct PropsStatics {
    /// What hangs from the sign of each trade.
    pub SHOWN: Fin<Arr<i32>>,
    pub DYE: Fin<Arr<i32>>,
    pub DYES: Fin<Arr<Str>>,
    pub ALL: Fin<Arr<Ref<Prop>>>,
    pub EMBLEM: Fin<Arr<Ref<Prop>>>,
    pub TURNS: Fin<Arr<i32>>,
    pub SOLIDS: Fin<Arr<Arr<Arr<f32>>>>,
}
static PROPS_STATICS: rt::shared::Statics<PropsStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Props {
    pub const FIRST: i32 = 128;
    pub const ANVIL: i32 = 128;
    pub const BARREL: i32 = 129;
    pub const CRATE: i32 = 130;
    pub const TABLE: i32 = 131;
    pub const CHAIR: i32 = 132;
    pub const CAULDRON: i32 = 133;
    pub const ALTAR: i32 = 134;
    pub const LOOM: i32 = 135;
    pub const EASEL: i32 = 136;
    pub const WHEEL: i32 = 137;
    pub const VASES: i32 = 138;
    pub const HAY: i32 = 139;
    pub const SIGN: i32 = 140;
    pub const BANNER: i32 = 141;
    pub const FLOWERBOX: i32 = 142;
    pub const RACK: i32 = 143;
    pub const GOODS: i32 = 144;
    pub const SCARECROW: i32 = 145;
    pub const GRINDSTONE: i32 = 146;
    pub const HIVE: i32 = 147;
    pub const THRONE: i32 = 148;
    pub const RUG: i32 = 149;
    pub const CANDLES: i32 = 150;
    pub const LECTERN: i32 = 151;
    pub const TELESCOPE: i32 = 152;
    pub const FISHRACK: i32 = 153;
    pub const DOLLS: i32 = 154;
    pub const SACKS: i32 = 155;
    pub const LOGPILE: i32 = 156;
    pub const BREAD: i32 = 157;
    pub const DUMMY: i32 = 158;
    pub const SHRUB: i32 = 159;
    pub const LAMPPOST: i32 = 160;
    pub const TROUGH: i32 = 161;
    pub const STATUE: i32 = 162;
    pub const BELL: i32 = 163;
    pub const BRAZIER: i32 = 164;
    pub const COFFIN: i32 = 165;
    pub const WEB: i32 = 166;
    pub const BONEPILE: i32 = 167;
    pub const CHAIN: i32 = 168;
    pub const BARS: i32 = 169;
    pub const SPIKES: i32 = 170;
    pub const HARP: i32 = 171;
    pub const MAPTABLE: i32 = 172;
    pub const BOTTLES: i32 = 173;
    pub const LAST: i32 = 173;
    /// Crops, drawn as plants.
    pub const WHEAT: i32 = 176;
    pub const CABBAGE: i32 = 177;
    pub const PUMPKIN: i32 = 178;
    pub const CARROT: i32 = 179;
    pub const GRAPES: i32 = 180;
    pub const CROPS: i32 = 180;
    /// Things that hang on walls or stand on roofs: window dressing, timber framing, ivy, railings; and what town walls are made of.
    pub const FIRST2: i32 = 181;
    pub const SHUTTERS: i32 = 181;
    pub const WINDOWBOX: i32 = 182;
    pub const BRACE: i32 = 183;
    pub const BRACE_L: i32 = 184;
    pub const BRACE_R: i32 = 185;
    pub const STUD: i32 = 186;
    pub const IVY: i32 = 187;
    pub const CORBEL: i32 = 188;
    pub const RAILING: i32 = 189;
    pub const FINIAL: i32 = 190;
    pub const VANE: i32 = 191;
    pub const CHIMNEYPOT: i32 = 192;
    pub const PENNANT: i32 = 193;
    pub const PALISADE: i32 = 194;
    pub const PALISADE_TOP: i32 = 195;
    pub const REEDWALL: i32 = 196;
    pub const WALL_LAMP: i32 = 197;
    pub const LAST2: i32 = 197;
    pub const BOX: i32 = 0;
    pub const ROD: i32 = 1;
    pub const BALL: i32 = 2;
    pub const GEM: i32 = 3;
    pub const WOOD: i32 = 0xb0804e;
    pub const DARK: i32 = 0x6a4830;
    pub const IRON: i32 = 0x5c6070;
    pub const STEEL: i32 = 0xaab2be;
    pub const GOLDEN: i32 = 0xe8b848;
    pub const STRAW: i32 = 0xe0bc62;
    pub const PALE: i32 = 0xe8d8b4;
    pub const CLAYC: i32 = 0xc0714e;
    #[inline]
    pub fn st() -> &'static PropsStatics { PROPS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PropsStatics) {
        Fin::init(&st.SHOWN, arr![Props::ANVIL, Props::BREAD, Props::ALTAR, Props::DUMMY, Props::EASEL, Props::WHEEL, Props::BOTTLES, Props::HARP, Props::HIVE,
            Props::TELESCOPE, Props::BARREL, Props::CANDLES, Props::FISHRACK, Props::SHRUB, Props::DOLLS, Props::CRATE]);
        Fin::init(&st.DYE, arr![0xf0e6d0, 0xc8393a, 0x2f62b4, 0xe8b43c, 0x3f8f4e, 0x6f3f9e, 0x2b8f92, 0xd8772c, 0xee9ab4, 0x34343f, 0xfafafa, 0x7a5236,
            0x8cc8ea, 0x8a2f4a, 0x7f8f3a, 0x8f959f]);
        Fin::init(&st.DYES, arr![s!("cream"), s!("red"), s!("blue"), s!("golden"), s!("green"), s!("purple"), s!("teal"), s!("orange"), s!("pink"),
            s!("black"), s!("white"), s!("brown"), s!("sky blue"), s!("wine red"), s!("olive"), s!("grey")]);
        Fin::init(&st.ALL, Arr::<Ref<Prop>>::new(256));
        Fin::init(&st.EMBLEM, Arr::<Ref<Prop>>::new(16));
        {
            Props::workbench(&Props::p(Blocks::BENCH));
            let S: f64 = 0.5;
            Props::p(Props::ANVIL).t(Blocks::X_LOGTOP, 0xffffff).c(Props::DARK).up(9, S, S, &arr![0., 0.30, 0.34, 0.27]).c(Props::IRON).mid(S, 0.40, S, 0.24,
                0.06, 0.15).mid(S, 0.52, S, 0.13, 0.08, 0.09).mid(S, 0.68, S, 0.30, 0.09, 0.13).c(0x8a90a0).mid(S, 0.772, S, 0.30, 0.008,
                0.13).c(Props::IRON).rod(7, 0.80, 0.69, S, 1.06, 0.74, S, 0.09, 0.012).c(0xff9a40).g(0.9).mid(0.40, 0.795, S, 0.10, 0.016,
                0.035).solid(&arr![0.16, 0., 0.30, 0.86, 0.78, 0.70]);
            Props::p(Props::BARREL).c(0x9a6c40).up(12, S, S, &arr![0., 0.30, 0.22, 0.38, 0.50, 0.41, 0.78, 0.38, 1., 0.30]).c(0x55402e).up(12, S, S,
                &arr![0.985, 0.26, 0.995, 0.26]).c(Props::IRON).up(12, S, S, &arr![0.16, 0.372, 0.24, 0.390]).up(12, S, S, &arr![0.74, 0.394, 0.82,
                0.375]).solid(&arr![0.12, 0., 0.12, 0.88, 1., 0.88]);
            Props::oak(&Props::p(Props::CRATE)).box_(&arr![0.08, 0.04, 0.08, 0.92, 0.80, 0.92]).c(Props::DARK);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::CRATE].clone();
                for i in 0..4 {
                    let x: f64 = if i < 2 { 0.09 } else { 0.91 };
                    let z: f64 = if i % 2 == 0 { 0.09 } else { 0.91 };
                    q.mid(x, 0.42, z, 0.055, 0.42, 0.055);
                }
                for y in arr![0.07, 0.78].iter() {
                    q.box_(&arr![0.04, y, 0.035, 0.96, y + 0.09, 0.085]).box_(&arr![0.04, y, 0.915, 0.96, y + 0.09, 0.965]).box_(&arr![0.035, y, 0.04, 0.085, y
                        + 0.09, 0.96]).box_(&arr![0.915, y, 0.04, 0.965, y + 0.09, 0.96]);
                }
                q.solid(&arr![0.05, 0., 0.05, 0.95, 0.86, 0.95]);
            }
            Props::oak(&Props::p(Props::TABLE)).box_(&arr![0., 0.76, 0., 1., 0.86, 1.]).c(Props::DARK).legs(0.12, 0.12, 0.055, 0., 0.76).solid(&arr![0., 0.70,
                0., 1., 0.86, 1., 0.06, 0., 0.06, 0.2, 0.7, 0.2, 0.8, 0., 0.8, 0.94, 0.7, 0.94]);
            Props::oak(&Props::p(Props::CHAIR)).box_(&arr![0.20, 0.42, 0.20, 0.80, 0.49, 0.80]).c(Props::DARK).legs(0.25, 0.25, 0.04, 0., 0.43).mid(0.25, 0.78,
                0.25, 0.035, 0.32, 0.035).mid(0.75, 0.78, 0.25, 0.035, 0.32, 0.035).c(Props::WOOD).box_(&arr![0.22, 0.66, 0.225, 0.78, 0.78,
                0.265]).box_(&arr![0.22, 0.90, 0.225, 0.78, 1.05, 0.265]).c(0xffffff).d(1).box_(&arr![0.24, 0.49, 0.26, 0.76, 0.53, 0.78]).solid(&arr![0.2, 0.,
                0.2, 0.8, 0.5, 0.8, 0.2, 0.5, 0.2, 0.8, 1.05, 0.3]);
            Props::p(Props::CAULDRON).c(0x3c3e4a).up(14, S, S, &arr![0.16, 0.20, 0.24, 0.36, 0.50, 0.42, 0.74, 0.37, 0.80, 0.41, 0.84,
                0.41]).c(0x7ae08a).g(0.65).up(14, S, S, &arr![0.775, 0.36, 0.79, 0.355]).c(0xb8ffb0).g(0.8).ball(0.40, 0.78, 0.44, 0.05, 0.04).ball(0.60, 0.78,
                0.58, 0.07, 0.05).ball(0.55, 0.78, 0.36, 0.035, 0.03).c(Props::IRON).rod(5, 0.22, 0., 0.30, 0.26, 0.26, 0.34, 0.035, 0.045).rod(5, 0.78, 0.,
                0.30, 0.74, 0.26, 0.34, 0.035, 0.045).rod(5, 0.5, 0., 0.82, 0.5, 0.26, 0.76, 0.035, 0.045).c(0xff8a30).g(1.).ball(0.42, 0.01, 0.46, 0.10,
                0.10).ball(0.60, 0.01, 0.52, 0.08, 0.08).solid(&arr![0.10, 0., 0.10, 0.90, 0.84, 0.90]);
            Props::p(Props::ALTAR).t(Blocks::X_BR_SLATE, 0xb8b4d8).box_(&arr![0.10, 0., 0.10, 0.90, 0.14, 0.90]).box_(&arr![0.24, 0.14, 0.24, 0.76, 0.62,
                0.76]).t(Blocks::X_RUNE, 0xffffff).g(0.5).box_(&arr![0.08, 0.62, 0.08, 0.92, 0.78, 0.92]).c(0x4a2a78).box_(&arr![0.30, 0.781, 0.02, 0.70, 0.80,
                0.98]).box_(&arr![0.30, 0.46, 0.005, 0.70, 0.79, 0.03]).c(Props::GOLDEN).box_(&arr![0.30, 0.44, 0.004, 0.70, 0.47,
                0.034]).c(0xf4ead0).box_(&arr![0.32, 0.80, 0.34, 0.495, 0.85, 0.68]).box_(&arr![0.505, 0.80, 0.34, 0.68, 0.85,
                0.68]).c(0x7a2f3a).box_(&arr![0.30, 0.795, 0.32, 0.70, 0.812, 0.70]).c(0x9a7aff).g(1.).gem(0.5, 1.10, 0.5, 0., 1., 0., 0.26, 0.085).gem(0.5,
                1.14, 0.5, 0., -1., 0., 0.20, 0.085).c(0x7af0ff).g(1.).gem(0.16, 0.98, 0.22, 0., 1., 0., 0.12, 0.035).gem(0.86, 1.06, 0.26, 0., 1., 0., 0.12,
                0.035).gem(0.80, 0.94, 0.84, 0., 1., 0., 0.12, 0.035).solid(&arr![0.08, 0., 0.08, 0.92, 0.80, 0.92]);
            Props::oak(&Props::p(Props::LOOM)).box_(&arr![0.06, 0., 0.30, 0.16, 1.30, 0.42]).box_(&arr![0.84, 0., 0.30, 0.94, 1.30, 0.42]).box_(&arr![0.06,
                0.30, 0.42, 0.16, 0.40, 0.95]).box_(&arr![0.84, 0.30, 0.42, 0.94, 0.40, 0.95]).box_(&arr![0.06, 0., 0.85, 0.16, 0.40, 0.95]).box_(&arr![0.84,
                0., 0.85, 0.94, 0.40, 0.95]).c(Props::DARK).rod(8, 0.02, 1.22, 0.36, 0.98, 1.22, 0.36, 0.055, 0.055).rod(8, 0.04, 0.42, 0.90, 0.96, 0.42, 0.90,
                0.05, 0.05).c(0xffffff).d(1).box_(&arr![0.20, 0.44, 0.44, 0.80, 0.46, 0.90]).box_(&arr![0.20, 0.45, 0.40, 0.80, 0.80, 0.425]).c(0xf4ecd8);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::LOOM].clone();
                for i in 0..13 { q.box_(&arr![0.21 + i as f64 * 0.046, 0.80, 0.405, 0.222 + i as f64 * 0.046, 1.20, 0.415]); }
                q.c(0xffffff).d(2).box_(&arr![0.20, 0.56, 0.398, 0.80, 0.60, 0.428]).box_(&arr![0.20, 0.68, 0.398, 0.80, 0.71, 0.428]).solid(&arr![0.04, 0.,
                    0.28, 0.96, 1.3, 0.95]);
            }
            Props::p(Props::EASEL).c(Props::WOOD).rod(5, 0.22, 0., 0.66, 0.42, 1.42, 0.40, 0.025, 0.02).rod(5, 0.78, 0., 0.66, 0.58, 1.42, 0.40, 0.025,
                0.02).rod(5, 0.5, 0., 0.10, 0.5, 1.36, 0.38, 0.025, 0.02).box_(&arr![0.18, 0.50, 0.53, 0.82, 0.55, 0.63]).c(Props::DARK).box_(&arr![0.20, 0.56,
                0.45, 0.80, 1.20, 0.48]).c(0xfaf4e4).box_(&arr![0.23, 0.59, 0.478, 0.77, 1.17, 0.492]).c(0x8cc8ea).box_(&arr![0.24, 0.88, 0.49, 0.76, 1.16,
                0.496]).c(0xffffff).d(1).box_(&arr![0.24, 0.72, 0.49, 0.76, 0.88, 0.497]).c(0x5f9a4a).box_(&arr![0.24, 0.60, 0.49, 0.76, 0.74,
                0.498]).c(0xf2c04a).ball(0.62, 1.02, 0.47, 0.055, 0.055).c(0x7a5236).box_(&arr![0.36, 0.66, 0.49, 0.385, 0.84, 0.501]).c(0x3f7a44).ball(0.372,
                0.82, 0.455, 0.075, 0.10).c(0xb08050).box_(&arr![0.60, 0.555, 0.56, 0.80, 0.575, 0.70]).c(0xc8393a).ball(0.66, 0.57, 0.62, 0.022,
                0.015).c(0x2f62b4).ball(0.71, 0.57, 0.66, 0.022, 0.015).c(0xe8b43c).ball(0.75, 0.57, 0.61, 0.022, 0.015).solid(&arr![0.18, 0., 0.30, 0.82, 1.3,
                0.62]);
            Props::p(Props::WHEEL).c(Props::DARK).up(12, S, S, &arr![0.02, 0.36, 0.12, 0.36]).c(Props::WOOD).up(8, S, S, &arr![0.12, 0.06, 0.52,
                0.06]).c(0x8a8078).up(14, S, S, &arr![0.52, 0.25, 0.57, 0.25]).c(Props::CLAYC).up(12, S, S, &arr![0.57, 0.10, 0.62, 0.15, 0.74, 0.19, 0.84,
                0.13, 0.90, 0.11, 0.96, 0.15]).c(0x7a4030).up(12, S, S, &arr![0.955, 0.11, 0.958, 0.11]).c(Props::WOOD).box_(&arr![0.08, 0.40, 0.02, 0.92,
                0.46, 0.20]).legs(0.14, 0.10, 0.03, 0., 0.42).c(Props::PALE).ball(0.24, 0.46, 0.11, 0.07, 0.09).solid(&arr![0.10, 0., 0.02, 0.90, 0.92, 0.90]);
            Props::p(Props::VASES).c(0xffffff).d(1).up(12, 0.34, 0.36, &arr![0., 0.10, 0.10, 0.20, 0.34, 0.24, 0.56, 0.14, 0.66, 0.10, 0.76,
                0.15]).c(0x33241e).up(12, 0.34, 0.36, &arr![0.755, 0.11, 0.758, 0.11]).c(Props::GOLDEN).up(12, 0.34, 0.36, &arr![0.34, 0.243, 0.39,
                0.232]).c(Props::CLAYC).up(10, 0.72, 0.40, &arr![0., 0.09, 0.08, 0.15, 0.24, 0.17, 0.40, 0.09, 0.46, 0.12]).c(0xf4e8d0).up(10, 0.72, 0.40,
                &arr![0.20, 0.172, 0.26, 0.172]).c(0xffffff).d(2).up(10, 0.54, 0.74, &arr![0., 0.10, 0.12, 0.17, 0.24, 0.16, 0.34, 0.08, 0.50, 0.06, 0.54,
                0.10]).c(0xffffff).up(10, 0.54, 0.74, &arr![0.13, 0.173, 0.17, 0.176]).solid(&arr![0.10, 0., 0.12, 0.90, 0.60, 0.92]);
            Props::p(Props::HAY).t(Blocks::X_THATCH, 0xffffff).box_(&arr![0., 0., 0.04, 1., 0.86, 0.96]).c(0xa8743c).box_(&arr![0.24, -0.004, 0.03, 0.30,
                0.868, 0.97]).box_(&arr![0.70, -0.004, 0.03, 0.76, 0.868, 0.97]).solid(&arr![0., 0., 0.04, 1., 0.86, 0.96]);
            Props::p(Props::FLOWERBOX).c(Props::DARK).box_(&arr![0.02, 0., 0.30, 0.98, 0.26, 0.70]).c(Props::WOOD).box_(&arr![0., 0.22, 0.27, 1., 0.29,
                0.73]).c(0x4e3626).box_(&arr![0.05, 0.27, 0.33, 0.95, 0.30, 0.67]);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::FLOWERBOX].clone();
                let r: Random = Random::new(4);
                for i in 0..13 {
                    let x: f64 = 0.10 + i as f64 * 0.066;
                    let z: f64 = 0.40 + r.next_double() * 0.2;
                    let h: f64 = 0.40 + r.next_double() * 0.14;
                    q.c(0x4c8f3e).rod(4, x, 0.28, z, x, h, z, 0.014, 0.010).ball(x, 0.30, z, 0.055, 0.06);
                    if i % 3 == 0 { q.c(0xffffff).d(1); } else { q.c(if i % 3 == 1 { 0xfaf0e0 } else { 0xf2c04a }); }
                    q.ball(x, h - 0.01, z, 0.050, 0.045);
                }
                q.solid(&arr![0., 0., 0.28, 1., 0.29, 0.72]);
            }
            Props::oak(&Props::p(Props::RACK)).box_(&arr![0.02, 0., 0.04, 0.98, 0.08, 0.34]).box_(&arr![0.02, 0.30, 0.04, 0.98, 0.37, 0.16]).box_(&arr![0.02,
                0.96, 0.04, 0.98, 1.03, 0.16]).c(Props::DARK).box_(&arr![0.02, 0., 0.02, 0.09, 1.12, 0.12]).box_(&arr![0.91, 0., 0.02, 0.98, 1.12,
                0.12]).c(Props::STEEL).box_(&arr![0.22, 0.30, 0.19, 0.28, 1.12, 0.205]).c(Props::GOLDEN).box_(&arr![0.16, 0.28, 0.175, 0.34, 0.31,
                0.22]).c(Props::DARK).box_(&arr![0.235, 0.10, 0.18, 0.265, 0.28, 0.215]).rod(6, 0.50, 0.08, 0.20, 0.50, 1.22, 0.20, 0.02,
                0.02).c(Props::STEEL).gem(0.50, 1.18, 0.20, 0., 1., 0., 0.22, 0.045).c(Props::DARK).rod(6, 0.74, 0.08, 0.20, 0.74, 1.05, 0.20, 0.02,
                0.02).c(Props::STEEL).box_(&arr![0.74, 0.84, 0.185, 0.90, 1.06, 0.215]).box_(&arr![0.70, 0.92, 0.185, 0.74, 1.00, 0.215]).solid(&arr![0., 0.,
                0., 1., 1.1, 0.36]);
            for k in 0..1 {
                let q: Ref<Prop> = Props::oak(&Props::p(Props::GOODS)).box_(&arr![0.03, 0.10, 0.06, 0.97, 0.36, 0.94]).c(Props::DARK).box_(&arr![0., 0.30,
                    0.03, 1., 0.38, 0.07]).box_(&arr![0., 0.30, 0.93, 1., 0.38, 0.97]).box_(&arr![0., 0.30, 0.03, 0.04, 0.38, 0.97]).box_(&arr![0.96, 0.30,
                    0.03, 1., 0.38, 0.97]).box_(&arr![0.48, 0.30, 0.03, 0.52, 0.38, 0.97]).legs(0.10, 0.12, 0.05, 0., 0.12);
                let r: Random = Random::new(8);
                for i in 0..9 {
                    q.c(0xffffff).d(if i % 4 == 3 { 2 } else { 1 }).ball(0.15 + (i % 3) as f64 * 0.13, 0.34 + r.next_double() * 0.03, 0.20
                        + (i / 3) as f64 * 0.29, 0.085, 0.095);
                    q.c(if i % 3 == 0 { 0xe8b43c } else if i % 3 == 1 { 0xd8772c } else { 0x8fae48 }).ball(0.64 + (i % 3) as f64 * 0.12, 0.34
                        + r.next_double() * 0.03, 0.20 + (i / 3) as f64 * 0.29, 0.080, 0.085);
                }
                q.solid(&arr![0., 0., 0.03, 1., 0.40, 0.97]);
            }
            Props::p(Props::SCARECROW).c(Props::DARK).rod(6, 0.5, 0., 0.5, 0.5, 1.55, 0.5, 0.035, 0.03).rod(6, -0.02, 1.18, 0.5, 1.02, 1.18, 0.5, 0.028,
                0.028).c(0xffffff).d(1).up(8, S, S, &arr![0.66, 0.22, 0.90, 0.17, 1.24, 0.15, 1.30, 0.07]).rod(7, 0.10, 1.18, 0.5, 0.40, 1.20, 0.5, 0.075,
                0.09).rod(7, 0.90, 1.18, 0.5, 0.60, 1.20, 0.5, 0.075, 0.09).c(Props::STRAW).ball(0.06, 1.16, 0.5, 0.07, 0.06).ball(0.94, 1.16, 0.5, 0.07,
                0.06).up(8, S, S, &arr![0.56, 0.17, 0.68, 0.20]).c(0xe8d0a0).up(10, S, S, &arr![1.30, 0.08, 1.38, 0.15, 1.50, 0.16, 1.60,
                0.10]).c(0x2e2420).mid(0.44, 1.47, 0.655, 0.018, 0.024, 0.012).mid(0.56, 1.47, 0.655, 0.018, 0.024, 0.012).box_(&arr![0.42, 1.385, 0.640, 0.58,
                1.40, 0.655]).c(0xd8a848).up(12, S, S, &arr![1.58, 0.30, 1.605, 0.30]).up(10, S, S, &arr![1.60, 0.16, 1.78, 0.06]).solid(&arr![0.42, 0., 0.42,
                0.58, 1.6, 0.58]);
            Props::p(Props::GRINDSTONE).c(Props::DARK).rod(6, 0.24, 0., 0.20, 0.24, 0.62, 0.5, 0.04, 0.035).rod(6, 0.24, 0., 0.80, 0.24, 0.62, 0.5, 0.04,
                0.035).rod(6, 0.76, 0., 0.20, 0.76, 0.62, 0.5, 0.04, 0.035).rod(6, 0.76, 0., 0.80, 0.76, 0.62, 0.5, 0.04, 0.035).c(0xa8a49c).rod(16, 0.40,
                0.60, 0.5, 0.60, 0.60, 0.5, 0.31, 0.31).c(0x8c887f).rod(16, 0.60, 0.60, 0.5, 0.605, 0.60, 0.5, 0.31, 0.12).rod(16, 0.40, 0.60, 0.5, 0.395,
                0.60, 0.5, 0.31, 0.12).c(Props::IRON).rod(6, 0.14, 0.60, 0.5, 0.86, 0.60, 0.5, 0.03, 0.03).rod(5, 0.86, 0.60, 0.5, 0.86, 0.42, 0.5, 0.022,
                0.022).rod(5, 0.86, 0.42, 0.5, 0.98, 0.42, 0.5, 0.022, 0.022).solid(&arr![0.2, 0., 0.18, 0.8, 0.9, 0.82]);
            Props::p(Props::HIVE).c(Props::DARK).legs(0.24, 0.24, 0.045, 0., 0.22).c(Props::WOOD).box_(&arr![0.12, 0.20, 0.12, 0.88, 0.26,
                0.88]).c(0xdcae50).up(12, S, S, &arr![0.26, 0.32, 0.38, 0.36, 0.52, 0.35, 0.66, 0.29, 0.80, 0.18, 0.90, 0.04]).c(0xb88a3a).up(12, S, S,
                &arr![0.36, 0.366, 0.39, 0.368]).up(12, S, S, &arr![0.50, 0.358, 0.53, 0.356]).up(12, S, S, &arr![0.64, 0.306, 0.67,
                0.294]).c(0x3a2a18).ball(0.5, 0.34, 0.83, 0.06, 0.07).c(0xf2c04a).ball(0.36, 0.72, 0.88, 0.018, 0.015).ball(0.70, 0.92, 0.74, 0.018,
                0.015).ball(0.58, 0.58, 0.95, 0.018, 0.015).solid(&arr![0.12, 0., 0.12, 0.88, 0.86, 0.88]);
            Props::p(Props::THRONE).t(Blocks::X_MARBLE, 0xffffff).box_(&arr![0., 0., 0.02, 1., 0.12, 1.]).box_(&arr![0.10, 0.12, 0.10, 0.90, 0.46,
                0.86]).box_(&arr![0.10, 0.46, 0.10, 0.22, 0.80, 0.80]).box_(&arr![0.78, 0.46, 0.10, 0.90, 0.80, 0.80]).box_(&arr![0.10, 0.46, 0.06, 0.90, 1.70,
                0.20]).c(0xffffff).d(1).box_(&arr![0.22, 0.46, 0.20, 0.78, 0.54, 0.84]).box_(&arr![0.22, 0.54, 0.20, 0.78, 1.50,
                0.235]).c(Props::GOLDEN).box_(&arr![0.08, 0.79, 0.08, 0.24, 0.85, 0.84]).box_(&arr![0.76, 0.79, 0.08, 0.92, 0.85, 0.84]).box_(&arr![0.08, 1.66,
                0.04, 0.92, 1.74, 0.22]).gem(0.12, 1.72, 0.13, 0., 1., 0., 0.28, 0.06).gem(0.88, 1.72, 0.13, 0., 1., 0., 0.28, 0.06).gem(0.5, 1.74, 0.13, 0.,
                1., 0., 0.42, 0.08).c(0xffffff).d(1).g(0.3).gem(0.5, 1.60, 0.22, 0., 0., 1., 0.06, 0.07).solid(&arr![0.06, 0., 0.06, 0.94, 0.5, 0.9, 0.06, 0.5,
                0.06, 0.94, 1.7, 0.22]);
            Props::p(Props::RUG).c(0xffffff).d(1).box_(&arr![0., 0., 0., 1., 0.035, 1.]).c(Props::GOLDEN).box_(&arr![0.10, 0.034, 0., 0.15, 0.040,
                1.]).box_(&arr![0.85, 0.034, 0., 0.90, 0.040, 1.]).c(0xffffff).d(2).box_(&arr![0.34, 0.034, 0.34, 0.66, 0.041,
                0.66]).c(Props::PALE).box_(&arr![0.42, 0.040, 0.42, 0.58, 0.045, 0.58]).solid(&Arr::<f64>::new(0));
            Props::p(Props::CANDLES).c(Props::GOLDEN).up(10, S, S, &arr![0., 0.20, 0.04, 0.20]).c(0xf6ecd4).up(8, 0.5, 0.5, &arr![0.04, 0.055, 0.40,
                0.050]).up(8, 0.34, 0.56, &arr![0.04, 0.05, 0.26, 0.045]).up(8, 0.62, 0.40, &arr![0.04, 0.05, 0.19, 0.045]).up(8, 0.60, 0.62, &arr![0.04, 0.04,
                0.30, 0.036]).c(0xffd070).g(1.).gem(0.5, 0.43, 0.5, 0., 1., 0., 0.12, 0.028).gem(0.34, 0.29, 0.56, 0., 1., 0., 0.12, 0.026).gem(0.62, 0.22,
                0.40, 0., 1., 0., 0.11, 0.026).gem(0.60, 0.33, 0.62, 0., 1., 0., 0.11, 0.024).solid(&Arr::<f64>::new(0));
            Props::oak(&Props::p(Props::LECTERN)).box_(&arr![0.28, 0., 0.28, 0.72, 0.08, 0.72]).box_(&arr![0.42, 0.08, 0.42, 0.58, 0.80,
                0.58]).box_(&arr![0.14, 0.78, 0.22, 0.86, 0.86, 0.74]).c(0xffffff).d(1).box_(&arr![0.18, 0.86, 0.26, 0.82, 0.88,
                0.70]).c(0xf6ecd4).box_(&arr![0.21, 0.88, 0.28, 0.49, 0.92, 0.68]).box_(&arr![0.51, 0.88, 0.28, 0.79, 0.92, 0.68]).c(0x5a4a3a);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::LECTERN].clone();
                for i in 0..5 {
                    q.box_(&arr![0.25, 0.919, 0.33 + i as f64 * 0.06, 0.45, 0.923, 0.345 + i as f64 * 0.06]).box_(&arr![0.55, 0.919, 0.33 + i as f64 * 0.06,
                        0.72 + (i % 2) as f64 * 0.03, 0.923, 0.345 + i as f64 * 0.06]);
                }
                q.solid(&arr![0.16, 0., 0.24, 0.84, 0.9, 0.74]);
            }
            Props::p(Props::TELESCOPE).c(Props::DARK).rod(6, 0.5, 0.74, 0.5, 0.18, 0., 0.24, 0.025, 0.03).rod(6, 0.5, 0.74, 0.5, 0.82, 0., 0.24, 0.025,
                0.03).rod(6, 0.5, 0.74, 0.5, 0.5, 0., 0.86, 0.025, 0.03).c(Props::GOLDEN).ball(0.5, 0.72, 0.5, 0.07, 0.09).rod(12, 0.5, 0.70, 0.20, 0.5, 1.02,
                0.58, 0.055, 0.075).rod(12, 0.5, 1.02, 0.58, 0.5, 1.36, 0.98, 0.095, 0.105).c(0x2f62b4).rod(12, 0.5, 1.03, 0.59, 0.5, 1.10, 0.67, 0.10,
                0.102).c(0xbfe8ff).g(0.35).rod(12, 0.5, 1.36, 0.98, 0.5, 1.362, 0.982, 0.092, 0.092).solid(&arr![0.3, 0., 0.3, 0.7, 1.1, 0.7]);
            Props::p(Props::FISHRACK).c(Props::DARK).rod(6, 0.06, 0., 0.5, 0.06, 1.30, 0.5, 0.04, 0.035).rod(6, 0.94, 0., 0.5, 0.94, 1.30, 0.5, 0.04,
                0.035).rod(6, 0., 1.24, 0.5, 1., 1.24, 0.5, 0.03, 0.03).rod(6, 0., 0.84, 0.5, 1., 0.84, 0.5, 0.025, 0.025);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::FISHRACK].clone();
                for i in 0..4 {
                    let x: f64 = 0.20 + i as f64 * 0.2;
                    let y: f64 = if i % 2 == 0 { 1.20 } else { 1.18 };
                    q.c(if i % 2 == 0 { 0x8fb4c8 } else { 0xd89a6a }).rod(6, x, y, 0.5, x, y - 0.12, 0.5, 0.012, 0.055).rod(6, x, y - 0.12, 0.5, x, y - 0.30,
                        0.5, 0.055, 0.018).box_(&arr![x - 0.05, y - 0.37, 0.49, x + 0.05, y - 0.29, 0.51]);
                }
                q.c(Props::PALE).box_(&arr![0.10, 0.42, 0.44, 0.90, 0.82, 0.56]).solid(&arr![0., 0., 0.42, 1., 1.3, 0.58]);
            }
            Props::oak(&Props::p(Props::DOLLS)).box_(&arr![0.02, 0., 0.05, 0.98, 0.07, 0.50]).box_(&arr![0.02, 0.52, 0.05, 0.98, 0.58, 0.46]).box_(&arr![0.02,
                1.02, 0.05, 0.98, 1.08, 0.46]).box_(&arr![0.02, 0., 0.03, 0.08, 1.12, 0.50]).box_(&arr![0.92, 0., 0.03, 0.98, 1.12,
                0.50]).c(Props::DARK).box_(&arr![0.06, 0.06, 0.03, 0.94, 1.04, 0.06]);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::DOLLS].clone();
                let rb: Arr<i32> = arr![0xc8393a, 0x2f62b4, 0x3f8f4e, 0x6f3f9e, 0xe8b43c, 0xee9ab4];
                let hr: Arr<i32> = arr![0x2a2024, 0x6a3a22, 0xe0b860, 0x2a2024, 0xa8442a, 0x3a2a3a];
                for i in 0..6 {
                    let x: f64 = 0.22 + (i % 3) as f64 * 0.28;
                    let y: f64 = if i < 3 { 0.58 } else { 0.07 };
                    let z: f64 = 0.28;
                    q.c(rb[i]).up(8, x, z, &arr![y, 0.085, y + 0.10, 0.070, y + 0.19, 0.035]).c(0xf8e4d4).ball(x, y + 0.20, z, 0.062, 0.10).c(hr[i]).ball(x, y
                        + 0.235, z - 0.012, 0.068, 0.085).ball(x - 0.055, y + 0.27, z - 0.01, 0.028, 0.035).ball(x + 0.055, y + 0.27, z - 0.01, 0.028,
                        0.035).c(0xc8393a).mid(x, y + 0.213, z + 0.063, 0.009, 0.004, 0.004).c(0x201820).mid(x - 0.024, y + 0.235, z + 0.059, 0.007, 0.008,
                        0.004).mid(x + 0.024, y + 0.235, z + 0.059, 0.007, 0.008, 0.004);
                }
                q.solid(&arr![0., 0., 0., 1., 1.1, 0.5]);
            }
            Props::p(Props::SACKS).c(0xcdb184).up(9, 0.34, 0.40, &arr![0., 0.22, 0.10, 0.27, 0.34, 0.24, 0.48, 0.10, 0.54, 0.07, 0.60, 0.11]).up(9, 0.70, 0.56,
                &arr![0., 0.20, 0.10, 0.25, 0.28, 0.22, 0.40, 0.09, 0.46, 0.07, 0.51, 0.10]).c(0x8a5a30).up(9, 0.34, 0.40, &arr![0.49, 0.098, 0.53,
                0.080]).up(9, 0.70, 0.56, &arr![0.405, 0.092, 0.445, 0.076]).c(0xf4ecd8).ball(0.46, 0., 0.80, 0.15, 0.10).solid(&arr![0.08, 0., 0.10, 0.94,
                0.5, 0.86]);
            Props::p(Props::LOGPILE).c(Props::DARK).box_(&arr![0.02, 0., 0.06, 0.07, 0.70, 0.12]).box_(&arr![0.93, 0., 0.06, 0.98, 0.70,
                0.12]).box_(&arr![0.02, 0., 0.88, 0.07, 0.70, 0.94]).box_(&arr![0.93, 0., 0.88, 0.98, 0.70, 0.94]);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::LOGPILE].clone();
                for j in 0..3 {
                    for i in 0..4 - j % 2 {
                        q.c(j + i & 1).c(if (i + j) % 2 == 0 { 0x8a6240 } else { 0x74503a }).rod(8, 0.18 + i as f64 * 0.215 + (j % 2) as f64 * 0.107, 0.11
                            + j as f64 * 0.19, 0.02, 0.18 + i as f64 * 0.215 + (j % 2) as f64 * 0.107, 0.11 + j as f64 * 0.19, 0.98, 0.105,
                            0.105).c(0xe0b878).rod(8, 0.18 + i as f64 * 0.215 + (j % 2) as f64 * 0.107, 0.11 + j as f64 * 0.19, 0.98, 0.18 + i as f64 * 0.215
                            + (j % 2) as f64 * 0.107, 0.11 + j as f64 * 0.19, 0.984, 0.092, 0.088);
                    }
                }
                q.solid(&arr![0., 0., 0.02, 1., 0.62, 0.98]);
            }
            Props::oak(&Props::p(Props::BREAD)).box_(&arr![0., 0.74, 0., 1., 0.84, 1.]).c(Props::DARK).box_(&arr![0.04, 0., 0.06, 0.96, 0.74,
                0.14]).box_(&arr![0.04, 0., 0.86, 0.96, 0.74, 0.94]).box_(&arr![0.04, 0., 0.06, 0.10, 0.74, 0.94]).box_(&arr![0.90, 0., 0.06, 0.96, 0.74,
                0.94]).c(0xf4ecd8).box_(&arr![0.10, 0.84, 0.06, 0.90, 0.85, 0.94]).c(0xd8954a).ball(0.28, 0.84, 0.30, 0.16, 0.14).ball(0.70, 0.84, 0.28, 0.14,
                0.13).c(0xc67f3a).rod(8, 0.18, 0.90, 0.68, 0.50, 0.90, 0.74, 0.06, 0.065).rod(8, 0.50, 0.90, 0.74, 0.82, 0.90, 0.68, 0.065,
                0.05).c(0xf0c070).ball(0.28, 0.955, 0.30, 0.06, 0.03).c(0xb0344a).ball(0.60, 0.84, 0.50, 0.09, 0.07).c(0xe8b060).ball(0.60, 0.84, 0.50, 0.11,
                0.045).solid(&arr![0., 0., 0., 1., 0.86, 1.]);
            Props::p(Props::DUMMY).c(Props::DARK).rod(6, 0.5, 0., 0.5, 0.5, 0.72, 0.5, 0.035, 0.035).rod(6, 0.24, 0.02, 0.5, 0.76, 0.02, 0.5, 0.03,
                0.03).rod(6, 0.5, 0.02, 0.24, 0.5, 0.02, 0.76, 0.03, 0.03).c(0xffffff).d(1).up(12, S, S, &arr![0.56, 0.27, 0.72, 0.23, 0.92, 0.15, 1.12, 0.20,
                1.28, 0.19, 1.36, 0.08]).c(Props::GOLDEN).up(12, S, S, &arr![0.90, 0.158, 0.95, 0.156]).up(12, S, S, &arr![0.56, 0.274, 0.60,
                0.264]).c(0xe8d8b8).up(8, S, S, &arr![1.34, 0.06, 1.44, 0.06]).c(Props::DARK).ball(0.5, 1.44, 0.5, 0.07, 0.07).c(0xffffff).d(2).up(8, S, S,
                &arr![1.22, 0.197, 1.27, 0.194]).solid(&arr![0.3, 0., 0.3, 0.7, 1.4, 0.7]);
            Props::p(Props::SHRUB).c(Props::CLAYC).up(12, S, S, &arr![0., 0.20, 0.06, 0.23, 0.34, 0.29, 0.40, 0.32, 0.44, 0.32]).c(0x4e3626).up(12, S, S,
                &arr![0.425, 0.28, 0.43, 0.28]).c(Props::DARK).rod(6, 0.5, 0.42, 0.5, 0.5, 0.74, 0.5, 0.035, 0.03).c(0x4c8a3c).ball(0.5, 0.64, 0.5, 0.30,
                0.26).ball(0.5, 0.98, 0.5, 0.21, 0.20).c(0xffffff).d(1).ball(0.66, 0.78, 0.68, 0.045, 0.04).ball(0.34, 0.74, 0.70, 0.045, 0.04).ball(0.52,
                1.06, 0.68, 0.04, 0.036).ball(0.76, 0.74, 0.44, 0.045, 0.04).ball(0.40, 0.88, 0.32, 0.04, 0.036).solid(&arr![0.2, 0., 0.2, 0.8, 1., 0.8]);
            Props::p(Props::LAMPPOST).c(Props::IRON).up(10, S, S, &arr![0., 0.16, 0.10, 0.14, 0.16, 0.07, 2.30, 0.045]).up(8, S, S, &arr![1., 0.075, 1.06,
                0.075]).rod(6, 0.5, 2.20, 0.5, 0.5, 2.30, 0.92, 0.032, 0.026).rod(6, 0.5, 1.92, 0.5, 0.5, 2.26, 0.80, 0.02, 0.02).rod(5, 0.5, 2.30, 0.86, 0.5,
                2.20, 0.86, 0.012, 0.012).box_(&arr![0.38, 2.16, 0.74, 0.62, 2.20, 0.98]).box_(&arr![0.36, 1.80, 0.72, 0.64, 1.84,
                1.]).c(0xffd27a).g(1.).box_(&arr![0.40, 1.84, 0.76, 0.60, 2.16, 0.96]).c(Props::IRON).box_(&arr![0.385, 1.84, 0.745, 0.405, 2.16,
                0.765]).box_(&arr![0.595, 1.84, 0.745, 0.615, 2.16, 0.765]).box_(&arr![0.385, 1.84, 0.955, 0.405, 2.16, 0.975]).box_(&arr![0.595, 1.84, 0.955,
                0.615, 2.16, 0.975]).up(6, 0.5, 0.86, &arr![2.20, 0.13, 2.30, 0.02]).c(Props::GOLDEN).ball(0.5, 2.29, 0.5, 0.06, 0.09).solid(&arr![0.4, 0.,
                0.4, 0.6, 2.3, 0.6]);
            Props::oak(&Props::p(Props::TROUGH)).box_(&arr![0., 0.10, 0.22, 1., 0.20, 0.78]).box_(&arr![0., 0.20, 0.18, 1., 0.50, 0.26]).box_(&arr![0., 0.20,
                0.74, 1., 0.50, 0.82]).box_(&arr![0., 0.10, 0.18, 0.06, 0.50, 0.82]).box_(&arr![0.94, 0.10, 0.18, 1., 0.50, 0.82]).c(Props::DARK).legs(0.10,
                0.26, 0.05, 0., 0.12).c(0x6ab8dc).g(0.05).box_(&arr![0.06, 0.38, 0.26, 0.94, 0.40, 0.74]).solid(&arr![0., 0., 0.18, 1., 0.5, 0.82]);
            Props::p(Props::STATUE).t(Blocks::X_MARBLE, 0xffffff).box_(&arr![-0.35, 0., -0.35, 1.35, 0.30, 1.35]).box_(&arr![-0.15, 0.30, -0.15, 1.15, 1.05,
                1.15]).box_(&arr![-0.25, 1.05, -0.25, 1.25, 1.20, 1.25]).c(0xcfd4d0).rod(9, 0.34, 1.20, 0.52, 0.38, 2.00, 0.50, 0.17, 0.20).rod(9, 0.68, 1.20,
                0.46, 0.62, 2.00, 0.50, 0.17, 0.20).up(12, S, S, &arr![1.90, 0.40, 2.20, 0.30, 2.70, 0.36, 2.92, 0.24, 3.00, 0.10]).ball(0.5, 2.98, 0.5, 0.23,
                0.40).rod(8, 0.82, 2.76, 0.5, 1.02, 2.30, 0.72, 0.12, 0.09).rod(8, 1.02, 2.30, 0.72, 0.74, 2.24, 0.98, 0.09, 0.08).rod(8, 0.18, 2.76, 0.5,
                0.02, 3.20, 0.62, 0.12, 0.09).rod(8, 0.02, 3.20, 0.62, 0.04, 3.66, 0.60, 0.09, 0.07).c(0xb8c0bc).rod(5, 0.72, 1.26, 1.02, 0.72, 2.44, 0.98,
                0.03, 0.06).box_(&arr![0.52, 2.34, 0.94, 0.92, 2.42, 1.02]).c(0xc2c8c4).rod(10, 0.5, 2.80, 0.30, 0.5, 1.40, 0.06, 0.28,
                0.44).c(0xffe08a).g(0.9).gem(0.04, 3.66, 0.60, 0., 1., 0., 0.42, 0.12).c(Props::GOLDEN).box_(&arr![0.20, 0.50, 1.15, 0.80, 0.84,
                1.17]).c(Props::DARK).box_(&arr![0.27, 0.72, 1.168, 0.73, 0.75, 1.176]).box_(&arr![0.27, 0.64, 1.168, 0.73, 0.67, 1.176]).box_(&arr![0.32,
                0.56, 1.168, 0.68, 0.59, 1.176]).solid(&arr![-0.15, 0., -0.15, 1.15, 1.2, 1.15, 0.1, 1.2, 0.1, 0.9, 3.2, 0.9]);
            Props::p(Props::BELL).c(Props::DARK).box_(&arr![-0.12, 0., 0.40, 0.02, 1.70, 0.60]).box_(&arr![0.98, 0., 0.40, 1.12, 1.70, 0.60]).box_(&arr![-0.20,
                1.62, 0.42, 1.20, 1.78, 0.58]).c(Props::GOLDEN).up(14, S, S, &arr![0.82, 0.33, 0.90, 0.30, 1.14, 0.23, 1.36, 0.19, 1.46, 0.08, 1.62,
                0.03]).c(0xb88a30).up(14, S, S, &arr![0.80, 0.30, 0.82, 0.335]).c(Props::IRON).ball(0.5, 0.72, 0.5, 0.07, 0.08).rod(5, 0.5, 0.80, 0.5, 0.5, 1.,
                0.5, 0.02, 0.02).solid(&arr![-0.12, 0., 0.38, 0.04, 1.7, 0.62, 0.96, 0., 0.38, 1.12, 1.7, 0.62, 0.2, 0.8, 0.2, 0.8, 1.5, 0.8]);
            Props::p(Props::BRAZIER).c(Props::IRON).rod(6, 0.22, 0., 0.22, 0.36, 0.52, 0.36, 0.035, 0.035).rod(6, 0.78, 0., 0.22, 0.64, 0.52, 0.36, 0.035,
                0.035).rod(6, 0.22, 0., 0.78, 0.36, 0.52, 0.64, 0.035, 0.035).rod(6, 0.78, 0., 0.78, 0.64, 0.52, 0.64, 0.035, 0.035).up(10, S, S, &arr![0.50,
                0.18, 0.56, 0.28, 0.74, 0.36, 0.78, 0.36]).c(0x2a2228).up(10, S, S, &arr![0.74, 0.32, 0.745, 0.32]).c(0xff7a28).g(1.).gem(0.5, 0.76, 0.5, 0.,
                1., 0., 0.52, 0.16).c(0xffb040).g(1.).gem(0.38, 0.74, 0.44, -0.15, 1., -0.1, 0.34, 0.10).gem(0.62, 0.74, 0.56, 0.15, 1., 0.1, 0.36,
                0.10).gem(0.56, 0.74, 0.36, 0.05, 1., -0.2, 0.28, 0.09).c(0xffe890).g(1.).gem(0.5, 0.76, 0.54, 0., 1., 0., 0.26, 0.08).solid(&arr![0.16, 0.,
                0.16, 0.84, 0.78, 0.84]);
            Props::p(Props::COFFIN).t(Blocks::X_BR_SLATE, 0xd0ccd8).box_(&arr![0.04, 0., -0.86, 0.96, 0.16, 0.96]).box_(&arr![0.10, 0.16, -0.78, 0.90, 0.56,
                0.88]).t(Blocks::X_MARBLE, 0xb8b4bc).box_(&arr![0.04, 0.56, -0.86, 0.96, 0.70, 0.96]).c(0x8a869a).box_(&arr![0.42, 0.70, -0.60, 0.58, 0.76,
                0.70]).box_(&arr![0.24, 0.70, 0.20, 0.76, 0.76, 0.36]).c(0x9adcf0).g(0.5).gem(0.5, 0.74, 0.28, 0., 1., 0., 0.06, 0.06).solid(&arr![0.04, 0.,
                0., 0.96, 0.70, 0.96]);
            Props::p(Props::BONEPILE).c(0xe6dcc4).ball(0.46, 0.02, 0.50, 0.20, 0.24).c(0x2a2228).ball(0.40, 0.13, 0.66, 0.045, 0.05).ball(0.54, 0.13, 0.66,
                0.045, 0.05).c(0xdccfb0).rod(6, 0.10, 0.05, 0.24, 0.86, 0.08, 0.40, 0.035, 0.03).rod(6, 0.20, 0.04, 0.84, 0.88, 0.06, 0.70, 0.035, 0.03).rod(6,
                0.72, 0.04, 0.18, 0.84, 0.10, 0.86, 0.03, 0.035).rod(6, 0.16, 0.05, 0.40, 0.30, 0.30, 0.20, 0.03, 0.02).ball(0.84, 0.04, 0.40, 0.055,
                0.07).ball(0.12, 0.02, 0.24, 0.05, 0.07).solid(&Arr::<f64>::new(0));
            Props::p(Props::CHAIN).c(Props::IRON);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::CHAIN].clone();
                for i in 0..6 {
                    let y: f64 = i as f64 / 6.;
                    if i % 2 == 0 {
                        q.box_(&arr![0.42, y, 0.485, 0.455, y + 0.20, 0.515]).box_(&arr![0.545, y, 0.485, 0.58, y + 0.20, 0.515]).box_(&arr![0.42, y, 0.485,
                            0.58, y + 0.03, 0.515]).box_(&arr![0.42, y + 0.17, 0.485, 0.58, y + 0.20, 0.515]);
                    } else {
                        q.box_(&arr![0.485, y, 0.42, 0.515, y + 0.20, 0.455]).box_(&arr![0.485, y, 0.545, 0.515, y + 0.20, 0.58]).box_(&arr![0.485, y, 0.42,
                            0.515, y + 0.03, 0.58]).box_(&arr![0.485, y + 0.17, 0.42, 0.515, y + 0.20, 0.58]);
                    }
                }
                q.solid(&Arr::<f64>::new(0));
            }
            Props::p(Props::BARS).c(Props::IRON);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::BARS].clone();
                for i in 0..5 { q.rod(6, 0.1 + i as f64 * 0.2, 0., 0.5, 0.1 + i as f64 * 0.2, 1., 0.5, 0.035, 0.035); }
                q.box_(&arr![0., 0.16, 0.46, 1., 0.23, 0.54]).box_(&arr![0., 0.80, 0.46, 1., 0.87, 0.54]).solid(&arr![0., 0., 0.42, 1., 1., 0.58]);
            }
            Props::p(Props::SPIKES).t(Blocks::X_BR_SLATE, 0xffffff).box_(&arr![0., 0., 0., 1., 0.05, 1.]).c(Props::STEEL);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::SPIKES].clone();
                for i in 0..9 { q.gem(0.18 + (i % 3) as f64 * 0.32, 0.02, 0.18 + (i / 3) as f64 * 0.32, 0., 1., 0., 0.52, 0.055); }
                q.solid(&Arr::<f64>::new(0));
            }
            Props::p(Props::HARP).c(Props::WOOD).rod(8, 0.30, 0.04, 0.5, 0.24, 0.90, 0.5, 0.06, 0.08).rod(8, 0.24, 0.90, 0.5, 0.74, 1.34, 0.5, 0.05,
                0.035).rod(8, 0.28, 0.06, 0.5, 0.80, 1.30, 0.5, 0.07, 0.035).c(Props::DARK).box_(&arr![0.18, 0., 0.34, 0.54, 0.08, 0.66]).c(0xfff0c0);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::HARP].clone();
                for i in 0..7 {
                    let k: f64 = (i + 1) as f64 / 8.;
                    q.rod(3, 0.28 + 0.52 * k, 0.06 + 1.24 * k, 0.5, 0.25 + 0.46 * k, 0.92 + 0.40 * k, 0.5, 0.006, 0.006);
                }
                q.c(Props::GOLDEN).ball(0.74, 1.32, 0.5, 0.05, 0.06).c(Props::DARK).rod(7, 0.72, 0., 0.74, 0.72, 0.40, 0.74, 0.16,
                    0.16).c(0xffffff).d(1).rod(9, 0.72, 0.40, 0.74, 0.72, 0.45, 0.74, 0.19, 0.19).solid(&arr![0.16, 0., 0.3, 0.9, 1.2, 0.9]);
            }
            Props::oak(&Props::p(Props::MAPTABLE)).box_(&arr![-0.02, 0.76, -0.02, 1.02, 0.86, 1.02]).c(Props::DARK).legs(0.12, 0.12, 0.06, 0.,
                0.76).c(0xecd8a8).box_(&arr![0.08, 0.86, 0.12, 0.92, 0.868, 0.88]).c(0x6a9a5a).box_(&arr![0.20, 0.867, 0.22, 0.50, 0.872,
                0.50]).box_(&arr![0.40, 0.867, 0.44, 0.66, 0.872, 0.70]).c(0x5a92c0).box_(&arr![0.60, 0.867, 0.18, 0.84, 0.872, 0.38]).box_(&arr![0.14, 0.867,
                0.64, 0.34, 0.872, 0.82]).c(0xc8393a).gem(0.46, 0.87, 0.46, 0., 1., 0., 0.16, 0.022).gem(0.72, 0.87, 0.60, 0., 1., 0., 0.16,
                0.022).c(Props::GOLDEN).up(8, 0.84, 0.80, &arr![0.86, 0.07, 0.90, 0.07]).c(Props::PALE).rod(7, 0.10, 0.90, 0.06, 0.60, 0.90, 0.04, 0.03,
                0.03).solid(&arr![0., 0., 0., 1., 0.86, 1.]);
            Props::oak(&Props::p(Props::BOTTLES)).box_(&arr![0.02, 0., 0.05, 0.98, 0.07, 0.46]).box_(&arr![0.02, 0.50, 0.05, 0.98, 0.56,
                0.44]).box_(&arr![0.02, 1.00, 0.05, 0.98, 1.06, 0.44]).box_(&arr![0.02, 0., 0.03, 0.08, 1.10, 0.46]).box_(&arr![0.92, 0., 0.03, 0.98, 1.10,
                0.46]).c(Props::DARK).box_(&arr![0.06, 0.06, 0.03, 0.94, 1.02, 0.055]);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::BOTTLES].clone();
                let bc: Arr<i32> = arr![0x5ad0a0, 0xe05a6a, 0x5a8af0, 0xf0b040, 0xb06af0, 0x8ad85a];
                for i in 0..6 {
                    let x: f64 = 0.22 + (i % 3) as f64 * 0.28;
                    let y: f64 = if i < 3 { 0.56 } else { 0.07 };
                    q.c(bc[i]).g(0.35).up(8, x, 0.26, &arr![y, 0.06, y + 0.05, 0.095, y + 0.16, 0.085, y + 0.22, 0.035, y + 0.30, 0.032]).c(Props::WOOD).up(6,
                        x, 0.26, &arr![y + 0.29, 0.036, y + 0.34, 0.040]);
                }
                q.solid(&arr![0., 0., 0., 1., 1.1, 0.46]);
            }
            Props::p(Props::WEB).c(0xe8ecf0);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::WEB].clone();
                for i in 0..6 {
                    let a: f64 = i as f64 * PI / 6. + 0.2;
                    let x: f64 = a.cos() * 0.62;
                    let y: f64 = a.sin() * 0.62;
                    q.rod(3, 0.5 - x, 0.5 - y, 0.5 - x * 0.4, 0.5 + x, 0.5 + y, 0.5 + x * 0.4, 0.006, 0.006);
                }
                for k in 1..4 {
                    for i in 0..12 {
                        let a: f64 = i as f64 * PI / 6. + 0.2;
                        let b: f64 = a + PI / 6.;
                        let r: f64 = k as f64 * 0.16;
                        q.rod(3, 0.5 + a.cos() * r, 0.5 + a.sin() * r, 0.5 + a.cos() * r * 0.4, 0.5 + b.cos() * r, 0.5 + b.sin() * r, 0.5 + b.cos() * r * 0.4,
                            0.004, 0.004);
                    }
                }
                q.solid(&Arr::<f64>::new(0));
            }
            // hanging signs: the emblem is a small carving of the trade's own tool
            for i in 0..16 {
                let q: Ref<Prop> = Props::st().EMBLEM.put(i, Prop::new());
                q.c(Props::IRON).box_(&arr![0.46, 0.92, -0.02, 0.54, 1.02, 0.10]).rod(6, 0.5, 0.97, 0., 0.5, 0.97, 0.96, 0.025, 0.02).rod(4, 0.5, 0.97, 0.26,
                    0.5, 0.84, 0.26, 0.010, 0.010).rod(4, 0.5, 0.97, 0.84, 0.5, 0.84, 0.84, 0.010, 0.010).c(Props::DARK).box_(&arr![0.465, 0.22, 0.16, 0.535,
                    0.85, 0.94]).c(Props::PALE).box_(&arr![0.455, 0.27, 0.21, 0.545, 0.80, 0.89]);
            }
            let show: Arr<i32> = Props::st().SHOWN.clone();
            for i in 0..16 {
                let k: f64 = match show[i] {
                    Props::EASEL | Props::LOOM | Props::HARP | Props::DUMMY | Props::TELESCOPE | Props::FISHRACK => { 0.30 }
                    Props::CANDLES => { 0.72 }
                    _ => { 0.40 }
                };
                for side in 0..2 {
                    Props::st().EMBLEM[i].with(&Props::st().ALL[show[i]], if side == 0 { 0.60 } else { 0.40 }, 0.34, 0.55, k);
                }
                Props::st().EMBLEM[i].solid(&Arr::<f64>::new(0));
            }
            Props::st().ALL.set(Props::SIGN, Props::st().EMBLEM[0].clone());
            Props::p(Props::BANNER).c(Props::GOLDEN).rod(6, 0.02, 1.94, 0.10, 0.98, 1.94, 0.10, 0.03, 0.03).ball(0.02, 1.92, 0.10, 0.045, 0.045).ball(0.98,
                1.92, 0.10, 0.045, 0.045).c(0xffffff).d(1).box_(&arr![0.10, 0.52, 0.085, 0.90, 1.93, 0.115]).box_(&arr![0.10, 0.34, 0.085, 0.36, 0.52,
                0.115]).box_(&arr![0.64, 0.34, 0.085, 0.90, 0.52, 0.115]).box_(&arr![0.36, 0.44, 0.085, 0.64, 0.52, 0.115]).c(Props::GOLDEN).box_(&arr![0.10,
                1.80, 0.080, 0.90, 1.85, 0.120]).box_(&arr![0.10, 0.50, 0.080, 0.36, 0.53, 0.120]).box_(&arr![0.64, 0.50, 0.080, 0.90, 0.53,
                0.120]).box_(&arr![0.13, 0.52, 0.080, 0.16, 1.80, 0.120]).box_(&arr![0.84, 0.52, 0.080, 0.87, 1.80, 0.120]).gem(0.5, 1.20, 0.10, 0., 0., 1.,
                0.035, 0.17).gem(0.5, 1.20, 0.10, 0., 0., -1., 0.035, 0.17).c(0xffffff).d(2).gem(0.5, 1.20, 0.12, 0., 0., 1., 0.035,
                0.09).solid(&Arr::<f64>::new(0));
        }
        {
            let S: f64 = 0.5;
            let r: Random = Random::new(5);
            // window dressing; the wall is at z = 0
            Props::p(Props::SHUTTERS).c(Props::DARK).box_(&arr![-0.03, -0.07, 0., 1.03, 0.03, 0.13]).box_(&arr![-0.05, 0.97, 0., 1.05, 1.07,
                0.10]).box_(&arr![0.47, 0.03, 0., 0.53, 0.97, 0.03]);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::SHUTTERS].clone();
                for x in arr![-0.35, 1.03].iter() {
                    q.c(0xffffff).d(1).box_(&arr![x, 0.03, 0., x + 0.32, 0.97, 0.045]);
                    q.c(0xffffff).d(2);
                    for i in 0..6 { q.box_(&arr![x + 0.05, 0.12 + i as f64 * 0.135, 0.045, x + 0.27, 0.19 + i as f64 * 0.135, 0.062]); }
                }
                q.solid(&Arr::<f64>::new(0));
            }
            Props::p(Props::WINDOWBOX).c(Props::DARK).box_(&arr![-0.05, 0.97, 0., 1.05, 1.07, 0.10]).box_(&arr![-0.06, 0.03, 0., 0.02, 0.97,
                0.05]).box_(&arr![0.98, 0.03, 0., 1.06, 0.97, 0.05]).box_(&arr![0.47, 0.03, 0., 0.53, 0.97, 0.03]).c(Props::WOOD).box_(&arr![-0.04, -0.24, 0.,
                1.04, 0., 0.27]).c(Props::DARK).box_(&arr![-0.06, -0.05, 0., 1.06, 0.02, 0.29]).box_(&arr![0.08, -0.36, 0., 0.16, -0.24,
                0.20]).box_(&arr![0.84, -0.36, 0., 0.92, -0.24, 0.20]);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::WINDOWBOX].clone();
                for i in 0..6 {
                    q.c(if i % 2 == 0 { 0x5a9c46 } else { 0x74b456 }).ball(0.06 + i as f64 * 0.176, 0.03 + r.next_double() * 0.04, 0.15, 0.12, 0.10);
                }
                for i in 0..8 {
                    q.c(0xffffff).d(if i % 3 == 2 { 0 } else { 1 }).gem(0.03 + i as f64 * 0.134, 0.13 + r.next_double() * 0.09, 0.17 + r.next_double() * 0.08,
                        0., 0.5, 1., 0.05, 0.062);
                }
                for i in 0..5 {
                    q.c(0x4f8f3e).gem(0.10 + i as f64 * 0.2, -0.02, 0.29, 0., -1., 0.25, 0.16 + r.next_double() * 0.1, 0.05);
                }
                q.solid(&Arr::<f64>::new(0));
            }
            // timber framing
            Props::p(Props::BRACE).c(Props::DARK).box_(&arr![0., -0.05, 0., 1., 0.06, 0.07]).box_(&arr![0., 0.93, 0., 1., 1.02, 0.07]).rod(4, 0.02, 0.04, 0.02,
                0.98, 0.95, 0.02, 0.066, 0.066).rod(4, 0.98, 0.04, 0.02, 0.02, 0.95, 0.02, 0.066, 0.066).solid(&Arr::<f64>::new(0));
            Props::p(Props::BRACE_L).c(Props::DARK).rod(4, 0., 0.02, 0.02, 1., 0.98, 0.02, 0.070, 0.070).solid(&Arr::<f64>::new(0));
            Props::p(Props::BRACE_R).c(Props::DARK).rod(4, 1., 0.02, 0.02, 0., 0.98, 0.02, 0.070, 0.070).solid(&Arr::<f64>::new(0));
            Props::p(Props::STUD).c(Props::DARK).box_(&arr![0.42, 0., 0., 0.58, 1., 0.07]).solid(&Arr::<f64>::new(0));
            Props::p(Props::IVY).c(0x5a4430).rod(4, 0.35, 0., 0.02, 0.55, 1., 0.02, 0.018, 0.014).rod(4, 0.6, 0.1, 0.02, 0.25, 0.8, 0.02, 0.012, 0.010);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::IVY].clone();
                let g: Arr<i32> = arr![0x4f8f3e, 0x6aa84c, 0x3f7a36, 0x86bc58];
                for i in 0..30 {
                    q.c(g[r.next_int_below(4)]).gem(r.next_double(), (i as f64 + r.next_double()) / 30., 0.03 + r.next_double() * 0.07,
                        r.next_gaussian() * 0.3, -0.35, 1., 0.045, 0.085 + r.next_double() * 0.055);
                }
                q.solid(&Arr::<f64>::new(0));
            }
            Props::p(Props::CORBEL).c(Props::DARK).box_(&arr![0.40, 0.82, 0., 0.60, 1., 1.02]).box_(&arr![0.41, 0.02, 0., 0.59, 0.84, 0.12]).rod(4, 0.5, 0.10,
                0.08, 0.5, 0.86, 0.86, 0.075, 0.075).ball(0.5, 0.82, 0.97, 0.07, 0.07).solid(&Arr::<f64>::new(0));
            Props::p(Props::RAILING).c(Props::DARK).box_(&arr![-0.01, 0.86, 0.84, 1.01, 0.96, 0.99]).box_(&arr![0., 0.08, 0.88, 1., 0.15,
                0.95]).box_(&arr![-0.05, 0., 0.84, 0.07, 1.04, 0.98]);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::RAILING].clone();
                for i in 0..4 {
                    q.c(Props::WOOD).up(6, 0.22 + i as f64 * 0.2, 0.915, &arr![0.15, 0.026, 0.40, 0.045, 0.55, 0.022, 0.86, 0.03]);
                }
                q.solid(&arr![0., 0., 0.84, 1., 1., 0.99]);
            }
            // on the roof
            Props::p(Props::FINIAL).c(Props::DARK).rod(5, -0.12, -0.18, S, 0.74, 0.80, S, 0.065, 0.045).rod(5, 1.12, -0.18, S, 0.26, 0.80, S, 0.065,
                0.045).ball(0.76, 0.84, S, 0.075, 0.075).ball(0.24, 0.84, S, 0.075, 0.075).c(Props::GOLDEN).ball(S, 0.36, S, 0.07,
                0.07).solid(&Arr::<f64>::new(0));
            Props::p(Props::VANE).c(Props::IRON).up(6, S, S, &arr![-0.5, 0.035, 1.05, 0.022]).rod(5, 0.5, 0.55, 0.12, 0.5, 0.55, 0.88, 0.018, 0.018).rod(5,
                0.12, 0.55, 0.5, 0.88, 0.55, 0.5, 0.018, 0.018).c(Props::GOLDEN).rod(5, 0.10, 0.92, S, 0.90, 0.92, S, 0.02, 0.02).gem(0.88, 0.92, S, 1., 0.,
                0., 0.16, 0.07).box_(&arr![0.06, 0.85, 0.49, 0.20, 1., 0.51]).box_(&arr![0.38, 0.96, 0.485, 0.60, 1.16, 0.515]).box_(&arr![0.54, 1.10, 0.485,
                0.70, 1.28, 0.515]).gem(0.70, 1.18, S, 1., 0., 0., 0.09, 0.035).c(0xc8393a).box_(&arr![0.56, 1.27, 0.487, 0.66, 1.34,
                0.513]).c(Props::GOLDEN).box_(&arr![0.28, 1.02, 0.485, 0.42, 1.26, 0.515]).solid(&Arr::<f64>::new(0));
            Props::p(Props::CHIMNEYPOT).c(Props::CLAYC).up(10, S, S, &arr![0., 0.27, 0.08, 0.23, 0.50, 0.18, 0.56, 0.23, 0.66, 0.23]).c(0x2c2624).up(10, S, S,
                &arr![0.655, 0.17, 0.665, 0.17]).solid(&arr![0.25, 0., 0.25, 0.75, 0.66, 0.75]);
            Props::p(Props::PENNANT).c(Props::DARK).up(7, S, S, &arr![-0.5, 0.055, 2.70, 0.032]).c(Props::GOLDEN).ball(S, 2.74, S, 0.07, 0.08);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::PENNANT].clone();
                for i in 0..6 {
                    let h: f64 = 0.34 * (1. - i as f64 / 6.5);
                    let z: f64 = 0.5 + (i as f64 * 1.1).sin() * 0.05;
                    q.c(0xffffff).d(1).box_(&arr![0.53 + i as f64 * 0.2, 2.28 - h, z - 0.012, 0.735 + i as f64 * 0.2, 2.28 + h, z + 0.012]);
                    q.c(0xffffff).d(2).box_(&arr![0.53 + i as f64 * 0.2, 2.28 - h * 0.28, z - 0.02, 0.735 + i as f64 * 0.2, 2.28 + h * 0.28, z + 0.02]);
                }
                q.solid(&arr![0.42, 0., 0.42, 0.58, 1., 0.58]);
            }
            // walls of logs and reeds: they look the same from every side, so a wall can run in any direction
            Props::p(Props::PALISADE).t(Blocks::X_BARK_PINE, 0xffffff).rod(9, S, 0., S, S, 1., S, 0.52, 0.52).solid(&arr![0., 0., 0., 1., 1., 1.]);
            Props::p(Props::PALISADE_TOP).t(Blocks::X_BARK_PINE, 0xffffff).rod(9, S, 0., S, S, 0.36, S, 0.52, 0.50).c(0xd8b07a).rod(9, S, 0.36, S, S, 1.02, S,
                0.50, 0.02).c(Props::DARK).up(9, S, S, &arr![0.10, 0.545, 0.22, 0.545]).solid(&arr![0., 0., 0., 1., 0.8, 1.]);
            Props::p(Props::REEDWALL).c(Props::STRAW);
            {
                let q: Ref<Prop> = Props::st().ALL[Props::REEDWALL].clone();
                for i in 0..9 {
                    let a: f64 = i as f64 * 0.698;
                    let b: f64 = if i == 8 { 0. } else { 0.30 };
                    q.c(if i % 3 == 0 { 0xd0a850 } else if i % 3 == 1 { 0xe4c470 } else { 0xc09a48 }).rod(5, 0.5 + a.cos() * b, 0., 0.5 + a.sin() * b, 0.5
                        + a.cos() * b * 1.15, 1.02 + r.next_double() * 0.16, 0.5 + a.sin() * b * 1.15, 0.17, 0.13);
                }
                q.c(Props::DARK).up(9, S, S, &arr![0.22, 0.49, 0.30, 0.49]).up(9, S, S, &arr![0.72, 0.50, 0.80, 0.50]).solid(&arr![0., 0., 0., 1., 1., 1.]);
            }
            Props::p(Props::WALL_LAMP).c(Props::IRON).box_(&arr![0.42, 0.55, 0., 0.58, 0.95, 0.05]).rod(5, 0.5, 0.88, 0.04, 0.5, 0.88, 0.42, 0.025,
                0.025).rod(5, 0.5, 0.62, 0.04, 0.5, 0.86, 0.30, 0.02, 0.02).box_(&arr![0.36, 0.72, 0.28, 0.64, 0.77, 0.56]).box_(&arr![0.36, 0.32, 0.28, 0.64,
                0.36, 0.56]).c(0xffce6e).g(1.).box_(&arr![0.40, 0.36, 0.32, 0.60, 0.72, 0.52]).solid(&Arr::<f64>::new(0));
        }
        {
            for i in arr![Den::PLAIN, Den::BRIGHT, Den::CLOTH, Den::MORE].iter() { Props::p(i).c(0x4a4a54).box_(&arr![0.2, 0., 0.2, 0.8, 0.6, 0.8]); }
        }
        {
            for h in Home::st().ALL.look() {
                Props::p(h.id).t(Blocks::X_P_OAK, if h.vale { 0xe8d0b0 } else { 0x8a7a88 }).box_(&Home::box_(h)).solid(&Home::solid(h));
            }
        }
        Fin::init(&st.TURNS, arr![1, 3, 2, 0]);
        Fin::init(&st.SOLIDS, Arr::<Arr<Arr<f32>>>::new(1024));
    }
    /// How high one sits on a thing, or 0 if nobody sits on it.
    pub fn seat(id: i32) -> f64 {
        if id == Props::CHAIR { 0.53 } else if id == Props::THRONE { 0.54 } else { Home::seat(id) }
    }
    pub fn p(id: i32) -> Ref<Prop> { Props::st().ALL.put(id, Prop::new()) }
    pub fn oak(p: &Ref<Prop>) -> Ref<Prop> { p.t(Blocks::X_P_OAK, 0xffffff) }
    // Shared by the placed station and its inventory mesh.
    pub fn workbench(q: &Ref<Prop>) {
        let iron: i32 = 0x43434a;
        let brass: i32 = 0xbb8544;
        let walnut: i32 = 0x794329;
        Props::oak(q).box_(&arr![0.012, 0.835, 0.012, 0.988, 0.947, 0.988]).legs(0.135, 0.115, 0.063, 0.02, 0.835).box_(&arr![0.09, 0.145, 0.117, 0.91, 0.205,
            0.883]);
        q.t(Blocks::X_P_PINE, 0xd4bfa9).box_(&arr![0.112, 0.635, 0.108, 0.888, 0.836, 0.892]);
        q.c(iron).legs(0.135, 0.115, 0.068, 0.002, 0.072).legs(0.135, 0.115, 0.067, 0.565, 0.61);
        for side in arr![-1, 1].iter() {
            let x: f64 = 0.5 + 0.401 * side as f64;
            let a: f64 = 0.5 + 0.451 * side as f64;
            let b: f64 = 0.5 + 0.424 * side as f64;
            q.t(Blocks::X_P_OAK, 0xeacda7).mid(x, 0.699, 0.5, 0.039, 0.118, 0.41);
            q.t(Blocks::X_BENCH_SIDE, 0xffffff).mid(0.5, 0.734, b, 0.294, 0.093, 0.045);
            q.c(iron).mid(0.5, 0.61, b, 0.376, 0.026, 0.039);
            for u in arr![0.135, 0.865].iter() {
                q.c(iron).mid(u, 0.903, 0.5 + 0.476 * side as f64, 0.036, 0.058, 0.016);
                q.c(brass).mid(u, 0.9, 0.5 + 0.494 * side as f64, 0.014, 0.014, 0.005);
            }
            // Mallet on one end, forged hammer on the other.
            q.c(walnut).rod(8, a, 0.276, 0.29, a, 0.705, 0.29, 0.032, 0.023);
            q.c(brass).mid(a, 0.307, 0.29, 0.033, 0.014, 0.033).mid(a, 0.611, 0.29, 0.037, 0.024, 0.036);
            q.c(if side < 0 { 0xaf7641 } else { iron }).mid(a, 0.706, 0.29, 0.043, 0.059, 0.111);
            q.c(if side < 0 { 0x614330 } else { Props::STEEL }).mid(a, 0.706, 0.179, 0.046, 0.062, 0.018);
            // Socket chisels held by a brass loop.
            for j in 0..2 {
                let z: f64 = 0.53 + j as f64 * 0.155;
                let y: f64 = 0.295 + j as f64 * 0.058;
                q.c(if j == 0 { 0xad532b } else { 0xb2682d }).rod(7, a, 0.593, z, a, 0.798 - j as f64 * 0.04, z, 0.027, 0.038);
                q.c(brass).mid(a, 0.59, z, 0.039, 0.026, 0.038);
                q.c(iron).mid(a, (0.572 + y) / 2., z, 0.016, (0.572 - y) / 2., 0.021);
                q.c(Props::STEEL).mid(a, y, z, 0.013, 0.043, 0.038 - j as f64 * 0.009);
            }
            q.c(iron).mid(0.5 + 0.425 * side as f64, 0.586, 0.51, 0.019, 0.027, 0.317);
            let u: f64 = if side < 0 { 0.33 } else { 0.67 };
            for j in arr![-1, 1].iter() {
                q.c(brass).mid(u + j as f64 * 0.052, 0.594, a, 0.017, 0.017, 0.038);
                q.c(iron).rod(6, u + j as f64 * 0.046, 0.626, a, u - j as f64 * 0.066, 0.269, a, 0.016, 0.02);
                q.c(Props::STEEL).rod(6, u + j as f64 * 0.046, 0.626, a, u + j as f64 * 0.016, 0.658, a, 0.016, 0.012);
            }
            q.c(brass).mid(u, 0.483, a, 0.026, 0.024, 0.023);
        }
        // Tied stock on the shelf.
        for j in 0..3 {
            q.t(Blocks::X_P_BIRCH, 0xe0c09c).mid(0.49, 0.226 + j as f64 * 0.043, 0.34, 0.34 - j as f64 * 0.038, 0.021, 0.094);
        }
        q.c(0x553627).mid(0.38, 0.271, 0.34, 0.017, 0.07, 0.1);
        // Plan, curled edge, weights, rule and pencil.
        q.c(0xefe3bb).box_(&arr![0.185, 0.947, 0.136, 0.827, 0.954, 0.829]);
        q.t(Blocks::X_BENCH_TOP, 0xffffff).box_(&arr![0.137, 0.954, 0.18, 0.791, 0.961, 0.86]);
        q.c(0xe4d5ae).rod(9, 0.158, 0.974, 0.176, 0.158, 0.974, 0.865, 0.024, 0.024);
        for z in arr![0.21, 0.83].iter() { q.c(brass).up(8, 0.76, z, &arr![0.961, 0.018, 0.976, 0.018]); }
        q.c(0xc18a41).box_(&arr![0.836, 0.948, 0.08, 0.907, 0.97, 0.735]);
        for j in 0..12 {
            q.c(0x503726).mid(0.848, 0.971, 0.113 + j as f64 * 0.052, if j % 3 == 0 { 0.013 } else { 0.007 }, 0.002, 0.003);
        }
        q.c(0x842a20).rod(6, 0.303, 0.966, 0.093, 0.656, 0.966, 0.107, 0.013, 0.013);
        q.c(Props::PALE).rod(6, 0.656, 0.966, 0.107, 0.69, 0.966, 0.108, 0.013, 0.002);
    }
    /// Hangs on something: stays where it is when the block below it goes, and needs no footing.
    pub fn hangs(id: i32) -> bool {
        id == Props::SIGN || id == Props::BANNER || id == Props::CHAIN || id == Props::WEB || id >= Props::SHUTTERS && id <= Props::CORBEL
            || id == Props::WALL_LAMP
    }
    /// How high the top of a table-like thing is, or 0.
    pub fn top(id: i32) -> f64 { if id == Props::TABLE || id == Props::MAPTABLE || id == Props::CRATE { 0.86 } else { 0. } }
    pub fn is(id: i32) -> bool { id >= Props::FIRST && id < 256 && !Props::st().ALL[id].is_null() }
    pub fn crop(id: i32) -> bool { id >= Props::WHEAT && id <= Props::CROPS }
    pub fn of(v: i32) -> Ref<Prop> {
        let id: i32 = v & 255;
        if id == Props::SIGN { Props::st().EMBLEM[v >> 10 & 15].clone() } else { Props::st().ALL[id].clone() }
    }
    /// The voxel of a furnishing that looks towards a side (0 -x, 1 +x, 2 -z, 3 +z) in one of the dyes; for signs the dye picks the emblem.
    pub fn at_3(id: i32, side: i32, dye: i32) -> i32 { id | (side & 3 | (dye & 15) << 2) << 8 }
    pub fn at(id: i32, side: i32) -> i32 { Props::at_3(id, side, 0) }
    pub fn side(v: i32) -> i32 { v >> 8 & 3 }
    pub fn color(q: &Ref<Part>, v: i32) -> i32 {
        if q.dye == 0 { return q.col; }
        let c: i32 = Props::st().DYE[v >> 10 & 15];
        if q.dye == 1 { c } else { Props::shade(c, 0.62) }
    }
    pub fn shade(c: i32, k: f64) -> i32 {
        (((c >> 16 & 255) as f64 * k) as i32) << 16 | (((c >> 8 & 255) as f64 * k) as i32) << 8 | ((c & 255) as f64 * k) as i32
    }
    /// The dye closest to a colour.
    pub fn dye(c: i32) -> i32 {
        let mut best: i32 = 0;
        let mut bd: f64 = 1e9;
        for i in 0..16 {
            let r: f64 = ((Props::st().DYE[i] >> 16 & 255) - (c >> 16 & 255)) as f64;
            let g: f64 = ((Props::st().DYE[i] >> 8 & 255) - (c >> 8 & 255)) as f64;
            let b: f64 = ((Props::st().DYE[i] & 255) - (c & 255)) as f64;
            let d: f64 = r * r * 0.8 + g * g * 1.3 + b * b * 0.7;
            if d < bd {
                bd = d;
                best = i;
            }
        }
        best
    }
    /// Turns a point of the cell from "looks to +z" to the given side.
    pub fn turns(side: i32) -> i32 { Props::st().TURNS[side] }
    pub fn turn(side: i32, p: &Arr<f64>, i: i32) {
        for t in (1..=Props::st().TURNS[side]).rev() {
            let x: f64 = p[i] - 0.5;
            let z: f64 = p[i + 2] - 0.5;
            p.set(i, 0.5 - z);
            p.set(i + 2, 0.5 + x);
        }
    }
    pub fn turn_dir(side: i32, p: &Arr<f64>, i: i32) {
        for t in (1..=Props::st().TURNS[side]).rev() {
            let x: f64 = p[i];
            let z: f64 = p[i + 2];
            p.set(i, -z);
            p.set(i + 2, x);
        }
    }
    /// Collision boxes, already turned.
    pub fn boxes(v: i32) -> Arr<Arr<f32>> {
        let k: i32 = (v & 255) << 2 | Props::side(v);
        let mut b: Arr<Arr<f32>> = Props::st().SOLIDS[k].clone();
        if !b.is_null() { return b; }
        let q: Ref<Prop> = Props::of(v);
        if q.is_null() || q.solid.peek().is_null() { return Blocks::st().NONE.clone(); }
        b = Arr::<Arr<f32>>::new(q.solid.peek().len());
        for i in 0..b.len() {
            let p: Arr<f64> = Arr::<f64>::new(6);
            for j in 0..6 { p.set(j, q.solid.peek()[i][j] as f64); }
            Props::turn(Props::side(v), &p, 0);
            Props::turn(Props::side(v), &p, 3);
            b.set(i, arr![min(p[0], p[3]) as f32, p[1] as f32, min(p[2], p[5]) as f32, max(p[0], p[3]) as f32, p[4] as f32, max(p[2], p[5]) as f32]);
        }
        Props::st().SOLIDS.put(k, b.clone())
    }
}

/// kind, then x0 y0 z0 x1 y1 z1 and two radii for rods; sides of a rod; texture layer, colour, glow; dye: 1 takes the block's dye, 2 a darker shade of it.
#[derive(Default)]
#[repr(C)]
pub struct Part {
    pub kind: i32,
    pub p: Arr<f64>,
    pub n: i32,
    pub tex: i32,
    pub col: i32,
    pub glow: f64,
    pub dye: i32,
}
impl rt::Obj for Part {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 351, name: "hp.Props$Part", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.p, to); }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.kind, &o.kind) && rt::Key::same(&self.p, &o.p) && rt::Key::same(&self.n, &o.n) && rt::Key::same(&self.tex, &o.tex)
            && rt::Key::same(&self.col, &o.col) && rt::Key::same(&self.glow, &o.glow) && rt::Key::same(&self.dye, &o.dye))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.kind)), rt::Key::hash(&self.p)),
            rt::Key::hash(&self.n)), rt::Key::hash(&self.tex)), rt::Key::hash(&self.col)), rt::Key::hash(&self.glow)), rt::Key::hash(&self.dye)))
    }
}
#[allow(dead_code)]
impl Part {
    pub fn new(kind: i32, p: &Arr<f64>, n: i32, tex: i32, col: i32, glow: f64, dye: i32) -> Ref<Part> { Ref::new(Part { kind, p: p.clone(), n, tex, col, glow,
        dye }) }
}

/// One kind of furnishing.
#[derive(Default)]
#[repr(C)]
pub struct Prop {
    pub parts: Fin<List<Ref<Part>>>,
    pub solid: Var<Arr<Arr<f32>>>,
    pub tex: Var<i32>,
    pub col: Var<i32>,
    pub dye: Var<i32>,
    pub glow: Var<f64>,
}
impl rt::Obj for Prop {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 352, name: "hp.Props$Prop", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.parts, to);
        rt::cycles::see(&self.solid, to);
    }
}
#[allow(dead_code)]
impl Prop {
    pub fn new() -> Ref<Prop> {
        let it = Ref::<Prop>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.parts, List::new());
        self.col.set(0xffffff);
    }
    pub fn c(&self, c: i32) -> Ref<Prop> {
        self.col.set(c);
        self.tex.set(0);
        self.glow.set(0.);
        self.dye.set(0);
        me(self)
    }
    pub fn t(&self, t: i32, c: i32) -> Ref<Prop> {
        self.col.set(c);
        self.tex.set(t);
        self.glow.set(0.);
        self.dye.set(0);
        me(self)
    }
    pub fn d(&self, k: i32) -> Ref<Prop> {
        self.dye.set(k);
        me(self)
    }
    pub fn g(&self, g: f64) -> Ref<Prop> {
        self.glow.set(g);
        me(self)
    }
    pub fn box_(&self, p: &Arr<f64>) -> Ref<Prop> {
        self.parts.add(Part::new(Props::BOX, p, 0, self.tex.get(), self.col.get(), self.glow.get(), self.dye.get()));
        me(self)
    }
    /// A box by its middle and half sizes.
    pub fn mid(&self, x: f64, y: f64, z: f64, a: f64, b: f64, c: f64) -> Ref<Prop> { self.box_(&arr![x - a, y - b, z - c, x + a, y + b, z + c]) }
    pub fn rod(&self, n: i32, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, r0: f64, r1: f64) -> Ref<Prop> {
        self.parts.add(Part::new(Props::ROD, &arr![x0, y0, z0, x1, y1, z1, r0, r1], n, self.tex.get(), self.col.get(), self.glow.get(), self.dye.get()));
        me(self)
    }
    pub fn up(&self, n: i32, x: f64, z: f64, yr: &Arr<f64>) -> Ref<Prop> {
        {
            let mut i: i32 = 0;
            while i + 3 < yr.len() {
                if yr[i + 2] > yr[i] { self.rod(n, x, yr[i], z, x, yr[i + 2], z, yr[i + 1], yr[i + 3]); }
                i += 2;
            }
        }
        me(self)
    }
    pub fn ball(&self, x: f64, y: f64, z: f64, r: f64, h: f64) -> Ref<Prop> {
        self.parts.add(Part::new(Props::BALL, &arr![x, y, z, r, h], 0, 0, self.col.get(), self.glow.get(), self.dye.get()));
        me(self)
    }
    pub fn gem(&self, x: f64, y: f64, z: f64, dx: f64, dy: f64, dz: f64, len: f64, r: f64) -> Ref<Prop> {
        self.parts.add(Part::new(Props::GEM, &arr![x, y, z, dx, dy, dz, len, r], 0, 0, self.col.get(), self.glow.get(), self.dye.get()));
        me(self)
    }
    /// Two or four copies of a leg-like box at both sides.
    pub fn legs(&self, a: f64, b: f64, r: f64, y0: f64, y1: f64) -> Ref<Prop> {
        for i in 0..4 {
            let x: f64 = if i < 2 { a } else { 1. - a };
            let z: f64 = if i % 2 == 0 { b } else { 1. - b };
            self.mid(x, (y0 + y1) / 2., z, r, (y1 - y0) / 2., r);
        }
        me(self)
    }
    pub fn solid(&self, b: &Arr<f64>) -> Ref<Prop> {
        self.solid.set(grid![f32; b.len() / 6, 6]);
        for i in 0..b.len() { self.solid.peek()[i / 6].set(i % 6, b[i] as f32); }
        me(self)
    }
    /// Copies all parts of another prop, smaller and moved.
    pub fn with(&self, o: &Ref<Prop>, x: f64, y: f64, z: f64, k: f64) -> Ref<Prop> {
        for q in o.parts.iter() {
            let p: Arr<f64> = q.p.copy();
            if q.kind == Props::BOX {
                for i in 0..6 {
                    p.set(i, (p[i] - (if i % 3 == 1 { 0. } else { 0.5 })) * k + (if i % 3 == 0 { x } else if i % 3 == 1 { y } else { z }));
                }
            } else {
                for i in 0..3 {
                    p.set(i, (p[i] - (if i == 1 { 0. } else { 0.5 })) * k + (if i == 0 { x } else if i == 1 { y } else { z }));
                }
                if q.kind == Props::ROD {
                    for i in 3..6 {
                        p.set(i, (p[i] - (if i == 4 { 0. } else { 0.5 })) * k + (if i == 3 { x } else if i == 4 { y } else { z }));
                    }
                    p.mul(6, k);
                    p.mul(7, k);
                } else if q.kind == Props::BALL {
                    p.mul(3, k);
                    p.mul(4, k);
                } else {
                    p.mul(6, k);
                    p.mul(7, k);
                }
            }
            self.parts.add(Part::new(q.kind, &p, q.n, q.tex, q.col, q.glow, q.dye));
        }
        me(self)
    }
}

