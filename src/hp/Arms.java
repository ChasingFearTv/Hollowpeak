package hp;
import engine.anim.*; import java.util.*;

/** Weapons and tools made from pictures (res/gear, built by tools/art): which picture belongs to which material and kind, and in what colours. */
final class Arms {
    /** The eight painted sets. */ static final String[] SETS = {"wood", "stone", "iron", "gold", "diamond", "dark", "ice", "fire"};
    /** Set of each head material (Items.HEADS). Those that are not a set themselves take the set's shape in their own colour. */
    private static final int[] SET = {0, 1, 2, 2, 3, 4, 1, 0, 4, 2, 2, 3, 4, 5, 1, 1, 1, 5, 6, 7}; private static final boolean[] OWN = {true, true, false, true, true, true, false, false, false, false, false, false, false, false, false, false, false, true, true, true};
    /** The same for armor and shields (Materials.GUARDS). */ static final int[] SUIT = {0, 0, 0, 1, 2, 2, 3, 0, 4, 2, 2, 3, 4, 4, 5, 0, 4, 1, 0, 2, 5, 1, 1, 0, 1, 5, 6, 7}; private static final boolean[] TRUE = new boolean[28]; static { for (int i : new int[]{5, 6, 13, Tree.G_WOOD, Tree.G_STONE, Tree.G_SHADE, Tree.G_WINTER, Tree.G_CINDER}) TRUE[i] = true; } static boolean own(int made) { return TRUE[made]; }
    /** Very rare plate of a metal without a set of its own: the sun shield and the beaked helmet. */ static boolean proud(Wear w) { return !TRUE[w.made] && w.guard().mat() == 11 && w.rarity.ordinal() >= 3; }
    static Gear.Look shield(Wear w) { Relief.Piece p = Relief.get(SETS[SUIT[w.made]] + "_shield_0"); Gear.Look l = look(p, null, null); if (!TRUE[w.made]) { l.a = tint(w.guard().color(), p.head); l.b = tint(Gear.TRIM[w.rarity.ordinal()], p.haft); } return l; }
    /** A loose part of a weapon, such as the ball of a flail. */ static Gear.Look part(Items.Tool t, String what, Relief.Warp w) { Relief.Piece p = Relief.get(set(t.head) + "_" + what + "_0"); if (p == null) return null; Gear.Look l = look(p, null, w); colour(l, p, t); return l; }
    /** Materials with weapons painted only for them: dark magic, ice and fire. */ static boolean special(int head) { return SET[head] >= 5 && OWN[head]; }
    /** The colour for the metal of a model that was made of plain steel. */ static int metal(int head) { return Items.HEADS[head].name().equals("Iron") ? 0xffffff : tint(Items.HEADS[head].color(), .50); }
    static String set(int head) { return SETS[SET[head]]; }
    /** The colour a draw has to pass so that a part whose mean brightness is m comes out as c. */
    static int tint(int c, double m) { double k = .5 / Math.max(.12, m), r = (c >> 16 & 255) * k, g = (c >> 8 & 255) * k, b = (c & 255) * k, top = Math.max(r, Math.max(g, b)); if (top > 250) { k = 250 / top; r *= k; g *= k; b *= k; } return (int) r << 16 | (int) g << 8 | (int) b; }
    /** The piece for a kind of weapon in a set, the first of the variants if there is no such one; null if nobody has painted it. */
    static Relief.Piece piece(String set, Items.Type t, int variant) { String n = set + "_" + t.name().toLowerCase(Locale.ROOT) + "_"; Relief.Piece p = Relief.get(n + variant); if (p != null) return p; List<Relief.Piece> l = new ArrayList<>(); for (int i = 0; i < 8; i++) if ((p = Relief.get(n + i)) != null) l.add(p); return l.isEmpty() ? null : l.get(variant % l.size()); }
    /** Two weapons of the same make always look the same. */ private static int variant(Items.Tool t) { return Math.floorMod(t.handle * 7 + t.gem * 3 + t.rarity.ordinal(), 12); }
    static Gear.Look look(Items.Tool t, Relief.Warp w) {
        if (t.type == Items.Type.FLAIL) return flail(t, w); Relief.Piece p = piece(set(t.head), t.type, variant(t)); if (p == null) return null; Shape s = null; if (t.gem > 0) { s = new Shape(); double r = switch (t.type) { case SWORD, SPEAR -> .019; case RAPIER, DAGGERS -> .013; case GREATSWORD -> .026; case HAMMER, GREATAXE -> .034; default -> .021; }; for (int e = -1; e <= 1; e += 2) Gear.gem(s, Items.GEMS[t.gem], e * (p.gemX + .001), 0, p.gemZ, r); if (w != null) s.warp(w::at); }
        /* the picture of a pistol was laid down with the lock in the hand, but it is held by its wooden grip */ if (t.type == Items.Type.PISTOL) { Relief.Warp h = w; w = q -> { if (h != null) h.at(q); q[1] += .055; q[2] += .075; }; }
        Gear.Look l = look(p, s, w); colour(l, p, t); if (t.type.gun()) barrel(l, p, w); return l;
    }
    /** Shots leave a gun at the end of its barrel. */
    private static void barrel(Gear.Look l, Relief.Piece p, Relief.Warp w) { double top = l.cz + l.dz / 2, lo = 9, hi = -9; double[] q = new double[6]; for (int i = 0; i < p.corners; i++) { for (int k = 0; k < 3; k++) q[k] = p.v[i * 8 + k]; if (w != null) w.at(q); if (q[2] < top - .02) continue; lo = Math.min(lo, q[1]); hi = Math.max(hi, q[1]); } l.muzzleY = (float) (lo + hi) / 2; l.muzzleZ = (float) top; }
    private static void colour(Gear.Look l, Relief.Piece p, Items.Tool t) { if (!OWN[t.head]) l.a = tint(Items.HEADS[t.head].color(), p.head); if (t.handle > 0) l.b = tint(Items.HANDLES[t.handle].color(), p.haft); }
    /** In the hand only the grip, see Flail; for pictures and on the ground with chain and ball. */
    private static Gear.Look flail(Items.Tool t, Relief.Warp w) {
        Relief.Piece g = Relief.get(set(t.head) + "_flailgrip_0"), b = Relief.get(set(t.head) + "_flailball_0"); if (g == null || b == null) return null; if (w == null) { Gear.Look l = look(g, null, null); colour(l, g, t); l.ringZ = g.max[2]; return l; }
        double e = .02, top = g.max[2]; Shape s = new Shape(); double[][] way = {{0, 0, top}, {0, -.07, top + .07}, {0, -.16, top + .08}, {0, -.24, top + .02}, {0, -.29, top - .06}}; for (int i = 0; i < 9; i++) { double u = (i + .5) / 9 * 4; int k = Math.min(3, (int) u); double f = u - k, y = way[k][1] + (way[k + 1][1] - way[k][1]) * f, z = way[k][2] + (way[k + 1][2] - way[k][2]) * f, dy = way[k + 1][1] - way[k][1], dz = way[k + 1][2] - way[k][2], n = Math.hypot(dy, dz); dy /= n; dz /= n; double[] r = new double[9 * 4]; for (int j = 0; j < 9; j++) { double a = j * Math.PI / 4, c = Math.cos(a) * .017, d = Math.sin(a) * .030; r[j * 4] = i % 2 == 0 ? c : 0; r[j * 4 + 1] = y + dy * d + (i % 2 == 0 ? 0 : -dz * c); r[j * 4 + 2] = z + dz * d + (i % 2 == 0 ? 0 : dy * c); r[j * 4 + 3] = .008; } s.paint(Sculpt.METAL, 0x8c8f98).bar(5, r); }
        double ey = way[4][1], ez = way[4][2] - Flail.BALL * 1.15; Relief.Warp hang = p -> { p[0] *= 1.15; p[1] = p[1] * 1.15 + ey; p[2] = p[2] * 1.15 + ez; }; Gear.Look l = look(g, s, null), o = look(b, null, hang); l.mesh = Relief.join(l.mesh, o.mesh); double[] lo = {Math.min(l.cx - l.dx / 2, o.cx - o.dx / 2), Math.min(l.cy - l.dy / 2, o.cy - o.dy / 2), Math.min(l.cz - l.dz / 2, o.cz - o.dz / 2)}, hi = {Math.max(l.cx + l.dx / 2, o.cx + o.dx / 2), Math.max(l.cy + l.dy / 2, o.cy + o.dy / 2), Math.max(l.cz + l.dz / 2, o.cz + o.dz / 2)};
        l.cx = (float) (lo[0] + hi[0]) / 2; l.cy = (float) (lo[1] + hi[1]) / 2; l.cz = (float) (lo[2] + hi[2]) / 2; l.dx = hi[0] - lo[0]; l.dy = hi[1] - lo[1]; l.dz = hi[2] - lo[2]; l.size = (float) Math.max(l.dx, Math.max(l.dy, l.dz)); colour(l, b, t); return l;
    }
    private static Gear.Look look(Relief.Piece p, Shape s, Relief.Warp w) {
        Gear.Look l = new Gear.Look(); l.mesh = Relief.mesh(p, s, w); double[] a = {9, 9, 9, -9, -9, -9}, q = new double[6]; for (int i = 0; i < p.corners; i++) { for (int k = 0; k < 3; k++) q[k] = p.v[i * 8 + k]; if (w != null) w.at(q); for (int k = 0; k < 3; k++) { a[k] = Math.min(a[k], q[k]); a[k + 3] = Math.max(a[k + 3], q[k]); } }
        l.cx = (float) (a[0] + a[3]) / 2; l.cy = (float) (a[1] + a[4]) / 2; l.cz = (float) (a[2] + a[5]) / 2; l.dx = a[3] - a[0]; l.dy = a[4] - a[1]; l.dz = a[5] - a[2]; l.size = (float) Math.max(l.dx, Math.max(l.dy, l.dz)); return l;
    }
}
