//! Text that is shared and never changes, and how numbers are written.
use crate::ex::{Kind, fail};
use crate::shared::Ref;
use crate::{Arr, List};
use std::fmt::{self, Write};
use std::sync::Arc;

#[derive(Clone, Default)]
enum In {
    #[default]
    None,
    Lit(&'static str),
    Own(Arc<str>),
}
/// A text, or nothing.
#[derive(Clone, Default)]
pub struct Str(In);

impl Str {
    pub const NULL: Str = Str(In::None);
    pub const fn lit(s: &'static str) -> Str {
        Str(In::Lit(s))
    }
    pub fn is_null(&self) -> bool {
        matches!(self.0, In::None)
    }
    #[inline]
    pub fn as_str(&self) -> &str {
        match &self.0 {
            In::Lit(s) => s,
            In::Own(s) => s,
            In::None => crate::shared::null(),
        }
    }
    fn units(&self) -> Vec<u16> {
        self.as_str().encode_utf16().collect()
    }
    /// Byte position of a character; most text has one byte each.
    fn byte(&self, i: i32) -> usize {
        let s = self.as_str();
        if s.is_ascii() {
            if i < 0 || i as usize > s.len() {
                fail(Kind::Index, &format!("index {i}, length {}", s.len()))
            }
            return i as usize;
        }
        let mut n = 0;
        for (b, c) in s.char_indices() {
            if n >= i {
                return b;
            }
            n += c.len_utf16() as i32;
        }
        if i > n || i < 0 {
            fail(Kind::Index, &format!("index {i}, length {n}"))
        }
        s.len()
    }
    fn chars_before(&self, b: usize) -> i32 {
        let s = &self.as_str()[..b];
        if s.is_ascii() { b as i32 } else { s.encode_utf16().count() as i32 }
    }
    pub fn len(&self) -> i32 {
        self.chars_before(self.as_str().len())
    }
    pub fn is_empty(&self) -> bool {
        self.as_str().is_empty()
    }
    pub fn is_blank(&self) -> bool {
        self.as_str().trim().is_empty()
    }
    pub fn char_at(&self, i: i32) -> u16 {
        let s = self.as_str();
        if i >= 0 && (i as usize) < s.len() && s.is_ascii() {
            return s.as_bytes()[i as usize] as u16;
        }
        self.units().get(i as usize).copied().unwrap_or_else(|| fail(Kind::Index, &format!("index {i}, length {}", self.len())))
    }
    pub fn equals(&self, o: &Str) -> bool {
        !o.is_null() && self.as_str() == o.as_str()
    }
    pub fn equals_ignore_case(&self, o: &Str) -> bool {
        !o.is_null() && self.as_str().to_lowercase() == o.as_str().to_lowercase()
    }
    pub fn compare_to(&self, o: &Str) -> i32 {
        let (a, b) = (self.as_str(), o.as_str());
        if a.is_ascii() && b.is_ascii() {
            for (x, y) in a.bytes().zip(b.bytes()) {
                if x != y {
                    return x as i32 - y as i32;
                }
            }
            return a.len() as i32 - b.len() as i32;
        }
        let (a, b) = (self.units(), o.units());
        for (x, y) in a.iter().zip(&b) {
            if x != y {
                return *x as i32 - *y as i32;
            }
        }
        a.len() as i32 - b.len() as i32
    }
    pub fn compare_ignore_case(&self, o: &Str) -> i32 {
        Str::from(self.as_str().to_lowercase()).compare_to(&Str::from(o.as_str().to_lowercase()))
    }
    pub fn hash_code(&self) -> i32 {
        self.as_str().encode_utf16().fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(c as i32))
    }
    pub fn contains(&self, o: &Str) -> bool {
        self.as_str().contains(o.as_str())
    }
    pub fn starts_with(&self, o: &Str) -> bool {
        self.as_str().starts_with(o.as_str())
    }
    pub fn ends_with(&self, o: &Str) -> bool {
        self.as_str().ends_with(o.as_str())
    }
    pub fn index_of(&self, c: i32) -> i32 {
        char::from_u32(c as u32).and_then(|c| self.as_str().find(c)).map_or(-1, |b| self.chars_before(b))
    }
    pub fn index_of_from(&self, c: i32, from: i32) -> i32 {
        if from >= self.len() {
            return -1;
        }
        let b = self.byte(from.max(0));
        char::from_u32(c as u32).and_then(|c| self.as_str()[b..].find(c)).map_or(-1, |q| self.chars_before(b + q))
    }
    pub fn index_of_str(&self, o: &Str) -> i32 {
        self.as_str().find(o.as_str()).map_or(-1, |b| self.chars_before(b))
    }
    pub fn last_index_of(&self, c: i32) -> i32 {
        char::from_u32(c as u32).and_then(|c| self.as_str().rfind(c)).map_or(-1, |b| self.chars_before(b))
    }
    pub fn last_index_of_from(&self, c: i32, from: i32) -> i32 {
        if from < 0 {
            return -1;
        }
        self.substring_to(0, (from + 1).min(self.len())).last_index_of(c)
    }
    pub fn substring(&self, from: i32) -> Str {
        Str::from(&self.as_str()[self.byte(from)..])
    }
    pub fn substring_to(&self, from: i32, to: i32) -> Str {
        let (a, b) = (self.byte(from), self.byte(to));
        if a > b {
            fail(Kind::Index, &format!("begin {from}, end {to}, length {}", self.len()))
        }
        Str::from(&self.as_str()[a..b])
    }
    pub fn trim(&self) -> Str {
        Str::from(self.as_str().trim_matches(|c| c <= ' '))
    }
    pub fn strip(&self) -> Str {
        Str::from(self.as_str().trim())
    }
    pub fn to_lower_case(&self) -> Str {
        Str::from(self.as_str().to_lowercase())
    }
    pub fn to_upper_case(&self) -> Str {
        Str::from(self.as_str().to_uppercase())
    }
    pub fn replace(&self, a: &Str, b: &Str) -> Str {
        Str::from(self.as_str().replace(a.as_str(), b.as_str()))
    }
    pub fn replace_char(&self, a: u16, b: u16) -> Str {
        self.replace(&Str::char(a), &Str::char(b))
    }
    pub fn to_char_array(&self) -> Arr<u16> {
        Arr::from_vec(self.units())
    }
    pub fn chars(c: &Arr<u16>) -> Str {
        Str::from(String::from_utf16_lossy(c.slice()))
    }
    pub fn char(c: u16) -> Str {
        Str::from(String::from_utf16_lossy(&[c]))
    }
    pub fn bytes(b: &Arr<i8>) -> Str {
        Str::from(String::from_utf8_lossy(&crate::streams::raw(b)).into_owned())
    }
    /// One byte for each character.
    pub fn latin(b: &Arr<i8>) -> Str {
        Str::from(b.slice().iter().map(|&b| b as u8 as char).collect::<String>())
    }
    pub fn get_bytes(&self) -> Arr<i8> {
        Arr::from_vec(self.as_str().bytes().map(|b| b as i8).collect())
    }
    pub fn join(by: &Str, l: &List<Str>) -> Str {
        Str::from(l.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(by.as_str()))
    }
    pub fn join_arr(by: &Str, l: &Arr<Str>) -> Str {
        Str::from(l.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(by.as_str()))
    }
    /// The Str itself, for places that ask everything for its text.
    pub fn to_str(&self) -> Str {
        self.clone()
    }
}
impl From<String> for Str {
    fn from(s: String) -> Str {
        Str(In::Own(s.into()))
    }
}
impl From<&str> for Str {
    fn from(s: &str) -> Str {
        Str(In::Own(s.into()))
    }
}
/// `s("text")`
pub const fn s(t: &'static str) -> Str {
    Str::lit(t)
}
impl fmt::Display for Str {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(if self.is_null() { "null" } else { self.as_str() })
    }
}
impl fmt::Debug for Str {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self}")
    }
}
/// The same text. Texts were compared by value everywhere that mattered.
impl PartialEq for Str {
    fn eq(&self, o: &Str) -> bool {
        match (self.is_null(), o.is_null()) {
            (false, false) => self.as_str() == o.as_str(),
            (a, b) => a == b,
        }
    }
}
impl Eq for Str {}

