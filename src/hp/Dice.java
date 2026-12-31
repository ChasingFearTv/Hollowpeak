package hp;
import engine.phys.Body; import java.util.Random;

/** The chances of one creature: the numbers of java.util.Random, but the seed lies in the creature's record, where Rust goes on with it. See dice.rs. */
final class Dice extends Random {
    private static final int SEED = 46, NEXT = 47, HAS = 48; private static final long MASK = (1L << 48) - 1; private final long at;
    Dice(Body b, long seed) { super(0); at = b.at; setSeed(seed); }
    @Override public synchronized void setSeed(long s) { if (at == 0) return; Body.whole(at, SEED, (s ^ 0x5DEECE66DL) & MASK); Body.is(at, HAS, false); }
    @Override protected int next(int bits) { long s = Body.whole(at, SEED, Body.whole(at, SEED) * 0x5DEECE66DL + 0xBL & MASK); return (int) (s >>> 48 - bits); }
    @Override public synchronized double nextGaussian() {
        if (Body.is(at, HAS)) { Body.is(at, HAS, false); return Body.number(at, NEXT); } double a, b, s; do { a = 2 * nextDouble() - 1; b = 2 * nextDouble() - 1; s = a * a + b * b; } while (s >= 1 || s == 0);
        double k = StrictMath.sqrt(-2 * StrictMath.log(s) / s); Body.number(at, NEXT, b * k); Body.is(at, HAS, true); return a * k;
    }
}
