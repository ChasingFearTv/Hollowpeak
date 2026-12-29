import engine.core.Window;
import static org.lwjgl.opengl.GL46C.*;

/** Clears an empty window for some seconds and lists every pause: shows pauses that come from outside the game. */
public class Pulse {
    public static void main(String[] a) {
        Window w = new Window("pulse", 640, 360, false, true, false); w.vsync(false); long t0 = System.nanoTime(); double sec = Double.parseDouble(a.length > 0 ? a[0] : "40"); int n = 0;
        while (System.nanoTime() - t0 < sec * 1e9) { long s = System.nanoTime(); glClear(GL_COLOR_BUFFER_BIT); w.swap(); w.poll(); double ms = (System.nanoTime() - s) / 1e6; if (ms > 20) System.out.printf("%s  %.0f ms%n", java.time.LocalTime.now().toString().substring(0, 12), ms); n++; try { Thread.sleep(2); } catch (InterruptedException e) { return; } }
        System.out.println(n + " frames"); System.exit(0);
    }
}
