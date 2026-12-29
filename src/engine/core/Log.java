package engine.core;
import java.io.*; import java.nio.file.*;
/** Console plus a log file, so a problem on the player's machine leaves a trace. */
public final class Log {
    private static PrintWriter out; public static volatile int errors;
    public static void open(Path f) { try { Files.createDirectories(f.toAbsolutePath().getParent()); out = new PrintWriter(new FileWriter(f.toFile()), true); } catch (IOException e) { System.err.println("no log file: " + e); } }
    public static synchronized void info(String s) { System.out.println(s); if (out != null) out.println(s); }
    public static synchronized void error(String s, Throwable t) { errors++; System.err.println("ERROR " + s); if (t != null) t.printStackTrace(); if (out != null) { out.println("ERROR " + s); if (t != null) t.printStackTrace(out); } }
}
