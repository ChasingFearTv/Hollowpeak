package hp;

import static hp.Hud.*;

import engine.ui.Ui;
import java.util.*;

/** The map page: the land from above, the caves below it, everything the hero has marked, and the way there. */
final class Chart {
    private final Menu m; private final Game g; private double cx, cz, span; private float grabX, grabY; private boolean grab; private double dragged, down; private boolean caves; /** What is chosen, or null. */ private Marks.Mark sel; /** Chosen things that are not the hero's own cannot be renamed. */ private boolean own; private int from;
    Chart(Menu m) { this.m = m; g = m.game(); }
    void look(double x, double z, double half) { cx = x; cz = z; span = half; }
    void opened() { sel = null; down = 0; caves = g.caverns.deep; Actor a = g.player.a; if (span == 0) span = 1500; if (caves) { span = Math.min(span, 90); cx = a.m.x(); cz = a.m.z(); } else if (span < 300) { span = 1500; cx = a.m.x(); cz = a.m.z(); } }
    void layer(boolean below) { if (caves == below) return; caves = below; Actor a = g.player.a; cx = a.m.x(); cz = a.m.z(); span = below ? 90 : 1500; down = 0; }

    private float x, y, s; private double k; private float px(double wx) { return x + s / 2 + (float) ((wx - cx) * k); } private float py(double wz) { return y + s / 2 + (float) ((wz - cz) * k); }
    private record Pin(Marks.Mark m, boolean own, float r) { }
    /** Something at a fixed place that can be chosen and travelled to when the hero has been there. */
    private static Marks.Mark fixed(String n, double x, double y, double z, boolean exact, int c) { Marks.Mark q = new Marks.Mark(); q.name = n; q.x = x; q.y = y; q.z = z; q.exact = exact; q.color = c; return q; }

