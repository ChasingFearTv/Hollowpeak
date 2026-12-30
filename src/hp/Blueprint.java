package hp;
import static hp.Blocks.*;
import java.util.*;

/** A ready-made building. Used by villages in the world generator and by the player's quick-build menu. */
public final class Blueprint {
    public final String name; public final ArrayList<int[]> cells = new ArrayList<>(); // x, y, z, voxel (AIR = clear)
    /** Where each cell is in the list: a plain table that is only filled when somebody asks. */ private int[] ks = new int[0], vs; private int mapped;
    private int find(int k) {
        while (mapped < cells.size()) { if (mapped * 2 >= ks.length) { int[] ok = ks, ov = vs; ks = new int[Math.max(256, ok.length * 2)]; vs = new int[ks.length]; for (int i = 0; i < ok.length; i++) if (ok[i] != 0) { int h = slot(ok[i]); ks[h] = ok[i]; vs[h] = ov[i]; } } int[] c = cells.get(mapped); int q = key(c[0], c[1], c[2]) + 1, h = slot(q); ks[h] = q; vs[h] = mapped++; }
        if (ks.length == 0) return -1; int h = slot(k + 1); return ks[h] == 0 ? -1 : vs[h];
    }
    private int slot(int q) { int m = ks.length - 1, h = q * 0x9E3779B9; h = (h ^ h >>> 15) & m; while (ks[h] != 0 && ks[h] != q) h = h + 1 & m; return h; }
    public Blueprint(String n) { name = n; }

    static int key(int x, int y, int z) { return (x + 128) | (y + 128) << 8 | (z + 128) << 16; }
    Blueprint set(int x, int y, int z, int v) { int i = find(key(x, y, z)); if (i >= 0) cells.get(i)[3] = v; else cells.add(new int[]{x, y, z, v}); return this; }
    boolean has(int x, int y, int z) { return find(key(x, y, z)) >= 0; }
    int get(int x, int y, int z) { int i = find(key(x, y, z)); return i < 0 ? 0 : cells.get(i)[3]; }
    Blueprint fill(int x0, int y0, int z0, int x1, int y1, int z1, int v) { for (int y = y0; y <= y1; y++) for (int z = z0; z <= z1; z++) for (int x = x0; x <= x1; x++) set(x, y, z, v); return this; }
    static int sh(int id, int shape) { return id >= LIB0 && id < IDS ? form(id, shape) : lib(id) ? form(what(id), shape) : id | shape << 8 | (id < 30 ? PLACED : 0); }

    private static final int[] RD = {2, 3, 1, 0}, RS_ = {2, 3, 1, 0};
    /** Rotates a voxel's facing by quarter turns; matches the (x, z) -> (-z, x) turn used for positions. */
    public static int rotV(int v, int turns) {
        if (lib(v)) { int s = shape(v); if (s < S_STAIR) return v; if (s == S_PANEL_X || s == S_PANEL_Z) return form(what(v), (turns & 1) == 0 ? s : s == S_PANEL_X ? S_PANEL_Z : S_PANEL_X); for (int t = 0; t < (turns & 3); t++) s = S_STAIR + RD[s - S_STAIR]; return form(what(v), s); } int id = v & 255, s = v >> 8 & 127, hi = v & PLACED;
        for (int t = 0; t < (turns & 3); t++) {
            if (id == DOOR || id == LADDER || Props.is(id)) s = s & ~3 | RS_[s & 3]; else if (s >= S_CORNER && s < S_COUNT) s = s < S_VALLEY ? S_CORNER + (s - S_CORNER + 1 & 3) : S_VALLEY + (s - S_VALLEY + 1 & 3);
            else if (s >= S_STAIR && s < S_STAIR + 4) s = S_STAIR + RD[s - S_STAIR]; else if (s >= S_SLOPE && s < S_SLOPE + 4) s = S_SLOPE + RD[s - S_SLOPE];
            else if (s >= S_STAIR_TOP && s < S_STAIR_TOP + 4) s = S_STAIR_TOP + RD[s - S_STAIR_TOP]; else if (s == S_PANEL_X) s = S_PANEL_Z; else if (s == S_PANEL_Z) s = S_PANEL_X; else s = Shapes.turned(s);
        }
        return id | s << 8 | hi;
    }
    public Blueprint rotated(int turns) {
        Blueprint b = new Blueprint(name);
        for (int[] c : cells) { int x = c[0], z = c[2]; for (int t = 0; t < (turns & 3); t++) { int n = -z; z = x; x = n; } b.cells.add(new int[]{x, c[1], z, rotV(c[3], turns)}); }
        return b;
    }

