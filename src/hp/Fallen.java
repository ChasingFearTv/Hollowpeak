package hp;

import static hp.Hud.*;
import static org.lwjgl.glfw.GLFW.*;

import engine.gfx.Fx;
import engine.ui.Ui;
import java.util.*;

/**
 * What can be taken off somebody who has fallen: the weapon in the hand, every piece of armor and the clothes of people. It is the very thing
 * they fought with, as worn as the fight left it, and it is gone from the body as soon as it is taken. Everybody keeps their underwear.
 */
final class Fallen {
    /** How long a body with something on it lies there, how long after the last piece is gone, and how many may lie around. */
    static final double REST = 180, AFTER = 12; static final int MOST = 14;
    /** One thing on a body: where it sits, for the list, and what happens to the body when it goes. */
    record Piece(String where, Items.Stack stack, Runnable off) { }

    private final Menu m; Mob body; private float scroll;
    Fallen(Menu m) { this.m = m; }

    /** Can this one be searched at all? Children, spirits, helpers and beasts have nothing to take. */
    static boolean may(Actor a) { return a instanceof Mob q && !(Tame.own(a)) && a.f != null && a.ghost <= 0 && (a.person == null || !a.person.child) && !(a instanceof Fiend y && y.young); }
    /** Everything that is still on a body, the weapon first, then from head to foot. */
    static List<Piece> pieces(Actor a) {
        ArrayList<Piece> l = new ArrayList<>(); if (!may(a)) return l;
        if (a.tool != null) l.add(new Piece("In the hand", new Items.Stack(a.tool), () -> a.hold(null)));
        for (Wear.Slot s : Wear.Slot.values()) { int i = s.ordinal(); if (a.worn[i] != null) l.add(new Piece(s.label, new Items.Stack(a.worn[i]), () -> a.worn[i] = null)); }
        if (a.kind == Actor.Kind.FOLK && a.cut == 0 && a.wear.length > 0) l.add(new Piece("Simple hat", plain(a, Wear.Slot.HEAD, (a.tintA & 1) == 0 ? 1 : 0, a.tintB), () -> a.wear = new String[0]));
        if (a.kind == Actor.Kind.FOLK && a.cut > 0) {
            boolean warm = (a.tintA & 1) == 0; /* wool or linen */
            if (a.wear.length > 0) l.add(new Piece("Simple hat", plain(a, Wear.Slot.HEAD, warm ? 1 : 0, a.tintB), () -> a.wear = new String[0]));
            if ((a.bared & Figure.TOP) == 0) l.add(new Piece("Own clothes", plain(a, Wear.Slot.CHEST, warm ? 1 : 0, a.tintA), () -> a.bared |= Figure.TOP));
            if ((a.bared & Figure.TROUSERS) == 0) l.add(new Piece("Own clothes", plain(a, Wear.Slot.LEGS, warm ? 1 : 0, a.tintB), () -> a.bared |= Figure.TROUSERS));
            if ((a.bared & Figure.BOOTS) == 0) l.add(new Piece("Own shoes", plain(a, Wear.Slot.FEET, 2, -1), () -> a.bared |= Figure.BOOTS));
        }
        return l;
    }
    private static Items.Stack plain(Actor a, Wear.Slot s, int made, int dye) { Wear w = new Wear(s, made, Rarity.COMMON, Wear.Boon.NONE); w.dye = dye; w.used = (int) (w.uses() * (.25 + .05 * ((a.tintA >> 3 ^ s.ordinal() * 5) & 7))); return new Items.Stack(w); }
    /** The best rarity on a body, or -1 when nothing is left. */
    static int best(Actor a) { int b = -1; if (a.tool != null) b = a.tool.rarity.ordinal(); for (Wear w : a.worn) if (w != null) b = Math.max(b, w.rarity.ordinal()); if (b < 0 && !pieces(a).isEmpty()) b = 0; return b; }
    /** The fight has left its marks on everything. Called once when somebody falls. */
    static void fell(Actor a) {
        if (!may(a)) { a.hold2(null); Arrays.fill(a.worn, null); return; }
        if (a.tool != null) { Items.Tool t = a.tool.copy(); t.used = (int) (t.uses() * (.30 + a.rnd.nextDouble() * .40)); a.hold2(t); }
        for (int i = 0; i < a.worn.length; i++) if (a.worn[i] != null) { Wear c = a.worn[i].copy(); c.used = Math.max(c.used, (int) (c.uses() * (.30 + a.rnd.nextDouble() * .40))); a.worn[i] = c; }
        if (best(a) >= 0) a.rest(REST);
    }
    /** Old bodies make room for new ones, and those that are searched to the last button do not stay long. */
    static void tidy(Game g) {
        int n = 0; Mob old = null; for (Mob q : g.mobs) if (q.dead() && q.rest() > 9 && q.dieAge() < q.rest()) { n++; if ((old == null || q.dieAge() > old.dieAge()) && !(g.menu.screen == Menu.LOOT && q == g.menu.fallen.body)) old = q; } if (n > MOST && old != null) old.rest(old.dieAge());
    }

