import java.lang.reflect.*;
import java.util.*;

/** Finds out what keeps an object in memory: the shortest chain of references from the game, the threads or a static field. Needs the --add-opens options in OPENS. */
public final class Leak {
    static final String OPENS = "--add-opens=java.base/java.lang=ALL-UNNAMED --add-opens=java.base/java.util=ALL-UNNAMED --add-opens=java.base/java.util.concurrent=ALL-UNNAMED --add-opens=java.base/java.lang.ref=ALL-UNNAMED";
    private static final HashMap<Class<?>, Field[]> FIELDS = new HashMap<>(); private static final HashSet<Class<?>> STATICS = new HashSet<>();

    static String path(Object target, Object... roots) {
        IdentityHashMap<Object, Object[]> from = new IdentityHashMap<>(); ArrayDeque<Object> q = new ArrayDeque<>();
        for (Object r : roots) { from.put(r, new Object[]{null, "root"}); q.add(r); }
        for (Thread t : Thread.getAllStackTraces().keySet()) if (t != Thread.currentThread() && from.putIfAbsent(t, new Object[]{null, "thread " + t.getName()}) == null) q.add(t);
        while (!q.isEmpty() && from.size() < 9_000_000) {
            Object o = q.poll(); if (o == target) return chain(from, o); Class<?> c = o.getClass();
            if (c.isArray()) { if (!c.getComponentType().isPrimitive()) { Object[] a = (Object[]) o; for (int i = 0; i < a.length; i++) go(from, q, o, a[i], "[" + i + "]"); } continue; }
            for (Field f : fields(c)) try { go(from, q, o, f.get(o), f.getName()); } catch (Exception ignored) { /* not readable */ }
            if (STATICS.add(c)) statics(c, from, q);
        }
        return "no way found among " + from.size() + " objects";
    }
    private static void statics(Class<?> c, IdentityHashMap<Object, Object[]> from, ArrayDeque<Object> q) {
        String n = c.getName(); if (!n.startsWith("hp.") && !n.startsWith("engine.")) return;
        for (Field f : c.getDeclaredFields()) if (Modifier.isStatic(f.getModifiers()) && !f.getType().isPrimitive()) try { f.setAccessible(true); go(from, q, null, f.get(null), "static " + n + "." + f.getName()); } catch (Exception | LinkageError ignored) { /* not readable */ }
    }
    private static Field[] fields(Class<?> c) {
        return FIELDS.computeIfAbsent(c, k -> { ArrayList<Field> l = new ArrayList<>(); for (Class<?> d = k; d != null; d = d.getSuperclass()) { if (java.lang.ref.Reference.class == d) continue; for (Field f : d.getDeclaredFields()) if (!Modifier.isStatic(f.getModifiers()) && !f.getType().isPrimitive()) try { f.setAccessible(true); l.add(f); } catch (RuntimeException ignored) { /* closed package */ } } return l.toArray(new Field[0]); });
    }
    private static void go(IdentityHashMap<Object, Object[]> from, ArrayDeque<Object> q, Object o, Object to, String by) { if (to == null || to instanceof String || to instanceof Number) return; if (from.putIfAbsent(to, new Object[]{o, by}) == null) q.add(to); }
    private static String chain(IdentityHashMap<Object, Object[]> from, Object o) { ArrayDeque<String> l = new ArrayDeque<>(); while (o != null) { Object[] p = from.get(o); l.addFirst(p[1] + " (" + o.getClass().getSimpleName() + ")"); o = p[0]; } return String.join(" > ", l); }
}
