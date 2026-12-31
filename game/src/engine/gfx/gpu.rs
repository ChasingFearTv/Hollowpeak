#[allow(unused_imports)]
use crate::prelude::*;

/// Thin OpenGL 4.6 helpers: shader programs with #include and live reload, textures, framebuffers and pass timing.
pub struct Gpu;
/// What all of `Gpu` share.
#[derive(Default)]
pub struct GpuStatics {
    pub res: Var<Path>,
    /// Report every broken shader instead of stopping at the first (used by the shader check).
    pub lenient: Var<bool>,
    pub PROGS: Fin<List<Ref<Prog>>>,
    // ---- GPU timing per pass
    pub Q: Fin<Map<Str, Arr<i32>>>,
    pub MS: Fin<Map<Str, f64>>,
    pub tick: Var<i32>,
    pub timing: Var<bool>,
    pub open: Var<Str>,
}
static GPU_STATICS: rt::shared::Statics<GpuStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Gpu {
    #[inline]
    pub fn st() -> &'static GpuStatics { GPU_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static GpuStatics) {
        st.res.set(Path::of(&rt::text::setting_or(&s!("engine.res"), &s!("res"))));
        Fin::init(&st.PROGS, List::new());
        Fin::init(&st.Q, Map::linked());
        Fin::init(&st.MS, Map::linked());
        st.timing.set(true);
    }
    pub fn prog(defs: &Str, files: &Arr<Str>) -> Ref<Prog> {
        let p: Ref<Prog> = Prog::new(defs, files);
        Gpu::st().PROGS.add(p.clone());
        p
    }
    /// Recompiles every program; a broken edit keeps the old version running.
    pub fn reload() {
        for p in Gpu::st().PROGS.look() { p.build(false); }
    }
    pub fn include(f: &Str, b: &Text, seen: &Set<Str>, names: &List<Str>, stamp: &Arr<i64>) {
        if !seen.add(f.clone()) { return; }
        let n: i32 = names.size();
        names.add(cat!(n, "=", f));
        let p: Path = Gpu::st().res.peek().resolve(&s!("shaders")).resolve(f);
        {
            let end = attempt(|| -> Flow<()> {
                stamp.set(0, max(stamp[0], Files::modified(&p)));
                b.append(&s!("#line 1 ")).append(&n).append(&('\n' as u16));
                let mut ln: i32 = 0;
                for l in Files::read_all_lines(&p).iter() {
                    ln += 1;
                    let t: Str = l.trim();
                    if t.starts_with(&s!("#include")) {
                        Gpu::include(&t.substring_to(t.index_of('"' as u16 as i32) + 1, t.last_index_of('"' as u16 as i32)), b, seen, names, stamp);
                        b.append(&s!("#line ")).append(&(ln + 1)).append(&(' ' as u16)).append(&n).append(&('\n' as u16));
                    } else { b.append(&l).append(&('\n' as u16)); }
                }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Ex::both(ExKind::Runtime, &cat!("missing shader file ", p.to_absolute_path()), &e).throw(); }
                Err(e) => e.throw(),
            }
        }
    }
    // ---- objects
    pub fn tex(fmt: i32, w: i32, h: i32, levels: i32, filter: i32, wrap: i32) -> i32 {
        let t: i32 = Gl::gl_create_textures(glc::GL_TEXTURE_2D);
        Gl::gl_texture_storage2_d(t, levels, fmt, w, h);
        Gpu::param(t, filter, wrap, levels);
        t
    }
    /// Reads a PNG as RGBA; free it with memFree.
    pub fn picture(p: &Path) -> Buf {
        let a: Arr<i8> = Files::read_all_bytes(p);
        let in_: Buf = Buf::new(a.len());
        in_.put_bytes(&a).flip();
        let w: Arr<i32> = Arr::<i32>::new(1);
        let h: Arr<i32> = Arr::<i32>::new(1);
        let c: Arr<i32> = Arr::<i32>::new(1);
        let o: Buf = pic::load(&in_, &w, &h, &c);
        ();
        if o.is_null() { Ex::text(ExKind::Io, &cat!(p, ": ", s!("broken"))).throw(); }
        o
    }
    pub fn tex3(target: i32, fmt: i32, w: i32, h: i32, d: i32, levels: i32, filter: i32, wrap: i32) -> i32 {
        let t: i32 = Gl::gl_create_textures(target);
        Gl::gl_texture_storage3_d(t, levels, fmt, w, h, d);
        Gpu::param(t, filter, wrap, levels);
        t
    }
    pub fn param(t: i32, filter: i32, wrap: i32, levels: i32) {
        Gl::gl_texture_parameteri(t, glc::GL_TEXTURE_MIN_FILTER, if levels > 1 {
            if filter == glc::GL_LINEAR { glc::GL_LINEAR_MIPMAP_LINEAR } else { glc::GL_NEAREST_MIPMAP_NEAREST }
        } else { filter });
        Gl::gl_texture_parameteri(t, glc::GL_TEXTURE_MAG_FILTER, filter);
        Gl::gl_texture_parameteri(t, glc::GL_TEXTURE_WRAP_S, wrap);
        Gl::gl_texture_parameteri(t, glc::GL_TEXTURE_WRAP_T, wrap);
        Gl::gl_texture_parameteri(t, glc::GL_TEXTURE_WRAP_R, wrap);
    }
    pub fn fbo(depth: i32, col: &Arr<i32>) -> i32 {
        let f: i32 = Gl::gl_create_framebuffers();
        let at: Arr<i32> = Arr::<i32>::new(col.len());
        for i in 0..col.len() {
            Gl::gl_named_framebuffer_texture(f, glc::GL_COLOR_ATTACHMENT0 + i, col[i], 0);
            at.set(i, glc::GL_COLOR_ATTACHMENT0 + i);
        }
        if depth != 0 { Gl::gl_named_framebuffer_texture(f, glc::GL_DEPTH_ATTACHMENT, depth, 0); }
        if col.len() > 0 { Gl::gl_named_framebuffer_draw_buffers(f, &at); } else {
            Gl::gl_named_framebuffer_draw_buffer(f, glc::GL_NONE);
            Gl::gl_named_framebuffer_read_buffer(f, glc::GL_NONE);
        }
        let s: i32 = Gl::gl_check_named_framebuffer_status(f, glc::GL_FRAMEBUFFER);
        if s != glc::GL_FRAMEBUFFER_COMPLETE { Ex::text(ExKind::Runtime, &cat!("framebuffer incomplete 0x", say!(s!("%x"), s))).throw(); }
        f
    }
    pub fn buffer(bytes: i64) -> i32 {
        let b: i32 = Gl::gl_create_buffers();
        Gl::gl_named_buffer_storage(b, bytes, glc::GL_DYNAMIC_STORAGE_BIT);
        b
    }
    /// Memory only the GPU touches, always in video memory. Fill it with put().
    pub fn local(bytes: i64) -> i32 {
        let b: i32 = Gl::gl_create_buffers();
        Gl::gl_named_buffer_storage(b, bytes, 0);
        b
    }
    pub fn put(buf: i32, at: i64, d: &Arr<i32>) {
        if d.len() == 0 { return; }
        let t: i32 = Gl::gl_create_buffers();
        Gl::gl_named_buffer_storage_3(t, d, 0);
        Gl::gl_copy_named_buffer_sub_data(t, buf, 0, at, d.len() as i64 * 4);
        Gl::gl_delete_buffers(t);
    }
    pub fn dispatch(w: i32, h: i32) { Gl::gl_dispatch_compute((w + 7) / 8, (h + 7) / 8, 1); }
    pub fn time(n: &Str) {
        if !Gpu::st().timing.get() { return; }
        if !Gpu::st().open.peek().is_null() {
            Gl::gl_query_counter(Gpu::st().Q.get(&Gpu::st().open.get())[(Gpu::st().tick.get() & 3) * 2 + 1], glc::GL_TIMESTAMP);
        }
        Gpu::st().open.set(n.clone());
        if n.is_null() { return; }
        let q: Arr<i32> = Gpu::st().Q.compute_if_absent(n.clone(), |k: &Str| {
            let a: Arr<i32> = Arr::<i32>::new(8);
            Gl::gl_create_queries(glc::GL_TIMESTAMP, &a);
            for x in a.iter() { Gl::gl_query_counter(x, glc::GL_TIMESTAMP); }
            return a.clone();
        });
        Gl::gl_query_counter(q[(Gpu::st().tick.get() & 3) * 2], glc::GL_TIMESTAMP);
    }
    pub fn end_frame() {
        if !Gpu::st().timing.get() { return; }
        Gpu::time(&Str::NULL);
        Gpu::st().tick.add(1);
        for e in Gpu::st().Q.entries().iter() {
            let q: Arr<i32> = e.get_value();
            let k: i32 = (Gpu::st().tick.get() & 3) * 2;
            if Gl::gl_get_query_objecti(q[k + 1], glc::GL_QUERY_RESULT_AVAILABLE) != 0 {
                let v: f64 = max(0., (Gl::gl_get_query_objecti64(q[k + 1], glc::GL_QUERY_RESULT) - Gl::gl_get_query_objecti64(q[k],
                    glc::GL_QUERY_RESULT)) as f64 / 1e6);
                Gpu::st().MS.merge(e.get_key(), v, |&a: &f64, &b: &f64| {
                    let a = Some(a);
                    let b = Some(b);
                    a.unwrap_or_else(|| rt::shared::null()) * 0.9 + b.unwrap_or_else(|| rt::shared::null()) * 0.1
                });
            }
        }
    }
    pub fn timings() -> Map<Str, f64> { Gpu::st().MS.clone() }
}