    void draw(float W, float H) {
        Ui u = m.ui(); Actor a = g.player.a; s = Math.min(H - 110, W - 460); x = W / 2 - s / 2 - 175; y = H / 2 - s / 2 + 4; float sx = x + s + 26; m.frame(x - 22, y - 22, s + 398, s + 44, null); boolean in = m.over(x, y, s, s); k = s / (2 * span); double wx = cx + (m.mx - x - s / 2) / k, wz = cz + (m.my - y - s / 2) / k; double lo = caves ? 24 : 300, hi = caves ? 600 : 24000;
        if (in && g.win.wheel != 0) { double n = Math.max(lo, Math.min(hi, span * Math.pow(.8, g.win.wheel))); cx = wx - (wx - cx) * n / span; cz = wz - (wz - cz) * n / span; span = n; k = s / (2 * span); }
        boolean pick = false; if (in && m.click) { grab = true; dragged = 0; grabX = m.mx; grabY = m.my; } if (grab && g.win.mouse(0)) { cx -= (m.mx - grabX) / k; cz -= (m.my - grabY) / k; dragged += Math.abs(m.mx - grabX) + Math.abs(m.my - grabY); grabX = m.mx; grabY = m.my; } else if (grab) { grab = false; pick = dragged < 5; }
        double eye = a.m.y() + down; if (caves) { g.caverns.want(cx, cz, span, eye); g.caverns.show(u, x, y, s, 14, cx, cz, span); if (g.caverns.size() == 0) u.text("Caves appear here as you walk through them", x + s / 2, y + s / 2, 22, CREAM, .5f, 0); }
        else { Atlas A = g.atlas; A.want(g.world, cx, cz, span, g.creative ? null : g.known); u.rect(x, y, s, s, 14, 0xff2a3438); if (A.span > 0) { double w = 2 * A.span; u.chart(x, y, s, s, 14, (float) ((cx - span - A.x + A.span) / w), (float) ((cz - span - A.z + A.span) / w), (float) ((cx + span - A.x + A.span) / w), (float) ((cz + span - A.z + A.span) / w), 0xffffffff); } else u.text("Drawing the map ...", x + s / 2, y + s / 2, 24, CREAM, .5f, 1); }
        u.clip(x, y, s, s); if (!caves) names(u); List<Pin> pins = pins(u); Pin near = null; double nd = 15; for (Pin p : pins) { double d = Math.hypot(px(p.m.x) - m.mx, py(p.m.z) - m.my); if (in && d < nd) { nd = d; near = p; } }
        for (Pin p : pins) { float X = px(p.m.x), Y = py(p.m.z), r = p.r; boolean chosen = sel != null && sel.x == p.m.x && sel.z == p.m.z; if (chosen) u.ring(X, Y, r + 7 + 2 * (float) Math.sin(g.clock * 5), 3, 1, 0xffffffff, 0); if (p.m instanceof Marks.Grave) tomb(u, X, Y, r); else if (p.own) { u.panel(X - r, Y - r, r * 2, r * 2, r, p.m.argb(), 0xffffffff, 2); u.rect(X - 2, Y - 2, 4, 4, 2, 0xffffffff); } if (p.own || chosen || p == near) u.label(p.m.name, X, Y - r - 7, 16, p.m instanceof Marks.Grave ? 0xffd4dcff : 0xffffffff, .5f, 0); }
        if (g.mark != null) g.hud.star(px(g.mark[0]), py(g.mark[1]), 11); float ax = px(a.m.x()), ay = py(a.m.z()); for (int o = 1; o >= 0; o--) for (int i = 4; i >= 0; i--) { float q = i * 5f, z = 13 - i * 2.4f + o * 3; u.rect(ax + (float) Math.sin(g.player.yaw) * q - z / 2, ay - (float) Math.cos(g.player.yaw) * q - z / 2, z, z, z / 2, o == 1 ? 0xc0000000 : 0xffffffff); } u.noClip();
        if (pick) { if (near != null) { sel = near.m; own = near.own; } else { sel = null; g.mark = g.mark != null && Math.hypot(px(g.mark[0]) - m.mx, py(g.mark[1]) - m.my) < 14 ? null : new double[]{wx, wz}; } g.sound.ui("click", .5, 1.2); }
        if (in && m.right) mark(wx, wz, eye); side(u, sx, y, wx, wz, in, eye);
    }
    /** Sets a mark of the hero's own at a place on the map. */
    void mark(double wx, double wz, double eye) {
        double f = caves ? g.caverns.known(wx, wz, eye) : -1; if (caves && f < 0) { g.toast("There is no known floor there"); return; } if (!caves && !g.creative && !g.known.contains(Atlas.cell(wx, wz))) { g.toast("You can only mark places you have seen. Set a goal and go there first"); return; }
        double h = caves ? f : Math.max(g.world.main.column(wx, wz, new Gen.Col()).h, Blocks.SEA); sel = g.marks.add(g.marks.title(wx, h, wz), wx, h, wz, caves); own = true; m.focus = 0; g.goal("mark");
    }
    private void tomb(Ui u, float X, float Y, float r) { u.panel(X - r * .8f, Y - r, r * 1.6f, r * 2, r * .8f, 0xffaab4cc, 0xff20263a, 2); u.rect(X - r * .8f, Y + r * .2f, r * 1.6f, r * .8f, 2, 0xffaab4cc); u.rect(X - 1.2f, Y - r * .6f, 2.4f, r, 1, 0xff39415a); u.rect(X - r * .35f, Y - r * .3f, r * .7f, 2.4f, 1, 0xff39415a); }
    private void dot(Ui u, double wx, double wz, int c, float r) { float X = px(wx), Y = py(wz); u.panel(X - r, Y - r, r * 2, r * 2, 4, c, 0xff20180e, 2); }
    private void tag(Ui u, String t, double wx, double wz, int c, double max) { float X = px(wx), Y = py(wz); if (span < max || Math.hypot(m.mx - X, m.my - Y) < 12) u.label(t, X, Y - 12, 15, c, .5f, 0); }

