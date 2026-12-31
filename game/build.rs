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
/// Gives the program its icon and what Windows shows about it. Without the tool of the Windows kit it stays plain.
fn icon() {
    let root = Path::new("..");
    println!("cargo:rerun-if-changed=../package/hollowpeak.ico");
    println!("cargo:rerun-if-changed=../res/version.txt");
    let (Ok(ico), Ok(version)) = (root.join("package/hollowpeak.ico").canonicalize(), fs::read_to_string(root.join("res/version.txt"))) else { return };
    let kits = Path::new("C:/Program Files (x86)/Windows Kits/10/bin");
    let mut l: Vec<_> = fs::read_dir(kits).into_iter().flatten().flatten().map(|e| e.path().join("x64/rc.exe")).filter(|p| p.is_file()).collect();
    l.sort();
    let Some(rc) = l.pop() else {
        println!("cargo:warning=no rc.exe: the program gets no icon");
        return;
    };
    let version = version.trim();
    let mut n: Vec<u32> = version.split(|c: char| !c.is_ascii_digit()).filter_map(|p| p.parse().ok()).collect();
    n.resize(4, 0);
    let ico = ico.to_string_lossy().trim_start_matches(r"\\?\").replace('\\', "/");
    let n = format!("{},{},{},{}", n[0], n[1], n[2], n[3]);
    let d = env::var("OUT_DIR").unwrap();
    let (from, to) = (Path::new(&d).join("game.rc"), Path::new(&d).join("game.res"));
    let text = format!("1 ICON \"{ico}\"\n1 VERSIONINFO\nFILEVERSION {n}\nPRODUCTVERSION {n}\nBEGIN\nBLOCK \"StringFileInfo\"\nBEGIN\nBLOCK \"040904b0\"\nBEGIN\nVALUE \"FileDescription\", \"Hollowpeak\"\nVALUE \"ProductName\", \"Hollowpeak\"\nVALUE \"ProductVersion\", \"{version}\"\nEND\nEND\nBLOCK \"VarFileInfo\"\nBEGIN\nVALUE \"Translation\", 0x409, 1200\nEND\nEND\n");
    fs::write(&from, text).unwrap();
    let o = std::process::Command::new(rc).arg("/nologo").arg("/fo").arg(&to).arg(&from).output().unwrap();
    if o.status.success() {
        println!("cargo:rustc-link-arg-bins={}", to.display())
    } else {
        println!("cargo:warning=no icon: {}", String::from_utf8_lossy(&o.stdout).replace(['\r', '\n'], " "))
    }
}
fn main() {
    let mut o = String::from("pub fn code_of(file: &str) -> i64 {\n    match file {\n");
    walk(Path::new("src"), "", &mut o);
    o.push_str("        _ => 0,\n    }\n}\n");
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("codes.rs"), o).unwrap();
    println!("cargo:rerun-if-changed=src");
    icon();
}
