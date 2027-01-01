use crate::hp::updates::Package;
use crate::prelude::*;
use crate::web::{self, Address, Sum};
use std::fs;
use std::io::{Error, Read, Result, Seek, SeekFrom, Write};
use std::path::{Path as At, PathBuf};
use std::time::Duration;

const EXE: &str = "Hollowpeak.exe";
const VERSION: &str = "app/res/version.txt";
const PREFIX: &str = ".hollowpeak-update-";
const HOSTS: [&str; 3] = ["github.com", "release-assets.githubusercontent.com", "objects.githubusercontent.com"];
const MAX_UNPACKED: u64 = 12 << 30;
const PREVIOUS: &str = "HOLLOWPEAK_PREVIOUS";

fn no<T>(s: impl Into<String>) -> Result<T> { Err(Error::other(s.into())) }
fn has(root: &At, l: &[&str]) -> bool { l.iter().all(|f| fs::symlink_metadata(root.join(f)).is_ok_and(|m| m.is_file())) }
fn link(p: &At) -> bool { fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink()) }
fn same(a: &At, b: &At) -> bool {
    let (Ok(mut a), Ok(mut b)) = (fs::File::open(a), fs::File::open(b)) else { return false };
    if a.metadata().map_or(0, |m| m.len()) != b.metadata().map_or(1, |m| m.len()) { return false; }
    let (mut x, mut y) = (vec![0; 1 << 20], vec![0; 1 << 20]);
    loop {
        let Ok(n) = a.read(&mut x) else { return false };
        if n == 0 { return true; }
        if b.read_exact(&mut y[..n]).is_err() || x[..n] != y[..n] { return false; }
    }
}
/// Everything in a folder, what lies deeper first. Does not go through links.
fn inside(p: &At, o: &mut Vec<PathBuf>) -> Result<()> {
    for e in fs::read_dir(p)? {
        let p = e?.path();
        if p.is_dir() && !link(&p) { inside(&p, o)?; }
        o.push(p);
    }
    Ok(())
}