// ---- programs
#[derive(Default)]
#[repr(C)]
pub struct Prog {
    pub defs: Fin<Str>,
    pub files: Fin<Arr<Str>>,
    pub id: Var<i32>,
    pub loc: Fin<Map<Str, i32>>,
    pub stamp: Var<i64>,
}
impl rt::Obj for Prog {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 100, name: "engine.gfx.Gpu$Prog", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.files, to);
        rt::cycles::see(&self.loc, to);
    }
}
#[allow(dead_code)]
impl Prog {
    pub fn new(d: &Str, f: &Arr<Str>) -> Ref<Prog> {
        let it = Ref::<Prog>::alloc(); it.construct(d, f); it
    }
    pub fn construct(&self, d: &Str, f: &Arr<Str>) {
        Fin::init(&self.loc, Map::new());
        Fin::init(&self.defs, d.clone());
        Fin::init(&self.files, f.clone());
        self.build(true);
    }
    pub fn build(&self, must: bool) {
        if self.id.get() == 0 { self.id.set(Gl::program(&self.defs, &self.files)); }
        if self.id.get() == 0 && must && !Gpu::st().lenient.get() { Ex::text(ExKind::Runtime, &cat!("shader failed: ", Str::join_arr(&s!("+"),
            &self.files))).throw(); }
    }
    pub fn at(&self, n: &Str) -> i32 {
        self.loc.compute_if_absent(n.clone(), |k: &Str| Gl::gl_get_uniform_location(self.id.get(), k))
    }
    pub fn use_(&self) -> Ref<Prog> {
        Gl::gl_use_program(self.id.get());
        me(self)
    }
    pub fn i(&self, n: &Str, v: i32) -> Ref<Prog> {
        Gl::gl_program_uniform1i(self.id.get(), self.at(n), v);
        me(self)
    }
    pub fn f(&self, n: &Str, v: &Arr<f64>) -> Ref<Prog> {
        let l: i32 = self.at(n);
        if v.len() == 1 { Gl::gl_program_uniform1f(self.id.get(), l, v[0] as f32); } else if v.len() == 2 { Gl::gl_program_uniform2f(self.id.get(), l,
            v[0] as f32, v[1] as f32); } else if v.len() == 3 { Gl::gl_program_uniform3f(self.id.get(), l, v[0] as f32, v[1] as f32,
            v[2] as f32); } else { Gl::gl_program_uniform4f(self.id.get(), l, v[0] as f32, v[1] as f32, v[2] as f32, v[3] as f32); }
        me(self)
    }
    pub fn fv4(&self, n: &Str, v: &Arr<f32>) -> Ref<Prog> {
        Gl::gl_program_uniform4fv(self.id.get(), self.at(n), v);
        me(self)
    }
}

