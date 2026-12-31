#[allow(unused_imports)]
use crate::prelude::*;

/// Quick building. Two clicks span a floor, a wall, a whole room or a roof; blueprints stand up with one click. Everything is shown as a
/// see-through preview first, foundations reach down to the ground by themselves, and every step can be undone.
#[derive(Default)]
#[repr(C)]
pub struct Build {
    pub g: Fin<Ref<Game>>,
    pub on: Var<bool>,
    pub mode: Var<i32>,
    pub shape: Var<i32>,
    pub height: Var<i32>,
    pub turn: Var<i32>,
    pub plan: Var<i32>,
    pub mat: Var<i32>,
    pub info: Var<Str>,
    pub enough: Var<bool>,
    pub start: Var<Arr<i32>>,
    pub cursor: Var<Arr<i32>>,
    pub hit: Var<Ref<space::Ray>>,
    pub dir: Var<i32>,
    pub wide: Var<bool>,
    pub cells: Var<List<Arr<i32>>>,
    pub faces: Fin<List<Arr<Arr<f64>>>>,
    pub shown: Var<Str>,
    pub queue: Fin<Deque<Arr<i32>>>,
    pub batch: Var<i32>,
    pub tick: Var<f64>,
    pub current: Var<Ref<Undo>>,
    pub total: Var<i32>,
    pub undo: Fin<Deque<Ref<Undo>>>,
    pub hold: Var<f64>,
    pub foot: Fin<Set<i64>>,
    pub base: Var<i32>,
    pub sunk: Var<bool>,
}
impl rt::Obj for Build {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 151, name: "hp.Build", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.start, to);
        rt::cycles::see(&self.cursor, to);
        rt::cycles::see(&self.hit, to);
        rt::cycles::see(&self.cells, to);
        rt::cycles::see(&self.faces, to);
        rt::cycles::see(&self.queue, to);
        rt::cycles::see(&self.current, to);
        rt::cycles::see(&self.undo, to);
        rt::cycles::see(&self.foot, to);
    }
}
/// What all of `Build` share.
#[derive(Default)]
pub struct BuildStatics {
    pub MODES: Fin<Arr<Str>>,
    pub SHAPES: Fin<Arr<Str>>,
    pub CUBE: Fin<Arr<Arr<f32>>>,
}
static BUILD_STATICS: rt::shared::Statics<BuildStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Build {
    pub const BLOCK: i32 = 0;
    pub const LINE: i32 = 1;
    pub const FLOOR: i32 = 2;
    pub const WALL: i32 = 3;
    pub const ROOM: i32 = 4;
    pub const ROOF: i32 = 5;
    pub const PLAN: i32 = 6;
    pub const REMOVE: i32 = 7;
    #[inline]
    pub fn st() -> &'static BuildStatics { BUILD_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BuildStatics) {
        Fin::init(&st.MODES, arr![s!("Block"), s!("Line"), s!("Floor"), s!("Wall"), s!("Room"), s!("Roof"), s!("Blueprint"), s!("Remove")]);
        Fin::init(&st.SHAPES, Shapes::st().NAMES.clone());
        Fin::init(&st.CUBE, arr![arr![0., 0., 0., 1., 1., 1.]]);
    }
    pub fn new(g: &Ref<Game>) -> Ref<Build> {
        let it = Ref::<Build>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        self.mode.set(Build::ROOM);
        self.height.set(4);
        self.mat.set(Blocks::P_OAK);
        self.info.set(s!(""));
        self.enough.set(true);
        self.dir.set(3);
        self.cells.set(List::new());
        Fin::init(&self.faces, List::new());
        self.shown.set(s!(""));
        Fin::init(&self.queue, Deque::new());
        Fin::init(&self.undo, Deque::new());
        Fin::init(&self.foot, Set::new());
        Fin::init(&self.g, g.clone());
    }
    /// The voxel for a material in a shape. dir is where the builder looks: 0 +x, 1 -x, 2 +z, 3 -z. top puts slabs and stairs upside down.
    pub fn voxel(id: i32, shape: i32, dir: i32, top: bool) -> i32 {
        Build::voxel_7(id, shape, dir, arr![1.6, -1.6, 3.1, 0.1][dir], top, &Arr::NULL, &Arr::NULL)
    }
    /// The same with the exact place of a click, see Shapes.form.
    pub fn voxel_7(id: i32, shape: i32, dir: i32, yaw: f64, top: bool, p: &Arr<f64>, n: &Arr<f64>) -> i32 {
        if id >= Blocks::LIB0 {
            return Blocks::form(id, if shape == 1 || shape == 2 || shape == 5 { Shapes::form(shape, dir, yaw, false, p, n) } else { Blocks::S_CUBE });
        }
        let k: i32 = Blocks::st().KIND[id] as i32;
        if Props::is(id) { return Props::at(id, dir); }
        if k == Blocks::K_PLANT as i32 || k == Blocks::K_FIX as i32 || id == Blocks::BENCH || id == Blocks::FURNACE || id == Blocks::CHEST
            || id == Blocks::BED { return id; }
        if shape == 7 && id < 30 { return id; }
        id | Shapes::form(shape, dir, yaw, top, p, n) << 8 | (if id < 30 { Blocks::PLACED } else { 0 })
    }
    /// What a click makes of the chosen shape in cell x, y, z.
    pub fn clicked(id: i32, shape: i32, yaw: f64, r: &Ref<space::Ray>, x: i32, y: i32, z: i32) -> i32 {
        let dir: i32 = if yaw.sin().abs() > yaw.cos().abs() { if yaw.sin() > 0. { 0 } else { 1 } } else if yaw.cos() > 0. { 3 } else { 2 };
        let p: Arr<f64> = arr![r.px.get() - x as f64, r.py.get() - y as f64, r.pz.get() - z as f64];
        for i in 0..3 { p.set(i, max(0., min(1., p[i]))); }
        let flat: bool = r.smooth.get() || Blocks::st().KIND[r.v.get() & 255] as i32 == Blocks::K_PLANT as i32;
        Build::voxel_7(id, shape, dir, yaw, !flat && (r.ny.get() < 0 || r.ny.get() == 0 && r.py.get() - r.py.get().floor() > 0.5), &p, &(if flat { arr![0., 1.,
            0.] } else { arr![r.nx.get() as f64, r.ny.get() as f64, r.nz.get() as f64] }))
    }
    pub fn building(id: i32) -> bool {
        id > 0 && Blocks::block(id) && !Items::st().DEF[id].is_null() && (Blocks::st().KIND[id] as i32 == Blocks::K_CUBE as i32
            || Blocks::st().KIND[id] as i32 == Blocks::K_SMOOTH as i32) && id != Blocks::BENCH && id != Blocks::FURNACE && id != Blocks::CHEST
            && id != Blocks::BED
    }
    /// Building materials the player has (all of them in creative mode).
    pub fn materials(&self) -> List<i32> {
        let l: List<i32> = List::new();
        if self.g.creative.get() {
            for i in Blocks::P_OAK..=Blocks::COBBLE {
                if Build::building(i) { l.add(i); }
            }
            for i in 1..30 {
                if Build::building(i) { l.add(i); }
            }
            for i in Blocks::LIB0..Blocks::IDS {
                if Build::building(i) { l.add(i); }
            }
        } else {
            for s in self.g.player.peek().bag.s.slice() {
                if !s.is_null() && s.tool.peek().is_null() && Build::building(s.id.get()) && !l.contains(&s.id.get()) { l.add(s.id.get()); }
            }
        }
        l
    }
    pub fn toggle(&self) {
        self.on.set(!self.on.get());
        self.start.set(Arr::NULL);
        if self.on.get() {
            let h: Ref<items::Stack> = self.g.player.peek().held();
            if !h.is_null() && Build::building(h.id.get()) { self.mat.set(h.id.get()); } else {
                let l: List<i32> = self.materials();
                if !l.is_empty() && !l.contains(&self.mat.get()) { self.mat.set(l.get(0)); }
            }
            self.g.goal(&s!("build"));
        }
        self.g.sound.ui(&s!("open"), 0.5, if self.on.get() { 1. } else { 0.8 });
        self.shown.set(s!(""));
    }
    pub fn next(&self, d: i32) {
        let l: List<i32> = self.materials();
        if l.is_empty() { return; }
        self.mat.set(l.get(floor_mod(l.index_of(&self.mat.get()) + d, l.size())));
        self.shown.set(s!(""));
    }
    pub fn control(&self, dt: f64, active: bool) {
        self.place(dt);
        if !self.on.get() { return; }
        let w: Ref<Window> = self.g.win.clone();
        let p: Ref<Player> = self.g.player.get();
        if active {
            for i in 0..Build::st().MODES.len() {
                if Key::slot(i).hit(&w) {
                    self.mode.set(i);
                    self.start.set(Arr::NULL);
                    self.g.sound.ui(&s!("click"), 0.4, 1.);
                }
            }
            let wh: i32 = signum(Key::turn(&w)) as i32;
            if wh != 0 {
                if Key::EXTRA.held(&w) { self.next(-wh); } else if self.mode.get() == Build::PLAN { self.plan.set(floor_mod(self.plan.get() - wh,
                    Blueprint::st().ALL.len())); } else if self.mode.get() == Build::WALL || self.mode.get() == Build::ROOM { self.height.set(max(1, min(24,
                    self.height.get() + wh))); } else { self.next(-wh); }
                self.g.sound.ui(&s!("click"), 0.25, 1.2);
            }
            if Key::SHAPE.hit(&w) {
                if self.mode.get() == Build::PLAN || self.mode.get() == Build::ROOF {
                    self.turn.set(self.turn.get() + 1 & 3);
                    self.wide.set(!self.wide.get());
                    self.g.sound.ui(&s!("click"), 0.4, 1.1);
                } else if self.mode.get() < Build::ROOM {
                    self.g.menu.chooser.open();
                    return;
                }
            }
            if Key::UNDO.hit(&w) { self.undo(); }
            if (Key::LOCK.hit(&w) || Key::PICK.hit(&w)) && !self.hit.peek().is_null() {
                let id: i32 = Blocks::what(self.hit.peek().v.get());
                if Build::building(id) { self.mat.set(id); }
            }
        }
        self.aim();
        self.plan();
        if !active { return; }
        if Key::USE.hit(&w) {
            if !self.start.peek().is_null() { self.start.set(Arr::NULL); } else if !self.hit.peek().is_null() {
                let id: i32 = self.hit.peek().v.get() & 255;
                if Blocks::st().KIND[id] as i32 == Blocks::K_CUBE as i32 || self.hit.peek().v.get() & Blocks::PLACED != 0
                    || Blocks::st().KIND[id] as i32 == Blocks::K_FIX as i32 {
                    self.take(&List::of([arr![self.hit.peek().x.get(), self.hit.peek().y.get(), self.hit.peek().z.get()]]));
                }
            }
        }
        if Key::ATTACK.hit(&w) && !self.cursor.peek().is_null() {
            let two: bool = self.mode.get() != Build::BLOCK && self.mode.get() != Build::PLAN;
            if two && self.start.peek().is_null() {
                self.start.set(self.cursor.peek().copy());
                self.g.sound.ui(&s!("click"), 0.5, 0.9);
            } else { self.commit(); }
        } else if self.mode.get() == Build::BLOCK && Key::ATTACK.held(&w) && !self.cursor.peek().is_null() && self.hold.put(self.hold.get() + dt) > 0.16 {
            self.hold.set(0.);
            self.commit();
        }
        if !Key::ATTACK.held(&w) { self.hold.set(-0.15); }
    }
    /// Finds the cell under the crosshair. Once the first corner is set, the second one stays on the same level.
    pub fn aim(&self) {
        let c: Ref<Camera> = self.g.cam.clone();
        let fx: f64 = c.fx();
        let fy: f64 = c.fy();
        let fz: f64 = c.fz();
        let s: f64 = (if self.g.player.peek().first.get() { 0 } else { 3 }) as f64;
        let yaw: f64 = self.g.player.peek().yaw.get();
        self.dir.set(if yaw.sin().abs() > yaw.cos().abs() { if yaw.sin() > 0. { 0 } else { 1 } } else if yaw.cos() > 0. { 3 } else { 2 });
        self.hit.set(self.g.space.peek().ray(c.x.get() + fx * s, c.y.get() + fy * s, c.z.get() + fz * s, fx, fy, fz, 60., true));
        self.cursor.set(Arr::NULL);
        if !self.start.peek().is_null() && self.mode.get() != Build::BLOCK && self.mode.get() != Build::PLAN {
            let py: f64 = self.start.peek()[1] as f64 + (if self.mode.get() == Build::REMOVE { 0.5 } else { 0.1 });
            let t: f64 = if fy.abs() < 1e-4 { -1. } else { (py - c.y.get()) / fy };
            if t > 0. && t < 90. {
                self.cursor.set(arr![(c.x.get() + fx * t).floor() as i32, self.start.peek()[1], (c.z.get() + fz * t).floor() as i32]);
            } else if !self.hit.peek().is_null() {
                self.cursor.set(arr![self.hit.peek().x.get() + self.hit.peek().nx.get(), self.start.peek()[1], self.hit.peek().z.get()
                    + self.hit.peek().nz.get()]);
            }
            if self.mode.get() == Build::REMOVE && !self.hit.peek().is_null() { self.cursor.set(arr![self.hit.peek().x.get(), self.hit.peek().y.get(),
                self.hit.peek().z.get()]); }
            if !self.cursor.peek().is_null() {
                let m: i32 = 40;
                self.cursor.peek().set(0, max(self.start.peek()[0] - m, min(self.start.peek()[0] + m, self.cursor.peek()[0])));
                self.cursor.peek().set(2, max(self.start.peek()[2] - m, min(self.start.peek()[2] + m, self.cursor.peek()[2])));
            }
            return;
        }
        if self.hit.peek().is_null() {
            let t: f64 = 7.;
            self.cursor.set(if self.mode.get() == Build::REMOVE { Arr::NULL } else {
                arr![(c.x.get() + fx * (s + t)).floor() as i32, (c.y.get() + fy * (s + t)).floor() as i32, (c.z.get() + fz * (s + t)).floor() as i32]
            });
            if self.mode.get() == Build::PLAN { self.cursor.set(Arr::NULL); }
            return;
        }
        if self.mode.get() == Build::REMOVE {
            self.cursor.set(arr![self.hit.peek().x.get(), self.hit.peek().y.get(), self.hit.peek().z.get()]);
            return;
        }
        let mut x: i32 = self.hit.peek().x.get() + self.hit.peek().nx.get();
        let mut y: i32 = self.hit.peek().y.get() + self.hit.peek().ny.get();
        let mut z: i32 = self.hit.peek().z.get() + self.hit.peek().nz.get();
        if Blocks::st().KIND[self.hit.peek().v.get() & 255] as i32 == Blocks::K_PLANT as i32 {
            x = self.hit.peek().x.get();
            y = self.hit.peek().y.get();
            z = self.hit.peek().z.get();
        } else if self.hit.peek().smooth.get() {
            let a: i32 = (self.hit.peek().px.get() + self.hit.peek().n.peek()[0] * 0.5).floor() as i32;
            let b: i32 = (self.hit.peek().py.get() + self.hit.peek().n.peek()[1] * 0.5).floor() as i32;
            let d: i32 = (self.hit.peek().pz.get() + self.hit.peek().n.peek()[2] * 0.5).floor() as i32;
            if !Blocks::smooth(self.g.world.peek().get(a, b, d)) {
                x = a;
                y = b;
                z = d;
            }
        }
        self.cursor.set(arr![x, y, z]);
    }
    pub fn plan(&self) {
        if self.cursor.peek().is_null() {
            self.cells.set(List::new());
            self.faces.clear();
            self.info.set(s!(""));
            self.shown.set(s!(""));
            return;
        }
        if self.start.peek().is_null() {
            self.sunk.set(!self.hit.peek().is_null() && (Blocks::smooth(self.hit.peek().v.get())
                || Blocks::st().KIND[self.hit.peek().v.get() & 255] as i32 == Blocks::K_PLANT as i32));
        }
        let one: i32 = if self.mode.get() == Build::BLOCK && !self.hit.peek().is_null() {
            Build::clicked(self.mat.get(), self.shape.get(), self.g.player.peek().yaw.get(), self.hit.peek(), self.cursor.peek()[0], self.cursor.peek()[1],
                self.cursor.peek()[2])
        } else { 0 };
        let key: Str = cat!(one, "/", self.sunk.get(), "/", self.mode.get(), "/", self.shape.get(), "/", self.height.get(), "/", self.turn.get(), "/",
            self.plan.get(), "/", self.mat.get(), "/", self.dir.get(), "/", cat!(&self.start.get()), cat!(&self.cursor.get()), self.wide.get(),
            self.g.player.peek().bag.changes.get(), "/", self.total.get());
        if key.equals(&self.shown.get()) { return; }
        self.shown.set(key.clone());
        let m: Map<i64, Arr<i32>> = Map::linked();
        self.foot.clear();
        self.base.set(-1);
        let a: Arr<i32> = if self.start.peek().is_null() { self.cursor.get() } else { self.start.get() };
        let b: Arr<i32> = self.cursor.get();
        let x0: i32 = min(a[0], b[0]);
        let x1: i32 = max(a[0], b[0]);
        let z0: i32 = min(a[2], b[2]);
        let z1: i32 = max(a[2], b[2]);
        let mut y: i32 = a[1];
        let v: i32 = Build::voxel(self.mat.get(), self.shape.get(), self.dir.get(), false);
        let w: Ref<World> = self.g.world.get();
        match self.mode.get() {
            Build::BLOCK => {
                let f: i32 = if one != 0 { one } else { v };
                self.put(&m, b[0], b[1], b[2], f);
                if self.sunk.get() {
                    self.stand(b[0], b[1], b[2]);
                    self.settle(&m, b[1], v, settle::Reach::BLOCK);
                }
            }
            Build::LINE => {
                let ax: bool = x1 - x0 >= z1 - z0;
                {
                    let mut i: i32 = 0;
                    while i <= (if ax { x1 - x0 } else { z1 - z0 }) {
                        let x: i32 = if ax { x0 + i } else { a[0] };
                        let z: i32 = if ax { a[2] } else { z0 + i };
                        self.stand(x, y, z);
                        self.put(&m, x, y, z, v);
                        i += 1;
                    }
                }
                self.settle(&m, y, self.mat.get() | (if self.mat.get() < 30 { Blocks::PLACED } else { 0 }), settle::Reach::WALL);
            }
            Build::FLOOR => {
                if self.sunk.get() && self.shape.get() == 0 { y -= 1; }
                for z in z0..=z1 {
                    for x in x0..=x1 {
                        self.stand(x, y + 1, z);
                        self.put(&m, x, y, z, v);
                        if self.sunk.get() {
                            for k in 1..5 {
                                if Blocks::smooth(w.get(x, y + k, z)) || Blocks::st().KIND[w.id(x, y + k, z)] as i32 == Blocks::K_PLANT as i32 { self.put(&m,
                                    x, y + k, z, Blocks::AIR); }
                            }
                        }
                    }
                }
                if self.sunk.get() {
                    self.settle(&m, if self.shape.get() == 0 { y + 1 } else { y }, self.mat.get() | (if self.mat.get() < 30 { Blocks::PLACED } else { 0 }),
                        settle::Reach::HOUSE);
                }
            }
            Build::WALL => {
                let ax: bool = x1 - x0 >= z1 - z0;
                let n: i32 = if ax { x1 - x0 } else { z1 - z0 };
                let sv: i32 = if self.shape.get() == 5 || self.shape.get() >= 23 && self.shape.get() <= 25 { Build::voxel(self.mat.get(), self.shape.get(),
                    if ax { 2 } else { 0 }, false) } else { v };
                for i in 0..=n {
                    let x: i32 = if ax { x0 + i } else { a[0] };
                    let z: i32 = if ax { a[2] } else { z0 + i };
                    self.stand(x, y, z);
                    {
                        let mut k: i32 = 0;
                        while k < self.height.get() {
                            self.put(&m, x, y + k, z, sv);
                            k += 1;
                        }
                    }
                }
                self.settle(&m, y, self.mat.get() | (if self.mat.get() < 30 { Blocks::PLACED } else { 0 }), settle::Reach::WALL);
            }
            Build::ROOM => {
                let full: i32 = self.mat.get() | (if self.mat.get() < 30 { Blocks::PLACED } else { 0 });
                let dx: i32 = if self.dir.get() < 2 { if self.dir.get() == 0 { x0 } else { x1 } } else { (x0 + x1) / 2 };
                let dz: i32 = if self.dir.get() < 2 { (z0 + z1) / 2 } else if self.dir.get() == 2 { z0 } else { z1 };
                let big: bool = x1 - x0 >= 2 && z1 - z0 >= 2;
                for z in z0..=z1 {
                    for x in x0..=x1 {
                        let edge: bool = x == x0 || x == x1 || z == z0 || z == z1;
                        self.stand(x, y, z);
                        if edge {
                            {
                                let mut k: i32 = 0;
                                while k < self.height.get() {
                                    if !(big && x == dx && z == dz && k < 2 && self.height.get() > 2) { self.put(&m, x, y + k, z, full); }
                                    k += 1;
                                }
                            }
                        } else {
                            {
                                let mut k: i32 = 0;
                                while k < self.height.get() {
                                    if Blocks::smooth(w.get(x, y + k, z)) || Blocks::st().KIND[w.id(x, y + k,
                                        z)] as i32 == Blocks::K_PLANT as i32 { self.put(&m, x, y + k, z, Blocks::AIR); }
                                    k += 1;
                                }
                            }
                            self.put(&m, x, y - 1, z, full);
                        }
                    }
                }
                self.settle(&m, y, full, settle::Reach::HOUSE);
            }
            Build::ROOF => { self.roof(&m, x0, x1, z0, z1, y); }
            Build::PLAN => {
                let base: i32 = if self.dir.get() == 3 { 0 } else if self.dir.get() == 0 { 1 } else if self.dir.get() == 2 { 2 } else { 3 };
                let bp: Ref<Blueprint> = Blueprint::st().ALL[self.plan.get()].rotated(base + self.turn.get());
                for c in bp.cells.look() { self.put(&m, b[0] + c[0], b[1] + c[1], b[2] + c[2], c[3]); }
                if !bp.name.equals(&s!("Bridge")) {
                    for c in bp.cells.look() {
                        if c[1] <= 0 && c[3] != Blocks::AIR { self.stand(b[0] + c[0], b[1], b[2] + c[2]); }
                    }
                    self.settle(&m, b[1], Blocks::COBBLE, settle::Reach::HOUSE);
                }
            }
            _ => {
                let ya: i32 = min(a[1], b[1]);
                let yb: i32 = max(a[1], b[1]);
                for yy in ya..=yb {
                    for z in z0..=z1 {
                        for x in x0..=x1 {
                            let o: i32 = w.get(x, yy, z);
                            let id: i32 = o & 255;
                            if id == Blocks::AIR || id == Blocks::WATER || id == Blocks::BEDROCK || !self.g.creative.get()
                                && !(Blocks::st().KIND[id] as i32 == Blocks::K_CUBE as i32 || Blocks::st().KIND[id] as i32 == Blocks::K_FIX as i32
                                || Blocks::st().KIND[id] as i32 == Blocks::K_LEAF as i32 || Blocks::st().KIND[id] as i32 == Blocks::K_PLANT as i32
                                || o & Blocks::PLACED != 0) { continue; }
                            m.put_quiet(Game::key(x, yy, z), arr![x, yy, z, Blocks::AIR]);
                        }
                    }
                }
            }
        }
        self.cells.set(List::copy_all(&m.values()));
        self.describe(x1 - x0 + 1, z1 - z0 + 1);
        self.shell(&m);
    }
    /// Adds a cell unless something already built is in the way.
    pub fn put(&self, m: &Map<i64, Arr<i32>>, x: i32, y: i32, z: i32, v: i32) {
        if y < 1 || y >= Blocks::H - 1 { return; }
        let o: i32 = self.g.world.peek().get(x, y, z);
        let id: i32 = o & 255;
        if id == Blocks::BEDROCK || o == v { return; }
        if v == Blocks::AIR && id == Blocks::AIR { return; }
        let k: i32 = Blocks::kind(o);
        if self.mode.get() != Build::PLAN && k != Blocks::K_AIR as i32 && k != Blocks::K_PLANT as i32 && k != Blocks::K_FLUID as i32
            && k != Blocks::K_LEAF as i32 && k != Blocks::K_SMOOTH as i32 { return; }
        m.put_quiet(Game::key(x, y, z), arr![x, y, z, v]);
    }
    /// Notes that the building touches the ground in this column, unless it stands on something already built.
    pub fn stand(&self, x: i32, y: i32, z: i32) {
        let k: i32 = Blocks::kind(self.g.world.peek().get(x, y - 1, z));
        if self.mode.get() == Build::PLAN || k != Blocks::K_CUBE as i32 && k != Blocks::K_FIX as i32 { self.foot.add(Settle::key(x, z)); }
    }
    /// Makes the building meet the landscape: soil is shaped up to the base, foundations fill what is left.
    pub fn settle(&self, m: &Map<i64, Arr<i32>>, y: i32, v: i32, reach: settle::Reach) {
        if self.foot.is_empty() || self.foot.size() > 3000 { return; }
        let w: Ref<World> = self.g.world.get();
        self.base.set(y);
        let around: Map<i64, f64> = Settle::heights(&Fun::of(std::sync::Arc::new(w.clone())), &self.foot, y, reach);
        let upper: bool = !self.start.peek().is_null() && !self.sunk.get() && self.mode.get() != Build::PLAN;
        let limit: i32 = if reach == settle::Reach::BLOCK { 0 } else if upper { 2 } else { 12 };
        for k in self.foot.iter() {
            let x: i32 = (k >> 32) as i32;
            let z: i32 = k as i32;
            let n: i32 = Settle::depth(&Fun::of(std::sync::Arc::new(w.clone())), &self.foot, &around, x, z, y, limit);
            for q in 1..=n {
                if !m.contains_key(&Game::key(x, y - q, z)) { self.put(m, x, y - q, z, v); }
            }
        }
        if Blocks::st().CUBIC.get() && reach != settle::Reach::HOUSE { return; }
        let soil: List<Arr<i32>> = List::new();
        if reach == settle::Reach::BLOCK {
            for k in self.foot.iter() {
                let x: i32 = (k >> 32) as i32;
                let z: i32 = k as i32;
                if !Blocks::smooth(w.get(x, y - 1, z)) && Settle::surface(&Fun::of(std::sync::Arc::new(w.clone())), x, y,
                    z) > y as f64 - 1.25 { Settle::column(&Fun::of(std::sync::Arc::new(w.clone())), x, z, y, y as f64 + Settle::LAP, &soil); }
            }
        }
        for e in around.entries().iter() {
            Settle::column(&Fun::of(std::sync::Arc::new(w.clone())), (e.get_key() >> 32) as i32, (e.get_key() as i32), y, e.get_value(), &soil);
        }
        for c in soil.look() { m.put_if_absent(Game::key(c[0], c[1], c[2]), c.clone()); }
    }
    pub fn roof(&self, m: &Map<i64, Arr<i32>>, x0: i32, x1: i32, z0: i32, z1: i32, y: i32) {
        let ax: bool = (x1 - x0 >= z1 - z0) != self.wide.get();
        let a0: i32 = if ax { x0 } else { z0 };
        let a1: i32 = if ax { x1 } else { z1 };
        let b0: i32 = (if ax { z0 } else { x0 }) - 1;
        let b1: i32 = (if ax { z1 } else { x1 }) + 1;
        let p: i32 = if self.mat.get() < 30 { Blocks::PLACED } else { 0 };
        let lo: i32 = if ax { Blocks::S_SLOPE + 2 } else { Blocks::S_SLOPE };
        let hi: i32 = if ax { Blocks::S_SLOPE + 3 } else { Blocks::S_SLOPE + 1 };
        {
            let mut k: i32 = 0;
            while b0 + k <= b1 - k {
                for a in a0 - 1..=a1 + 1 {
                    let l: i32 = b0 + k;
                    let r: i32 = b1 - k;
                    let yy: i32 = y + k - 1;
                    if l == r { self.at(m, ax, a, yy, l, self.mat.get() | Blocks::S_SLAB << 8 | p); } else {
                        self.at(m, ax, a, yy, l, self.mat.get() | lo << 8 | p);
                        self.at(m, ax, a, yy, r, self.mat.get() | hi << 8 | p);
                        if (a == a0 || a == a1) && k > 0 {
                            for q in l + 1..r { self.at(m, ax, a, yy, q, self.mat.get() | p); }
                        }
                    }
                }
                k += 1;
            }
        }
    }
    pub fn at(&self, m: &Map<i64, Arr<i32>>, ax: bool, a: i32, y: i32, b: i32, v: i32) { self.put(m, if ax { a } else { b }, y, if ax { b } else { a }, v); }
    // ---- cost
    pub fn group(id: i32) -> i32 {
        match id {
            Blocks::GLASS | Blocks::LANTERN | Blocks::TORCH | Blocks::WATER | Blocks::AIR | Blocks::LAMP => { 0 }
            Blocks::P_OAK | Blocks::P_BIRCH | Blocks::P_PINE | Blocks::P_PALM | Blocks::P_CHERRY | Blocks::LOG_OAK | Blocks::LOG_BIRCH | Blocks::LOG_PINE | Blocks::LOG_PALM | Blocks::LOG_CHERRY | Blocks::TIMBER | Blocks::BENCH | Blocks::CHEST | Blocks::BED | Blocks::SHELF | Blocks::DOOR | Blocks::LADDER => { 1 }
            _ => { 2 }
        }
    }
    pub fn stony(id: i32) -> bool {
        id == Blocks::COBBLE || id == Blocks::STONE || id == Blocks::SLATE || id == Blocks::REDROCK || id == Blocks::MOSS || id == Blocks::SKYSTONE
            || id >= Blocks::BR_STONE && id <= Blocks::PLASTER || id >= Blocks::ROOF_RED && id <= Blocks::THATCH
    }
    pub fn cost(&self) -> Arr<i32> {
        let mut w: i32 = 0;
        let mut s: i32 = 0;
        let mut n: i32 = 0;
        for c in self.cells.peek().look() {
            let id: i32 = c[3] & 255;
            if id == Blocks::AIR || c.len() > 4 { continue; }
            if self.mode.get() == Build::PLAN {
                let q: i32 = Build::group(id);
                if q == 1 { w += 1; } else if q == 2 { s += 1; }
            } else { n += 1; }
        }
        let k: f64 = self.g.player.peek().perks.less(perk::Bonus::BUILD);
        arr![(w as f64 * k).ceil() as i32, (s as f64 * k).ceil() as i32, (n as f64 * k).ceil() as i32]
    }
    pub fn stock(&self, kind: i32) -> i32 {
        let mut n: i32 = 0;
        for q in self.g.player.peek().bag.s.slice() {
            if !q.is_null() && q.tool.peek().is_null() {
                if kind == 1 {
                    n += if q.id.get() >= Blocks::P_OAK && q.id.get() <= Blocks::P_CHERRY { q.n.get() } else if q.id.get() >= Blocks::LOG_OAK
                        && q.id.get() <= Blocks::LOG_CHERRY { q.n.get() * 4 } else { 0 };
                } else if Build::stony(q.id.get()) { n += q.n.get(); }
            }
        }
        n
    }
    pub fn describe(&self, dx: i32, dz: i32) {
        let c: Arr<i32> = self.cost();
        let size: Str = if !self.start.peek().is_null() && self.mode.get() != Build::REMOVE {
            cat!(dx, " x ", dz, if self.mode.get() == Build::WALL || self.mode.get() == Build::ROOM { cat!(" x ", self.height.get()) } else { s!("") }, "   ")
        } else { s!("") };
        if self.mode.get() == Build::REMOVE {
            self.info.set(cat!(size, if self.start.peek().is_null() { s!("Click two corners") } else { cat!(self.cells.peek().size(), " blocks") }));
            self.enough.set(true);
            return;
        }
        if self.mode.get() == Build::PLAN {
            let w: i32 = self.stock(1);
            let s: i32 = self.stock(2);
            self.enough.set(self.g.creative.get() || w >= c[0] && s >= c[1]);
            self.info.set(cat!(Blueprint::st().ALL[self.plan.get()].name, if self.g.creative.get() { s!("") } else { cat!("   wood ", min(w, 999), "/", c[0],
                "   stone ", min(s, 999), "/", c[1]) }));
            return;
        }
        let have: i32 = self.g.player.peek().bag.count(self.mat.get());
        self.enough.set(self.g.creative.get() || have >= c[2]);
        self.info.set(cat!(size, Items::st().DEF[self.mat.get()].clone().name, if self.g.creative.get() { s!("") } else { cat!("   ", have, "/", c[2]) },
            if self.cells.peek().size() > 6000 { s!("   too big") } else { s!("") }));
        if self.cells.peek().size() > 6000 { self.enough.set(false); }
    }
    pub fn pay(&self, u: &Ref<Undo>) {
        if self.g.creative.get() { return; }
        let c: Arr<i32> = self.cost();
        let b: Ref<Bag> = self.g.player.peek().bag.clone();
        if self.mode.get() != Build::PLAN {
            b.take(self.mat.get(), c[2]);
            u.paid.add(arr![self.mat.get(), c[2]]);
            return;
        }
        for k in 1..=2 {
            let mut need: i32 = c[k - 1];
            for pass in 0..2 {
                {
                    let mut i: i32 = 35;
                    while i >= 0 && need > 0 {
                        'c1: {
                            let q: Ref<items::Stack> = b.s[i].clone();
                            if q.is_null() || !q.tool.peek().is_null() { break 'c1; }
                            let plank: bool = q.id.get() >= Blocks::P_OAK && q.id.get() <= Blocks::P_CHERRY;
                            let log: bool = q.id.get() >= Blocks::LOG_OAK && q.id.get() <= Blocks::LOG_CHERRY;
                            if if k == 1 { if pass == 0 { !plank } else { !log } } else { pass > 0 || !Build::stony(q.id.get()) } { break 'c1; }
                            let per: i32 = if k == 1 && log { 4 } else { 1 };
                            let n: i32 = min(q.n.get(), (need + per - 1) / per);
                            u.paid.add(arr![q.id.get(), n]);
                            q.n.sub(n);
                            need -= n * per;
                            if q.n.get() == 0 { b.s.set(i, Ref::NULL); }
                        }
                        i -= 1;
                    }
                }
            }
        }
        b.changes.add(1);
    }
    // ---- doing it
    pub fn commit(&self) {
        if self.cells.peek().is_empty() {
            self.start.set(Arr::NULL);
            return;
        }
        if !self.enough.get() {
            self.g.sound.ui(&s!("nope"), 0.6, 1.);
            self.g.toast(&s!("Not enough material"));
            return;
        }
        if self.mode.get() == Build::REMOVE {
            self.take(&self.cells.get());
            self.start.set(Arr::NULL);
            self.shown.set(s!(""));
            return;
        }
        if !self.queue.is_empty() {
            while !self.queue.is_empty() { self.step(self.queue.size()); }
        }
        for c in self.cells.peek().look() {
            if c.len() < 5 && c[3] & 255 != Blocks::AIR && self.g.harvest.blocked(c[0], c[1], c[2], c[3]) && self.mode.get() == Build::BLOCK { return; }
        }
        self.current.set(Undo::new());
        self.pay(self.current.peek());
        self.cells.peek().sort(|p: &Arr<i32>, q: &Arr<i32>| if p[1] != q[1] { p[1] - q[1] } else { 0 });
        self.queue.add_all(&self.cells.get());
        self.total.add(1);
        self.batch.set(max(1, self.cells.peek().size() / 14));
        self.undo.add_first(self.current.get());
        if self.undo.size() > 40 { self.undo.remove_last(); }
        self.start.set(Arr::NULL);
        self.shown.set(s!(""));
        if self.mode.get() == Build::PLAN || self.mode.get() == Build::ROOM { self.g.goal(&s!("house")); }
        if self.mode.get() == Build::BLOCK { self.step(1); }
    }
    pub fn place(&self, dt: f64) {
        if self.queue.is_empty() { return; }
        self.tick.add(dt);
        if self.tick.get() < 0.05 { return; }
        self.tick.set(0.);
        self.step(self.batch.get());
    }
    pub fn step(&self, n: i32) {
        let w: Ref<World> = self.g.world.get();
        w.begin();
        let mut c: Arr<i32> = Arr::NULL;
        {
            let mut i: i32 = 0;
            while i < n && !self.queue.is_empty() {
                'c2: {
                    c = self.queue.poll();
                    let o: i32 = w.get(c[0], c[1], c[2]);
                    self.current.peek().old.add(arr![c[0], c[1], c[2], o, w.raw(c[0], c[1], c[2])]);
                    let id: i32 = c[3] & 255;
                    if c.len() > 4 {
                        w.set(c[0], c[1], c[2], c[3], c[4]);
                        if c[4] > 0 { self.lift(&c); }
                        break 'c2;
                    }
                    if id == Blocks::AIR {
                        w.set(c[0], c[1], c[2], Blocks::AIR, if Blocks::smooth(o) { -128 } else { 0 });
                        break 'c2;
                    }
                    let below: i32 = w.get(c[0], c[1] - 1, c[2]);
                    if Blocks::smooth(below) && !(Blocks::st().KIND[id] as i32 == Blocks::K_SMOOTH as i32 && c[3] & Blocks::PLACED == 0) {
                        self.current.peek().old.add(arr![c[0], c[1] - 1, c[2], below, w.raw(c[0], c[1] - 1, c[2])]);
                        w.set(c[0], c[1] - 1, c[2], below, 60);
                    }
                    w.set(c[0], c[1], c[2], c[3], if Blocks::smooth(c[3]) { 70 } else if c[1] < self.base.get() { 1 } else { -60 });
                    self.push(&c);
                    if self.g.rnd.next_int_below(6) == 0 {
                        self.g.fx.burst(Fx::PUFF, 2, c[0] as f64 + 0.5, c[1] as f64 + 0.3, c[2] as f64 + 0.5, 0.5, 0.6, 0.3, 0.4, 0x70e0d4c0, 0., 0.);
                    }
                }
                i += 1;
            }
        }
        w.end();
        if !c.is_null() {
            self.g.sound.at(&s!("place"), c[0] as f64, c[1] as f64, c[2] as f64, 0.8, 1.1 + self.g.rnd.next_double() * 0.3 - self.queue.size() as f64 * 0.0004);
        }
    }
    /// Lifts anyone standing where a block appears.
    pub fn push(&self, c: &Arr<i32>) {
        {
            let mut i: i32 = -1;
            while i < self.g.mobs.size() {
                let a: Ref<Actor> = if i < 0 { self.g.player.peek().a.clone() } else { self.g.mobs.get(i).up_to::<Actor>().clone() };
                if a.m.x() + a.m.w() > c[0] as f64 && a.m.x() - a.m.w() < (c[0] + 1) as f64 && a.m.z() + a.m.w() > c[2] as f64 && a.m.z() - a.m.w() < (c[2]
                    + 1) as f64 && a.m.y() < (c[1] + 1) as f64 && a.m.y() + a.m.h() > c[1] as f64 && Blocks::st().SOLID[c[3] & 255] {
                    let top: f64 = c[1] as f64 + 1.02;
                    if top - a.m.y() < 1.3 { a.m.set_y(top); }
                }
                i += 1;
            }
        }
    }
    pub fn lift(&self, c: &Arr<i32>) {
        {
            let mut i: i32 = -1;
            while i < self.g.mobs.size() {
                let a: Ref<Actor> = if i < 0 { self.g.player.peek().a.clone() } else { self.g.mobs.get(i).up_to::<Actor>().clone() };
                if a.m.x().floor() == c[0] as f64 && a.m.z().floor() == c[2] as f64 && a.m.y() > (c[1] - 3) as f64 && a.m.y() < (c[1]
                    + 1) as f64 { a.m.set_y(c[1] as f64 + 1.02); }
                i += 1;
            }
        }
    }
    pub fn take(&self, l: &List<Arr<i32>>) {
        let w: Ref<World> = self.g.world.get();
        let u: Ref<Undo> = Undo::new();
        w.begin();
        for c in l.iter() {
            let o: i32 = w.get(c[0], c[1], c[2]);
            let id: i32 = o & 255;
            if id == Blocks::AIR || id == Blocks::BEDROCK { continue; }
            u.old.add(arr![c[0], c[1], c[2], o, w.raw(c[0], c[1], c[2])]);
            if id == Blocks::CHEST { self.g.spill(c[0], c[1], c[2]); }
            if id == Blocks::FURNACE { self.g.spill_furnace(c[0], c[1], c[2]); }
            self.g.harvest.remove(c[0], c[1], c[2], o);
            if id == Blocks::DOOR {
                let d: i32 = if o >> 8 & 8 != 0 { -1 } else { 1 };
                let q: i32 = w.get(c[0], c[1] + d, c[2]);
                if q & 255 == Blocks::DOOR {
                    u.old.add(arr![c[0], c[1] + d, c[2], q, 0]);
                    w.set(c[0], c[1] + d, c[2], Blocks::AIR, 0);
                }
            }
            if l.size() < 40 || self.g.rnd.next_int_below(8) == 0 { self.g.harvest.chips(c[0], c[1], c[2], id, 5); }
            if !self.g.creative.get() && !Items::st().DEF[id].is_null() {
                let s: Ref<items::Stack> = items::Stack::new_2(id, 1);
                if self.g.player.peek().bag.add(&s) > 0 { self.g.drop_(&s, c[0] as f64 + 0.5, c[1] as f64 + 0.5, c[2] as f64 + 0.5, 0., 1., 0.); }
                u.paid.add(arr![id, -1]);
            }
        }
        w.end();
        self.g.sound.ui(&s!("break"), 0.6, 1.);
        self.undo.add_first(u.clone());
        self.total.add(1);
    }
    pub fn undo(&self) {
        while !self.queue.is_empty() { self.step(self.queue.size()); }
        let u: Ref<Undo> = self.undo.poll();
        if u.is_null() {
            self.g.toast(&s!("Nothing to undo"));
            return;
        }
        if !self.g.creative.get() {
            for p in u.paid.look() {
                if p[1] < 0 && self.g.player.peek().bag.count(p[0]) < 1 {
                    self.g.toast(&s!("Those blocks are gone"));
                    return;
                }
            }
        }
        let w: Ref<World> = self.g.world.get();
        w.begin();
        for i in (0..=u.old.size() - 1).rev() {
            let c: Arr<i32> = u.old.get(i);
            w.set(c[0], c[1], c[2], c[3], if c[4] == 0 { if Blocks::smooth(c[3]) { 1 } else { 0 } } else { c[4] });
        }
        w.end();
        if !self.g.creative.get() {
            for p in u.paid.look() {
                if p[1] < 0 { self.g.player.peek().bag.take(p[0], -p[1]); } else {
                    let s: Ref<items::Stack> = items::Stack::new_2(p[0], p[1]);
                    s.n.set(self.g.player.peek().bag.add(&s));
                    if s.n.get() > 0 {
                        self.g.drop_(&s, self.g.player.peek().a.m.x(), self.g.player.peek().a.m.y() + 1., self.g.player.peek().a.m.z(), 0., 1., 0.);
                    }
                }
            }
        }
        self.g.toast(&s!("Undone"));
        self.g.sound.ui(&s!("break"), 0.5, 1.3);
        self.shown.set(s!(""));
        self.total.add(1);
    }
    // ---- preview
    pub fn shell(&self, m: &Map<i64, Arr<i32>>) {
        self.faces.clear();
        if self.cells.peek().size() > 9000 { return; }
        for c in self.cells.peek().look() {
            if c.len() > 4 || c[3] & 255 == Blocks::AIR && self.mode.get() != Build::REMOVE { continue; }
            for b in (if self.cells.peek().size() < 500 && c[3] & 255 != Blocks::AIR && !Blocks::smooth(c[3])
                && Blocks::boxes(c[3]).len() > 0 { Blocks::boxes(c[3]) } else { Build::st().CUBE.clone() }).iter() {
                let full: bool = b[0] == 0. && b[1] == 0. && b[2] == 0. && b[3] == 1. && b[4] == 1. && b[5] == 1.;
                for f in 0..6 {
                    let nx: i32 = if f == 0 { -1 } else if f == 1 { 1 } else { 0 };
                    let ny: i32 = if f == 2 { -1 } else if f == 3 { 1 } else { 0 };
                    let nz: i32 = if f == 4 { -1 } else if f == 5 { 1 } else { 0 };
                    if full {
                        let o: Arr<i32> = m.get(&Game::key(c[0] + nx, c[1] + ny, c[2] + nz));
                        if !o.is_null() && o.len() < 5 && (o[3] & 255 != Blocks::AIR || self.mode.get() == Build::REMOVE)
                            && Blocks::shape(o[3]) == 0 { continue; }
                    }
                    if self.faces.size() > 9000 { return; }
                    let e: f64 = if self.mode.get() == Build::REMOVE { 0.012 } else { -0.004 };
                    let x0: f64 = (c[0] as f32 + b[0]) as f64 - e;
                    let y0: f64 = (c[1] as f32 + b[1]) as f64 - e;
                    let z0: f64 = (c[2] as f32 + b[2]) as f64 - e;
                    let x1: f64 = (c[0] as f32 + b[3]) as f64 + e;
                    let y1: f64 = (c[1] as f32 + b[4]) as f64 + e;
                    let z1: f64 = (c[2] as f32 + b[5]) as f64 + e;
                    self.faces.add(match f {
                        0 => { Build::q(&arr![x0, y0, z0, x0, y0, z1, x0, y1, z1, x0, y1, z0]) }
                        1 => { Build::q(&arr![x1, y0, z0, x1, y0, z1, x1, y1, z1, x1, y1, z0]) }
                        2 => { Build::q(&arr![x0, y0, z0, x1, y0, z0, x1, y0, z1, x0, y0, z1]) }
                        3 => { Build::q(&arr![x0, y1, z0, x1, y1, z0, x1, y1, z1, x0, y1, z1]) }
                        4 => { Build::q(&arr![x0, y0, z0, x1, y0, z0, x1, y1, z0, x0, y1, z0]) }
                        _ => { Build::q(&arr![x0, y0, z1, x1, y0, z1, x1, y1, z1, x0, y1, z1]) }
                    });
                }
            }
        }
    }
    /// Shows a single block before it is placed.
    pub fn ghost(&self, x: i32, y: i32, z: i32, v: i32, fits: bool) {
        let s: i32 = Blocks::shape(v);
        let c: i32 = if fits { 0x6060d8ff } else { 0x70ff6050 };
        let e: f64 = 0.004;
        if s >= Blocks::S_SLOPE_TOP && s < Blocks::S_END {
            for f in Shapes::st().FACES[s].slice() {
                let q: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(4);
                for i in 0..4 {
                    let k: i32 = min(i, f.p.len() - 1);
                    let p: Arr<f64> = f.p[k].clone();
                    let n: Arr<f64> = f.n[k].clone();
                    q.set(i, arr![x as f64 + p[0] + n[0] * e, y as f64 + p[1] + n[1] * e, z as f64 + p[2] + n[2] * e]);
                }
                self.g.fx.quad(&q[0], &q[1], &q[2], &q[3], c, Fx::GHOST, 1.1);
            }
            return;
        }
        for b in Blocks::boxes(v).iter() {
            self.g.fx.box_((x as f32 + b[0]) as f64 - e, (y as f32 + b[1]) as f64 - e, (z as f32 + b[2]) as f64 - e, (x as f32 + b[3]) as f64 + e, (y as f32
                + b[4]) as f64 + e, (z as f32 + b[5]) as f64 + e, c, 1.1);
        }
    }
    pub fn q(v: &Arr<f64>) -> Arr<Arr<f64>> {
        arr![arr![v[0], v[1], v[2]], arr![v[3], v[4], v[5]], arr![v[6], v[7], v[8]], arr![v[9], v[10], v[11]]]
    }
    pub fn draw(&self) {
        if !self.on.get() { return; }
        let col: i32 = if self.mode.get() == Build::REMOVE { 0x70ff7050 } else if self.enough.get() { 0x6060d8ff } else { 0x70ff6050 };
        for f in self.faces.look() { self.g.fx.quad(&f[0], &f[1], &f[2], &f[3], col, Fx::GHOST, 1.1); }
        if self.start.peek().is_null() && !self.cursor.peek().is_null() && self.mode.get() != Build::BLOCK && self.mode.get() != Build::PLAN {
            let c: Arr<f64> = arr![self.cursor.peek()[0] as f64, self.cursor.peek()[1] as f64, self.cursor.peek()[2] as f64];
            self.g.fx.box_(c[0] + 0.1, c[1] + 0.02, c[2] + 0.1, c[0] + 0.9, c[1] + 0.1, c[2] + 0.9, 0xb0ffffff_u32 as i32, 1.2);
        }
    }
    /// Builds straight away between two corners, as two clicks on open ground would.
    pub fn test_build(&self, m: i32, a: &Arr<i32>, b: &Arr<i32>) {
        self.mode.set(m);
        self.shape.set(0);
        self.start.set(a.clone());
        self.cursor.set(b.clone());
        self.sunk.set(true);
        self.hit.set(Ref::NULL);
        self.shown.set(s!(""));
        self.plan();
        self.commit();
    }
    pub fn busy(&self) -> bool { !self.queue.is_empty() }
}

#[derive(Default)]
#[repr(C)]
pub struct Undo {
    pub old: Fin<List<Arr<i32>>>,
    pub paid: Fin<List<Arr<i32>>>,
}
impl rt::Obj for Undo {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 152, name: "hp.Build$Undo", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.old, to);
        rt::cycles::see(&self.paid, to);
    }
}
#[allow(dead_code)]
impl Undo {
    pub fn new() -> Ref<Undo> {
        let it = Ref::<Undo>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.old, List::new());
        Fin::init(&self.paid, List::new());
    }
}

