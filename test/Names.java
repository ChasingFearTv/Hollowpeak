package hp;
import java.lang.reflect.*;

/** Writes core/src/build/ids.rs, the numbers of blocks, furnishings and materials for Rust: run it with that path when they change. More arguments are pieces of Home whose numbers it prints. */
public class Names { public static void main(String[] a) throws Exception { var o = new java.io.PrintStream(new java.io.FileOutputStream(a[0]), false, "UTF-8");
  o.print("//! Numbers of blocks, shapes, furnishings and materials of the library as whole numbers, for what builds with them. Written from\n//! Blocks.java, Props.java and Library.java by hp.Names in test: run it again when they change.\n#![allow(dead_code)]\n");
  for (Field f : Blocks.class.getFields()) if ((f.getType() == int.class || f.getType() == byte.class) && Modifier.isStatic(f.getModifiers()) && Modifier.isFinal(f.getModifiers()) && f.getName().equals(f.getName().toUpperCase())) o.print("pub const " + f.getName() + ": i32 = " + f.getInt(null) + ";\n");
  o.print("\n/// Props.java\npub mod prop {\n"); for (Field f : Props.class.getFields()) if (f.getType() == int.class && Modifier.isStatic(f.getModifiers())) o.print("    pub const " + f.getName() + ": i32 = " + f.getInt(null) + ";\n"); o.print("}\n");
  Field r = Library.class.getDeclaredField("ROW"); r.setAccessible(true); String[][] rows = (String[][]) r.get(null); o.print("\n/// File names of the library's materials, in their order.\npub const LIBRARY: [&str; " + rows.length + "] = [\n"); for (String[] q : rows) o.print("    \"" + q[0] + "\",\n"); o.print("];\n");
  o.close(); for (int i = 1; i < a.length; i++) System.out.println(a[i] + " = " + Home.id(a[i])); } }