    // ---- designs. The origin is the ground cell in front of the door; buildings extend towards -z.
    /** A roof that rises from all four sides. swept lets the corners of the eaves turn up, as in the east. */
    static void hip(Blueprint b, int x0, int x1, int z0, int z1, int y, int roof, boolean swept) {
        int a0 = x0 - 1, a1 = x1 + 1, c0 = z0 - 1, c1 = z1 + 1;
        for (int k = 0; ; k++, a0++, a1--, c0++, c1--) {
            int yy = y + k; if (a0 > a1 || c0 > c1) break; if (a0 == a1 || c0 == c1) { for (int z = c0; z <= c1; z++) for (int x = a0; x <= a1; x++) b.set(x, yy, z, sh(roof, S_SLAB)); break; }
            for (int x = a0 + 1; x < a1; x++) { b.set(x, yy, c0, sh(roof, S_SLOPE + 2)); b.set(x, yy, c1, sh(roof, S_SLOPE + 3)); } for (int z = c0 + 1; z < c1; z++) { b.set(a0, yy, z, sh(roof, S_SLOPE)); b.set(a1, yy, z, sh(roof, S_SLOPE + 1)); }
            b.set(a0, yy, c0, sh(roof, S_CORNER)); b.set(a1, yy, c0, sh(roof, S_CORNER + 1)); b.set(a1, yy, c1, sh(roof, S_CORNER + 2)); b.set(a0, yy, c1, sh(roof, S_CORNER + 3));
            if (swept && k == 0) { b.set(a0 - 1, yy, c0 - 1, sh(roof, S_SLAB)); b.set(a1 + 1, yy, c0 - 1, sh(roof, S_SLAB)); b.set(a1 + 1, yy, c1 + 1, sh(roof, S_SLAB)); b.set(a0 - 1, yy, c1 + 1, sh(roof, S_SLAB)); }
            for (int z = c0 + 1; z < c1; z++) for (int x = a0 + 1; x < a1; x++) if (k > 0 && b.get(x, yy, z) == 0) b.set(x, yy, z, AIR);
        }
    }
    static void gable(Blueprint b, int x0, int x1, int z0, int z1, int y, int roof, int wall) { // ridge runs along x; z span must be odd
        int half = (z1 - z0) / 2;
        for (int k = -1; k <= half; k++) {
            int yy = y + k;
            for (int x = x0 - 1; x <= x1 + 1; x++) {
                if (k == half) { b.set(x, yy, z0 + half, sh(roof, S_SLAB)); if (yy > y) b.set(x, yy - 1, z0 + half, k > 0 && (x < x0 || x > x1) ? AIR : b.get(x, yy - 1, z0 + half)); }
                else { b.set(x, yy, z0 + k, sh(roof, S_SLOPE + 2)); b.set(x, yy, z1 - k, sh(roof, S_SLOPE + 3)); }
            }
            if (k >= 0) for (int z = z0 + k + 1; z <= z1 - k - 1; z++) { b.set(x0, yy, z, wall); b.set(x1, yy, z, wall); for (int x = x0 + 1; x < x1; x++) b.set(x, yy, z, AIR); }
        }
    }
    static void walls(Blueprint b, int x0, int x1, int z0, int z1, int y0, int y1, int post, int base, int wall) {
        for (int y = y0; y <= y1; y++) for (int z = z0; z <= z1; z++) for (int x = x0; x <= x1; x++) {
            boolean ex = x == x0 || x == x1, ez = z == z0 || z == z1; if (ex && ez) b.set(x, y, z, post); else if (ex || ez) b.set(x, y, z, y == y0 && base != 0 ? base : wall); else b.set(x, y, z, AIR);
        }
    }
    static void door(Blueprint b, int x, int y, int z, int side) { b.set(x, y, z, DOOR | side << 8); b.set(x, y + 1, z, DOOR | (side | 8) << 8); }