    /** Takes one piece. False when the bag has no room. */
    boolean take(Piece p) {
        Game g = m.game(); Player me = g.player; Items.Stack s = p.stack(); boolean own = p.where().startsWith("Own") || p.where().equals("Simple hat");
        Items.Stack c = s.tool != null ? new Items.Stack(s.tool) : new Items.Stack(s.wear); if (me.bag.add(c) > 0) { g.toast("Your bag is full"); g.sound.ui("nope", .5, 1); return false; }
        p.off().run(); double[] at = body.limps.isEmpty() ? body.mid() : body.limps.get(0).r.centre(); g.sound.ui(s.tool != null ? "clang" : s.wear.line() == Wear.Line.PLATE ? "clink" : "cloth", s.tool != null ? .28 : .6, s.tool != null ? 1.5 : .95 + g.rnd.nextDouble() * .15);
        g.fx.burst(Fx.PUFF, 6, at[0], at[1] + .2, at[2], .3, .8, .10, .7, 0x60c8b898, 1, 0); if (Rarity.of(s).ordinal() > 1) g.sound.ui("glitter", .5, 1.1); g.goal("loot");
        /* the dead of a town have friends */
        if (body.civil() && body.road == null && !body.robbed) { body.robbed = true; Mob saw = null; for (Mob o : g.mobs) if (o != body && !o.dead() && o.civil() && o.road == null && o.dist(body) < 18 && o.sees(me.a, 18)) saw = o; if (saw != null && saw.town() != null) { g.renown(saw.town().site, -2); saw.trust(saw.trust() - 2); saw.cry("gasp", 1); saw.act(engine.anim.Gesture.GASP); g.toast(saw.name + " saw you rob the dead. People will talk about it"); } }
        if (best(body) < 0) body.rest(body.dieAge() + AFTER); return true;
    }
    void takeAll() { int n = 0; for (Piece p : pieces(body)) { if (!take(p)) break; n++; } if (n > 0 && pieces(body).isEmpty()) m.close(); }
    void open(Mob b) { body = b; scroll = 0; if (b.kind == Actor.Kind.FOLK && b.cut > 0 && b.person != null) { b.g.cast.bare(b.cut, b.person); b.g.cast.under(b.cut, b.person); } m.open(Menu.LOOT, false); }

