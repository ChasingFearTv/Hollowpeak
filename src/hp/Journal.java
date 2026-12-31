package hp;

import static hp.Hud.*;

import engine.ui.Ui;
import java.util.*;

/** The three big pages of the hero's menu (character, inventory, journal), and the screens of cauldron, altar and conversation that feed them. */
final class Journal {
    static final String[] PAGES = {"Character", "Inventory", "Journal"}; private static final int[] SCREENS = {Menu.SHEET, Menu.CRAFT, Menu.JOURNAL};
    private static final String[] PARTS = {"Quests", "Notes", "Books", "Enchantments", "Potions", "Cards", "Achievements"};
    private static final int PAPER = 0xfff0e2bc, INKY = 0xff4a3a24, INKY2 = 0xff7a6040, RIM = 0xff8a6a3a;

    private final Menu m; private int part, line; private float scroll, reach; /** The page Tab opens. */ int last = Menu.CRAFT;
    Journal(Menu m) { this.m = m; }
    private Game g() { return m.game(); }
    private Ui u() { return m.ui(); }
    private Player p() { return m.game().player; }

    static boolean page(int screen) { return screen == Menu.SHEET || screen == Menu.CRAFT || screen == Menu.JOURNAL; }
    /** Turns to one of the three pages, keeping a workbench in reach. */ void turn(int i) { m.turn(SCREENS[i]); }
    /** Opens the journal at one of its parts. */ void show(int part) { this.part = part; line = 0; scroll = 0; m.open(Menu.JOURNAL, false); }

    /** The three big tabs above the frame. */
    void tabs(float W, float y) {
        Ui u = u(); float w = 236, x = W / 2 - w * 1.5f - 8; last = m.screen; if (m.screen == Menu.JOURNAL) p().lore.fresh = 0;
        for (int i = 0; i < 3; i++) {
            float q = x + i * (w + 8); boolean on = m.screen == SCREENS[i], o = m.over(q, y, w, 48);
            if (!(on && u.part("tab on", q, y, w, 48, -1)) && !u.part("tab", q, y, w, 48, on || o ? -1 : 0xffc0c0c0)) u.panel(q, y, w, 48, 14, on ? 0xf0305058 : o ? 0xe02c3a42 : 0xe0182026, on ? TEAL : 0x90d9b468, on ? 2.4f : 1.3f); u.text(PAGES[i], q + w / 2, y + 32, 23, on ? TEAL : CREAM, .5f, 1); u.text(String.valueOf(i + 1), q + 18, y + 30, 15, on ? TEAL : DIM, .5f, 0);
            boolean news = i == 0 && p().growth.open > 0 || i == 2 && p().lore.fresh > 0; if (news) u.panel(q + w - 26, y + 17, 13, 13, 6.5f, 0xffffc845, 0xffffffff, 1.5f);
            if (m.pressed(PAGES[i], q, y, w, 48) && !on) turn(i);
        }
    }

    // ------------------------------------------------------------ 1: who the hero is
    void sheet(float W, float H) {
        Ui u = u(); Player p = p(); Actor a = p.a; Growth q = p.growth; float w = Math.min(1420, W - 40), h = 880, x = W / 2 - w / 2, y = H / 2 - h / 2 + 24; m.frame(x, y, w, h, null); tabs(W, y - 58);
        float lx = x + 36, lw = 340; m.figure(lx, y + 34, lw, 560); float cy = y + 634;
        String identity=String.join("  ",a.person.pronouns,a.person.identity).trim();
        u.text(a.person.name, lx, cy, 30, CREAM, 0, 1);
        if(!identity.isEmpty()) u.text(identity,lx,cy-34,Math.min(16,16*lw/Math.max(1,u.width(identity,16,0))),TEAL,0,0); u.text("Level " + q.level, lx + lw, cy, 24, GOLD, 1, 1); cy += 16; u.rect(lx, cy, lw, 9, 4.5f, 0xff202c34); u.rect(lx, cy, (float) (lw * q.share()), 9, 4.5f, GOLD); cy += 30;
        u.text(g().creative ? "Unlimited XP and EP" : q.done() ? "The highest level" : (int) q.xp + " of " + Growth.need(q.level) + " experience", lx, cy, 16, DIM, 0, 0); u.text("Day " + g().day, lx + lw, cy, 16, DIM, 1, 0); cy += 22;
        if (g().creative || q.open > 0) { if (m.button(g().creative || q.open == 1 ? "Level up" : "Level up (" + q.open + ")", lx, cy, lw, 50, true)) { m.open(Menu.LEVEL, false); return; } } else u.text(q.done() ? "Trade cards in towns to change what you can do" : "Next level: health, stamina or magic, and a card", lx, cy + 22, 14, DIM, 0, 0);
        if (m.button("Change looks", lx, y + h - 82, lw, 46, true)) { m.maker.change(); return; }
        // what the hero can do
        float mx = lx + lw + 40, mw = 420, my = y + 58; String[] n = {"Health", "Stamina", "Magic"}; double[] now = {a.hp(), a.f.stamina, p.mana}, top = {a.max(), a.f.maxStamina, p.maxMana()}; int[] col = {0xfff4606e, 0xff8ee04e, 0xff5aa8ff};
        for (int i = 0; i < 3; i++) { u.text(n[i], mx, my, 19, CREAM, 0, 0); u.rect(mx + 92, my - 13, mw - 200, 14, 7, 0xff202c34); u.rect(mx + 92, my - 13, (float) ((mw - 200) * Math.max(0, Math.min(1, now[i] / top[i]))), 14, 7, col[i]); u.text((int) Math.ceil(now[i]) + " / " + (int) top[i], mx + mw, my, 18, col[i], 1, 0); my += 31; }
        my += 16; for (Skill s : Skill.ALL) {
            int v = p.stats[s.ordinal()]; boolean o = m.over(mx, my - 4, mw, 72); u.panel(mx, my - 4, mw, 72, 12, o ? 0xe02c3a42 : 0xa0101619, o ? s.color : 0x40d9b468, 1.3f); u.panel(mx + 10, my + 6, 52, 52, 26, 0xe0121a20, s.color, 2.4f); u.text(String.valueOf(v), mx + 36, my + 41, 24, s.color, .5f, 1);
            u.text(s.title, mx + 78, my + 21, 20, CREAM, 0, 1); String[] e = s.effects(v); u.text(e[0] + ", " + low(e[1]), mx + 78, my + 41, 14, DIM, 0, 0); u.text(e[2], mx + 78, my + 58, 14, DIM, 0, 0); if (o) m.tell(s.title + " " + v, s.about + ". 10 is ordinary. " + p.born[s.ordinal()] + " of your own" + (p.perks.raised(s.ordinal()) > 0 ? ", " + p.perks.raised(s.ordinal()) + " from cards." : ". Cards can raise it."), null); my += 78;
        }
        my += 24; u.text("Right now", mx, my, 20, GOLD, 0, 1); my += 8; List<String[]> l = facts(); float hw = mw / 2; for (int i = 0; i < l.size(); i++) { float fx = mx + i % 2 * hw, fy = my + 20 + i / 2 * 24; u.text(l.get(i)[0], fx, fy, 16, DIM, 0, 0); u.text(l.get(i)[1], fx + hw - 18, fy, 16, CREAM, 1, 0); } my += 20 + (l.size() + 1) / 2 * 24 + 12;
        works(mx, my, mw, y + h - 34);
        m.deck.sheet(mx + mw + 40, y + 34, x + w - 36 - (mx + mw + 40), h - 68);
    }
    private static String low(String s) { return s.substring(0, 1).toLowerCase(Locale.ROOT) + s.substring(1); }
    private List<String[]> facts() {
        Player p = p(); Items.Tool t = p.tool(); ArrayList<String[]> l = new ArrayList<>(); int foes = 0; for (Actor.Kind k : Actor.Kind.values()) if (k.foe()) foes += g().kills[k.ordinal()];
        l.add(new String[]{"Armor", String.format(Locale.ROOT, "%.0f %%", p.armor() * 100)}); l.add(new String[]{"In hand", t == null ? "fists" : String.format(Locale.ROOT, "%.0f damage", t.weapon.damage)});
        l.add(new String[]{"Rare finds", p.luck() > .05 ? String.format(Locale.ROOT, "luck %.1f", p.luck()) : "as usual"}); l.add(new String[]{"Money", String.valueOf(p.bag.count(Items.PESO))});
        l.add(new String[]{"Foes beaten", String.valueOf(foes)}); l.add(new String[]{"Promises kept", String.valueOf(g().quests.past.size())}); return l;
    }
    /** Potions and enchantments that work right now. */
    private void works(float x, float y, float w, float end) {
        Ui u = u(); Lore o = p().lore; ArrayList<Object[]> l = new ArrayList<>(); if (o.rested > 0) l.add(new Object[]{"Well rested  " + clock(o.rested) + ": " + Lore.RESTED_TEXT, 0xffffd880}); for (Brew b : Brew.ALL) if (o.on(b)) l.add(new Object[]{b.title + "  " + clock(o.left(b)), 0xff000000 | b.color}); Items.Tool t = p().tool(); if (t != null) for (Power q : new Power[]{t.power, t.power2}) if (q != Power.NONE) l.add(new Object[]{q.title + ": " + q.about, 0xffc8a8ff});
        for (Wear k : p().a.worn) if (k != null && k.boon != Wear.Boon.NONE) l.add(new Object[]{k.boon.title + ": " + k.boon.about, 0xffa8d8ff}); for (Object[] q : l) { if (y + 18 > end) return; u.panel(x, y + 4, 9, 9, 4.5f, (int) q[1], 0, 0); y=u.wrap((String)q[0],x+18,y+14,w-20,15,CREAM,0)+6; }
    }
    static String clock(double s) { int t = (int) Math.ceil(s); return t / 60 + ":" + (t % 60 < 10 ? "0" : "") + t % 60; }

