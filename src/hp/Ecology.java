package hp;

import static hp.Blocks.*;
import static hp.Noise.*;

/** Sampling rules for new worlds. Climate IDs remain owned by Gen, including the five overlays.
 * Species in a guild have a 60/26/14 split before local shelter and moisture are considered. */
final class Ecology {
    record Profile(String dominant, String companion, String rare, int stone,
                   int sunny, int margin, int shade, double cover, double mist) {
        String pick(double r) { return r < .60 ? dominant : r < .86 ? companion : rare; }
    }

    private static final Profile[] HABITATS = {
        new Profile("oak","birch","oak",STONE,FL_WHITE,FL_YELLOW,TALLGRASS,.18,.37),
        new Profile("oak","birch","oak",STONE,TALLGRASS,FERN,MUSHROOM,.23,.78),
        new Profile("autumn","autumn","birch",STONE,FL_YELLOW,FL_RED,MUSHROOM,.19,.49),
        new Profile("cherry","cherry","birch",STONE,FL_WHITE,FL_RED,FERN,.24,.56),
        new Profile("cactus","cactus","acacia",REDROCK,DEADBUSH,DEADBUSH,DEADBUSH,.025,.04),
        new Profile("acacia","acacia","acacia",STONE,TALLGRASS,FL_YELLOW,DEADBUSH,.25,.19),
        new Profile("joak","jungle","giant",STONE,TALLGRASS,FERN,FERN,.34,1.06),
        new Profile("pine","pine","pine",SLATE,HEATHER,DEADBUSH,HEATHER,.026,.42),
        new Profile("pine","pine","birch",SLATE,TALLGRASS,FERN,MUSHROOM,.16,.73),
        // Peaks, coast, deep hollow, caverns, sky isle
        new Profile("pine","pine","pine",SLATE,HEATHER,FL_WHITE,FERN,.048,.32),
        new Profile("palm","palm","palm",STONE,TALLGRASS,FL_WHITE,FERN,.11,.53),
        new Profile(null,null,null,SLATE,FERN,GLOWCAP,BIGGLOW,.08,1.2),
        new Profile(null,null,null,STONE,STALAG,STALAC,GLOWCAP,.04,.63),
        new Profile("birch","oak","cherry",STONE,FL_WHITE,FL_BLUE,MOONBLOOM,.19,.26),
        new Profile("willow","willow","birch",STONE,TALLGRASS,REED,FERN,.31,1.56),
        new Profile("pine","pine","pine",SLATE,HEATHER,HEATHER,TALLGRASS,.32,.84),
        new Profile("joak","giant","oak",STONE,FERN,FERN,MOONBLOOM,.25,1.03),
        new Profile("cactus","acacia","cactus",REDROCK,DEADBUSH,DEADBUSH,DEADBUSH,.042,.08),
        new Profile("shroom","shroom","birch",STONE,MOONBLOOM,GLOWCAP,MUSHROOM,.26,1.08),
        new Profile("birch","oak","cherry",STONE,FL_YELLOW,FL_WHITE,FL_BLUE,.35,.33),
        // Frontier, in persistent ID order
        new Profile("birch","oak","oak",STONE,TALLGRASS,FERN,MUSHROOM,.18,.6),
        new Profile("oak","pine","oak",SLATE,HEATHER,HEATHER,GLOWCAP,.19,1.23),
        new Profile("cherry","birch","oak",STONE,FL_WHITE,FL_YELLOW,FL_RED,.36,.44),
        new Profile("oak","birch","pine",STONE,TALLGRASS,TALLGRASS,FL_WHITE,.23,.48),
        new Profile("willow","joak","birch",SLATE,FERN,MOONBLOOM,GLOWCAP,.23,1.19),
        new Profile("acacia","cactus","acacia",REDROCK,DEADBUSH,DEADBUSH,DEADBUSH,.046,.13),
        new Profile("birch","willow","cherry",STONE,MOONBLOOM,FL_BLUE,GLOWCAP,.21,.98),
        new Profile("oak","joak","giant",STONE,FERN,HEATHER,BERRY,.34,.95),
        new Profile("birch","acacia","birch",STONE,FL_WHITE,FL_WHITE,FL_YELLOW,.15,.32),
        new Profile("pine","pine","pine",SLATE,HEATHER,FL_WHITE,HEATHER,.05,.62),
        new Profile("acacia","cactus","acacia",STONE,FL_YELLOW,DEADBUSH,TALLGRASS,.122,.21)
    };
    static Profile of(int id) { return HABITATS[id]; }

