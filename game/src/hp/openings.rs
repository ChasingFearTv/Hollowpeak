#[allow(unused_imports)]
use crate::prelude::*;

/// Hinges are visual transitions. The world voxel or the open inventory owns the actual state.
#[derive(Default)]
#[repr(C)]
pub struct Openings {
    pub swings: Fin<Map<i64, Ref<Motion>>>,
    pub lid: Var<Option<i64>>,
}
impl rt::Obj for Openings {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 326, name: "hp.Openings", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.swings, to);
        rt::cycles::see(&self.lid, to);
    }
}
#[allow(dead_code)]
impl Openings {
    pub fn new() -> Ref<Openings> {
        let it = Ref::<Openings>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { Fin::init(&self.swings, Map::new()); }
    pub fn clear(&self) {
        self.swings.clear();
        self.lid.set(None);
    }
    pub fn change(&self, g: &Ref<Game>, x: i32, y: i32, z: i32, open: bool) {
        let key: i64 = Game::key(x, y, z);
        let before: Ref<Motion> = self.swings.get(&key);
        self.swings.put_quiet(key, Motion::new(g.clock.get(), if before.is_null() { (if open { 0 } else { 1 }) as f64 } else { before.at(g.clock.get()) },
            (if open { 1 } else { 0 }) as f64));
    }
    pub fn container(&self, g: &Ref<Game>, x: i32, y: i32, z: i32) {
        self.close(g);
        self.lid.set(Some(Game::key(x, y, z)));
        self.change(g, x, y, z, true);
    }
    pub fn close(&self, g: &Ref<Game>) {
        if self.lid.get().is_none() { return; }
        let m: Ref<Motion> = self.swings.get(&self.lid.get().unwrap_or_else(|| rt::shared::null()));
        self.swings.put_quiet(self.lid.get().unwrap_or_else(|| rt::shared::null()), Motion::new(g.clock.get(),
            if m.is_null() { 1. } else { m.at(g.clock.get()) }, 0.));
        self.lid.set(None);
    }
    pub fn tick(&self, g: &Ref<Game>) {
        if g.menu.screen.get() != Menu::CHEST { self.close(g); }
        if !self.swings.is_empty() { self.swings.remove_values(|m: &Ref<Motion>| g.clock.get() - m.start > 1.); }
    }
    pub fn value(&self, g: &Ref<Game>, x: i32, y: i32, z: i32, open: bool) -> f64 {
        let k: i64 = Game::key(x, y, z);
        let m: Ref<Motion> = self.swings.get(&k);
        if !m.is_null() { m.at(g.clock.get()) } else {
            (if open || !self.lid.get().is_none() && self.lid.get().unwrap_or_else(|| rt::shared::null()) == k { 1 } else { 0 }) as f64
        }
    }
    pub fn secondary(id: i32) -> bool {
        Home::is(id) && (Home::st().OF[id].name.equals(&s!("Raven Bureau")) || Home::st().OF[id].name.equals(&s!("Saint Reliquary")))
    }
    pub fn storage(v: i32) -> bool {
        let id: i32 = v & 255;
        if Den::is(id) { return Den::of(v) == Den::CHEST || Den::of(v) == Den::PANTRY || Den::of(v) == Den::BEADS; }
        Openings::secondary(id) || Home::as_(id) == Blocks::CHEST || id == Props::CRATE || id == Props::BARREL || id == Props::GOODS || id == Props::COFFIN
            || id == Props::SACKS
    }
    pub fn window(v: i32) -> bool {
        let s: i32 = v >> 8 & 127;
        v & 255 == Blocks::GLASS && (s == 0 || s == Blocks::S_PANEL_X || s == Blocks::S_PANEL_Z || s >= 122)
    }
    pub fn facing(s: i32, fallback: i32) -> i32 {
        match s {
            Blocks::S_PANEL_X | 122 => { 3 }
            Blocks::S_PANEL_Z | 123 => { 1 }
            _ => { if s >= 124 { s - 124 } else { fallback } }
        }
    }
    pub fn window_2(g: &Ref<Game>, r: &Ref<space::Ray>) {
        let s: i32 = r.v.get() >> 8 & 127;
        let open: bool = s < 122;
        let side: i32 = Furniture::side(g, r.x.get(), r.y.get(), r.z.get());
        g.world.get().set(r.x.get(), r.y.get(), r.z.get(), r.v.get() & Blocks::PLACED | Blocks::GLASS | (match s {
            Blocks::S_PANEL_X => { 122 }
            Blocks::S_PANEL_Z => { 123 }
            122 => { Blocks::S_PANEL_X }
            123 => { Blocks::S_PANEL_Z }
            _ => { if open { 124 + side } else { 0 } }
        }) << 8, 0);
        g.openings.change(g, r.x.get(), r.y.get(), r.z.get(), open);
        g.sound.at(&(if open { s!("door_open") } else { s!("door") }), r.x.get() as f64 + 0.5, r.y.get() as f64 + 0.5, r.z.get() as f64 + 0.5, 0.45, 1.25);
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Motion {
    pub start: f64,
    pub from: f64,
    pub to: f64,
}
impl rt::Obj for Motion {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 327, name: "hp.Openings$Motion", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.start, &o.start) && rt::Key::same(&self.from, &o.from) && rt::Key::same(&self.to, &o.to))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.start)), rt::Key::hash(&self.from)), rt::Key::hash(&self.to)))
    }
}
#[allow(dead_code)]
impl Motion {
    pub fn new(start: f64, from: f64, to: f64) -> Ref<Motion> { Ref::new(Motion { start, from, to }) }
    pub fn at(&self, now: f64) -> f64 {
        let t: f64 = clamp((now - self.start) / 0.32, 0., 1.);
        self.from + (self.to - self.from) * t * t * (3. - 2. * t)
    }
}

