//! Reading and writing saved things: numbers with the high byte first, texts with their length, packed or not.
use crate::ex::{Ex, Kind, fail};
use crate::shared::{Ref, Var};
use crate::{Arr, Path, Str};

pub fn raw(b: &Arr<i8>) -> &[u8] {
    unsafe { std::slice::from_raw_parts(b.as_ptr() as *const u8, b.len() as usize) }
}
pub fn signed(b: Vec<u8>) -> Arr<i8> {
    Arr::from_vec(b.into_iter().map(|b| b as i8).collect())
}
#[derive(Default)]
pub struct InputIn {
    v: Var<Vec<u8>>,
    at: Var<usize>,
}
impl crate::Obj for InputIn {
    const CLASS: crate::Class = crate::Class { id: u32::MAX - 8, name: "java.io.DataInputStream", above: &[] };
}
/// Something that is read from its front. Files are read whole when they are opened.
#[derive(Clone, Default, PartialEq)]
pub struct Input(Ref<InputIn>);
macro_rules! read { ($($n:ident $t:ty),*) => { $(pub fn $n(&self) -> $t { let mut b = [0; size_of::<$t>()]; b.copy_from_slice(self.part(size_of::<$t>())); <$t>::from_be_bytes(b) })* }; }
impl Input {
    pub const NULL: Input = Input(Ref::NULL);
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
    pub fn of(v: Vec<u8>) -> Input {
        let i = Input(Ref::alloc());
        i.0.v.set(v);
        i
    }
    pub fn of_arr(b: &Arr<i8>) -> Input {
        Input::of(raw(b).to_vec())
    }
    pub fn open(p: &Path) -> Input {
        Input::of(crate::files::read(p))
    }
    /// What is left of this one, unpacked.
    pub fn unpacked(&self) -> Input {
        let v = self.rest().to_vec();
        self.0.at.set(self.0.v.peek().len());
        match hpcore::gzip::unpack(&v) {
            Ok(v) => Input::of(v),
            Err(e) => fail(if v.is_empty() { Kind::Eof } else { Kind::Io }, &format!("{e:?}")),
        }
    }
    fn rest(&self) -> &[u8] {
        &self.0.v.peek()[self.0.at.get()..]
    }
    fn part(&self, n: usize) -> &[u8] {
        let r = self.rest();
        if r.len() < n {
            Ex::new(Kind::Eof).throw()
        }
        self.0.at.add(n);
        &r[..n]
    }
    read!(read_byte i8, read_short i16, read_int i32, read_long i64, read_float f32, read_double f64);
    pub fn read_boolean(&self) -> bool {
        self.read_byte() != 0
    }
    pub fn read_utf(&self) -> Str {
        let n = self.read_short() as u16 as usize;
        Str::from(decode(self.part(n)))
    }
    pub fn read_fully(&self, b: &Arr<i8>) {
        let p = self.part(b.len() as usize);
        unsafe { std::ptr::copy_nonoverlapping(p.as_ptr() as *const i8, b.as_ptr(), p.len()) }
    }
    /// How many bytes it gave, or -1 at the end.
    pub fn read(&self, b: &Arr<i8>) -> i32 {
        let n = self.rest().len().min(b.len() as usize);
        if n == 0 {
            return if b.is_empty() { 0 } else { -1 };
        }
        let p = self.part(n);
        unsafe { std::ptr::copy_nonoverlapping(p.as_ptr() as *const i8, b.as_ptr(), n) }
        n as i32
    }
    pub fn read_all_bytes(&self) -> Arr<i8> {
        let n = self.rest().len();
        signed(self.part(n).to_vec())
    }
    pub fn read_n_bytes(&self, n: i32) -> Arr<i8> {
        let n = self.rest().len().min(n as usize);
        signed(self.part(n).to_vec())
    }
    pub fn available(&self) -> i32 {
        self.rest().len() as i32
    }
    pub fn close(&self) {}
}
/// Java's own way to write text: like UTF-8, but characters beyond 16 bits come as two halves, and 0 takes two bytes.
fn decode(b: &[u8]) -> String {
    let (mut o, mut i) = (Vec::with_capacity(b.len()), 0);
    let at = |i: usize| b.get(i).copied().unwrap_or(0) as u16;
    while i < b.len() {
        let c = at(i);
        if c < 0x80 {
            o.push(c);
            i += 1;
        } else if c & 0xe0 == 0xc0 {
            o.push((c & 0x1f) << 6 | at(i + 1) & 0x3f);
            i += 2;
        } else {
            o.push((c & 0xf) << 12 | (at(i + 1) & 0x3f) << 6 | at(i + 2) & 0x3f);
            i += 3;
        }
    }
    String::from_utf16_lossy(&o)
}
fn encode(s: &str) -> Vec<u8> {
    let mut o = Vec::with_capacity(s.len());
    for c in s.encode_utf16() {
        match c {
            1..=0x7f => o.push(c as u8),
            0 | 0x80..=0x7ff => o.extend([0xc0 | (c >> 6) as u8, 0x80 | (c & 0x3f) as u8]),
            _ => o.extend([0xe0 | (c >> 12) as u8, 0x80 | (c >> 6 & 0x3f) as u8, 0x80 | (c & 0x3f) as u8]),
        }
    }
    o
}
#[derive(Default)]
pub struct OutputIn {
    v: Var<Vec<u8>>,
    file: Var<Option<std::path::PathBuf>>,
    /// Where it goes, packed, when it is closed.
    pack: Var<Output>,
    done: Var<bool>,
}
impl crate::Obj for OutputIn {
    const CLASS: crate::Class = crate::Class { id: u32::MAX - 9, name: "java.io.DataOutputStream", above: &[] };
}
/// Something that is written to its end. A file gets its content when it is flushed or closed.
#[derive(Clone, Default, PartialEq)]
pub struct Output(Ref<OutputIn>);
macro_rules! write { ($($n:ident $t:ty),*) => { $(pub fn $n(&self, v: $t) { self.write_raw(&v.to_be_bytes()) })* }; }
impl Output {
    pub const NULL: Output = Output(Ref::NULL);
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
    pub fn bytes() -> Output {
        Output(Ref::alloc())
    }
    /// An empty file from now on.
    pub fn create(p: &Path) -> Output {
        let o = Output(Ref::alloc());
        crate::files::io(std::fs::write(p.real(), b""), p);
        o.0.file.set(Some(p.real().to_path_buf()));
        o
    }
    pub fn packed(&self) -> Output {
        let o = Output(Ref::alloc());
        o.0.pack.set(self.clone());
        o
    }
    pub fn write_raw(&self, b: &[u8]) {
        unsafe { (*self.0.v.as_ptr()).extend_from_slice(b) }
    }
    write!(write_int i32, write_long i64, write_float f32, write_double f64);
    pub fn write_byte(&self, v: i32) {
        self.write_raw(&[v as u8])
    }
    pub fn write_short(&self, v: i32) {
        self.write_raw(&(v as i16).to_be_bytes())
    }
    pub fn write_boolean(&self, v: bool) {
        self.write_raw(&[v as u8])
    }
    pub fn write_utf(&self, s: &Str) {
        let b = encode(s.as_str());
        if b.len() > 65535 {
            fail(Kind::Io, "text too long")
        }
        self.write_raw(&(b.len() as u16).to_be_bytes());
        self.write_raw(&b)
    }
    pub fn write(&self, b: &Arr<i8>) {
        self.write_raw(raw(b))
    }
    pub fn write_part(&self, b: &Arr<i8>, from: i32, n: i32) {
        self.write_raw(&raw(b)[from as usize..(from + n) as usize])
    }
    pub fn write_to(&self, o: &Output) {
        o.write_raw(self.0.v.peek())
    }
    pub fn to_byte_array(&self) -> Arr<i8> {
        signed(self.0.v.peek().clone())
    }
    pub fn size(&self) -> i32 {
        self.0.v.peek().len() as i32
    }
    pub fn flush(&self) {
        if let Some(f) = self.0.file.peek() {
            crate::files::io(std::fs::write(f, self.0.v.peek()), &Path::real_of(f))
        }
    }
    pub fn close(&self) {
        if self.0.done.put(true) && self.0.file.peek().is_none() && self.0.pack.peek().is_null() {
            return;
        }
        let p = self.0.pack.get();
        if !p.is_null() {
            self.0.pack.set(Output::NULL);
            p.write_raw(&hpcore::gzip::pack(self.0.v.peek()));
            p.close();
        }
        self.flush();
        self.0.file.set(None);
    }
}