    // ------------------------------------------------------------ 3: what the hero knows
    void journal(float W, float H) {
        Ui u = u(); float w = Math.min(1420, W - 40), h = 880, x = W / 2 - w / 2, y = H / 2 - h / 2 + 24; m.frame(x, y, w, h, null); tabs(W, y - 58); float bx = x + 28, bw = 232, by = y + 40;
        for (int i = 0; i < PARTS.length; i++) { boolean on = i == part, o = m.over(bx, by, bw, 50); u.panel(bx, by, bw, 50, 13, on ? 0xf0305058 : o ? 0xe02c3a42 : 0xb0182026, on ? TEAL : 0x60d9b468, on ? 2.2f : 1.2f); u.text(PARTS[i], bx + 20, by + 32, 20, on ? TEAL : CREAM, 0, 0); u.text(count(i), bx + bw - 14, by + 32, 15, DIM, 1, 0); if (m.pressed("Part " + PARTS[i], bx, by, bw, 50)) { part = i; line = 0; scroll = 0; } by += 58; }
        float cx = bx + bw + 20, cw = x + w - 30 - cx; switch (part) { case 0 -> quests(cx, y + 40, cw, h - 74); case 1 -> notes(cx, y + 40, cw, h - 74); case 2 -> books(cx, y + 40, cw, h - 74); case 3 -> runes(cx, y + 40, cw, h - 74); case 4 -> brews(cx, y + 40, cw, h - 74); case 6 -> achievements(cx,y+40,cw,h-74); default -> all(cx, y + 40, cw, h - 74); }
    }
    private void achievements(float x,float y,float w,float h){
        Ui u=u(); Game g=g();
        int n=Achievement.earned(g), total=Achievement.ALL.length;
        u.text("Achievements",x,y+28,31,GOLD,0,1);
        u.text(n+" of "+total+" earned",x+w-12,y+26,19,TEAL,1,0);
        u.rect(x,y+46,w-12,6,3,0x802c5360);
        if(n>0)u.rect(x,y+46,(w-12)*n/total,6,3,TEAL);
        u.text(g.creative?"Creative mode tracks achievements without awarding XP.":
               "Earn each reward once in this world. XP shown before bonuses.",x,y+82,17,CREAM,0,0);
        y+=104;h-=104;
        int cols=w>=890?2:1;
        float gap=12,rh=96,sw=(w-14+gap)/cols-gap,tall=((total+cols-1)/cols)*rh;
        if(m.over(x,y,w,h))scroll-=(float)g.win.wheel*rh;
        scroll=Math.clamp(scroll,0f,Math.max(0f,tall-h));
        u.clip(x,y,w,h);
        for(int i=0;i<total;i++){
            float px=x+i%cols*(sw+gap),py=y+i/cols*rh-scroll;
            if(py+rh<y || py>=y+h)continue;
            Achievement a=Achievement.ALL[i];boolean earned=g.done.contains(a.key());
            u.panel(px,py,sw,rh-10,11,earned?0xe0224149:0x90101c27,earned?TEAL:0x60668289,1.5f);
            u.ring(px+41,py+43,28,2,1,earned?GOLD:0x80658289,INK);
            u.icon(g.gear.icon(a.icon()),px+19,py+21,44,earned?-1:0xaab6c8cb);
            float size=Math.min(22,22*(sw-193)/Math.max(1,u.width(a.title(),22,1)));
            u.text(a.title(),px+84,py+34,size,earned?GOLD:CREAM,0,1);
            u.text(a.task(),px+84,py+62,17,earned?CREAM:DIM,0,0);
            u.text(a.xp()+" XP",px+sw-15,py+33,18,GOLD,1,0);
            u.text(earned?"Earned":"Locked",px+sw-15,py+61,16,earned?TEAL:DIM,1,0);
        }
        u.noClip();
        if(tall>h)u.rect(x+w-5,y+scroll*h/tall,4,h*h/tall,2,GOLD);
    }
    private String count(int i) { Lore l = p().lore; return switch (i) { case 0 -> String.valueOf(g().quests.open.size() + 1); case 1 -> String.valueOf(noted().size()); case 2 -> l.books.size() + " / " + Book.ALL.length; case 3 -> l.runes() + " / " + (Power.values().length + Wear.Boon.values().length - 2); case 4 -> l.brews() + " / " + Brew.ALL.length; case 6 -> Achievement.earned(g())+" / "+Achievement.ALL.length; default -> { int n = 0; for (Perk k : Perk.ALL) if (p().perks.has(k)) n++; yield n + " / " + Perk.ALL.length; } }; }

