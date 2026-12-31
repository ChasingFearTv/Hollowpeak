#[allow(unused_imports)]
use crate::prelude::*;

/// One 32x256x32 column of the world. Voxels are written by a generator thread, then only by the main thread.
#[derive(Default)]
#[repr(C)]
pub struct Chunk {
    pub cx: Fin<i32>,
    pub cz: Fin<i32>,
    // The generator writes these two directly; everyone else asks t() and d(), because chunks far from the hero are kept packed.
    pub T: Vol<Arr<i16>>,
    // voxel: id | shape << 8 | PLACED
    pub D: Vol<Arr<i8>>,
    // density of the smooth ground, >0 inside, -128 = dug out by the player
    pub light: Vol<Arr<i16>>,
    // sky << 12 | warm << 8 | cool << 4 | open
    pub cold: Vol<Arr<i8>>,
    /// Is somebody packing it right now (main thread)?
    pub packing: Var<bool>,
    /// Somebody looked into it lately.
    pub used: Var<bool>,
    /// Who keeps the cells when Rust does, and where they are at the moment, see Core.Stream.cells. Main thread only.
    pub home: Var<Ref<core::Stream>>,
    pub t_at: Var<i64>,
    pub d_at: Var<i64>,
    pub light_at: Var<i64>,
    pub tint: Fin<Arr<i8>>,
    pub bio: Fin<Arr<i8>>,
    pub map: Fin<Arr<i8>>,
    pub state: Vol<i32>,
    /// Furniture drawn as models, see Furniture.find.
    pub fixed: Vol<Arr<i32>>,
    // meshing bookkeeping (main thread)
    pub version: Var<i32>,
    pub meshed_version: Var<i32>,
    pub job_version: Var<i32>,
    pub obj: Var<i32>,
    pub deep_obj: Var<i32>,
    // The part in the dark, or -1.
    /// Whether the mesh on the graphics card, and the one being built, come with the dark part.
    pub deep: Var<bool>,
    pub job_deep: Var<bool>,
    pub visited: Var<bool>,
    pub npcs: Var<Arr<i32>>,
    pub lights: Var<Arr<i32>>,
    /// Fresh water per column: surface height * 64 (0 = none), current along x and z (32 = 1 m/s), white water (0 to 255).
    pub level: Fin<Arr<i16>>,
    pub flow_x: Fin<Arr<i8>>,
    pub flow_z: Fin<Arr<i8>>,
    pub foam: Fin<Arr<i8>>,
    /// Waterfalls that touch this chunk, FALL numbers each: middle of the lip x and z, direction x and z, half width, water level above and below, 1 when it
    /// falls free from an isle.
    pub falls: Var<Arr<f32>>,
    pub lock_: Monitor,
}
impl rt::Obj for Chunk {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 166, name: "hp.Chunk", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        self.T.see(to);
        self.D.see(to);
        self.light.see(to);
        self.cold.see(to);
        rt::cycles::see(&self.home, to);
        rt::cycles::see(&self.tint, to);
        rt::cycles::see(&self.bio, to);
        rt::cycles::see(&self.map, to);
        self.fixed.see(to);
        rt::cycles::see(&self.npcs, to);
        rt::cycles::see(&self.lights, to);
        rt::cycles::see(&self.level, to);
        rt::cycles::see(&self.flow_x, to);
        rt::cycles::see(&self.flow_z, to);
        rt::cycles::see(&self.foam, to);
        rt::cycles::see(&self.falls, to);
    }
}
#[allow(dead_code)]
impl Chunk {
    pub const EMPTY: i32 = 0;
    pub const GENERATING: i32 = 1;
    pub const READY: i32 = 2;
    /// Numbers per person: bed (x, y, z), work (x, y, z; y -1 for none), side they face at work, job, seed of their looks.
    pub const FOLK: i32 = 9;
    pub const FALL: i32 = 8;
    pub fn new(cx: i32, cz: i32) -> Ref<Chunk> {
        let it = Ref::<Chunk>::alloc(); it.construct(cx, cz); it
    }
    pub fn construct(&self, cx: i32, cz: i32) {
        Fin::init(&self.tint, Arr::<i8>::new(Blocks::CS * Blocks::CS * 3));
        Fin::init(&self.bio, Arr::<i8>::new(Blocks::CS * Blocks::CS));
        Fin::init(&self.map, Arr::<i8>::new(Blocks::CS * Blocks::CS * 3));
        self.state.set(Chunk::EMPTY);
        self.meshed_version.set(-1);
        self.job_version.set(-1);
        self.obj.set(-1);
        self.deep_obj.set(-1);
        self.npcs.set(Arr::<i32>::new(0));
        self.lights.set(Arr::<i32>::new(0));
        Fin::init(&self.level, Arr::<i16>::new(Blocks::CS * Blocks::CS));
        Fin::init(&self.flow_x, Arr::<i8>::new(Blocks::CS * Blocks::CS));
        Fin::init(&self.flow_z, Arr::<i8>::new(Blocks::CS * Blocks::CS));
        Fin::init(&self.foam, Arr::<i8>::new(Blocks::CS * Blocks::CS));
        self.falls.set(Arr::<f32>::new(0));
        Fin::init(&self.cx, cx);
        Fin::init(&self.cz, cz);
        self.T.set(Arr::<i16>::new(Blocks::VOX));
        self.D.set(Arr::<i8>::new(Blocks::VOX));
    }
    /// One whose cells stay in Rust.
    pub fn new_3(cx: i32, cz: i32, home: &Ref<core::Stream>) -> Ref<Chunk> {
        let it = Ref::<Chunk>::alloc(); it.construct_3(cx, cz, home); it
    }
    pub fn construct_3(&self, cx: i32, cz: i32, home: &Ref<core::Stream>) {
        Fin::init(&self.tint, Arr::<i8>::new(Blocks::CS * Blocks::CS * 3));
        Fin::init(&self.bio, Arr::<i8>::new(Blocks::CS * Blocks::CS));
        Fin::init(&self.map, Arr::<i8>::new(Blocks::CS * Blocks::CS * 3));
        self.state.set(Chunk::EMPTY);
        self.meshed_version.set(-1);
        self.job_version.set(-1);
        self.obj.set(-1);
        self.deep_obj.set(-1);
        self.npcs.set(Arr::<i32>::new(0));
        self.lights.set(Arr::<i32>::new(0));
        Fin::init(&self.level, Arr::<i16>::new(Blocks::CS * Blocks::CS));
        Fin::init(&self.flow_x, Arr::<i8>::new(Blocks::CS * Blocks::CS));
        Fin::init(&self.flow_z, Arr::<i8>::new(Blocks::CS * Blocks::CS));
        Fin::init(&self.foam, Arr::<i8>::new(Blocks::CS * Blocks::CS));
        self.falls.set(Arr::<f32>::new(0));
        Fin::init(&self.cx, cx);
        Fin::init(&self.cz, cz);
        self.home.set(home.clone());
    }
    /// One voxel, its density and its light; light is -1 as long as there is none. Main thread only.
    pub fn cell(&self, i: i32) -> i32 {
        if self.home.peek().is_null() { self.t()[i] as i32 & 0xffff } else if self.t_at.get() != 0
            || self.home.peek().cells(&me(self)) { Core::word(self.t_at.get() + 2 * i as i64) } else { Blocks::BEDROCK | Blocks::PLACED }
    }
    pub fn dens(&self, i: i32) -> i32 {
        if self.home.peek().is_null() { self.d()[i] as i32 } else if self.d_at.get() != 0 || self.home.peek().cells(&me(self)) { Core::octet(self.d_at.get()
            + i as i64) } else { 0 }
    }
    pub fn lit(&self, i: i32) -> i32 {
        if self.home.peek().is_null() {
            let l: Arr<i16> = self.light();
            return if l.is_null() { -1 } else { l[i] as i32 & 0xffff };
        }
        if (self.t_at.get() != 0 || self.home.peek().cells(&me(self))) && self.light_at.get() != 0 { Core::word(self.light_at.get()
            + 2 * i as i64) } else { -1 }
    }
    /// Is its light known?
    pub fn bright(&self) -> bool {
        if self.home.peek().is_null() { !self.light().is_null() } else { (self.t_at.get() != 0 || self.home.peek().cells(&me(self)))
            && self.light_at.get() != 0 }
    }
    pub fn t(&self) -> Arr<i16> {
        if !self.home.peek().is_null() {
            let a: Arr<i16> = Arr::<i16>::new(Blocks::VOX);
            for i in 0..Blocks::VOX { a.set(i, self.cell(i) as i16); }
            return a;
        }
        {
            loop {
                let v: Arr<i16> = self.T.get();
                if !v.is_null() { return v; }
                self.warm();
            }
        }
    }
    pub fn d(&self) -> Arr<i8> {
        if !self.home.peek().is_null() {
            let a: Arr<i8> = Arr::<i8>::new(Blocks::VOX);
            for i in 0..Blocks::VOX { a.set(i, self.dens(i) as i8); }
            return a;
        }
        {
            loop {
                let v: Arr<i8> = self.D.get();
                if !v.is_null() { return v; }
                self.warm();
            }
        }
    }
    /// Light of every cell, or null before the chunk was meshed.
    pub fn light(&self) -> Arr<i16> {
        if !self.cold.get().is_null() { self.warm(); }
        self.light.get()
    }
    pub fn set_light(&self, l: &Arr<i16>) {
        self.warm();
        self.light.set(l.clone());
    }
    pub fn cold(&self) -> bool { !self.cold.get().is_null() }
    pub fn cold_size(&self) -> i32 {
        let c: Arr<i8> = self.cold.get();
        if c.is_null() { 0 } else { c.len() }
    }
    /// Unpacks the cells again; any thread may ask.
    pub fn warm(&self) {
        let _in = self.lock_.enter();
        let c: Arr<i8> = self.cold.get();
        if c.is_null() { return; }
        let t: Arr<i16> = Arr::<i16>::new(Blocks::VOX);
        let l: Arr<i16> = if c[0] as i32 == 0 { Arr::NULL } else { Arr::<i16>::new(Blocks::VOX) };
        let d: Arr<i8> = Arr::<i8>::new(Blocks::VOX);
        let p: Arr<i32> = arr![1];
        Chunk::shorts(&c, &p, &t);
        {
            let mut i: i32 = 0;
            while i < Blocks::VOX {
                let n: i32 = Chunk::length(&c, &p);
                d.fill_range(i, { i += n; i }, c[p.inc(0)]);
            }
        }
        if !l.is_null() { Chunk::shorts(&c, &p, &l); }
        self.light.set(l.clone());
        self.D.set(d.clone());
        self.T.set(t.clone());
        self.cold.set(Arr::NULL);
    }
    pub fn shorts(c: &Arr<i8>, p: &Arr<i32>, o: &Arr<i16>) {
        {
            let mut i: i32 = 0;
            while i < Blocks::VOX {
                let n: i32 = Chunk::length(c, p);
                let v: i32 = c[p[0]] as i32 & 255 | (c[p[0] + 1] as i32) << 8;
                p.add(0, 2);
                o.fill_range(i, { i += n; i }, v as i16);
            }
        }
    }
    pub fn length(c: &Arr<i8>, p: &Arr<i32>) -> i32 {
        let mut n: i32 = 0;
        let mut s: i32 = 0;
        let mut b: i32 = Default::default();
        loop {
            b = c[p.inc(0)] as i32;
            n |= (b & 127) << s;
            s += 7;
            if !(b < 0) { break; }
        }
        n
    }
    /// The cells as runs of equal values, about a tenth of the size.
    pub fn pack(&self) -> Arr<i8> {
        let t: Arr<i16> = self.T.get();
        let l: Arr<i16> = self.light.get();
        let d: Arr<i8> = self.D.get();
        if t.is_null() || d.is_null() { return Arr::NULL; }
        let mut o: Arr<i8> = Arr::<i8>::new(1_i32 << 18);
        let mut n: i32 = 1;
        o.set(0, (if l.is_null() { 0 } else { 1 }) as i8);
        {
            let mut k: i32 = 0;
            while k < (if l.is_null() { 2 } else { 3 }) {
                {
                    let mut i: i32 = 0;
                    while i < Blocks::VOX {
                        let mut j: i32 = i + 1;
                        let mut v: i32 = Default::default();
                        if k == 1 {
                            v = d[i] as i32;
                            while j < Blocks::VOX && d[j] as i32 == v { j += 1; }
                        } else {
                            let a: Arr<i16> = if k == 0 { t.clone() } else { l.clone() };
                            v = a[i] as i32;
                            while j < Blocks::VOX && a[j] as i32 == v { j += 1; }
                        }
                        if n + 8 > o.len() { o = o.copy_of(o.len() * 2); }
                        let mut r: i32 = j - i;
                        while r > 127 {
                            o.set(rt::num::inc(&mut n), (r | 128) as i8);
                            r = (r as u32 >> 7) as i32;
                        }
                        o.set(rt::num::inc(&mut n), r as i8);
                        o.set(rt::num::inc(&mut n), v as i8);
                        if k != 1 { o.set(rt::num::inc(&mut n), (v >> 8) as i8); }
                        i = j;
                    }
                }
                k += 1;
            }
        }
        o.copy_of(n)
    }
    pub fn cool(&self, c: &Arr<i8>) {
        let _in = self.lock_.enter();
        self.cold.set(c.clone());
        self.T.set(Arr::NULL);
        self.D.set(Arr::NULL);
        self.light.set(Arr::NULL);
    }
    pub fn water(&self, i: i32, o: &Ref<gen_::Col>) {
        if o.wl.get() < 0. {
            self.level.set(i, 0);
            return;
        }
        self.level.set(i, round(o.wl.get() * 64.) as i16);
        self.flow_x.set(i, round(Noise::clamp(o.fx.get(), -3.9, 3.9) * 32.) as i8);
        self.flow_z.set(i, round(Noise::clamp(o.fz.get(), -3.9, 3.9) * 32.) as i8);
        self.foam.set(i, round(Noise::clamp(o.foam.get(), 0., 1.) * 255.) as i8);
    }
    /// Level of the open water in a column, sea included; 0 when it is dry.
    pub fn surface(&self, i: i32) -> f32 {
        if self.level[i] as i32 > 0 { self.level[i] as f32 / 64. } else if self.cell(i * Blocks::H + Blocks::SEA - 1) & 255 == Blocks::WATER
            && self.cell(i * Blocks::H + Blocks::SEA) & 255 != Blocks::WATER { Blocks::SEA as f32 - 0.12 } else { 0. }
    }
    pub fn idx(x: i32, y: i32, z: i32) -> i32 { y + Blocks::H * (x + Blocks::CS * z) }
    pub fn key(cx: i32, cz: i32) -> i64 { (cx as i64) << 32 | cz as i64 & 0xffffffff }
}