/// Puts a newer version of the game in the place of this one: makes it ready beside the game, then a copy of the program swaps the folders once Windows
/// lets go of the game.
pub struct Installer;
impl Installer {
    pub fn home() -> PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default() }
    /// A game folder as it is given to players.
    pub fn packaged(root: &At) -> bool { has(root, &[EXE, "glfw.dll", "OpenAL.dll", VERSION]) }
    /// The same of a version that still ran on Java.
    fn java(root: &At) -> bool { has(root, &[EXE, "app/Hollowpeak.cfg", "app/hollowpeak.jar", "runtime/bin/server/jvm.dll", VERSION]) }

    pub fn start(update: &Package, progress: &dyn Fn(&str)) -> Result<()> {
        let root = Installer::home();
        if !Installer::packaged(&root) || !update.automatic() { return no("Manual installation required"); }
        let Some(above) = root.parent() else { return no("Manual installation required") };
        let work = Installer::staging(above)?;
        let go = || -> Result<()> {
            let archive = work.join("game.zip");
            progress(&format!("Downloading {}…", update.tag));
            Installer::download(update, &archive, progress)?;
            progress("Verifying game files…");
            let next = Installer::unpack(&archive, &work, &update.tag)?;
            fs::remove_file(&archive)?;
            if !Installer::packaged(&next) { return no("Missing game files"); }
            progress("Restarting Hollowpeak…");
            Installer::handoff(&root, &work)
        };
        go().inspect_err(|_| Installer::cleanup(&work))
    }
    /// A new folder of its own for one update.
    pub fn staging(above: &At) -> Result<PathBuf> {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
        let p = above.join(format!("{PREFIX}{}", t ^ (std::process::id() as u64) << 40));
        fs::create_dir(&p)?;
        Ok(p)
    }
    fn download(update: &Package, archive: &At, progress: &dyn Fn(&str)) -> Result<()> {
        let mut at = Address::of(&update.download());
        for _ in 0..4 {
            let Some(a) = at.filter(|a| HOSTS.contains(&a.host.as_str())) else { return no("Unexpected release host") };
            let mut r = web::get(&a, "*/*", 8000, 30000)?;
            match r.status {
                301 | 302 | 307 | 308 => at = r.location.as_deref().and_then(|l| a.on(l)),
                200 => return Installer::receive(&mut r, archive, update, progress),
                n => return no(format!("Release download HTTP {n}")),
            }
        }
        no("Too many redirects")
    }
    pub fn receive(from: &mut dyn Read, archive: &At, update: &Package, progress: &dyn Fn(&str)) -> Result<()> {
        let mut sum = Sum::new()?;
        let mut out = fs::File::create_new(archive)?;
        let mut b = vec![0; 1 << 17];
        let (mut total, mut last) = (0u64, u64::MAX);
        loop {
            let n = from.read(&mut b)?;
            if n == 0 { break; }
            total += n as u64;
            if total > update.size { return no("Unexpected download size"); }
            sum.add(&b[..n])?;
            out.write_all(&b[..n])?;
            let percent = total * 100 / update.size;
            if percent != last { progress(&format!("Downloading {}  ·  {percent}%", update.tag)); }
            last = percent;
        }
        out.sync_all()?;
        if total != update.size || update.digest != format!("sha256:{}", sum.end()?) { return no("Package verification failed"); }
        Ok(())
    }
    pub fn unpack(archive: &At, work: &At, tag: &str) -> Result<PathBuf> {
        let next = work.join("Hollowpeak");
        fs::create_dir(&next)?;
        let mut z = Zip::open(archive)?;
        let mut left = MAX_UNPACKED;
        for e in std::mem::take(&mut z.entries) {
            if !e.name.starts_with("Hollowpeak/") || e.name.contains(['\\', ':', '\0']) { return no("Unexpected installation path"); }
            if e.name.split('/').any(|p| p.ends_with('.') || p.ends_with(' ')) { return no("Invalid directory name"); }
            let path = e.name.split('/').filter(|p| !p.is_empty()).fold(work.to_path_buf(), |a, p| a.join(p));
            if !path.starts_with(&next) { return no("Invalid installation path"); }
            if e.name.ends_with('/') {
                fs::create_dir_all(&path)?;
                continue;
            }
            fs::create_dir_all(path.parent().unwrap())?;
            if e.size > left { return no("Package too large"); }
            left -= e.size;
            let b = z.read(&e)?;
            fs::File::create_new(&path)?.write_all(&b)?;
        }
        if fs::read_to_string(next.join(VERSION))?.trim() != tag.strip_prefix(['v', 'V']).unwrap_or(tag) { return no("Version differs from release tag"); }
        Ok(next)
    }
    /// The copy needs nothing but the program itself: it opens no game window.
    fn handoff(root: &At, work: &At) -> Result<()> {
        let helper = work.join("helper");
        fs::create_dir(&helper)?;
        fs::copy(root.join(EXE), helper.join(EXE))?;
        let name = root.file_name().ok_or_else(|| Error::other("Manual installation required"))?;
        std::process::Command::new(helper.join(EXE)).arg("--finish-update").arg(std::process::id().to_string()).arg(name).current_dir(&helper).spawn()?;
        Ok(())
    }
    pub fn finish(args: &Arr<Str>) {
        let go = || -> Result<()> {
            let helper = Installer::home();
            let name = args[2].to_string();
            let work = helper.parent().filter(|w| w.file_name().is_some_and(|n| n.to_string_lossy().starts_with(PREFIX)));
            let plain = !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', ':']);
            let Some(work) = work.filter(|_| plain && helper.ends_with("helper")) else { return no("Invalid update location") };
            let (target, next, previous) = (work.with_file_name(&name), work.join("Hollowpeak"), work.join("previous"));
            if !Installer::packaged(&next) || !Installer::packaged(&target) || link(&target) || !same(&target.join(EXE), &helper.join(EXE)) { return no("Installation changed"); }
            Installer::wait(args[1].to_string().parse().map_err(Error::other)?)?;
            Installer::swap(&target, &next, &previous)
        };
        if let Err(e) = go() { crate::launcher::message(&cat!("Could not finish the update. Close other copies and try again.\n", Str::from(e.to_string()))); }
    }
    /// Until that program has ended.
    fn wait(id: u32) -> Result<()> {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn OpenProcess(rights: u32, inherit: i32, id: u32) -> usize;
            fn WaitForSingleObject(h: usize, ms: u32) -> u32;
            fn CloseHandle(h: usize) -> i32;
        }
        const SYNCHRONIZE: u32 = 0x0010_0000;
        unsafe {
            let h = OpenProcess(SYNCHRONIZE, 0, id);
            if h == 0 { return Ok(()); }
            let r = WaitForSingleObject(h, 60_000);
            CloseHandle(h);
            if r == 0 { Ok(()) } else { no("Hollowpeak is still open") }
        }
    }
    pub fn swap(target: &At, next: &At, previous: &At) -> Result<()> {
        // Windows may hold the files for a moment after the program has ended
        let mut tries = 0;
        while let Err(e) = fs::rename(target, previous) {
            if tries >= 40 { return Err(e); }
            tries += 1;
            std::thread::sleep(Duration::from_millis(250));
        }
        let mut moved = false;
        let mut go = || -> Result<()> {
            fs::rename(next, target)?;
            moved = true;
            let id = previous.parent().and_then(|w| w.file_name()).ok_or_else(|| Error::other("Invalid update location"))?;
            std::process::Command::new(target.join(EXE)).current_dir(target).env(PREVIOUS, id).spawn()?;
            Ok(())
        };
        if let Err(e) = go() {
            if moved { fs::rename(target, next)?; }
            fs::rename(previous, target)?;
            return Err(e);
        }
        Ok(())
    }
    /// Only once the new game has drawn its first frame: takes the old one away, but nothing the player put there.
    pub fn after_restart() {
        let Ok(id) = std::env::var(PREVIOUS) else { return };
        if !id.strip_prefix(PREFIX).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) { return; }
        let root = Installer::home();
        let work = root.with_file_name(id);
        let _ = std::thread::Builder::new().name("release-cleanup".into()).spawn(move || {
            if Installer::retire(&root, &work).is_err() { Log::info(&cat!("Previous build remains in ", Str::from(work.to_string_lossy().into_owned()))); }
        });
    }
    /// Removes what the old package brought: files the new one has as well, finished pictures and models, which the game makes again when
    /// it needs them, and the Java the old one ran on. Anything else stays.
    pub fn retire(root: &At, work: &At) -> Result<()> {
        let (previous, helper) = (work.join("previous"), work.join("helper"));
        let java = Installer::java(&previous);
        if link(work) || !(java || Installer::packaged(&previous)) || !same(&previous.join(EXE), &helper.join(EXE)) { return Ok(()); }
        let mut l = vec![];
        inside(&previous, &mut l)?;
        for old in l {
            if link(&old) { continue; }
            if old.is_dir() {
                let _ = fs::remove_dir(&old); // stays when something is left in it
                continue;
            }
            let name = old.strip_prefix(&previous).unwrap();
            let s = name.to_string_lossy().replace('\\', "/");
            let engine = java && (s.starts_with("runtime/") || s.starts_with("app/native/") || s.matches('/').count() == 1 && s.starts_with("app/") && [".jar", ".cfg", ".xml"].iter().any(|e| s.ends_with(e)));
            let made = s.starts_with("app/made/") && s.ends_with(".bin");
            if engine || made || root.join(name).is_file() { Installer::delete(&old)?; }
        }
        let _ = fs::remove_dir(&previous);
        if previous.exists() { Log::info(&cat!("Additional files preserved in ", Str::from(previous.to_string_lossy().into_owned()))); } else { Installer::cleanup(work); }
        Ok(())
    }
    fn delete(p: &At) -> Result<()> {
        let mut m = fs::symlink_metadata(p)?.permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        if m.readonly() && p.ends_with(EXE) {
            m.set_readonly(false);
            fs::set_permissions(p, m)?;
        }
        fs::remove_file(p)
    }
    fn cleanup(work: &At) {
        if !work.file_name().is_some_and(|n| n.to_string_lossy().starts_with(PREFIX)) || link(work) { return; }
        let go = || -> Result<()> {
            let mut l = vec![];
            inside(work, &mut l)?;
            for p in l { if p.is_dir() { fs::remove_dir(&p)? } else { Installer::delete(&p)? } }
            fs::remove_dir(work)
        };
        // Windows may hold the files of the old updater for some seconds after it has ended
        let mut left = 30;
        while go().is_err() {
            if left > 0 {
                left -= 1;
                std::thread::sleep(Duration::from_secs(1));
                continue;
            }
            Log::info(&cat!("Update staging files remain at ", Str::from(work.to_string_lossy().into_owned())));
            break;
        }
    }
}