    private record Row(String title, String sub, int color, boolean head, Object of) { }
    /** A list on the left whose chosen line is shown beside it. Returns the chosen row. */
    private Row list(List<Row> l, float x, float y, float w, float h) {
        Ui u = u(); if (l.isEmpty()) return null; while (line < l.size() && l.get(line).head) line++; if (line >= l.size()) { line = 0; while (line < l.size() - 1 && l.get(line).head) line++; } float all = 0; for (Row r : l) all += r.head ? 44 : 64; if (m.over(x, y, w, h)) scroll -= (float) g().win.wheel * 70; scroll = Math.max(0, Math.min(Math.max(0, all - h), scroll));
        float q = y - scroll; u.clip(x - 3, y - 3, w + 6, h + 6); for (int i = 0; i < l.size(); i++) {
            Row r = l.get(i); float rh = r.head ? 44 : 64; if (q > y - rh && q < y + h) { if (r.head) u.text(r.title, x + 2, q + 32, 20, GOLD, 0, 1); else { boolean on = i == line, o = m.over(x, y, w, h) && m.over(x, q, w, 58); u.panel(x, q, w, 58, 12, on ? 0xf0305058 : o ? 0xe02c3a42 : 0xa0101619, on ? TEAL : 0x40d9b468, on ? 2 : 1.2f); u.panel(x + 14, q + 23, 12, 12, 6, r.color, 0, 0);
                u.text(r.title, x + 40, q + 25, Math.min(19, 19 * (w - 54) / u.width(r.title, 19, 0)), on ? TEAL : CREAM, 0, 0); u.text(r.sub, x + 40, q + 46, Math.min(15, 15 * (w - 54) / Math.max(1, u.width(r.sub, 15, 0))), DIM, 0, 0); if (o && m.pressed(r.title, x, q, w, 58)) line = i; } } q += rh;
        } u.noClip(); if (all > h) { float k = h * h / all; u.rect(x + w + 8, y + (h - k) * scroll / (all - h), 4, k, 2, 0x80d9b468); } return l.get(Math.min(line, l.size() - 1));
    }
    /** A sheet of paper with a title and text. Long texts scroll. */
    private float paper(String title, String sub, String text, float x, float y, float w, float h, float room) {
        Ui u = u(); u.shadow(x, y + 5, w, h, 14, 20, 0x90000000); u.panel(x, y, w, h, 12, PAPER, RIM, 2.6f); u.panel(x + 11, y + 11, w - 22, h - 22, 6, 0, 0x608a6a3a, 1.3f); float sz = Math.min(31, 31 * (w - 80) / Math.max(1, u.width(title, 31, 1))); u.text(title, x + w / 2, y + 60, sz, 0xff4a3418, .5f, 1); u.text(sub, x + w / 2, y + 86, 17, INKY2, .5f, 0); u.rect(x + w / 2 - 80, y + 100, 160, 2, 1, 0x808a6a3a);
        float top = y + 116, hh = h - 134 - room; if (m.over(x, top, w, hh)) reach -= (float) g().win.wheel * 60; reach = Math.max(0, Math.min(Math.max(0, tall - hh), reach)); u.clip(x, top, w, hh); float ty = top + 26 - reach; for (String s : text.split("\n")) ty = u.wrap(s, x + 46, ty, w - 92, 21, INKY, 0) + 16; u.noClip(); tall = ty + reach - top + 10; return ty;
    }
    private float tall; private Object shown;
    private void fresh(Object o) { if (o != shown) { shown = o; reach = 0; tall = 0; } }

    private void quests(float x, float y, float w, float h) {
        Ui u = u(); Quests q = g().quests; ArrayList<Row> l = new ArrayList<>(); Leaves f = g().leaves; l.add(new Row("The long story", "", 0, true, null)); l.add(new Row("The Foreman's Leaves", f.task(), 0xffc8a8ff, false, f)); if (!q.open.isEmpty()) l.add(new Row("Promises", "", 0, true, null)); for (Quests.Quest k : q.open) l.add(new Row(k.ask.title, q.task(k), q.ready(k) ? GREEN : k == q.tracked ? TEAL : GOLD, false, k));
        String next = g().nextGoal(); if (next != null) { l.add(new Row("First steps", "", 0, true, null)); int n = 0; for (String[] s : Game.GOALS) if (!g().done.contains(s[0]) && n++ < 4) l.add(new Row(s[1], "Teaches you the ways of this world", CREAM, false, s)); } if (!q.past.isEmpty()) l.add(new Row("Promises kept", "", 0, true, null)); for (int i = q.past.size() - 1; i >= 0; i--) { Quests.Past k = q.past.get(i); l.add(new Row(k.title(), k.giver() + ", " + k.home(), 0xff7a8a80, false, k)); }
        float lw = w * .42f; Row r = list(l, x, y, lw, h); float px = x + lw + 26, pw = w - lw - 26; if (r == null) return; fresh(r.of); switch (r.of) {
            case Quests.Quest k -> { String pay = k.ask.job == Job.CHILD ? "one pesoGem, and it is all they have" : Peso.say(k.pay); paper(k.ask.title, k.giver + " from " + k.home + ", day " + k.day, k.text() + "\n" + q.task(k) + ".\nThanks: " + pay + (k.ask.job == Job.CHILD ? "." : ", and " + low(gift(k.ask.job)) + "."), px, y, pw, h, 76); boolean way = q.to(k) != null; if (m.button(k == q.tracked ? "Shown on the display" : "Follow this", px + 34, y + h - 78, 250, 48, k != q.tracked || way)) q.guide(k); if (m.button("Take it back", px + pw - 224, y + h - 78, 190, 48, true)) q.drop(k); }
            case Leaves k -> { StringBuilder s = new StringBuilder(k.about()); if (k.paid) s.append("\nThe list is done. The hands that built the first wall stand by you now."); else if (k.complete()) s.append("\nMake peace in ").append(Leaves.DEBT).append(" old places: bring each of them what was taken. The old pages there say what it is."); else s.append("\nIn every old place whose pages you read, another leaf may be waiting."); paper("The Foreman's Leaves", k.task(), s.toString(), px, y, pw, h, 0); }
            case Quests.Past k -> paper(k.title(), "Day " + k.day() + ", for " + k.giver() + " in " + k.home(), "\u201c" + k.thanks() + "\u201d", px, y, pw, h, 0); case String[] s -> paper("First steps", "Ways to live in this world", s[1] + ".", px, y, pw, h, 0); default -> { } }
    }
    private static String gift(Job j) { return switch (j) { case HERBALIST, INNKEEPER, BEEKEEPER -> "A recipe"; case ENCHANTER, STARGAZER -> "An enchantment"; case SMITH, GUARD, ELDER, MINER, MASON, CARPENTER, GUNSMITH -> "Something well made"; case TAILOR, HUNTER -> "Something to wear"; case SCRIBE, BARD -> "A book"; default -> "A friend in town"; }; }