    /** Draws everything that is known around here, and returns what can be chosen. */
    private List<Pin> pins(Ui u) {
        List<Pin> l = new ArrayList<>(); double sx = g.player.spawnX, sz = g.player.spawnZ;
        if (!caves) {
            for (Town.Site t : g.atlas.towns) { dot(u, t.x, t.z, 0xff000000 | t.state.a, 5 + t.size * 2); tag(u, t.name, t.x, t.z, 0xfffff0c8, 2600); l.add(new Pin(fixed(t.name, t.x + .5, 0, t.z + .5, false, 5), false, 6 + t.size * 2)); }
            for (Object[] p : g.places.known()) { int X = (int) p[0], Z = (int) p[1]; Place.Type t = (Place.Type) p[2]; boolean bad = t == Place.Type.FALLEN && !(boolean) p[4], den = t.lord != null; float r = t.castle() ? 9 : 6; dot(u, X, Z, t == Place.Type.DEEPWELL ? 0xff5ab8e8 : den ? (boolean) p[4] ? 0xff8f9aa0 : 0xffe06a5a : bad ? 0xff8a5a78 : t.castle() ? 0xffc8d0e0 : 0xffb8a07a, r); if (t.castle()) for (int i = -1; i <= 1; i++) u.rect(px(X) + i * 5 - 1.5f, py(Z) - r - 3, 3, 5, 1, bad ? 0xff8a5a78 : 0xffc8d0e0); tag(u, (String) p[3], X, Z, 0xffe8e0d0, 1500); l.add(new Pin(fixed((String) p[3], X + .5, 0, Z + .5, false, 5), false, r)); }
            for (Object[] p : g.places.ruins()) { int X = (int) p[0], Z = (int) p[1]; dot(u, X, Z, 0xff9a927c, 7); tag(u, (String) p[3], X, Z, 0xffd8d0b8, 1800); l.add(new Pin(fixed((String) p[3], X + .5, 0, Z + .5, false, 5), false, 7)); }
            for (Object[] p : g.heights.known()) { int X = ((Number) p[0]).intValue(), Z = ((Number) p[1]).intValue(); float X0 = px(X), Y0 = py(Z); for (int i = 0; i < 7; i++) u.rect(X0 - 1 - i * 1.1f, Y0 - 7 + i * 2, 2 + i * 2.2f, 2.2f, 0, i < 2 ? 0xffffffff : 0xff9ab0c8); tag(u, String.valueOf(p[3]), X, Z, 0xffd8e8f8, 1800); l.add(new Pin(fixed(String.valueOf(p[3]), X + .5, 0, Z + .5, false, 5), false, 7)); }
            for (Boat b : g.boats) dot(u, b.x, b.z, 0xffc89060, 6); for (Quests.Quest q : g.quests.open) { double[] to = g.quests.to(q); if (to != null) dot(u, to[0], to[1], 0xffffc845, q == g.quests.tracked ? 8 : 6); }
        }
        for (Delve.Deed d : g.delve.known()) { dot(u, d.x, d.z, d.is(Delve.WON | Delve.PEACE | Delve.SOLVED) ? 0xff8a9a8a : 0xffb8505a, 6); tag(u, d.name, d.x, d.z, 0xfff0c8b8, 1600); l.add(new Pin(fixed(d.name, d.x + .5, 0, d.z + .5, false, 3), false, 6)); }
        dot(u, sx, sz, 0xff5a8ae0, 8); l.add(new Pin(fixed("Home", sx, g.player.spawnY, sz, true, 1), false, 8)); for (Marks.Mark q : g.marks.own) if (!caves || Math.abs(q.y - g.player.a.m.y() - down) < 60 || span > 200) l.add(new Pin(q, true, 8)); for (Marks.Grave q : g.marks.graves) l.add(new Pin(q, true, 11)); return l;
    }
    private void names(Ui u) {
        Atlas A = g.atlas; ArrayList<float[]> taken = new ArrayList<>(); next: for (Atlas.Label l : A.labels) { boolean sea = l.text.contains("Sea") || l.text.contains("Ocean"); float lx = px(l.x), ly = py(l.z), half = l.region ? l.text.length() * 9.5f : l.text.length() * 5f; if ((lx - half < x || lx + half > x + s || ly < y + 20 || ly > y + s - 12) && l.region) continue; for (float[] q : taken) if (Math.abs(q[0] - lx) < q[2] + half && Math.abs(q[1] - ly) < (l.region ? 44 : 20)) continue next; taken.add(new float[]{lx, ly, half}); if (l.region) { u.alpha = .62f; u.label(String.join(" ", l.text.toUpperCase(Locale.ROOT).split("")), lx, ly + (sea ? 0 : -26), 21, sea ? 0xffa8d4e8 : 0xffffe8b0, .5f, 1); u.alpha = 1; } else u.label(l.text, lx, ly + 6, (float) Math.max(15, Math.min(30, 13 + 30 * Math.sqrt(l.weight * A.span * A.span / (span * span)))), CREAM, .5f, 1); }
    }

