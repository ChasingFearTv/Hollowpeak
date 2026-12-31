#[allow(unused_imports)]
use crate::prelude::*;

/// A question somebody asks the hero, with a few answers to choose from. Time stands still until one is picked.
#[derive(Default)]
#[repr(C)]
pub struct Choice {
    pub m: Fin<Ref<Menu>>,
    pub title: Var<Str>,
    pub text: Var<Str>,
    pub who: Var<Ref<Mob>>,
    pub list: Fin<List<Ref<Answer>>>,
}
impl rt::Obj for Choice {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 162, name: "hp.Choice", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.m, to);
        rt::cycles::see(&self.who, to);
        rt::cycles::see(&self.list, to);
    }
}
#[allow(dead_code)]
impl Choice {
    pub fn new(m: &Ref<Menu>) -> Ref<Choice> {
        let it = Ref::<Choice>::alloc(); it.construct(m); it
    }
    pub fn construct(&self, m: &Ref<Menu>) {
        self.title.set(s!(""));
        self.text.set(s!(""));
        Fin::init(&self.list, List::new());
        Fin::init(&self.m, m.clone());
    }
    pub fn ask(&self, who: &Ref<Mob>, title: &Str, text: &Str, l: &List<Ref<Answer>>) {
        self.who.set(who.clone());
        self.title.set(title.clone());
        self.text.set(text.clone());
        self.list.clear();
        self.list.add_all(l);
        self.m.open(Menu::CHOICE, false);
    }
    /// Picks an answer by its number; also used by tests.
    pub fn pick(&self, i: i32) {
        if i < 0 || i >= self.list.size() { return; }
        let a: Ref<Answer> = self.list.get(i);
        self.m.game().sound.ui(&s!("click"), 0.5, 1.);
        self.m.close();
        if !a.then.is_null() { (a.then)(); }
    }
    pub fn size(&self) -> i32 { self.list.size() }
    pub fn draw(&self, W: f32, H: f32) {
        let u: Ref<Ui> = self.m.ui();
        let w: f32 = 860.;
        let text: f32 = (self.lines(&u, w - 88.) * 27) as f32;
        let h: f32 = 120. + text + (self.list.size() * 92) as f32 + 26.;
        let x: f32 = W / 2. - w / 2.;
        let y: f32 = H / 2. - h / 2.;
        self.m.frame(x, y, w, h, &self.title.get());
        let mut q: f32 = y + 104.;
        for p in self.text.peek().split(&s!("\n")).iter() { q = u.wrap(&p, x + 44., q, w - 88., 19., Hud::CREAM, 0) + 4.; }
        q = y + 104. + text;
        {
            let mut i: i32 = 0;
            while i < self.list.size() {
                let a: Ref<Answer> = self.list.get(i);
                let o: bool = self.m.over(x + 36., q, w - 72., 80.);
                u.panel(x + 36., q, w - 72., 80., 14., if o { 0xf0305058_u32 as i32 } else { 0xd01a252c_u32 as i32 },
                    if o { a.color } else { 0x80d9b468_u32 as i32 }, if o { 2.6 } else { 1.4 });
                let mut tx: f32 = x + 60.;
                if !a.icon.is_null() {
                    self.m.game().hud.stack(x + 48., q + 10., 60., &a.icon);
                    tx = x + 124.;
                }
                u.text(&a.title, tx, q + 34., 23., if o { a.color } else { Hud::CREAM }, 0., 1);
                u.text(&a.about, tx, q + 60., 16., Hud::DIM, 0., 0);
                u.text(&cat!(i + 1), x + w - 64., q + 48., 20., Hud::DIM, 0.5, 1);
                if self.m.pressed(&a.title, x + 36., q, w - 72., 80.) {
                    self.pick(i);
                    return;
                }
                q += 92.;
                i += 1;
            }
        }
    }
    pub fn lines(&self, u: &Ref<Ui>, w: f32) -> i32 {
        let mut n: i32 = 0;
        for p in self.text.peek().split(&s!("\n")).iter() { n += ((u.width(&p, 19., 0) / (w - 30.)) as f64).ceil() as i32; }
        max(1, n)
    }
}

/// icon may be null. The action runs after the page has closed.
#[derive(Default)]
#[repr(C)]
pub struct Answer {
    pub title: Str,
    pub about: Str,
    pub icon: Ref<items::Stack>,
    pub color: i32,
    pub then: Fun<dyn Fn()>,
}
impl rt::Obj for Answer {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 163, name: "hp.Choice$Answer", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.icon, to); }
}
#[allow(dead_code)]
impl Answer {
    pub fn new(title: &Str, about: &Str, icon: &Ref<items::Stack>, color: i32, then: &Fun<dyn Fn()>) -> Ref<Answer> {
        Ref::new(Answer { title: title.clone(), about: about.clone(), icon: icon.clone(), color, then: then.clone() })
    }
}

