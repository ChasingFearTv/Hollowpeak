package engine.phys;
import java.lang.foreign.*; import java.lang.ref.Cleaner; import java.util.ArrayDeque;
import static java.lang.foreign.ValueLayout.*;

/** The numbers of one creature, all in one record outside of Java's memory, so that Rust and Java read and write the same ones. Every slot has eight bytes: a double, or a whole number, where yes is 1.
 * creature.rs names the same slots in the same order: change both. A record lives as long as somebody holds its Body, and its place is not used again for a while after that. */
public final class Body {
    /** What the slots are, in order. */
    public static final String SLOTS = "x y z vx vy vz w h step tall drift wet marks wallX wallZ fell slope nx ny nz hp max yaw hurt scale size stun frozen burning bleeding age dieAge hurtBy poison webbed scorched mask cuts fit dead might vis rest emerging rise wantHop seed gauss gaussed kind target hx hy hz marked pause goal tx tz cool think calmed lastX lastZ sound stuck side scared thrower last routed hopT flee mate chat trust npcKey jumpCd role castT furious outlaw left rooted slumber fedBy nap lizard bow turnT fed lured warned watched bend bendT crossing called lord leap power feat haste hits bit combo throwT leapX leapZ swim_in swim_under swim_bite swim_look swim_shoreX swim_shoreZ swim_splash facts den place marchX marchZ";
    /** The slots of a thing on the ground, see items.rs. */ public static final String THING = "x y z vx vy vz age spin lift rest show id n max plain smells gone "; public static final int SMALL = 24;
    /** Slots of a record, more than have names. */ public static final int NUMBERS = 160;
    /** Hands out empty records and takes them back. Core puts Rust in this place. */
    public interface Maker { long make(); void give(long at); }
    /** Without Rust: pages of records that stay until the end. */
    private static final class Pages implements Maker {
        private final int numbers; private long next, end; Pages(int numbers) { this.numbers = numbers; } private final ArrayDeque<Long> free = new ArrayDeque<>();
        public synchronized long make() {
            long size = numbers * 8L; if (free.size() > 1024) { long r = free.poll(); ALL.asSlice(r, size).fill((byte) 0); return r; }
            if (next == end) { next = Arena.global().allocate(size * 256, 64).address(); end = next + size * 256; } long r = next; next += size; return r;
        }
        public synchronized void give(long at) { free.add(at); }
    }
    private static final MemorySegment ALL = MemorySegment.NULL.reinterpret(Long.MAX_VALUE); private static final Cleaner DONE = Cleaner.create();
    public static volatile Maker maker = new Pages(NUMBERS), things = new Pages(SMALL);
    /** Where the record is. */ public final long at;
    public Body() { this(maker); }
    public Body(Maker m) { long r = at = m.make(); DONE.register(this, () -> m.give(r)); }

    public static double number(long r, int i) { return ALL.get(JAVA_DOUBLE, r + i * 8L); } public static double number(long r, int i, double v) { ALL.set(JAVA_DOUBLE, r + i * 8L, v); return v; }
    public static long whole(long r, int i) { return ALL.get(JAVA_LONG, r + i * 8L); } public static long whole(long r, int i, long v) { ALL.set(JAVA_LONG, r + i * 8L, v); return v; }
    public static boolean is(long r, int i) { return ALL.get(JAVA_LONG, r + i * 8L) != 0; } public static boolean is(long r, int i, boolean v) { ALL.set(JAVA_LONG, r + i * 8L, v ? 1 : 0); return v; }
    /** One bit of the marks of a Mover. */ static boolean mark(long r, int bit) { return (whole(r, 12) & bit) != 0; } static boolean mark(long r, int bit, boolean v) { long k = whole(r, 12); whole(r, 12, v ? k | bit : k & ~bit); return v; }
}