    private List<Row> noted() {
        ArrayList<Row> l = new ArrayList<>(); for (int i = g().delve.notes.size() - 1; i >= 0; i--) { Delve.Note n = g().delve.notes.get(i); l.add(new Row(n.title, "Day " + n.day, 0xffb8505a, false, new String[]{n.title, "Written down on day " + n.day, n.text})); }
        for (String[] s : g().leaves.pages()) l.add(new Row(s[0], "A loose leaf", 0xffc8a8ff, false, new String[]{s[0], "One of the Foreman's leaves", s[1]})); for (var e : Spirit.TALES.entrySet()) if (p().perks.has(e.getKey())) l.add(new Row(e.getKey().title, "Who stands by you", 0xff8cf0e0, false, new String[]{e.getKey().title, "What people tell", e.getValue()})); return l;
    }
    private void notes(float x, float y, float w, float h) { List<Row> l = noted(); if (l.isEmpty()) { empty("Nothing written down yet", "Old pages, loose leaves and what you learn about places and spirits end up here.", x, y, w); return; } float lw = w * .36f; Row r = list(l, x, y, lw, h); String[] s = (String[]) r.of; fresh(s[0] + s[2]); paper(s[0], s[1], s[2], x + lw + 26, y, w - lw - 26, h, 0); }
    private void books(float x, float y, float w, float h) {
        Lore k = p().lore; if (k.books.isEmpty()) { empty("You have not read a book yet", "Shelves stand in villages, with scribes and enchanters, and in some old places. [Use>] one to take out its book.", x, y, w); return; } ArrayList<Row> l = new ArrayList<>(); for (Book b : k.books) l.add(new Row(b.title, b.teaches() != null ? b.teaches() : b.author, b.brew != null ? 0xff000000 | b.brew.color : b.teaches() != null ? 0xffc8a8ff : GOLD, false, b));
        float lw = w * .40f; Row r = list(l, x, y, lw, h); Book b = (Book) r.of; fresh(b); paper(b.title, b.author, b.text + (b.teaches() == null ? "" : "\n" + b.teaches() + "."), x + lw + 26, y, w - lw - 26, h, 0);
    }
    private void empty(String a, String b, float x, float y, float w) { u().text(a, x + w / 2, y + 250, 30, CREAM, .5f, 1); u().text(b, x + w / 2, y + 288, 18, DIM, .5f, 0); }

    private void runes(float x, float y, float w, float h) {
        Ui u = u(); Lore l = p().lore; float cw = (w - 20) / 2, rh = 65; u.text("For weapons and tools", x, y + 14, 21, GOLD, 0, 1); u.text("For clothes and armor", x + cw + 20, y + 14, 21, GOLD, 0, 1); int i = 0;
        for (Power k : Power.values()) if (k != Power.NONE) rune(k.title, k.about, l.knows(k), Rune.needs(k), x, y + 30 + i++ * (rh + 6), cw, rh); i = 0; for (Wear.Boon k : Wear.Boon.values()) if (k != Wear.Boon.NONE) rune(k.title, k.about, l.knows(k), Rune.needs(k), x + cw + 20, y + 30 + i++ * (rh + 6), cw, rh);
        u.wrap("These powers are bound at an Enchanter, beside the twenty enchantments that cost Enchantment Points. Books and enchanters teach new ones, and unravelling a thing that was born with one shows how it was made.", x, y + h - 22, w, 16, DIM, 0);
    }
    private void rune(String t, String about, boolean known, int[] need, float x, float y, float w, float h) {
        Ui u = u(); u.panel(x, y, w, h, 12, known ? 0xd01c2a30 : 0x80101619, known ? 0x90c8a8ff : 0x30d9b468, 1.3f); if (!known) { u.text("Not learned yet", x + 74, y + h / 2 + 6, 18, 0x90a9a492, 0, 0); u.text("?", x + 34, y + h / 2 + 11, 32, 0x70a9a492, .5f, 1); return; }
        u.icon(g().gear.icon(need[0]), x + 8, y + 7, h - 14, 0xffffffff); u.label(String.valueOf(need[1]), x + h - 6, y + h - 9, 16, p().bag.count(need[0]) >= need[1] ? GREEN : RED, 1, 0); u.text(t, x + 74, y + 27, 20, CREAM, 0, 1); u.text(about, x + 74, y + 49, Math.min(16, 16 * (w - 86) / u.width(about, 16, 0)), DIM, 0, 0); if (m.over(x, y, w, h)) m.tell(t, about + ". Needs " + need[1] + " " + Items.want(need[0]) + " and pesoGems.", null);
    }
    private void brews(float x, float y, float w, float h) {
        Ui u = u(); float cw = (w - 20) / 2, rh = (h - 40) / 6 - 8; int i = 0; for (Brew b : Brew.ALL) { brew(b, x + i % 2 * (cw + 20), y + i / 2 * (rh + 8), cw, rh); i++; }
        u.text("Brewed in a cauldron: herbalists have one, and you can buy your own from them. Try things out, a failed brew costs nothing.", x, y + h - 6, 16, DIM, 0, 0);
    }
    private void brew(Brew b, float x, float y, float w, float h) {
        Ui u = u(); boolean known = p().lore.knows(b); u.panel(x, y, w, h, 13, known ? 0xd01c2a30 : 0x80101619, known ? 0xb0000000 | b.color : 0x30d9b468, 1.6f); float s = Math.min(76, h - 26); u.icon(g().gear.icon(b.item()), x + 12, y + 12, s, known ? 0xffffffff : 0x70606c78);
        if (!known) { u.text("An unknown brew", x + s + 28, y + 32, 20, DIM, 0, 1); u.wrap("\u201c" + b.hint + "\u201d", x + s + 28, y + 57, w - s - 44, 17, 0xffc8bfa6, 0); return; }
        u.text(b.title, x + s + 28, y + 32, 22, CREAM, 0, 1); u.text(b.time(), x + w - 14, y + 31, 15, GOLD, 1, 0); u.wrap(b.about, x + s + 28, y + 54, w - s - 44, 16, DIM, 0); float ix = x + s + 28, iy = y + h - 44; for (int[] q : b.in) { int have = p().bag.count(q[0]); u.icon(g().gear.icon(q[0]), ix, iy, 34, 0xffffffff); u.text(Math.min(99, have) + "/" + q[1], ix + 38, iy + 23, 16, have >= q[1] ? GREEN : RED, 0, 0); if (m.over(ix, iy, 80, 36)) m.tell(Items.DEF[q[0]].name(), "Needed: " + q[1], null); ix += 104; }
    }
    /** Every card there is; the ones the hero holds are bright. */
    private void all(float x, float y, float w, float h) {
        boolean creative=g().creative;
        if(creative){
            u().text("Click to equip or upgrade     Right-click to remove a rank",x,y+21,18,CREAM,0,0);
            u().text(p().perks.slots.size()+" / "+p().perks.places()+" equipped",x+w-12,y+21,17,GOLD,1,0);
            y+=42;h-=42;
        }
        Ui u = u(); int cols = 8; float gap = 9, S = (w - gap * (cols - 1) - 14) / cols, T = S * 1.08f, tall = ((Perk.ALL.length + cols - 1) / cols) * (T + gap); if (m.over(x, y, w, h)) scroll -= (float) g().win.wheel * 90; scroll = Math.max(0, Math.min(Math.max(0, tall - h), scroll)); u.clip(x - 4, y - 4, w + 8, h + 8); int i = 0; Perk over = null;
        for (Perk c : Perk.ALL) { float px = x + i % cols * (S + gap), py = y + i / cols * (T + gap) - scroll; i++; if (py < y - T || py > y + h) continue; boolean o = m.over(x, y, w, h) && m.over(px, py, S, T); m.deck.tile(c, Math.max(p().perks.all(c), showAll||creative ? 1 : 0), px, py, S, T, o, creative&&p().perks.has(c));
            if(o)over=c;
            if(creative){
                float top=Math.max(py,y), height=Math.min(py+T,y+h)-top;
                if(height<=0)continue;
                boolean get=m.pressed("Equip "+c.title,px,top,S,height),remove=m.second("Remove "+c.title,px,top,S,height);
                if((get||remove)&&p().perks.catalogue(c,remove))g().sound.ui("cloth",.5,1.2);
            } } u.noClip(); u.rect(x + w - 4, y + scroll / tall * h, 4, h * h / tall, 2, 0x80d9b468);
        if (over != null) m.tell(over.title, Deck.about(over, Math.max(1, p().perks.all(over))) + (over.most > 1 ? "  Up to " + over.most + " copies." : ""), over.rarity);
    }
    /** For pictures. */ boolean showAll; void to(float s) { scroll = s; }

