#[allow(unused_imports)]
use crate::prelude::*;

/// The board of shapes a building block can take. R opens it, a click chooses and closes it.
#[derive(Default)]
#[repr(C)]
pub struct Chooser {
    pub m: Fin<Ref<Menu>>,
    pub g: Fin<Ref<Game>>,
    pub id: Var<i32>,
}
impl rt::Obj for Chooser {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 165, name: "hp.Chooser", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.m, to);
        rt::cycles::see(&self.g, to);
    }
}
#[allow(dead_code)]
impl Chooser {
    pub const CREAM: i32 = 0xfff4ead2_u32 as i32;
    pub const GOLD: i32 = 0xffd9b468_u32 as i32;
    pub const TEAL: i32 = 0xff7fe0d2_u32 as i32;
    pub const DIM: i32 = 0xffa9a492_u32 as i32;
    pub fn new(m: &Ref<Menu>, g: &Ref<Game>) -> Ref<Chooser> {
        let it = Ref::<Chooser>::alloc(); it.construct(m, g); it
    }
    pub fn construct(&self, m: &Ref<Menu>, g: &Ref<Game>) {
        Fin::init(&self.m, m.clone());
        Fin::init(&self.g, g.clone());
    }
    /// Which material is being shaped: that of quick building, or what the hero holds. 0 when it has no shapes.
    pub fn material(&self) -> i32 {
        if self.g.build.on.get() { return self.g.build.mat.get(); }
        let h: Ref<items::Stack> = self.g.player.peek().held();
        if !h.is_null() && h.tool.peek().is_null() && h.wear.peek().is_null() && Blocks::block(h.id.get())
            && Build::building(h.id.get()) { h.id.get() } else { 0 }
    }
    pub fn open(&self) -> bool {
        self.id.set(self.material());
        if self.id.get() == 0 { return false; }
        self.m.open(Menu::FORMS, false);
        true
    }
    pub fn draw(&self, W: f32, H: f32) {
        let u: Ref<Ui> = self.g.R.ui.clone();
        let now: i32 = if self.g.build.on.get() { self.g.build.shape.get() } else { self.g.player.peek().shape.get() };
        let mut n: i32 = 0;
        let cols: i32 = 8;
        for k in 0..Shapes::st().NAMES.len() {
            if self.has(k) { n += 1; }
        }
        let S: f32 = 118.;
        let T: f32 = 124.;
        let w: f32 = cols as f32 * S + 56.;
        let rows: f32 = ((n + cols - 1) / cols) as f32;
        let h: f32 = rows * T + 158.;
        let x: f32 = (W - w) / 2.;
        let y: f32 = (H - h) / 2.;
        self.m.frame(x, y, w, h, &cat!("Shape of ", Items::st().DEF[self.id.get()].name.to_lower_case()));
        let mut look: i32 = now;
        let mut i: i32 = 0;
        let gx: f32 = x + 28.;
        let gy: f32 = y + 82.;
        for k in 0..Shapes::st().NAMES.len() {
            if !self.has(k) { continue; }
            let a: f32 = gx + (i % cols) as f32 * S;
            let b: f32 = gy + (i / cols) as f32 * T;
            i += 1;
            let o: bool = self.m.over(a, b, S - 6., T - 6.);
            if o { look = k; }
            self.m.spot(&cat!("Shape: ", Shapes::st().NAMES[k].clone()), a + S / 2., b + T / 2.);
            u.panel(a, b, S - 6., T - 6., 12., if k == now { 0xf0305058_u32 as i32 } else if o { 0xe0283840_u32 as i32 } else { 0xb0141c22_u32 as i32 },
                if k == now { Chooser::TEAL } else if o { Chooser::GOLD } else { 0x40d9b468 }, (if k == now || o { 2 } else { 1 }) as f32);
            u.icon(self.picture(self.id.get(), k), a + (S - 6. - 72.) / 2., b + 8., 72., 0xffffffff_u32 as i32);
            let s: Str = Shapes::st().NAMES[k].clone();
            let mut z: f32 = 15.;
            while z > 11. && u.width(&s, z, 0) > S - 14. { z -= 0.5; }
            u.text(&s, a + (S - 6.) / 2., b + T - 18., z, if k == now { Chooser::TEAL } else { Chooser::CREAM }, 0.5, 0);
            if o && self.m.click.get() {
                self.m.click.set(false);
                if self.g.build.on.get() { self.g.build.shape.set(k); } else { self.g.player.peek().shape.set(k); }
                self.g.sound.ui(&s!("click"), 0.5, 1.);
                self.g.goal(&s!("shapes"));
                self.m.close();
                return;
            }
        }
        u.text(&cat!(Shapes::st().ABOUT[look].clone(), if look == 0 || look == 7 { s!("") } else { s!(".") }), x + 30., y + h - 30., 18., Chooser::DIM, 0., 0);
        u.text(&s!("[Shape]: close"), x + w - 30., y + h - 30., 18., Chooser::DIM, 1., 0);
    }
    /// Natural ground only comes from the land, and the library only knows blocks, slabs and stairs, or panes if it is glass.
    pub fn has(&self, k: i32) -> bool {
        if self.id.get() >= Blocks::LIB0 { k < 2 || k == (if Blocks::st().PANE[self.id.get() - Blocks::LIB0] { 5 } else { 2 }) } else { k != 7
            || self.id.get() < 30 }
    }
    /// A small picture of one shape in a material, painted when it is first needed.
    pub fn picture(&self, id: i32, k: i32) -> i32 {
        self.g.gear.picture(&cat!("shape", id, "/", k), &fun!(move || true), &{
            let this = me(self);
            fun!(move || {
                let v: i32 = Build::voxel_7(id, k, 0, 0.9, false, &arr![0.8, 0.3, 0.2], &Arr::NULL);
                let q: Arr<f64> = Q::axis(0., 1., 0., -0.6);
                this.g.gear.paint_3(&items::Stack::new_2(id, 1), &this.g.gear.shaped(v), &q);
            })
        })
    }
}