// Duplicate only shared seam vertices so each triangle moves rigidly with body or lid.
#[derive(Default)]
#[repr(C)]
pub struct Lid {
    pub mesh: Fin<Ref<bodies::Mesh>>,
    pub y: Fin<f64>,
    pub z: Fin<f64>,
    pub drawer: Fin<bool>,
    pub bones: Fin<Arr<f32>>,
}
impl rt::Obj for Lid {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 328, name: "hp.Openings$Lid", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.mesh, to);
        rt::cycles::see(&self.bones, to);
    }
}
#[allow(dead_code)]
impl Lid {
    pub fn new(l: &Ref<gear::Look>, drawer: bool) -> Ref<Lid> {
        let it = Ref::<Lid>::alloc(); it.construct(l, drawer); it
    }
    pub fn construct(&self, l: &Ref<gear::Look>, drawer: bool) {
        Fin::init(&self.bones, Arr::<f32>::new(24));
        Fin::init(&self.drawer, drawer);
        let src: Arr<i32> = l.mesh.peek().v.get();
        let idx: Arr<i32> = l.mesh.peek().i.peek().copy();
        let mut lo: f64 = 1e8;
        let mut hi: f64 = -1e8;
        let mut min_z: f64 = 1e8;
        let mut max_z: f64 = -1e8;
        for i in (0..src.len()).step_by(9) {
            let y0: f64 = f32::from_bits(src[i + 1] as u32) as f64;
            let z0: f64 = f32::from_bits(src[i + 2] as u32) as f64;
            lo = min(y0, lo);
            hi = max(y0, hi);
            min_z = min(min_z, z0);
            max_z = max(max_z, z0);
        }
        Fin::init(&self.y, lo + (hi - lo) * 0.74);
        Fin::init(&self.z, min_z);
        let data: Arr<i32> = src.copy_of(src.len() * 2);
        let copy: Arr<i32> = Arr::<i32>::new(src.len() / 9);
        let mut count: i32 = src.len() / 9;
        for k in (0..idx.len()).step_by(3) {
            let mut cy: f64 = 0.;
            let mut cz: f64 = 0.;
            for j in 0..3 {
                cy += (f32::from_bits(src[idx[k + j] * 9 + 1] as u32) / 3.) as f64;
                cz += (f32::from_bits(src[idx[k + j] * 9 + 2] as u32) / 3.) as f64;
            }
            if if drawer { cz < max_z - (max_z - min_z) * 0.22 || cy < lo + 0.12 * (hi - lo)
                || cy > hi - 0.10 * (hi - lo) } else { cy < self.y.get() } { continue; }
            for j in 0..3 {
                let i: i32 = idx[k + j];
                if copy[i] == 0 {
                    copy.set(i, rt::num::inc(&mut count));
                    src.copy_to(9 * i, &data, copy[i] * 9, 9);
                    data.set(copy[i] * 9 + 5, 1);
                }
                idx.set(k + j, copy[i]);
            }
        }
        Fin::init(&self.mesh, bodies::Mesh::new(&data.copy_of(count * 9), &idx, 2));
    }
    pub fn draw(&self, g: &Ref<Game>, x: f64, y0: f64, z0: f64, q: &Arr<f64>, k: f64, t: f64) {
        Pose::put(&self.bones, 0, q, x, y0, z0, 0., 0., 0., k, k, k);
        let at: Arr<f64> = Q::rot(q, 0., self.y.get() * k, self.z.get() * k + (if self.drawer.get() { 0.20 * t } else { 0. }));
        let turn: Arr<f64> = if self.drawer.get() { q.clone() } else { Q::mul(q, &Q::axis(1., 0., 0., -1.05 * t)) };
        Pose::put(&self.bones, 12, &turn, x + at[0], y0 + at[1], z0 + at[2], 0., self.y.get(), self.z.get(), k, k, k);
        g.R.bodies.draw(&self.mesh, &self.bones, -1, 0, 0, 0xffffff, 0xffffff, 0., 0., 0., -1.);
    }
}

