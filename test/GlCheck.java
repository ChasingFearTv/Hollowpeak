import engine.gfx.Gl; import java.lang.classfile.*; import java.lang.classfile.instruction.*; import java.lang.reflect.*; import java.nio.file.*; import java.util.*;
/** Finds drawing calls that engine.gfx.Gl does not pass on. They would reach OpenGL without a context when Vulkan is chosen. Argument: folder with the compiled game. */
public class GlCheck {
    public static void main(String[] a) throws Exception {
        Set<String> known = new HashSet<>(), used = new TreeSet<>(), missing = new TreeSet<>(); for (Method m : Gl.class.getDeclaredMethods()) known.add(m.getName() + java.lang.invoke.MethodType.methodType(m.getReturnType(), m.getParameterTypes()).descriptorString());
        try (var all = Files.walk(Path.of(a.length > 0 ? a[0] : "out"))) { for (Path p : all.filter(p -> p.toString().endsWith(".class")).toList()) { ClassModel c = ClassFile.of().parse(p); if (c.thisClass().asInternalName().equals("engine/gfx/Gl")) continue;
            for (MethodModel m : c.methods()) if (m.code().isPresent()) for (CodeElement e : m.code().get()) if (e instanceof InvokeInstruction i) { String o = i.owner().asInternalName(), n = i.name().stringValue(); if (!n.matches("gl[A-Z].*") || !(o.equals("engine/gfx/Gl") || o.startsWith("org/lwjgl/opengl/GL"))) continue; String s = n + i.type().stringValue(); used.add(s);
                // Window asks for OpenGL's own messages only when OpenGL runs
                if ((!o.equals("engine/gfx/Gl") || !known.contains(s)) && !n.equals("glDebugMessageCallback") && !c.thisClass().asInternalName().startsWith("engine/gfx/Gpu")) missing.add(s + " in " + c.thisClass().asInternalName()); } } }
        missing.forEach(s -> System.out.println("  not passed on: " + s)); System.out.println(used.size() + " drawing functions in use, " + missing.size() + " missing"); if (!missing.isEmpty()) System.exit(1);
    }
}