/// Anything that can become part of a text.
pub trait Say {
    fn say_to(&self, to: &mut String);
}
macro_rules! plain { ($($t:ty),*) => { $(impl Say for $t { fn say_to(&self, to: &mut String) { let _ = write!(to, "{self}"); } })* }; }
plain!(i8, i16, i32, i64, bool, Str, str, String);
impl Say for u16 {
    fn say_to(&self, to: &mut String) {
        to.push(char::from_u32(*self as u32).unwrap_or('?'))
    }
}
impl Say for f64 {
    fn say_to(&self, to: &mut String) {
        to.push_str(&double(*self))
    }
}
impl Say for f32 {
    fn say_to(&self, to: &mut String) {
        to.push_str(&float(*self))
    }
}
impl<T: Say> Say for Option<T> {
    fn say_to(&self, to: &mut String) {
        match self {
            Some(v) => v.say_to(to),
            None => to.push_str("null"),
        }
    }
}
impl<T> Say for Ref<T> {
    fn say_to(&self, to: &mut String) {
        to.push_str(self.to_str().as_str())
    }
}
impl Say for crate::Ex {
    fn say_to(&self, to: &mut String) {
        to.push_str(self.to_str().as_str())
    }
}
impl Say for crate::Path {
    fn say_to(&self, to: &mut String) {
        to.push_str(self.to_str().as_str())
    }
}
impl<T: Say + Clone + 'static> Say for List<T> {
    fn say_to(&self, to: &mut String) {
        if self.is_null() {
            return to.push_str("null");
        }
        to.push('[');
        for (i, v) in self.iter().enumerate() {
            if i > 0 {
                to.push_str(", ")
            }
            v.say_to(to)
        }
        to.push(']')
    }
}
impl<T: Say + ?Sized> Say for &T {
    fn say_to(&self, to: &mut String) {
        (**self).say_to(to)
    }
}
/// `cat!(a, " and ", b)`: one text of all of them.
#[macro_export]
macro_rules! cat {
    ($($v:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut o = String::new();
        $( $crate::Say::say_to(&$v, &mut o); )*
        $crate::Str::from(o)
    }};
}
fn written(sci: &str, low: i32) -> String {
    // d.ddde±x
    let (m, e) = sci.split_once('e').unwrap();
    let e: i32 = e.parse().unwrap();
    let (sign, m) = m.strip_prefix('-').map_or(("", m), |m| ("-", m));
    let d: String = m.chars().filter(|c| *c != '.').collect();
    if e < low || e >= 7 {
        let rest = if d.len() > 1 { &d[1..] } else { "0" };
        return format!("{sign}{}.{rest}E{e}", &d[..1]);
    }
    if e < 0 {
        return format!("{sign}0.{}{d}", "0".repeat((-e - 1) as usize));
    }
    let n = e as usize + 1;
    if d.len() <= n { format!("{sign}{d}{}.0", "0".repeat(n - d.len())) } else { format!("{sign}{}.{}", &d[..n], &d[n..]) }
}
/// The fewest digits that name it. Where two names are equally near, the one that ends even.
fn fewest(short: String, v: f64) -> String {
    let (m, e) = short.split_once('e').unwrap();
    let n = m.bytes().filter(u8::is_ascii_digit).count();
    let long = format!("{:.*e}", n + 24, v);
    let (l, f) = long.split_once('e').unwrap();
    if e != f || n < 2 {
        return short;
    }
    let (head, tail) = l.split_at(l.len() - 25);
    if tail.as_bytes()[0] != b'5' || tail.bytes().skip(1).any(|c| c != b'0') || (head.as_bytes()[head.len() - 1] - b'0') % 2 != 0 {
        return short;
    }
    format!("{head}e{e}")
}
/// A number the way it is written into settings and texts: the fewest digits that name it, and always a point.
pub fn double(v: f64) -> String {
    if v.is_nan() {
        "NaN".into()
    } else if v.is_infinite() {
        if v > 0. { "Infinity".into() } else { "-Infinity".into() }
    } else if v == 0. {
        if v.is_sign_negative() { "-0.0".into() } else { "0.0".into() }
    } else {
        // the very smallest have fewer digits than Java shows: it always takes two and the nearest of those
        let e = if v.abs() < 1e-320 { format!("{v:.1e}") } else { format!("{v:e}") };
        written(&fewest(e, v), -3)
    }
}
pub fn float(v: f32) -> String {
    if v.is_nan() || v.is_infinite() || v == 0. { double(v as f64) } else { written(&fewest(format!("{v:e}"), v as f64), -3) }
}
pub fn parse_double(t: &Str) -> f64 {
    let q = t.as_str().trim();
    let q = q.strip_suffix(['d', 'f', 'D', 'F']).unwrap_or(q);
    match q {
        "NaN" => return f64::NAN,
        "Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => (),
    }
    if q.is_empty() || !q.bytes().all(|c| matches!(c, b'0'..=b'9' | b'.' | b'-' | b'+' | b'e' | b'E')) {
        fail(Kind::NumberFormat, &format!("For input string: \"{t}\""))
    }
    q.parse().unwrap_or_else(|_| fail(Kind::NumberFormat, &format!("For input string: \"{t}\"")))
}
pub fn parse_float(t: &Str) -> f32 {
    parse_double(t);
    let q = t.as_str().trim();
    q.strip_suffix(['d', 'f', 'D', 'F']).unwrap_or(q).parse().unwrap_or_else(|_| parse_double(t) as f32)
}
pub fn parse_int(t: &Str) -> i32 {
    parse_radix(t, 10)
}
pub fn parse_radix(t: &Str, radix: i32) -> i32 {
    if t.is_null() {
        fail(Kind::NumberFormat, "Cannot parse null string")
    }
    i32::from_str_radix(t.as_str(), radix as u32).unwrap_or_else(|_| fail(Kind::NumberFormat, &format!("For input string: \"{t}\"")))
}
pub fn parse_long(t: &Str) -> i64 {
    t.as_str().parse().unwrap_or_else(|_| fail(Kind::NumberFormat, &format!("For input string: \"{t}\"")))
}
pub fn parse_boolean(t: &Str) -> bool {
    !t.is_null() && t.as_str().eq_ignore_ascii_case("true")
}

