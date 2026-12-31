package hp;

import java.io.*;
import java.util.ArrayList;

/**
 * The long story under all the small ones. In every old place whose pages the hero reads lies a loose leaf by the same hand:
 * the foreman who built the first towns, and what he left undone. It explains why the wells went dark, why the dead walk,
 * why golems wait and gruks ask for toll. Seven leaves tell it, and then it is the hero's turn to pay some of it back.
 */
public final class Leaves {
    public static final String[][] TEXT = {
        {"The List", "Whoever finds this: I was the foreman. I had a hundred masons, forty clay men and one list. The wall, the wells, the lamps in the wells, the road between the towns.\nI have crossed out nearly everything. This place I have not."},
        {"The Clay Men", "The clay men do not tire. They carry, they stop, they wait for me to say the word. I told the ones below that I would be back before evening.\nI say that to everyone. I had not meant it as a lie."},
        {"The Light in the Wells", "We hung a shining stone in every well, so that what lives in the water would stay clear and mild. Then the winter was long, and someone asked whether the stones give warmth. They do, a little.\nI signed the paper. I did not ask what the water would do in the dark."},
        {"What We Borrowed", "From the old graves we took only what nobody needed. A cup. A bell. One crown, for the opening of the gate. I wrote \u201cborrowed\u201d beside each of them, in my own hand.\nThe dead can read. I had not thought of that."},
        {"The Toll", "The gruks were here before the road. We promised their chief a share of every cart. It was a good promise, and it lasted until the first hard year.\nThen we called them thieves. It was easier to build a fence than to pay."},
        {"An Hour Too Many", "I am old. I asked the Hour, the one that was left over, for time enough to go round and put it right. It is kind, but it is only an hour.\nI spent it writing this down and carrying it to the places where it belongs. Perhaps that was the wrong use for it. Perhaps it was the only one."},
        {"For the One Who Comes After", "Now you have the whole list. Give the light back. Give the crown back. Pay for the road. Tell the clay men that the day is over.\nYou do not have to do all of it, and you do not have to do it well. I only ask you to begin. I pressed my hand into the first wall, low down on the left. Put yours beside it when you pass."}};
    /** Old places that must be put right without a fight before the debt counts as paid. */ public static final int DEBT = 3;

    private final Game g; /** Leaves found so far. */ public int found; /** The debt is paid. */ public boolean paid; private int peace;
    Leaves(Game g) { this.g = g; }

    /** The hero read the pages of one more old place. */
    void leaf() {
        if (found >= TEXT.length) return; String[] t = TEXT[found++]; g.player.lore.fresh++; int n = found;
        g.later(1.2, () -> { g.hud.goal("A loose leaf fell out: " + t[0] + " (" + n + " of " + TEXT.length + ")"); g.sound.ui("bell", .4, 1.2); });
        g.player.growth.gain(40); if (found == TEXT.length) { g.player.growth.gain(300); g.done.add("the foreman"); hammer(); }
    }
    /** His old hammer is wrapped in the last leaf. */
    private void hammer() {
        Items.Tool t = new Items.Tool(Items.Type.HAMMER, 5, 3, 0, Rarity.LEGENDARY, Power.GIANT, Power.LASTING); t.name = "The Foreman's Word"; Items.Stack s = new Items.Stack(t); Actor a = g.player.a; g.hud.got(new Items.Stack(t)); if (g.player.bag.add(s) > 0) g.drop(s, a.m.x(), a.m.y() + 1, a.m.z(), 0, 2, 0);
    }
    /** An old place was put right without a fight. */
    void peace() {
        peace++; if (paid || !complete() || peace < DEBT) return; paid = true; g.player.growth.gain(400);
        g.later(6, () -> { g.hud.banner("The list is done", "Somewhere a hundred hands are being washed"); g.player.a.act(engine.anim.Gesture.CHEER); if (g.player.perks.n(Perk.HANDS) < Perk.HANDS.most) g.player.perks.give(Perk.HANDS); });
    }
    public boolean complete() { return found >= TEXT.length; }
    public int peaces() { return peace; }
    /** What to do next, in a few words. */
    public String task() { return !complete() ? "Read the old pages of more places: leaf " + found + " of " + TEXT.length : !paid ? "Give back what was taken: " + Math.min(DEBT, peace) + " of " + DEBT + " places at peace" : "The list is done"; }
    public String about() { return found == 0 ? "They say the first towns were built by one foreman with a hundred masons, and that he left in the middle of the work. Nobody remembers why. Perhaps the old places do." : TEXT[found - 1][1]; }
    /** The leaves found so far. */ public ArrayList<String[]> pages() { ArrayList<String[]> l = new ArrayList<>(); for (int i = 0; i < found; i++) l.add(TEXT[i]); return l; }

    void clear() { found = peace = 0; paid = false; }
    void write(DataOutput o) throws IOException { o.writeInt(found); o.writeInt(peace); o.writeBoolean(paid); }
    void read(DataInput i) throws IOException { found = i.readInt(); peace = i.readInt(); paid = i.readBoolean(); }
}