/// Buffer rewritten every frame. Three persistently mapped copies, so the CPU never waits for the GPU.
#[derive(Default)]
#[repr(C)]
pub struct Stream {
    pub id: Fin<i32>,
    pub map: Fin<Buf>,
    pub size: Fin<i64>,
    pub pad: Fin<i32>,
    pub k: Var<i32>,
    pub fence: Fin<Arr<i64>>,
}
impl rt::Obj for Stream {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 101, name: "engine.gfx.Gpu$Stream", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.map, to);
        rt::cycles::see(&self.fence, to);
    }
}
#[allow(dead_code)]
impl Stream {
    pub const SLOTS: i32 = 6;
    pub fn new(bytes: i64) -> Ref<Stream> {
        let it = Ref::<Stream>::alloc(); it.construct(bytes); it
    }
    pub fn construct(&self, bytes: i64) {
        Fin::init(&self.fence, Arr::<i64>::new(Stream::SLOTS));
        Fin::init(&self.pad, max(Gl::gl_get_integer(glc::GL_SHADER_STORAGE_BUFFER_OFFSET_ALIGNMENT), 256));
        Fin::init(&self.size, (bytes + self.pad.get() as i64 - 1) / self.pad.get() as i64 * self.pad.get() as i64);
        Fin::init(&self.id, Gl::gl_create_buffers());
        let fl: i32 = glc::GL_MAP_WRITE_BIT | glc::GL_MAP_PERSISTENT_BIT | glc::GL_MAP_COHERENT_BIT;
        Gl::gl_named_buffer_storage(self.id.get(), self.size.get() * Stream::SLOTS as i64, fl);
        Fin::init(&self.map, Gl::gl_map_named_buffer_range(self.id.get(), 0, self.size.get() * Stream::SLOTS as i64, fl));
        if self.map.is_null() {
            Ex::text(ExKind::IllegalState, &s!("Cannot allocate graphics upload buffer. Try Safe Mode.")).throw();
        }
    }
    /// The next part to write to. Everything drawn from the part before must have been sent by now; a part the graphics card still reads is waited for, or
    /// pictures would show each other's things.
    pub fn next(&self) -> Buf {
        if self.fence[self.k.get()] != 0 { Gl::gl_delete_sync(self.fence[self.k.get()]); }
        self.fence.set(self.k.get(), Gl::gl_fence_sync(glc::GL_SYNC_GPU_COMMANDS_COMPLETE, 0));
        self.k.set((self.k.get() + 1) % Stream::SLOTS);
        if self.fence[self.k.get()] != 0 {
            while Gl::gl_client_wait_sync(self.fence[self.k.get()], glc::GL_SYNC_FLUSH_COMMANDS_BIT, 100000000) == glc::GL_TIMEOUT_EXPIRED {}
            Gl::gl_delete_sync(self.fence[self.k.get()]);
            self.fence.set(self.k.get(), 0);
        }
        let b: Buf = self.map.duplicate().little();
        b.set_position((self.k.get() as i64 * self.size.get()) as i32).set_limit(((self.k.get() + 1) as i64 * self.size.get()) as i32);
        b.slice().little()
    }
    pub fn bind(&self, slot: i32) {
        Gl::gl_bind_buffer_range(glc::GL_SHADER_STORAGE_BUFFER, slot, self.id.get(), self.k.get() as i64 * self.size.get(), self.size.get());
    }
    pub fn offset(&self) -> i64 { self.k.get() as i64 * self.size.get() }
    pub fn capacity(&self) -> i64 { self.size.get() }
}