/// One file in a ZIP.
struct Entry {
    name: String,
    packed: u64,
    size: u64,
    crc: u32,
    way: u16,
    at: u64,
}
/// Reads ZIP files, also large ones.
struct Zip {
    file: fs::File,
    entries: Vec<Entry>,
}
impl Zip {
    fn open(p: &At) -> Result<Zip> {
        fn word(b: &[u8], i: usize) -> u64 { b.get(i..i + 4).map_or(0, |b| u32::from_le_bytes(b.try_into().unwrap()) as u64) }
        fn half(b: &[u8], i: usize) -> u64 { b.get(i..i + 2).map_or(0, |b| u16::from_le_bytes(b.try_into().unwrap()) as u64) }
        fn long(b: &[u8], i: usize) -> u64 { word(b, i) | word(b, i + 4) << 32 }
        const FULL: u64 = 0xffff_ffff;
        let mut file = fs::File::open(p)?;
        let all = file.metadata()?.len();
        let n = all.min(65557 + 20);
        file.seek(SeekFrom::Start(all - n))?;
        let mut end = vec![];
        file.read_to_end(&mut end)?;
        let Some(e) = (0..end.len().saturating_sub(21)).rev().find(|&i| end[i..].starts_with(b"PK\x05\x06")) else { return no("Not a ZIP file") };
        let (mut many, mut size, mut from) = (half(&end, e + 10), word(&end, e + 12), word(&end, e + 16));
        if (many == 0xffff || size == FULL || from == FULL) && e >= 20 && end[e - 20..].starts_with(b"PK\x06\x07") {
            let mut b = [0; 56];
            file.seek(SeekFrom::Start(long(&end, e - 20 + 8)))?;
            file.read_exact(&mut b)?;
            if !b.starts_with(b"PK\x06\x06") { return no("Damaged ZIP file"); }
            (many, size, from) = (long(&b, 32), long(&b, 40), long(&b, 48));
        }
        if many > 100_000 { return no("Too many entries"); }
        if from.checked_add(size).is_none_or(|s| s > all) || size > 1 << 28 { return no("Damaged ZIP file"); }
        file.seek(SeekFrom::Start(from))?;
        let mut d = vec![0; size as usize];
        file.read_exact(&mut d)?;
        let (mut entries, mut i) = (vec![], 0);
        for _ in 0..many {
            if i + 46 > d.len() || !d[i..].starts_with(b"PK\x01\x02") || half(&d, i + 8) & 1 != 0 { return no("Damaged ZIP file"); }
            let (name, more, note) = (half(&d, i + 28) as usize, half(&d, i + 30) as usize, half(&d, i + 32) as usize);
            let (Some(text), Some(extra)) = (d.get(i + 46..i + 46 + name), d.get(i + 46 + name..i + 46 + name + more)) else { return no("Damaged ZIP file") };
            let Ok(text) = std::str::from_utf8(text) else { return no("Unexpected installation path") };
            let mut o = Entry { name: text.into(), packed: word(&d, i + 20), size: word(&d, i + 24), crc: word(&d, i + 16) as u32, way: half(&d, i + 10) as u16, at: word(&d, i + 42) };
            let mut j = 0;
            while j + 4 <= extra.len() {
                let n = half(extra, j + 2) as usize;
                if half(extra, j) == 1 {
                    let mut k = j + 4;
                    for v in [&mut o.size, &mut o.packed, &mut o.at] { if *v == FULL { *v = long(extra, k); k += 8; } }
                }
                j += 4 + n;
            }
            entries.push(o);
            i += 46 + name + more + note;
        }
        Ok(Zip { file, entries })
    }
    fn read(&mut self, e: &Entry) -> Result<Vec<u8>> {
        let mut h = [0; 30];
        self.file.seek(SeekFrom::Start(e.at))?;
        self.file.read_exact(&mut h)?;
        if !h.starts_with(b"PK\x03\x04") || e.packed > self.file.metadata()?.len() { return no("Damaged ZIP file"); }
        self.file.seek_relative(u16::from_le_bytes([h[26], h[27]]) as i64 + u16::from_le_bytes([h[28], h[29]]) as i64)?;
        let mut b = vec![0; e.packed as usize];
        self.file.read_exact(&mut b)?;
        let o = match e.way { 0 => b, 8 => hpcore::gzip::plain(&b).map_err(Error::other)?, _ => return no("Unknown compression") };
        if o.len() as u64 != e.size || hpcore::gzip::crc(&o) != e.crc { return no("Damaged ZIP file"); }
        Ok(o)
    }
}
