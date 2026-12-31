#[allow(unused_imports)]
use crate::prelude::*;

/// What the signposts along the trails of realms say (core/src/realm/trail.rs plans them).
#[derive(Default)]
#[repr(C)]
pub struct Trail { pub posts: Fin<List<Ref<Post>>>, }
impl rt::Obj for Trail {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 411, name: "hp.Trail", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.posts, to); }
}
/// What all of `Trail` share.
#[derive(Default)]
pub struct TrailStatics {
    pub WAYS: Fin<Arr<Str>>,
    pub KINDS: Fin<Arr<Str>>,
}
static TRAIL_STATICS: rt::shared::Statics<TrailStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Trail {
    /// Cells whose trails may come close to a place, to each side.
    pub const BACK: i32 = 2;
    pub const ON: i32 = 1;
    #[inline]
    pub fn st() -> &'static TrailStatics { TRAIL_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static TrailStatics) {
        Fin::init(&st.WAYS, arr![s!("East"), s!("South-east"), s!("South"), s!("South-west"), s!("West"), s!("North-west"), s!("North"), s!("North-east")]);
        Fin::init(&st.KINDS, arr![s!("a hamlet"), s!("a village"), s!("a town"), s!("the great town of this land"), s!("nobody lives there any more")]);
    }
    pub fn new(n: &Ref<core::Numbers>) -> Ref<Trail> {
        let it = Ref::<Trail>::alloc(); it.construct(n); it
    }
    pub fn construct(&self, n: &Ref<core::Numbers>) {
        Fin::init(&self.posts, List::new());
        for k in (1..=n.i()).rev() {
            let x: i32 = n.i();
            let y: i32 = n.i();
            let z: i32 = n.i();
            let l: List<Ref<Arrow>> = List::new();
            for i in (1..=n.i()).rev() {
                let way: i32 = n.i();
                let kind: i32 = n.i();
                let name: Str = cat!(if kind == 4 { s!("Old ") } else { s!("") }, Town::name(n.i()));
                l.add(Arrow::new(way, kind, &name, n.i(), n.i(), n.i()));
            }
            self.posts.add(Post::new(x, y, z, &l));
        }
    }
    /// How far something is, in words for a walker: about 4.3 blocks a second.
    pub fn far(d: i32) -> Str {
        let min: i32 = round_f(d as f32 / 258.);
        if d < 40 { s!("Right here") } else {
            cat!((d + 5) / 10 * 10, " blocks, ", if min < 1 { s!("less than a minute") } else if min == 1 { s!("about a minute") } else { cat!("about ", min,
                " minutes") }, " on foot")
        }
    }
    pub fn WAY(i: i32) -> Str { Trail::st().WAYS[i].clone() }
    pub fn KIND(i: i32) -> Str { Trail::st().KINDS[i].clone() }
}

/// One arrow: way as eighths from east over south, kind 0 to 3 a settlement by size and 4 a ruin.
#[derive(Default)]
#[repr(C)]
pub struct Arrow {
    pub way: i32,
    pub kind: i32,
    pub name: Str,
    pub x: i32,
    pub z: i32,
    pub far: i32,
}
impl rt::Obj for Arrow {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 412, name: "hp.Trail$Arrow", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.way, &o.way) && rt::Key::same(&self.kind, &o.kind) && rt::Key::same(&self.name, &o.name) && rt::Key::same(&self.x, &o.x)
            && rt::Key::same(&self.z, &o.z) && rt::Key::same(&self.far, &o.far))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.way)), rt::Key::hash(&self.kind)),
            rt::Key::hash(&self.name)), rt::Key::hash(&self.x)), rt::Key::hash(&self.z)), rt::Key::hash(&self.far)))
    }
}
#[allow(dead_code)]
impl Arrow {
    pub fn new(way: i32, kind: i32, name: &Str, x: i32, z: i32, far: i32) -> Ref<Arrow> { Ref::new(Arrow { way, kind, name: name.clone(), x, z, far }) }
}

#[derive(Default)]
#[repr(C)]
pub struct Post {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub arrows: List<Ref<Arrow>>,
}
impl rt::Obj for Post {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 413, name: "hp.Trail$Post", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.arrows, to); }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.x, &o.x) && rt::Key::same(&self.y, &o.y) && rt::Key::same(&self.z, &o.z) && rt::Key::same(&self.arrows, &o.arrows))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.x)), rt::Key::hash(&self.y)), rt::Key::hash(&self.z)),
            rt::Key::hash(&self.arrows)))
    }
}
#[allow(dead_code)]
impl Post {
    pub fn new(x: i32, y: i32, z: i32, arrows: &List<Ref<Arrow>>) -> Ref<Post> { Ref::new(Post { x, y, z, arrows: arrows.clone() }) }
    pub fn is(&self, px: i32, py: i32, pz: i32) -> bool {
        py >= self.y && py <= self.y + 3 && (px - self.x).abs() + (pz - self.z).abs() <= (if py == self.y + 2 { 1 } else { 0 })
    }
    /// The page that opens when somebody reads it.
    pub fn text(&self) -> Str {
        let b: Text = Text::new();
        let mut way: i32 = -1;
        for a in self.arrows.look() {
            if b.len() > 0 { b.append(&(if a.way == way { s!("\n") } else { s!("\n\n") })); }
            b.append(&(if a.way == way { s!("Further on: ") } else { cat!(Trail::st().WAYS[a.way].clone(),
                ": ") })).append(&a.name).append(&s!(", ")).append(&Trail::st().KINDS[a.kind].clone()).append(&s!(". ")).append(&Trail::far(a.far));
            way = a.way;
        }
        b.to_str()
    }
}

