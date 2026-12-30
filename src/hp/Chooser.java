package hp;

import engine.anim.*;
import engine.ui.*;

/** The board of shapes a building block can take. R opens it, a click chooses and closes it. */
final class Chooser {
    private static final int CREAM = 0xfff4ead2, GOLD = 0xffd9b468, TEAL = 0xff7fe0d2, DIM = 0xffa9a492; private final Menu m; private final Game g; int id;
    Chooser(Menu m, Game g) { this.m = m; this.g = g; }
    /** Which material is being shaped: that of quick building, or what the hero holds. 0 when it has no shapes. */ int material() { if (g.build.on) return g.build.mat; Items.Stack h = g.player.held(); return h != null && h.tool == null && h.wear == null && Blocks.block(h.id) && Build.building(h.id) ? h.id : 0; }
    boolean open() { id = material(); if (id == 0) return false; m.open(Menu.FORMS, false); return true; }
    void draw(float W, float H) {
        Ui u = g.R.ui; int now = g.build.on ? g.build.shape : g.player.shape, n = 0, cols = 8; for (int k = 0; k < Shapes.NAMES.length; k++) if (has(k)) n++; float S = 118, T = 124, w = cols * S + 56, rows = (n + cols - 1) / cols, h = rows * T + 158, x = (W - w) / 2, y = (H - h) / 2; m.frame(x, y, w, h, "Shape of " + Items.DEF[id].name().toLowerCase()); int look = now, i = 0; float gx = x + 28, gy = y + 82;
        for (int k = 0; k < Shapes.NAMES.length; k++) {
            if (!has(k)) continue; float a = gx + i % cols * S, b = gy + i / cols * T; i++; boolean o = m.over(a, b, S - 6, T - 6); if (o) look = k; m.spot("Shape: " + Shapes.NAMES[k], a + S / 2, b + T / 2); u.panel(a, b, S - 6, T - 6, 12, k == now ? 0xf0305058 : o ? 0xe0283840 : 0xb0141c22, k == now ? TEAL : o ? GOLD : 0x40d9b468, k == now || o ? 2 : 1); u.icon(picture(id, k), a + (S - 6 - 72) / 2, b + 8, 72, 0xffffffff); String s = Shapes.NAMES[k]; float z = 15; while (z > 11 && u.width(s, z, 0) > S - 14) z -= .5f; u.text(s, a + (S - 6) / 2, b + T - 18, z, k == now ? TEAL : CREAM, .5f, 0);
            if (o && m.click) { m.click = false; if (g.build.on) g.build.shape = k; else g.player.shape = k; g.sound.ui("click", .5, 1); g.goal("shapes"); m.close(); return; }
        }
        u.text(Shapes.ABOUT[look] + (look == 0 || look == 7 ? "" : "."), x + 30, y + h - 30, 18, DIM, 0, 0); u.text("[Shape]: close", x + w - 30, y + h - 30, 18, DIM, 1, 0);
    }
    /** Natural ground only comes from the land, and the library only knows blocks, slabs and stairs, or panes if it is glass. */ private boolean has(int k) { return id >= Blocks.LIB0 ? k < 2 || k == (Blocks.PANE[id - Blocks.LIB0] ? 5 : 2) : k != 7 || id < 30; }
    /** A small picture of one shape in a material, painted when it is first needed. */
    int picture(int id, int k) { return g.gear.picture("shape" + id + "/" + k, () -> true, () -> { int v = Build.voxel(id, k, 0, .9, false, new double[]{.8, .3, .2}, null); double[] q = Q.axis(0, 1, 0, -.6); g.gear.paint(new Items.Stack(id, 1), g.gear.shaped(v), q); }); }
}
