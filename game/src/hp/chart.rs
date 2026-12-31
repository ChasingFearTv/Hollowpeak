#[allow(unused_imports)]
use crate::prelude::*;

/// The map page: the land from above, the caves below it, everything the hero has marked, and the way there.
#[derive(Default)]
#[repr(C)]
pub struct Chart {
    pub m: Fin<Ref<Menu>>,
    pub g: Fin<Ref<Game>>,
    pub cx: Var<f64>,
    pub cz: Var<f64>,
    pub span: Var<f64>,
    pub grab_x: Var<f32>,
    pub grab_y: Var<f32>,
    pub grab: Var<bool>,
    pub dragged: Var<f64>,
    pub down: Var<f64>,
    pub caves: Var<bool>,
    /// What is chosen, or null.
    pub sel: Var<Ref<marks::Mark>>,
    /// Chosen things that are not the hero's own cannot be renamed.
    pub own: Var<bool>,
    pub from: Var<i32>,
    pub x: Var<f32>,
    pub y: Var<f32>,
    pub s: Var<f32>,
    pub k: Var<f64>,
    pub col: Fin<Ref<gen_::Col>>,
}
impl rt::Obj for Chart {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 160, name: "hp.Chart", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.m, to);
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.sel, to);
        rt::cycles::see(&self.col, to);
    }
}
#[allow(dead_code)]
impl Chart {
    pub fn new(m: &Ref<Menu>) -> Ref<Chart> {
        let it = Ref::<Chart>::alloc(); it.construct(m); it
    }
    pub fn construct(&self, m: &Ref<Menu>) {
        Fin::init(&self.col, gen_::Col::new());
        Fin::init(&self.m, m.clone());
        Fin::init(&self.g, m.game());
    }
    pub fn look(&self, x: f64, z: f64, half: f64) {
        self.cx.set(x);
        self.cz.set(z);
        self.span.set(half);
    }
    pub fn opened(&self) {
        self.sel.set(Ref::NULL);
        self.down.set(0.);
        self.caves.set(self.g.caverns.deep.get());
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        if self.span.get() == 0. { self.span.set(1500.); }
        if self.caves.get() {
            self.span.set(min(self.span.get(), 90.));
            self.cx.set(a.m.x());
            self.cz.set(a.m.z());
        } else if self.span.get() < 300. {
            self.span.set(1500.);
            self.cx.set(a.m.x());
            self.cz.set(a.m.z());
        }
    }
    pub fn layer(&self, below: bool) {
        if self.caves.get() == below { return; }
        self.caves.set(below);
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        self.cx.set(a.m.x());
        self.cz.set(a.m.z());
        self.span.set((if below { 90 } else { 1500 }) as f64);
        self.down.set(0.);
    }
    pub fn px(&self, wx: f64) -> f32 { self.x.get() + self.s.get() / 2. + ((wx - self.cx.get()) * self.k.get()) as f32 }
    pub fn py(&self, wz: f64) -> f32 { self.y.get() + self.s.get() / 2. + ((wz - self.cz.get()) * self.k.get()) as f32 }
    /// Something at a fixed place that can be chosen and travelled to when the hero has been there.
    pub fn fixed(n: &Str, x: f64, y: f64, z: f64, exact: bool, c: i32) -> Ref<marks::Mark> {
        let q: Ref<marks::Mark> = marks::Mark::new();
        q.name.set(n.clone());
        q.x.set(x);
        q.y.set(y);
        q.z.set(z);
        q.exact.set(exact);
        q.color.set(c);
        q
    }
    pub fn draw(&self, W: f32, H: f32) {
        let u: Ref<Ui> = self.m.ui();
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        self.s.set(min(H - 110., W - 460.));
        self.x.set(W / 2. - self.s.get() / 2. - 175.);
        self.y.set(H / 2. - self.s.get() / 2. + 4.);
        let sx: f32 = self.x.get() + self.s.get() + 26.;
        self.m.frame(self.x.get() - 22., self.y.get() - 22., self.s.get() + 398., self.s.get() + 44., &Str::NULL);
        let in_: bool = self.m.over(self.x.get(), self.y.get(), self.s.get(), self.s.get());
        self.k.set(self.s.get() as f64 / (2. * self.span.get()));
        let wx: f64 = self.cx.get() + (self.m.mx.get() - self.x.get() - self.s.get() / 2.) as f64 / self.k.get();
        let wz: f64 = self.cz.get() + (self.m.my.get() - self.y.get() - self.s.get() / 2.) as f64 / self.k.get();
        let lo: f64 = (if self.caves.get() { 24 } else { 300 }) as f64;
        let hi: f64 = (if self.caves.get() { 600 } else { 24000 }) as f64;
        if in_ && self.g.win.wheel.get() != 0. {
            let n: f64 = rt::names::max(lo, min(hi, self.span.get() * (0.8_f64).powf(self.g.win.wheel.get())));
            self.cx.set(wx - (wx - self.cx.get()) * n / self.span.get());
            self.cz.set(wz - (wz - self.cz.get()) * n / self.span.get());
            self.span.set(n);
            self.k.set(self.s.get() as f64 / (2. * self.span.get()));
        }
        let mut pick: bool = false;
        if in_ && self.m.click.get() {
            self.grab.set(true);
            self.dragged.set(0.);
            self.grab_x.set(self.m.mx.get());
            self.grab_y.set(self.m.my.get());
        }
        if self.grab.get() && self.g.win.mouse(0) {
            self.cx.sub((self.m.mx.get() - self.grab_x.get()) as f64 / self.k.get());
            self.cz.sub((self.m.my.get() - self.grab_y.get()) as f64 / self.k.get());
            self.dragged.add(((self.m.mx.get() - self.grab_x.get()).abs() + (self.m.my.get() - self.grab_y.get()).abs()) as f64);
            self.grab_x.set(self.m.mx.get());
            self.grab_y.set(self.m.my.get());
        } else if self.grab.get() {
            self.grab.set(false);
            pick = self.dragged.get() < 5.;
        }
        let eye: f64 = a.m.y() + self.down.get();
        if self.caves.get() {
            self.g.caverns.want(self.cx.get(), self.cz.get(), self.span.get(), eye);
            self.g.caverns.show(&u, self.x.get(), self.y.get(), self.s.get(), 14., self.cx.get(), self.cz.get(), self.span.get());
            if self.g.caverns.size() == 0 {
                u.text(&s!("Caves appear here as you walk through them"), self.x.get() + self.s.get() / 2., self.y.get() + self.s.get() / 2., 22., Hud::CREAM,
                    0.5, 0);
            }
        } else {
            let A: Ref<Atlas> = self.g.atlas.get();
            A.want(&self.g.world.get(), self.cx.get(), self.cz.get(), self.span.get(), &(if self.g.creative.get() { Set::NULL } else { self.g.known.clone() }));
            u.rect(self.x.get(), self.y.get(), self.s.get(), self.s.get(), 14., 0xff2a3438_u32 as i32);
            if A.span.get() > 0. {
                let w: f64 = 2. * A.span.get();
                u.chart(self.x.get(), self.y.get(), self.s.get(), self.s.get(), 14., ((self.cx.get() - self.span.get() - A.x.get() + A.span.get()) / w) as f32,
                    ((self.cz.get() - self.span.get() - A.z.get() + A.span.get()) / w) as f32, ((self.cx.get() + self.span.get() - A.x.get()
                    + A.span.get()) / w) as f32, ((self.cz.get() + self.span.get() - A.z.get() + A.span.get()) / w) as f32, 0xffffffff_u32 as i32);
            } else {
                u.text(&s!("Drawing the map ..."), self.x.get() + self.s.get() / 2., self.y.get() + self.s.get() / 2., 24., Hud::CREAM, 0.5, 1);
            }
        }
        u.clip(self.x.get(), self.y.get(), self.s.get(), self.s.get());
        if !self.caves.get() { self.names(&u); }
        let pins: List<Ref<Pin>> = self.pins(&u);
        let mut near: Ref<Pin> = Ref::NULL;
        let mut nd: f64 = 15.;
        for p in pins.look() {
            let d: f64 = hypot((self.px(p.m.x.get()) - self.m.mx.get()) as f64, (self.py(p.m.z.get()) - self.m.my.get()) as f64);
            if in_ && d < nd {
                nd = d;
                near = p.clone();
            }
        }
        for p in pins.iter() {
            let X: f32 = self.px(p.m.x.get());
            let Y: f32 = self.py(p.m.z.get());
            let r: f32 = p.r;
            let chosen: bool = !self.sel.peek().is_null() && self.sel.peek().x.get() == p.m.x.get() && self.sel.peek().z.get() == p.m.z.get();
            if chosen {
                u.ring(X, Y, r + 7. + 2. * (self.g.clock.get() * 5.).sin() as f32, 3., 1., 0xffffffff_u32 as i32, 0);
            }
            if p.m.is_a::<marks::Grave>() { self.tomb(&u, X, Y, r); } else if p.own {
                u.panel(X - r, Y - r, r * 2., r * 2., r, p.m.argb(), 0xffffffff_u32 as i32, 2.);
                u.rect(X - 2., Y - 2., 4., 4., 2., 0xffffffff_u32 as i32);
            }
            if p.own || chosen || p == near {
                u.label(&p.m.name.get(), X, Y - r - 7., 16., if p.m.is_a::<marks::Grave>() { 0xffd4dcff_u32 as i32 } else { 0xffffffff_u32 as i32 }, 0.5, 0);
            }
        }
        if !self.g.mark.peek().is_null() { self.g.hud.star(self.px(self.g.mark.peek()[0]), self.py(self.g.mark.peek()[1]), 11.); }
        let ax: f32 = self.px(a.m.x());
        let ay: f32 = self.py(a.m.z());
        for o in (0..=1).rev() {
            for i in (0..=4).rev() {
                let q: f32 = i as f32 * 5.;
                let z: f32 = 13. - i as f32 * 2.4 + (o * 3) as f32;
                u.rect(ax + self.g.player.peek().yaw.get().sin() as f32 * q - z / 2., ay - self.g.player.peek().yaw.get().cos() as f32 * q - z / 2., z, z,
                    z / 2., if o == 1 { 0xc0000000_u32 as i32 } else { 0xffffffff_u32 as i32 });
            }
        }
        u.no_clip();
        if pick {
            if !near.is_null() {
                self.sel.set(near.m.clone());
                self.own.set(near.own);
            } else {
                self.sel.set(Ref::NULL);
                self.g.mark.set(if !self.g.mark.peek().is_null() && hypot((self.px(self.g.mark.peek()[0]) - self.m.mx.get()) as f64,
                    (self.py(self.g.mark.peek()[1]) - self.m.my.get()) as f64) < 14. { Arr::NULL } else { arr![wx, wz] });
            }
            self.g.sound.ui(&s!("click"), 0.5, 1.2);
        }
        if in_ && self.m.right.get() { self.mark(wx, wz, eye); }
        self.side(&u, sx, self.y.get(), wx, wz, in_, eye);
    }
    /// Sets a mark of the hero's own at a place on the map.
    pub fn mark(&self, wx: f64, wz: f64, eye: f64) {
        let f: f64 = if self.caves.get() { self.g.caverns.known(wx, wz, eye) } else { -1. };
        if self.caves.get() && f < 0. {
            self.g.toast(&s!("There is no known floor there"));
            return;
        }
        if !self.caves.get() && !self.g.creative.get() && !self.g.known.contains(&Atlas::cell(wx, wz)) {
            self.g.toast(&s!("You can only mark places you have seen. Set a goal and go there first"));
            return;
        }
        let h: f64 = if self.caves.get() { f } else {
            rt::names::max(self.g.world.peek().main.column(wx, wz, &gen_::Col::new()).h.get(), Blocks::SEA as f64)
        };
        self.sel.set(self.g.marks.add(&self.g.marks.title(wx, h, wz), wx, h, wz, self.caves.get()));
        self.own.set(true);
        self.m.focus.set(0);
        self.g.goal(&s!("mark"));
    }
    pub fn tomb(&self, u: &Ref<Ui>, X: f32, Y: f32, r: f32) {
        u.panel(X - r * 0.8, Y - r, r * 1.6, r * 2., r * 0.8, 0xffaab4cc_u32 as i32, 0xff20263a_u32 as i32, 2.);
        u.rect(X - r * 0.8, Y + r * 0.2, r * 1.6, r * 0.8, 2., 0xffaab4cc_u32 as i32);
        u.rect(X - 1.2, Y - r * 0.6, 2.4, r, 1., 0xff39415a_u32 as i32);
        u.rect(X - r * 0.35, Y - r * 0.3, r * 0.7, 2.4, 1., 0xff39415a_u32 as i32);
    }
    pub fn dot(&self, u: &Ref<Ui>, wx: f64, wz: f64, c: i32, r: f32) {
        let X: f32 = self.px(wx);
        let Y: f32 = self.py(wz);
        u.panel(X - r, Y - r, r * 2., r * 2., 4., c, 0xff20180e_u32 as i32, 2.);
    }
    pub fn tag(&self, u: &Ref<Ui>, t: &Str, wx: f64, wz: f64, c: i32, max: f64) {
        let X: f32 = self.px(wx);
        let Y: f32 = self.py(wz);
        if self.span.get() < max || hypot((self.m.mx.get() - X) as f64, (self.m.my.get() - Y) as f64) < 12. { u.label(t, X, Y - 12., 15., c, 0.5, 0); }
    }
    /// Draws everything that is known around here, and returns what can be chosen.
    pub fn pins(&self, u: &Ref<Ui>) -> List<Ref<Pin>> {
        let l: List<Ref<Pin>> = List::new();
        let sx: f64 = self.g.player.peek().spawn_x.get();
        let sz: f64 = self.g.player.peek().spawn_z.get();
        if !self.caves.get() {
            for t in self.g.atlas.peek().towns.get().iter() {
                self.dot(u, t.x.get() as f64, t.z.get() as f64, 0xff000000_u32 as i32 | t.state.peek().a.get(), (5 + t.size.get() * 2) as f32);
                self.tag(u, &t.name.get(), t.x.get() as f64, t.z.get() as f64, 0xfffff0c8_u32 as i32, 2600.);
                l.add(Pin::new(&Chart::fixed(t.name.peek(), t.x.get() as f64 + 0.5, 0., t.z.get() as f64 + 0.5, false, 5), false, (6
                    + t.size.get() * 2) as f32));
            }
            for p in self.g.places.known().iter() {
                let X: i32 = p[0].clone().take::<i32>();
                let Z: i32 = p[1].clone().take::<i32>();
                let t: place::Type = p[2].clone().take::<place::Type>();
                let bad: bool = t == place::Type::FALLEN && !p[4].clone().take::<bool>();
                let den: bool = !t.lord.get().is_null();
                let r: f32 = (if t.castle() { 9 } else { 6 }) as f32;
                self.dot(u, X as f64, Z as f64, if t == place::Type::DEEPWELL { 0xff5ab8e8_u32 as i32 } else if den { if p[4].clone().take::<bool>() { 0xff8f9aa0_u32 as i32 } else { 0xffe06a5a_u32 as i32 } } else if bad { 0xff8a5a78_u32 as i32 } else if t.castle() { 0xffc8d0e0_u32 as i32 } else { 0xffb8a07a_u32 as i32 }, r);
                if t.castle() {
                    for i in -1..=1 {
                        u.rect(self.px(X as f64) + (i * 5) as f32 - 1.5, self.py(Z as f64) - r - 3., 3., 5., 1.,
                            if bad { 0xff8a5a78_u32 as i32 } else { 0xffc8d0e0_u32 as i32 });
                    }
                }
                self.tag(u, &p[3].clone().take::<Str>(), X as f64, Z as f64, 0xffe8e0d0_u32 as i32, 1500.);
                l.add(Pin::new(&Chart::fixed(&p[3].clone().take::<Str>(), X as f64 + 0.5, 0., Z as f64 + 0.5, false, 5), false, r));
            }
            for p in self.g.places.ruins().iter() {
                let X: i32 = p[0].clone().take::<i32>();
                let Z: i32 = p[1].clone().take::<i32>();
                self.dot(u, X as f64, Z as f64, 0xff9a927c_u32 as i32, 7.);
                self.tag(u, &p[3].clone().take::<Str>(), X as f64, Z as f64, 0xffd8d0b8_u32 as i32, 1800.);
                l.add(Pin::new(&Chart::fixed(&p[3].clone().take::<Str>(), X as f64 + 0.5, 0., Z as f64 + 0.5, false, 5), false, 7.));
            }
            for p in self.g.heights.known().iter() {
                let X: i32 = (p[0].clone().number() as i32);
                let Z: i32 = (p[1].clone().number() as i32);
                let X0: f32 = self.px(X as f64);
                let Y0: f32 = self.py(Z as f64);
                for i in 0..7 {
                    u.rect(X0 - 1. - i as f32 * 1.1, Y0 - 7. + (i * 2) as f32, 2. + i as f32 * 2.2, 2.2, 0.,
                        if i < 2 { 0xffffffff_u32 as i32 } else { 0xff9ab0c8_u32 as i32 });
                }
                self.tag(u, &cat!(&p[3].clone()), X as f64, Z as f64, 0xffd8e8f8_u32 as i32, 1800.);
                l.add(Pin::new(&Chart::fixed(&cat!(&p[3].clone()), X as f64 + 0.5, 0., Z as f64 + 0.5, false, 5), false, 7.));
            }
            for b in self.g.boats.look() { self.dot(u, b.x.get(), b.z.get(), 0xffc89060_u32 as i32, 6.); }
            for q in self.g.quests.open.look() {
                let to: Arr<f64> = self.g.quests.to(q);
                if !to.is_null() {
                    self.dot(u, to[0], to[1], 0xffffc845_u32 as i32, (if *q == self.g.quests.tracked.get() { 8 } else { 6 }) as f32);
                }
            }
        }
        for d in self.g.delve.known().iter() {
            self.dot(u, d.x.get() as f64, d.z.get() as f64, if d.is(Delve::WON | Delve::PEACE | Delve::SOLVED) { 0xff8a9a8a_u32 as i32 } else { 0xffb8505a_u32 as i32 }, 6.);
            self.tag(u, &d.name.get(), d.x.get() as f64, d.z.get() as f64, 0xfff0c8b8_u32 as i32, 1600.);
            l.add(Pin::new(&Chart::fixed(d.name.peek(), d.x.get() as f64 + 0.5, 0., d.z.get() as f64 + 0.5, false, 3), false, 6.));
        }
        self.dot(u, sx, sz, 0xff5a8ae0_u32 as i32, 8.);
        l.add(Pin::new(&Chart::fixed(&s!("Home"), sx, self.g.player.peek().spawn_y.get(), sz, true, 1), false, 8.));
        for q in self.g.marks.own.look() {
            if !self.caves.get() || (q.y.get() - self.g.player.peek().a.m.y() - self.down.get()).abs() < 60. || self.span.get() > 200. { l.add(Pin::new(q,
                true, 8.)); }
        }
        for q in self.g.marks.graves.look() { l.add(Pin::new(q.up_to::<marks::Mark>(), true, 11.)); }
        l
    }
    pub fn names(&self, u: &Ref<Ui>) {
        let A: Ref<Atlas> = self.g.atlas.get();
        let taken: List<Arr<f32>> = List::new();
        'l1: for l in A.labels.get().iter() {
            let sea: bool = l.text.peek().contains(&s!("Sea")) || l.text.peek().contains(&s!("Ocean"));
            let lx: f32 = self.px(l.x.get());
            let ly: f32 = self.py(l.z.get());
            let half: f32 = if l.region.get() { l.text.peek().len() as f32 * 9.5 } else { l.text.peek().len() as f32 * 5. };
            if (lx - half < self.x.get() || lx + half > self.x.get() + self.s.get() || ly < self.y.get() + 20. || ly > self.y.get() + self.s.get() - 12.)
                && l.region.get() { continue; }
            for q in taken.look() {
                if (q[0] - lx).abs() < q[2] + half && (q[1] - ly).abs() < (if l.region.get() { 44 } else { 20 }) as f32 { continue 'l1; }
            }
            taken.add(arr![lx, ly, half]);
            if l.region.get() {
                u.alpha.set(0.62);
                u.label(&Str::join_arr(&s!(" "), &l.text.peek().to_upper_case().split(&s!(""))), lx, ly + (if sea { 0 } else { -26 }) as f32, 21.,
                    if sea { 0xffa8d4e8_u32 as i32 } else { 0xffffe8b0_u32 as i32 }, 0.5, 1);
                u.alpha.set(1.);
            } else {
                u.label(&l.text.get(), lx, ly + 6., rt::names::max(15., min(30., 13.
                    + 30. * (l.weight.get() * A.span.get() * A.span.get() / (self.span.get() * self.span.get())).sqrt())) as f32, Hud::CREAM, 0.5, 1);
            }
        }
    }
    // ------------------------------------------------------------ the right side
    pub fn side(&self, u: &Ref<Ui>, sx: f32, y0: f32, wx: f64, wz: f64, in_: bool, eye: f64) {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        let bw: f32 = 158.;
        let mut ty: f32 = y0;
        if self.tab(&s!("Land"), sx, ty, bw, !self.caves.get()) { self.layer(false); }
        if self.tab(&s!("Caves"), sx + bw + 8., ty, bw, self.caves.get()) { self.layer(true); }
        ty += 72.;
        let qx: f64 = if in_ { wx } else { a.m.x() };
        let qz: f64 = if in_ { wz } else { a.m.z() };
        let c: Ref<gen_::Col> = self.col.clone();
        self.g.world.peek().main.land(qx, qz, &c);
        let dry: bool = c.h.get() >= Blocks::SEA as f64;
        let seen: bool = self.g.creative.get() || self.g.known.contains(&Atlas::cell(qx, qz));
        if self.caves.get() {
            let f: f64 = self.g.caverns.known(qx, qz, eye);
            u.text(&(if in_ { s!("Here lies") } else { s!("You are") }), sx, ty, 16., Hud::DIM, 0., 0);
            ty += 28.;
            u.text(&(if f < 0. { s!("Solid rock, or nobody knows") } else { cat!(rt::names::max(0., c.h.get() - f) as i32, " m below the grass") }), sx, ty,
                22., Hud::CREAM, 0., 1);
            ty += 26.;
            u.text(&cat!("Seen from ", rt::names::max(0., c.h.get() - eye) as i32, " m down.  ", self.g.caverns.size(), " m² explored"), sx, ty, 16.,
                Hud::GOLD, 0., 0);
            ty += 22.;
            if self.m.button(&s!("Higher"), sx, ty, bw, 38., self.down.get() < 200.) { self.down.add(14.); }
            if self.m.button(&s!("Lower"), sx + bw + 8., ty, bw, 38., eye > 8.) { self.down.sub(14.); }
            ty += 46.;
        } else {
            let st: Ref<planet::State> = if dry { self.g.world.peek().shared.planet.state(qx, qz, &Arr::NULL) } else { Ref::NULL };
            if !st.is_null() {
                u.panel(sx, ty - 20., 12., 24., 3., 0xff000000_u32 as i32 | st.a.get(), 0, 0.);
                u.panel(sx + 12., ty - 20., 12., 24., 3., 0xff000000_u32 as i32 | st.b.get(), 0, 0.);
            }
            u.text(&(if !st.is_null() { st.full() } else { s!("Open water") }), sx + (if !st.is_null() { 34 } else { 0 }) as f32, ty, 22., Hud::CREAM, 0., 1);
            ty += 26.;
            u.text(&self.g.world.peek().shared.planet.region(qx, qz, (if dry { 1 } else { -1 }) as f64), sx, ty, 16., 0xffa8d4e8_u32 as i32, 0., 0);
            ty += 23.;
            u.text(&cat!(if !dry { cat!("Sea, ", (Blocks::SEA as f64 - c.h.get()) as i32, " m deep") } else if seen {
                cat!(if c.mm.get() > 0.45 { Gen::st().BIOMES[9].clone() } else { Gen::st().BIOMES[c.bio.get()].clone() }, ", ",
                    (c.h.get() - Blocks::SEA as f64) as i32, " m high")
            } else { s!("Not explored yet") }, if in_ { cat!(", ", Hud::far(hypot(qx - a.m.x(), qz - a.m.z())), " away") } else { s!("") }), sx, ty, 16.,
                if seen || !dry { Hud::CREAM } else { Hud::DIM }, 0., 0);
            ty += 47.;
        }
        let lo: f64 = (if self.caves.get() { 24 } else { 300 }) as f64;
        let hi: f64 = (if self.caves.get() { 600 } else { 24000 }) as f64;
        if self.m.button(&s!("Zoom in"), sx, ty, bw, 38., self.span.get() > lo * 1.05) { self.span.set(rt::names::max(lo, self.span.get() / 1.7)); }
        if self.m.button(&s!("Zoom out"), sx + bw + 8., ty, bw, 38., self.span.get() < hi * 0.95) { self.span.set(min(hi, self.span.get() * 1.7)); }
        ty += 46.;
        if self.m.button(&s!("Find me"), sx, ty, bw, 38., true) {
            self.cx.set(a.m.x());
            self.cz.set(a.m.z());
            self.down.set(0.);
        }
        if self.m.button(&s!("Clear goal"), sx + bw + 8., ty, bw, 38., !self.g.mark.peek().is_null()) { self.g.mark.set(Arr::NULL); }
        ty += 60.;
        if !self.sel.peek().is_null() { ty = self.chosen(u, sx, ty, bw); } else {
            if !self.g.mark.peek().is_null() && !self.caves.get() {
                u.text(&cat!("Your goal, ", Hud::far(hypot(self.g.mark.peek()[0] - a.m.x(), self.g.mark.peek()[1] - a.m.z())), " away"), sx, ty, 17.,
                    0xffffb070_u32 as i32, 0., 0);
                ty += 12.;
                if self.m.button(&s!("Keep it as a mark"), sx, ty, bw * 2. + 8., 40., true) { self.mark(self.g.mark.peek()[0], self.g.mark.peek()[1], eye); }
                ty += 62.;
            } else {
                if self.m.button(&s!("Mark where I stand"), sx, ty, bw * 2. + 8., 40., true) {
                    self.sel.set(self.g.marks.here());
                    self.own.set(true);
                }
                ty += 62.;
            }
        }
        self.list(u, sx, ty, y0 + self.s.get() - 150.);
        let ly: f32 = y0 + self.s.get() - 122.;
        u.wrap(&(if self.caves.get() {
            s!("Right click marks a place. Blue is water, orange is lava, green is daylight. Bright floors lie higher, dark ones lower.")
        } else {
            s!("Click sets a goal, right click marks a place, drag moves the map, the wheel zooms. Faded land is not explored yet.")
        }), sx, ly, 326., 15., Hud::DIM, 0);
        let mut u0: f64 = (if self.caves.get() { 5 } else { 100 }) as f64;
        {
            let mut i: i32 = 0;
            while u0 * self.k.get() < 80. {
                u0 *= if i % 3 == 1 { 2.5 } else { 2. };
                i += 1;
            }
        }
        u.rect(sx, y0 + self.s.get() - 10., (u0 * self.k.get()) as f32, 4., 2., Hud::CREAM);
        u.text(&(if self.caves.get() && u0 < 1000. { cat!(u0 as i32, " m") } else { Hud::far(u0) }), sx, y0 + self.s.get() - 18., 15., Hud::CREAM, 0., 0);
    }
    pub fn tab(&self, t: &Str, x: f32, y: f32, w: f32, on: bool) -> bool {
        let u: Ref<Ui> = self.m.ui();
        if on { u.panel(x - 2., y - 2., w + 4., 46., 14., 0x604fd0e0, Hud::TEAL, 2.); }
        self.m.button(t, x, y, w, 42., true)
    }
    /// The chosen place: name, colour, travel, goal and removal.
    pub fn chosen(&self, u: &Ref<Ui>, sx: f32, mut ty: f32, bw: f32) -> f32 {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        let mine: bool = self.own.get() && !self.sel.peek().is_a::<marks::Grave>();
        u.rect(sx - 8., ty - 26., 342., (if mine { 232 } else { 142 }) as f32, 14., 0x40000000);
        if mine {
            self.sel.peek().name.set(self.m.edit(&s!(""), &self.sel.peek().name.get(), 71, sx, ty - 18., bw * 2. + 8., 24));
            ty += 46.;
        } else {
            u.text(&self.sel.peek().name.get(), sx, ty, 22., if self.sel.peek().is_a::<marks::Grave>() { 0xffd4dcff_u32 as i32 } else { Hud::CREAM }, 0., 1);
            ty += 22.;
        }
        let mut q: Ref<marks::Grave> = Default::default();
        u.text(&(if self.sel.peek().bind_to(&mut q) {
            cat!(q.how.get(), " on day ", q.day.get(), ", ", Hud::far(hypot(self.sel.peek().x.get() - a.m.x(), self.sel.peek().z.get() - a.m.z())))
        } else {
            cat!(Hud::far(hypot(self.sel.peek().x.get() - a.m.x(), self.sel.peek().z.get() - a.m.z())), " from you")
        }), sx, ty, 16., Hud::DIM, 0., 0);
        ty += 14.;
        let no: Str = if self.g.creative.get() || self.own.get() || self.sel.peek().name.peek().equals(&s!("Home"))
            || self.g.known.contains(&Atlas::cell(self.sel.peek().x.get(), self.sel.peek().z.get())) { Str::NULL } else { s!("You have not been there yet") };
        if self.m.button(&(if no.is_null() { s!("Travel there") } else { no.clone() }), sx, ty, bw * 2. + 8., 42., no.is_null()) {
            let to: Ref<marks::Mark> = self.sel.get();
            let held: Str = self.g.marks.held();
            if !held.is_null() { self.g.toast(&held); } else {
                self.m.close();
                self.g.marks.go(&(if self.own.get() || to.exact.get() { to.clone() } else { self.arrival(&to) }));
            }
            return ty;
        }
        ty += 50.;
        if self.m.button(&s!("Set as goal"), sx, ty, bw, 38., true) { self.g.mark.set(arr![self.sel.peek().x.get(), self.sel.peek().z.get()]); }
        if mine {
            if self.m.button(&s!("Remove"), sx + bw + 8., ty, bw, 38., true) {
                self.g.marks.own.remove(&self.sel.get());
                self.sel.set(Ref::NULL);
                return ty + 74.;
            }
            ty += 48.;
            for i in 0..Marks::st().COLORS.len() {
                let X: f32 = sx + (i * 55) as f32;
                if i == self.sel.peek().color.get() { u.panel(X - 3., ty - 3., 50., 34., 12., 0, 0xffffffff_u32 as i32, 2.5); }
                u.panel(X, ty, 44., 28., 9., Marks::st().COLORS[i], 0, 0.);
                if self.m.pressed(&cat!("Colour ", Marks::st().SHADES[i].clone()), X, ty, 44., 28.) { self.sel.peek().color.set(i); }
            }
            ty += 62.;
        } else {
            if self.m.button(&s!("Close"), sx + bw + 8., ty, bw, 38., true) { self.sel.set(Ref::NULL); }
            ty += 74.;
        }
        ty
    }
    /// A good place to stand in a village, or in front of a building.
    pub fn arrival(&self, to: &Ref<marks::Mark>) -> Ref<marks::Mark> {
        let t: Ref<Town> = self.g.world.peek().main.town_at(to.x.get(), to.z.get(), 0.);
        if !t.is_null() && !t.spots.is_empty() {
            let q: Arr<f64> = t.spots.get_first();
            return Chart::fixed(&to.name.get(), q[0], if q.len() > 2 { q[1] } else { 0. }, q[q.len() - 1], q.len() > 2, 5);
        }
        for p in self.g.world.peek().main.wells_near(to.x.get(), to.z.get(), 8.).iter() {
            if hypot(p.site.x.get() as f64 - to.x.get(), p.site.z.get() as f64 - to.z.get()) < 4. {
                return Chart::fixed(&to.name.get(), p.gate.peek()[0] as f64 + 0.5, p.gate.peek()[1] as f64 + 0.1, p.gate.peek()[2] as f64 + 0.5, true, 5);
            }
        }
        for p in self.g.world.peek().main.standing(to.x.get(), to.z.get(), 8.).iter() {
            if hypot(p.site.x.get() as f64 - to.x.get(), p.site.z.get() as f64 - to.z.get()) < 4. {
                let mut fx: i32 = 0;
                let mut fz: i32 = 1;
                {
                    let mut i: i32 = 0;
                    while i < p.site.turns.get() {
                        let n: i32 = -fz;
                        fz = fx;
                        fx = n;
                        i += 1;
                    }
                }
                let r: f64 = (p.site.type_.get().reach.get() + 5) as f64;
                return Chart::fixed(&to.name.get(), to.x.get() + fx as f64 * r, 0., to.z.get() + fz as f64 * r, false, 5);
            }
        }
        to.clone()
    }
    pub fn list(&self, u: &Ref<Ui>, sx: f32, mut ty: f32, end: f32) {
        let l: List<Ref<marks::Mark>> = List::copy_all(self.g.marks.graves.up_to::<marks::Mark>());
        l.add_all(&self.g.marks.own);
        u.text(&(if l.is_empty() { s!("No marks yet. Press [mark] anywhere to set one") } else { s!("Your marks") }), sx, ty, 17., Hud::DIM, 0., 0);
        ty += 12.;
        let fit: i32 = rt::names::max(1, ((end - ty) / 34.) as i32);
        if self.m.over(sx, ty, 326., (fit * 34) as f32) && self.g.win.wheel.get() != 0. { self.from.sub(signum(self.g.win.wheel.get()) as i32); }
        self.from.set(rt::names::max(0, min(self.from.get(), l.size() - fit)));
        {
            let mut i: i32 = self.from.get();
            while i < l.size() && i < self.from.get() + fit {
                let q: Ref<marks::Mark> = l.get(i);
                let o: bool = self.m.over(sx, ty, 326., 30.);
                u.panel(sx, ty, 326., 30., 9., if q == self.sel.get() { 0xf0305058_u32 as i32 } else if o { 0xd0283840_u32 as i32 } else { 0x9018222a_u32 as i32 }, if q == self.sel.get() { Hud::TEAL } else { 0 }, if q == self.sel.get() { 1.6 } else { 0. });
                u.rect(sx + 9., ty + 9., 12., 12., 6., q.argb());
                u.text(&q.name.get(), sx + 30., ty + 21., 17., Hud::CREAM, 0., 0);
                u.text(&Hud::far(hypot(q.x.get() - self.g.player.peek().a.m.x(), q.z.get() - self.g.player.peek().a.m.z())), sx + 316., ty + 21., 15.,
                    Hud::DIM, 1., 0);
                if self.m.pressed(&cat!("Mark ", q.name.get()), sx, ty, 326., 30.) {
                    self.sel.set(q.clone());
                    self.own.set(true);
                    self.cx.set(q.x.get());
                    self.cz.set(q.z.get());
                    if q.exact.get() && self.caves.get() { self.down.set(q.y.get() - self.g.player.peek().a.m.y()); }
                }
                ty += 34.;
                i += 1;
            }
        }
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Pin {
    pub m: Ref<marks::Mark>,
    pub own: bool,
    pub r: f32,
}
impl rt::Obj for Pin {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 161, name: "hp.Chart$Pin", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.m, to); }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.m, &o.m) && rt::Key::same(&self.own, &o.own) && rt::Key::same(&self.r, &o.r))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.m)), rt::Key::hash(&self.own)), rt::Key::hash(&self.r)))
    }
}
#[allow(dead_code)]
impl Pin {
    pub fn new(m: &Ref<marks::Mark>, own: bool, r: f32) -> Ref<Pin> { Ref::new(Pin { m: m.clone(), own, r }) }
}

