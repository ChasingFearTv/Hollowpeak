package hp;

import static engine.gfx.Gl.*;

import engine.combat.*;
import engine.gfx.*;
import engine.ui.Ui;
import java.nio.ByteBuffer;
import java.util.*;

/** Everything drawn over the world while playing: hearts, stamina, hotbar, map, messages, target bars and damage numbers. */
public final class Hud {
    static final int INK = 0xd8121920, INK2 = 0xb0121920, GOLD = 0xffd9b468, CREAM = 0xfff4ead2, DIM = 0xffa9a492, TEAL = 0xff5fdccb, RED = 0xffe8574a, GREEN = 0xff8fd05a;
    private final Game g; private final Ui u;
    public Actor target; public double targetT; private String toast = "", title = "", sub = "", word = "", goalText = ""; private double toastT, bannerT = -1, wordT, goalT, styleT, hitT, fps, frames, fpsShow; private boolean crit; private Style style; private double lag; Mob attacker; double incoming;
    private double hpShown = 20;
    private static final class Got { Items.Stack s; double t; } private final ArrayList<Got> got = new ArrayList<>(); private final ArrayList<Object[]> alerts = new ArrayList<>();
    private final int map; static final int MAP = 1024; private final HashMap<Long, Chunk> mapped = new HashMap<>(); private double mapT;

    final CardArt paintings;
    Hud(Game g) { this.g = g; u = g.R.ui; map = Gpu.tex(GL_RGBA8, MAP, MAP, 1, GL_LINEAR, GL_REPEAT); u.picture = map; paintings = new CardArt(u); clear(); }
    void clear() { glClearTexImage(map, 0, GL_RGBA, GL_UNSIGNED_BYTE, new byte[0].length == 0 ? (ByteBuffer) null : null); mapped.clear(); got.clear(); alerts.clear(); target = null; bannerT = -1; toastT = 0; wordT = 0; goalT = 0; awards.clear(); awardT=0; }
    public void toast(String s) { toast = s; toastT = 2.6; } public void banner(String t, String s) { title = t; sub = s; bannerT = 0; } public void word(String s) { word = s; wordT = 1.3; }
    private record Award(Achievement badge,boolean pays){}
    private final ArrayDeque<Award> awards=new ArrayDeque<>();
    private double awardT;
    void earned(Achievement a,boolean pays){awards.add(new Award(a,pays));}
    private void award(float y,double dt){
        Award won=awards.peek();
        if(awardT<=0){awardT=4;g.sound.ui("goal",.55,1.14);}
        Achievement a=won.badge();
        u.alpha=(float)Math.min(1,awardT*3);
        float w=374;
        u.panel(26,y,w,76,12,0xf0162936,GOLD,1.6f);
        u.ring(67,y+38,27,2,1,GOLD,INK);
        u.icon(g.gear.icon(a.icon()),47,y+18,40,-1);
        u.text("Achievement unlocked",109,y+28,17,GOLD,0,0);
        if(won.pays())u.text("+"+a.xp()+" XP",26+w-15,y+28,17,TEAL,1,0);
        u.text(a.title(),109,y+57,22,CREAM,0,1);
        u.alpha=1;
        awardT-=dt;
        if(awardT<=0)awards.remove();
    }
    public void goal(String s) { goalText = s; goalT = 4; } public void style(Style s) { style = s; styleT = 3.2; } public void hit(boolean head) { hitT = .22; crit = head; } public void alert(Mob m) { alerts.add(new Object[]{m, 1.1}); }
    public void got(Items.Stack s) { for (Got q : got) if (s.tool == null && q.s.same(s)) { q.s.n += s.n; q.t = Math.max(q.t, 2.4); return; } Got q = new Got(); q.s = s; q.t = 3; got.add(q); if (got.size() > 7) got.remove(0); }

    /** World position to interface coordinates; z is the distance ahead (negative behind the camera). */
    float[] project(double x, double y, double z) { Camera c = g.cam; double dx = x - c.x, dy = y - c.y, dz = z - c.z, cy = Math.cos(c.yaw), sy = Math.sin(c.yaw), cp = Math.cos(c.pitch), sp = Math.sin(c.pitch), r = dx * cy + dz * sy, f = dx * sy * cp + dy * sp - dz * cy * cp, up = -dx * sy * sp + dy * cp + dz * cy * sp, t = Math.tan(c.fov / 2), a = u.w / (double) u.h; return new float[]{(float) (u.w / 2 * (1 + r / Math.max(.01, f) / t / a)), (float) (u.h / 2 * (1 - up / Math.max(.01, f) / t)), (float) f}; }

