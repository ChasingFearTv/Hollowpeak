#[allow(unused_imports)]
use crate::prelude::*;

/// A settlement of realms that came to an end (core/src/realm/ruin.rs): planned whole, then broken by one thing that happened to it.
#[derive(Default)]
#[repr(C)]
pub struct Ruin {
    pub x: Fin<i32>,
    pub y: Fin<i32>,
    pub z: Fin<i32>,
    pub folk: Fin<i32>,
    pub event: Fin<i32>,
    pub radius: Fin<i32>,
    pub buildings: Fin<i32>,
    pub rooms: Fin<i32>,
    pub name: Fin<Str>,
    /// The chest that is worth the way, and the lectern with the pages.
    pub prize: Fin<Arr<i32>>,
    pub book: Fin<Arr<i32>>,
    /// Where one can stand and get to both.
    pub start: Fin<Arr<i32>>,
}
impl rt::Obj for Ruin {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 367, name: "hp.Ruin", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.prize, to);
        rt::cycles::see(&self.book, to);
        rt::cycles::see(&self.start, to);
    }
}
/// What all of `Ruin` share.
#[derive(Default)]
pub struct RuinStatics {
    pub EVENTS: Fin<Arr<Str>>,
    pub ABOUT: Fin<Arr<Str>>,
    /// What somebody wrote down before leaving. Each tells where the chest is.
    pub PAGES: Fin<Arr<Str>>,
}
static RUIN_STATICS: rt::shared::Statics<RuinStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Ruin {
    pub const REACH: i32 = 130;
    #[inline]
    pub fn st() -> &'static RuinStatics { RUIN_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static RuinStatics) {
        Fin::init(&st.EVENTS, arr![s!("Drowned Quay"), s!("Bellfall"), s!("Briar Crown")]);
        Fin::init(&st.ABOUT, arr![s!("Drowned quay. The low streets went to the water"), s!("Fallen town. The bell tower lies across the square"),
            s!("Overgrown town. The forest came through the wall")]);
        Fin::init(&st.PAGES, arr![s!("The harbor master wrote every spring how far the water had come up the steps. In the last spring there were no steps left.\n\nOne house stands on rock. We laid the long walk to it on posts, high enough for any tide, and carried there what the town still owned.\n\nMind the edge. There are planks missing."), s!("Master Orrin said the foundations would hold a bigger bell. They held it for nine days.\n\nIt fell across the square at noon, and the old arcade caught it. You can still walk through below.\n\nThe sexton keeps the alms in the stump of the tower, where the door faces the square. Nobody else likes to go in there."), s!("First the roots lifted the wall. Then there was a birch in the baker's yard, and nobody had planted it.\n\nWe left the houses on that side one after the other. The chapel we never closed. It has moss for a carpet now, and the birds sing the hours.\n\nWhat we could not carry stands inside, away from the door.")]);
    }
    pub fn new(n: &Ref<core::Numbers>) -> Ref<Ruin> {
        let it = Ref::<Ruin>::alloc(); it.construct(n); it
    }
    pub fn construct(&self, n: &Ref<core::Numbers>) {
        Fin::init(&self.x, n.i());
        Fin::init(&self.y, n.i());
        Fin::init(&self.z, n.i());
        Fin::init(&self.name, cat!("Old ", Town::name(n.i())));
        Fin::init(&self.folk, n.i());
        Fin::init(&self.event, n.i());
        Fin::init(&self.radius, n.i());
        Fin::init(&self.buildings, n.i());
        Fin::init(&self.rooms, n.i());
        Fin::init(&self.prize, n.set_i(3));
        Fin::init(&self.start, n.set_i(3));
        Fin::init(&self.book, n.set_i(3));
    }
    pub fn tag(&self, what: &Str) -> Str { cat!(what, ":", self.x.get(), ":", self.z.get()) }
    pub fn holds(&self, px: f64, pz: f64) -> bool {
        hypot(px - self.x.get() as f64, pz - self.z.get() as f64) < (self.radius.get() + 14) as f64
    }
}

