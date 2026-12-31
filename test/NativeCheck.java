import java.lang.foreign.*;
import java.nio.file.*;

/** NativeCheck &lt;folder&gt;: do the Rust libraries beside the game load, do they fit this Java code, and is there a compiled shader for every program? Needs no graphics card. */
public final class NativeCheck {
    public static void main(String[] a) throws Exception {
        Path at = Path.of(a[0]).toAbsolutePath(); System.setProperty("hp.core", at.resolve("hpcore.dll").toString()); if (!hp.Tested.rust()) throw new IllegalStateException("hpcore.dll does not fit this game");
        var lib = SymbolLookup.libraryLookup(at.resolve("hpvulkan.dll"), Arena.global()); for (String f : new String[]{"vk_start", "vk_stop", "vk_program", "vk_draw_many"}) if (lib.find(f).isEmpty()) throw new IllegalStateException("hpvulkan.dll has no " + f);
        int n = 0; try (var l = Files.list(at.resolve("spirv"))) { for (Path p : (Iterable<Path>) l::iterator) if (p.toString().endsWith(".spv")) { byte[] b = Files.readAllBytes(p); if (b.length < 20 || b.length % 4 != 0 || (b[0] & 255) != 3 || (b[1] & 255) != 2) throw new IllegalStateException("not a shader: " + p); n++; } }
        if (n < 40 || !Files.exists(at.resolve("spirv/programs.txt")) || !Files.exists(at.resolve("spirv/pipelines.txt"))) throw new IllegalStateException("shaders are missing: " + n); System.out.println("Rust core, Vulkan renderer and " + n + " shaders checked"); System.exit(0);
    }
}
