#[allow(unused_imports)]
use crate::prelude::*;

/// Everything the player can do with a key, a mouse button or the wheel, and which one does it. The page Options, Controls changes them; texts name them as
/// [use] or [Dodge].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Key(pub i16);
#[derive(Default)]
pub struct KeyData {
    pub title: Fin<Str>,
    pub usual: Fin<i32>,
    pub now: Var<i32>,
}
rt::kinds!(Key, KeyData, KeyStatics, "hp.Key", ["FORWARD", "BACK", "LEFT", "RIGHT", "JUMP", "SPRINT", "CROUCH", "DODGE", "ATTACK", "USE", "LOCK", "HEAVY",
    "RELOAD", "STYLE", "BASH", "CAST", "SPELL", "ABILITY", "SPIRIT", "PREV", "NEXT", "DROP", "WHOLE", "SLOT1", "SLOT2", "SLOT3", "SLOT4", "SLOT5", "SLOT6",
    "SLOT7", "SLOT8", "SLOT9", "CAMERA", "CLOSER", "AWAY", "ZOOM", "BUILD", "SHAPE", "UNDO", "PICK", "DECOR", "LINEUP", "EXTRA", "BAG", "LAST", "JOURNAL",
    "MAP", "MARK", "LEVEL", "GUIDE", "FPS", "SCREEN", "ONWARD"]);