/// One value for `format`.
pub enum Part {
    Int(i64, u32),
    Num(f64),
    Text(String),
    Char(u16),
}
pub trait Parted {
    fn part(&self) -> Part;
}
macro_rules! part { ($($t:ty: $s:ident => $e:expr),*) => { $(impl Parted for $t { fn part(&self) -> Part { let $s = self; $e } })* }; }
part!(i8: s => Part::Int(*s as i64, 8), i16: s => Part::Int(*s as i64, 16), i32: s => Part::Int(*s as i64, 32), i64: s => Part::Int(*s, 64), f64: s => Part::Num(*s), u16: s => Part::Char(*s));
impl Parted for f32 {
    fn part(&self) -> Part {
        Part::Num(*self as f64)
    }
}
macro_rules! text_part { ($($t:ty),*) => { $(impl Parted for $t { fn part(&self) -> Part { let mut o = String::new(); self.say_to(&mut o); Part::Text(o) } })* }; }
text_part!(Str, bool, crate::Ex, crate::Path);
impl<T: Say + Clone + 'static> Parted for List<T> {
    fn part(&self) -> Part {
        Part::Text(crate::cat!(self).as_str().into())
    }
}
impl Parted for Text {
    fn part(&self) -> Part {
        Part::Text(self.to_str().as_str().into())
    }
}
impl<K: crate::Key + Say + 'static, V: Clone + Say + 'static> Parted for crate::Map<K, V> {
    fn part(&self) -> Part {
        let mut o = String::new();
        self.say_to(&mut o);
        Part::Text(o)
    }
}
impl<T> Parted for Ref<T> {
    fn part(&self) -> Part {
        Part::Text(self.to_str().to_string())
    }
}
impl<T: Parted + Say> Parted for Option<T> {
    fn part(&self) -> Part {
        self.as_ref().map_or(Part::Text("null".into()), |v| v.part())
    }
}
impl<T: Parted> Parted for &T {
    fn part(&self) -> Part {
        (**self).part()
    }
}
/// A number with this many places, halves away from 0, counted on the digits it is written with.
fn fixed(v: f64, places: usize) -> String {
    if !v.is_finite() {
        return double(v);
    }
    let sci = format!("{:e}", v.abs());
    let (m, e) = sci.split_once('e').unwrap();
    let e: i32 = e.parse().unwrap();
    let mut d: Vec<u8> = m.bytes().filter(|c| *c != b'.').map(|c| c - b'0').collect();
    // digits before the point
    let mut n = e + 1;
    let keep = n + places as i32;
    if keep < 0 {
        d.clear();
    } else if (keep as usize) < d.len() {
        let up = d[keep as usize] >= 5;
        d.truncate(keep as usize);
        if up {
            let mut i = d.len();
            loop {
                if i == 0 {
                    d.insert(0, 1);
                    n += 1;
                    break;
                }
                i -= 1;
                if d[i] == 9 {
                    d[i] = 0;
                } else {
                    d[i] += 1;
                    break;
                }
            }
        }
    }
    let at = |i: i32| if i >= 0 { d.get(i as usize).copied().unwrap_or(0) } else { 0 };
    let mut o = String::new();
    if v.is_sign_negative() {
        o.push('-')
    }
    if n <= 0 {
        o.push('0')
    }
    for i in 0..n.max(0) {
        o.push((b'0' + at(i)) as char)
    }
    if places > 0 {
        o.push('.');
        for i in 0..places as i32 {
            o.push((b'0' + at(n + i)) as char)
        }
    }
    o
}
/// What `String.format` made of it: %d %s %f %x %c %b %% with width, zeros, sign, commas and places.
pub fn format(f: &Str, args: &[Part]) -> Str {
    let mut o = String::new();
    let c: Vec<char> = f.as_str().chars().collect();
    let (mut i, mut next) = (0, 0);
    while i < c.len() {
        if c[i] != '%' {
            o.push(c[i]);
            i += 1;
            continue;
        }
        i += 1;
        let (mut left, mut zero, mut plus, mut comma) = (false, false, false, false);
        while let Some(q) = c.get(i) {
            match q {
                '-' => left = true,
                '0' => zero = true,
                '+' => plus = true,
                ',' => comma = true,
                _ => break,
            }
            i += 1;
        }
        let number = |i: &mut usize| {
            let from = *i;
            while c.get(*i).is_some_and(|q| q.is_ascii_digit()) {
                *i += 1
            }
            c[from..*i].iter().collect::<String>().parse::<usize>().ok()
        };
        let mut wide = number(&mut i);
        let mut which = None;
        if c.get(i) == Some(&'$') {
            which = wide;
            i += 1;
            wide = number(&mut i);
        }
        let mut places = None;
        if c.get(i) == Some(&'.') {
            i += 1;
            places = number(&mut i);
        }
        let k = *c.get(i).unwrap_or_else(|| fail(Kind::IllegalArgument, &format!("format {f}")));
        i += 1;
        if k == '%' || k == 'n' {
            o.push(if k == 'n' { '\n' } else { '%' });
            continue;
        }
        let a = args.get(which.map_or(next, |w| w - 1)).unwrap_or_else(|| fail(Kind::IllegalArgument, &format!("format {f} lacks a value")));
        if which.is_none() {
            next += 1;
        }
        let mut t = match (k, a) {
            ('d', Part::Int(v, _)) => v.to_string(),
            ('x', Part::Int(v, 64)) => format!("{:x}", *v),
            ('x', Part::Int(v, b)) => format!("{:x}", *v as u64 & ((1u64 << b) - 1)),
            ('X', Part::Int(v, 64)) => format!("{:X}", *v),
            ('X', Part::Int(v, b)) => format!("{:X}", *v as u64 & ((1u64 << b) - 1)),
            ('f', Part::Num(v)) => fixed(*v, places.unwrap_or(6)),
            ('c', Part::Char(v)) => Str::char(*v).to_string(),
            ('c', Part::Int(v, _)) => Str::char(*v as u16).to_string(),
            ('s' | 'b', p) => {
                let t = match p {
                    Part::Int(v, _) => v.to_string(),
                    Part::Num(v) => double(*v),
                    Part::Text(t) => t.clone(),
                    Part::Char(v) => Str::char(*v).to_string(),
                };
                places.map_or(t.clone(), |n| t.chars().take(n).collect())
            }
            _ => fail(Kind::IllegalArgument, &format!("%{k} in format {f}")),
        };
        if comma {
            let (sign, q) = t.strip_prefix('-').map_or(("", t.as_str()), |q| ("-", q));
            let (whole, rest) = q.split_once('.').map_or((q, None), |(a, b)| (a, Some(b)));
            let mut w = String::new();
            for (i, c) in whole.chars().enumerate() {
                if i > 0 && (whole.len() - i) % 3 == 0 {
                    w.push(',')
                }
                w.push(c)
            }
            t = format!("{sign}{w}{}", rest.map_or(String::new(), |r| format!(".{r}")));
        }
        if plus && !t.starts_with('-') {
            t.insert(0, '+')
        }
        let n = t.chars().count();
        if let Some(w) = wide
            && n < w
        {
            let fill = w - n;
            if left {
                t.push_str(&" ".repeat(fill))
            } else if zero {
                let at = usize::from(t.starts_with(['-', '+']));
                t.insert_str(at, &"0".repeat(fill))
            } else {
                t.insert_str(0, &" ".repeat(fill))
            }
        }
        o.push_str(&t)
    }
    Str::from(o)
}
/// `format!`, but with the rules of the game's texts.
#[macro_export]
macro_rules! say {
    ($f:expr $(, $v:expr)* $(,)?) => { $crate::text::format(&$f, &[$($crate::text::Parted::part(&$v)),*]) };
}