    public static Blueprint cottage(int roof, int post, int wall) {
        Blueprint b = new Blueprint("Cottage"); int x0 = -3, x1 = 3, z0 = -7, z1 = -1;
        b.fill(x0, -1, z0, x1, -1, z1, COBBLE); b.fill(x0 + 1, -1, z0 + 1, x1 - 1, -1, z1 - 1, P_OAK);
        walls(b, x0, x1, z0, z1, 0, 2, post, COBBLE, wall); b.fill(-1, 0, 0, 1, 3, 1, AIR);
        gable(b, x0, x1, z0, z1, 3, roof, wall);
        door(b, 0, 0, z1, 3); b.set(0, -1, 0, COBBLE);
        for (int x : new int[]{-2, 2}) b.set(x, 1, z1, sh(GLASS, S_PANEL_X)); b.set(0, 1, z0, sh(GLASS, S_PANEL_X)); b.set(x0, 1, -4, sh(GLASS, S_PANEL_Z)); b.set(x1, 1, -4, sh(GLASS, S_PANEL_Z));
        b.set(x0, 4, -4, sh(GLASS, S_PANEL_Z)); b.set(x1, 4, -4, sh(GLASS, S_PANEL_Z));
        b.set(-2, 0, -6, BED).set(-1, 0, -6, CHEST).set(2, 0, -6, BENCH).set(2, 0, -5, FURNACE).set(1, 0, -6, SHELF).set(1, 1, -6, SHELF).set(2, 1, -6, LANTERN).set(-2, 0, -2, sh(P_OAK, S_FENCE)).set(-2, 1, -2, LANTERN);
        for (int y = 0; y <= 7; y++) b.set(4, y, -5, BR_STONE); b.set(4, 8, -5, sh(BR_STONE, S_SLAB));
        b.set(-1, 0, 1, sh(P_OAK, S_FENCE)).set(-1, 1, 1, LANTERN);
        return b;
    }
    public static Blueprint manor() {
        Blueprint b = new Blueprint("Manor"); int x0 = -5, x1 = 5, z0 = -9, z1 = -1;
        b.fill(x0, -1, z0, x1, -1, z1, BR_STONE); b.fill(x0 + 1, -1, z0 + 1, x1 - 1, -1, z1 - 1, P_BIRCH);
        walls(b, x0, x1, z0, z1, 0, 3, BR_STONE, BR_STONE, BR_STONE); b.fill(x0, 4, z0, x1, 4, z1, P_OAK); walls(b, x0, x1, z0, z1, 5, 7, LOG_OAK, 0, TIMBER);
        b.fill(-2, 0, 0, 2, 4, 2, AIR); gable(b, x0, x1, z0, z1, 8, ROOF_BLUE, TIMBER);
        door(b, 0, 0, z1, 3); b.fill(-1, -1, 0, 1, -1, 1, BR_STONE);
        for (int x : new int[]{-3, 3}) for (int y : new int[]{1, 2, 6}) { b.set(x, y, z1, sh(GLASS, S_PANEL_X)); b.set(x, y, z0, sh(GLASS, S_PANEL_X)); }
        for (int z : new int[]{-3, -7}) for (int y : new int[]{1, 2, 6}) { b.set(x0, y, z, sh(GLASS, S_PANEL_Z)); b.set(x1, y, z, sh(GLASS, S_PANEL_Z)); }
        for (int k = 0; k < 5; k++) { b.set(-4 + k, k, z0 + 1, sh(P_OAK, S_STAIR)); for (int y = 0; y < k; y++) b.set(-4 + k, y, z0 + 1, P_OAK); if (k > 0) b.set(-4 + k, 4, z0 + 1, k == 4 ? sh(P_OAK, S_STAIR) : AIR); }
        b.set(4, 5, -8, BED).set(3, 5, -8, CHEST).set(-4, 5, -3, SHELF).set(-4, 6, -3, SHELF).set(-4, 5, -2, LANTERN).set(4, 0, -4, BENCH).set(4, 0, -5, FURNACE).set(4, 1, -4, LANTERN).set(-4, 0, -2, SHELF).set(-4, 1, -2, LANTERN);
        for (int y = 0; y <= 13; y++) b.set(6, y, -5, BR_STONE); b.set(-2, 0, 0, sh(MARBLE, S_PILLAR)).set(-2, 1, 0, sh(MARBLE, S_PILLAR)).set(-2, 2, 0, LANTERN).set(2, 0, 0, sh(MARBLE, S_PILLAR)).set(2, 1, 0, sh(MARBLE, S_PILLAR)).set(2, 2, 0, LANTERN);
        return b;
    }
    public static Blueprint tower() {
        Blueprint b = new Blueprint("Watchtower"); int R = 3, cz = -4;
        for (int y = -1; y <= 13; y++) for (int z = -R; z <= R; z++) for (int x = -R; x <= R; x++) {
            int d = x * x + z * z; boolean in = d < 12, wall = in && (Math.abs(x) == R || Math.abs(z) == R || d >= 8);
            if (!in) continue; int v = y == -1 || y == 6 || y == 11 ? (wall ? BR_STONE : P_OAK) : y > 11 ? (wall && y == 12 ? ((x + z & 1) == 0 ? BR_STONE : sh(BR_STONE, S_SLAB)) : AIR) : wall ? BR_STONE : AIR; b.set(x, y, cz + z, v);
        }
        for (int y = 0; y <= 11; y++) b.set(0, y, cz - 2, LADDER | 2 << 8);
        door(b, 0, 0, cz + R, 3); b.fill(-1, 0, 0, 1, 2, 1, AIR); for (int y : new int[]{3, 8}) { b.set(R, y, cz, sh(GLASS, S_PANEL_Z)); b.set(-R, y, cz, sh(GLASS, S_PANEL_Z)); b.set(0, y, cz + R, sh(GLASS, S_PANEL_X)); }
        b.set(2, 0, cz, LANTERN).set(2, 7, cz, LANTERN); for (int x : new int[]{-2, 2}) for (int z : new int[]{-2, 2}) { b.set(x, 12, cz + z, sh(LOG_OAK, S_PILLAR)); b.set(x, 13, cz + z, sh(LOG_OAK, S_PILLAR)); b.set(x, 14, cz + z, LANTERN); }
        return b;
    }
    public static Blueprint bridge() {
        Blueprint b = new Blueprint("Bridge"); int n = 14;
        for (int k = 0; k < n; k++) { double f = k / (n - 1.0), a = Math.sin(f * Math.PI) * 2.6; int y = (int) Math.floor(a); boolean half = a - y < .5; for (int x = -1; x <= 1; x++) { b.set(x, y, -k, sh(x == 0 ? P_BIRCH : P_OAK, half ? S_SLAB : S_CUBE)); } for (int x : new int[]{-2, 2}) { b.set(x, y, -k, LOG_OAK); b.set(x, y + 1, -k, sh(P_OAK, S_FENCE)); if (k % 6 == 1) b.set(x, y + 2, -k, LANTERN); } }
        return b;
    }
    public static Blueprint gazebo() {
        Blueprint b = new Blueprint("Gazebo"); b.fill(-3, -1, -6, 3, -1, 0, MARBLE); b.fill(-3, 0, -6, 3, 2, 0, AIR);
        for (int x : new int[]{-3, 3}) for (int z : new int[]{-6, 0}) for (int y = 0; y < 3; y++) b.set(x, y, z, sh(MARBLE, S_PILLAR));
        gable(b, -3, 3, -6, 0, 3, ROOF_TEAL, AIR); b.set(0, 2, -3, AIR); b.set(0, 0, -3, LAMP); return b;
    }
    public static Blueprint well() {
        Blueprint b = new Blueprint("Well"); b.fill(-1, -2, -2, 1, 0, 0, BR_STONE); b.set(0, 0, -1, AIR).set(0, -1, -1, WATER).set(0, -2, -1, WATER);
        for (int x : new int[]{-1, 1}) { b.set(x, 1, -1, sh(LOG_OAK, S_FENCE)); b.set(x, 2, -1, sh(LOG_OAK, S_FENCE)); }
        for (int x = -2; x <= 2; x++) { b.set(x, 3, -2, sh(ROOF_RED, S_SLOPE + 2)); b.set(x, 3, 0, sh(ROOF_RED, S_SLOPE + 3)); b.set(x, 3, -1, ROOF_RED); } return b;
    }
    public static final Blueprint[] ALL = {cottage(ROOF_RED, LOG_OAK, PLASTER), manor(), tower(), bridge(), gazebo(), well()};
}
