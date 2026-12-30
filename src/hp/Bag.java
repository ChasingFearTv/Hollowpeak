package hp;

import engine.combat.Gun;
import java.io.*;

/** A row of item slots: the player's bag, a chest, a furnace. */
public final class Bag {
    public final Items.Stack[] s;
    /** Counts changes, so screens know when to refresh. */ public int changes;
    /** Chests that lend what they hold while something is made, see Ease. */ java.util.List<Bag> near = java.util.List.of();
    private final boolean wallet;
    int purse;
    public Bag(int n) { this(n,false); }
    Bag(int n,boolean wallet) { s=new Items.Stack[n]; this.wallet=wallet; }
    // Drag and drop can bypass add().
    void deposit() {
        if(wallet) for(int i=0;i<s.length;i++) if(s[i]!=null && s[i].id==Items.PESO) {
            purse+=s[i].n; s[i]=null; changes++;
        }
    }

    /** Puts as much of a stack away as fits and returns what is left over (0 when all of it fitted). */
    public int add(Items.Stack in) {
        int n = in.n; changes++; if(wallet && in.id==Items.PESO) { purse+=n; return 0; }
        if (in.tool == null && in.wear == null) for (int i = 0; i < s.length && n > 0; i++) if (s[i] != null && s[i].same(in) && s[i].n < s[i].max()) { int k = Math.min(n, s[i].max() - s[i].n); s[i].n += k; n -= k; }
        for (int i = 0; i < s.length && n > 0; i++) if (s[i] == null) { int k = Math.min(n, in.max()); s[i] = in.copy(k); n -= k; }
        return n;
    }
    /** Tidies everything from a slot on: equal things together, tools first, then clothes, potions and food, materials, and blocks last. */
    public void sort(int from) {
        java.util.ArrayList<Items.Stack> l = new java.util.ArrayList<>(); for (int i = from; i < s.length; i++) { if (s[i] != null) l.add(s[i]); s[i] = null; }
        Bag b = new Bag(s.length); for (Items.Stack q : l) b.add(q); l.clear(); for (Items.Stack q : b.s) if (q != null) l.add(q);
        l.sort(java.util.Comparator.<Items.Stack>comparingInt(Bag::group).thenComparingInt(q -> q.tool != null ? q.tool.type.ordinal() : q.wear != null ? q.wear.slot.ordinal() : q.id).thenComparingInt(q -> -Rarity.of(q).ordinal()).thenComparingInt(q -> -q.n));
        for (int i = 0; i < l.size(); i++) s[from + i] = l.get(i); changes++;
    }
    private static int group(Items.Stack q) { return q.tool != null ? 0 : q.wear != null ? 1 : q.id == Items.PESO ? 2 : Spell.of(q.id) != null ? 3 : Brew.of(q.id) != null || q.id == Items.TONIC ? 4 : Items.FOOD[q.id] != null ? 5 : !Blocks.block(q.id) ? 6 : 7; }
    public boolean room(Items.Stack in) { if(wallet && in.id==Items.PESO) return true; for (Items.Stack q : s) if (q == null || q.same(in) && q.n < q.max()) return true; return false; }
    /** How many items satisfy a recipe entry (an item, or a group such as any planks). */
    public int count(int want) { int n = want==Items.PESO?purse:0; for (Items.Stack q : s) if (q != null && q.tool == null && Items.fits(want, q.id)) n += q.n; for (Bag b : near) n += b.count(want); return n; }
    public boolean take(int want, int n) { if (count(want) < n) return false; n = own(want, n); for (Bag b : near) { int k = Math.min(n, b.count(want)); if (k > 0) { b.take(want, k); n -= k; } } return n == 0; }
    /** Takes from this bag alone and returns what is still missing. */
    private int own(int want, int n) { if(want==Items.PESO) { int amount=Math.min(n,purse); purse-=amount; n-=amount; } for (int i = s.length - 1; i >= 0 && n > 0; i--) if (s[i] != null && s[i].tool == null && Items.fits(want, s[i].id)) { int k = Math.min(n, s[i].n); s[i].n -= k; n -= k; if (s[i].n == 0) s[i] = null; } changes++; return n; }
    public boolean has(int[][] in, int times) { for (int[] q : in) if (count(q[0]) < q[1] * times) return false; return true; }
    public void clear() { purse=0; java.util.Arrays.fill(s, null); changes++; }

    static void wear(DataOutput o, Wear w) throws IOException { o.writeByte(w.slot.ordinal()); o.writeByte(w.made); o.writeByte(w.rarity.ordinal()); o.writeByte(w.boon.ordinal()); o.writeInt(w.used); o.writeInt(w.dye); o.writeUTF(Charm.pack(w.name, w.charms)); }
    static Wear wear(DataInput i) throws IOException { Wear w = new Wear(Wear.Slot.values()[i.readByte()], i.readByte(), Rarity.at(i.readByte()), Wear.Boon.at(i.readByte())); w.used = i.readInt(); w.dye = i.readInt(); w.name = Charm.unpack(i.readUTF(), w.charms); return w; }
    /** Something of the material library has been written since this was last cleared, see Game.store. */ static boolean library;
    static void write(DataOutput o, Items.Stack q) throws IOException {
        if (q != null && q.id >= Blocks.LIB0) library = true;
        o.writeShort(q == null ? 0 : q.id); if (q == null) return; o.writeInt(q.n);
        if (q.tool != null) { Items.Tool t = q.tool; o.writeUTF(t.type.name()); o.writeByte(t.head); o.writeByte(t.handle); o.writeByte(t.gem); o.writeByte(t.rarity.ordinal()); o.writeByte(t.power.ordinal()); o.writeByte(t.power2.ordinal()); o.writeInt(t.used); o.writeByte(t.weapon.style); o.writeShort(t.weapon.gun == null ? 0 : t.weapon.gun.loaded); o.writeUTF(Charm.pack(t.name, t.charms)); } else if (q.wear != null) wear(o, q.wear);
    }
    static Items.Stack read(DataInput i) throws IOException {
        int id = i.readShort(); if (id == 0) return null; int n = i.readInt(); if (id == Items.WEAR) { Items.Stack s = new Items.Stack(wear(i)); return s; } if (id != Items.TOOL) return Items.DEF[id] == null ? null : new Items.Stack(id, n);
        Items.Tool t = new Items.Tool(Items.Type.valueOf(i.readUTF()), i.readByte(), i.readByte(), i.readByte(), Rarity.at(i.readByte()), Power.at(i.readByte()), Power.at(i.readByte())); t.used = i.readInt(); t.weapon.style = i.readByte(); int l = i.readShort(); Gun g = t.weapon.gun; if (g != null) g.loaded = Math.min(l, g.magazine); byte[] had = new byte[Charm.LIST.length]; t.name = Charm.unpack(i.readUTF(), had); for (Charm c : Charm.LIST) Charm.put(t, c, had[c.ordinal()]); return new Items.Stack(t);
    }
    public void write(DataOutput o) throws IOException { o.writeInt(s.length+(purse>0?1:0)); for (Items.Stack q : s) write(o, q); if(purse>0) write(o,new Items.Stack(Items.PESO,purse)); }
    public void readInto(DataInput i) throws IOException { int n = i.readInt(); clear(); for (int k = 0; k < n; k++) { Items.Stack q = read(i); if(wallet && q!=null && q.id==Items.PESO) purse+=q.n; else if (k < s.length) s[k] = q; } }
}
