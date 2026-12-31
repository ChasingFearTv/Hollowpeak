use crate::prelude::*;
use crate::web::{self, Address};
use std::io::{Error, Read};

const REPO: &str = "ChasingFearTv/Hollowpeak";
const MAX_BYTES: u64 = 2 * 1024 * 1024;

/// A Windows version of the game on GitHub. Addresses are only made from names that were checked.
#[derive(Clone, Debug, PartialEq)]
pub struct Package {
    pub tag: String,
    pub file: String,
    pub digest: String,
    pub size: u64,
}
impl Package {
    pub fn page(&self) -> String { format!("https://github.com/{REPO}/releases/tag/{}", self.tag) }
    pub fn download(&self) -> String { format!("https://github.com/{REPO}/releases/download/{}/{}", self.tag, self.file) }
    /// Can it be put in place without the player?
    pub fn automatic(&self) -> bool {
        let sum = self.digest.strip_prefix("sha256:").is_some_and(|s| s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
        sum && self.size > 0 && self.size <= 2 << 30
    }
}
/// What there is to tell the player.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub message: String,
    pub update: Option<Package>,
}
impl Found {
    pub fn new(message: &str, update: Option<Package>) -> Found { Found { message: message.into(), update } }
}
fn text(a: &Any) -> String { if a.holds::<Str>() { a.take::<Str>().to_string() } else { String::new() } }

/// What GitHub has to say about newer versions. Only published Windows packages count.
pub struct Updates;
impl Updates {
    pub fn installed() -> Str {
        std::fs::read_to_string(Gpu::st().res.get().resolve(&s!("version.txt")).real()).map_or(s!("dev"), |s| Str::from(s.trim()))
    }
    /// Releases are called vMAJOR.MINOR.PATCH, also those marked as beta.
    fn version(tag: &str) -> Option<[u32; 3]> {
        let l: Vec<&str> = tag.strip_prefix(['v', 'V']).unwrap_or(tag).split('.').collect();
        if !(2..=3).contains(&l.len()) || !l.iter().all(|p| (1..=9).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit())) { return None; }
        let mut o = [0; 3];
        for (a, p) in o.iter_mut().zip(l) { *a = p.parse().ok()?; }
        Some(o)
    }
    /// hollowpeak-windows….zip
    fn windows(name: &str) -> bool {
        let n = name.to_lowercase();
        let Some(r) = n.strip_prefix("hollowpeak").and_then(|r| r.strip_prefix(['-', '_', '.'])).and_then(|r| r.strip_prefix("windows")).and_then(|r| r.strip_suffix(".zip")) else { return false };
        r.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_' | b'-'))
    }
    pub fn parse(body: &str, installed: &str) -> std::io::Result<Found> {
        let wrong = || Error::other("Invalid release list");
        let all = attempt(|| Json::read(&Str::from(body))).map_err(|_| wrong())?;
        if !all.holds::<List<Any>>() { return Err(wrong()); }
        let (mut best, mut unversioned): (Option<([u32; 3], Package)>, bool) = (None, false);
        for r in Json::list(&all).iter() {
            let r = Json::map(&r);
            let get = |m: &Map<Str, Any>, k: &'static str| m.get_or_default(&Str::from(k), Any::default());
            let draft = get(&r, "draft");
            if draft.holds::<bool>() && draft.take::<bool>() { continue; }
            let Some(zip) = Json::list(&get(&r, "assets")).iter().map(|a| Json::map(&a)).find(|a| text(&get(a, "state")) == "uploaded" && Updates::windows(&text(&get(a, "name")))) else { continue };
            let tag = text(&get(&r, "tag_name"));
            let Some(v) = Updates::version(&tag) else { unversioned = true; continue; };
            if best.as_ref().is_none_or(|b| v > b.0) {
                best = Some((v, Package { tag, file: text(&get(&zip, "name")), digest: text(&get(&zip, "digest")), size: Json::num(&get(&zip, "size"), 0.) as u64 }));
            }
        }
        Ok(match (best, Updates::version(installed)) {
            (Some((v, p)), Some(own)) if v > own => Found { message: format!("Version {} available. Update and restart.", p.tag), update: Some(p) },
            (best, own) if unversioned || best.is_some() && own.is_none() => Found::new("Unrecognized version. Check GitHub Releases.", None),
            (None, _) => Found::new("No Windows releases published on GitHub yet.", None),
            _ => Found::new("You're up to date.", None),
        })
    }
    pub fn check(installed: &str) -> Found {
        let ask = || -> std::io::Result<Found> {
            let at = Address::of(&format!("https://api.github.com/repos/{REPO}/releases?per_page=30")).unwrap();
            let a = web::get(&at, "application/vnd.github+json", 5000, 7000)?;
            match a.status {
                200 => {}
                403 | 429 => return Ok(Found::new("GitHub is busy. Try again later.", None)),
                n => return Err(Error::other(format!("GitHub HTTP {n}"))),
            }
            let mut b = vec![];
            a.take(MAX_BYTES + 1).read_to_end(&mut b)?;
            if b.len() as u64 > MAX_BYTES { return Err(Error::other("Release list too large")); }
            Updates::parse(&String::from_utf8_lossy(&b), installed)
        };
        ask().unwrap_or_else(|e| {
            Log::info(&cat!("Update check unavailable: ", Str::from(e.to_string())));
            Found::new("Can't check GitHub right now. You can still play.", None)
        })
    }
}
