package hp;

import static hp.Hud.*;

import engine.ui.Ui;
import java.util.*;

/** The hero's cards on the screen: the places on the character page, the ones put aside, and trading them with villagers. */
final class Deck {
    private final Menu m; private boolean aside; private Perk mine, theirs; private Mob with; private float scroll;
    Deck(Menu m) { this.m = m; }
    private Ui u() { return m.ui(); } private Game g() { return m.game(); } private Perks k() { return g().player.perks; }

    /** The places for cards: how many can be used depends on the level. */
    void sheet(float x, float y, float w, float h) {
        Ui u = u(); Perks k = k(); int free = k.places(); int cols = 5, rows = Perk.SLOTS / cols; float gap = 8, S = (w - gap * (cols - 1)) / cols, T = (h - 84 - gap * (rows - 1)) / rows; Perk over = null;
        String[] t = {"Carried  " + k.slots.size() + " / " + free, "Put aside  " + k.box.size()}; for (int i = 0; i < 2; i++) { float q = x + i * 222; boolean on = aside == (i == 1), o = m.over(q, y - 4, 212, 40); u.panel(q, y - 4, 212, 40, 12, on ? 0xf0305058 : o ? 0xe02c3a42 : 0xb0182026, on ? TEAL : 0x50d9b468, on ? 2.2f : 1.2f); u.text(t[i], q + 106, y + 23, 19, on ? CREAM : DIM, .5f, 0); if (m.pressed(i == 0 ? "Carried" : "Put aside", q, y - 4, 212, 40)) aside = i == 1; }
        List<Perk> l = List.copyOf(aside ? k.box : k.slots);
        for (int i = 0; i < Perk.SLOTS; i++) {
            float px = x + i % cols * (S + gap), py = y + 48 + i / cols * (T + gap); Perk c = i < l.size() ? l.get(i) : null;
            if (c == null) { boolean shut = !aside && i >= free; u.panel(px, py, S, T, 14, shut ? 0x40080b0d : 0x60101619, shut ? 0x18d9b468 : 0x30d9b468, 1.2f); if (shut && i % 5 == 2) u.text("Level " + Perks.opens(i), px + S / 2, py + T / 2 + 6, 16, 0x90d9b468, .5f, 0); continue; }
            boolean o = m.over(px, py, S, T), used = c == k.art || c == k.guardian, pick = c.way == Perk.Way.ART || c.way == Perk.Way.SPIRIT; tile(c, k.all(c), px, py, S, T, o, used && !aside); if (o) over = c;
            if (aside) { if (m.pressed("Card " + c.title, px, py, S, T)) { if (k.raise(c)) g().sound.ui("cloth", .5, 1.2); else { g().sound.ui("nope", .5, 1); g().toast("All " + free + " places are taken. Put another card aside first"); } } }
            else if (pick && m.pressed("Card " + c.title, px, py, S, T)) { if (c.way == Perk.Way.ART) k.art = c; else k.pick(c); g().sound.ui("cloth", .4, 1.3); }
            else if (m.second("Card " + c.title, px, py, S, T)) { if (g().fighting()) { g().sound.ui("nope", .5, 1); g().toast("Not in the middle of a fight"); } else { k.lay(c); g().sound.ui("cloth", .5, .9); } }
        }
        if (over != null) { int c = k.all(over); m.tell(over.title, about(over, c) + (over.most > 1 ? "  You have " + c + " of " + over.most + "." : "") + (aside ? "  Rests until you click it." : (over == k.art ? "  Ready on [ability]." : over == k.guardian ? "  Stands by you." : over.way == Perk.Way.ART ? "  Click to put it on [ability]." : over.way == Perk.Way.SPIRIT ? "  Click to call this one." : "") + "  Right-click puts it aside."), over.rarity); }
        if(g().creative){if(m.button("All cards",x,y+h-30,w,35,true))m.journal(5);return;}
        u.text(aside ? "These cards do nothing until you carry them again." : "Copies share a place. More places open at levels 15, 25, 35 and 50.", x, y + h - 2, 15, DIM, 0, 0);
    }
    static String about(Perk c, int copies) { String s = c.raises(copies); return c.way.title + ". " + c.says(copies) + (s.isEmpty() || c.way == Perk.Way.SKILL ? "" : ". " + s) + "."; }
    void tile(Perk c, int n, float x, float y, float S, float T, boolean over, boolean used) {
        Ui u = u();
        boolean two = u.width(c.title, 13, 0) > S - 15 && c.title.contains(" ");
        float footer = two ? Math.min(41,T*.41f) : Math.min(33, T * .30f);
        g().hud.paintings.face(u, k(), c, x, y, S, T, T - footer, false, n > 0, over, used);
        if (two) {
            int split=c.title.lastIndexOf(' ', c.title.length()/2 + 2);
            if (split<0) split=c.title.indexOf(' ');
            int color=n>0 || over ? CREAM : 0xffb4b9bc;
            CardArt.heading(u,c.title.substring(0,split),x+S/2,y+T-footer*.5f-2,S-13,14,color,0);
            CardArt.heading(u,c.title.substring(split+1),x+S/2,y+T-footer*.5f+12,S-13,14,color,0);
        } else CardArt.heading(u, c.title, x + S / 2, y + T - footer * .5f + 5, S - 15,
            Math.min(17, footer * .59f), n > 0 || over ? CREAM : 0xffb4b9bc, 0);
        if (n > 1) {
            u.panel(x + S - 37, y + 7, 30, 22, 5, 0xf0091018, CardArt.foil(c), 1.4f);
            u.text("x" + n, x + S - 22, y + 23, 15, CREAM, .5f, 0);
        }
        if (used) {
            u.panel(x + 7, y + 7, 23, 22, 5, 0xff0c3537, TEAL, 1.5f);
            u.rect(x + 14, y + 13.5f, 9, 9, 4.5f, TEAL);
        }
    }

