package hp;

import java.util.*;

/**
 * pesoGems, the money of the whole planet. Every gem has one of five colours, and the colour tells its worth: a creature
 * that carries much drops gems of the higher colours. In the bag they are simply counted.
 */
public final class Peso {
    /** Worth of a white, green, blue, purple and golden gem. */
    public static final int[] WORTH = {1, 5, 20, 100, 500};
    public static final String[] COLOR = {"white", "green", "blue", "purple", "golden"};
    /** The most gems one purse falls apart into. */
    private static final int PIECES = 7;

    private Peso() { }

    /** Which colour a gem (or a pile) of this worth has, 0 to 4. The colours are those of the rarity steps. */
    public static int step(int n) { int s = 0; while (s < 4 && n >= WORTH[s + 1]) s++; return s; }
    public static String say(int n) { return n + (n == 1 ? " pesoGem" : " pesoGems"); }

    /** Splits an amount into gems, the most precious first. The last one takes what is left when there would be too many. */
    public static List<Integer> split(int n) {
        ArrayList<Integer> l = new ArrayList<>();
        for (int s = 4; s >= 0 && n > 0; s--) while (n >= WORTH[s]) {
            if (l.size() == PIECES - 1) { l.add(n); return l; }
            l.add(WORTH[s]); n -= WORTH[s];
        }
        return l;
    }

    /** What a creature carries. might is 0 for ordinary foes and up to 3 for bosses. */
    public static int purse(Actor.Kind k, double might, Random r) {
        double n = switch (k) {
            case GLOB -> r.nextInt(5) < 2 ? 1 + r.nextInt(4) : 0;
            case GRUK -> 2 + r.nextInt(11);
            case BONELING -> 1 + r.nextInt(5);
            case GOLEM -> 60 + r.nextInt(110);
            case OGRE -> 25 + r.nextInt(40);
            case TROLL, GARGOYLE -> 12 + r.nextInt(30);
            case BULL -> 40 + r.nextInt(70);
            case MIMIC -> 60 + r.nextInt(120); /* they eat gems */
            case WEAVER -> r.nextInt(16);
            case HOUND, LYNX -> 0; case BARROW -> 60 + r.nextInt(120); /* what they were buried with */ case COLOSSUS -> 0; case HAG -> 15 + r.nextInt(30); case SEXTON -> 30 + r.nextInt(60); /* it opens graves too */ case GUTTER -> 6 + r.nextInt(16); case WAX -> 0; case WIDOW -> 50 + r.nextInt(90); /* it sits on what others locked away */ case SALT -> 20 + r.nextInt(40); case TOAD, MOON -> 0; case BASILISK -> 10 + r.nextInt(40); case DRAKE -> 25 + r.nextInt(50); case MANTICORE -> 20 + r.nextInt(60); case HYDRA -> 90 + r.nextInt(140); case TOLLKEEPER -> 90 + r.nextInt(140); case LICH -> 70 + r.nextInt(110);
            case WRAITH -> 8 + r.nextInt(24);
            case QUEEN -> 90 + r.nextInt(120);
            case DRAGON -> 420 + r.nextInt(500);
            default -> 0;
        };
        if(k==Actor.Kind.BONELING) return (int)n;
        n*=.33; /* now and then someone has robbed a traveller */
        return (int) Math.round(n * (1 + might * 2.6));
    }
}
