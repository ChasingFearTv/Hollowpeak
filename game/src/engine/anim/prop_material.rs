#[allow(unused_imports)]
use crate::prelude::*;

/// Surface families for unskinned imports, matched against Pictures.key names.
/// The authored paint still identifies decals, glowing areas and metal fittings.
/// IDs are consumed by surfaces.glsl. Keep the lower three bits in sync.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PropMaterial(pub i16);
#[derive(Default)]
pub struct PropMaterialData { pub names: Fin<Pattern>, }
rt::kinds!(PropMaterial, PropMaterialData, PropMaterialStatics, "engine.anim.PropMaterial", ["WEAVE", "UPHOLSTERY", "MASONRY", "ALLOY", "FORGED", "HIDE",
    "SMOOTH", "TIMBER"]);
/// What all of `PropMaterial` share.
#[derive(Default)]
pub struct PropMaterialStatics { pub all: rt::shared::Kinds<PropMaterial, PropMaterialData>, }
static PROP_MATERIAL_STATICS: rt::shared::Statics<PropMaterialStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl PropMaterial {
    pub const WEAVE: PropMaterial = PropMaterial(0);
    pub const UPHOLSTERY: PropMaterial = PropMaterial(1);
    pub const MASONRY: PropMaterial = PropMaterial(2);
    pub const ALLOY: PropMaterial = PropMaterial(3);
    pub const FORGED: PropMaterial = PropMaterial(4);
    pub const HIDE: PropMaterial = PropMaterial(5);
    pub const SMOOTH: PropMaterial = PropMaterial(6);
    pub const TIMBER: PropMaterial = PropMaterial(7);
    #[inline]
    pub fn st() -> &'static PropMaterialStatics { PROP_MATERIAL_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PropMaterialStatics) {
        st.all.make(8, PropMaterial);
        PropMaterial::WEAVE.construct(&s!(".*(banner|carpet|painting)|rug|pennant|cobweb|ashenrope|sacksofgrain|reedpartition|reedwall|haybale|mendingbasket|cathearthbasket|scarecrow|tailorsdummy"));
        PropMaterial::UPHOLSTERY.construct(&s!(".*bed|pilgrimcot|quiltedrocker|mourningsettee|willowloveseat|slipperbench|braidedfootstool|spindlewheel|loom|quiltladder|pinecradle|throne|pumpkinchair|shepherdsrest|echoseat"));
        PropMaterial::MASONRY.construct(&s!(".*(fountain|statue|kiln|reservoir)|masonsblock|tombstone|stonecoffin|wishingwell|chimneypot|claypantry|paintedvases|furnace|ossuaryurn|bonealtar|memoryarch|inglenookhearth|restingpool|grindstone|mossywashstand|beebath|pileofbones|enchanter|wellbeacon|heatbasin|rosehiprange|frostreliquary|mineralloom|shelfofclaydolls"));
        PropMaterial::ALLOY.construct(&s!(".*(lantern|lamp|crown|ring|helm|chain|sconce)|anvil|brazier|chainwinch|cauldron|villagebell|coppersoakingtub|vaultkey|vaultportcullis|weathervane|ironbars|ironcookstove|jailerscage|cinderchalice|cavechimes|cartographerscompass|gravebell|telescope|lamppost|spikes|cagedemberlamp|cryptmirror|saintreliquary"));
        PropMaterial::FORGED.construct(&s!("axe|battleaxe|pickaxe|shovel|staff|greatsword|sword|greathammer|halberd|duskfalchion|rapier|twindaggers|mace|pistol|rifle|scattergun|scythe|spear|wardensbuckler|censerflail|ashwoodwand"));
        PropMaterial::HIDE.construct(&s!("delverssatchel|mothgrimoire|emberhidedrum|mothwingconcertina|tannersframe"));
        PropMaterial::SMOOTH.construct(&s!("climbingivy|pottedshrub|candles|wakingdraught|shelfofpotions|teacupshelf|glowcapnursery"));
        PropMaterial::TIMBER.construct(&s!(".*"));
    }
    pub fn construct(self, pattern: &Str) { Fin::init(&self.names, Pattern::compile(pattern)); }
    pub fn of(key: &Str) -> PropMaterial {
        for family in PropMaterial::values().iter() {
            if family.names.matcher(key).matches() { return family; }
        }
        Ex::text(ExKind::Error, &cat!(key)).throw();
    }
    // Keep fine artwork and close-up tools at native resolution. Other models
    // need a smaller colour/trim mask because microdetail is shared at draw time.
    pub fn limit(self, key: &Str) -> i32 {
        if self == PropMaterial::FORGED || key.matches(&s!(".*(painting|banner|carpet)|rug|maptable|hangingsign|lectern|booknook|mothgrimoire|cottageclock|cartographerscompass|wardensbuckler|chest|bed|door")) { 1024 } else { 512 }
    }
    // The existing material byte carries family, tile size and metal-mask flag.
    // This does not change vertex stride, save IDs or instance batching.
    pub fn packed(self, key: &Str, size: i32, metal_mask: bool) -> i32 {
        // Planks on these tops run along local Z instead of X. Keep the side
        // projections vertical and rotate only the upper and lower surfaces.
        let lengthwise: bool = key.matches(&s!("barrel|chair|splitbackchair|.*bed|pilgrimcot|trough|boat"));
        trailing_zeros(size) - 3 << 5 | (if lengthwise { 16 } else { 0 }) | (if metal_mask { 8 } else { 0 }) | self.ordinal()
    }
}