    private final ArrayList<Mob> near = new ArrayList<>(); private final ArrayList<float[]> tags = new ArrayList<>();
    void slot(float x, float y, float s, Items.Stack q, boolean on) { if (!(on && u.part("slot on", x, y, s, s, -1)) && !u.part("slot", x, y, s, s, -1)) u.panel(x, y, s, s, 10, on ? 0xe02c3a42 : INK2, on ? GOLD : 0x50d9b468, on ? 2.5f : 1.2f); if (q != null) { int r = Rarity.of(q).ordinal(); if (r > 0) { int c = Rarity.at(r).color; u.panel(x + 3, y + 3, s - 6, s - 6, 8, (r > 2 ? 0x38 : 0x20) << 24 | c, (r > 2 ? 0xf0 : 0x90) << 24 | c, r > 2 ? 2 : 1.2f); } stack(x, y, s, q); } }
    /** The picture of an item with the light of its rarity around it. */
    void item(Items.Stack q, float x, float y, float s, int tint) { Rarity r = Rarity.of(q); int cell = g.gear.icon(q); if (r != Rarity.COMMON) u.glow(x - s * .06f, y - s * .06f, s * 1.12f, r.color, r.glow() * (tint >>> 24) / 255f, g.clock + x * .013); u.icon(cell, x, y, s, tint); if (r.ordinal() > 2 && tint >>> 24 > 200) u.shine(cell, x, y, s, r.color, r == Rarity.LEGENDARY ? 1 : .55f, g.clock + (x + y) * .004); }
    // ------------------------------------------------------------ health, stamina and magic power
    /** Ten hearts to a line and two lines. When they are full each further heart gained improves one of them instead: larger, a bolder outline, metal, gold. */
    public static final int LINE = 10, HEARTS = 20; private double stamShown, manaShown, heartPop; private int had = -1, grew;
    /** How often the heart in a slot has been improved when the hero has earned so many; -1 for no heart. */
    public static int stage(int units, int i) { int over = Math.max(0, units - HEARTS); return i >= Math.min(units, HEARTS) ? -1 : over / HEARTS + (i < over % HEARTS ? 1 : 0); }
    /** Draws hearts from a corner; returns the height below them. */
    float gauges(float x, float y, float k, double dt) {
        Actor a = g.player.a; int units = (int) Math.ceil(a.max() / 2 - 1e-6), n = Math.min(units, HEARTS); float s = 33 * k, step = 38 * k, shine = (float) (g.clock * .45 % 3) * 2.4f - 2; if (had >= 0 && units > had) { heartPop = 1; grew = had; } had = units; heartPop = Math.max(0, heartPop - dt * .9);
        double all = 0, left = hpShown / (2.0*units); for (int i = 0; i < n; i++) all += 1 + stage(units, i); boolean low = a.hp() <= Math.max(4, a.max() * .15);
        for (int i = 0; i < n; i++) {
            int q = stage(units, i), v = Math.min(q, 4); double share = (1 + q) / all, fill = Math.max(0, Math.min(1, left / share)); boolean last = left > 0 && left <= share + 1e-9; left -= share; if (fill > .995) fill = 1;
            float z = s * (v > 0 ? 1.13f : 1); if (low && last) z *= (float) (1 + .11 * Math.sin(g.clock * 9)); if (heartPop > 0 && stage(grew, i) != q) z *= (float) (1 + .55 * Math.sin(Math.min(1, heartPop * 1.6) * Math.PI)); float cx = x + (i % LINE + .5f) * step, cy = y + i / LINE * step + step / 2;
            String hv = v == 4 && u.has("heart gold") ? "heart gold" : v == 3 && u.has("heart metal") ? "heart metal" : v < 3 ? "heart" : ""; if (u.has(hv)) { if (!u.image("heart empty", cx - z / 2, cy - z / 2, z, z, 1, -1)) u.image(hv, cx - z / 2, cy - z / 2, z, z, 1, 0x70202028); u.image(hv, cx - z / 2, cy - z / 2, z, z, (float) fill, -1); } else u.heart(cx - z / 2, cy - z / 2, z, (float) fill, v == 4 ? 0xffffc845 : v == 3 ? 0xffe0c8d0 : 0xfff4606e, v == 4 ? 0xff8f5a12 : v == 3 ? 0xff5d687c : 0xff86203a, v >= 2 ? .23f : .12f, v >= 3, shine - i * .10f);
        }
        y += (n + LINE - 1) / LINE * step + 7 * k; return y + 6 * k;
    }
    /** A plain bar; it grows longer with its owner until it is as wide as a line of hearts. */
    /** Stamina and magic power, bold, side by side on top of the experience. */
    private void bars(float x, float y, float w) {
        Player p = g.player; Fighter f = p.a.f; boolean worn = f.tired > 0 || p.sprinting && f.stamina < 20; float gap = 12, half = (w - gap) / 2, old = u.alpha;
        bar("stamina bar", x, y, half, stamShown / Math.max(1, f.maxStamina), worn ? .7f + .3f * (float) Math.sin(p.a.age() * 11) : 1, worn ? RED : 0xff8ee04e, worn); bar("mana bar", x + half + gap, y, half, manaShown / Math.max(1, p.maxMana()), 1, 0xff5aa8ff, false); u.alpha = old;
    }
    private void bar(String name, float x, float y, float w, double now, float light, int c, boolean worn) {
        float h = 15, old = u.alpha, f = (float) Math.max(0, Math.min(1, now)) * w; if (!u.part("bar", x - 4, y - 4, w + 8, h + 8, -1)) u.panel(x - 3, y - 3, w + 6, h + 6, h / 2 + 3, 0xd00c1016, 0xa0d9b468, 1.6f);
        u.alpha = old * light; if (f > 1 && !u.image(name, x, y, w, h, f / w, worn ? 0xffff8070 : -1)) u.rect(x, y, Math.max(f, h), h, h / 2, c); u.alpha = old;
    }
    void stack(float x, float y, float s, Items.Stack q) { float p = s * .07f; item(q, x + p, y + p, s - p * 2, 0xffffffff); if (q.n > 1) u.label(String.valueOf(q.n), x + s - 6, y + s - 7, s * .27f, CREAM, 1, 0); if (q.tool != null && q.tool.used > 0) { float k = 1 - q.tool.used / (float) q.tool.uses(); u.rect(x + 8, y + s - 9, s - 16, 4, 2, 0xa0000000); u.rect(x + 8, y + s - 9, (s - 16) * k, 4, 2, k > .5f ? GREEN : k > .2f ? GOLD : RED); } if (q.wear != null && q.wear.used > 0) { float k = 1 - q.wear.used / (float) q.wear.uses(); u.rect(x + 8, y + s - 9, s - 16, 4, 2, 0xa0000000); u.rect(x + 8, y + s - 9, (s - 16) * k, 4, 2, k > .5f ? GREEN : k > .2f ? GOLD : RED); } }
    private static int nameColor(Items.Stack q) { Rarity r = Rarity.of(q); return r == Rarity.COMMON ? CREAM : r.argb(); } /** Shows the name of the chosen spell for a moment. */ double spellT;

