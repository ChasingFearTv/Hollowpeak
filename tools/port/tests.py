"""Finishes the translated checks in game/src/test: what looked into private fields of Java or at Java's own memory is said in plain Rust.
Run after Port.java, from the root of the project."""
import re, pathlib
D = pathlib.Path("game/src/test"); T = {}
def text(f):
    if f not in T: T[f] = (D / f).read_text(encoding="utf8")
    return T[f]
def fix(f, old, new, regex=False):
    t = text(f)
    if regex:
        t, n = re.subn(old, lambda m: m.expand(new) if "\\" in new else new, t, count=1, flags=re.S)
        if not n: print("not found:", f, old[:90])
    else:
        if old not in t: print("not found:", f, old[:90])
        t = t.replace(old, new, 1)
    T[f] = t
def body(f, name, new):
    """Another body for a method."""
    t = text(f); m = re.search(r"\n    pub fn " + name + r"\(.*?\{\n", t, re.S)
    if not m: print("no method", f, name); return
    e = t.index("\n    }\n", m.end() - 1); T[f] = t[:m.end()] + "        " + new.strip().replace("\n", "\n        ") + t[e:]

play = text("play.rs"); names = re.search(r"for s in arr!\[(.*?)\]\.iter\(\) \{\n +if want", play, re.S)[1]; names = re.findall(r's!\("(\w+)"\)', names)
have = {re.sub("_", "", n): n for n in re.findall(r"pub fn (\w+)\(\)", play)}
fix("play.rs", 'todo!("port") /* Play.class.getDeclaredMethod(s).invoke(null) */;', "Play::scene(&s);")
fix("play.rs", 'todo!("port") /* e.getCause().printStackTrace(System.out) */;', 'println!("{}", e.trace());')
fix("play.rs", "    pub fn main(args", "    /// Plays one scene.\n    pub fn scene(s: &Str) {\n        match s.as_str() {\n" + "".join(f'            "{n}" => {{ Play::{have.get(n.lower(), have.get(n.lower() + "0", n))}(); }}\n' for n in names) + "            _ => {}\n        }\n    }\n    pub fn main(args")
fix("tested.rs", r"let t: Any = Tested::field\(&Any::of\(g\.clone\(\)\), &s!\(\"tunes\"\)\);\n\s*let q: [^\n]*\n[^\n]*\n\s*todo!\(\"port\"\) /\* q\.setDouble\(t, s\) \*/;", "g.tunes.quiet.set(s);", True)
fix("tested.rs", r"let t: Any = Tested::field\(&Any::of\(g\.clone\(\)\), &s!\(\"tunes\"\)\);\n\s*let u: [^\n]*\n[^\n]*\n", "", True)
fix("tested.rs", 'todo!("port") /* u.invoke(t, 0.25, 0.0, false, 0.0, 0.0) */;', "g.tunes.update(0.25, 0., false, 0., 0.);")
fix("place_test.rs", r"let f: \(\) = [^\n]*\n[^\n]*\n\s*let r: Ref<Route> = [^\n]*", "let r: Ref<Route> = m.life.get().route.get();", True)
body("leg_test.rs", "moves", """for m in Files::names(&Path::of(&s!("res/moves"))).iter() {
    let n = m.replace(&s!(".bin"), &s!(""));
    LegTest::st().MOVES.put_quiet(n.clone(), Moves::of(&n));
}
for s in crate::engine::combat::style::Style::st().ALL.values().iter() {
    for l in [&s.light, &s.heavy, &s.sprint, &s.air] {
        for a in l.get().iter() { LegTest::st().MOVES.put_quiet(a.name.clone(), a.clip.clone()); }
    }
}""")
fix("horse_check.rs", r"let end = attempt\(\|\| -> Flow<\(\)> \{\n\s*let file: \(\).*?match end \{[^\n]*\n\s*\}", """let file = dir.resolve(&s!("pets.dat"));
            let all = Files::read_all_bytes(&file);
            Files::write(&file, &Arr::from_vec(all.slice()[..(all.len() - 4 - 40 * g.pets.list.size()) as usize].to_vec()));
        }""", True)
fix("update_check.rs", r"let field: \(\) = .*?let mut count", "let mut count", True)
fix("update_check.rs", r"for key in [^\n]*", "for key in Models::st().FLOOR.iter() {", True)
fix("update_check.rs", r"let raw: Any = models\.get\(&key\);", "let raw = Models::st().ALL.get(&key);", True)
fix("update_check.rs", r"let points: \(\) = [^\n]*\n[^\n]*\n\s*let v: Arr<f32> = [^\n]*", "let v: Arr<f32> = raw.v.get();", True)