    // Reuse Gen's continuous regional pigment and forest fields. Never call column() from land().
    static void climate(Gen.Col o,double field,double pigment,double localTrees,double blendedTrees) {
        o.bank=0;
        o.patch = pigment * 9;
        o.exposure = clamp(.18 + .46*o.mm + (o.h-SEA-25)/230 + .32*field - .19*o.Hu,0,1);
        o.habitat = of(o.mm>.32 ? 9 : o.surfaceBio);
        o.moisture = clamp(.37+.61*o.Hu-.19*o.T-.32*o.exposure+.22*o.patch,0,1);
        double grove = ss(-.43,.34,field+.21*o.patch);
        o.tree = clamp((.62*localTrees+.38*blendedTrees)*(.055+1.58*grove)
                      * (1-.72*o.exposure),0,.97);
        if(o.mm>.25) o.tree=lerp(o.tree,.28*grove*(1-o.exposure),ss(.25,.45,o.mm));
        o.tree *= 1-ss(SEA+86+35*o.T,SEA+158+35*o.T,o.h);
    }

    /** Post-hydrology only. A nearby deeply incised river does not irrigate the cliff above it. */
    static void banks(Gen.Col o) {
        double fresh = o.near>0 ? (1-ss(0,12,o.edge))*(1-ss(1,8,o.h-o.near)) : 0;
        double sea = o.land<.98 ? 1-ss(SEA,SEA+4,o.h) : 0;
        o.bank = Math.max(fresh,sea);
        o.moisture = lerp(o.moisture,1,o.bank);
        if(sea>.4 && o.mm<.2) {
            o.habitat=of(10);
            o.tree=o.T>.24 ? .145*sea : 0;
        } else if(fresh>0 && o.T>-.4) o.tree=lerp(o.tree,.18,fresh*.7);
        if(o.wl>=0 || o.edge<1.6 || o.h<SEA+1.1 || o.scar>.5) o.tree=0;
    }

    static String species(Gen.Col o,double r) {
        int b=o.surfaceBio;
        if(o.mm>.32) return "pine";
        if(o.T>.25 && o.bank>.37 && (o.habitat==of(10)||b==4||b==30||b==6)) return "palm";
        if(o.bank>.42 && o.T>-.28 && o.T<.46 && r<.55) return "willow";
        if(b==8 && o.T<-.53 || b==23 && o.exposure>.38) return "pine";
        if((b==24||b==26) && o.moisture<.64) return r>.65 ? "joak" : "birch";
        if(b==6 && r>.90) return "jungle";
        if(b==27 && r>.89) return "oak";
        return o.habitat.pick(r);
    }

    static int leaf(String species) {
        return switch(species) {
            case "pine" -> L_PINE;
            case "birch" -> L_BIRCH;
            case "autumn" -> L_AUTUMN;
            case "cherry" -> L_CHERRY;
            case "jungle","joak","palm" -> L_JUNGLE;
            case "acacia","cactus" -> L_ACACIA;
            case "willow" -> L_WILLOW;
            case "giant" -> L_ELDER;
            default -> L_OAK;
        };
    }

    static double snow(Gen.Col o,double y,double grain) {
        if(o.scar>.5 || y<SEA+1 || o.wl>=0) return 0;
        // Altitude snowline, then cold climate benches and scoured gaps between drifts.
        double high=ss(SEA+146+o.T*60,SEA+193+o.T*60,y-grain*10);
        // Glassroot and Gloam are cool, wet lowlands. Their moisture feeds moss,
        // not the permanent firn reserved for the cold steppe and high country.
        double winter=ss(.52,.79,-o.T+.04*o.moisture);
        if(o.surfaceBio==24 || o.surfaceBio==21) winter*=.16;
        if(o.surfaceBio==29 || o.surfaceBio==7) winter=Math.max(.81,winter);
        if(o.surfaceBio==8) winter=Math.max(.35,winter*.73);
        return Math.max(high,clamp(winter+.26*grain+.21*o.patch-.26*o.exposure,0,1));
    }