/// A text that grows.
#[derive(Clone, Default)]
pub struct Text(Ref<TextIn>);
#[derive(Default)]
pub struct TextIn(crate::Var<String>);
impl crate::Obj for TextIn {
    const CLASS: crate::Class = crate::Class { id: u32::MAX - 1, name: "java.lang.StringBuilder", above: &[] };
}
impl Text {
    pub const NULL: Text = Text(Ref::NULL);
    pub fn new() -> Text {
        Text(Ref::alloc())
    }
    pub fn of(s: &Str) -> Text {
        let t = Text::new();
        t.append(s);
        t
    }
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
    pub fn append(&self, v: impl Say) -> Text {
        unsafe { v.say_to(&mut *self.0.0.as_ptr()) }
        self.clone()
    }
    pub fn append_part(&self, s: &Str, from: i32, to: i32) -> Text {
        self.append(s.substring_to(from, to))
    }
    pub fn to_str(&self) -> Str {
        Str::from(self.0.0.peek().as_str())
    }
    pub fn len(&self) -> i32 {
        self.to_str().len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.0.peek().is_empty()
    }
    pub fn set_len(&self, n: i32) {
        let t = self.to_str().substring_to(0, n);
        self.0.0.set(t.as_str().to_string())
    }
}
impl Say for Text {
    fn say_to(&self, to: &mut String) {
        to.push_str(self.0.0.peek())
    }
}
impl PartialEq for Text {
    fn eq(&self, o: &Self) -> bool {
        self.0 == o.0
    }
}

