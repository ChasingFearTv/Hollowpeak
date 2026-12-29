import hp.*;
import engine.core.*;
import engine.gfx.*;
import java.awt.*;
import java.awt.image.BufferedImage;
import java.nio.*;
import java.nio.file.*;
import java.util.*;
import java.util.List;
import static org.lwjgl.opengl.GL46C.*;

/** Paints the icon of every item, writes them to shots/icons_*.png on the colour of an inventory slot, and names the ones that are empty, cut off or hard to see. ./run-test.sh Icons */
public class Icons {
    public static void main(String[] a) throws Exception {
        System.setProperty("hp.script", "true"); engine.core.Window w = new engine.core.Window("icons", 1280, 720, false, true, false); w.vsync(false); Game g = new Game(w, new Quality(), Path.of("test-home", "icons"), false); g.open("icons", 1337, Lands.of(0), true, false); int warm = 0; while (g.state != Game.PLAY && warm++ < 6000) { g.frame(1 / 60.0); w.swap(); w.poll(); }
        LinkedHashMap<String, Items.Stack> all = new LinkedHashMap<>(); for (int id = 1; id < Items.COUNT; id++) if (Items.DEF[id] != null && !Items.DEF[id].name().isEmpty() && id != Items.TOOL && id != Items.WEAR) all.put(id + " " + Items.DEF[id].name(), new Items.Stack(id, 1)); int[] ns = {1, 20, 100, 500, 3000}; for (int n : ns) all.put("peso " + n, new Items.Stack(Items.PESO, n));
        for (Items.Type t : Items.Type.values()) for (int h : new int[]{0, 3, Items.HEADS.length / 2, Items.HEADS.length - 1}) for (Rarity r : new Rarity[]{Rarity.COMMON, Rarity.LEGENDARY}) all.put(t + " " + Items.HEADS[h].name() + " " + r, new Items.Stack(new Items.Tool(t, h, h % Items.HANDLES.length, r == Rarity.COMMON ? 0 : 2, r, Power.NONE, Power.NONE)));
        for (Wear.Slot s : Wear.Slot.values()) for (int m : new int[]{0, 3, Materials.GUARDS.length - 1}) for (Rarity r : new Rarity[]{Rarity.COMMON, Rarity.LEGENDARY}) all.put(s + " " + m + " " + r, new Items.Stack(new Wear(s, m, r, Wear.Boon.NONE)));
        if (a.length > 0) { turns(w, g); System.exit(0); }
        ArrayList<String> names = new ArrayList<>(all.keySet()); int C = 160, per = 12, bad = 0; System.out.println(names.size() + " icons");
        for (int from = 0, page = 0; from < names.size(); from += 84, page++) {
            List<String> part = names.subList(from, Math.min(names.size(), from + 84)); int[] cell = new int[part.size()]; for (String k : part) g.gear.icon(all.get(k)); long t = System.nanoTime(); while (!g.gear.idle() && System.nanoTime() - t < 40e9) { g.frame(1 / 60.0); w.swap(); w.poll(); } System.out.printf("  %d icons in %.2f s%n", part.size(), (System.nanoTime() - t) / 1e9); if (!g.gear.idle()) System.out.println("  still missing after 40 s: " + g.gear.waiting());
            for (int i = 0; i < cell.length; i++) cell[i] = g.gear.icon(all.get(part.get(i))); int S = 32 * C; ByteBuffer b = ByteBuffer.allocateDirect(S * S * 4); glGetTextureImage(g.R.ui.icons, 0, GL_RGBA, GL_UNSIGNED_BYTE, b); BufferedImage o = new BufferedImage(per * C, (part.size() + per - 1) / per * (C + 14), BufferedImage.TYPE_INT_RGB); Graphics2D q = o.createGraphics(); q.setFont(new Font("SansSerif", Font.PLAIN, 13));
            for (int i = 0; i < cell.length; i++) {
                int cx = cell[i] % 32 * C, cy = cell[i] / 32 * C, X = i % per * C, Y = i / per * (C + 14), n = 0, rim = 0; double lum = 0, far = 0; for (int y = 0; y < C; y++) for (int x = 0; x < C; x++) {
                    int k = (cx + x + (cy + C - 1 - y) * S) * 4, R = b.get(k) & 255, G = b.get(k + 1) & 255, B = b.get(k + 2) & 255, A = b.get(k + 3) & 255; double al = A / 255.0; int r0 = 20, g0 = 28, b0 = 33; if (al > .5) { n++; if (x == 0 || y == 0 || x == C - 1 || y == C - 1) rim++; double l = .3 * R + .59 * G + .11 * B; lum += l; if (Math.abs(l - 27) > 30) far++; }
                    o.setRGB(X + x, Y + y, (int) (r0 + (R - r0) * al) << 16 | (int) (g0 + (G - g0) * al) << 8 | (int) (b0 + (B - b0) * al)); }
                double cover = n / (double) (C * C), seen = n == 0 ? 0 : far / n; String why = cover < .05 ? "nearly empty" : rim > 6 ? "cut off at the border" : seen < .55 ? "too dark to see" : null; q.setColor(why == null ? Color.LIGHT_GRAY : Color.ORANGE); String s = part.get(i); q.drawString(s.length() > 18 ? s.substring(0, 18) : s, X + 1, Y + C + 10); if (why != null) { bad++; System.out.printf("  %s: %s (covers %.0f%%, %.0f%% stands out)%n", s, why, cover * 100, seen * 100); }
            }
            q.dispose(); javax.imageio.ImageIO.write(o, "png", Path.of("shots", "icons_" + page + ".png").toFile());
        }
        System.out.println(bad + " icons need a look, errors " + Log.errors); w.destroy(); System.exit(0);
    }
    /** The same things turned many ways, to choose from. */
    static void turns(engine.core.Window w, Game g) throws Exception {
        ArrayList<Items.Stack> l = new ArrayList<>(); for (Wear.Slot s : new Wear.Slot[]{Wear.Slot.CHEST, Wear.Slot.LEGS, Wear.Slot.CLOAK, Wear.Slot.HEAD}) l.add(new Items.Stack(new Wear(s, 3, s == Wear.Slot.CHEST ? Rarity.LEGENDARY : Rarity.COMMON, Wear.Boon.NONE))); for (int id : new int[]{Items.MEAT, Items.HIDE, Items.WRAITHCLOTH, Items.DRAGONSCALE, Items.COPPER_BAR, Items.STEW, Items.FRIED_EGG, Items.GLIDER, 77, 141, 140}) l.add(new Items.Stack(id, 1));
        double[][] q = new double[14][]; for (int i = 0; i < 8; i++) q[i] = new double[]{i * Math.PI / 4, 0}; for (int i = 0; i < 4; i++) q[8 + i] = new double[]{i * Math.PI / 2, .45}; q[12] = new double[]{100, 0}; q[13] = new double[]{101.2, 0};
        int C = 160, S = 32 * C; for (int pass = 0; pass < 2; pass++) { for (Items.Stack s : l) for (double[] o : q) Look.turned(g, s, o[0], o[1]); while (pass == 0 && !g.gear.idle()) { g.frame(1 / 60.0); w.swap(); w.poll(); } }
        ByteBuffer b = ByteBuffer.allocateDirect(S * S * 4); glGetTextureImage(g.R.ui.icons, 0, GL_RGBA, GL_UNSIGNED_BYTE, b); int H = C / 2 + 12; BufferedImage o = new BufferedImage(q.length * C / 2, l.size() * H, BufferedImage.TYPE_INT_RGB); Graphics2D d = o.createGraphics();
        for (int r = 0; r < l.size(); r++) for (int k = 0; k < q.length; k++) { int c = Look.turned(g, l.get(r), q[k][0], q[k][1]); for (int y = 0; y < C; y += 2) for (int x = 0; x < C; x += 2) { int i = (c % 32 * C + x + (c / 32 * C + C - 1 - y) * S) * 4; double al = (b.get(i + 3) & 255) / 255.0; o.setRGB(k * C / 2 + x / 2, r * H + y / 2, (int) (20 + ((b.get(i) & 255) - 20) * al) << 16 | (int) (28 + ((b.get(i + 1) & 255) - 28) * al) << 8 | (int) (33 + ((b.get(i + 2) & 255) - 33) * al)); } d.setColor(Color.WHITE); d.drawString(k == 0 ? l.get(r).name() : String.format("%.2f %.2f", q[k][0], q[k][1]), k * C / 2 + 1, r * H + C / 2 + 10); }
        javax.imageio.ImageIO.write(o, "png", Path.of("shots", "turns.png").toFile()); System.out.println("turns done");
    }
}
