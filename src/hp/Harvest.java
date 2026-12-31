package hp;

import static hp.Blocks.*;

import engine.gfx.Fx;
import java.util.*;

/** Breaking and placing single blocks, felling trees, flowing water and growing saplings. */
public final class Harvest {
    private final Game g;
    private final ArrayDeque<int[]> flow = new ArrayDeque<>(); private double flowT;
    /** Planted saplings: x, y, z, seconds left. */ public final ArrayList<double[]> saplings = new ArrayList<>();
    Harvest(Game g) { this.g = g; }

    public static int color(int id) { int[] m = MAT[id]; return m == null ? switch (id) { case FL_RED -> 0xffe04a3a; case FL_YELLOW -> 0xfff0c040; case FL_BLUE -> 0xff5a8ae0; case GLOWCAP, BIGGLOW -> 0xff60e8d8; case TORCH, LANTERN -> 0xffffb050; case DOOR, LADDER -> 0xffa87840; default -> 0xff6aa040; } : 0xff000000 | m[0] << 16 | m[1] << 8 | m[2]; }
    /** How a block sounds when it goes, and when it is put down. */ static String gone(int id) { int k = KIND[id], t = Items.toolFor(id); return k == K_PLANT || k == K_LEAF ? "dig_leaf" : id == GLASS || id >= LIB0 && Library.kind(id) == 'G' ? "break_glass" : t == 2 ? "break_wood" : t == 3 ? "dig_soil" : "break"; } static String laid(int id) { int k = KIND[id], t = Items.toolFor(id); return k == K_PLANT || k == K_LEAF ? "dig_leaf" : t == 2 ? "place_wood" : t == 3 ? "dig_soil" : "place"; }
    /** What it sounds like to walk on something. */
    static String stepSound(int id, boolean wet) {
        if (wet) return "step_water"; int k = KIND[id]; if (k == K_LEAF || k == K_PLANT) return "step_leaves"; if (id >= LIB0) switch (Library.kind(id)) { case 'G', 'I', 'X' -> { return "step_ice"; } case 'M' -> { return "step_metal"; } case 'T' -> { return "step_grass"; } default -> { } }
        return switch (id) { case GRASS, MOSS, THATCH, Props.HAY -> "step_grass"; case DIRT, TILTH -> "step_dirt"; case PATH -> "step_gravel"; case CLAY, CAPFLESH, STEMFLESH, COMB -> "step_mud"; case SAND -> "step_sand"; case SNOW -> "step_snow"; case ICE, GLASS -> "step_ice"; case WOOL, WOOL_RED, WOOL_BLUE, WOOL_GOLD, BED, Props.RUG -> "step_cloth"; case M_IRON, M_GOLD, M_COPPER, M_DIAMOND, HOARD -> "step_metal"; case AIR -> "step_grass"; default -> Items.toolFor(id) == 2 ? "step_wood" : Items.toolFor(id) == 3 ? "step_dirt" : "step_stone"; };
    }
    /** Something hits a block: a pick rings on rock, a fist only thuds, and ore answers with a clear note. */
    void strike(int id, Items.Tool t, double x, double y, double z) {
        int need = Items.toolFor(id); double p = .93 + g.rnd.nextDouble() * .14; boolean bare = t == null, pick = !bare && (t.type == Items.Type.PICK || t.type == Items.Type.HAMMER);
        if (bare && need == 1) { g.sound.at("fist_stone", x, y, z, .75, p); return; } if (bare && need == 2) { g.sound.at("fist_wood", x, y, z, .8, p); return; }
        String s = digSound(id); double hard = Items.hardness(id); if (need == 1) p *= Math.max(.86, 1.06 - hard * .035) * (!bare && t.type == Items.Type.HAMMER ? .8 : 1); g.sound.at(s, x, y, z, need == 1 && !pick ? .5 : .85, p); if (need != 1) return;
        if (g.rnd.nextInt(3) > 0) g.sound.at("chips", x, y, z, .30, .9 + g.rnd.nextDouble() * .3); if (id >= COAL && id <= AMBER && id != COAL || id >= NIGHTGLASS && id <= PESO_DEEP) g.sound.at("clink", x, y, z, .16, 1.25 + g.rnd.nextDouble() * .2); if (g.world.light(x, y + .5, z)[0] < .25) g.sound.at("mine_echo", x, y, z, .28, p);
    }
    static String digSound(int id) { int t = Items.toolFor(id), k = KIND[id]; return k == K_PLANT || k == K_LEAF ? "dig_leaf" : t == 3 ? "dig_soil" : t == 2 ? "dig_wood" : t == 0 ? "place" : metal(id) ? "dig_metal" : "dig_stone"; } /** Blocks that ring. */ private static boolean metal(int id) { String n = Items.DEF[id] == null ? "" : Items.DEF[id].name().toLowerCase(); return n.contains("anvil") || n.contains("iron") || n.contains("copper") || n.contains("gold") || n.contains("lantern"); }
    void chips(int x, int y, int z, int id, int n) { int c = color(id); for (int i = 0; i < n; i++) { double px = x + g.rnd.nextDouble(), py = y + g.rnd.nextDouble(), pz = z + g.rnd.nextDouble(); boolean leaf = KIND[id] == K_LEAF || KIND[id] == K_PLANT; g.fx.add(leaf ? Fx.LEAF : Fx.CHUNK, px, py, pz, (px - x - .5) * 3, 1 + g.rnd.nextDouble() * 2, (pz - z - .5) * 3, leaf ? .12 : .06 + g.rnd.nextDouble() * .07, .6 + g.rnd.nextDouble() * .6, shade(c), 0, leaf ? 3 : 12, leaf ? 2 : .5); } if (KIND[id] != K_PLANT) g.fx.burst(Fx.PUFF, 4, x + .5, y + .5, z + .5, .3, .8, .5, .5, c & 0xffffff | 0x60000000, 0, 0); }
    private int shade(int c) { double k = .8 + g.rnd.nextDouble() * .35; return 0xff000000 | (int) Math.min(255, (c >> 16 & 255) * k) << 16 | (int) Math.min(255, (c >> 8 & 255) * k) << 8 | (int) Math.min(255, (c & 255) * k); }