    /** The list stands beside the body, so one can see it get lighter. */
    void draw(float W, float H) {
        Game g = m.game(); Ui u = m.ui(); if (body == null || !body.dead() || body.dieAge() > body.rest() || !g.mobs.contains(body)) { m.close(); return; }
        List<Piece> l = pieces(body); float row = 74, w = 560, h = Math.min(H - 60, 178 + Math.max(1, l.size()) * row), x = W - w - Math.max(30, W * .06f), y = H / 2 - h / 2; String n = title(body); m.frame(x, y, w, h, n);
        if (l.isEmpty()) u.text("There is nothing left to take.", x + w / 2, y + 134, 20, DIM, .5f, 0);
        float top = y + 88, space = h - 178; if (l.size() * row > space && m.over(x, top, w, space)) scroll -= (float) g.win.wheel * 60; scroll = Math.max(0, Math.min(scroll, l.size() * row - space)); int i = 0; Piece take = null;
        for (Piece p : l) {
            float cy = top + i++ * row - scroll; if (cy < top - 4 || cy + row > top + space + 6) continue; Items.Stack s = p.stack(); Rarity q = Rarity.of(s); boolean o = m.over(x + 26, cy, w - 52, row - 8);
            u.panel(x + 26, cy, w - 52, row - 8, 12, o ? 0xf0243c42 : 0xc0161e24, o ? TEAL : q == Rarity.COMMON ? 0x50d9b468 : q.argb() & 0xa0ffffff, o ? 2.4f : 1.3f); g.hud.slot(x + 32, cy + 5, 56, s, false);
            String name = s.name(); float size = Math.min(21, 21 * 300 / Math.max(1, u.width(name, 21, 0))); u.text(name, x + 104, cy + 29, size, q == Rarity.COMMON ? CREAM : q.argb(), 0, 0); u.text(p.where() + "  \u00b7  " + (q == Rarity.COMMON ? "" : q.label + "  \u00b7  ") + left(s), x + 104, cy + 52, 15, DIM, 0, 0);
            String[] v = verdict(g, s); if (v != null) { u.text(v[0], x + w - 42, cy + 29, 18, v[1].equals("+") ? TEAL : v[1].equals("-") ? 0xffd88a78 : DIM, 1, 0); u.text(v[2], x + w - 42, cy + 52, 14, DIM, 1, 0); }
            if (o) m.tell(name, Menu.about(s), q); if (m.pressed("Take " + name, x + 26, cy, w - 52, row - 8)) take = p;
        }
        if (take != null) take(take);
        if (m.button("Leave", x + 26, y + h - 74, 150, 50, true)) { m.close(); return; }
        if (m.button("Take everything", x + w - 246, y + h - 74, 220, 50, !l.isEmpty()) || !l.isEmpty() && g.win.pressed(GLFW_KEY_ENTER)) takeAll();
    }
    static String title(Mob b) { return b.name != null && !b.name.isEmpty() ? b.name : "Fallen " + Facts.pretty(b.kind).toLowerCase(); }
    private static String left(Items.Stack s) { int a = s.tool != null ? s.tool.uses() - s.tool.used : s.wear.uses() - s.wear.used, b = s.tool != null ? s.tool.uses() : s.wear.uses(); return Math.round(100f * a / Math.max(1, b)) + "% left"; }
    /** Is it better than what the hero uses now? */
    private static String[] verdict(Game g, Items.Stack s) {
        if (s.wear != null) { Wear now = g.player.a.worn[s.wear.slot.ordinal()]; double d = (s.wear.armor() - (now == null ? 0 : now.armor())) * 100; return new String[]{String.format(Locale.ROOT, "%s%.0f%%", d >= .5 ? "+" : d <= -.5 ? "\u2212" : "\u00b1", Math.abs(d)), d >= .5 ? "+" : d <= -.5 ? "-" : "=", "armor"}; }
        Items.Tool now = g.player.tool(); double d = s.tool.weapon.damage - (now == null || now.type.gun() != s.tool.type.gun() ? 3 : now.weapon.damage); return new String[]{String.format(Locale.ROOT, "%s%.1f", d >= .05 ? "+" : d <= -.05 ? "\u2212" : "\u00b1", Math.abs(d)), d >= .05 ? "+" : d <= -.05 ? "-" : "=", "damage"};
    }
}
