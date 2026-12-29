package hp;

import java.util.*;

/** Special powers of rare, very rare and legendary weapons. Saved by number: add new ones at the end. */
public enum Power {
    NONE("", ""), LEECH("Leeching", "Part of the damage you deal heals you"), GIANT("Giantslaying", "Two fifths more damage to golems and other big foes"), ECHO("Echoing", "One blow in five strikes twice"), THUNDER("Thundering", "One blow in four sends lightning to others nearby"), WIND("Windcutting", "Heavy attacks throw a blade of wind"), QUICK("Quickening", "A fifth faster and far less tiring"), FORTUNE("Fortunate", "Better finds from ores and fallen foes"), LASTING("Everlasting", "Never breaks"), SUN("Sunlit", "Lights the dark, a third stronger at night"), SPELL("Spellwoven", "Every blow gives back magic power");
    public final String title, about; Power(String t, String a) { title = t; about = a; }
    public static Power at(int i) { Power[] v = values(); return i < 0 || i >= v.length ? NONE : v[i]; }
    /** A power that makes sense on this kind of weapon and differs from another one. */
    static Power pick(Random r, Items.Type t, Power not) { while (true) { Power p = values()[1 + r.nextInt(values().length - 1)]; if (p == not || t.gun() && (p == WIND || p == SPELL) || p == WIND && t.kind == engine.combat.Weapon.Kind.DAGGERS) continue; return p; } }
    private static final String[] FIRST = {"Dawn", "Storm", "Ash", "Star", "Frost", "Moon", "Thorn", "Wyrm", "Sun", "Raven", "Tide", "Ember", "Night", "Sky", "Oath", "Dusk", "Iron", "Silver"}, BLADE = {"splitter", "vow", "whisper", "song", "bane", "render", "edge", "fall", "brand", "sorrow"}, BLUNT = {"breaker", "fall", "hymn", "crusher", "vow", "toll", "wrath", "anvil"}, POINT = {"seeker", "needle", "sting", "reach", "whisper", "lance", "vow"}, SHOT = {"caller", "voice", "judge", "thunder", "herald", "oath"};
    /** The own name of a legendary weapon. */
    static String name(Random r, Items.Type t) { String[] e = t.gun() ? SHOT : switch (Materials.hit(t)) { case BLUNT -> BLUNT; case PIERCE -> POINT; default -> BLADE; }; String a = FIRST[r.nextInt(FIRST.length)], b = e[r.nextInt(e.length)]; return a.toLowerCase().endsWith(b.substring(0, 1)) || a.equalsIgnoreCase(b) ? "Dawn" + b : a + b; }
}
