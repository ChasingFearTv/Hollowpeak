package hp;
import engine.core.*;
import engine.gfx.*;
import java.nio.file.*;
import org.lwjgl.glfw.GLFW;

/** Opens a world in a window that can be seen, changes its size, goes full screen and back, with and without waiting for the screen. Takes under a minute; the argument is an empty folder. */
public final class WindowCheck {
    private static void run(Game g, Window w, String what, int frames) {
        double[] t = new double[frames]; for (int i = 0; i < frames; i++) { long n = System.nanoTime(); w.poll(); g.frame(1 / 60.0); w.swap(); t[i] = (System.nanoTime() - n) / 1e6; }
        java.util.Arrays.sort(t); System.out.printf("%s: %d x %d, middle frame %.1f ms, slowest %.1f, %d errors%n", what, w.w, w.h, t[frames / 2], t[frames - 1], Log.errors);
    }
    public static void main(String[] args) throws Exception {
        Path home = Path.of(args[0]); Files.createDirectories(home); Log.open(home.resolve("log.txt")); Quality q = new Quality(); Window w = new Window("Hollowpeak window check", 1280, 720, false, false, false);
        Game g = w.load(() -> new Game(w, q, home, false, (p, s) -> { })); w.vsync(true); g.open("check", 1337, false, false); int i = 0; while (g.state != Game.PLAY && i++ < 6000) { w.poll(); g.frame(1 / 60.0); w.swap(); }
        run(g, w, "window, waiting for the screen", 150); w.vsync(false); run(g, w, "window, not waiting", 200); w.size(1000, 800); run(g, w, "other size", 150); g.R.screenshot(home.resolve("size.png"));
        GLFW.glfwIconifyWindow(w.id); run(g, w, "put away", 40); GLFW.glfwRestoreWindow(w.id); run(g, w, "back again", 100); w.fullscreen(true); w.vsync(true); run(g, w, "full screen", 200); g.R.screenshot(home.resolve("full.png")); w.size(1100, 700); w.fullscreen(false); run(g, w, "window again", 100); g.R.screenshot(home.resolve("window.png"));
        g.save(); boolean ok = g.state == Game.PLAY && w.w == 1100 && w.h == 700 && Log.errors == 0; System.out.println(ok ? "window check passed" : "FAIL"); g.sound.close(); g.world.close(); g.jobs.close(); w.destroy(); System.exit(ok ? 0 : 1);
    }
}