    // ------------------------------------------------------------ trading
    /** pesoGems the hero pays for a card. */ int asks(Mob o, Perk c) { return Math.max(1, (int) Math.round(Shop.worth(c) * 1.3 * g().player.haggle(o))); }
    /** pesoGems a villager gives for one: more when the card is about their own trade. */ int gives(Mob o, Perk c) { return Math.max(1, (int) Math.round(Shop.worth(c) * (o.shop().likes(c) ? .70 : .50) / Math.sqrt(g().player.haggle(o)))); }
    /** What changes hands besides the cards: above 0 the hero pays, below 0 the villager does, as far as the purse goes. */
    int balance(Mob o, Perk get, Perk give) { int v = (get == null ? 0 : asks(o, get)) - (give == null ? 0 : gives(o, give)); return v < 0 ? -Math.min(-v, o.shop().purse) : v; }
    /** Why a deal cannot be made, or null. */
    String no(Mob o, Perk get, Perk give) {
        if (get == null && give == null) return "Choose a card of theirs, one of yours, or both"; if (get == give) return "That would be the same card"; if (get != null && k().all(get) >= get.most) return "You have every copy of " + get.title + " that counts"; if (g().fighting()) return "Not in the middle of a fight";
        int v = balance(o, get, give); return v > 0 && !g().creative && g().player.bag.count(Items.PESO) < v ? "You need " + v + " pesoGems" : get == null && o.shop().purse == 0 ? "They have nothing left to pay with" : null;
    }
    /** One card for another, or for pesoGems. */
    boolean deal(Mob o, Perk get, Perk give) {
        if (no(o, get, give) != null) return false; Shop s = o.shop(); Bag b = g().player.bag; int v = balance(o, get, give); if (v > 0) { if (!g().creative) b.take(Items.PESO, v); s.purse += v; } else if (v < 0) { s.purse += v; Items.Stack q = new Items.Stack(Items.PESO, -v); q.n = b.add(q); if (q.n > 0) g().drop(q, g().player.a.m.x(), g().player.a.m.y() + 1, g().player.a.m.z(), 0, 2, 0); }
        if (give != null) { k().lose(give); s.deck.add(give); } if (get != null) { s.deck.remove(get); boolean room = k().has(get) || k().slots.size() < k().places(); k().give(get); g().toast(get.title + (room ? " is yours" : " is put aside until you have a free place")); } m.dealt(o, s, true, get != null && get.rarity.ordinal() > 3); return true;
    }
    void trade(Mob o, float x, float y, float w, float h) {
        if (o != with) { with = o; mine = theirs = null; scroll = 0; } Ui u = u(); Shop s = o.shop(); Perks k = k(); float gap = 8, half = (w - 26) / 2, bar = 92, gh = h - bar - 34; Perk over = null; boolean his = false;
        u.text("Their cards", x, y + 14, 19, GOLD, 0, 0); u.text("Your cards", x + half + 26, y + 14, 19, GOLD, 0, 0); if (s.deck.isEmpty()) u.text("No cards left. New ones come with new goods.", x, y + 60, 16, DIM, 0, 0);
        int c1 = 4; float S = (half - gap * (c1 - 1)) / c1, T = S * 1.10f; int i = 0;
        for (Perk c : new ArrayList<>(s.deck)) { float px = x + i % c1 * (S + gap), py = y + 28 + i / c1 * (T + gap); if (py + T > y + 28 + gh) break; boolean v = m.over(px, py, S, T); tile(c, 1, px, py, S, T, v, theirs == c); if (v) { over = c; his = true; } if (m.pressed("Their card " + i, px, py, S, T)) theirs = theirs == c ? null : c; i++; }
        ArrayList<Perk> own = new ArrayList<>(k.box); for (Perk c : k.slots) own.add(c); if (mine != null && k.all(mine) == 0) mine = null; if (theirs != null && !s.deck.contains(theirs)) theirs = null; float bx = x + half + 26, tall = (own.size() + c1 - 1) / c1 * (T + gap), top = y + 28; if (m.over(bx, top, half, gh)) scroll -= (float) g().win.wheel * 80; scroll = Math.max(0, Math.min(Math.max(0, tall - gh), scroll)); if (own.isEmpty()) u.text("You hold no cards yet. Every level brings one.", bx, y + 60, 16, DIM, 0, 0); u.clip(bx - 4, top - 4, half + 8, gh + 8); i = 0;
        for (Perk c : own) { float px = bx + i % c1 * (S + gap), py = top + i / c1 * (T + gap) - scroll; boolean in = m.over(bx, top, half, gh), v = in && m.over(px, py, S, T); tile(c, k.all(c), px, py, S, T, v, mine == c); if (v) { over = c; his = false; } m.spot("My card " + i, px + S / 2, py + T / 2); if (v && m.pressed("My card " + i, px, py, S, T)) mine = mine == c ? null : c; i++; } u.noClip(); if (tall > gh) u.rect(bx + half + 2, top + scroll / tall * gh, 4, gh * gh / tall, 2, 0x80d9b468);
        float by = y + h - bar; u.panel(x, by, w, bar, 14, 0xc0121a1f, 0x70d9b468, 1.3f); String no = no(o, theirs, mine); int v = theirs == null && mine == null ? 0 : balance(o, theirs, mine);
        String what = theirs == null && mine == null ? "Nothing chosen yet" : theirs == null ? "You sell " + mine.title : mine == null ? "You buy " + theirs.title : mine.title + "  for  " + theirs.title; u.text(what, x + 20, by + 36, Math.min(22, 22 * (w - 250) / u.width(what, 22, 0)), CREAM, 0, 0);
        boolean all = v < 0 && -v == s.purse; u.text(no != null ? no : v == 0 ? "An even trade" : v > 0 ? "You pay " + v + " pesoGems" : "You get " + -v + " pesoGems" + (all ? ", all they have" : ""), x + 20, by + 68, 17, no != null ? DIM : v > 0 ? GOLD : 0xffa8e8c0, 0, 0);
        if (m.button(theirs != null && mine != null ? "Swap" : mine != null ? "Sell card" : "Buy card", x + w - 200, by + 20, 180, 52, no == null)) { if (deal(o, theirs, mine)) theirs = null; if (mine != null && k.all(mine) == 0) mine = null; }
        if (over != null) { int c = k.all(over); m.tell(over.title, about(over, Math.min(over.most, his ? c + 1 : 1)) + (his ? c > 0 ? "  With this one you have " + (c + 1) + "." : "" : c > 1 ? "  You have " + c + " and give one." : "") + "  " + (his ? "Costs " + asks(o, over) : "Brings " + gives(o, over)) + " pesoGems.", over.rarity); }
    }
}