    /** What people say, above their heads; the hero's own words stand at the bottom while looking through their eyes. */
    private void speedLines(float cx, float cy, double strength) {
        for(int i=0;i<36;i++) {
            double phase=(g.clock*(1.55+.19*(i%5))+i*.618034)%1;
            double angle=i*2.399963, x=Math.cos(angle), y=Math.sin(angle);
            double scale=1/Math.max(Math.abs(x),Math.abs(y));
            float dx=(float)(cx*x*scale), dy=(float)(cy*y*scale);
            float r=(float)(.54+.46*phase+.04*(i%3)), len=(float)(.12+.19*phase);
            int alpha=(int)(strength*(116+15*(i%4))*Math.sin(Math.PI*phase));
            u.streak(cx+r*dx,cy+r*dy,len*dx,len*dy,1.32f+.36f*(i%3),(alpha<<24)|0xe4f8ff);
        }
    }
    private void spoken(boolean open) {
        if (open || !g.opt.words) return; List<float[]> full = new ArrayList<>(); for (Voices.Said s : g.voices.now) { if (!s.shown || s.who.dead()) continue; boolean me = s.who == g.player.a; double d = me ? 0 : s.who.dist(g.player.a); if (d > 15) continue; float[] p; if (me && g.player.first) p = new float[]{u.w / 2, u.h - 190, 1}; else p = project(s.who.m.x(), s.who.m.y() + s.who.m.h() + (me ? .30 : .62), s.who.m.z()); if (p[2] < .3) continue;
            float size = (float) Math.max(17, 21 - d * .3), max = 330, wide = 0; List<String> l = new ArrayList<>(); StringBuilder b = new StringBuilder(); for (String w : s.text.split(" ")) { if (b.length() > 0 && u.width(b + " " + w, size, 0) > max) { l.add(b.toString()); b.setLength(0); } if (b.length() > 0) b.append(' '); b.append(w); } l.add(b.toString()); for (String q : l) wide = Math.max(wide, u.width(q, size, 0));
            float lh = size * 1.22f, h = l.size() * lh + 14, x = Math.max(10, Math.min(u.w - wide - 34, p[0] - wide / 2 - 12)), y = p[1] - h - 24; for (int i = 0; i < full.size(); i++) { float[] q = full.get(i); if (x < q[0] + q[2] + 4 && q[0] < x + wide + 28 && y < q[1] + q[3] + 4 && q[1] < y + h + 4) { y = q[1] - h - 5; i = -1; } } y = Math.max(8, y); full.add(new float[]{x, y, wide + 24, h}); u.alpha = (float) (Math.min(1, Math.min(s.left * 3, (s.all - s.left) * 6)) * Math.min(1, (15 - d) / 3)); u.panel(x, y, wide + 24, h, 12, 0xc8141a20, me ? 0x9068c8c0 : 0x70d9b468, 1.2f); for (int i = 0; i < l.size(); i++) u.text(l.get(i), x + 12 + wide / 2, y + 7 + lh * (i + .78f), size, CREAM, .5f, 0); u.alpha = 1; }
    }
    void draw(double dt) {
        frames++; fps += dt; if (fps > .5) { fpsShow = frames / fps; frames = fps = 0; } chart(); if (g.state != Game.PLAY) return; Player p = g.player; Actor a = p.a; Fighter f = a.f; float w = u.w, h = u.h, cx = w / 2, cy = h / 2; boolean open = g.menu.isOpen();
        if(!open && p.rush>.02) speedLines(cx,cy,p.rush);
        // floating things in the world
        g.marks.signs(this); for (double[] n : g.numbers) { float[] s = project(n[0], n[1], n[2]); if (s[2] < .3) continue; float k = (float) Math.min(1, (0.9 - n[4]) * 4), z = (float) ((n[5] == 1 ? 34 : n[5] == 2 ? 31 : n[5] == 3 ? 21 : 25) * (1 + Math.max(0, .15 - n[4]) * 3)); u.alpha = k; String t = n[3] < 1 ? String.format(Locale.ROOT, "%.1f", n[3]) : String.valueOf(Math.round(n[3])); u.label(t, s[0], s[1], z, n[5] == 1 ? 0xffffd25a : n[5] == 2 ? 0xffff9a48 : n[5] == 3 ? 0xff9aabb6 : CREAM, .5f, 0); } u.alpha = 1;
        for (int i = alerts.size() - 1; i >= 0; i--) { Object[] o = alerts.get(i); Mob m = (Mob) o[0]; double t = (double) o[1] - dt; o[1] = t; if (t <= 0 || m.dead()) { alerts.remove(i); continue; } float[] s = project(m.m.x(), m.m.y() + m.m.h() + .45, m.m.z()); if (s[2] > .3) u.label("!", s[0], s[1] - (float) Math.max(0, t - .9) * 60, 46, 0xffffb03a, .5f, 1); }
        // names of the people around, the nearest first; a name that would cover another one stays away
        near.clear(); tags.clear(); if (!open) for (Mob m : g.mobs) if (m.kind == Actor.Kind.FOLK && !m.dead() && m.dist(a) < 9) near.add(m); near.sort((m, o) -> Double.compare(m.dist(a), o.dist(a)));
        for (Mob m : near) { float[] s = project(m.m.x(), m.m.y() + m.m.h() + .42, m.m.z()); if (s[2] > .3) { float half = Math.max(u.width(m.name, 21, 0), u.width(m.job().title, 15, 0)) / 2 + 6; boolean hidden = false; for (float[] q : tags) hidden |= Math.abs(q[0] - s[0]) < q[2] + half && Math.abs(q[1] - s[1]) < 44; if (hidden) continue; tags.add(new float[]{s[0], s[1], half}); u.alpha = (float) Math.min(1, (9 - m.dist(a)) / 2); u.label(m.name, s[0], s[1], 21, CREAM, .5f, 0); u.label(m.job().title, s[0], s[1] + 19, 15, GOLD, .5f, 0); u.alpha = 1; } }
        spoken(open); asks();
        if (open && g.menu.screen != Menu.TRADE) return;
        // hearts and stamina
        hpShown += (a.hp() - hpShown) * Math.min(1, dt * 8); stamShown += (f.stamina - stamShown) * Math.min(1, dt * 14); manaShown += (p.mana - manaShown) * Math.min(1, dt * 10); float under = 30; g.ease.quiet(dt); u.veil = g.ease.shown; if (!g.creative) under = gauges(28, 22, 1, dt); u.veil = 1;
        if (p.breath < 19.5) { float[] s = project(a.m.x() + Math.cos(p.yaw) * .55, a.m.y() + 1.55, a.m.z() + Math.sin(p.yaw) * .55); if (p.first || s[2] < .5) s = new float[]{cx + 60, cy + 40, 1}; if (p.breath < 19.5) u.ring(s[0], s[1], 26, 6, (float) (p.breath / 20), 0xff6ac8ff, 0x90141a20); }
        effects(28, h - 120, p.lore); String next = g.nextGoal(); Quests.Quest vow = g.quests.tracked; float gy = under; if (open) { } else if (!awards.isEmpty()) award(gy,dt); else if (goalT > 0) { goalT -= dt; u.alpha = (float) Math.min(1, goalT * 2); float gw = u.width(goalText, 20, 0) + 60; u.panel(26, gy, gw, 38, 12, INK, TEAL, 1.5f); u.ring(46, gy + 19, 8, 8, 1, TEAL, TEAL); u.text(goalText, 64, gy + 26, 20, TEAL, 0, 0); u.alpha = 1; } else if (vow != null) promise(vow, 26, gy); else if (next != null) { float gw = u.width(next, 18, 0) + 48; u.rect(26, gy, gw, 32, 10, 0x90121920); u.rect(38, gy + 12, 8, 8, 2, GOLD); u.text(next, 56, gy + 22, 18, CREAM, 0, 0); }
        if (g.opt.showFps) u.label(String.format(Locale.ROOT, "%.0f fps   GPU %.1f ms   %.0f%% scale   %d creatures   %d chunks", fpsShow, g.R.gpuMs, g.R.scaleNow * 100, g.mobs.size(), g.world.loaded), 30, h - 24, 17, CREAM, 0, 0);
        // hotbar or build bar
        u.veil = g.ease.shown; float S = 62, gap = 7, bw = 9 * S + 8 * gap, bx = cx - bw / 2, by = h - S - 24; Items.Tool tool = p.tool(); if (g.build.on) buildBar(cx, h); else { if (!g.creative) { learned(bx, by - 14, bw, p.growth); bars(bx, by - 41, bw); } else u.label("Creative    \u221e HP    \u221e Stamina    \u221e Mana    \u221e XP    \u221e EP", cx, by - 17, 18, GOLD, .5f, 0); for (int i = 0; i < 9; i++) { boolean on = i == p.slot; slot(bx + i * (S + gap), by - (on ? 5 : 0), S, p.bag.s[i], on); u.text(String.valueOf(i + 1), bx + i * (S + gap) + 8, by + 17 - (on ? 5 : 0), 13, on ? GOLD : 0x90f4ead2, 0, 0); } if (tool != null && tool.weapon.gun != null) { Gun gun = tool.weapon.gun; String s = gun.reloading >= 0 ? "Reloading" : gun.loaded + " / " + (g.creative ? "\u221e" : String.valueOf(p.bag.count(tool.type == Items.Type.SCATTER ? Items.SHELLS : Items.SHOT))); u.label(s, bx + bw + 26, by + 42, 30, gun.loaded == 0 ? RED : CREAM, 0, 0); } }
        Items.Stack hs = p.held(); if (hs != lastHeld) { lastHeld = hs; heldT = 1.8; } heldT -= dt; styleT -= dt; if (styleT > 0 && style != null) { u.alpha = (float) Math.min(1, styleT * 2); u.label(style.name, cx, by - 110, 30, GOLD, .5f, 1); u.label(style.about, cx, by - 82, 18, CREAM, .5f, 0); u.alpha = 1; } else if (heldT > 0 && hs != null && !g.build.on) { u.alpha = (float) Math.min(1, heldT * 2); float ly = p.growth.open > 0 && !g.creative ? by - 106 : by - 78; u.label(hs.name(), cx, ly, 22, nameColor(hs), .5f, 0); if (tool != null && f.weapon.kind != Weapon.Kind.FISTS) u.label(f.style().name + (tool.weapon.kind.styles.length > 1 ? "   F: change style" : ""), cx, ly - 26, 16, GOLD, .5f, 0); u.alpha = 1; }
        /* spell and magic power, left of the hotbar */
        spellT -= dt; if (p.spell != null && !g.build.on) { Spell sp = p.spell; float r = 33, sx = bx - r - 34, sy = by + S / 2; boolean can = p.mana >= sp.mana; u.panel(sx - r, sy - r, r * 2, r * 2, r, INK2, 0, 0); u.ring(sx, sy, r + 4, 3, 1, can ? 0xff5fb2ff : 0x605fb2ff, 0); u.icon(g.gear.icon(sp.book()), sx - 23, sy - 23, 46, can ? 0xffffffff : 0x80ffffff); double rest = p.rests[sp.ordinal()]; if (rest > 0) { u.panel(sx - r + 2, sy - r + 2, r * 2 - 4, r * 2 - 4, r, 0xa0101820, 0, 0); u.ring(sx, sy, r - 3, 4, (float) (1 - rest / p.resting(sp)), sp.rarity.argb(), 0x40ffffff); if (rest > .9) u.label(String.valueOf((int) Math.ceil(rest)), sx, sy + 9, 25, CREAM, .5f, 0); } u.label("[Cast]", sx, sy + r + 19, 15, GOLD, .5f, 0); if (spellT > 0) { u.alpha = (float) Math.min(1, spellT * 2); u.label(sp.title + (p.knows[sp.ordinal()] > 1 ? " " + Player.ROMAN[p.knows[sp.ordinal()]] : ""), sx + r, sy - r - 16, 20, sp.rarity.argb(), 1, 0); u.alpha = 1; } }
        cards(bx - 210, by + S / 2, p.perks); u.veil = 1; senses(p.perks);
        if (!open && !a.dead()) p.radial.draw(u,cx,cy);
        /* names of precious things on the ground */
        if (!open) for (Game.Drop d : g.drops) { int q = Rarity.of(d.s).ordinal(); double dd = Math.abs(d.x() - a.m.x()) + Math.abs(d.z() - a.m.z()); if (dd > (q > 2 ? 26 : q > 0 ? 12 : 5) || q == 0 && dd > 5) continue; float[] s = project(d.x(), d.y() + .75, d.z()); if (s[2] < .4) continue; u.alpha = (float) Math.min(1, ((q > 2 ? 26 : q > 0 ? 12 : 5) - dd) / 2); u.label((d.s.n > 1 ? d.s.n + " " : "") + d.s.name(), s[0], s[1], q > 0 ? 18 : 15, nameColor(d.s), .5f, 0); u.alpha = 1; }
        if (!open && !a.dead() && g.opt.names && !g.build.on) names(cx, dt);
        if (p.lock != null && !open) { Actor o = p.lock; float[] s = project(o.m.x(), o.m.y() + o.m.h() * .62, o.m.z()); if (s[2] > .3) { float r = (float) Math.max(15, Math.min(46, 150 * Math.max(o.m.w(), .35) / Math.max(1.5, s[2]))) + 2 * (float) Math.sin(g.clock * 5); int c = p.lockTint(); for (int i = 0; i < 4; i++) { float dx = i == 0 ? -1 : i == 1 ? 1 : 0, dy = i == 2 ? -1 : i == 3 ? 1 : 0; for (int j = 0; j < 4; j++) { float z = 7 - j * 1.6f, q = r + j * 3; u.rect(s[0] + dx * q - (dx == 0 ? z : 1.8f), s[1] + dy * q - (dy == 0 ? z : 1.8f), dx == 0 ? z * 2 : 3.6f, dy == 0 ? z * 2 : 3.6f, 1.5f, j == 0 ? 0xb0101418 : c); } } } }
        // crosshair, prompt and target
        if (!a.dead() && !open) { hitT -= dt; boolean gun = tool != null && tool.weapon.gun != null; float sp = gun ? (float) (tool.weapon.gun.cone(f.aiming, Math.hypot(a.m.vx(), a.m.vz()) / 5) / Math.tan(g.cam.fov / 2) * h / 2) + 7 : 0; if (gun) { for (int i = 0; i < 4; i++) { float x = i == 0 ? -sp - 11 : i == 1 ? sp : -1.5f, y = i == 2 ? -sp - 11 : i == 3 ? sp : -1.5f; u.rect(cx + x - 1, cy + y - 1, (i < 2 ? 11 : 3) + 2, (i < 2 ? 3 : 11) + 2, 2, 0x80000000); u.rect(cx + x, cy + y, i < 2 ? 11 : 3, i < 2 ? 3 : 11, 1.5f, CREAM); } } u.rect(cx - 3.5f, cy - 3.5f, 7, 7, 3.5f, 0x90000000); u.rect(cx - 2.2f, cy - 2.2f, 4.4f, 4.4f, 2.2f, p.facing != null && p.facing.foe() ? RED : CREAM); if (hitT > 0) for (int i = 0; i < 4; i++) for (int k = 0; k < 4; k++) { float r = 11 + k * 3, sx = (i & 1) == 0 ? -1 : 1, sy = (i & 2) == 0 ? -1 : 1; u.rect(cx + sx * r - 1.8f, cy + sy * r - 1.8f, 3.6f, 3.6f, 1.8f, crit ? 0xffffd25a : 0xffffffff); } if (p.progress > 0) u.ring(cx, cy, 17, 4, (float) p.progress, CREAM, 0x60000000); if (p.prompt != null) { float pw = u.width(p.prompt, 18, 0) + 28, py = p.held()!=null && p.held().id==Items.BOW || p.morph.active() || p.riding.mounted() || p.facing != null && p.facing.horse != null ? cy - 102 : cy + 44; u.rect(cx - pw / 2, py, pw, 32, 10, INK2); u.text(p.prompt, cx, py + 22, 18, CREAM, .5f, 0); } }
        Actor t = p.lock != null ? p.lock : targetT > 0 ? target : p.facing != null && p.facing.foe() ? p.facing : null; targetT -= dt; if (t != null && !(t.dead() && t.dieAge() > 1.2)) { boolean boss = t.kind == Actor.Kind.GOLEM || t instanceof Mob u8 && u8.role() == Dungeon.BOSS; float tw = boss ? 620 : 320, tx = cx - tw / 2, ty = 34; String n = t instanceof Mob u9 && u9.name != null ? u9.name : Facts.pretty(t.kind); u.label(n, cx, ty + 4, boss ? 28 : 22, CREAM, .5f, 1); u.panel(tx, ty + 14, tw, 14, 7, INK, 0x80d9b468, 1.2f); double share = Math.max(0, t.hp() / t.max()); if (t != shownFor) { shownFor = t; lag = share; } lag += (share - lag) * Math.min(1, dt * 3); u.rect(tx + 2, ty + 16, (float) ((tw - 4) * Math.max(share, lag)), 10, 5, 0xffe8c06a); u.rect(tx + 2, ty + 16, (float) ((tw - 4) * share), 10, 5, 0xffd8483c); }
        minimap(w, dt); feed(w, h, dt);
        if (toastT > 0) { toastT -= dt; u.alpha = (float) Math.min(1, toastT * 2); float tw = u.width(toast, 21, 0) + 44; u.panel(cx - tw / 2, h * .70f, tw, 42, 14, INK, 0x60d9b468, 1.2f); u.text(toast, cx, h * .70f + 28, 21, CREAM, .5f, 0); u.alpha = 1; } if (wordT > 0) { wordT -= dt; u.alpha = (float) Math.min(1, wordT * 3); u.label(word, cx, h * .32f, 40, 0xffbfe8ff, .5f, 1); u.alpha = 1; }
        if (bannerT >= 0) { bannerT += dt; float k = (float) (Math.min(1, bannerT * 1.6) * Math.min(1, Math.max(0, 4 - bannerT) * 1.2)); if (bannerT > 4) bannerT = -1; u.alpha = k; float tw = u.width(title, 62, 1); u.label(title, cx, h * .235f, 62, CREAM, .5f, 1); u.rect(cx - tw * .32f, h * .235f + 18, tw * .64f, 2, 1, GOLD); u.label(sub, cx, h * .235f + 48, 23, GOLD, .5f, 0); u.alpha = 1; }
    }
    /** The chosen ability and the guardian spirit, left of the spell. */
    private void cards(float x, float y, Perks q) {
        if (g.build.on) return; float r = 29;
        for (int i = 0; i < 2; i++) {
            Perk k = i == 0 ? q.art : q.guardian; if (k == null) continue; float cx = g.player.spell == null ? x + 143 : x + 57; if (i == 1) cx -= q.art == null ? 0 : 82; int c = i == 0 ? k.rarity.argb() : Spirit.color(k); double rest = i == 0 ? q.rest[k.ordinal()] : q.spirit.waits(), all = i == 0 ? Perks.resting(k) : Math.max(1, rest);
            u.panel(cx - r, y - r, r * 2, r * 2, r, INK2, 0, 0); u.ring(cx, y, r + 4, 3, 1, rest > 0 ? c & 0xffffff | 0x60000000 : c, 0); paintings.badge(u, q, k, cx, y, r, rest > 0 && i == 0 ? 0x80ffffff : 0xffffffff);
            if (rest > 0 && i == 0) { u.ring(cx, y, r - 3, 4, (float) (1 - rest / all), c, 0x40ffffff); if (rest > .9) u.label(String.valueOf((int) Math.ceil(rest)), cx, y + 9, 24, CREAM, .5f, 0); } u.label(i == 0 ? "[Ability]" : "[Spirit]", cx, y + r + 19, 15, GOLD, .5f, 0);
        }
    }
    /** Ores that shimmer through the rock. */
    private void senses(Perks q) {
        if (!q.has(Perk.ORE_SENSE)) return; for (double[] o : q.ores) { float[] s = project(o[0], o[1], o[2]); if (s[2] < .4) continue; double d = Math.sqrt(Actor.sq(o[0] - g.cam.x) + Actor.sq(o[1] - g.cam.y) + Actor.sq(o[2] - g.cam.z)); float z = (float) (230 / Math.max(2, d)), a = (float) (.45 + .25 * Math.sin(g.clock * 3 + o[0] * 2 + o[2])); int c = (int) o[3] & 0xffffff; u.rect(s[0] - z * .5f, s[1] - z * .5f, z, z, z * .5f, c | (int) (a * 90) << 24); u.rect(s[0] - z * .16f, s[1] - z * .16f, z * .32f, z * .32f, z * .16f, c | (int) (a * 255) << 24); }
    }
    private Items.Stack lastHeld; private double heldT; private Actor shownFor;

