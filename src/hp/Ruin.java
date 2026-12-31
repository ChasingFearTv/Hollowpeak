package hp;

/** A settlement of realms that came to an end (core/src/realm/ruin.rs): planned whole, then broken by one thing that happened to it. */
public final class Ruin {
    static final int REACH = 130; public static final String[] EVENTS = {"Drowned Quay", "Bellfall", "Briar Crown"};
    static final String[] ABOUT = {"Drowned quay. The low streets went to the water", "Fallen town. The bell tower lies across the square", "Overgrown town. The forest came through the wall"};
    /** What somebody wrote down before leaving. Each tells where the chest is. */
    static final String[] PAGES = {
        "The harbor master wrote every spring how far the water had come up the steps. In the last spring there were no steps left.\n\nOne house stands on rock. We laid the long walk to it on posts, high enough for any tide, and carried there what the town still owned.\n\nMind the edge. There are planks missing.",
        "Master Orrin said the foundations would hold a bigger bell. They held it for nine days.\n\nIt fell across the square at noon, and the old arcade caught it. You can still walk through below.\n\nThe sexton keeps the alms in the stump of the tower, where the door faces the square. Nobody else likes to go in there.",
        "First the roots lifted the wall. Then there was a birch in the baker's yard, and nobody had planted it.\n\nWe left the houses on that side one after the other. The chapel we never closed. It has moss for a carpet now, and the birds sing the hours.\n\nWhat we could not carry stands inside, away from the door."};
    public final int x, y, z, folk, event, radius, buildings, rooms; public final String name; /** The chest that is worth the way, and the lectern with the pages. */ public final int[] prize, book; /** Where one can stand and get to both. */ final int[] start;
    Ruin(Core.Numbers n) { x = n.i(); y = n.i(); z = n.i(); name = "Old " + Town.name(n.i()); folk = n.i(); event = n.i(); radius = n.i(); buildings = n.i(); rooms = n.i(); prize = n.i(3); start = n.i(3); book = n.i(3); }
    String tag(String what) { return what + ":" + x + ":" + z; }
    boolean holds(double px, double pz) { return Math.hypot(px - x, pz - z) < radius + 14; }
}
