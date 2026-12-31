//! The few patterns the game looks for in names and texts: a small matcher that tries one way after the other, as java.util.regex does.
use crate::ex::{Kind, fail};
use crate::{Arr, Str};

enum Item {
    Any,
    One(char),
    Of(bool, Vec<(char, char)>),
    Start,
    End,
    Group(Option<usize>, Vec<Vec<Item>>),
    Times(Box<Item>, usize, usize, bool),
}
#[derive(Default)]
pub struct Pattern {
    all: Vec<Vec<Item>>,
    groups: usize,
}
struct Reader<'a> {
    c: Vec<char>,
    i: usize,
    groups: usize,
    whole: &'a str,
}
impl Reader<'_> {
    fn bad(&self) -> ! {
        fail(Kind::IllegalArgument, &format!("pattern {}", self.whole))
    }
    fn next(&mut self) -> char {
        let Some(&c) = self.c.get(self.i) else { self.bad() };
        self.i += 1;
        c
    }
    fn eat(&mut self, c: char) -> bool {
        let yes = self.c.get(self.i) == Some(&c);
        self.i += yes as usize;
        yes
    }
    fn ways(&mut self) -> Vec<Vec<Item>> {
        let mut o = vec![vec![]];
        while let Some(&c) = self.c.get(self.i) {
            if c == ')' {
                break;
            }
            self.i += 1;
            if c == '|' {
                o.push(vec![]);
                continue;
            }
            let one = match c {
                '.' => Item::Any,
                '^' => Item::Start,
                '$' => Item::End,
                '(' => {
                    let n = if self.eat('?') {
                        if !self.eat(':') {
                            self.bad()
                        }
                        None
                    } else {
                        self.groups += 1;
                        Some(self.groups)
                    };
                    let w = self.ways();
                    if !self.eat(')') {
                        self.bad()
                    }
                    Item::Group(n, w)
                }
                '[' => self.set(),
                '\\' => self.escaped(),
                c => Item::One(c),
            };
            let one = match self.c.get(self.i) {
                Some('*') => (one, 0, usize::MAX),
                Some('+') => (one, 1, usize::MAX),
                Some('?') => (one, 0, 1),
                Some('{') => {
                    let to = self.c[self.i..].iter().position(|c| *c == '}').unwrap_or_else(|| self.bad()) + self.i;
                    let t: String = self.c[self.i + 1..to].iter().collect();
                    self.i = to;
                    let n = |t: &str| t.parse::<usize>().ok();
                    match t.split_once(',') {
                        Some((a, b)) => (one, n(a).unwrap_or_else(|| self.bad()), n(b).unwrap_or(usize::MAX)),
                        None => {
                            let n = n(&t).unwrap_or_else(|| self.bad());
                            (one, n, n)
                        }
                    }
                }
                _ => {
                    o.last_mut().unwrap().push(one);
                    continue;
                }
            };
            self.i += 1;
            let lazy = self.eat('?');
            o.last_mut().unwrap().push(Item::Times(Box::new(one.0), one.1, one.2, lazy));
        }
        o
    }
    fn escaped(&mut self) -> Item {
        let space = vec![(' ', ' '), ('\t', '\r')];
        match self.next() {
            'd' => Item::Of(true, vec![('0', '9')]),
            's' => Item::Of(true, space),
            'S' => Item::Of(false, space),
            'w' => Item::Of(true, vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')]),
            'n' => Item::One('\n'),
            't' => Item::One('\t'),
            c if c.is_ascii_alphanumeric() => self.bad(),
            c => Item::One(c),
        }
    }
    fn set(&mut self) -> Item {
        let yes = !self.eat('^');
        let mut o = vec![];
        loop {
            let c = self.next();
            match c {
                ']' if !o.is_empty() => return Item::Of(yes, o),
                '\\' => match self.escaped() {
                    Item::One(c) => o.push((c, c)),
                    Item::Of(true, v) => o.extend(v),
                    _ => self.bad(),
                },
                c if self.c.get(self.i) == Some(&'-') && self.c.get(self.i + 1).is_some_and(|c| *c != ']') => {
                    self.i += 1;
                    let to = self.next();
                    o.push((c, to))
                }
                c => o.push((c, c)),
            }
        }
    }
}
type Groups = Vec<Option<(usize, usize)>>;
type Then<'a> = &'a mut dyn FnMut(usize, &mut Groups) -> bool;
fn ways(w: &[Vec<Item>], t: &[char], at: usize, g: &mut Groups, then: Then) -> bool {
    w.iter().any(|s| row(s, t, at, g, then))
}
fn row(s: &[Item], t: &[char], at: usize, g: &mut Groups, then: Then) -> bool {
    let Some((first, rest)) = s.split_first() else { return then(at, g) };
    one(first, t, at, g, &mut |i, g| row(rest, t, i, g, then))
}
fn one(q: &Item, t: &[char], at: usize, g: &mut Groups, then: Then) -> bool {
    let c = t.get(at).copied();
    match q {
        Item::Any => c.is_some_and(|c| c != '\n' && c != '\r') && then(at + 1, g),
        Item::One(o) => c == Some(*o) && then(at + 1, g),
        Item::Of(yes, l) => c.is_some_and(|c| l.iter().any(|r| r.0 <= c && c <= r.1) == *yes) && then(at + 1, g),
        Item::Start => at == 0 && then(at, g),
        Item::End => (at == t.len() || at + 1 == t.len() && t[at] == '\n') && then(at, g),
        Item::Group(n, w) => {
            let was = n.and_then(|n| g[n]);
            let yes = ways(w, t, at, g, &mut |i, g| {
                let old = n.map(|n| std::mem::replace(&mut g[n], Some((at, i))));
                let yes = then(i, g);
                if !yes && let (Some(n), Some(old)) = (n, old) {
                    g[*n] = old
                }
                yes
            });
            if !yes && let Some(n) = n {
                g[*n] = was
            }
            yes
        }
        Item::Times(q, from, to, lazy) => times(q, *from, *to, *lazy, t, at, g, then),
    }
}
#[allow(clippy::too_many_arguments)]
fn times(q: &Item, from: usize, to: usize, lazy: bool, t: &[char], at: usize, g: &mut Groups, then: Then) -> bool {
    // single characters without going deeper for each of them
    if !lazy && matches!(q, Item::Any | Item::One(_) | Item::Of(..)) {
        let mut n = 0;
        while n < to && one(q, t, at + n, g, &mut |_, _| true) {
            n += 1
        }
        while n >= from {
            if then(at + n, g) {
                return true;
            }
            if n == 0 {
                break;
            }
            n -= 1
        }
        return false;
    }
    if from == 0 && lazy && then(at, g) {
        return true;
    }
    if to > 0 && one(q, t, at, g, &mut |i, g| (i > at || from > 0) && times(q, from.saturating_sub(1), if to == usize::MAX { to } else { to - 1 }, lazy, t, i, g, then)) {
        return true;
    }
    from == 0 && !lazy && then(at, g)
}
impl Pattern {
    pub fn compile(s: &Str) -> Pattern {
        let mut r = Reader { c: s.as_str().chars().collect(), i: 0, groups: 0, whole: s.as_str() };
        let all = r.ways();
        if r.i < r.c.len() {
            r.bad()
        }
        Pattern { all, groups: r.groups }
    }
    fn at(&self, t: &[char], i: usize, whole: bool) -> Option<Groups> {
        let mut g: Groups = vec![None; self.groups + 1];
        ways(&self.all, t, i, &mut g, &mut |e, g| {
            let yes = !whole || e == t.len();
            if yes {
                g[0] = Some((i, e))
            }
            yes
        })
        .then_some(g)
    }
    fn all(&self, t: &[char]) -> Vec<Groups> {
        let (mut o, mut i) = (vec![], 0);
        while i <= t.len() {
            match self.at(t, i, false) {
                Some(g) => {
                    let (a, b) = g[0].unwrap();
                    i = if b == a { b + 1 } else { b };
                    o.push(g)
                }
                None => i += 1,
            }
        }
        o
    }
    pub fn matches(&self, s: &Str) -> bool {
        let t: Vec<char> = s.as_str().chars().collect();
        self.at(&t, 0, true).is_some()
    }
    pub fn replace(&self, s: &Str, by: &Str, first: bool) -> Str {
        let t: Vec<char> = s.as_str().chars().collect();
        let (mut o, mut from) = (String::new(), 0);
        for g in self.all(&t).into_iter().take(if first { 1 } else { usize::MAX }) {
            let (a, b) = g[0].unwrap();
            o.extend(&t[from..a]);
            o.push_str(by.as_str());
            from = b;
        }
        o.extend(&t[from..]);
        Str::from(o)
    }
    /// Without the empty ones at the end, unless `most` is below 0; at most that many when it is above.
    pub fn split(&self, s: &Str, most: i32) -> Arr<Str> {
        let t: Vec<char> = s.as_str().chars().collect();
        let (mut o, mut from): (Vec<String>, usize) = (vec![], 0);
        for g in self.all(&t) {
            let (a, b) = g[0].unwrap();
            if b == 0 || a == b && a >= t.len() {
                continue;
            }
            if most > 0 && o.len() as i32 == most - 1 {
                break;
            }
            o.push(t[from..a].iter().collect());
            from = b;
        }
        o.push(t[from..].iter().collect());
        if most == 0 {
            while o.len() > 1 && o.last().is_some_and(|s| s.is_empty()) {
                o.pop();
            }
        }
        Arr::from_vec(o.into_iter().map(Str::from).collect())
    }
    /// Every place it is found at, one after the other.
    pub fn matcher(&self, s: &Str) -> Matcher {
        let t: Vec<char> = s.as_str().chars().collect();
        Matcher { all: self.all(&t), t, i: crate::Var::new(0), done: crate::Var::new(0), whole: self.matches(s) }
    }
}
pub struct Matcher {
    t: Vec<char>,
    all: Vec<Groups>,
    i: crate::Var<usize>,
    done: crate::Var<usize>,
    whole: bool,
}
impl Matcher {
    /// Does it fit from the first letter to the last?
    pub fn matches(&self) -> bool {
        self.whole
    }
    /// Copies what lies between the last place and this one, and then the new words.
    pub fn append_replacement(&self, to: &crate::text::Text, by: &Str) {
        let (a, b) = self.here(0).unwrap();
        to.append(Str::from(self.t[self.done.get()..a].iter().collect::<String>()));
        to.append(by);
        self.done.set(b)
    }
    pub fn append_tail(&self, to: &crate::text::Text) -> crate::text::Text {
        to.append(Str::from(self.t[self.done.get()..].iter().collect::<String>())).clone()
    }
    pub fn find(&self) -> bool {
        self.i.add(1);
        self.i.get() <= self.all.len()
    }
    fn here(&self, n: i32) -> Option<(usize, usize)> {
        self.all[self.i.get() - 1][n as usize]
    }
    pub fn group(&self, n: i32) -> Str {
        self.here(n).map_or(Str::NULL, |(a, b)| Str::from(self.t[a..b].iter().collect::<String>()))
    }
    pub fn start(&self) -> i32 {
        self.here(0).map_or(-1, |g| self.t[..g.0].iter().map(|c| c.len_utf16() as i32).sum())
    }
    pub fn end(&self) -> i32 {
        self.here(0).map_or(-1, |g| self.t[..g.1].iter().map(|c| c.len_utf16() as i32).sum())
    }
}
impl Str {
    pub fn matches(&self, p: &Str) -> bool {
        Pattern::compile(p).matches(self)
    }
    pub fn split(&self, p: &Str) -> Arr<Str> {
        self.split_most(p, 0)
    }
    pub fn split_most(&self, p: &Str, most: i32) -> Arr<Str> {
        Pattern::compile(p).split(self, most)
    }
    pub fn replace_all(&self, p: &Str, by: &Str) -> Str {
        Pattern::compile(p).replace(self, by, false)
    }
    pub fn replace_first(&self, p: &Str, by: &Str) -> Str {
        Pattern::compile(p).replace(self, by, true)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::s;
    fn cut(t: &'static str, p: &'static str) -> String {
        s(t).split(&s(p)).iter().map(|q| format!("<{q}>")).collect()
    }
    #[test]
    fn patterns() {
        assert_eq!(cut("a|b||c||", "\\|"), "<a><b><><c>");
        assert_eq!(cut(" a  b ", "\\s+"), "<><a><b>");
        assert_eq!(cut("abc", ""), "<a><b><c>");
        assert_eq!(cut("", " "), "<>");
        assert_eq!(s("Wood (12)").replace_all(&s("\\s*\\(\\d+\\)$"), &s("")).to_string(), "Wood");
        assert_eq!(s("moss.stone.png").replace_all(&s("\\.[^.]*$"), &s("")).to_string(), "moss.stone");
        assert!(s("v1.2.33").matches(&s("[vV]?[0-9]{1,9}(\\.[0-9]{1,9}){1,2}")));
        assert!(!s("v1.2.3.4").matches(&s("[vV]?[0-9]{1,9}(\\.[0-9]{1,9}){1,2}")));
        assert!(s("splitbackchair").matches(&s("barrel|chair|splitbackchair|.*bed|pilgrimcot|trough|boat")));
        assert!(s("x.jpg").matches(&s(".*\\.(png|jpe?g)")));
        let m = Pattern::compile(&s("\\[([A-Za-z][a-z0-9]+)([>.]?)\\]")).matcher(&s("a [Jump>] b [use]"));
        assert!(m.find() && m.group(1).to_string() == "Jump" && m.group(2).to_string() == ">" && m.start() == 2 && m.end() == 9);
        assert!(m.find() && m.group(2).to_string().is_empty() && !m.find());
    }
}
