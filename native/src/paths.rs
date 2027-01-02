//! Resolve the development asset/worker tree at runtime, not at link time.
//! The full game is still a hybrid and needs the sibling Java checkout.
use std::{io, path::{Path, PathBuf}, sync::OnceLock};

static ROOT: OnceLock<PathBuf> = OnceLock::new();

fn is_native_root(p: &Path) -> bool {
    p.join("Cargo.toml").is_file() && p.join("target/materials.hp3").is_file()
        && p.join("target/bridge").is_dir()
        && p.parent().is_some_and(|repo| repo.join("src/hp/Gen.java").is_file())
}
fn locate(explicit: Option<PathBuf>, exe: &Path) -> io::Result<PathBuf> {
    if let Some(p) = explicit {
        if !is_native_root(&p) {
            return Err(io::Error::new(io::ErrorKind::NotFound, format!("Invalid HOLLOWPEAK_NATIVE_ROOT: {}", p.display())));
        }
        return std::path::absolute(p);
    }
    // Do not search the arbitrary current directory: an unrelated checkout
    // must not silently receive saves from an executable in another tree.
    if let Some(p) = exe.ancestors().find(|p| is_native_root(p)) {
        return std::path::absolute(p);
    }
    Err(io::Error::new(io::ErrorKind::NotFound, "Prepared Hollowpeak native tree not found; run prepare.ps1 or set HOLLOWPEAK_NATIVE_ROOT"))
}
pub fn initialize() -> io::Result<()> {
    if ROOT.get().is_some() { return Ok(()); }
    let p = locate(std::env::var_os("HOLLOWPEAK_NATIVE_ROOT").map(PathBuf::from), &std::env::current_exe()?)?;
    let _ = ROOT.set(p);
    Ok(())
}
pub fn root() -> &'static Path {
    // Unit tests run with the Cargo directory and may use synthetic packs.
    // Do not require a full prepared game just to execute a kernel test.
    if cfg!(test) {
        return ROOT.get().map_or(Path::new(env!("CARGO_MANIFEST_DIR")), PathBuf::as_path);
    }
    ROOT.get().expect("Native root must be initialized before loading game resources")
}

#[test]
fn relocated_tree_wins_and_invalid_override_is_rejected() {
    let parent = std::env::temp_dir().join(format!("hp-paths-{}-{:?}", std::process::id(), std::thread::current().id()));
    let make = |name: &str| {
        let repo = parent.join(name);
        let native = repo.join("native");
        std::fs::create_dir_all(repo.join("src/hp")).unwrap();
        std::fs::create_dir_all(native.join("target/bridge")).unwrap();
        std::fs::create_dir_all(native.join("target/release")).unwrap();
        for p in [repo.join("src/hp/Gen.java"), native.join("Cargo.toml"), native.join("target/materials.hp3")] { std::fs::write(p, []).unwrap(); }
        native
    };
    let old = make("old");
    let new = make("relocated");
    let exe = new.join("target/release/hollowpeak.exe");
    assert_eq!(locate(None, &exe).unwrap(), std::path::absolute(&new).unwrap());
    assert_eq!(locate(Some(old.clone()), &exe).unwrap(), std::path::absolute(&old).unwrap());
    assert!(locate(Some(parent.join("missing")), &exe).is_err());
    assert!(locate(None, &parent.join("unrelated/hollowpeak.exe")).is_err());
    std::fs::remove_dir_all(parent).unwrap();
}

/// Geometry mode is part of the native world identity: never open the existing
/// cubic journal when starting smooth terrain with the same seed.
pub fn save_name(seed:i32,survival:bool,smooth:bool)->String {
    let (prefix,ext)=if survival {("survival","hps")} else {("wild","hpe")};
    let mode=if smooth {"smooth-"}else{""};
    format!("{prefix}-{mode}{seed}.{ext}")
}
#[test]
fn terrain_modes_keep_distinct_save_names() {
    assert_eq!(save_name(-42,true,false),"survival--42.hps");
    assert_eq!(save_name(-42,true,true),"survival-smooth--42.hps");
    assert_eq!(save_name(5,false,false),"wild-5.hpe");
    assert_eq!(save_name(5,false,true),"wild-smooth-5.hpe");
}
