#[allow(unused_imports)]
use crate::prelude::*;

/// Frozen terrain, density, map, climate and water fingerprints: Classic and Frontier from 1.0.4, Ecology from 1.0.5.
#[derive(Default)]
#[repr(C)]
pub struct LegacyTerrainCheck {}
impl rt::Obj for LegacyTerrainCheck {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 480, name: "hp.LegacyTerrainCheck", above: &[] };
}
/// What all of `LegacyTerrainCheck` share.
#[derive(Default)]
pub struct LegacyTerrainCheckStatics { pub EXPECTED: Fin<Arr<Str>>, }
static LEGACY_TERRAIN_CHECK_STATICS: rt::shared::Statics<LegacyTerrainCheckStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl LegacyTerrainCheck {
    #[inline]
    pub fn st() -> &'static LegacyTerrainCheckStatics { LEGACY_TERRAIN_CHECK_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static LegacyTerrainCheckStatics) {
        Fin::init(&st.EXPECTED, arr![s!("b0542d53 a752ea0a ae31175c 97d0eacd f089d4d2 7a292850"), s!("49a6d342 770f0164 b4e9958c 8bbbdfac a3084922 98bf6e44"),
            s!("fd96f1e1 b8a50f02 76af363d 2fa6c273 0711d4a4 8070e477"), s!("b1ad1566 e4f79414 01eb53e2 26e64858 15cd8100 78ee4cfc"),
            s!("16ccc8a1 30246457 bb20acbd fa8cddba 1172957f 608aa7c0"), s!("88227232 6249bb11 c30295e6 1b04e003 21f5ae61 a3c94f08"),
            s!("f47b1f2f a2b1e7d7 2d66cd5b 83c4222e aa0ae8fc 6317e03b"), s!("ab229a70 d6b40c55 ae35de4f 9ee882ff dd8c1173 34c2f630"),
            s!("dc653b59 bfbb1e6a c5d6a18f 40114b9c 930f52af f4f32807"), s!("b7e92fb0 e30ac92a 2d8c26e2 efe06dc1 6b8acaea ed9e642f"),
            s!("c8d97c1c 31dd11d7 1683d517 1613df13 1973ba16 6f25044a"), s!("0f5abe20 c3524cd1 baef32e4 132a6b7b 96b391ab c3084d4e"),
            s!("a46062c5 3eca7f83 47fe0c7e 679ed9be 0fc82d5c e9c538b6"), s!("6a83353d 186df6cb ce3fd958 9b6f20cb a11477de d30b080a"),
            s!("ce5a8f15 b08306dd a06f1b24 329e400d 35ff2a16 d072c301")]);
    }
    pub fn new() -> Ref<LegacyTerrainCheck> {
        let it = Ref::<LegacyTerrainCheck>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    // Ecology, as released in 1.0.5
    pub fn checksum(c: &Ref<Chunk>) -> i64 {
        let sum: Crc = Crc::new();
        for s in c.t().iter() {
            sum.update_one(s as i32 & 255);
            sum.update_one((s as i32 as u32 >> 8) as i32);
        }
        sum.update(&c.d());
        sum.update(&c.bio);
        sum.update(&c.tint);
        sum.update(&c.map);
        for s in c.level.iter() {
            sum.update_one(s as i32 & 255);
            sum.update_one((s as i32 as u32 >> 8) as i32);
        }
        sum.update(&c.flow_x);
        sum.update(&c.flow_z);
        sum.update(&c.foam);
        sum.get_value()
    }
    pub fn main(args: &Arr<Str>) {
        let mut row: i32 = 0;
        for made in arr![gen_::Generation::CLASSIC, gen_::Generation::FRONTIER, gen_::Generation::ECOLOGY].iter() {
            for preset in Lands::values().iter() {
                let seed: i32 = 1337 - 911 * preset.ordinal();
                let s: Ref<gen_::Shared> = gen_::Shared::new_3(seed, preset, made);
                let g: Ref<Gen> = Gen::new(&s);
                let result: Text = Text::new();
                for point in arr![arr![-1, -1], arr![0, -1], arr![-1, 0], arr![0, 0], arr![-92, 148], arr![107, -69]].iter() {
                    let c: Ref<Chunk> = Chunk::new(point[0], point[1]);
                    g.generate(&c);
                    if !result.is_empty() { result.append(&s!(" ")); }
                    result.append(&say!(&s!("%08x"), LegacyTerrainCheck::checksum(&c)));
                }
                if !result.to_str().equals(&LegacyTerrainCheck::st().EXPECTED[rt::num::inc(&mut row)].clone()) { Ex::text(ExKind::Error, &cat!(cat!(s.generation.get(), " ", preset, " ", result))).throw(); }
            }
        }
        println!("{}", &s!("90 chunks of the three released generators matched 1.0.4 and 1.0.5"));
    }
}

