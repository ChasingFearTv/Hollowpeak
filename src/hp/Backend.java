package hp;

import engine.core.Log;
import java.io.IOException;
import java.nio.file.*;
import java.util.*;

/**
 * Chooses between Vulkan and OpenGL when the game starts. Vulkan it is wherever its library lies beside the game, unless the player wants OpenGL or Vulkan
 * did not get as far as the title last time. A note in the folder of the settings says so while Vulkan starts, and is taken away at the title, so that even
 * a crash of the graphics driver leads to OpenGL at the next start. Nothing here may touch engine.gfx.Gl, which looks at the choice only once.
 */
final class Backend {
    private Backend() { }
    static final String[] NAMES = {"Automatic", "Vulkan", "OpenGL"};
    private static Path note;
    /** Vulkan did not start last time, and Automatic therefore means OpenGL. */
    static boolean failed;
    /** The choice this game started with. Another one waits for the next start. */ private static int chosen;
    /** What the options say below the choice, or null. */
    static String hint(int now) { return now != chosen ? "Restart the game to use " + (now == 0 ? "the new choice" : NAMES[now]) + ". Nothing changes until then." : now == 0 && failed ? "Vulkan did not start last time, so this is OpenGL." : null; }

    static void choose(Path home, Path settings, boolean safe) {
        chosen = wanted(settings); note = home.resolve("vulkan-start.txt"); failed = Files.exists(note) && version().equals(read(note));
        if (System.getProperty("engine.backend") != null) { failed = false; note = null; return; } // somebody has said it
        boolean there = System.getProperty("engine.vulkan") != null && Files.exists(Path.of(System.getProperty("engine.vulkan")));
        int want = safe ? 2 : chosen; boolean vulkan = there && (want == 1 || want == 0 && !failed);
        System.setProperty("engine.backend", vulkan ? "vulkan" : "opengl");
        Log.info("Renderer: " + (vulkan ? "Vulkan" : "OpenGL") + (safe ? ", safe mode" : !there ? ", Vulkan is not packed along" : want == 0 && failed ? ", because Vulkan did not start last time" : ""));
        if (vulkan) starting(); else note = null;
    }
    /** Vulkan is about to do something that could end the game. */
    static void starting() { if (note != null) try { Files.createDirectories(note.toAbsolutePath().getParent()); Files.writeString(note, version()); } catch (IOException e) { Log.info("no note about Vulkan: " + e); } }
    /** It went well. */
    static void started() { if (note != null) try { Files.deleteIfExists(note); } catch (IOException e) { Log.info("the note about Vulkan stays: " + e); } }
    /** Vulkan could not start. Starts the game once more, which then uses OpenGL. False when that cannot be done or would not help. */
    static boolean again(String[] args, Path settings) {
        if (note == null || !Files.exists(note) || wanted(settings) == 1) return false; /* only a start that failed, not a fault while playing */ Optional<String> exe = ProcessHandle.current().info().command();
        if (exe.isEmpty() || !exe.get().toLowerCase(Locale.ROOT).endsWith("hollowpeak.exe")) return false; // started by hand with its own options
        try { List<String> l = new ArrayList<>(List.of(exe.get())); l.addAll(List.of(args)); new ProcessBuilder(l).inheritIO().start(); Log.info("starting again with OpenGL"); return true; } catch (IOException e) { Log.error("could not start again", e); return false; }
    }
    /** The player has chosen anew: Vulkan gets another chance. */
    static void forget(Path home) { failed = false; try { Files.deleteIfExists(home.resolve("vulkan-start.txt")); } catch (IOException ignored) { } }

    private static int wanted(Path settings) {
        try { if (Files.exists(settings)) for (String l : Files.readAllLines(settings)) if (l.startsWith("renderer=")) return Math.clamp(Integer.parseInt(l.substring(9).trim()), 0, 2); } catch (IOException | NumberFormatException e) { Log.info("no choice of renderer: " + e); } return 0;
    }
    private static String version() { String v = read(engineRes().resolve("version.txt")); return v.isEmpty() ? "?" : v; }
    private static Path engineRes() { return Path.of(System.getProperty("engine.res", "res")); }
    private static String read(Path p) { try { return Files.readString(p).trim(); } catch (IOException e) { return ""; } }
}
