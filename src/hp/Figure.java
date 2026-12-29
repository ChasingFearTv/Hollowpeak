package hp;
import engine.gfx.Bodies;

/** Draws a person: the body, hair, beard, piercings, hats and everything worn, for the world, portraits and pictures alike. */
final class Figure {
    /** The full mesh or the one for far away, which also casts the shadow of the full one. */ private static Bodies.Mesh pick(Cast.Model m, boolean near) { if (near && m.far != null && m.near.lite == null && m.far != m.near) m.near.lite = m.far; return near ? m.near : m.far; }
    /** Villagers have the same head as the hero, a fifth larger and lower down, so all hair, beards and piercings fit both. */
    private static final Wear LINING=new Wear(Wear.Slot.LEGS,0,Rarity.COMMON,Wear.Boon.NONE);
    static final double HEAD = 1.2, LIFT = 1.112 - 1.466 * HEAD; private static final String[] PARTS = {"hair", "beard"}; private static float[] fitted = new float[0];
    private static float[] fitted(float[] m) { if (fitted.length < m.length) fitted = new float[m.length]; for (int i = 0; i + 3 < m.length; i += 4) { for (int k = 0; k < 3; k++) fitted[i + k] = (float) (m[i + k] * HEAD); fitted[i + 3] = (float) (m[i + 3] + m[i + 1] * LIFT); } return fitted; }
    /** The other way round: hats are made for the heads of children. */ private static float[] shrunk(float[] m) { if (fitted.length < m.length) fitted = new float[m.length]; for (int i = 0; i + 3 < m.length; i += 4) { for (int k = 0; k < 3; k++) fitted[i + k] = (float) (m[i + k] / HEAD); fitted[i + 3] = (float) (m[i + 3] - m[i + 1] * LIFT / HEAD); } return fitted; }
    /**
     * model is the body of a villager or creature (the hero's depends on p), fit which body the clothes are cut for (-1 none), looks the packed face.
     * hats are simple villager accessories, left out when a real helmet is worn.
     */
    static void draw(Bodies B, Cast cast, Cast.Model model, int fit, Person p, Wear[] worn, String[] hats, float[] mt, int mask, int cuts, int[] looks, int tintA, int tintB, float hurt, float gone, float glow, float light, boolean near) { draw(B, cast, model, fit, 0, 0, p, worn, hats, mt, mask, cuts, looks, tintA, tintB, hurt, gone, glow, light, near); }
    /** Pieces of a villager's own clothes that somebody has taken from them. */ static final int TOP = 1, TROUSERS = 2, BOOTS = 4;
    /** cut is the body of a villager under their clothes (1 slim, 2 stout), bared which of those clothes are gone. */
    static void draw(Bodies B, Cast cast, Cast.Model model, int fit, int cut, int bared, Person p, Wear[] worn, String[] hats, float[] mt, int mask, int cuts, int[] looks, int tintA, int tintB, float hurt, float gone, float glow, float light, boolean near) {
        B.headSet = p == null ? 0 : fit == 0 ? 1 : 2; if (p != null) p.head(B.head);
        Cast.Model[] on = new Cast.Model[worn.length]; int hide = 0; if (fit >= 0) for (int i = 0; i < worn.length; i++) if (worn[i] != null && worn[i].slot != Wear.Slot.SHIELD && (on[i] = cast.wearable(fit, worn[i], p != null && !p.female)) != null) hide |= Dress.hides(worn[i]);
        boolean hero = p != null && fit == 0, hat = on[0] == null && hats.length > 0; if (hat) for (String h : hats) hide |= h.equals("hood") ? Dress.CROWN | Dress.LOCKS : h.equals("scarf") || h.equals("circlet") || h.equals("goggles") || h.equals("flowers") ? 0 : Dress.CROWN;
        // A tunic or cuirass alone includes fitted leggings. Wait until the
        // liner is loaded before masking legs. No equipment or stats change.
        Cast.Model lining=null;
        if(hero && on[Wear.Slot.CHEST.ordinal()]!=null && worn[Wear.Slot.LEGS.ordinal()]==null){
            lining=cast.wearable(0,LINING,!p.female);
            if(lining!=null)hide|=Dress.THIGH|Dress.SHIN;
        }
        Cast.Model b = hero ? cast.part("body", p) : model; if (b == null) b = model; int off = 0; if (bared != 0 && p != null && !p.child) { int keep = 1; /* zones of the body that show now */ if ((bared & TOP) != 0) { off |= Dress.TORSO | Dress.UPPER | Dress.FORE; keep |= Dress.TORSO | Dress.UPPER | Dress.FORE; } if ((bared & TROUSERS) != 0) { off |= Dress.THIGH | Dress.SHIN; keep |= Dress.THIGH | Dress.SHIN; } if ((bared & BOOTS) != 0) { off |= Dress.FOOT; keep |= Dress.FOOT | Dress.SHIN; }
            Cast.Model k = cast.bare(cut, p), u = cast.under(cut, p); if (k == null || u == null) off = 0; else { B.draw(pick(k, near), mt, mask, cuts, 0, null, p.skin, p.underColor, p.skin, hurt, gone, glow, light, hide | ~keep & 0x7fff, p.marks() & ~255); B.draw(pick(u, near), mt, mask, 0, 0, null, p.underColor, trim(p.underColor), 0, hurt, gone, glow, light, hide | ~keep & 0x7fff, 0); } }
        B.draw(pick(b, near), mt, mask, cuts, b.set, looks, hero ? p.skin : b.hue(tintA), hero ? p.underColor : b.hue(tintB), hero ? p.ink : p == null ? 0 : p.skin, hurt, gone, glow, light, hide | off, hero ? p.marks() : 0); if (hero) { Cast.Model u = cast.part("under", p); if (u != null) B.draw(pick(u, near), mt, mask, 0, 0, null, p.underColor, trim(p.underColor), 0, hurt, gone, glow, light, hide, 0); }
        if (p != null && (mask & 2) != 0) { float[] m = hero ? mt : fitted(mt); B.headSet = 1; for (String k : PARTS) { if (k.equals("beard") && p.beard == 0) continue; Cast.Model h = cast.part(k, p); if (k.equals("hair")) { if (h != null) p.worn = h; else h = p.worn; /* the old hair stays until the new one is ready */ } if (h != null) B.draw(pick(h, near), m, mask, 0, k.equals("beard") ? 1 : 0, k.equals("beard") ? looks : null, p.hairColor, p.metal, p.skin, hurt, gone, glow, light, hide, 0); }
            if (near) for (int i = 0; i < Dress.PIERCE.length; i++) if ((p.pierced >> i & 1) != 0) { Cast.Model h = cast.pierce(i, p.ears, !p.female); if (h != null) B.draw(h.near, m, mask, 0, 1, looks, 0xffffff, p.metal, 0, hurt, gone, glow, light, 0, 0); } }
        if (p != null) B.headSet = hero ? 1 : 2; if (hat) for (String h : hats) B.draw(cast.get("wear_" + h).near, hero ? shrunk(mt) : mt, mask, 0, 0, tintA, tintB, hurt, gone, glow, light);
        if(lining!=null) B.draw(pick(lining,near),mt,mask,0,0,null,0x393240,0x736458,0,hurt,gone,glow,light,2<<20,0);
        for (int i = 0; i < on.length; i++) if (on[i] != null) { Wear w = worn[i]; B.draw(pick(on[i], near), mt, mask, 0, 0, null, w.color(), w.trim(), w.glow(), hurt, gone, glow, light, over(w, worn) << 20, w.rarity.aura()); }
        B.headSet = 0;
    }
    /** Clothes lie over each other: trousers at the skin, boots over trousers, tunics over both. Millimetres. */ private static int over(Wear w, Wear[] worn) { return switch (w.slot) { case LEGS -> 2; case FEET -> w.rarity.ordinal() > 0 ? 7 : 5; case CHEST -> w.line() == Wear.Line.PLATE ? 3 : 5; case CLOAK -> 4; default -> 0; }; }
    /** Seams of underwear: darker on light cloth, lighter on dark. */ private static int trim(int c) { int l = (c >> 16 & 255) * 3 + (c >> 8 & 255) * 6 + (c & 255); double k = l > 1400 ? .62 : 1.0, a = l > 1400 ? 0 : 70; int o = 0; for (int s = 0; s < 24; s += 8) o |= (int) Math.min(255, (c >> s & 255) * k + a) << s; return o; }
    /** Everything this person needs has been sculpted. */ static boolean ready(Cast c, int fit, Person p, Wear[] worn) { boolean ok = fit != 0 || c.part("body", p) != null; if (fit == 0) ok &= c.part("under", p) != null; ok &= c.part("hair", p) != null & (p.beard == 0 || c.part("beard", p) != null); for (int i = 0; i < Dress.PIERCE.length; i++) if ((p.pierced >> i & 1) != 0) ok &= c.pierce(i, p.ears, !p.female) != null; for (Wear w : worn) if (w != null && w.slot != Wear.Slot.SHIELD) ok &= c.wearable(fit, w, p != null && !p.female) != null; return ok; }
}