    // ------------------------------------------------------------ the right side
    private void side(Ui u, float sx, float y0, double wx, double wz, boolean in, double eye) {
        Actor a = g.player.a; float bw = 158, ty = y0; if (tab("Land", sx, ty, bw, !caves)) layer(false); if (tab("Caves", sx + bw + 8, ty, bw, caves)) layer(true); ty += 72;
        double qx = in ? wx : a.m.x(), qz = in ? wz : a.m.z(); Gen.Col c = col; g.world.main.land(qx, qz, c); boolean dry = c.h >= Blocks.SEA, seen = g.creative || g.known.contains(Atlas.cell(qx, qz));
        if (caves) { double f = g.caverns.known(qx, qz, eye); u.text(in ? "Here lies" : "You are", sx, ty, 16, DIM, 0, 0); ty += 28; u.text(f < 0 ? "Solid rock, or nobody knows" : (int) Math.max(0, c.h - f) + " m below the grass", sx, ty, 22, CREAM, 0, 1); ty += 26; u.text("Seen from " + (int) Math.max(0, c.h - eye) + " m down.  " + g.caverns.size() + " m² explored", sx, ty, 16, GOLD, 0, 0); ty += 22; if (m.button("Higher", sx, ty, bw, 38, down < 200)) down += 14; if (m.button("Lower", sx + bw + 8, ty, bw, 38, eye > 8)) down -= 14; ty += 46; }
        else { Planet.State st = dry ? g.world.shared.planet.state(qx, qz, null) : null; if (st != null) { u.panel(sx, ty - 20, 12, 24, 3, 0xff000000 | st.a, 0, 0); u.panel(sx + 12, ty - 20, 12, 24, 3, 0xff000000 | st.b, 0, 0); } u.text(st != null ? st.full() : "Open water", sx + (st != null ? 34 : 0), ty, 22, CREAM, 0, 1); ty += 26; u.text(g.world.shared.planet.region(qx, qz, dry ? 1 : -1), sx, ty, 16, 0xffa8d4e8, 0, 0); ty += 23; u.text((!dry ? "Sea, " + (int) (Blocks.SEA - c.h) + " m deep" : seen ? (c.mm > .45 ? Gen.BIOMES[9] : Gen.BIOMES[c.bio]) + ", " + (int) (c.h - Blocks.SEA) + " m high" : "Not explored yet") + (in ? ", " + far(Math.hypot(qx - a.m.x(), qz - a.m.z())) + " away" : ""), sx, ty, 16, seen || !dry ? CREAM : DIM, 0, 0); ty += 47; }
        double lo = caves ? 24 : 300, hi = caves ? 600 : 24000; if (m.button("Zoom in", sx, ty, bw, 38, span > lo * 1.05)) span = Math.max(lo, span / 1.7); if (m.button("Zoom out", sx + bw + 8, ty, bw, 38, span < hi * .95)) span = Math.min(hi, span * 1.7); ty += 46; if (m.button("Find me", sx, ty, bw, 38, true)) { cx = a.m.x(); cz = a.m.z(); down = 0; } if (m.button("Clear goal", sx + bw + 8, ty, bw, 38, g.mark != null)) g.mark = null; ty += 60;
        if (sel != null) { ty = chosen(u, sx, ty, bw); } else { if (g.mark != null && !caves) { u.text("Your goal, " + far(Math.hypot(g.mark[0] - a.m.x(), g.mark[1] - a.m.z())) + " away", sx, ty, 17, 0xffffb070, 0, 0); ty += 12; if (m.button("Keep it as a mark", sx, ty, bw * 2 + 8, 40, true)) mark(g.mark[0], g.mark[1], eye); ty += 62; } else { if (m.button("Mark where I stand", sx, ty, bw * 2 + 8, 40, true)) { sel = g.marks.here(); own = true; } ty += 62; } }
        list(u, sx, ty, y0 + s - 150); float ly = y0 + s - 122; u.wrap(caves ? "Right click marks a place. Blue is water, orange is lava, green is daylight. Bright floors lie higher, dark ones lower." : "Click sets a goal, right click marks a place, drag moves the map, the wheel zooms. Faded land is not explored yet.", sx, ly, 326, 15, DIM, 0); double u0 = caves ? 5 : 100; for (int i = 0; u0 * k < 80; i++) u0 *= i % 3 == 1 ? 2.5 : 2; u.rect(sx, y0 + s - 10, (float) (u0 * k), 4, 2, CREAM); u.text(caves && u0 < 1000 ? (int) u0 + " m" : far(u0), sx, y0 + s - 18, 15, CREAM, 0, 0);
    }
    private final Gen.Col col = new Gen.Col();
    private boolean tab(String t, float x, float y, float w, boolean on) { Ui u = m.ui(); if (on) u.panel(x - 2, y - 2, w + 4, 46, 14, 0x604fd0e0, TEAL, 2); return m.button(t, x, y, w, 42, true); }
    /** The chosen place: name, colour, travel, goal and removal. */
    private float chosen(Ui u, float sx, float ty, float bw) {
        Actor a = g.player.a; boolean mine = own && !(sel instanceof Marks.Grave); u.rect(sx - 8, ty - 26, 342, mine ? 232 : 142, 14, 0x40000000);
        if (mine) { sel.name = m.edit("", sel.name, 71, sx, ty - 18, bw * 2 + 8, 24); ty += 46; } else { u.text(sel.name, sx, ty, 22, sel instanceof Marks.Grave ? 0xffd4dcff : CREAM, 0, 1); ty += 22; } u.text(sel instanceof Marks.Grave q ? q.how + " on day " + q.day + ", " + far(Math.hypot(sel.x - a.m.x(), sel.z - a.m.z())) : far(Math.hypot(sel.x - a.m.x(), sel.z - a.m.z())) + " from you", sx, ty, 16, DIM, 0, 0); ty += 14;
        String no = g.creative || own || sel.name.equals("Home") || g.known.contains(Atlas.cell(sel.x, sel.z)) ? null : "You have not been there yet"; if (m.button(no == null ? "Travel there" : no, sx, ty, bw * 2 + 8, 42, no == null)) { Marks.Mark to = sel; String held = g.marks.held(); if (held != null) g.toast(held); else { m.close(); g.marks.go(own || to.exact ? to : arrival(to)); } return ty; } ty += 50; if (m.button("Set as goal", sx, ty, bw, 38, true)) g.mark = new double[]{sel.x, sel.z};
        if (mine) { if (m.button("Remove", sx + bw + 8, ty, bw, 38, true)) { g.marks.own.remove(sel); sel = null; return ty + 74; } ty += 48; for (int i = 0; i < Marks.COLORS.length; i++) { float X = sx + i * 55; if (i == sel.color) u.panel(X - 3, ty - 3, 50, 34, 12, 0, 0xffffffff, 2.5f); u.panel(X, ty, 44, 28, 9, Marks.COLORS[i], 0, 0); if (m.pressed("Colour " + Marks.SHADES[i], X, ty, 44, 28)) sel.color = i; } ty += 62; } else { if (m.button("Close", sx + bw + 8, ty, bw, 38, true)) sel = null; ty += 74; } return ty;
    }
    /** A good place to stand in a village, or in front of a building. */
    private Marks.Mark arrival(Marks.Mark to) {
        Town t = g.world.main.townAt(to.x, to.z, 0); if (t != null && !t.spots.isEmpty()) { double[] q = t.spots.getFirst(); return fixed(to.name, q[0], q.length > 2 ? q[1] : 0, q[q.length - 1], q.length > 2, 5); }
        for (Place p : g.world.main.wellsNear(to.x, to.z, 8)) if (Math.hypot(p.site.x - to.x, p.site.z - to.z) < 4) return fixed(to.name, p.gate[0] + .5, p.gate[1] + .1, p.gate[2] + .5, true, 5);
        for (Place p : g.world.main.standing(to.x, to.z, 8)) if (Math.hypot(p.site.x - to.x, p.site.z - to.z) < 4) { int fx = 0, fz = 1; for (int i = 0; i < p.site.turns; i++) { int n = -fz; fz = fx; fx = n; } double r = p.site.type.reach + 5; return fixed(to.name, to.x + fx * r, 0, to.z + fz * r, false, 5); } return to;
    }
    private void list(Ui u, float sx, float ty, float end) {
        List<Marks.Mark> l = new ArrayList<>(g.marks.graves); l.addAll(g.marks.own); u.text(l.isEmpty() ? "No marks yet. Press [mark] anywhere to set one" : "Your marks", sx, ty, 17, DIM, 0, 0); ty += 12; int fit = Math.max(1, (int) ((end - ty) / 34)); if (m.over(sx, ty, 326, fit * 34) && g.win.wheel != 0) from -= (int) Math.signum(g.win.wheel); from = Math.max(0, Math.min(from, l.size() - fit));
        for (int i = from; i < l.size() && i < from + fit; i++) { Marks.Mark q = l.get(i); boolean o = m.over(sx, ty, 326, 30); u.panel(sx, ty, 326, 30, 9, q == sel ? 0xf0305058 : o ? 0xd0283840 : 0x9018222a, q == sel ? TEAL : 0, q == sel ? 1.6f : 0); u.rect(sx + 9, ty + 9, 12, 12, 6, q.argb()); u.text(q.name, sx + 30, ty + 21, 17, CREAM, 0, 0); u.text(far(Math.hypot(q.x - g.player.a.m.x(), q.z - g.player.a.m.z())), sx + 316, ty + 21, 15, DIM, 1, 0); if (m.pressed("Mark " + q.name, sx, ty, 326, 30)) { sel = q; own = true; cx = q.x; cz = q.z; if (q.exact && caves) down = q.y - g.player.a.m.y(); } ty += 34; }
    }
}
