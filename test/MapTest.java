package hp;

import java.util.*;

/** Helps the test scenes to walk through caves: the next known floor that lies farthest from where one has been. */
public class MapTest {
    public static int size(Game g) { return g.caverns.size(); }
    public static double[] next(Game g, List<double[]> been) {
        Actor a = g.player.a; double[] best = null; double bd = 3; for (int i = -30; i <= 30; i++) for (int k = -30; k <= 30; k++) { double x = Math.floor(a.m.x()) + i + .5, z = Math.floor(a.m.z()) + k + .5, y = g.caverns.known(x, z, a.m.y()); if (y < 0 || g.space.medium(x, y + .3, z) != 0 || g.world.solidAt(x, y + 1.5, z)) continue; double d = 1e9; for (double[] b : been) d = Math.min(d, Math.hypot(b[0] - x, b[2] - z)); if (d > bd) { bd = d; best = new double[]{x, y, z}; } } return best;
    }
    public static void below(Game g, boolean on) { g.menu.chart().layer(on); }
}