pub fn is_letter(c: u16) -> bool {
    char::from_u32(c as u32).is_some_and(|c| c.is_alphabetic())
}
pub fn is_letter_or_digit(c: u16) -> bool {
    char::from_u32(c as u32).is_some_and(|c| c.is_alphabetic() || c.is_numeric())
}
pub fn is_upper(c: u16) -> bool {
    char::from_u32(c as u32).is_some_and(|c| c.is_uppercase())
}
pub fn upper(c: u16) -> u16 {
    char::from_u32(c as u32).and_then(|c| c.to_uppercase().next()).map_or(c, |c| c as u32 as u16)
}
pub fn lower(c: u16) -> u16 {
    char::from_u32(c as u32).and_then(|c| c.to_lowercase().next()).map_or(c, |c| c as u32 as u16)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers() {
        for (v, t) in [(1., "1.0"), (0.001, "0.001"), (0.0001, "1.0E-4"), (1e7, "1.0E7"), (123456.789, "123456.789"), (-0.5, "-0.5"), (9999999., "9999999.0"), (1.5e300, "1.5E300")] {
            assert_eq!(double(v), t);
        }
        assert_eq!(float(0.1), "0.1");
        let f = |t: &'static str, a: &[Part]| format(&s(t), a).to_string();
        assert_eq!(f("%.1f", &[Part::Num(0.25)]), "0.3");
        assert_eq!(f("%.2f|%5d|%-4s|%02x|%,d", &[Part::Num(9.999), Part::Int(42, 32), Part::Text("ab".into()), Part::Int(-1, 8), Part::Int(1234567, 32)]), "10.00|   42|ab  |ff|1,234,567");
        assert_eq!(f("%.0f %.3f %05.1f", &[Part::Num(0.5), Part::Num(0.0004), Part::Num(-2.25)]), "1 0.000 -02.3");
    }
}

