package hp;

import java.util.*;

/** What the signposts along the trails of realms say (core/src/realm/trail.rs plans them). */
public final class Trail {
    /** Cells whose trails may come close to a place, to each side. */ static final int BACK = 2, ON = 1;
    static final String[] WAYS = {"East", "South-east", "South", "South-west", "West", "North-west", "North", "North-east"}, KINDS = {"a hamlet", "a village", "a town", "the great town of this land", "nobody lives there any more"};
    /** One arrow: way as eighths from east over south, kind 0 to 3 a settlement by size and 4 a ruin. */ public record Arrow(int way, int kind, String name, int x, int z, int far) { }
    public record Post(int x, int y, int z, List<Arrow> arrows) {
        boolean is(int px, int py, int pz) { return py >= y && py <= y + 3 && Math.abs(px - x) + Math.abs(pz - z) <= (py == y + 2 ? 1 : 0); }
        /** The page that opens when somebody reads it. */ String text() {
            StringBuilder b = new StringBuilder(); int way = -1;
            for (Arrow a : arrows) { if (b.length() > 0) b.append(a.way == way ? "\n" : "\n\n"); b.append(a.way == way ? "Further on: " : WAYS[a.way] + ": ").append(a.name).append(", ").append(KINDS[a.kind]).append(". ").append(far(a.far)); way = a.way; }
            return b.toString();
        }
    }
    /** How far something is, in words for a walker: about 4.3 blocks a second. */ static String far(int d) { int min = Math.round(d / 258f); return d < 40 ? "Right here" : (d + 5) / 10 * 10 + " blocks, " + (min < 1 ? "less than a minute" : min == 1 ? "about a minute" : "about " + min + " minutes") + " on foot"; }
    public static String WAY(int i) { return WAYS[i]; } public static String KIND(int i) { return KINDS[i]; }
    public final List<Post> posts = new ArrayList<>();
    Trail(Core.Numbers n) { for (int k = n.i(); k > 0; k--) { int x = n.i(), y = n.i(), z = n.i(); ArrayList<Arrow> l = new ArrayList<>(); for (int i = n.i(); i > 0; i--) { int way = n.i(), kind = n.i(); String name = (kind == 4 ? "Old " : "") + Town.name(n.i()); l.add(new Arrow(way, kind, name, n.i(), n.i(), n.i())); } posts.add(new Post(x, y, z, l)); } }
}