    /** Breaks a voxel the way a tool would. items is false when the tool is too weak to get anything out of it. */
    public void breakAt(int x, int y, int z, Items.Tool t, boolean items) {
        if (g.world.id(x, y, z) == CHEST && Fiend.trap(g, x, y, z)) return; if (g.delve.fast(x, y, z)) return;
        World w = g.world; int v = w.get(x, y, z), id = what(v); if (id == AIR || id == WATER || id == LAVA || id == BEDROCK) return;
        int luck = t != null && t.gem == 5 ? 1 : 0; twice = t != null && Growth.ore(id) > 0 && (v & PLACED) == 0 && g.rnd.nextDouble() < Charm.PROSPECT.part(t.charm(Charm.PROSPECT)); boolean smelt = t != null && t.gem == 2; w.begin();
        if (KIND[id] == K_TRUNK && id != CACTUS && (v & PLACED) == 0) fell(x, y, z, luck); else {
            if (Openings.storage(v)) g.spill(x,y,z);
            remove(x, y, z, v); if (items) give(v, x, y, z, luck, smelt); if (id == DOOR) { int o = (v >> 8 & 8) != 0 ? -1 : 1; if (w.id(x, y + o, z) == DOOR) remove(x, y + o, z, 0); }
            if (Home.as(id) == FURNACE) g.spillFurnace(x, y, z); if (id == CACTUS && w.id(x, y + 1, z) == CACTUS) breakAt(x, y + 1, z, t, items);
        }
        above(x, y, z); w.end(); g.sound.at(gone(id), x + .5, y + .5, z + .5, .8, .9 + g.rnd.nextDouble() * .2); chips(x, y, z, id, KIND[id] == K_PLANT ? 5 : 16);
    }
    private void above(int x, int y, int z) { int u = g.world.get(x, y + 1, z), id = u & 255, k = KIND[id]; if (k == K_PLANT && id != STALAC && id != GLOWFRUIT && id != PALMTOP || id == TORCH || id == LANTERN || Props.is(id) && !Props.hangs(id)) { remove(x, y + 1, z, u); give(u, x, y + 1, z, 0, false); above(x, y + 1, z); } }
    private boolean twice;
    private void give(int v, int x, int y, int z, int luck, boolean smelt) { if (g.creative) return; Perks cards = g.player.perks; if (cards.luckyStone(v)) g.drop(new Items.Stack(Items.PESO, 1 + g.rnd.nextInt(2)), x + .5, y + .5, z + .5, 0, 2.6, 0); for (int[] d : Items.drops(v, g.rnd, luck)) if (d[1] > 0) { int id = d[0]; d[1] += cards.more(v, id) * Math.max(1, (v & 255) == PESO_ORE || (v & 255) == PESO_DEEP ? d[1] : 1); if (smelt && Items.smelt(id) != 0 && id != SAND && id != CLAY && id != COBBLE) id = Items.smelt(id); g.drop(new Items.Stack(id, twice ? d[1] * 2 : d[1]), x + .5, y + .5, z + .5, g.rnd.nextGaussian() * .8, 2.2, g.rnd.nextGaussian() * .8); } }
    /** Clears a voxel and lets neighbouring water run in. */
    void remove(int x, int y, int z, int v) { g.world.set(x, y, z, AIR, smooth(v) ? -128 : 0); wake(x, y, z); }
    private void wake(int x, int y, int z) { World w = g.world; if (w.id(x, y + 1, z) == WATER) { flow.add(new int[]{x, y, z, 0}); return; } for (int[] d : SIDE) if (w.id(x + d[0], y, z + d[1]) == WATER) { flow.add(new int[]{x, y, z, 1}); return; } }
    static final int[][] SIDE = {{1, 0}, {-1, 0}, {0, 1}, {0, -1}};

