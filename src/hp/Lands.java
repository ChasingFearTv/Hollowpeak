package hp;

/** The kinds of world a player can choose. Each one bends climate, mountains, landmarks and weather; the seed decides everything else. Order matters: worlds are saved by number. */
public enum Lands {
    WILD("Random", "", "Every kind of land, a surprise each time.", 0x5fc8b8),
    GREEN("Greenreach", "Like Hyrule Field", "Wide rolling meadows, lone hills, old ruins, blue sky and far mountains.", 0x86c85a),
    NORTH("Frosthold", "Like Skyrim", "Cold rugged peaks, dark pine valleys, snow, long nights under grey skies.", 0x9cc4e8),
    CRYSTAL("Aetherwild", "Like Final Fantasy", "Floating islands everywhere, crystal spires, glowing groves, giant mountains.", 0xc08af0),
    RIVERS("Oldvale", "Like Baldur's Gate", "Ancient forests, river valleys, misty marshes and many villages.", 0xd8a850);
    public final String title, like, about; public final int color;
    /** Climate: middle and spread of temperature, moisture and variety. */ double t0 = 0, t1 = 1, h0 = 0, h1 = 1, v0 = 0, v1 = 1;
    /** How much of the land is mountain (added to the threshold), how tall, how strong the swells of the lowlands, trees. */ double ranges = 0, tall = 1, swell = 1, trees = 1;
    /** Share of cells with floating isles, extra crystal spires, ruins, ancient trees and villages (tries), springs. */ double isles = .46, spires = 0, ruins = .7, giants = .3, wet = 1; int villages = 14;
    /** Weather: clouds, haze and valley mist compared with normal. */ double cloud = 0, haze = 1, mist = 1;
    Lands(String t, String l, String a, int c) { title = t; like = l; about = a; color = c; }
    static {
        GREEN.t0 = .09; GREEN.t1 = .34; GREEN.h0 = -.10; GREEN.h1 = .50; GREEN.v0 = .08; GREEN.v1 = .85; GREEN.ranges = .06; GREEN.tall = .92; GREEN.swell = 1.05; GREEN.trees = .7; GREEN.isles = .34; GREEN.ruins = .95; GREEN.cloud = -.10; GREEN.haze = .8; GREEN.mist = .8;
        NORTH.t0 = -.50; NORTH.t1 = .42; NORTH.h0 = .06; NORTH.h1 = .75; NORTH.v0 = -.08; NORTH.v1 = .75; NORTH.ranges = -.13; NORTH.tall = 1.10; NORTH.swell = 1.35; NORTH.trees = 1.05; NORTH.isles = .10; NORTH.ruins = .9; NORTH.cloud = .14; NORTH.haze = 1.35; NORTH.mist = 1.3;
        CRYSTAL.t0 = .12; CRYSTAL.t1 = .62; CRYSTAL.h0 = .30; CRYSTAL.h1 = .62; CRYSTAL.v0 = .42; CRYSTAL.v1 = .70; CRYSTAL.ranges = -.05; CRYSTAL.tall = 1.18; CRYSTAL.swell = 1.2; CRYSTAL.isles = .82; CRYSTAL.spires = .65; CRYSTAL.giants = .5; CRYSTAL.cloud = -.02; CRYSTAL.haze = 1.1; CRYSTAL.mist = 1.2;
        RIVERS.t0 = .02; RIVERS.t1 = .42; RIVERS.h0 = .40; RIVERS.h1 = .48; RIVERS.v0 = 0; RIVERS.v1 = .95; RIVERS.ranges = .09; RIVERS.tall = .62; RIVERS.swell = .95; RIVERS.trees = 1.2; RIVERS.isles = .16; RIVERS.ruins = .85; RIVERS.giants = .75; RIVERS.wet = 1.35; RIVERS.villages = 34; RIVERS.cloud = .05; RIVERS.haze = 1.15; RIVERS.mist = 1.7;
    }
    public static Lands of(int i) { Lands[] v = values(); return i < 0 || i >= v.length ? WILD : v[i]; }
}
