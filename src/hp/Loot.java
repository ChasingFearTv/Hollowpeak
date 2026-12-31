package hp;

import static hp.Blocks.*;
import static hp.Items.*;

import hp.Items.Stack;
import java.util.*;

/** What can be found: weapons, armor, spell books and treasure for chests, fallen foes and merchants. level 0 is a farmhouse, 5 the deepest dungeon. */
public final class Loot {
    private Loot() { }
    /** Head and guard materials by how precious they are. */
    private static final int[][] HEADS_BY = {{0, 1, 2}, {1, 2, 3, 6}, {3, 7, 2, 14}, {3, 4, 9, 10, 12, 14, 15}, {4, 5, 9, 10, 11, 12, 8, 15}, {13, 11, 5, 13, 16}}, GUARDS_BY = {{0, 1, 0, 2, 23}, {1, 2, 3, 23, 24}, {4, 5, 2, 3, 15, 24}, {5, 7, 5, 15, 17, 18, 19}, {6, 8, 9, 10, 11, 12, 16, 17, 20, 19}, {13, 14, 16, 17, 12, 21, 22}};
    static int step(Random r, double level) { double x = level + r.nextGaussian() * .85; return (int) Math.max(0, Math.min(5, Math.round(x))); }
    private static int pick(Random r, int... v) { return v[r.nextInt(v.length)]; }
    public static Tool weapon(Random r, Rarity q, double level) { Type t = Type.values()[r.nextInt(Type.values().length)]; if (t.digs() && t != Type.AXE && t != Type.HAMMER && r.nextInt(3) > 0) t = Type.SWORD; return weapon(r, t, q, level); }
    public static Tool weapon(Random r, Type t, Rarity q, double level) { int[] h = HEADS_BY[Math.max(step(r, level), q.ordinal() - 1)]; int hd = level >= 4 && q.ordinal() >= 3 && r.nextInt(8) == 0 ? Tree.SHADE + r.nextInt(3) : h[r.nextInt(h.length)], dl = q.ordinal() >= 3 ? pick(r, 3, 5, 6, 7, 8, 9) : q.ordinal() == 2 ? pick(r, 2, 3, 4, 5) : pick(r, 0, 1, 2, 4), gm = q.ordinal() >= 2 || r.nextInt(5) == 0 ? 1 + r.nextInt(5) : 0; return Tool.make(t, hd, dl, gm, q, r); }
    public static Wear wear(Random r, Rarity q, double level) { return wear(r, Wear.Slot.values()[r.nextInt(6)], q, level); }
    public static Wear wear(Random r, Wear.Slot s, Rarity q, double level) { int[] h = GUARDS_BY[Math.max(step(r, level), q.ordinal() - 1)]; int made = h[r.nextInt(h.length)]; if (s == Wear.Slot.SHIELD) { for (int t = 0; t < 9 && Materials.GUARDS[made].mat() == engine.anim.Sculpt.CLOTH; t++) made = h[r.nextInt(h.length)]; if (Materials.GUARDS[made].mat() == engine.anim.Sculpt.CLOTH) made = Tree.G_WOOD; } if (level >= 4 && q.ordinal() >= 3 && r.nextInt(8) == 0) made = Tree.G_SHADE + r.nextInt(3); Wear w = Wear.make(s, made, q, r); if (w.line() == Wear.Line.CLOTH || s == Wear.Slot.CLOAK) w.dye = pick(r, 0x2f5fa8, 0xa83232, 0x2f7d4f, 0x6a3f98, 0xc8782c, 0x2b8a92, 0x3a3f4c, 0xd8c8a0, 0x8a2f58); return w; }
    public static Spell spell(Random r, Rarity q) { ArrayList<Spell> l = new ArrayList<>(); for (Spell s : Spell.values()) if (s.rarity == q) l.add(s); return l.get(r.nextInt(l.size())); }
    /** Something with a rarity: weapon, armor or spell book. */
    public static Stack prize(Random r, Rarity q, double level) { int k = r.nextInt(10); if (k == 9 && r.nextInt(3) == 0) { Trinket t = Trinket.any(r, q); if (t != null) return new Stack(t.item, 1); } return k < 4 ? new Stack(weapon(r, q, level)) : k < 8 ? new Stack(wear(r, q, level)) : new Stack(spell(r, q).book(), 1); }
    /** Fills a chest that nobody has opened before. */
    public static void fill(Bag b, Random r, double level, double luck) {
        ArrayList<Stack> l = new ArrayList<>(); l.add(new Stack(PESO, (int) ((1+r.nextInt(4))*(1+level*level*.32)))); int n = 2 + r.nextInt(3) + (int) (level * .5);
        for (int i = 0; i < n; i++) { int k = r.nextInt(12); l.add(switch (k) { case 0 -> new Stack(TORCH, 2 + r.nextInt(6)); case 1 -> new Stack(PIE, 1 + r.nextInt(2)); case 2 -> new Stack(SHOT, 6 + r.nextInt(20)); case 3 -> new Stack(TONIC, 1 + r.nextInt(2)); case 4 -> new Stack(Meat.ALL[r.nextInt(Meat.KINDS)].roast(), 1 + r.nextInt(3)); case 5, 6 -> new Stack(level < 1 ? COPPER_BAR : level < 2.4 || r.nextInt(4)!=0 ? IRON_BAR : pick(r, GOLD_BAR, EMBER_BAR, FROST_BAR, MOON_BAR, SKY_BAR), 1 + r.nextInt(4)); case 7, 8 -> new Stack(level < 1 || r.nextInt(3)!=0 ? AMBER_GEM : pick(r, AMBER_GEM, RUBY_GEM, SAPPHIRE_GEM, LUMINITE_GEM), 1 + r.nextInt(2)); case 9 -> new Stack(level > 3.4 ? r.nextInt(3) == 0 ? STAR_BAR : DIAMOND_GEM : FIBER, level > 3.4 ? 1 : 3 + r.nextInt(5)); case 10 -> new Stack(POWDER, 2 + r.nextInt(5)); default -> new Stack(HIDE, 1 + r.nextInt(3)); }); }
        int prizes = level < .6 ? r.nextInt(3) == 0 ? 1 : 0 : 1 + (r.nextDouble() < level * .11 ? 1 : 0); for (int i = 0; i < prizes; i++) l.add(prize(r, Rarity.roll(r, luck + level * .42), level));
        for (int i = 0; i < l.size(); i++) for (int k = l.size() - 1; k > i; k--) if (l.get(i).same(l.get(k)) && l.get(i).max() > 1) { l.get(i).n = Math.min(l.get(i).max(), l.get(i).n + l.get(k).n); l.remove(k); }
        for (Stack s : l) for (int t = 0; t < 40; t++) { int i = r.nextInt(b.s.length); if (b.s[i] == null) { b.s[i] = s; break; } } b.changes++;
    }
    /** What a chest of the world holds, judged by where it stands. */
    /** Strong vaults still guarantee a rare item. Top-tier pieces are exceptional. */
    static Rarity treasure(Random r,double might) {
        double strength=Math.clamp(might,0,1);
        double f=r.nextDouble();
        if(strength>.70 && f<.025) return Rarity.LEGENDARY;
        return f<.09+.24*strength ? Rarity.VERY_RARE : Rarity.RARE;
    }
    static void chest(Game g, Bag b, int x, int y, int z) { Random r = new Random(g.seed * 31L + Game.key(x, y, z)); double level = g.world.main.lootLevel(x, y, z); Ruin u = g.places.ruin(x, z); if (u != null) level = Math.max(level, u.prize[0] == x && u.prize[1] == y && u.prize[2] == z ? 2.8 : 1); fill(b, r, level, g.luck()); for (int k = g.player.perks.n(Perk.HUNTER) + (g.player.trinkets.has(Trinket.KEY) ? 1 : 0), i = 0; i < b.s.length && k > 0; i++) if (b.s[i] == null) { b.s[i] = prize(r, Rarity.roll(r, g.luck() + .5), level); k--; } if (y > 330) Heights.hoard(g, b, r, x, y, z); Dungeon d = g.delve.at(x + .5, y + .5, z + .5); if (d == null || d.vault == null || d.vault[0] != x || d.vault[1] != y || d.vault[2] != z) return; /* the vault never disappoints */ if (d.site.type == Dungeon.Type.HIVE) b.add(new Stack(ROYALJELLY, 1 + r.nextInt(2))); Rarity q = treasure(r,d.site.might); for (int i = 0; i < b.s.length; i++) if (b.s[i] == null) { b.s[i] = prize(r, q, level); break; } }
    /** Extra drops of a fallen foe besides its hide and bones. What it wore and fought with stays on the body, see Fallen. */
    static void fallen(Game g, Actor a, java.util.function.Consumer<Stack> out) { if (!a.foe() || a instanceof Mob w && w.called()) return; Random r = a.rnd; Trinket tr = Trinket.left(a); if (tr != null) out.accept(new Stack(tr.item, 1)); int heart = a.kind == Actor.Kind.WRAITH ? r.nextInt(100) < 10 || a instanceof Fiend z && z.shadow ? SHADEHEART : 0 : a.kind == Actor.Kind.LICH ? SHADEHEART : a.kind == Actor.Kind.LYNX ? r.nextInt(100) < 5 ? WINTERHEART : 0 : a.kind == Actor.Kind.TROLL ? r.nextInt(100) < 18 ? WINTERHEART : 0 : a.kind == Actor.Kind.DRAGON ? CINDERHEART : a instanceof Mob q && q.den != null && q.role() == Dungeon.BOSS ? q.breed == Dungeon.Breed.EMBER ? CINDERHEART : q.breed == Dungeon.Breed.FROST ? WINTERHEART : r.nextInt(3) == 0 ? SHADEHEART : 0 : 0; if (heart > 0) out.accept(new Stack(heart, a.kind == Actor.Kind.DRAGON ? 2 : 1)); // Creatures yield their own materials. Only tool users and hoarders carry extra equipment.
        if(!switch(a.kind) {
            case GRUK,BONELING,OGRE,TROLL,MIMIC,WRAITH,LICH,HAG,SEXTON,TOLLKEEPER,DRAGON -> true;
            default -> false;
        }) return;
        double luck = g.luck(), k = a.might(); boolean great = a.kind == Actor.Kind.DRAGON || a.kind == Actor.Kind.LICH || a instanceof Mob boss && boss.lord(); double p = great ? 1 : Fiend.is(a.kind) && a.kind != Actor.Kind.SKITTER ? .09 + k * .06 : .025 + k * .05; if (r.nextDouble() < p) out.accept(prize(r, great ? Rarity.at(Math.max(a.kind == Actor.Kind.DRAGON ? 3 : 2, Rarity.roll(r, luck + 3 + k).ordinal())) : Rarity.roll(r, luck + k * 1.5), Math.min(5, 1 + k * 1.2))); }
}