    // ------------------------------------------------------------ cauldron
    private final Bag pot = new Bag(3); private String word = ""; private double wordT; private int[] at;
    /** Puts whatever still lies in pot or altar back into the bag. */ void back() { for (Bag b : new Bag[]{pot, slab}) for (int i = 0; i < b.s.length; i++) if (b.s[i] != null) { Items.Stack s = b.s[i]; b.s[i] = null; s.n = p().bag.add(s); if (s.n > 0) g().drop(s, p().a.m.x(), p().a.m.y() + 1, p().a.m.z(), 0, 2, 0); } }
    void cauldron(int x, int y, int z) { at = new int[]{x, y, z}; word = "Put things into the pot and stir, or choose a recipe you know."; m.station(Menu.BREW, pot); g().sound.at("bubble", x, y, z, .7, 1); }
    void altar(int x, int y, int z) { at = new int[]{x, y, z}; word = "Lay a weapon, a tool or something to wear here."; pick = null; pickP = null; pickB = null; m.station(Menu.RUNE, slab); g().sound.at("bell", x, y, z, .4, .8); }

    void brewing(float W, float H) {
        Ui u = u(); Player p = p(); float w = 1360, h = 860, x = W / 2 - w / 2, y = H / 2 - h / 2; m.frame(x, y, w, h, "Cauldron"); float S = 62, gap = 7, bx = x + 40, by = y + h - 4 * (S + gap) - 50, bw = 9 * (S + gap) - gap; m.bag(bx, by, S, gap); u.text("[Extra]-click puts a stack into the pot", bx, y + h - 22, 15, DIM, 0, 0);
        float cx = bx + bw / 2, cy = y + 268; int col = 0x4a6a78; Brew now = null; for (Brew b : Brew.ALL) if (b.fits(pot.s)) now = b; int kinds = 0; for (Items.Stack s : pot.s) if (s != null) kinds++; if (now != null && p.lore.knows(now)) col = now.color; else if (kinds > 0) col = 0x6a7a5a;
        u.panel(cx - 230, cy - 60, 460, 170, 80, 0xff23262c, 0xff5a5f68, 5); u.panel(cx - 246, cy - 82, 492, 60, 30, 0xff2c3038, 0xff6a707a, 4); u.panel(cx - 226, cy - 74, 452, 44, 22, 0xff000000 | col, 0x50ffffff, 1.4f); for (int i = 0; i < 9; i++) { double t = (g().clock * .7 + i * .37) % 1; float r = (float) (3 + 7 * t), qx = cx - 200 + (i * 97 % 400); u.panel(qx - r, cy - 54 - r + (i % 3) * 6, r * 2, r * 2, r, (int) (150 * (1 - t)) << 24 | 0xffffff, 0, 0); }
        for (int i = 0; i < 3; i++) m.cell(pot, i, cx - 1.5f * 84 - 10 + i * 94, cy - 4, 84, false);
        boolean can = kinds > 0; if (m.button("Stir", cx - 100, cy + 128, 200, 52, can)) stir(1); u.text(word, cx, y + 116, Math.min(19, 19 * bw / u.width(word, 19, 0)), GOLD, .5f, 0);
        float rx = bx + bw + 44, rw = x + w - 40 - rx, rh = 58, ry = y + 84; for (Brew b : Brew.ALL) {
            boolean known = p.lore.knows(b), all = true; for (int[] q : b.in) all &= p.bag.count(q[0]) + in(q[0]) >= q[1]; boolean o = m.over(rx, ry, rw, rh); u.panel(rx, ry, rw, rh, 12, o && known ? 0xe02c3a42 : known ? 0xb0182026 : 0x70101619, o && known ? TEAL : known ? 0x90000000 | b.color : 0x30d9b468, 1.5f); u.icon(g().gear.icon(b.item()), rx + 8, ry + 5, 48, known ? 0xffffffff : 0x70606c78);
            if (known) { u.text(b.title, rx + 68, ry + 25, 19, all ? CREAM : DIM, 0, 0); float ix = rx + 68; for (int[] q : b.in) { int have = p.bag.count(q[0]) + in(q[0]); u.icon(g().gear.icon(q[0]), ix, ry + 31, 23, 0xffffffff); u.text(Math.min(99, have) + "/" + q[1], ix + 26, ry + 48, 14, have >= q[1] ? GREEN : RED, 0, 0); ix += 72; } u.text(b.time(), rx + rw - 12, ry + 25, 14, GOLD, 1, 0); if (o) m.tell(b.title, b.about, Rarity.of(b.item())); if (m.pressed("Brew " + b.title, rx, ry, rw, rh)) { if (all) fill(b); else say("You do not have everything for " + b.title + "."); } }
            else u.wrap(b.hint, rx + 68, ry + 25, rw - 78, 15, 0xffa89f88, 0); ry += rh + 4;
        }
    }
    private int in(int id) { int n = 0; for (Items.Stack s : pot.s) if (s != null && Items.fits(id, s.id)) n += s.n; return n; }
    private void say(String s) { word = s; }
    /** Lays out what a known recipe needs. */ private void fill(Brew b) { back(); for (int i = 0; i < b.in.length; i++) { int id = b.in[i][0]; for (Items.Stack q : p().bag.s) if (q != null && q.tool == null && Items.fits(b.in[i][0], q.id) && q.n >= b.in[i][1]) id = q.id; /* the very thing that is taken goes into the pot */ p().bag.take(id == b.in[i][0] || p().bag.count(id) >= b.in[i][1] ? id : b.in[i][0], b.in[i][1]); pot.s[i] = new Items.Stack(id, b.in[i][1]); } say("Everything for " + b.title + " is in the pot."); }
    private void stir(int times) {
        Game g = g(); for (Brew b : Brew.ALL) if (b.fits(pot.s)) { boolean fresh = !p().lore.knows(b); for (int i = 0; i < 3; i++) for (int[] q : b.in) if (pot.s[i] != null && Items.fits(q[0], pot.s[i].id)) { if ((pot.s[i].n -= q[1]) <= 0) pot.s[i] = null; break; }
            Items.Stack s = new Items.Stack(b.item(), Brew.BOTTLES); g.hud.got(s.copy(s.n)); s.n = p().bag.add(s); if (s.n > 0) g.drop(s, p().a.m.x(), p().a.m.y() + 1, p().a.m.z(), 0, 2, 0); if (fresh) p().lore.learn(b); else p().growth.gain(4); say(fresh ? "You found out how to make " + b.title + "!" : "Two bottles of " + b.title + "."); g.sound.ui("bubble", .7, 1.2); glow(b.color); g.goal("brew"); return; }
        for (Brew b : Brew.ALL) if (b.nearly(pot.s)) { say("It changes colour for a moment. These things belong together, but there is too little of one."); g.sound.ui("bubble", .5, .9); return; } int half = 0; for (Brew b : Brew.ALL) { int k = 0, n = 0; for (Items.Stack s : pot.s) if (s != null) { n++; for (int[] q : b.in) if (Items.fits(q[0], s.id)) k++; } if (k == n && n < b.in.length) half++; }
        say(half > 0 ? "It smells promising, but something is still missing." : "Nothing happens. You fish everything out again."); g.sound.ui("splash", .35, 1.2);
    }
    private void glow(int c) { if (at == null) return; Game g = g(); for (int i = 0; i < 30; i++) g.fx.add(engine.gfx.Fx.STAR, at[0] + .5 + g.rnd.nextGaussian() * .25, at[1] + .9, at[2] + .5 + g.rnd.nextGaussian() * .25, g.rnd.nextGaussian() * .4, 1.2 + g.rnd.nextDouble(), g.rnd.nextGaussian() * .4, .13, 1.4, 0xff000000 | c, 5, -.2, .7); }