/// What all of `Key` share.
#[derive(Default)]
pub struct KeyStatics {
    pub ALL: Fin<Arr<Key>>,
    /// The columns of the Controls page: a heading, then its keys.
    pub PAGE: Fin<Arr<Arr<Any>>>,
    pub NAMED: Fin<Pattern>,
    pub all: rt::shared::Kinds<Key, KeyData>,
}
static KEY_STATICS: rt::shared::Statics<KeyStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Key {
    pub const FORWARD: Key = Key(0);
    pub const BACK: Key = Key(1);
    pub const LEFT: Key = Key(2);
    pub const RIGHT: Key = Key(3);
    pub const JUMP: Key = Key(4);
    pub const SPRINT: Key = Key(5);
    pub const CROUCH: Key = Key(6);
    pub const DODGE: Key = Key(7);
    pub const ATTACK: Key = Key(8);
    pub const USE: Key = Key(9);
    pub const LOCK: Key = Key(10);
    pub const HEAVY: Key = Key(11);
    pub const RELOAD: Key = Key(12);
    pub const STYLE: Key = Key(13);
    pub const BASH: Key = Key(14);
    pub const CAST: Key = Key(15);
    pub const SPELL: Key = Key(16);
    pub const ABILITY: Key = Key(17);
    pub const SPIRIT: Key = Key(18);
    pub const PREV: Key = Key(19);
    pub const NEXT: Key = Key(20);
    pub const DROP: Key = Key(21);
    pub const WHOLE: Key = Key(22);
    pub const SLOT1: Key = Key(23);
    pub const SLOT2: Key = Key(24);
    pub const SLOT3: Key = Key(25);
    pub const SLOT4: Key = Key(26);
    pub const SLOT5: Key = Key(27);
    pub const SLOT6: Key = Key(28);
    pub const SLOT7: Key = Key(29);
    pub const SLOT8: Key = Key(30);
    pub const SLOT9: Key = Key(31);
    pub const CAMERA: Key = Key(32);
    pub const CLOSER: Key = Key(33);
    pub const AWAY: Key = Key(34);
    pub const ZOOM: Key = Key(35);
    pub const BUILD: Key = Key(36);
    pub const SHAPE: Key = Key(37);
    pub const UNDO: Key = Key(38);
    pub const PICK: Key = Key(39);
    pub const DECOR: Key = Key(40);
    pub const LINEUP: Key = Key(41);
    pub const EXTRA: Key = Key(42);
    pub const BAG: Key = Key(43);
    pub const LAST: Key = Key(44);
    pub const JOURNAL: Key = Key(45);
    pub const MAP: Key = Key(46);
    pub const MARK: Key = Key(47);
    pub const LEVEL: Key = Key(48);
    pub const GUIDE: Key = Key(49);
    pub const FPS: Key = Key(50);
    pub const SCREEN: Key = Key(51);
    pub const ONWARD: Key = Key(52);
    #[inline]
    pub fn st() -> &'static KeyStatics { KEY_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static KeyStatics) {
        st.all.make(53, Key);
        Key::FORWARD.construct(&s!("Forward"), keyc::GLFW_KEY_W);
        Key::BACK.construct(&s!("Back"), keyc::GLFW_KEY_S);
        Key::LEFT.construct(&s!("Left"), keyc::GLFW_KEY_A);
        Key::RIGHT.construct(&s!("Right"), keyc::GLFW_KEY_D);
        Key::JUMP.construct(&s!("Jump, glide, swim up"), keyc::GLFW_KEY_SPACE);
        Key::SPRINT.construct(&s!("Sprint, set the sail"), keyc::GLFW_KEY_LEFT_SHIFT);
        Key::CROUCH.construct(&s!("Crouch, dive, let go"), keyc::GLFW_KEY_LEFT_CONTROL);
        Key::DODGE.construct(&s!("Dodge"), keyc::GLFW_KEY_C);
        Key::ATTACK.construct(&s!("Attack, dig, shoot, build"), Window::MOUSE);
        Key::USE.construct(&s!("Use, place, guard, aim"), Window::MOUSE + 1);
        Key::LOCK.construct(&s!("Lock on, let go"), Window::MOUSE + 2);
        Key::HEAVY.construct(&s!("Heavy attack"), keyc::GLFW_KEY_R);
        Key::RELOAD.construct(&s!("Reload"), keyc::GLFW_KEY_R);
        Key::STYLE.construct(&s!("Style / sneak to dual wield"), keyc::GLFW_KEY_F);
        Key::BASH.construct(&s!("Strike with the gun"), keyc::GLFW_KEY_F);
        Key::CAST.construct(&s!("Cast the spell"), keyc::GLFW_KEY_G);
        Key::SPELL.construct(&s!("Next spell"), keyc::GLFW_KEY_T);
        Key::ABILITY.construct(&s!("Use ability"), keyc::GLFW_KEY_X);
        Key::SPIRIT.construct(&s!("Next guardian spirit"), keyc::GLFW_KEY_H);
        Key::PREV.construct(&s!("Previous item, or turn"), Window::WHEEL);
        Key::NEXT.construct(&s!("Next item, or turn back"), Window::WHEEL + 1);
        Key::DROP.construct(&s!("Drop"), keyc::GLFW_KEY_Q);
        Key::WHOLE.construct(&s!("Hold: drop all of it"), keyc::GLFW_KEY_LEFT_CONTROL);
        Key::SLOT1.construct(&s!("1"), keyc::GLFW_KEY_1);
        Key::SLOT2.construct(&s!("2"), keyc::GLFW_KEY_2);
        Key::SLOT3.construct(&s!("3"), keyc::GLFW_KEY_3);
        Key::SLOT4.construct(&s!("4"), keyc::GLFW_KEY_4);
        Key::SLOT5.construct(&s!("5"), keyc::GLFW_KEY_5);
        Key::SLOT6.construct(&s!("6"), keyc::GLFW_KEY_6);
        Key::SLOT7.construct(&s!("7"), keyc::GLFW_KEY_7);
        Key::SLOT8.construct(&s!("8"), keyc::GLFW_KEY_8);
        Key::SLOT9.construct(&s!("9"), keyc::GLFW_KEY_9);
        Key::CAMERA.construct(&s!("Far, close, first person"), keyc::GLFW_KEY_V);
        Key::CLOSER.construct(&s!("Camera closer"), keyc::GLFW_KEY_PAGE_UP);
        Key::AWAY.construct(&s!("Camera away"), keyc::GLFW_KEY_PAGE_DOWN);
        Key::ZOOM.construct(&s!("Hold: wheel moves camera"), keyc::GLFW_KEY_LEFT_ALT);
        Key::BUILD.construct(&s!("Quick building"), keyc::GLFW_KEY_B);
        Key::SHAPE.construct(&s!("Block shape, turn"), keyc::GLFW_KEY_R);
        Key::UNDO.construct(&s!("Undo building"), keyc::GLFW_KEY_Z);
        Key::PICK.construct(&s!("Pick the block you see"), keyc::GLFW_KEY_Y);
        Key::DECOR.construct(&s!("Place as decoration"), keyc::GLFW_KEY_P);
        Key::LINEUP.construct(&s!("Hold: line it up"), keyc::GLFW_KEY_LEFT_CONTROL);
        Key::EXTRA.construct(&s!("Hold: second use"), keyc::GLFW_KEY_LEFT_SHIFT);
        Key::BAG.construct(&s!("Inventory"), keyc::GLFW_KEY_E);
        Key::LAST.construct(&s!("Last open page"), keyc::GLFW_KEY_TAB);
        Key::JOURNAL.construct(&s!("Journal"), keyc::GLFW_KEY_J);
        Key::MAP.construct(&s!("Map"), keyc::GLFW_KEY_M);
        Key::MARK.construct(&s!("Mark this place"), keyc::GLFW_KEY_N);
        Key::LEVEL.construct(&s!("Level-up choices"), keyc::GLFW_KEY_L);
        Key::GUIDE.construct(&s!("Guide"), keyc::GLFW_KEY_F1);
        Key::FPS.construct(&s!("Frame rate"), keyc::GLFW_KEY_F3);
        Key::SCREEN.construct(&s!("Full screen"), keyc::GLFW_KEY_F11);
        Key::ONWARD.construct(&s!("Walk on by itself"), keyc::GLFW_KEY_EQUAL);
        Fin::init(&st.ALL, Key::values());
        Fin::init(&st.PAGE, arr![arr![Any::of(s!("Moving")), Any::of(Key::FORWARD), Any::of(Key::BACK), Any::of(Key::LEFT), Any::of(Key::RIGHT),
            Any::of(Key::JUMP), Any::of(Key::SPRINT), Any::of(Key::CROUCH), Any::of(Key::DODGE), Any::of(Key::ONWARD), Any::of(s!("Fighting")),
            Any::of(Key::ATTACK), Any::of(Key::USE), Any::of(Key::LOCK), Any::of(Key::HEAVY), Any::of(Key::RELOAD), Any::of(Key::STYLE), Any::of(Key::BASH)],
            arr![Any::of(s!("Magic")), Any::of(Key::CAST), Any::of(Key::SPELL), Any::of(Key::ABILITY), Any::of(Key::SPIRIT), Any::of(s!("In your hand")),
            Any::of(Key::PREV), Any::of(Key::NEXT), Any::of(Key::DROP), Any::of(Key::WHOLE), Any::of(Key::SLOT1), Any::of(Key::SLOT4), Any::of(Key::SLOT7),
            Any::of(s!("Camera")), Any::of(Key::CAMERA), Any::of(Key::CLOSER), Any::of(Key::AWAY), Any::of(Key::ZOOM)], arr![Any::of(s!("Building")),
            Any::of(Key::BUILD), Any::of(Key::SHAPE), Any::of(Key::UNDO), Any::of(Key::PICK), Any::of(Key::DECOR), Any::of(Key::LINEUP), Any::of(Key::EXTRA),
            Any::of(s!("Screens")), Any::of(Key::BAG), Any::of(Key::LAST), Any::of(Key::JOURNAL), Any::of(Key::MAP), Any::of(Key::MARK), Any::of(Key::LEVEL),
            Any::of(Key::GUIDE), Any::of(Key::FPS), Any::of(Key::SCREEN)]]);
        Fin::init(&st.NAMED, Pattern::compile(&s!("\\[([A-Za-z][a-z0-9]+)([>.]?)\\]")));
    }
    pub fn construct(self, title: &Str, usual: i32) {
        Fin::init(&self.title, title.clone());
        Fin::init(&self.usual, self.now.put(usual));
    }
    pub fn held(self, w: &Ref<Window>) -> bool { w.holds(self.now.get()) }
    pub fn hit(self, w: &Ref<Window>) -> bool { w.hits(self.now.get()) }
    /// The same while a page is open, where the mouse is busy with clicking.
    pub fn page(self, w: &Ref<Window>) -> bool {
        (self.now.get() < Window::MOUSE || self.now.get() > Window::MOUSE + 1 && self.now.get() < Window::WHEEL) && self.hit(w)
    }
    pub fn slot(i: i32) -> Key { Key::st().ALL[Key::SLOT1.ordinal() + i] }
    /// What the wheel does: more than 0 for the previous thing, less for the next.
    pub fn turn(w: &Ref<Window>) -> f64 { Key::PREV.step(w) - Key::NEXT.step(w) }
    pub fn step(self, w: &Ref<Window>) -> f64 {
        if !self.hit(w) { 0. } else if self.now.get() >= Window::WHEEL { w.wheel.get().abs() } else { 1. }
    }
    // ------------------------------------------------------------ choosing
    pub fn usual() {
        for k in Key::st().ALL.iter() { k.now.set(k.usual.get()); }
    }
    pub fn write() -> Str {
        let s: Text = Text::new();
        for k in Key::st().ALL.iter() {
            if k.now.get() != k.usual.get() {
                s.append(&(if s.is_empty() { s!("") } else { s!(",") })).append(&k.name()).append(&(':' as u16)).append(&k.now.get());
            }
        }
        s.to_str()
    }
    pub fn read(s: &Str) {
        Key::usual();
        for p in s.split(&s!(",")).iter() {
            let q: Arr<Str> = p.split(&s!(":"));
            if q.len() == 2 {
                {
                    let c: i32 = parse_int(&q[1].clone().trim());
                    if c >= 0 && c < Window::CODES { Key::value_of(&q[0].clone().trim()).now.set(c); }
                }
            }
        }
    }
    /// Others on the same key, except those that always share one.
    pub fn clash(self) -> List<Key> {
        let l: List<Key> = List::new();
        for k in Key::st().ALL.iter() {
            if k != self && k.now.get() == self.now.get() && k.usual.get() != self.usual.get() { l.add(k); }
        }
        l
    }
    // ------------------------------------------------------------ names
    pub fn label(self) -> Str { Key::set_label(self.now.get()) }
    pub fn set_label(c: i32) -> Str {
        if c == Window::WHEEL { return s!("Wheel up"); }
        if c == Window::WHEEL + 1 { return s!("Wheel down"); }
        if c >= Window::MOUSE {
            return match c - Window::MOUSE {
                0 => { s!("Left click") }
                1 => { s!("Right click") }
                2 => { s!("Middle click") }
                _ => { cat!("Mouse ", c - Window::MOUSE + 1) }
            };
        }
        if c >= keyc::GLFW_KEY_F1 && c <= keyc::GLFW_KEY_F25 { return cat!("F", c - keyc::GLFW_KEY_F1 + 1); }
        if c >= keyc::GLFW_KEY_KP_0 && c <= keyc::GLFW_KEY_KP_9 { return cat!("Pad ", c - keyc::GLFW_KEY_KP_0); }
        let mut s: Str = match c {
            keyc::GLFW_KEY_SPACE => { s!("Space") }
            keyc::GLFW_KEY_LEFT_SHIFT => { s!("Shift") }
            keyc::GLFW_KEY_RIGHT_SHIFT => { s!("Right Shift") }
            keyc::GLFW_KEY_LEFT_CONTROL => { s!("Ctrl") }
            keyc::GLFW_KEY_RIGHT_CONTROL => { s!("Right Ctrl") }
            keyc::GLFW_KEY_LEFT_ALT => { s!("Alt") }
            keyc::GLFW_KEY_RIGHT_ALT => { s!("Right Alt") }
            keyc::GLFW_KEY_TAB => { s!("Tab") }
            keyc::GLFW_KEY_ENTER => { s!("Enter") }
            keyc::GLFW_KEY_BACKSPACE => { s!("Backspace") }
            keyc::GLFW_KEY_INSERT => { s!("Insert") }
            keyc::GLFW_KEY_DELETE => { s!("Delete") }
            keyc::GLFW_KEY_HOME => { s!("Home") }
            keyc::GLFW_KEY_END => { s!("End") }
            keyc::GLFW_KEY_PAGE_UP => { s!("Page up") }
            keyc::GLFW_KEY_PAGE_DOWN => { s!("Page down") }
            keyc::GLFW_KEY_UP => { s!("Up") }
            keyc::GLFW_KEY_DOWN => { s!("Down") }
            keyc::GLFW_KEY_LEFT => { s!("Left") }
            keyc::GLFW_KEY_RIGHT => { s!("Right") }
            keyc::GLFW_KEY_CAPS_LOCK => { s!("Caps lock") }
            keyc::GLFW_KEY_SCROLL_LOCK => { s!("Scroll lock") }
            keyc::GLFW_KEY_NUM_LOCK => { s!("Num lock") }
            keyc::GLFW_KEY_PRINT_SCREEN => { s!("Print") }
            keyc::GLFW_KEY_PAUSE => { s!("Pause") }
            keyc::GLFW_KEY_MENU => { s!("Menu") }
            keyc::GLFW_KEY_KP_ENTER => { s!("Pad Enter") }
            keyc::GLFW_KEY_KP_ADD => { s!("Pad +") }
            keyc::GLFW_KEY_KP_SUBTRACT => { s!("Pad -") }
            keyc::GLFW_KEY_KP_MULTIPLY => { s!("Pad *") }
            keyc::GLFW_KEY_KP_DIVIDE => { s!("Pad /") }
            keyc::GLFW_KEY_KP_DECIMAL => { s!("Pad .") }
            _ => { Str::NULL }
        };
        if s.is_null() && c >= 32 { s = crate::glfw::glfw_get_key_name(c, 0); }
        // what is printed on this keyboard
        if s.is_null() || s.is_blank() { if c > 32 && c < 97 { cat!(c as u16) } else { cat!("Key ",
            c) } } else if s.len() == 1 { s.to_upper_case() } else { s.clone() }
    }
    /// Puts the keys into a text: [use] is its name, [Use>] an order with something behind it ("Right click" or "Press E on"), [Use.] one that stands alone. A
    /// small first letter keeps it small.
    pub fn words(s: &Str) -> Str {
        if s.is_null() || s.index_of('[' as u16 as i32) < 0 { return s.clone(); }
        let m: Matcher = Key::st().NAMED.matcher(s);
        let o: Text = Text::new();
        while m.find() {
            let n: Str = m.group(1);
            let mut t: Str = Default::default();
            let big: bool = is_upper(n.char_at(0));
            let mut c: i32 = -1;
            if n.equals_ignore_case(&s!("wheel")) {
                t = if Key::PREV.now.get() == Window::WHEEL && Key::NEXT.now.get() == Window::WHEEL + 1 { s!("Wheel") } else { cat!(Key::PREV.label(), "/",
                    Key::NEXT.label()) };
            } else {
                {
                    let end = attempt(|| -> Flow<()> {
                        let k: Key = Key::value_of(&n.to_upper_case());
                        c = k.now.get();
                        t = k.label();
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end {
                        Ok(Flow::On) => {}
                        #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                        Err(e) if e.is(Catch::IllegalArgument) => { continue; }
                        Err(e) => e.throw(),
                    }
                }
            }
            let mouse: bool = c < 0 || c >= Window::MOUSE;
            if !m.group(2).is_empty() && !mouse {
                t = cat!(if big { s!("Press ") } else { s!("press ") }, t, if m.group(2).equals(&s!(">")) { s!(" on") } else { s!("") });
            } else if mouse && !big { t = t.to_lower_case(); }
            m.append_replacement(&o, &t.clone());
        }
        m.append_tail(&o).to_str()
    }
}

