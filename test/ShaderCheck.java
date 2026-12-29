import engine.core.*; import engine.gfx.*;
/** Compiles every engine shader on the real graphics card and lists all errors. */
public class ShaderCheck { public static void main(String[] a) { new Window("check", 320, 200, false, true, false); Gpu.lenient = true; Renderer r = new Renderer(new Quality()); r.icon(0, () -> { }); System.out.println("shader errors: " + Log.errors); System.exit(Log.errors > 0 ? 1 : 0); } }