    static int surface(Gen.Col o,double ny,double y,double grain) {
        int bio=o.surfaceBio;
        double fleck=grain+.48*o.patch;
        int rock=o.habitat.stone;
        if(o.scar>.5) return grain>.1 ? SLATE : STONE;
        if(ny<.53+.07*grain) {
            if(ny>.43 && snow(o,y,grain)>.84) return SNOW;
            if(o.mm>.28) return fleck>.01 ? SLATE : STONE;
            if(rock==REDROCK && fleck<-.28) return bio==25 ? SLATE : CLAY;
            return rock;
        }
        if(o.edge<1.25 || o.wl>=0) {
            if(o.foam>.26 || o.fx*o.fx+o.fz*o.fz>1.5 || o.mm>.26) return rock;
            return fleck+(o.moisture-.6)*.6>.31 ? CLAY : SAND;
        }
        if(y<SEA-.45) return bio==Gen.MARSH ? fleck>.0 ? CLAY : DIRT : fleck>.43 ? CLAY : SAND;
        if(o.land<.98 && y<SEA+1.7) return ny<.76 ? STONE : SAND;
        if(snow(o,y,grain)>.52) return SNOW;
        if(o.mm>.38 && ny<.78+.15*o.exposure) return fleck<0 ? STONE : SLATE;
        if(o.bank>.49 && o.moisture>.7 && fleck>.18) return bio==Gen.MARSH ? CLAY : MOSS;
        return switch(bio) {
            case 4 -> o.bank>.42 ? GRASS : fleck<-.58 ? REDROCK : SAND;
            case 6,16,18,20,27 -> fleck+.46*o.moisture>.47 ? MOSS : GRASS;
            case 7,29 -> fleck<-.26 ? SLATE : GRASS;
            case 14 -> fleck>.42 ? CLAY : fleck<-.26 ? MOSS : GRASS;
            case 15,21 -> fleck>.48 ? SLATE : GRASS;
            case 17 -> fleck>.08 ? REDROCK : fleck>-.32 ? SAND : GRASS;
            case 24 -> fleck<-.48 ? SLATE : fleck>.15 ? MOSS : GRASS;
            case 25 -> fleck<-.44 ? SLATE : fleck<-.16 ? GRASS : REDROCK;
            case 26 -> fleck>.4 ? MOSS : GRASS;
            case 28 -> fleck>.52 ? STONE : fleck>.32 ? SAND : GRASS;
            case 30 -> o.bank>.32 || fleck<.04 ? GRASS : SAND;
            default -> GRASS;
        };
    }

    /** Regolith follows the slope, deeper beds follow a dipping world-space horizon. */
    static int layer(Gen.Col o,int top,int y,int depth,double dip) {
        double soil=clamp(2.6+1.6*o.moisture+o.patch-2*o.s-o.exposure,0,4);
        if(depth<=soil) {
            if(top==GRASS || top==MOSS) return o.bank>.66 && depth>=2 ? CLAY : DIRT;
            if(top==SNOW) return depth==1 && o.s<.36 ? SNOW : DIRT;
            if(top==SAND || top==CLAY) return top;
        }
        int seam=Math.floorMod((int)Math.floor(y+dip*7+o.patch*2),13);
        if(o.surfaceBio==17) return seam<2 ? CLAY : seam==6 ? SAND : REDROCK;
        if(o.surfaceBio==25) return seam<4 ? SLATE : REDROCK;
        if(o.habitat.stone==SLATE || o.mm>.24) return seam<5 ? STONE : SLATE;
        return o.habitat.stone;
    }

    static int ground(Gen.Col o,int soil,double shade,double colony,double roll,double variety,boolean sky) {
        Profile p=sky ? of(13) : o.habitat;
        if(soil!=GRASS && soil!=MOSS && soil!=CLAY && soil!=SAND && soil!=REDROCK) return AIR;
        boolean damp=!sky && o.bank>.53 && o.foam<.1 && o.T>-.27;
        if(damp && roll<.18+.18*colony) return REED;
        if(soil==CLAY && !damp || soil==REDROCK || soil==SAND)
            return !damp && o.moisture<.55 && roll<p.cover*.42 ? DEADBUSH : AIR;
        double abundance=p.cover*clamp(1+colony*1.5,.16,2);
        if(roll>abundance) return AIR;
        if(shade>.62 && !sky) {
            if(p.shade==BERRY && variety>.055) return FERN;
            if(p.shade==MUSHROOM && variety>.24) return FERN;
            if(p.shade==MOONBLOOM && variety>.14) return FERN;
            return p.shade;
        }
        if(!sky && o.moisture>.45 && shade>.14 && shade<.52 && variety<.032) return BERRY;
        if(p.margin==REED && !damp) return shade>.3 ? FERN : TALLGRASS;
        if(sky && variety<.11) return MOONBLOOM;
        if(shade>.32 || variety<.25+.3*colony) return p.margin;
        if(variety>.83 && soil==GRASS && p.sunny!=DEADBUSH) return TALLGRASS;
        return p.sunny;
    }

    static void cavern(short[] blocks,int i,int y,boolean hollow,Noise n,int x,int z) {
        boolean floor=blocks[i+1]==AIR && blocks[i+2]==AIR;
        boolean roof=blocks[i-1]==AIR && blocks[i-2]==AIR;
        if(!floor && !roof) return;
        Profile p=of(hollow ? 11 : 12);
        double drip=n.n2(x*.066+81,z*.066-23);
        if(floor) {
            double roll=n.hash(x*3+y,z,51);
            if(hollow && drip>.18 && roll<.021 && blocks[i+3]==AIR && blocks[i+4]==AIR && blocks[i+5]==AIR)
                blocks[i+1]=(short)p.shade;
            else if(roll<p.cover*(drip>.03?1.8:.12)) blocks[i+1]=(short)(hollow ? p.margin : p.shade);
            else if(roll>.94 && drip>.16) blocks[i+1]=(short)p.sunny;
        }
        if(roof && drip>.19 && n.hash(x,z*3+y,52)<.095) blocks[i-1]=(short)of(12).margin;
    }
}