/// A text in the source.
#[macro_export]
macro_rules! s {
    ($s:expr) => { $crate::Str::lit($s) };
}
pub fn compare_text(a: &Str, b: &Str) -> i32 {
    a.compare_to(b)
}
/// The character of a code, for `match`.
pub fn ch(c: u16) -> char {
    char::from_u32(c as u32).unwrap_or('\u{fffd}')
}
type Settings = std::sync::RwLock<std::collections::HashMap<String, Str>>;
static SET: std::sync::LazyLock<Settings> = std::sync::LazyLock::new(|| {
    // -Dhp.home=... as ever
    let l = std::env::args().filter_map(|a| a.strip_prefix("-D").map(|a| a.split_once('=').map_or((a.into(), Str::lit("")), |(k, v)| (k.into(), Str::from(v)))));
    let mut m: std::collections::HashMap<String, Str> = l.collect();
    if let Some(h) = std::env::var("USERPROFILE").ok().or_else(|| std::env::var("HOME").ok()) {
        m.entry("user.home".into()).or_insert(Str::from(h));
    }
    m.entry("os.name".into()).or_insert(Str::lit(if cfg!(windows) { "Windows" } else { std::env::consts::OS }));
    m.entry("os.arch".into()).or_insert(Str::lit("amd64"));
    if let Ok(d) = std::env::current_dir() {
        m.entry("user.dir".into()).or_insert(Str::from(d.to_string_lossy().into_owned()));
    }
    m.entry("java.io.tmpdir".into()).or_insert(Str::from(std::env::temp_dir().to_string_lossy().into_owned()));
    std::sync::RwLock::new(m)
});
pub fn setting(k: &Str) -> Str {
    SET.read().unwrap().get(k.as_str()).cloned().unwrap_or_default()
}
pub fn setting_or(k: &Str, or: &Str) -> Str {
    let v = setting(k);
    if v.is_null() { or.clone() } else { v }
}
pub fn setting_is(k: &Str) -> bool {
    parse_boolean(&setting(k))
}
pub fn setting_int(k: &Str, or: i32) -> i32 {
    setting(k).0.text().and_then(|s| s.trim().parse().ok()).unwrap_or(or)
}
pub fn set_setting(k: &Str, v: &Str) -> Str {
    SET.write().unwrap().insert(k.to_string(), v.clone()).unwrap_or_default()
}
pub fn env(k: &Str) -> Str {
    std::env::var(k.as_str()).map_or(Str::NULL, Str::from)
}
impl In {
    fn text(&self) -> Option<&str> {
        match self {
            In::None => None,
            In::Lit(s) => Some(s),
            In::Own(s) => Some(s),
        }
    }
}
impl Str {
    pub fn index_of_str_from(&self, o: &Str, from: i32) -> i32 {
        let b = self.byte(from.clamp(0, self.len()));
        self.as_str()[b..].find(o.as_str()).map_or(-1, |i| self.chars_before(b + i))
    }
    pub fn repeat(&self, n: i32) -> Str {
        Str::from(self.as_str().repeat(n.max(0) as usize))
    }
    /// The codes of its characters.
    pub fn char_list(&self) -> List<i32> {
        List::from_vec(self.units().into_iter().map(|c| c as i32).collect())
    }
    pub fn lines(&self) -> List<Str> {
        List::from_vec(self.as_str().lines().map(Str::from).collect())
    }
}