    /** Experience as a thin line above the hotbar, with the level at its left end. */
    /** Enchantment Points, at the right end of the belt. */
    private void points(float x, float y, Growth q) { String s = (int) q.ep + " EP"; float t = u.width(s, 17, 1) + 20; u.panel(x, y - 13, t, 30, 10, INK, 0x80b98aff, 1.2f); u.text(s, x + t / 2, y + 8, 17, EP, .5f, 1); if (q.epT > 0 && q.epGained >= .95) { u.alpha = (float) Math.min(1, q.epT * 2); u.label("+" + (int) q.epGained, x + t + 10, y + 8, 17, EP, 0, 1); u.alpha = 1; } } static final int EP = 0xffc8a0ff;
    private void learned(float x, float y, float w, Growth q) { points(x + w + 10, y, q);
        int coins=g.player.bag.purse;
        u.panel(x+w+10,y-51,u.width(""+coins,17,1)+42,29,10,INK,0x90deb46b,1);
        u.icon(g.gear.icon(new Items.Stack(Items.PESO,Math.max(1,coins))),x+w+10,y-50,28,-1);
        u.label(""+coins,x+w+41,y-29,17,0xffffd887,0,1); learnedShown += (q.share() - learnedShown) * .12; if (q.share() < learnedShown - .02) learnedShown = q.share(); u.rect(x, y, w, 5, 2.5f, 0x90141a20); float f = (float) learnedShown * w; if (f > 1) u.rect(x, y, Math.max(5, f), 5, 2.5f, GOLD); String s = String.valueOf(q.level); u.panel(x - 46, y - 13, 36, 30, 10, INK, 0x80d9b468, 1.2f); u.text(s, x - 28, y + 9, 20, GOLD, .5f, 1); if (q.gainedT > 0 && q.gained >= .95) { u.alpha = (float) Math.min(1, q.gainedT * 2); String e = "+" + Math.round(q.gained) + " experience"; float t = u.width(e, 17, 0) + 24; u.panel(x + w - t, y - 68, t, 28, 9, INK, 0, 0); u.text(e, x + w - 12, y - 48, 17, GOLD, 1, 0); u.alpha = 1; } if (q.open > 0) { u.alpha = (float) (.75 + .25 * Math.sin(g.clock * 4)); String e = "[Level]   Choose what your new level brings"; u.panel(x, y - 68, u.width(e, 17, 0) + 24, 28, 9, INK, GOLD, 1.4f); u.text(e, x + 12, y - 48, 17, 0xffffe08a, 0, 0); u.alpha = 1; } } private double learnedShown;
    private void buildBar(float cx, float h) {
        Build b = g.build; float S = 104, gap = 6, w = Build.MODES.length * (S + gap) - gap, x = cx - w / 2, y = h - 66; for (int i = 0; i < Build.MODES.length; i++) { boolean on = i == b.mode; u.panel(x + i * (S + gap), y, S, 44, 10, on ? 0xe02c4a4e : INK2, on ? TEAL : 0x50d9b468, on ? 2.4f : 1.2f); u.text("[Slot" + (i + 1) + "]  " + Build.MODES[i], x + i * (S + gap) + S / 2, y + 28, 17, on ? TEAL : CREAM, .5f, 0); }
        float py = y - 84; u.panel(cx - 330, py, 660, 74, 14, INK, 0x60d9b468, 1.2f); if (b.mode != Build.PLAN && b.mode != Build.REMOVE) u.icon(g.gear.icon(b.mat), cx - 320, py + 7, 60, 0xffffffff); u.text(b.info, cx - 250, py + 31, 21, b.enough ? CREAM : RED, 0, 0);
        String help = switch (b.mode) { case Build.PLAN -> "[Wheel]: next plan   [Shape]: turn   [Attack]: build"; case Build.ROOM, Build.WALL -> "Two clicks   [Wheel]: height   [Extra] + [wheel]: material"; case Build.ROOF -> "Two clicks   [Shape]: turn ridge   [Wheel]: material"; case Build.REMOVE -> "Two clicks take away everything between"; default -> "[Shape]: " + Build.SHAPES[b.shape].toLowerCase() + "   [Wheel]: material" + (b.mode == Build.BLOCK ? "" : "   Two clicks"); }; u.text(help + "   [Undo]: undo   [Build]: done", cx - 250, py + 57, 16, DIM, 0, 0);
    }
    private void feed(float w, float h, double dt) { float y = h * .56f; for (int i = got.size() - 1; i >= 0; i--) { Got q = got.get(i); q.t -= dt; if (q.t <= 0) { got.remove(i); continue; } u.alpha = (float) Math.min(1, q.t * 2); String s = (q.s.n > 1 ? q.s.n + " " : "") + q.s.name(); float tw = u.width(s, 19, 0); u.rect(w - tw - 84, y - 20, tw + 62, 40, 12, 0x90121920); u.icon(g.gear.icon(q.s), w - 62, y - 18, 36, 0xffffffff); u.text(s, w - 72, y + 7, 19, nameColor(q.s), 1, 0); y -= 45; } u.alpha = 1; }

