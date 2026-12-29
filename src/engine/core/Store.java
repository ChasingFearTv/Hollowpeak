package engine.core;

import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.function.Supplier;
import java.util.zip.*;

/**
 * Keeps things on disk that take long to work out and always come out the same: painted textures, for example.
 * Every entry remembers which code made it. When that code changes, the entry is made anew by itself.
 */
public final class Store {
    /** Finished work that came with the game (-Dengine.made), never written to. */ private static final Path SHIPPED = System.getProperty("engine.made") == null ? null : Path.of(System.getProperty("engine.made"));
    private static final java.util.concurrent.atomic.LongAdder shipped = new java.util.concurrent.atomic.LongAdder(),
            reused = new java.util.concurrent.atomic.LongAdder(), rebuilt = new java.util.concurrent.atomic.LongAdder();
    public static String report() {
        return "Asset cache: bundled=" + shipped.sum() + " local=" + reused.sum() + " generated=" + rebuilt.sum();
    }
    private static volatile Path dir; private Store() { }
    /** Where to keep things. Until this is called nothing is kept, and everything is worked out each time. */
    public static void in(Path d) { try { Files.createDirectories(d); dir = d; } catch (IOException e) { Log.error("no place to keep finished work", e); dir = null; } }

    /** The folder for finished work, null when nothing is kept. */ public static Path dir() { return dir; }

    /** A number for the code of these classes, with everything that is written inside them. */
    public static long code(Class<?>... cs) {
        CRC32C c = new CRC32C(); ArrayDeque<Class<?>> todo = new ArrayDeque<>(List.of(cs)); HashSet<Class<?>> seen = new HashSet<>();
        while (!todo.isEmpty()) { Class<?> k = todo.poll(); if (!seen.add(k)) continue; String n = k.getName(); try (InputStream in = k.getResourceAsStream(n.substring(n.lastIndexOf('.') + 1) + ".class")) { if (in == null) return 0; c.update(in.readAllBytes()); } catch (IOException e) { return 0; } todo.addAll(Arrays.stream(k.getDeclaredClasses()).sorted(Comparator.comparing(Class::getName)).toList()); }
        return c.getValue() | 1L << 40;
    }
    /** The parts called this from last time, or newly made and kept for next time. Code 0 means: never keep. */
    public static byte[][] get(String name, long code, Supplier<byte[][]> make) {
        Path d = dir, f = d == null || code == 0 ? null : d.resolve(name + ".bin");
        for (Path q : new Path[]{SHIPPED == null || code == 0 ? null : SHIPPED.resolve(name + ".bin"), f}) if (q != null && Files.exists(q)) try (DataInputStream in = new DataInputStream(new BufferedInputStream(Files.newInputStream(q), 65536))) { byte[][] r = read(in, code); if (r != null) { (q == f ? reused : shipped).increment(); return r; } } catch (IOException | RuntimeException e) { Log.info("not usable: " + name + " (" + e + ")"); }
        rebuilt.increment(); byte[][] r = make.get(); if (f == null) return r;
        try { Path t = Files.createTempFile(d, name, ".tmp"); try (DataOutputStream out = new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(t), 1 << 20))) { write(out, code, r); } try { Files.move(t, f, StandardCopyOption.REPLACE_EXISTING); } catch (IOException e) { Files.deleteIfExists(t); /* another window has it open: it is the same thing */ } } catch (IOException e) { Log.info("could not keep " + name + " (" + e + ")"); }
        return r;
    }
    private static byte[][] read(DataInputStream in, long code) throws IOException {
        if (in.readInt() != 0x53544f31 || in.readLong() != code) return null; int n = in.readInt(); if (n < 0 || n > 100000) return null; byte[][] r = new byte[n][]; CRC32C c = new CRC32C();
        for (int i = 0; i < n; i++) { int l = in.readInt(); if (l < 0) continue; if (l > 256 * 1024 * 1024) return null;
            r[i] = new byte[l]; in.readFully(r[i]); c.update(r[i]); } return in.readLong() == c.getValue() ? r : null;
    }
    private static void write(DataOutputStream out, long code, byte[][] r) throws IOException {
        out.writeInt(0x53544f31); out.writeLong(code); out.writeInt(r.length); CRC32C c = new CRC32C(); for (byte[] b : r) { if (b == null) { out.writeInt(-1); continue; } out.writeInt(b.length); out.write(b); c.update(b); } out.writeLong(c.getValue());
    }
}
