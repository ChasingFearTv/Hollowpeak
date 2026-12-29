package engine.anim;

import java.util.regex.Pattern;

/**
 * Surface families for unskinned imports, matched against Pictures.key names.
 * The authored paint still identifies decals, glowing areas and metal fittings.
 * IDs are consumed by surfaces.glsl. Keep the lower three bits in sync.
 */
enum PropMaterial {
    WEAVE(".*(banner|carpet|painting)|rug|pennant|cobweb|ashenrope|sacksofgrain|reedpartition|reedwall|haybale|mendingbasket|cathearthbasket|scarecrow|tailorsdummy"),
    UPHOLSTERY(".*bed|pilgrimcot|quiltedrocker|mourningsettee|willowloveseat|slipperbench|braidedfootstool|spindlewheel|loom|quiltladder|pinecradle|throne|pumpkinchair|shepherdsrest|echoseat"),
    MASONRY(".*(fountain|statue|kiln|reservoir)|masonsblock|tombstone|stonecoffin|wishingwell|chimneypot|claypantry|paintedvases|furnace|ossuaryurn|bonealtar|memoryarch|inglenookhearth|restingpool|grindstone|mossywashstand|beebath|pileofbones|enchanter|wellbeacon|heatbasin|rosehiprange|frostreliquary|mineralloom|shelfofclaydolls"),
    ALLOY(".*(lantern|lamp|crown|ring|helm|chain|sconce)|anvil|brazier|chainwinch|cauldron|villagebell|coppersoakingtub|vaultkey|vaultportcullis|weathervane|ironbars|ironcookstove|jailerscage|cinderchalice|cavechimes|cartographerscompass|gravebell|telescope|lamppost|spikes|cagedemberlamp|cryptmirror|saintreliquary"),
    FORGED("axe|battleaxe|pickaxe|shovel|staff|greatsword|sword|greathammer|halberd|duskfalchion|rapier|twindaggers|mace|pistol|rifle|scattergun|scythe|spear|wardensbuckler|censerflail|ashwoodwand"),
    HIDE("delverssatchel|mothgrimoire|emberhidedrum|mothwingconcertina|tannersframe"),
    SMOOTH("climbingivy|pottedshrub|candles|wakingdraught|shelfofpotions|teacupshelf|glowcapnursery"),
    TIMBER(".*");

    private final Pattern names;
    PropMaterial(String pattern) { names = Pattern.compile(pattern); }

    static PropMaterial of(String key) {
        for (var family : values()) if (family.names.matcher(key).matches()) return family;
        throw new AssertionError(key);
    }

    // Keep fine artwork and close-up tools at native resolution. Other models
    // need a smaller colour/trim mask because microdetail is shared at draw time.
    int limit(String key) {
        return this == FORGED || key.matches(".*(painting|banner|carpet)|rug|maptable|hangingsign|lectern|booknook|mothgrimoire|cottageclock|cartographerscompass|wardensbuckler|chest|bed|door")
            ? 1024 : 512;
    }

    // The existing material byte carries family, tile size and metal-mask flag.
    // This does not change vertex stride, save IDs or instance batching.
    int packed(String key, int size, boolean metalMask) {
        // Planks on these tops run along local Z instead of X. Keep the side
        // projections vertical and rotate only the upper and lower surfaces.
        boolean lengthwise = key.matches("barrel|chair|splitbackchair|.*bed|pilgrimcot|trough|boat");
        return (Integer.numberOfTrailingZeros(size) - 3) << 5
            | (lengthwise ? 16 : 0) | (metalMask ? 8 : 0) | ordinal();
    }
}
