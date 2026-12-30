package engine.anim;

import engine.gfx.Bodies;
import engine.gfx.Pictures;
import java.nio.file.*;
import org.lwjgl.system.MemoryUtil;

/** Run on a full LFS checkout. Check both mesh resolutions against the shader's tile addressing. */
public final class MaterialCheck {
    static long corners;
    static void inspect(String key, Bodies.Mesh mesh, int pages) {
        int[] v = mesh.v;
        for (int j = 0; j < mesh.i.length; j += 3) {
            int page = -1, code = -1, tileX = -1, tileY = -1;
            for (int k = 0; k < 3; k++) {
                int at = mesh.i[j+k] * Bodies.VERT;
                int flags = v[at+7], uv = v[at+8];
                int material = flags >>> 16 & 255;
                int size = 8 << (material >> 5);
                int x = uv & 65535, y = uv >>> 16;
                // Packed UVs have four subpixels per atlas texel.
                int width = size * 4;
                int gutter = 4 * Math.max(2, Math.min(8, size / 32));
                if (k == 0) {
                    page = flags >>> 24;
                    code = material;
                    tileX = x / width;
                    tileY = y / width;
                }
                if (material < 32 || page >= pages || page != flags >>> 24 || code != material ||
                    tileX != x / width || tileY != y / width || x >= 16384 || y >= 16384 ||
                    x % width < gutter || x % width > width-gutter ||
                    y % width < gutter || y % width > width-gutter)
                    throw new AssertionError("Atlas edge or mixed triangle in " + key + " at " + j);
                corners++;
            }
        }
    }

    public static void main(String[] args) throws Exception {
        if (args.length == 1) engine.core.Store.in(Path.of(args[0]));
        Path dir = Pictures.dir.resolve("models");
        var sheets = Models.load(dir, 0);
        int models = 0, creatures = 0;
        int[] vertices = new int[4 * Bodies.VERT];
        for (int i = 1; i <= 3; i++) vertices[i*Bodies.VERT+i-1] = Float.floatToIntBits(1);
        var proxy = new Bodies.Mesh(vertices, new int[]{0,1,2, 0,2,3, 0,3,1, 1,3,2},1);
        try (var files = Files.walk(dir, 3)) {
            for (var path : files.filter(p -> p.toString().endsWith(".glb")).toList()) {
                String file = path.getFileName().toString();
                String name = file.substring(0, file.length()-4);
                String key = Pictures.key(name);
                if (!Models.has(key)) throw new AssertionError("Missing " + name);
                if (Files.exists(path.resolveSibling(name + ".skin"))) {
                    creatures++;
                    continue;
                }
                var model = Models.fit(key, proxy, Models.How.FACING);
                inspect(key, model.near(), sheets.size()/2);
                inspect(key, model.far(), sheets.size()/2);
                models++;
            }
            if (models == 0 || creatures == 0) throw new AssertionError("Incomplete checkout");
            System.out.printf("%d props, %d rigged exclusions, %d triangle corners validated%n", models, creatures, corners);
        } finally {
            sheets.forEach(MemoryUtil::memFree);
        }
    }
}
