use crate::hp::installer::Installer;
use crate::hp::updates::Package;
use crate::prelude::*;
use crate::web::Sum;
use std::fs;
use std::path::Path as At;

/// Tests what arrives as an update, what is refused, and the way back, in folders of its own. Does not ask GitHub.
pub struct InstallerCheck;
/// A ZIP with one file in it, packed or not.
fn archive(name: &str, text: &[u8], packed: bool) -> Vec<u8> {
    let gz = hpcore::gzip::pack(text);
    let body = if packed { gz[10..gz.len() - 8].to_vec() } else { text.to_vec() };
    let crc = hpcore::gzip::crc(text);
    let mut o = vec![];
    let common = |o: &mut Vec<u8>| {
        o.extend([0, 0, if packed { 8 } else { 0 }, 0, 0, 0, 0, 0]);
        o.extend(crc.to_le_bytes());
        o.extend((body.len() as u32).to_le_bytes());
        o.extend((text.len() as u32).to_le_bytes());
        o.extend((name.len() as u16).to_le_bytes());
        o.extend([0, 0]);
    };
    o.extend(b"PK\x03\x04\x14\x00");
    common(&mut o);
    o.extend(name.as_bytes());
    o.extend(&body);
    let at = o.len() as u32;
    o.extend(b"PK\x01\x02\x14\x00\x14\x00");
    common(&mut o);
    o.extend([0; 14]);
    let n = o.len();
    o[n - 4..].copy_from_slice(&0u32.to_le_bytes());
    o.extend(name.as_bytes());
    let size = o.len() as u32 - at;
    o.extend(b"PK\x05\x06\0\0\0\0\x01\0\x01\0");
    o.extend(size.to_le_bytes());
    o.extend(at.to_le_bytes());
    o.extend([0, 0]);
    o
}
fn no<T>(what: &str, r: std::io::Result<T>) { assert!(r.is_err(), "should have refused {what}"); }
fn put(root: &At, l: &[(&str, &str)]) {
    for (f, t) in l {
        fs::create_dir_all(root.join(f).parent().unwrap()).unwrap();
        fs::write(root.join(f), t).unwrap();
    }
}
impl InstallerCheck {
    pub fn main(_args: &Arr<Str>) {
        let work = Installer::staging(&std::env::temp_dir()).unwrap();
        let dir = |n: &str| {
            let d = work.join(n);
            fs::create_dir(&d).unwrap();
            d
        };
        let name = "Hollowpeak/app/res/version.txt";
        let zip = work.join("download.zip");
        for packed in [true, false] {
            let mut b = archive(name, b"1.0.2\n", packed);
            let mut sum = Sum::new().unwrap();
            sum.add(&b).unwrap();
            let update = Package { tag: "v1.0.2".into(), file: "Hollowpeak-Windows.zip".into(), digest: format!("sha256:{}", sum.end().unwrap()), size: b.len() as u64 };
            assert!(update.automatic());
            let _ = fs::remove_file(&zip);
            Installer::receive(&mut &b[..], &zip, &update, &|_| {}).unwrap();
            Installer::unpack(&zip, &dir(if packed { "one" } else { "two" }), &update.tag).unwrap();
            no("another version", Installer::unpack(&zip, &dir(if packed { "wrong1" } else { "wrong2" }), "v1.0.3"));
            b[10] ^= 1;
            no("changed data", Installer::receive(&mut &b[..], &work.join(if packed { "bad1" } else { "bad2" }), &update, &|_| {}));
            b[10] ^= 1;
            b.push(0);
            no("more data", Installer::receive(&mut &b[..], &work.join(if packed { "long1" } else { "long2" }), &update, &|_| {}));
        }
        assert_eq!({ let mut s = Sum::new().unwrap(); s.add(b"abc").unwrap(); s.end().unwrap() }, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        for (i, p) in ["Hollowpeak/../escaped", "Hollowpeak/..\\escaped", "Hollowpeak/a:b", "Elsewhere/a", "/Hollowpeak/a", "Hollowpeak/con. /a"].iter().enumerate() {
            fs::write(&zip, archive(p, b"1.0.2\n", true)).unwrap();
            no(p, Installer::unpack(&zip, &dir(&format!("path{i}")), "v1.0.2"));
        }
        assert!(!work.join("escaped").exists());
        // no program in the new folder: the old one comes back
        let target = dir("Game Folder");
        put(&target, &[("original", "installed")]);
        no("a game without a program", Installer::swap(&target, &work.join("one/Hollowpeak"), &work.join("old")));
        assert_eq!(fs::read_to_string(target.join("original")).unwrap(), "installed");
        assert!(work.join("one/Hollowpeak").is_dir());
        // what is left of the version before: its own files go, the player's stay
        let new = [("Hollowpeak.exe", "new"), ("glfw.dll", ""), ("OpenAL.dll", ""), ("app/res/version.txt", "2"), ("app/res/a.png", "")];
        let java = [("Hollowpeak.exe", "old"), ("app/Hollowpeak.cfg", ""), ("app/hollowpeak.jar", ""), ("app/lwjgl.jar", ""), ("app/native/hpcore.dll", ""), ("app/made/model_old.bin", ""), ("runtime/bin/server/jvm.dll", ""), ("runtime/release", ""), ("app/res/version.txt", "1"), ("app/res/a.png", "")];
        for (n, mine) in [("clean", false), ("mine", true)] {
            let w = Installer::staging(&dir(n)).unwrap();
            let root = w.with_file_name("Hollowpeak");
            put(&root, &new);
            put(&w.join("previous"), &java);
            put(&w.join("helper"), &java);
            if mine { put(&w.join("previous"), &[("my pictures/one.png", "mine")]); }
            Installer::retire(&root, &w).unwrap();
            assert_eq!(w.exists(), mine);
            if mine {
                assert_eq!(fs::read_to_string(w.join("previous/my pictures/one.png")).unwrap(), "mine");
                assert!(!w.join("previous/runtime").exists() && !w.join("previous/app").exists());
            }
            assert!(new.iter().all(|f| root.join(f.0).is_file()));
        }
        fs::remove_dir_all(&work).unwrap();
        println!("Download integrity, version, path, rollback and cleaning checks passed");
    }
}