    private void fell(int x, int y, int z, int luck) {
        World w = g.world; int id = w.id(x, y, z); HashSet<Long> seen = new HashSet<>(); ArrayDeque<int[]> q = new ArrayDeque<>(); ArrayList<int[]> trunk = new ArrayList<>(); q.add(new int[]{x, y, z}); seen.add(Game.key(x, y, z));
        while (!q.isEmpty() && trunk.size() < 700) { int[] c = q.poll(); trunk.add(c); for (int a = -1; a <= 1; a++) for (int b = -1; b <= 1; b++) for (int d = -1; d <= 1; d++) { int X = c[0] + a, Y = c[1] + b, Z = c[2] + d; if (Y < y || Math.hypot(X - x, Z - z) > 9) continue; int v = w.get(X, Y, Z); if ((v & 255) == id && (v & PLACED) == 0 && seen.add(Game.key(X, Y, Z))) q.add(new int[]{X, Y, Z}); } }
        ArrayDeque<int[]> l = new ArrayDeque<>(); for (int[] c : trunk) l.add(new int[]{c[0], c[1], c[2], 0}); ArrayList<int[]> leaves = new ArrayList<>();
        while (!l.isEmpty() && leaves.size() < 5000) { int[] c = l.poll(); if (c[3] >= 6) continue; for (int k = 0; k < 6; k++) { int X = c[0] + (k == 0 ? 1 : k == 1 ? -1 : 0), Y = c[1] + (k == 2 ? 1 : k == 3 ? -1 : 0), Z = c[2] + (k == 4 ? 1 : k == 5 ? -1 : 0), i = w.id(X, Y, Z); if (KIND[i] != K_LEAF && i != GLOWFRUIT && i != PALMTOP || !seen.add(Game.key(X, Y, Z))) continue; leaves.add(new int[]{X, Y, Z, i}); l.add(new int[]{X, Y, Z, c[3] + 1}); } }
        for (int[] c : trunk) { w.set(c[0], c[1], c[2], AIR, 0); if (g.rnd.nextInt(3) == 0) chips(c[0], c[1], c[2], id, 3); } double a = g.player.a.yaw(), dx = Math.sin(a), dz = Math.cos(a);
        for (int[] c : leaves) { w.set(c[0], c[1], c[2], AIR, 0); if (g.rnd.nextInt(1 + leaves.size() / 260) == 0) { double h = (c[1] - y) * .28; int col = shade(KIND[c[3]] == K_LEAF ? color(c[3]) : 0xff6aa040); for (int k = 0; k < 2; k++) g.fx.add(Fx.LEAF, c[0] + g.rnd.nextDouble(), c[1] + g.rnd.nextDouble(), c[2] + g.rnd.nextDouble(), dx * h + g.rnd.nextGaussian(), -.4 + g.rnd.nextGaussian() * .6, dz * h + g.rnd.nextGaussian(), .2, 1.8 + g.rnd.nextDouble() * 1.6, col, 0, 2.4, .8); } if (c[3] == GLOWFRUIT) g.drop(new Items.Stack(GLOWFRUIT, 1), c[0] + .5, c[1] + .5, c[2] + .5, 0, 0, 0); }
        if (!g.creative) { int item = Items.drops(id, g.rnd, 0)[0][0]; int logs = trunk.size() + (luck > 0 ? trunk.size() / 3 : 0); for (int i = 0; logs > 0; i++) { int n = Math.min(logs, 4); logs -= n; int[] c = trunk.get(Math.min(trunk.size() - 1, i * 4)); g.drop(new Items.Stack(item, n), c[0] + .5, c[1] + .5, c[2] + .5, dx * (1 + i * .6) + g.rnd.nextGaussian() * .4, 1, dz * (1 + i * .6) + g.rnd.nextGaussian() * .4); } if (!leaves.isEmpty()) { int fruit = leaves.get(0)[3]; if (fruit == L_OAK || fruit == L_CHERRY) g.drop(new Items.Stack(Items.APPLE, 1 + g.rnd.nextInt(3)), x + .5, y + 2, z + .5, g.rnd.nextGaussian(), 3, g.rnd.nextGaussian()); g.drop(new Items.Stack(SAPLING, 1 + g.rnd.nextInt(2)), x + .5, y + 1, z + .5, g.rnd.nextGaussian(), 3, g.rnd.nextGaussian()); g.drop(new Items.Stack(Items.STICK, 1 + g.rnd.nextInt(4)), x + .5, y + 1.5, z + .5, g.rnd.nextGaussian(), 3, g.rnd.nextGaussian()); } }
        if (trunk.size() > 2) { for (Mob m : g.mobs) if (m instanceof Fiend old && Math.hypot(m.m.x() - x, m.m.z() - z) < 30) old.felled(); g.sound.at("tree", x, y + 2, z, 1, .9 + g.rnd.nextDouble() * .2); g.later(.7, () -> g.sound.at("fall", x + dx * 3, y, z + dz * 3, 1, .9 + g.rnd.nextDouble() * .2)); g.goal("tree"); g.player.growth.gain(Growth.TREE); }
    }

