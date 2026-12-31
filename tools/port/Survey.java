import com.sun.source.tree.*; import com.sun.source.util.*; import javax.lang.model.element.*; import javax.lang.model.type.*; import javax.tools.*; import java.nio.file.*; import java.util.*;

/** Lists what the Java game takes from outside its own packages: every class, method and field, how often, and where. */
public class Survey {
    public static void main(String[] a) throws Exception {
        var c = ToolProvider.getSystemJavaCompiler(); var fm = c.getStandardFileManager(null, null, null);
        List<Path> files; try (var s = Files.walk(Path.of(a[0]))) { files = s.filter(p -> p.toString().endsWith(".java")).sorted().toList(); }
        JavacTask t = (JavacTask) c.getTask(null, fm, null, List.of("-proc:none", "-nowarn", "-cp", a[1]), null, fm.getJavaFileObjectsFromPaths(files));
        var units = new ArrayList<CompilationUnitTree>(); t.parse().forEach(units::add); t.analyze(); Trees trees = Trees.instance(t);
        TreeMap<String, Integer> n = new TreeMap<>(); TreeMap<String, TreeSet<String>> where = new TreeMap<>(); TreeMap<String, Integer> kinds = new TreeMap<>();
        for (var u : units) new TreePathScanner<Void, Void>() {
            String file = Path.of(u.getSourceFile().toUri()).getFileName().toString().replace(".java", "");
            void see(Element e) {
                if (e == null || !(e.getKind().isField() || e.getKind() == ElementKind.METHOD || e.getKind() == ElementKind.CONSTRUCTOR) || e.getEnclosingElement() == null) return;
                String o = e.getEnclosingElement().toString(); if (o.startsWith("hp.") || o.startsWith("engine.") || o.equals("Array") || !(o.contains("."))) return;
                String k = o + " " + e; n.merge(k, 1, Integer::sum); where.computeIfAbsent(k, q -> new TreeSet<>()).add(file);
            }
            @Override public Void scan(Tree x, Void v) { if (x != null) kinds.merge(x.getKind().name(), 1, Integer::sum); return super.scan(x, v); }
            @Override public Void visitIdentifier(IdentifierTree x, Void v) { see(trees.getElement(getCurrentPath())); return super.visitIdentifier(x, v); }
            @Override public Void visitMemberSelect(MemberSelectTree x, Void v) { see(trees.getElement(getCurrentPath())); return super.visitMemberSelect(x, v); }
            @Override public Void visitMemberReference(MemberReferenceTree x, Void v) { see(trees.getElement(getCurrentPath())); return super.visitMemberReference(x, v); }
            @Override public Void visitNewClass(NewClassTree x, Void v) { see(trees.getElement(getCurrentPath())); return super.visitNewClass(x, v); }
        }.scan(u, null);
        String last = ""; for (var e : n.entrySet()) { String[] p = e.getKey().split(" ", 2); if (!p[0].equals(last)) System.out.print("\n## " + (last = p[0]) + ": "); var w = where.get(e.getKey()); System.out.print(p[1] + " " + e.getValue() + (w.size() < 3 ? w : "") + "; "); }
        System.out.println("\n\n" + kinds);
    }
}
