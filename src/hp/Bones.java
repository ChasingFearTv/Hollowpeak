package hp;

import static java.lang.foreign.ValueLayout.*;
import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;

/** Skeletons bent and placed by Rust, see core/src/anim. */
final class Bones extends engine.anim.Solver {
    private final MethodHandle rig, free, bend, quad, crawl, hands, ease, place, skin;
    Bones(SymbolLookup lib, Linker l, Linker.Option in) {
        AddressLayout P = ADDRESS; OfInt I = JAVA_INT; OfDouble D = JAVA_DOUBLE; java.util.function.BiFunction<String, FunctionDescriptor, MethodHandle> f = (n, d) -> l.downcallHandle(lib.find("hp_" + n).orElseThrow(), d, in);
        rig = f.apply("rig", FunctionDescriptor.of(P, P, I, P, I, D)); free = f.apply("rig_free", FunctionDescriptor.ofVoid(P)); bend = f.apply("bend", FunctionDescriptor.of(I, P, P, P, P)); quad = f.apply("quad", FunctionDescriptor.of(I, P, P, P, D, P)); crawl = f.apply("crawl", FunctionDescriptor.of(I, P, P, P, D, P, I));
        hands = f.apply("hands", FunctionDescriptor.of(I, P, P, P)); ease = f.apply("ease", FunctionDescriptor.of(I, P, P, P, D)); place = f.apply("place", FunctionDescriptor.of(I, P, P, P, P, P, P, P, P, P)); skin = f.apply("skin", FunctionDescriptor.of(I, P, P, P, P, P, P, P, P));
    }
    /** Lives as long as the skeleton that holds it. */ private record Kept(MemorySegment at) { }
    private static MemorySegment of(double[] a) { return a == null ? MemorySegment.NULL : MemorySegment.ofArray(a); }
    private static MemorySegment at(Object r) { return ((Kept) r).at; }
    private static boolean told; private static boolean fine(int r) { if (r != 1 && !told) { told = true; engine.core.Log.error("a body is moved with Java", null); } return r == 1; }
    private static void hold(Object r) { java.lang.ref.Reference.reachabilityFence(r); }
    @Override protected Object rig(double[] table, int[] ids, double hand) {
        try { var s = (MemorySegment) rig.invokeExact(of(table), table.length / 14, MemorySegment.ofArray(ids), ids.length, hand); if (s.address() == 0) { engine.core.Log.error("a skeleton is bent with Java", null); return null; } var k = new Kept(s); Core.give(k, () -> { try { free.invokeExact(s); } catch (Throwable t) { throw Core.bad(t); } }); return k; } catch (Throwable t) { throw Core.bad(t); }
    }
    @Override protected boolean bend(Object r, double[] c, double[] with, double[] out) { try { return fine((int) bend.invokeExact(at(r), of(c), of(with), of(out))); } catch (Throwable t) { throw Core.bad(t); } finally { hold(r); } }
    @Override protected boolean quad(Object r, double[] build, double[] state, double dt, double[] out) { try { return fine((int) quad.invokeExact(at(r), of(build), of(state), dt, of(out))); } catch (Throwable t) { throw Core.bad(t); } finally { hold(r); } }
    @Override protected boolean crawl(Object r, double[] build, double[] state, double dt, double[] out) { try { return fine((int) crawl.invokeExact(at(r), of(build), of(state), dt, of(out), out.length / 4)); } catch (Throwable t) { throw Core.bad(t); } finally { hold(r); } }
    @Override protected boolean hands(double[] state, double[] asked, double[] out) { try { return fine((int) hands.invokeExact(of(state), of(asked), of(out))); } catch (Throwable t) { throw Core.bad(t); } }
    @Override protected boolean ease(Object r, double[] q, double[] kept, double most) { try { return fine((int) ease.invokeExact(at(r), of(q), of(kept), most)); } catch (Throwable t) { throw Core.bad(t); } finally { hold(r); } }
    @Override protected boolean place(Object r, double[] q, double[] root, double[] where, double[] joint, double[] size, double[] had, double[] wq, double[] wp) { try { return fine((int) place.invokeExact(at(r), of(q), of(root), of(where), of(joint), of(size), of(had), of(wq), of(wp))); } catch (Throwable t) { throw Core.bad(t); } finally { hold(r); } }
    @Override protected boolean skin(Object r, double[] wq, double[] wp, double[] eye, double[] size, double[] shape, double[] sway, float[] out) { try { return fine((int) skin.invokeExact(at(r), of(wq), of(wp), of(eye), of(size), of(shape), of(sway), MemorySegment.ofArray(out))); } catch (Throwable t) { throw Core.bad(t); } finally { hold(r); } }
}