    /** The collision panel changes sides immediately, before the visual swing finishes. */
    boolean door(int x, int y, int z) {
        World w = g.world;
        int v = w.get(x,y,z);
        if ((v & 255) != DOOR) return false;
        int otherY = y + ((v & 2048) == 0 ? 1 : -1);
        int other = w.get(x,otherY,z);
        boolean paired = (other & 255) == DOOR && ((v ^ other) & 2048) != 0;
        int bottom = paired ? Math.min(y,otherY) : y;
        int next = v ^ 1024;
        if (!clearPanel(x,bottom,z,paired ? 2 : 1,boxes(next)[0])) return false;

        boolean opening = (next & 1024) != 0;
        g.openings.change(g,x,bottom,z,opening);
        w.begin();
        w.set(x,y,z,next,0);
        if (paired) w.set(x,otherY,z,other ^ 1024,0);
        w.end();
        g.sound.at(opening ? "door_open" : "door", x+.5,y,z+.5,.8,.96+g.rnd.nextDouble()*.08);
        return true;
    }

    // Slide along the old panel, just far enough to clear the nearest face of the
    // new one. Never lift the actor into the lintel or push a crowd through a wall.
    private boolean clearPanel(int x, int y, int z, int height, float[] box) {
        double x0=x+box[0], x1=x+box[3], z0=z+box[2], z1=z+box[5];
        Actor occupant = null;
        for (int i=-1; i<g.mobs.size(); i++) {
            Actor a = i<0 ? g.player.a : g.mobs.get(i);
            var m = a.m;
            if (a.dead() || m.y()+m.h()<=y || m.y()>=y+height || m.x()+m.w()<=x0 || m.x()-m.w()>=x1 ||
                m.z()+m.w()<=z0 || m.z()-m.w()>=z1) continue;
            if (occupant!=null || a.sitting() || a instanceof Mob mob && mob.slumber()>0) return false;
            occupant = a;
        }
        if (occupant==null) return true;
        var m = occupant.m;
        double px=m.x(), pz=m.z(), gap=m.w()+.001;
        if (x1-x0 < z1-z0) px = px < (x0+x1)*.5 ? x0-gap : x1+gap;
        else pz = pz < (z0+z1)*.5 ? z0-gap : z1+gap;
        if (!m.free(px,m.y(),pz)) return false;
        for (int i=-1; i<g.mobs.size(); i++) {
            Actor a = i<0 ? g.player.a : g.mobs.get(i);
            if (a==occupant || a.dead() || a.y()+a.m.h()<=m.y() || a.y()>=m.y()+m.h()) continue;
            if (Math.hypot(px-a.x(),pz-a.z()) < m.w()+a.m.w()) return false;
        }
        m.x(px);
        m.z(pz);
        return true;
    }
    /** Places one voxel; the ground right below is levelled so nothing floats or sinks in. Returns false when the spot is taken. */
    public boolean place(int x, int y, int z, int v, boolean check) {
        World w = g.world; int old = w.get(x, y, z), k = KIND[old & 255]; if (y < 1 || y >= H - 1 || !(k == K_AIR || k == K_FLUID || k == K_PLANT || k == K_LEAF) || check && blocked(x, y, z, v)) return false; int id = what(v), below = w.get(x, y - 1, z); w.begin();
        if (KIND[id] == K_SMOOTH && (v & PLACED) == 0) w.set(x, y, z, v, 70); else { if (KIND[id] == K_CUBE || KIND[id] == K_SMOOTH) settle(x, y, z); below = w.get(x, y - 1, z); if (smooth(below)) w.set(x, y - 1, z, below, 60); w.set(x, y, z, v, smooth(below) ? -60 : 0); } w.end(); if (id == SAPLING) saplings.add(new double[]{x, y, z, 150 + g.rnd.nextInt(120)}); return true;
    }
    /** Closes the gap under a single block on uneven ground: soil comes up to meet it. */
    private void settle(int x, int y, int z) {
        if (CUBIC) return; World w = g.world; int under = w.get(x, y - 1, z); double h = Settle.surface(w, x, y, z); if (!smooth(under) && !(h > y - 1.25)) return;
        Set<Long> foot = Set.of(Settle.key(x, z)); ArrayList<int[]> l = new ArrayList<>(); if (!smooth(under)) Settle.column(w, x, z, y, y + Settle.LAP, l);
        for (var e : Settle.heights(w, foot, y, Settle.Reach.BLOCK).entrySet()) Settle.column(w, (int) (e.getKey() >> 32), e.getKey().intValue(), y, e.getValue(), l);
        for (int[] c : l) w.set(c[0], c[1], c[2], c[3], c[4]);
    }
    boolean blocked(int x, int y, int z, int v) { for (float[] b : smooth(v) ? FULLB : boxes(v)) { double x0 = x + b[0], y0 = y + b[1], z0 = z + b[2], x1 = x + b[3], y1 = y + b[4], z1 = z + b[5]; for (int i = -1; i < g.mobs.size(); i++) { Actor a = i < 0 ? g.player.a : g.mobs.get(i); if (a.dead()) continue; if (a.m.x() + a.m.w() > x0 && a.m.x() - a.m.w() < x1 && a.m.y() + a.m.h() > y0 + .02 && a.m.y() < y1 - .05 && a.m.z() + a.m.w() > z0 && a.m.z() - a.m.w() < z1) return true; } } return false; }
    private static final float[][] FULLB = {{0, 0, 0, 1, 1, 1}};