    // ------------------------------------------------------------ altar
    private final Bag slab = new Bag(1); private Power pickP; private Wear.Boon pickB;
    void binding(float W, float H) {
        Ui u = u(); Player p = p(); Lore l = p.lore; float w = 1360, h = 860, x = W / 2 - w / 2, y = H / 2 - h / 2; m.frame(x, y, w, h, null); float S = 62, gap = 7, bx = x + 40, by = y + h - 4 * (S + gap) - 50, bw = 9 * (S + gap) - gap; m.bag(bx, by, S, gap); u.text("[Extra]-click lays a thing in the middle", bx, y + h - 22, 15, DIM, 0, 0);
        float cx = bx + bw / 2, cy = y + 150; u.text("Enchanter", cx, y + 66, 34, CREAM, .5f, 1); u.glow(cx - 130, cy - 65, 260, 0xc8a8ff, .8f, g().clock); m.cell(slab, 0, cx - 65, cy, 130, false); Items.Stack s = slab.s[0]; Items.Tool t = s == null ? null : s.tool; Wear k = s == null ? null : s.wear; if (s != null && t == null && k == null) { word = "Only things that are held or worn can carry an enchantment."; } u.text(word, cx, y + 116, Math.min(19, 19 * bw / u.width(word, 19, 0)), GOLD, .5f, 0);
        if (s != null && (t != null || k != null)) { u.text(s.name(), cx, cy + 162, 22, Rarity.of(s).argb(), .5f, 1); String has = t != null ? (t.power == Power.NONE ? "" : t.power.title) + (t.power2 == Power.NONE ? "" : ", " + t.power2.title) : k.boon == Wear.Boon.NONE ? "" : k.boon.title; u.text(has.isEmpty() ? "" : "Born with: " + has, cx, cy + 187, 17, DIM, .5f, 0);
            String own = Charm.list(Charm.of(s)); if (!rare) { u.wrap(own.isEmpty() ? "" : own, bx, cy + 214, bw, 17, Hud.EP, 0); } else { boolean unknown = t != null ? t.power != Power.NONE && !l.knows(t.power) || t.power2 != Power.NONE && !l.knows(t.power2) : k.boon != Wear.Boon.NONE && !l.knows(k.boon); if (m.button("Unravel", cx - 100, cy + 206, 200, 48, unknown)) { unravel(s); return; } u.text(unknown ? "Destroys it and teaches you how it was made" : has.isEmpty() ? "" : "You already know how this was made", cx, cy + 276, 15, DIM, .5f, 0); } }
        float rx = bx + bw + 44, rw = x + w - 40 - rx, ry = y + 90, rh = 50; int n = 0; float tw = (rw - 12) / 2; if (m.leaf("Enchantments", rx, y + 28, tw, !rare)) rare = false; if (m.leaf("Learned powers", rx + tw + 12, y + 28, tw, rare)) rare = true; if (!rare) { charms(s, rx, y + 88, rw, y + h); return; } ry += 24; boolean wear = k != null; u.text(wear ? "For clothes and armor" : "For weapons and tools", rx, ry - 6, 20, GOLD, 0, 1); ry += 8;
        if (!wear) for (Power q : Power.values()) { if (q == Power.NONE || !l.knows(q)) continue; if (row(q.title, q.about, Rune.needs(q), t == null ? "" : Rune.no(t, q), pickP == q, rx, ry, rw, rh)) pickP = q; ry += rh + 5; n++; } else for (Wear.Boon q : Wear.Boon.values()) { if (q == Wear.Boon.NONE || !l.knows(q)) continue; if (row(q.title, q.about, Rune.needs(q), Rune.no(k, q), pickB == q, rx, ry, rw, rh)) pickB = q; ry += rh + 5; n++; }
        if (n == 0) u.wrap("You know none of these yet. Books teach them, enchanters do, and so does unravelling a thing that carries one.", rx, ry + 26, rw, 18, CREAM, 0);
        float fy = y + h - 150; u.panel(rx, fy, rw, 116, 14, 0xa0101619, 0x50d9b468, 1.3f); boolean picked = wear ? pickB != null && l.knows(pickB) : pickP != null && l.knows(pickP) && t != null; if (!picked) { u.text(s == null ? "Nothing lies in the middle" : "Choose an enchantment", rx + 20, fy + 62, 19, DIM, 0, 0); return; }
        int[] need = wear ? Rune.needs(pickB) : Rune.needs(pickP); int cost = Rune.price(Rarity.of(s), p.stats), have = p.bag.count(need[0]), money = p.bag.count(Items.PESO); String no = wear ? Rune.no(k, pickB) : Rune.no(t, pickP); u.text(wear ? pickB.title : pickP.title, rx + 20, fy + 34, 22, CREAM, 0, 1);
        if (no != null) { u.text(no, rx + 20, fy + 72, 18, RED, 0, 0); return; } u.icon(g().gear.icon(need[0]), rx + 18, fy + 50, 46, 0xffffffff); u.text(Math.min(999, have) + "/" + need[1], rx + 70, fy + 80, 18, have >= need[1] ? GREEN : RED, 0, 0); u.icon(g().gear.icon(new Items.Stack(Items.PESO, cost)), rx + 140, fy + 50, 46, 0xffffffff); u.text(Math.min(9999, money) + "/" + cost, rx + 192, fy + 80, 18, money >= cost ? GREEN : RED, 0, 0);
        if (m.button("Bind", rx + rw - 170, fy + 34, 150, 52, g().creative || have >= need[1] && money >= cost)) { if (!g().creative) { p.bag.take(need[0], need[1]); p.bag.take(Items.PESO, cost); } slab.s[0] = wear ? Rune.enchant(k, pickB) : Rune.enchant(t, pickP); say("It holds. " + slab.s[0].name() + "."); g().sound.ui("spell_soft", .8, 1.1); g().sound.ui("goal", .4, .9); glow(0xc8a8ff); p.growth.gain(20); g().goal("enchant"); }
    }
    private boolean rare; private Charm pick; /** What lies in the Enchanter, for tests. */ public Items.Stack lies() { return slab.s[0]; }
    /** The twenty enchantments: those that suit the thing in the middle can be chosen and raised level by level. */
    private void charms(Items.Stack s, float x, float y, float w, float end) {
        Ui u = u(); Player p = p(); Growth q = p.growth; boolean any = s != null && (s.tool != null || s.wear != null); byte[] on = any ? Charm.of(s) : new byte[Charm.LIST.length]; float cw = (w - 10) / 2, rh = 50; int i = 0; if (any && pick != null && !pick.fits(s)) pick = null;
        for (Charm c : Charm.LIST) {
            float cx = x + i % 2 * (cw + 10), cy = y + i / 2 * (rh + 6); i++; boolean fit = !any || c.fits(s), o = m.over(cx, cy, cw, rh), me = pick == c; int l = on[c.ordinal()]; u.panel(cx, cy, cw, rh, 11, me ? 0xf0305058 : o ? 0xe02c3a42 : 0xb0182026, me ? TEAL : 0x60c8a8ff, me ? 2.2f : 1.2f);
            badge(c, cx + 6, cy + 5, 40, fit); u.text(c.title, cx + 56, cy + 22, 17, fit ? CREAM : DIM, 0, 0); for (int k = 0; k < c.top; k++) u.rect(cx + 56 + k * 20, cy + 32, 15, 7, 3.5f, k < l ? c.color : 0xff2c3840); if (l > 0) u.text(Charm.ROMAN[l], cx + cw - 12, cy + 31, 19, c.color, 1, 1);
            if (o && !fit) m.tell(c.title, "For: " + c.on.label + ".", null); if (m.pressed("Charm " + c.title, cx, cy, cw, rh) && fit) pick = c;
        }
        float fy = end - 172; u.panel(x, fy, w, 138, 14, 0xa0101619, 0x50d9b468, 1.3f); u.text("You have " + (g().creative ? "\u221e" : String.valueOf((int) q.ep)) + " Enchantment Points", x + 20, fy + 124, 16, Hud.EP, 0, 1);
        if (pick == null) { u.text(any ? "Choose an enchantment" : "Lay something in the middle, then choose", x + 20, fy + 44, 19, DIM, 0, 0); return; }
        int l = on[pick.ordinal()]; badge(pick, x + 16, fy + 14, 62, true); u.text(pick.title + (l < pick.top ? " " + Charm.ROMAN[l + 1] : " " + Charm.ROMAN[l]), x + 94, fy + 34, 22, CREAM, 0, 1); u.text(pick.on.label, x + w - 18, fy + 32, 15, DIM, 1, 0); u.wrap((l > 0 && l < pick.top ? "Now: " + pick.text(l) + ". Next: " : "") + pick.text(Math.min(pick.top, l + 1)), x + 94, fy + 60, w - 110, 16, 0xffd8d0b8, 0);
        if (!any) return; if (l >= pick.top) { u.text("Highest level", x + w - 20, fy + 118, 18, GOLD, 1, 0); return; }
        int cost = pick.cost(l + 1, p.stats); boolean can = g().creative || (int) q.ep >= cost; u.text(cost + " EP", x + w - 190, fy + 119, 20, can ? GREEN : RED, 1, 1);
        if (m.button("Enchant", x + w - 172, fy + 88, 156, 42, can) && q.pay(cost)) { Charm.put(s, pick, l + 1); say(pick.title + " " + Charm.ROMAN[l + 1] + " holds."); g().sound.ui("spell_soft", .8, 1.1); g().sound.ui("goal", .4, .9); glow(pick.color); g().goal("enchant"); p.limits(); }
    }
    /** The picture of an enchantment from art/enchantments; until there is one, a plain disc with its first letters stands in. */
    private void badge(Charm c, float x, float y, float s, boolean on) { Ui u = u(); int i = g().gear.icon(c); if (i > 0) { u.icon(i, x, y, s, on ? 0xffffffff : Menu.DULL); return; } u.panel(x, y, s, s, s / 2, 0xe0121a20, on ? c.color : 0x60808890, 2); if (i < 0) u.text(c.title.substring(0, 2), x + s / 2, y + s * .66f, s * .42f, on ? c.color : 0x80a0a8b0, .5f, 1); }
    private boolean row(String t, String about, int[] need, String no, boolean on, float x, float y, float w, float h) {
        Ui u = u(); boolean ok = no == null || no.isEmpty(), o = m.over(x, y, w, h); u.panel(x, y, w, h, 11, on ? 0xf0305058 : o ? 0xe02c3a42 : 0xb0182026, on ? TEAL : 0x60c8a8ff, on ? 2.2f : 1.2f); u.icon(g().gear.icon(need[0]), x + 6, y + 5, 40, ok ? 0xffffffff : Menu.DULL); u.text(t, x + 56, y + 22, 18, ok ? CREAM : DIM, 0, 0); u.text(about, x + 56, y + 41, Math.min(14, 14 * (w - 66) / u.width(about, 14, 0)), DIM, 0, 0); if (o && !ok) m.tell(t, no + ".", null); return m.pressed("Rune " + t, x, y, w, h);
    }
    private void unravel(Items.Stack s) { Lore l = p().lore; slab.s[0] = null; if (s.tool != null) { l.learn(s.tool.power); l.learn(s.tool.power2); } else l.learn(s.wear.boon); say("Thread by thread it comes apart, and you see how it was done."); glow(0xc8a8ff); g().sound.ui("spell_blink", .6, .9); }

