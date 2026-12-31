//! Files and where they lie.
use crate::ex::{Kind, fail};
use crate::{Arr, List, Str};
use std::path::{Component, PathBuf};
use std::sync::Arc;

/// Where a file or a folder lies, or nothing.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Path(Option<Arc<PathBuf>>);
impl Path {
    pub const NULL: Path = Path(None);
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
    pub fn of(s: &Str) -> Path {
        Path::real_of(std::path::Path::new(s.as_str()))
    }
    pub fn of_parts<const N: usize>(s: [&Str; N]) -> Path {
        Path::real_of(&s.iter().map(|s| s.as_str()).collect::<PathBuf>())
    }
    pub fn real_of(p: &std::path::Path) -> Path {
        Path(Some(Arc::new(p.components().collect())))
    }
    pub fn real(&self) -> &std::path::Path {
        match &self.0 {
            Some(p) => p,
            None => crate::shared::null(),
        }
    }
    pub fn resolve(&self, s: &Str) -> Path {
        self.resolve_path(&Path::of(s))
    }
    pub fn resolve_path(&self, p: &Path) -> Path {
        Path::real_of(&self.real().join(p.real()))
    }
    pub fn resolve_sibling(&self, s: &Str) -> Path {
        match self.real().parent() {
            Some(p) => Path::real_of(&p.join(s.as_str())),
            None => Path::of(s),
        }
    }
    pub fn resolve_sibling_path(&self, p: &Path) -> Path {
        self.resolve_sibling(&p.to_str())
    }
    pub fn get_parent(&self) -> Path {
        match self.real().parent() {
            Some(p) if !p.as_os_str().is_empty() => Path::real_of(p),
            _ => Path::NULL,
        }
    }
    pub fn get_file_name(&self) -> Path {
        self.real().file_name().map_or(Path::NULL, |n| Path::real_of(std::path::Path::new(n)))
    }
    pub fn get_name_count(&self) -> i32 {
        self.real().components().filter(|c| matches!(c, Component::Normal(_))).count() as i32
    }
    pub fn normalize(&self) -> Path {
        let mut o = PathBuf::new();
        for c in self.real().components() {
            match c {
                Component::CurDir => (),
                Component::ParentDir if matches!(o.components().next_back(), Some(Component::Normal(_))) => {
                    o.pop();
                }
                c => o.push(c),
            }
        }
        Path::real_of(&o)
    }
    pub fn to_absolute_path(&self) -> Path {
        std::path::absolute(self.real()).map_or_else(|_| self.clone(), |p| Path::real_of(&p))
    }
    pub fn relativize(&self, o: &Path) -> Path {
        o.real().strip_prefix(self.real()).map_or_else(|_| fail(Kind::IllegalArgument, "not below it"), Path::real_of)
    }
    pub fn starts_with(&self, o: &Path) -> bool {
        self.real().starts_with(o.real())
    }
    pub fn ends_with(&self, o: &Str) -> bool {
        self.real().ends_with(o.as_str())
    }
    pub fn equals(&self, o: &Path) -> bool {
        self == o
    }
    pub fn to_str(&self) -> Str {
        match &self.0 {
            Some(p) => Str::from(p.to_string_lossy().into_owned()),
            None => Str::lit("null"),
        }
    }
}
impl crate::Key for Path {
    fn hash(&self) -> i32 {
        Str::from(self.to_str().as_str().to_lowercase()).hash_code()
    }
    fn same(&self, o: &Self) -> bool {
        self == o
    }
    /// Without regard to capitals, as Windows has it.
    fn order(&self, o: &Self) -> i32 {
        self.to_str().compare_ignore_case(&o.to_str())
    }
}
/// The result, or the failure thrown as the game knows it.
pub fn io<R>(r: std::io::Result<R>, p: &Path) -> R {
    r.unwrap_or_else(|e| match e.kind() {
        std::io::ErrorKind::NotFound => fail(Kind::NoSuchFile, p.to_str().as_str()),
        _ => fail(Kind::Io, &format!("{}: {e}", p.to_str())),
    })
}
pub fn read(p: &Path) -> Vec<u8> {
    io(std::fs::read(p.real()), p)
}
pub struct Files;
impl Files {
    pub fn exists(p: &Path) -> bool {
        p.real().exists()
    }
    pub fn is_directory(p: &Path) -> bool {
        p.real().is_dir()
    }
    pub fn is_regular_file(p: &Path) -> bool {
        p.real().is_file()
    }
    pub fn size(p: &Path) -> i64 {
        io(std::fs::metadata(p.real()), p).len() as i64
    }
    /// Milliseconds since 1970.
    pub fn modified(p: &Path) -> i64 {
        let t = io(std::fs::metadata(p.real()).and_then(|m| m.modified()), p);
        t.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
    }
    pub fn read_all_bytes(p: &Path) -> Arr<i8> {
        crate::streams::signed(read(p))
    }
    pub fn read_string(p: &Path) -> Str {
        String::from_utf8(read(p)).map_or_else(|_| fail(Kind::Io, "malformed text"), Str::from)
    }
    pub fn read_all_lines(p: &Path) -> List<Str> {
        List::from_vec(Files::read_string(p).as_str().lines().map(Str::from).collect())
    }
    pub fn write(p: &Path, b: &Arr<i8>) {
        io(std::fs::write(p.real(), crate::streams::raw(b)), p)
    }
    pub fn write_string(p: &Path, s: &Str) {
        io(std::fs::write(p.real(), s.as_str()), p)
    }
    /// Each line with the end of line of Windows.
    pub fn write_lines(p: &Path, l: impl IntoIterator<Item = Str>) {
        let mut o = String::new();
        for s in l {
            o.push_str(s.as_str());
            o.push_str("\r\n");
        }
        io(std::fs::write(p.real(), o), p)
    }
    pub fn create_directories(p: &Path) -> Path {
        io(std::fs::create_dir_all(p.real()), p);
        p.clone()
    }
    pub fn delete_if_exists(p: &Path) -> bool {
        match if p.real().is_dir() { std::fs::remove_dir(p.real()) } else { std::fs::remove_file(p.real()) } {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
            r => {
                io(r, p);
                true
            }
        }
    }
    /// Takes the place of what was there in one step.
    pub fn replace(a: &Path, b: &Path) {
        io(std::fs::rename(a.real(), b.real()), a)
    }
    pub fn copy(a: &Path, b: &Path) {
        io(std::fs::copy(a.real(), b.real()), a);
    }
    pub fn create_temp_file(d: &Path, before: &Str, after: &Str) -> Path {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        loop {
            let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
            let p = d.resolve(&Str::from(format!("{before}{}{t:08x}{n}{after}", std::process::id())));
            match std::fs::File::create_new(p.real()) {
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                r => {
                    io(r, &p);
                    return p;
                }
            }
        }
    }
    /// What lies in a folder, in its order.
    pub fn list(p: &Path) -> List<Path> {
        let mut l: Vec<Path> = io(std::fs::read_dir(p.real()), p).filter_map(|e| e.ok()).map(|e| Path::real_of(&e.path())).collect();
        l.sort_by(|a, b| crate::Key::order(a, b).cmp(&0));
        List::from_vec(l)
    }
    /// The names in a folder.
    pub fn names(p: &Path) -> crate::Arr<crate::Str> {
        crate::Arr::from_vec(Files::list(p).iter().map(|q| q.get_file_name().to_str()).collect())
    }
    /// The folder and everything in it, this many levels deep.
    pub fn walk(p: &Path, deep: i32) -> List<Path> {
        fn go(p: &Path, deep: i32, o: &mut Vec<Path>) {
            o.push(p.clone());
            if deep > 0 && p.real().is_dir() {
                for q in &Files::list(p) {
                    go(&q, deep - 1, o)
                }
            }
        }
        if !p.real().exists() {
            fail(Kind::NoSuchFile, p.to_str().as_str())
        }
        let mut o = vec![];
        go(p, deep, &mut o);
        List::from_vec(o)
    }
}