    // ---- the map texture holds 1024 x 1024 m around the player and wraps
    private void chart() { if (g.world == null) return; int n = 0; ByteBuffer b = null; for (Chunk c : g.world.all()) { if (c.state != Chunk.READY || n >= 24) continue; long k = Chunk.key(c.cx & 31, c.cz & 31); if (mapped.get(k) == c) continue; mapped.put(k, c); if (b == null) b = ByteBuffer.allocateDirect(32 * 32 * 4); b.clear(); for (int i = 0; i < 1024; i++) b.put(c.map[i * 3]).put(c.map[i * 3 + 1]).put(c.map[i * 3 + 2]).put((byte) 255); b.flip(); glTextureSubImage2D(map, 0, (c.cx & 31) * 32, (c.cz & 31) * 32, 32, 32, GL_RGBA, GL_UNSIGNED_BYTE, b); n++; } }
    private void minimap(float w, double dt) {
        float r = 88, cx = w - r - 30, cy = r + 30; double span = 90; Actor a = g.player.a; draw(cx, cy, r, span, true); int mins = (int) (g.time * 24 * 60); u.ring(cx, cy, r + 7, 4, (float) g.time, g.sky.day > .4 ? 0xffffd070 : 0xff8aa4e8, 0x90141a20); u.label(String.format("Day %d   %02d:%02d", g.day, mins / 60, mins % 60), cx, cy + r + 32, 18, CREAM, .5f, 0); int b = g.world.biome(a.m.x(), a.m.z()); if (b >= 0) u.label(Gen.BIOMES[b], cx, cy + r + 53, 17, 0xffffe2a6, .5f, 0); u.label(g.here != null ? g.here.name : g.region, cx, cy + r + 73, 16, CREAM, .5f, 0); double[] lair = g.player.trinkets.points(); if (lair != null) { double dx = lair[0] - a.m.x(), dz = lair[1] - a.m.z(), d = Math.hypot(dx, dz), q = Math.min(1, d / span) * (r - 8) / Math.max(1e-6, d); float X = cx + (float) (dx * q), Y = cy + (float) (dz * q); u.rect(X - 6, Y - 6, 12, 12, 6, 0xffe05a48); u.rect(X - 2.5f, Y - 2.5f, 5, 5, 2.5f, 0xffffe8c0); u.label("Lair " + far(d), cx, cy - r - 12, 15, 0xffff9a80, .5f, 0); } if (g.mark != null) { double dx = g.mark[0] - a.m.x(), dz = g.mark[1] - a.m.z(), d = Math.hypot(dx, dz), q = Math.min(1, d / span) * (r - 8) / Math.max(1e-6, d); star(cx + (float) (dx * q), cy + (float) (dz * q), 9); u.label(far(d), cx, cy + r + 93, 15, 0xffff9a48, .5f, 0); if (d < 12) { g.mark = null; g.toast("You have arrived"); } }
    }
    // ------------------------------------------------------------ the name of whatever is in sight
    private String seenName, seenNote; private int seenIcon, seenMark; private double seenT; private Object seenBefore;
    /** A small sign at the top: what this is, the tool it needs (green when it is in hand), or what kind of creature stands there. */
    private void names(float cx, double dt) {
        Player p = g.player; Object now = p.seen(); boolean foeBar = p.lock != null || targetT > 0 || p.facing != null && p.facing.foe(); seenT -= dt; if (foeBar) { seenT = 0; return; }
        if (now != null) {
            seenT = .35; Items.Tool t = p.tool();
            if (p.facing != null) {
                Mob m = p.facing; seenIcon = m.kind.drops.length > 0 && !(Tame.own(m)) ? m.kind.drops[0] : 0; seenMark = 0; boolean folk = m.kind == Actor.Kind.FOLK; seenName = m.name != null ? m.name : Tame.kind(m);
                seenNote = m.tame != null ? (m.tame.stay ? "Waits here for you" : "Your " + Tame.kind(m).toLowerCase()) : m.slumber() > 0 ? "Fast asleep" : m instanceof Pet ? "Your companion" : folk ? (m.years > 0 ? m.job().title + ", " + m.years + " years old" : m.job().title) : Facts.mood(m, p.crouch);
            } else if (now instanceof Decor.Thing d) { seenName = d.s.name(); seenIcon = d.s.tool != null || d.s.wear != null ? 0 : d.s.id; seenMark = 0; seenNote = "Decoration";
            } else {
                int v = (Integer) now, id = Blocks.what(v); seenName = Facts.name(v) + (Build.building(id) && Blocks.KIND[id] == Blocks.K_CUBE && Blocks.shape(v) != 0 ? shapeLabel(v) : ""); int[] got = Facts.given(v); seenIcon = Items.DEF[id] != null ? id : got.length > 0 ? got[0] : 0; seenMark = g.creative ? 0 : Facts.suits(id, t) + 1; String gives = got.length > 0 && got[0] != id ? Facts.gives(v) : ""; seenNote = g.creative ? gives : Facts.brief(id) + (gives.isEmpty() || gives.length() > 34 ? "" : "   gives " + gives);
            }
        }
        if (seenT <= 0 || seenName == null) return; float w = Math.max(u.width(seenName, 19, 0), u.width(seenNote, 15, 0) + (seenMark > 0 ? 18 : 0)) + (seenIcon > 0 ? 66 : 32), x = cx - w / 2, y = 26, a = u.alpha; u.alpha = a * (float) Math.min(1, seenT * 5); u.panel(x, y, w, 50, 12, INK, 0x60d9b468, 1.2f); float tx = x + 16;
        if (seenIcon > 0) { u.icon(g.gear.icon(seenIcon), x + 9, y + 6, 38, 0xffffffff); tx = x + 54; } u.text(seenName, tx, y + 22, 19, CREAM, 0, 0); if (seenMark > 0) { u.rect(tx, y + 32, 9, 9, 4.5f, seenMark == 3 ? 0xff8ee04e : seenMark == 2 ? GOLD : RED); tx += 16; } u.text(seenNote, tx, y + 41, 15, seenMark == 1 ? 0xfff0a090 : DIM, 0, 0); u.alpha = a;
    }
    static String far(double d) { return d < 1000 ? Math.round(d / 10) * 10 + " m" : String.format(Locale.ROOT, "%.1f km", d / 1000); }
    /** A golden mark over everyone who needs something, a green one where a promise can be kept. */
    private void asks() {
        Actor a = g.player.a; for (Mob m : g.mobs) {
            if (m.life == null || m.dead() || m.trust() < 0 || m.dist(a) > 34 || g.talking == m) continue; Quests.Quest q = g.quests.at(m); boolean done = q != null && g.quests.here(m, q); if (q != null && !done || q == null && g.quests.offer(m) == null) continue;
            float[] s = project(m.m.x(), m.m.y() + m.m.h() + .62 + .05 * Math.sin(g.clock * 2.4 + m.npcKey() % 7), m.m.z()); if (s[2] < .3) continue; float k = (float) Math.max(.55, Math.min(1.15, 9 / Math.max(3, m.dist(a)))), r = 15 * k, y = s[1] - (m.dist(a) < 9 ? 34 : 8); int c = done ? GREEN : 0xffffc845;
            u.glow(s[0] - r * 2, y - r * 2, r * 4, c & 0xffffff, .7f, g.clock); u.panel(s[0] - r, y - r, r * 2, r * 2, r, 0xe0182026, c, 2.4f * k); if (done) { u.rect(s[0] - r * .38f, y - r * .38f, r * .76f, r * .76f, r * .38f, c); } else { u.rect(s[0] - 2.2f * k, y - 8.5f * k, 4.4f * k, 10.5f * k, 2.2f * k, c); u.rect(s[0] - 2.4f * k, y + 4.2f * k, 4.8f * k, 4.8f * k, 2.4f * k, c); }
        }
    }
    /** The promise the hero follows: what, and how far it is. */
    private void promise(Quests.Quest q, float x, float y) {
        String t = g.quests.task(q); double[] to = g.quests.to(q); Actor a = g.player.a; if (to != null) { double d = Math.hypot(to[0] - a.m.x(), to[1] - a.m.z()); if (d > 40) t += ", " + far(d); } float w = Math.max(u.width(q.ask.title, 18, 1), u.width(t, 16, 0)) + 48; boolean ok = g.quests.ready(q);
        u.rect(x, y, w, 52, 10, 0x90121920); u.panel(x + 13, y + 21, 10, 10, 5, ok ? GREEN : 0xffffc845, 0, 0); u.text(q.ask.title, x + 32, y + 22, 18, CREAM, 0, 1); u.text(t, x + 32, y + 42, 16, ok ? GREEN : GOLD, 0, 0);
    }
    /** Potions at work, each with the time it still lasts. */
    static String shapeLabel(int v) {
        String name=Shapes.name(Blocks.shape(v));
        return name==null ? "" : ", "+name.toLowerCase(java.util.Locale.ROOT);
    }
    private void effects(float x, float y, Lore l) {
        Actor a=g.player.a;
        double[] time={a.poison(),a.bleeding(),a.burning(),a.frozen(),a.webbed(),a.stun()};
        String[] labels={"Poison"+(a.poisonedBy.isEmpty()?"":" from "+a.poisonedBy),"Bleeding","Burning","Frozen","Webbed","Stunned"};
        int[] icons={Items.VENOMFANG,Items.FANG,Blocks.TORCH,Blocks.ICE,Props.WEB,Items.BONES};
        float row=y-48;
        if(attacker!=null && incoming>g.clock) {
            double dx=attacker.m.x()-a.m.x(),dz=attacker.m.z()-a.m.z();
            double angle=Actor.wrap(Math.atan2(dx,-dz)-g.player.yaw);
            String text=Epitaph.called(attacker)+(Math.abs(angle)>2.36?" behind you":Math.abs(angle)<.78?" ahead":angle>0?" on your right":" on your left");
            u.panel(x,row,u.width(text,16,0)+26,36,12,INK,0x99ec764f,1);
            u.text(text,x+13,row+24,16,0xffff926e,0,0); row-=40;
        } else attacker=null;
        for(int i=0;i<time.length;i++) if(time[i]>0) {
            String text=labels[i]+"   "+(int)Math.ceil(time[i])+"s";
            u.panel(x,row,u.width(text,16,0)+54,36,12,INK,0x99e69a60,1);
            u.icon(g.gear.icon(icons[i]),x+4,row+3,30,-1);
            u.text(text,x+39,row+24,16,i==0?0xffb7ee81:CREAM,0,0);
            row-=40;
        }
        if (l.rested > 0) { float r = 23; u.panel(x, y, r * 2, r * 2, r, INK2, 0, 0); u.ring(x + r, y + r, r + 2, 3.5f, (float) (l.rested / Lore.REST), 0xffffd880, 0x40ffffff); u.icon(g.gear.icon(Blocks.BED), x + 7, y + 6, 32, 0xffffffff); u.label(Journal.clock(l.rested), x + r, y + r * 2 + 18, 14, CREAM, .5f, 0); x += 58; }
        for (Brew b : Brew.ALL) { if (!l.on(b)) continue; double t = l.left(b); float r = 23; if (t < 6) u.alpha = (float) (.55 + .45 * Math.sin(g.clock * 8)); u.panel(x, y, r * 2, r * 2, r, INK2, 0, 0); u.ring(x + r, y + r, r + 2, 3.5f, (float) Math.min(1, t / b.lasts), 0xff000000 | b.color, 0x40ffffff); u.icon(g.gear.icon(b.item()), x + 7, y + 6, 32, 0xffffffff); u.label(Journal.clock(t), x + r, y + r * 2 + 18, 14, CREAM, .5f, 0); u.alpha = 1; x += 58; }
    }
    float w() { return u.w; } float high() { return u.h; }
    /** A drop-shaped sign with a white rim that hangs over a place in the world. */
    void sign(float x, float y, float r, int c, float alpha) { u.alpha = alpha; u.panel(x - r, y - r, r * 2, r * 2, r, c, 0xffffffff, 2); u.rect(x - r * .3f, y - r * .3f, r * .6f, r * .6f, r * .3f, 0xffffffff); u.rect(x - 1, y + r + 1, 2, 5, 1, 0xd0ffffff); u.alpha = 1; }
    void small(String t, float x, float y, float alpha) { u.alpha = alpha; u.label(t, x, y, 16, CREAM, .5f, 0); u.alpha = 1; }
    void star(float x, float y, float s) { u.panel(x - s, y - s, s * 2, s * 2, s, 0xffff8a30, 0xffffffff, 2); u.rect(x - s * .3f, y - s * .3f, s * .6f, s * .6f, s * .3f, 0xffffffff); }
    void draw(float cx, float cy, float r, double span, boolean round) {
        Actor a = g.player.a; double x = a.m.x(), z = a.m.z(); float k = (float) (r / span); u.panel(cx - r - 3, cy - r - 3, r * 2 + 6, r * 2 + 6, round ? r + 3 : 18, 0xff1a2228, GOLD, 2.5f); if (g.caverns.deep) { double half = span * .5; g.caverns.want(x, z, half, a.m.y()); k *= 2; span = half; g.caverns.show(u, cx - r, cy - r, r * 2, round ? r : 16, x, z, half); } else u.picture(cx - r, cy - r, r * 2, r * 2, round ? r : 16, (float) ((x - span) / MAP), (float) ((z - span) / MAP), (float) ((x + span) / MAP), (float) ((z + span) / MAP), 0xffffffff);
        for (Mob m : g.mobs) { if (m.dead()) continue; double dx = m.m.x() - x, dz = m.m.z() - z; if (round ? dx * dx + dz * dz > span * span * .92 : Math.max(Math.abs(dx), Math.abs(dz)) > span * .98) continue; boolean foe = m.foe(), pet = Tame.own(m); if (foe && m.target() == null && Math.hypot(dx, dz) > 30) continue; int c = foe ? RED : m.kind == Actor.Kind.FOLK ? TEAL : pet ? 0xffff9ec4 : 0xffe8dcc0; float s = foe || pet || m.kind == Actor.Kind.FOLK ? 7 : 4.5f; u.rect(cx + (float) dx * k - s / 2 - 1, cy + (float) dz * k - s / 2 - 1, s + 2, s + 2, s, 0xa0000000); u.rect(cx + (float) dx * k - s / 2, cy + (float) dz * k - s / 2, s, s, s / 2, c); }
        if (g.player.perks.has(Perk.NOSE)) for (double[] q : g.player.perks.chests) { double dx = q[0] - x, dz = q[1] - z; if (round ? dx * dx + dz * dz > span * span * .92 : Math.max(Math.abs(dx), Math.abs(dz)) > span * .98) continue; u.panel(cx + (float) dx * k - 5, cy + (float) dz * k - 4, 10, 8, 2, 0xffe0a040, 0xff3a2408, 1.6f); }
        for (Marks.Mark q : g.marks.pins()) { double dx = q.x - x, dz = q.z - z, d = Math.hypot(dx, dz), lim = span * .9; boolean tomb = q instanceof Marks.Grave; if (d > lim) { if (!tomb) continue; dx *= lim / d; dz *= lim / d; } float s = tomb ? 6 : 5; u.panel(cx + (float) dx * k - s, cy + (float) dz * k - s, s * 2, s * 2, tomb ? 3 : s, q.argb(), 0xff182028, 1.6f); } double hx = g.player.spawnX - x, hz = g.player.spawnZ - z, hd = Math.hypot(hx, hz), lim = span * .93; if (hd > lim) { hx *= lim / hd; hz *= lim / hd; } u.panel(cx + (float) hx * k - 6, cy + (float) hz * k - 6, 12, 12, 3, 0xff5a8ae0, 0xffffffff, 1.5f); for (int i = 3; i >= 0; i--) { float q = i * 5f, s = 10 - i * 2f; u.rect(cx + (float) Math.sin(g.player.yaw) * q - s / 2 - 1.2f, cy - (float) Math.cos(g.player.yaw) * q - s / 2 - 1.2f, s + 2.4f, s + 2.4f, s, 0xb0000000); } for (int i = 3; i >= 0; i--) { float q = i * 5f, s = 10 - i * 2f; u.rect(cx + (float) Math.sin(g.player.yaw) * q - s / 2, cy - (float) Math.cos(g.player.yaw) * q - s / 2, s, s, s / 2, 0xffffffff); }
    }
    double fps() { return fpsShow; }
}
