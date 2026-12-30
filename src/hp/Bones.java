package hp;

import static java.lang.foreign.ValueLayout.*;
import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;

/** Skeletons bent and placed by Rust, see core/src/anim. */
final class Bones extends engine.anim.Solver {
    private final MethodHandle rig, free, bend, quad, crawl, hands, ease, place, skin, clip, clipFree, clipAt, gaits, style, fight, travel, soft, softFree, softUpdate, flesh, fleshFree, fleshUpdate, hit;
    Bones(SymbolLookup lib, Linker l, Linker.Option in) {
        AddressLayout P = ADDRESS; OfInt I = JAVA_INT; OfDouble D = JAVA_DOUBLE; java.util.function.BiFunction<String, FunctionDescriptor, MethodHandle> f = (n, d) -> l.downcallHandle(lib.find("hp_" + n).orElseThrow(), d, in);
        rig = f.apply("rig", FunctionDescriptor.of(P, P, I, P, I, D)); free = f.apply("rig_free", FunctionDescriptor.ofVoid(P)); bend = f.apply("bend", FunctionDescriptor.of(I, P, P, P, P)); quad = f.apply("quad", FunctionDescriptor.of(I, P, P, P, D, P)); crawl = f.apply("crawl", FunctionDescriptor.of(I, P, P, P, D, P, I));
        hands = f.apply("hands", FunctionDescriptor.of(I, P, P, P)); ease = f.apply("ease", FunctionDescriptor.of(I, P, P, P, D)); place = f.apply("place", FunctionDescriptor.of(I, P, P, P, P, P, P, P, P, P)); skin = f.apply("skin", FunctionDescriptor.of(I, P, P, P, P, P, P, P, P));
        clip = f.apply("clip", FunctionDescriptor.of(P, P, P, I)); clipFree = f.apply("clip_free", FunctionDescriptor.ofVoid(P)); clipAt = f.apply("clip_at", FunctionDescriptor.of(I, P, D, P)); gaits = f.apply("gaits", FunctionDescriptor.of(P, P)); style = f.apply("style", FunctionDescriptor.of(P, P, P, D, P, P, P));
        fight = f.apply("fight", FunctionDescriptor.of(I, P, P, P, P, P, P, P, P, D)); travel = f.apply("travel", FunctionDescriptor.of(I, P, P, P, P));
        soft = f.apply("soft", FunctionDescriptor.of(P, P, P, D)); softFree = f.apply("soft_free", FunctionDescriptor.ofVoid(P)); softUpdate = f.apply("soft_update", FunctionDescriptor.of(I, P, P, P, I, P, P, P, P, D)); flesh = f.apply("flesh", FunctionDescriptor.of(P, P)); fleshFree = f.apply("flesh_free", FunctionDescriptor.ofVoid(P));
        fleshUpdate = f.apply("flesh_update", FunctionDescriptor.of(D, P, P, P, P, P, P, P, P, P)); hit = f.apply("hit", FunctionDescriptor.of(I, P, P, P, P, I, I, P));
    }
    /** Lives as long as the skeleton that holds it. */ private record Kept(MemorySegment at) { }
    private static Object kept(MemorySegment s, MethodHandle free) { var k = new Kept(s); Core.give(k, () -> { try { free.invokeExact(s); } catch (Throwable t) { throw Core.bad(t); } }); return k; }
    private static MemorySegment of(double[] a) { return a == null ? MemorySegment.NULL : MemorySegment.ofArray(a); }
    private static MemorySegment at(Object r) { return ((Kept) r).at; }
    private static boolean told; private static boolean fine(int r) { if (r != 1 && !told) { told = true; engine.core.Log.error("a body is moved with Java", null); } return r == 1; }
    private static void hold(Object r) { java.lang.ref.Reference.reachabilityFence(r); }
    @Override public Object rig(double[] table, int[] ids, double hand) {
        try { var s = (MemorySegment) rig.invokeExact(of(table), table.length / WIDE, MemorySegment.ofArray(ids), ids.length, hand); if (s.address() == 0) { engine.core.Log.error("a skeleton is bent with Java", null); return null; } return kept(s, free); } catch (Throwable t) { throw Core.bad(t); }
    }
    @Override public boolean bend(Object r, double[] c, double[] with, double[] out) { try { return fine((int) bend.invokeExact(at(r), of(c), of(with), of(out))); } catch (Throwable t) { throw Core.bad(t); } finally { hold(r); } }
    @Override public boolean quad(Object r, double[] build, double[] state, double dt, double[] out) { try { return fine((int) quad.invokeExact(at(r), of(build), of(state), dt, of(out))); } catch (Throwable t) { throw Core.bad(t); } finally { hold(r); } }
    @Override public boolean crawl(Object r, double[] build, double[] state, double dt, double[] out) { try { return fine((int) crawl.invokeExact(at(r), of(build), of(state), dt, of(out), out.length / 4)); } catch (Throwable t) { throw Core.bad(t); } finally { hold(r); } }
    @Override public boolean hands(double[] state, double[] asked, double[] out) { try { return fine((int) hands.invokeExact(of(state), of(asked), of(out))); } catch (Throwable t) { throw Core.bad(t); } }
    @Override public boolean ease(Object r, double[] q, double[] kept, double most) { try { return fine((int) ease.invokeExact(at(r), of(q), of(kept), most)); } catch (Throwable t) { throw Core.bad(t); } finally { hold(r); } }
    @Override public boolean place(Object r, double[] q, double[] root, double[] where, double[] joint, double[] size, double[] had, double[] wq, double[] wp) { try { return fine((int) place.invokeExact(at(r), of(q), of(root), of(where), of(joint), of(size), of(had), of(wq), of(wp))); } catch (Throwable t) { throw Core.bad(t); } finally { hold(r); } }
    @Override public boolean skin(Object r, double[] wq, double[] wp, double[] eye, double[] size, double[] shape, double[] sway, float[] out) { try { return fine((int) skin.invokeExact(at(r), of(wq), of(wp), of(eye), of(size), of(shape), of(sway), MemorySegment.ofArray(out))); } catch (Throwable t) { throw Core.bad(t); } finally { hold(r); } }
    @Override public Object clip(double[] t, double[] k) { try { return kept((MemorySegment) clip.invokeExact(of(t), of(k), t.length), clipFree); } catch (Throwable t1) { throw Core.bad(t1); } }
    @Override public boolean at(Object c, double x, double[] out) { try { return fine((int) clipAt.invokeExact(at(c), x, of(out))); } catch (Throwable t) { throw Core.bad(t); } finally { hold(c); } }
    private static MemorySegment list(Object[] a) { long[] l = new long[a.length]; for (int i = 0; i < l.length; i++) l[i] = a[i] == null ? 0 : at(a[i]).address(); return MemorySegment.ofArray(l); }
    /** Styles and ways of walking are made once and stay, together with their clips. */ private static final java.util.List<Object[]> STAY = java.util.Collections.synchronizedList(new java.util.ArrayList<>());
    @Override public Object gaits(Object[] clips) { try { STAY.add(clips); var s = (MemorySegment) gaits.invokeExact(list(clips)); return s.address() == 0 ? null : new Kept(s); } catch (Throwable t) { throw Core.bad(t); } }
    @Override public Object style(double[] ready, double[] guard, double speed, int[] many, Object[] clips, double[] numbers) { try { STAY.add(clips); var s = (MemorySegment) style.invokeExact(of(ready), of(guard), speed, MemorySegment.ofArray(many), list(clips), of(numbers)); return s.address() == 0 ? null : new Kept(s); } catch (Throwable t) { throw Core.bad(t); } }
    private static MemorySegment or(Object r) { return r == null ? MemorySegment.NULL : at(r); }
    @Override public boolean fight(Object gaits, Object style, Object attack, Object act, Object dodge, double[] fighter, double[] flow, double[] out, double dt) { try { return fine((int) fight.invokeExact(at(gaits), at(style), or(attack), or(act), at(dodge), of(fighter), of(flow), of(out), dt)); } catch (Throwable t) { throw Core.bad(t); } finally { hold(attack); hold(act); hold(dodge); } }
    @Override public boolean travel(Object gaits, double[] s, double[] stance, double[] out) { try { return fine((int) travel.invokeExact(at(gaits), of(s), of(stance), of(out))); } catch (Throwable t) { throw Core.bad(t); } }
    @Override public Object soft(Object r, int[] lies, double t) { try { return kept((MemorySegment) soft.invokeExact(at(r), MemorySegment.ofArray(lies), t), softFree); } catch (Throwable e) { throw Core.bad(e); } finally { hold(r); } }
    @Override public boolean soft(Object s, Object r, double[] air, boolean fresh, double[] q, double[] wq, double[] wp, double[] had, double quick) { try { return fine((int) softUpdate.invokeExact(at(s), at(r), of(air), fresh ? 1 : 0, of(q), of(wq), of(wp), of(had), quick)); } catch (Throwable t) { throw Core.bad(t); } finally { hold(s); hold(r); } }
    @Override public Object flesh(Object r) { try { return kept((MemorySegment) flesh.invokeExact(at(r)), fleshFree); } catch (Throwable t) { throw Core.bad(t); } finally { hold(r); } }
    @Override public double flesh(Object s, Object r, double[] how, double[] wq, double[] wp, double[] wide, double[] shape, double[] weight, double[] out) { try { double d = (double) fleshUpdate.invokeExact(at(s), at(r), of(how), of(wq), of(wp), of(wide), of(shape), of(weight), of(out)); fine(d < 0 ? 0 : 1); return d; } catch (Throwable t) { throw Core.bad(t); } finally { hold(s); hold(r); } }
    @Override public int hit(Object r, double[] wq, double[] wp, double[] line, boolean sweep, int mask, double[] out) { try { int n = (int) hit.invokeExact(at(r), of(wq), of(wp), of(line), sweep ? 1 : 0, mask, of(out)); fine(n < 0 ? 0 : 1); return n; } catch (Throwable t) { throw Core.bad(t); } finally { hold(r); } }
}