    // ------------------------------------------------------------ what people ask for, and what they teach
    /** The part of a conversation that is not trade. */
    void talk(Mob o, float x, float y, float w, float h) {
        Ui u = u(); Quests q = g().quests; Quests.Quest have = q.at(o), offer = have == null ? q.offer(o) : null; float ty = y; if (said != null && saidBy == o) { u.panel(x, y, w, 104, 14, 0xc0243c30, GREEN, 1.6f); u.wrap("\u201c" + said + "\u201d", x + 22, y + 36, w - 44, 19, CREAM, 0); ty += 118; }
        if (have != null) { boolean here = q.here(o, have); u.panel(x, ty, w, 176, 14, 0xb01a252c, here ? GREEN : 0x70d9b468, here ? 2.2f : 1.3f); u.text(have.ask.title, x + 22, ty + 36, 23, CREAM, 0, 1); u.text(q.task(have), x + 22, ty + 64, 17, here ? GREEN : GOLD, 0, 0); if (have.ask.kind == Ask.Kind.BRING) for (int i = 0; i < 1; i++) { u.icon(g().gear.icon(have.ask.what), x + 20, ty + 78, 74, 0xffffffff); u.text(q.have(have) + " of " + have.ask.n, x + 104, ty + 124, 20, here ? GREEN : CREAM, 0, 0); } else u.wrap(here ? have.ask.kind == Ask.Kind.CARRY ? "You have something for them from " + have.giver + "." : "It is done. Tell them." : "They are counting on you.", x + 22, ty + 100, w - 250, 17, DIM, 0);
            if (m.button(have.ask.kind == Ask.Kind.CARRY ? "Hand it over" : have.ask.kind == Ask.Kind.BRING ? "Give" : "Tell them", x + w - 210, ty + 106, 188, 50, here)) { String s = q.finish(o, have); if (s != null) { said = s; saidBy = o; } } ty += 190; }
        else if (offer != null) { u.panel(x, ty, w, 236, 14, 0xb01a252c, GOLD, 1.8f); u.text(offer.ask.title, x + 22, ty + 36, 23, GOLD, 0, 1); u.wrap("\u201c" + offer.text() + "\u201d", x + 22, ty + 66, w - 44, 18, CREAM, 0); u.icon(g().gear.icon(new Items.Stack(Items.PESO, offer.pay)), x + 18, ty + 184, 36, 0xffffffff); u.text(offer.ask.job == Job.CHILD ? "1, and it is all they have" : offer.pay + ", and " + low(gift(offer.ask.job)), x + 60, ty + 209, 17, 0xffa8e8c0, 0, 0); if (m.button("I will do it", x + w - 210, ty + 174, 188, 48, true)) q.accept(o, offer); ty += 250; }
        else if (said == null || saidBy != o) { u.text(q.open.size() >= Quests.MOST ? "You have promised enough for now." : "They need nothing today.", x + w / 2, ty + 40, 18, DIM, .5f, 0); ty += 66; }
        if (o.tame != null) { u.text(o.tame.stay ? "Waits here for you" : "Travels with you", x + 22, ty + 38, 19, CREAM, 0, 0); if (m.button(o.tame.stay ? "Come along" : "Wait here", x + w - 410, ty + 10, 188, 46, true)) { o.tame.stay = !o.tame.stay; o.hx(o.m.x()); o.hy(o.m.y()); o.hz(o.m.z()); if (!o.tame.stay) g().pets.spare(o); m.close(); return; } if (m.button("Go home", x + w - 210, ty + 10, 188, 46, true)) { g().pets.home(o); m.close(); return; } ty += 70; }
        else if (Tame.askable(o)) { String no = Tame.refuse(o); u.text(no == null ? "\u201cAn adventure? I thought you would never ask.\u201d" : "\u201c" + no + "\u201d", x + 22, ty + 38, 17, no == null ? CREAM : DIM, 0, 0); if (no == null && m.button("Join me", x + w - 210, ty + 10, 188, 46, true)) { g().pets.join(o); m.close(); return; } ty += 70; }
        lesson(o, x, ty, w);
    }
    private String said; private Mob saidBy; void hello(Mob o) { said = null; saidBy = o; }
    /** Is there something to talk about? */ boolean topic(Mob o) { return g().quests.at(o) != null || g().quests.offer(o) != null; }
    /** Herbalists and enchanters teach their friends, for money and one thing at a time. */
    private void lesson(Mob o, float x, float y, float w) {
        Ui u = u(); if (o.job() != Job.HERBALIST && o.job() != Job.ENCHANTER) return; Lore l = p().lore; Object what = l.lesson(o); int cost = (int) Math.round((o.job() == Job.HERBALIST ? 70 : 140) * Skill.price(p().stats)); u.panel(x, y, w, 84, 14, 0xb01a252c, 0x80c8a8ff, 1.3f);
        if (o.trust() < 2) { u.text("\u201cI teach people I know. Trade with me, or help me, and ask again.\u201d", x + 22, y + 49, 17, DIM, 0, 0); return; } if (what == null) { u.text("\u201cI have nothing left to teach you.\u201d", x + 22, y + 49, 17, DIM, 0, 0); return; } boolean again = g().done.contains("lesson " + o.npcKey() + " " + g().day / 2);
        String t = what instanceof Brew b ? "Recipe: " + b.title : what instanceof Power q ? "Enchantment: " + q.title : "Enchantment: " + ((Wear.Boon) what).title, a = what instanceof Brew b ? b.about : what instanceof Power q ? q.about : ((Wear.Boon) what).about; u.text(t, x + 22, y + 36, 20, CREAM, 0, 1); u.text(again ? "Let it settle first. Come back in a day or two." : a, x + 22, y + 60, Math.min(16, 16 * (w - 260) / u.width(a, 16, 0)), DIM, 0, 0);
        if (m.button("Learn, " + cost, x + w - 210, y + 18, 188, 48, !again && (g().creative || p().bag.count(Items.PESO) >= cost))) { if (!g().creative) p().bag.take(Items.PESO, cost); g().done.add("lesson " + o.npcKey() + " " + g().day / 2); if (what instanceof Brew b) l.learn(b); else if (what instanceof Power q) l.learn(q); else l.learn((Wear.Boon) what); o.act(engine.anim.Gesture.EXPLAIN); o.say(2); g().sound.ui("coin", .5, 1); }
    }
}
