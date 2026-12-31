#[allow(unused_imports)]
use crate::prelude::*;

/// Reads JSON into maps, lists, strings, doubles, booleans and null.
#[derive(Default)]
#[repr(C)]
pub struct Json {
    pub s: Fin<Str>,
    pub i: Var<i32>,
}
impl rt::Obj for Json {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 85, name: "engine.core.Json", above: &[] };
}
#[allow(dead_code)]
impl Json {
    pub fn new(s: &Str) -> Ref<Json> {
        let it = Ref::<Json>::alloc(); it.construct(s); it
    }
    pub fn construct(&self, s: &Str) { Fin::init(&self.s, s.clone()); }
    pub fn read(text: &Str) -> Any {
        let j: Ref<Json> = Json::new(text);
        let o: Any = j.value();
        o
    }
    pub fn map(o: &Any) -> Map<Str, Any> { if o.holds::<Map<Str, Any>>() { o.take::<Map<Str, Any>>() } else { Map::linked() } }
    pub fn list(o: &Any) -> List<Any> { if o.holds::<List<Any>>() { o.take::<List<Any>>() } else { List::new() } }
    pub fn num(o: &Any, or: f64) -> f64 {
        let mut d: f64 = Default::default();
        if o.bind_to(&mut d) { d } else { or }
    }
    pub fn in_(o: &Any, or: i32) -> i32 {
        let mut d: f64 = Default::default();
        if o.bind_to(&mut d) { d as i32 } else { or }
    }
    pub fn next(&self) -> u16 {
        while self.i.get() < self.s.len() && self.s.char_at(self.i.get()) as i32 <= ' ' as u16 as i32 { self.i.add(1); }
        if self.i.get() >= self.s.len() { Ex::text(ExKind::IllegalArgument, &s!("JSON ends too early")).throw(); }
        self.s.char_at(self.i.get())
    }
    pub fn value(&self) -> Any {
        let c: u16 = self.next();
        match rt::text::ch(c) {
            '{' => {
                self.i.add(1);
                let m: Map<Str, Any> = Map::linked();
                while self.next() as i32 != '}' as u16 as i32 {
                    if self.s.char_at(self.i.get()) as i32 == ',' as u16 as i32 {
                        self.i.add(1);
                        self.next();
                    }
                    let k: Str = self.text();
                    if self.next() as i32 != ':' as u16 as i32 { Ex::text(ExKind::IllegalArgument, &cat!("JSON: no : at ", self.i.get())).throw(); }
                    self.i.add(1);
                    m.put_quiet(k.clone(), self.value());
                }
                self.i.add(1);
                return Any::of(m.clone());
            }
            '[' => {
                self.i.add(1);
                let l: List<Any> = List::new();
                while self.next() as i32 != ']' as u16 as i32 {
                    if self.s.char_at(self.i.get()) as i32 == ',' as u16 as i32 {
                        self.i.add(1);
                        self.next();
                    }
                    l.add(self.value());
                }
                self.i.add(1);
                return Any::of(l.clone());
            }
            '"' => { return Any::of(self.text()); }
            't' => {
                self.i.add(4);
                return Any::of(true);
            }
            'f' => {
                self.i.add(5);
                return Any::of(false);
            }
            'n' => {
                self.i.add(4);
                return Any::NULL;
            }
            _ => {
                let a: i32 = self.i.get();
                while self.i.get() < self.s.len() && s!("+-.eE0123456789").index_of(self.s.char_at(self.i.get()) as i32) >= 0 { self.i.add(1); }
                if a == self.i.get() { Ex::text(ExKind::IllegalArgument, &cat!("JSON: ", c, " at ", self.i.get())).throw(); }
                return Any::of(parse_double(&self.s.substring_to(a, self.i.get())));
            }
        }
    }
    pub fn text(&self) -> Str {
        if self.next() as i32 != '"' as u16 as i32 { Ex::text(ExKind::IllegalArgument, &cat!("JSON: no text at ", self.i.get())).throw(); }
        self.i.add(1);
        let b: Text = Text::new();
        while self.s.char_at(self.i.get()) as i32 != '"' as u16 as i32 {
            let mut c: u16 = self.s.char_at(self.i.inc());
            if c as i32 == '\\' as u16 as i32 {
                c = self.s.char_at(self.i.inc());
                match rt::text::ch(c) {
                    'n' => { c = '\n' as u16; }
                    't' => { c = '\t' as u16; }
                    'r' => { c = '\r' as u16; }
                    'b' => { c = '\u{8}' as u16; }
                    'f' => { c = '\u{c}' as u16; }
                    'u' => {
                        c = parse_radix(&self.s.substring_to(self.i.get(), self.i.get() + 4), 16) as u16;
                        self.i.add(4);
                    }
                    _ => {}
                }
            }
            b.append(&c);
        }
        self.i.add(1);
        b.to_str()
    }
}