for _ in range(2): fix("play.rs", r'let s: Arr<Str> = todo!\("port"\) /\* java\.lang\.management[^\n]*', 'let s: Arr<Str> = Arr::new(0); // Rust has no list of all objects', True)
body("play.rs", "watch", "// pictures that take long are found with HP_PROF, see prof.rs")
fix("play.rs", "old.add(Weak::of(&Any::of(Play::st().g.peek().world.get())));", "old.add(Weak::of(&Play::st().g.peek().world.get()));")
fix("play.rs", r"crate::test::leak::Leak::path\(&Any::of\(o\.clone\(\)\),\s*&arr!\[Any::of\(Play::st\(\)\.g\.get\(\)\)\]\)", "crate::test::leak::Leak::path(&o, &Play::st().g.get())", True)
fix("play.rs", "crate::test::own::Own::report(&Any::of(Play::st().g.peek().clone()));", "crate::test::own::Own::report(Play::st().g.peek());")
fix("frontier_check.rs", "Ex::caused(ExKind::Error, i).throw();", "Ex::text(ExKind::Error, &cat!(i)).throw();")
fix("story_check.rs", r'cat!\(todo!\("port"\) /\* ("%s is too loud[^"]*")\.formatted\((.*?)\) \*/\)', r'say!(&s!(\1), \2)', True)
fix("place_test.rs", r'cat!\(e, " ", todo!\("port"\) /\* e\.getStackTrace\(\) \*/\[0\]\.clone\(\)\)', "cat!(e)", True)
fix("dungeon_test.rs", r'," ", *todo|, " ",\s*todo!\("port"\) /\* e\.getStackTrace\(\) \*/\[0\]\.clone\(\)', "", True)
fix("arm_test.rs", 'todo!("port") /* new java.io.File("res/moves") */', 'Path::of(&s!("res/moves"))')
for q in ["map.png", "section.png"]: fix("gen_test.rs", 'todo!("port") /* new File(System.getProperty("gen.shots", "shots"), "%s") */' % q, 'Path::of(&rt::text::setting_or(&s!("gen.shots"), &s!("shots"))).resolve(&s!("%s"))' % q)
fix("legacy_terrain_check.rs", 'let result: () = todo!("port") /* new StringJoiner(" ") */;', "let result: Text = Text::new();")
fix("legacy_terrain_check.rs", 'todo!("port") /* result.add("%08x".formatted(checksum(c))) */;', 'if !result.is_empty() { result.append(&s!(" ")); }\n                    result.append(&say!(&s!("%08x"), LegacyTerrainCheck::checksum(&c)));')
fix("legacy_terrain_check.rs", '!todo!("port") /* result.toString() */.equals', "!result.to_str().equals")
fix("model_test.rs", 'let w: () = todo!("port") /* new PrintWriter(d.resolve(c.name + ".obj").toFile()) */;', "let w: Text = Text::new();")
fix("model_test.rs", 'todo!("port") /* w.println("# trial") */;', 'w.append(&s!("# trial\\n"));')
fix("model_test.rs", 'todo!("port") /* w.println("v " + p[i * 3] + " " + p[i * 3 + 1] + " " + p[i * 3 + 2] + " .8 .55 .3") */;', 'w.append(&cat!("v ", p[i * 3], " ", p[i * 3 + 1], " ", p[i * 3 + 2], " .8 .55 .3\\n"));')
fix("model_test.rs", 'todo!("port") /* w.println("f " + (c.m.i[i] + 1) + " " + (c.m.i[i + 1] + 1) + " " + (c.m.i[i + 2] + 1)) */;', 'w.append(&cat!("f ", c.m.i.peek()[i] + 1, " ", c.m.i.peek()[i + 1] + 1, " ", c.m.i.peek()[i + 2] + 1, "\\n"));')
fix("model_test.rs", "w.close();", 'Files::write_string(&d.resolve(&cat!(&c.name, ".obj")), &w.to_str());')
fix("model_test.rs", "&im.save(&png);", "png.write(&Arr::from_vec(im.png().into_iter().map(|b| b as i8).collect()));")
for _ in range(2): fix("realm_play.rs", 'todo!("port") /* e.printStackTrace(System.out) */;', 'println!("{}", e.trace());')
fix("world_upgrade_check.rs", 'todo!("port") /* Path.of(args[0]).toRealPath() */', "Path::of(&args[0]).to_absolute_path()")
fix("world_upgrade_check.rs", 'todo!("port") /* Files.isRegularFile(f, LinkOption.NOFOLLOW_LINKS) */', "Files::is_regular_file(&f)")
fix("ecology_check.rs", 'todo!("port") /* Executors.newFixedThreadPool(4) */', "Pool::new(4)")
fix("ecology_check.rs", 'for p in points.iter() { parallel.add(todo!("port") /* pool.submit(()->make(new Gen(fresh), p[0], p[1])) */); }', """for p in points.iter() {
                        let task = Task::of({ let fresh = fresh.clone(); fun!(move || EcologyCheck::make(&Gen::new(&fresh), p[0], p[1])) });
                        pool.execute(&{ let task = task.clone(); fun!(move || task.run()) });
                        parallel.add(task);
                    }""")
fix("ecology_bench.rs", 'say!(&todo!("port") /* Locale.ROOT */, s!(', "say!(&s!(")
fix("ecology_bench.rs", 'todo!("port") /* Arrays.stream(sample).average().orElseThrow() */', "(sample.iter().sum::<i64>() as f64 / sample.len() as f64)")
T["ecology_check.rs"] = re.sub(r"\.equals_\(&Any::of\((expected\.get\(.*?\]\)\))\)\)", r".equals(&\1)", text("ecology_check.rs"))
fix("ecology_check.rs", "pool.close();", "// everything it was given has been waited for")
for f in ["gen_test.rs", "river_test.rs"]: fix(f, "cat!(Any::of(sb.clone()))", "sb.to_str()")
for f in ["play.rs", "place_test.rs", "town_test.rs", "dungeon_test.rs"]: T[f] = re.sub(r"cat!\(Any::of\((\w)\.clone\(\)\)\)", r"cat!(\1)", text(f))
fix("dungeon_test.rs", "Any::of(o.clone())", "Any::of(o.to_str())")
for f, t in T.items(): (D / f).write_text(t, encoding="utf8", newline="\n")
import weather  # install native Rust hooks after conversion
