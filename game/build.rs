//! Gives every source file a number, by which the game knows whether finished work still fits the code that made it.
use std::{env, fmt::Write, fs, path::Path};

fn walk(d: &Path, name: &str, o: &mut String) {
    let mut l: Vec<_> = fs::read_dir(d).unwrap().map(|e| e.unwrap().path()).collect();
    l.sort();
    for p in l {
        let n = format!("{name}{}", p.file_stem().unwrap().to_str().unwrap());
        if p.is_dir() {
            walk(&p, &format!("{n}::"), o)
        } else if p.extension().is_some_and(|e| e == "rs") {
            let h = fs::read(&p).unwrap().iter().filter(|b| **b != b'\r').fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3));
            let _ = writeln!(o, "        {n:?} => {},", (h as u32 as i64) | 1 << 40);
        }
    }
}
fn main() {
    let mut o = String::from("pub fn code_of(file: &str) -> i64 {\n    match file {\n");
    walk(Path::new("src"), "", &mut o);
    o.push_str("        _ => 0,\n    }\n}\n");
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("codes.rs"), o).unwrap();
    println!("cargo:rerun-if-changed=src");
}
