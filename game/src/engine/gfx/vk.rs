#[allow(unused_imports)]
use crate::prelude::*;

/// The Rust library that draws with Vulkan (see the vulkan folder). Only Gl and Window use this.
pub struct Vk;
/// What all of `Vk` share.
#[derive(Default)]
pub struct VkStatics {
    pub NONE: Fin<Seg>,
    pub KNOWN: Fin<Map<Str, Ref<Known>>>,
    pub LOC: Fin<List<Map<Str, i32>>>,
}
static VK_STATICS: rt::shared::Statics<VkStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Vk {
    #[inline]
    pub fn st() -> &'static VkStatics { VK_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static VkStatics) {
        Fin::init(&st.NONE, Seg::NULL);
        Fin::init(&st.KNOWN, Map::new());
        Fin::init(&st.LOC, List::new());
    }
    pub fn bad(t: &Ex) -> Ex {
        let mut e: Ex = Default::default();
        if ({ e = t.clone(); e.is(Catch::Only(ExKind::Error)) }) { e.clone().throw(); }
        let mut r: Ex = Default::default();
        if ({ r = t.clone(); r.is(Catch::Runtime) }) { r.clone() } else { Ex::caused(ExKind::Runtime, t) }
    }
    pub fn of(b: &Buf) -> Seg { if b.is_null() { Vk::st().NONE.clone() } else { Seg::of_buf(b) } }
    pub fn spirv() -> Path { Path::of(&rt::text::setting_or(&s!("engine.spirv"), &s!("spirv"))).to_absolute_path() }
    pub fn start(hwnd: i64, w: i32, h: i32) {
        {
            let why: Seg = Seg::room(1024);
            if (unsafe {
                crate::native::vk_start(hwnd as _, w as _, h as _, Seg::of_text(&Vk::spirv().to_str()).ptr() as _, why.ptr() as _, 1024 as _)
            }) as i32 != 0 { Ex::text(ExKind::Runtime, &cat!("Vulkan could not be started: ", why.text())).throw(); }
            Vk::names();
        }
    }
    pub fn about(what: i32) -> Str {
        {
            let s: Seg = Seg::room(512);
            unsafe { crate::native::vk_about(what as _, s.ptr() as _, 512 as _) };
            return s.text();
        }
    }
    pub fn names() {
        for l in Files::read_all_lines(&Vk::spirv().resolve(&s!("programs.txt"))).iter() {
            let p: Arr<Str> = l.split_most(&s!("\\|"), -1);
            let m: Map<Str, i32> = Map::new();
            let mut o: i32 = 0;
            for u in p[3].split(&s!(";")).iter() {
                if u.is_blank() { continue; }
                let w: Arr<Str> = u.trim().split_most(&s!("\\s+"), 2);
                let mut n: Str = w[1].replace_all(&s!("\\s"), &s!(""));
                let mut many: i32 = 0;
                if n.ends_with(&s!("]")) {
                    many = parse_int(&n.substring_to(n.index_of('[' as u16 as i32) + 1, n.len() - 1));
                    n = n.substring_to(0, n.index_of('[' as u16 as i32));
                }
                let size: i32 = match w[0].clone().as_str() {
                    "int" | "uint" | "bool" | "float" => { 4 }
                    "vec2" | "ivec2" | "uvec2" => { 8 }
                    "vec3" | "ivec3" | "uvec3" => { 12 }
                    "vec4" | "ivec4" | "uvec4" => { 16 }
                    _ => { Ex::text(ExKind::IllegalState, &u).throw(); }
                };
                let al: i32 = if many > 0 { 16 } else if size == 12 { 16 } else { size };
                o = (o + al - 1) / al * al;
                m.put_quiet(n.clone(), o);
                for i in 0..many { m.put_quiet(cat!(n, "[", i, "]"), o + i * 16); }
                o += if many > 0 { many * 16 } else { size };
            }
            if o > 1024 { Ex::text(ExKind::IllegalState, &cat!(p[2].clone(), " has too many uniforms")).throw(); }
            Vk::st().KNOWN.put_quiet(cat!(p[0].clone(), "|", p[1].clone()), Known::new(&p[2], &m));
        }
    }
    pub fn program(defs: &Str, files: &Arr<Str>) -> i32 {
        let k: Ref<Known> = Vk::st().KNOWN.get(&cat!(defs, "|", Str::join_arr(&s!(" "), files)));
        if k.is_null() {
            Log::error(&cat!("no compiled shaders for ", Str::join_arr(&s!("+"), files), " [", defs, "]"), &Ex::NULL);
            return 0;
        }
        {
            let id: i32 = (unsafe {
                crate::native::vk_program(Seg::of_text(&k.name).ptr() as _, (if files.len() == 1 { 1 } else { 0 }) as _)
            }) as i32;
            while Vk::st().LOC.size() <= id { Vk::st().LOC.add(Map::NULL); }
            Vk::st().LOC.set(id, k.at.clone());
            return id;
        }
    }
    pub fn at(p: i32, n: &Str) -> i32 {
        let m: Map<Str, i32> = if p < Vk::st().LOC.size() { Vk::st().LOC.get(p) } else { Map::NULL };
        if m.is_null() { -1 } else { m.get_or_default(n, -1) }
    }
}

// ---- programs: which compiled shaders belong to a request, and where each loose uniform lives (std140)
#[derive(Default)]
#[repr(C)]
pub struct Known {
    pub name: Str,
    pub at: Map<Str, i32>,
}
impl rt::Obj for Known {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 116, name: "engine.gfx.Vk$Known", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.at, to); }
}
#[allow(dead_code)]
impl Known {
    pub fn new(name: &Str, at: &Map<Str, i32>) -> Ref<Known> { Ref::new(Known { name: name.clone(), at: at.clone() }) }
}

