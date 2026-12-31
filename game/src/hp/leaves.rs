#[allow(unused_imports)]
use crate::prelude::*;

/// The long story under all the small ones. In every old place whose pages the hero reads lies a loose leaf by the same hand:
/// the foreman who built the first towns, and what he left undone. It explains why the wells went dark, why the dead walk,
/// why golems wait and gruks ask for toll. Seven leaves tell it, and then it is the hero's turn to pay some of it back.
#[derive(Default)]
#[repr(C)]
pub struct Leaves {
    pub g: Fin<Ref<Game>>,
    /// Leaves found so far.
    pub found: Var<i32>,
    /// The debt is paid.
    pub paid: Var<bool>,
    pub peace: Var<i32>,
}
impl rt::Obj for Leaves {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 290, name: "hp.Leaves", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.g, to); }
}
/// What all of `Leaves` share.
#[derive(Default)]
pub struct LeavesStatics { pub TEXT: Fin<Arr<Arr<Str>>>, }
static LEAVES_STATICS: rt::shared::Statics<LeavesStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Leaves {
    /// Old places that must be put right without a fight before the debt counts as paid.
    pub const DEBT: i32 = 3;
    #[inline]
    pub fn st() -> &'static LeavesStatics { LEAVES_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static LeavesStatics) {
        Fin::init(&st.TEXT, arr![arr![s!("The List"), s!("Whoever finds this: I was the foreman. I had a hundred masons, forty clay men and one list. The wall, the wells, the lamps in the wells, the road between the towns.\nI have crossed out nearly everything. This place I have not.")], arr![s!("The Clay Men"), s!("The clay men do not tire. They carry, they stop, they wait for me to say the word. I told the ones below that I would be back before evening.\nI say that to everyone. I had not meant it as a lie.")], arr![s!("The Light in the Wells"), s!("We hung a shining stone in every well, so that what lives in the water would stay clear and mild. Then the winter was long, and someone asked whether the stones give warmth. They do, a little.\nI signed the paper. I did not ask what the water would do in the dark.")], arr![s!("What We Borrowed"), s!("From the old graves we took only what nobody needed. A cup. A bell. One crown, for the opening of the gate. I wrote “borrowed” beside each of them, in my own hand.\nThe dead can read. I had not thought of that.")], arr![s!("The Toll"), s!("The gruks were here before the road. We promised their chief a share of every cart. It was a good promise, and it lasted until the first hard year.\nThen we called them thieves. It was easier to build a fence than to pay.")], arr![s!("An Hour Too Many"), s!("I am old. I asked the Hour, the one that was left over, for time enough to go round and put it right. It is kind, but it is only an hour.\nI spent it writing this down and carrying it to the places where it belongs. Perhaps that was the wrong use for it. Perhaps it was the only one.")], arr![s!("For the One Who Comes After"), s!("Now you have the whole list. Give the light back. Give the crown back. Pay for the road. Tell the clay men that the day is over.\nYou do not have to do all of it, and you do not have to do it well. I only ask you to begin. I pressed my hand into the first wall, low down on the left. Put yours beside it when you pass.")]]);
    }
    pub fn new(g: &Ref<Game>) -> Ref<Leaves> {
        let it = Ref::<Leaves>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) { Fin::init(&self.g, g.clone()); }
    /// The hero read the pages of one more old place.
    pub fn leaf(&self) {
        if self.found.get() >= Leaves::st().TEXT.len() { return; }
        let t: Arr<Str> = Leaves::st().TEXT[self.found.inc()].clone();
        self.g.player.peek().lore.fresh.add(1);
        let n: i32 = self.found.get();
        self.g.later(1.2, &{
            let t = t.clone();
            let this = me(self);
            fun!(move || {
                this.g.hud.goal(&cat!("A loose leaf fell out: ", t[0].clone(), " (", n, " of ", Leaves::st().TEXT.len(), ")"));
                this.g.sound.ui(&s!("bell"), 0.4, 1.2);
            })
        });
        self.g.player.peek().growth.gain(40.);
        if self.found.get() == Leaves::st().TEXT.len() {
            self.g.player.peek().growth.gain(300.);
            self.g.done.add(s!("the foreman"));
            self.hammer();
        }
    }
    /// His old hammer is wrapped in the last leaf.
    pub fn hammer(&self) {
        let t: Ref<items::Tool> = items::Tool::new_7(items::Type::HAMMER, 5, 3, 0, Rarity::LEGENDARY, Power::GIANT, Power::LASTING);
        t.name.set(s!("The Foreman's Word"));
        let s: Ref<items::Stack> = items::Stack::new(&t);
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        self.g.hud.got(&items::Stack::new(&t));
        if self.g.player.peek().bag.add(&s) > 0 { self.g.drop_(&s, a.m.x(), a.m.y() + 1., a.m.z(), 0., 2., 0.); }
    }
    /// An old place was put right without a fight.
    pub fn peace(&self) {
        self.peace.add(1);
        if self.paid.get() || !self.complete() || self.peace.get() < Leaves::DEBT { return; }
        self.paid.set(true);
        self.g.player.peek().growth.gain(400.);
        self.g.later(6., &{
            let this = me(self);
            fun!(move || {
                this.g.hud.banner(&s!("The list is done"), &s!("Somewhere a hundred hands are being washed"));
                this.g.player.peek().a.act(Gesture::CHEER);
                if this.g.player.peek().perks.n(Perk::HANDS) < Perk::HANDS.most.get() { this.g.player.peek().perks.give(Perk::HANDS); }
            })
        });
    }
    pub fn complete(&self) -> bool { self.found.get() >= Leaves::st().TEXT.len() }
    pub fn peaces(&self) -> i32 { self.peace.get() }
    /// What to do next, in a few words.
    pub fn task(&self) -> Str {
        if !self.complete() { cat!("Read the old pages of more places: leaf ", self.found.get(), " of ", Leaves::st().TEXT.len()) } else if !self.paid.get() {
            cat!("Give back what was taken: ", min(Leaves::DEBT, self.peace.get()), " of ", Leaves::DEBT, " places at peace")
        } else { s!("The list is done") }
    }
    pub fn about(&self) -> Str {
        if self.found.get() == 0 {
            s!("They say the first towns were built by one foreman with a hundred masons, and that he left in the middle of the work. Nobody remembers why. Perhaps the old places do.")
        } else { Leaves::st().TEXT[self.found.get() - 1][1].clone() }
    }
    /// The leaves found so far.
    pub fn pages(&self) -> List<Arr<Str>> {
        let l: List<Arr<Str>> = List::new();
        {
            let mut i: i32 = 0;
            while i < self.found.get() {
                l.add(Leaves::st().TEXT[i].clone());
                i += 1;
            }
        }
        l
    }
    pub fn clear(&self) {
        self.found.set(self.peace.put(0));
        self.paid.set(false);
    }
    pub fn write(&self, o: &Output) {
        o.write_int(self.found.get());
        o.write_int(self.peace.get());
        o.write_boolean(self.paid.get());
    }
    pub fn read(&self, i: &Input) {
        self.found.set(i.read_int());
        self.peace.set(i.read_int());
        self.paid.set(i.read_boolean());
    }
}