    void update(double dt) {
        flowT += dt; if (flowT > .16 && !flow.isEmpty()) { flowT = 0; World w = g.world; w.begin(); int n = flow.size(); for (int i = 0; i < n && i < 160; i++) { int[] c = flow.poll(); int o = w.id(c[0], c[1], c[2]); if (o != AIR && KIND[o] != K_PLANT) continue; w.set(c[0], c[1], c[2], WATER, 0); int b = w.id(c[0], c[1] - 1, c[2]); if (b == AIR || KIND[b] == K_PLANT) flow.add(new int[]{c[0], c[1] - 1, c[2], 0}); else if (c[3] < 6 && b != WATER) for (int[] d : SIDE) { int s = w.id(c[0] + d[0], c[1], c[2] + d[1]); if (s == AIR || KIND[s] == K_PLANT) flow.add(new int[]{c[0] + d[0], c[1], c[2] + d[1], c[3] + 1}); } } w.end(); }
        for (int i = saplings.size() - 1; i >= 0; i--) { double[] s = saplings.get(i); if (!g.world.ready(s[0], s[2])) continue; s[3] -= dt; int x = (int) s[0], y = (int) s[1], z = (int) s[2]; if (g.world.id(x, y, z) != SAPLING) { saplings.remove(i); continue; } if (s[3] > 0) continue; saplings.remove(i); grow(x, y, z); }
    }
    private void grow(int x, int y, int z) { Gen.Tree t = new Gen.Tree(); t.x = x; t.y = y - 1; t.z = z; t.seed = g.rnd.nextInt(1000000); int b = Math.max(0, g.world.biome(x, z)); t.t = switch (b) { case 1 -> "birch"; case 2 -> "autumn"; case 3 -> "cherry"; case 7, 8, 9 -> "pine"; default -> g.rnd.nextInt(3) == 0 ? "birch" : "oak"; }; World w = g.world; w.begin(); w.set(x, y, z, AIR, 0); Gen.growTree(t, (a, c, d, v) -> { int k = KIND[w.id(a, c, d)]; if (k == K_AIR || k == K_PLANT || k == K_LEAF && KIND[v & 255] == K_TRUNK) w.set(a, c, d, v, 0); }); w.end(); g.fx.burst(Fx.LEAF, 40, x + .5, y + 3, z + .5, 1.5, 2, .2, 1.6, 0xff6ab040, 0, 2); g.sound.at("dig_leaf", x, y + 2, z, 1, .7); }
}
