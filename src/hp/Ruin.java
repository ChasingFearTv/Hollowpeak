package hp;

/** A settlement of realms that came to an end (core/src/realm/ruin.rs): planned whole, then broken by one thing that happened to it. */
public final class Ruin {
    static final int REACH = 130; static final String[] EVENTS = {"Drowned Quay", "Bellfall", "Briar Crown"};
    static final String[] ABOUT = {"Drowned quay. The low streets went to the water", "Fallen town. The bell tower lies across the square", "Overgrown town. The forest came through the wall"};
    public final int x, y, z, folk, event, radius, buildings, rooms; public final String name; /** What is worth the way: a floor to stand on. */ public final int[] prize;
    Ruin(Core.Numbers n) { x = n.i(); y = n.i(); z = n.i(); name = "Old " + Town.name(n.i()); folk = n.i(); event = n.i(); radius = n.i(); buildings = n.i(); rooms = n.i(); prize = n.i(3); }
    long key() { return Chunk.key(x, z); }
}
