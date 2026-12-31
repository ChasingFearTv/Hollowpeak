#[allow(unused_imports)]
use crate::prelude::*;

/// The smaller relatives of the great monsters, and the companions of cottages and gardens. Each has a body of its own and lives, fights and eats like its
/// family.
pub struct Kin;
/// What all of `Kin` share.
#[derive(Default)]
pub struct KinStatics {
    pub SIZE: Fin<Map<Str, Arr<f64>>>,
    pub GREAT: Fin<Map<actor::Kind, f64>>,
    pub ALL: Fin<List<Ref<One>>>,
    pub BY: Fin<Map<actor::Kind, List<Ref<One>>>>,
}
static KIN_STATICS: rt::shared::Statics<KinStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Kin {
    /// How much larger they stand in the world than their models were made.
    pub const GROWN: f64 = 2.;
    /// Smallest scale any of the great ones is born with, and the most a relative varies.
    pub const LEAST: f64 = 0.9;
    pub const MOST: f64 = 1.06;
    /// The bulk of a wolf in metres: the side of a box that holds as much as the one around it.
    pub const WOLF: f64 = 0.88;
    #[inline]
    pub fn st() -> &'static KinStatics { KIN_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static KinStatics) {
        Fin::init(&st.SIZE, Map::new());
        Fin::init(&st.GREAT, Map::new());
        Fin::init(&st.ALL, List::new());
        Fin::init(&st.BY, Map::sorted());
        {
            Kin::f(actor::Kind::TOLLKEEPER, 1.15, &arr![s!("Tin Toller:Wears a tin mug and collects for a bridge that fell down."),
                s!("Rope Ringer:Pulls the bell nobody hears any more."), s!("Chapel Chime:Painted by somebody who cared."),
                s!("Foundry Knell:Still warm from the casting."), s!("Verdigris Watch:Has stood in the rain for a hundred years, and grown a garden.")]);
            Kin::f(actor::Kind::SEXTON, 1.20, &arr![s!("Dust Clerk:Writes down everybody who is buried, and does not need to look."),
                s!("Pew Tender:Keeps the candles, and a hat against the sun."), s!("Votive Keeper:Has sealed its eyes with wax."),
                s!("Shroud Singer:Hums while it digs."), s!("Cairn Deacon:Carries the stones itself.")]);
            Kin::f(actor::Kind::GUTTER, 0.85, &arr![s!("Cellar Sneak:Knows every cellar and all their cheese."),
                s!("Rind Gnawer:Has eaten well, and means to go on."), s!("Drain Runner:Gone before you have seen it."),
                s!("Candle Thief:Nobody knows what it does with them."), s!("Scrap Foreman:Gives the orders, and wears the helmet.")]);
            Kin::f(actor::Kind::SALT, 1.30, &arr![s!("Brine Deckhand:Still in the striped shirt of the ship."), s!("Bilge Lurker:More seaweed than sailor."),
                s!("Barnacle Mate:The barnacles are the captain now."), s!("Shackle Wader:Broke the chain, but not the habit."),
                s!("Reef Diver:Went down to look, and stayed.")]);
            Kin::f(actor::Kind::WAX, 0.95, &arr![s!("Wickling:A candle that got up and left."), s!("Tallow Drip:Never quite dry."),
                s!("Honeycomb Walker:Smells of summer."), s!("Soot Apostle:Burned down once already."), s!("Votive Cluster:Three wishes that grew together.")]);
            Kin::f(actor::Kind::HAG, 1.10, &arr![s!("Twig Knuckle:Collects leaves, and names them."), s!("Burr Sister:Holds on to whoever passes."),
                s!("Rose Crone:Beautiful, from a distance."), s!("Marsh Aunt:Somebody's aunt, surely."), s!("Pitch Matron:Sticky, and stern about it.")]);
            Kin::f(actor::Kind::HOUND, 0.70, &arr![s!("Dust Pup:Digs where it should not."), s!("Chapel Cur:The bell tells you it is coming."),
                s!("Marrow Sniffer:Finds bones that nobody has lost."), s!("Black Parish:Walks behind the last cart home."),
                s!("Gravel Mastiff:Slow to anger, and slower to stop.")]);
            Kin::f(actor::Kind::BASILISK, 0.55, &arr![s!("Shard Skink:Suns itself on crystals."), s!("Prism Newt:Changes colour when it is embarrassed."),
                s!("Quartz Creeper:Rings when it runs."), s!("Bottleback:Light falls right through its sail."),
                s!("Mirror Frill:Shows you yourself, and hopes that you run.")]);
            Kin::f(actor::Kind::MANTICORE, 0.85, &arr![s!("Rust Cub:Has not grown into its tail."), s!("Grotto Stalker:You hear the drip, not the paws."),
                s!("Dune Pouncer:Sleeps under the sand with its ears out."), s!("Briar Barb:Brings half the hedge along."),
                s!("Crag Brute:Uses its head on rocks.")]);
            Kin::f(actor::Kind::TOAD, 0.50, &arr![s!("Button Croaker:Wears its mushroom with pride."), s!("Bog Gulp:The noise is the warning."),
                s!("Mosscap Hopper:All legs, and no plan."), s!("Lantern Toad:Lights the marsh for everybody."), s!("Sour Puff:Tastes the way it looks.")]);
            Kin::f(actor::Kind::BARROW, 0.75, &arr![s!("Pebble Piglet:Collects stones on its back."), s!("Ditch Rooter:Ploughs fields nobody owns."),
                s!("Slateback:Built like a roof."), s!("Lichen Tusk:Older than it looks."), s!("Cairn Charger:Took the gravestones along.")]);
            Kin::f(actor::Kind::LYNX, 0.80, &arr![s!("Frost Kit:Small paws, cold paws."), s!("Snowdrift Prowler:Mostly fur."),
                s!("Needle Paw:Walks on ice as if it were moss."), s!("Blue Hail:Comes with the storm."),
                s!("Hoarfang:The winter it was born in never ended.")]);
            Kin::f(actor::Kind::LICH, 1.25, &arr![s!("Ash Novice:Failed one exam too many."), s!("Ink Hexer:Spells well, in both senses."),
                s!("Violet Cantor:Sings the parts in the margin."), s!("Crown Shard:Is sure that it was somebody."),
                s!("Dusk Acolyte:Carries the moon on its back.")]);
            Kin::f(actor::Kind::COLOSSUS, 1.15, &arr![s!("Root Stub:Somebody cut the tree, and it minded."), s!("Bark Knocker:Knock, and it knocks back."),
                s!("Moss Hauler:Moves the stones when nobody looks."), s!("Amber Sapling:Autumn on two legs."),
                s!("Shrine Sprout:Grew through a chapel, and kept the arch.")]);
            Kin::f(actor::Kind::HYDRA, 0.95, &arr![s!("Twin Snapper:Two heads, one stomach."), s!("Mire Fork:Cannot decide where to go."),
                s!("Cinder Brood:The youngest is the angriest."), s!("Pool Striker:Strikes from under the lilies."),
                s!("Garnet Triad:Three opinions about everything.")]);
            Kin::f(actor::Kind::DRAKE, 0.95, &arr![s!("Rafter Imp:Lives over the market, eats the pigeons' bread."),
                s!("Tile Skipper:Knows every roof in town."), s!("Soot Glider:Sleeps in chimneys."), s!("Gutter Drake:Drinks where the rain runs off."),
                s!("Brass Roost:Guards a weathercock.")]);
            Kin::f(actor::Kind::MOON, 0.60, &arr![s!("Duskmote:Comes when the lamps go out."), s!("Pollen Veil:Carries spring from field to field."),
                s!("Sleepdust:You did not mean to sit down."), s!("Silver Glint:A piece of the moon that got lost."),
                s!("Eclipse Moth:Seen once in a lifetime, they say.")]);
            Kin::f(actor::Kind::WIDOW, 0.50, &arr![s!("Pin Walker:Dropped by a tailor."), s!("Spool Spinner:Never runs out of thread."),
                s!("Latch Skitter:Opens what you have locked."), s!("Gem Watcher:Sees you from six sides."), s!("Anvil Crawler:A smith's bad idea.")]);
            Kin::p(&s!("Kettle Sprite"), 0.55, Items::TONIC, &s!("Always on the boil. Pours something warm for whoever looks tired."));
            Kin::p(&s!("Flour Mouse"), 0.50, Items::BREAD, &s!("Bakes at night, and leaves a loaf on the sill."));
            Kin::p(&s!("Button Dormouse"), 0.50, Blocks::SAPLING, &s!("Forgets where it has buried its acorns, so there are woods."));
            Kin::p(&s!("Brook Otter"), 0.50, Items::FISH, &s!("Juggles stones, and shares its fish."));
            Kin::p(&s!("Honey Puff"), 0.55, Items::HONEY, &s!("Too round to fly, and has never been told."));
            Kin::p(&s!("Thimble Hedgehog"), 0.45, Items::BERRIES, &s!("Carries the berries home on its back."));
            Kin::p(&s!("Hearth Corgi"), 0.60, Items::BONES, &s!("Herds sheep, children and guests."));
            Kin::p(&s!("Dew Gecko"), 0.40, Blocks::FL_WHITE, &s!("Drinks the morning from the flowers."));
            Kin::p(&s!("Loaf Cat"), 0.50, Items::FEATHER, &s!("Sits. Purrs. Owns the house."));
            Kin::p(&s!("Rain Peeper"), 0.42, Blocks::LILY, &s!("Sings before the rain, and holds its own umbrella."));
            Kin::p(&s!("Truffle Pig"), 0.60, Items::SHROOM, &s!("Smells a mushroom through a yard of soil."));
            Kin::p(&s!("Woolly Lamb"), 0.60, Blocks::WOOL, &s!("Leaves tufts of wool on every fence."));
            Kin::p(&s!("Stitch Beetle"), 0.40, Items::FIBER, &s!("Brings its own thread."));
            Kin::p(&s!("Bookmark Owl"), 0.55, Items::PESO, &s!("Reads by moonlight, and remembers the page."));
            Kin::p(&s!("Acorn Warden"), 0.50, Items::APPLE, &s!("Keeps count of every tree."));
            Kin::p(&s!("Pond Duck"), 0.50, Items::EGG, &s!("Follows whoever has bread."));
            Kin::p(&s!("Teacup Wyrm"), 0.55, Items::COALS, &s!("The smallest dragon there is. Keeps the tea warm."));
            Kin::p(&s!("Quilt Moth"), 0.45, Items::SILK, &s!("Patches the holes that other moths make."));
            for o in Kin::st().ALL.iter() { Kin::st().BY.compute_if_absent(o.of, |&k: &actor::Kind| List::new()).add(o.clone()); }
        }
    }
    /// How much larger one of them stands. Companions twice; a wild relative about as big as a wolf, whatever its shape.
    pub fn grown(c: &Ref<Cast>, o: &Ref<One>) -> f64 {
        if o.pal() { return Kin::GROWN; }
        let a: Arr<f64> = Kin::st().SIZE.compute_if_absent(o.key(), |k: &Str| {
            let b: Arr<f64> = Models::box_(k);
            return arr![b[4] - b[1], max(b[3] - b[0], b[5] - b[2]), ((b[3] - b[0]) * (b[4] - b[1]) * (b[5] - b[2])).cbrt()];
        });
        min(Kin::WOLF / a[2], min(1.22 / a[0], 1.60 / a[1]))
    }
    /// How much larger a kind stands than its model: great ones tower over their small relatives, at least twice as tall and twice as long, and the smallest
    /// animals are no mice either.
    pub fn great(c: &Ref<Cast>, k: actor::Kind) -> f64 {
        match k {
            actor::Kind::RABBIT => { return 1.85; }
            actor::Kind::HEN => { return 1.6; }
            actor::Kind::GLOB => { return 1.25; }
            actor::Kind::SKITTER | actor::Kind::PIG => { return 1.2; }
            actor::Kind::BOAR => { return 1.1; }
            _ => {}
        }
        if k == actor::Kind::PAL || !Kin::st().BY.contains_key(&k) { return 1.; }
        let have: Option<f64> = Kin::st().GREAT.get(&k);
        if !have.is_none() { return have.unwrap_or_else(|| rt::shared::null()); }
        let b: Arr<f32> = c.get(&k.model).bounds();
        let tall: f64 = (b[4] - b[1]) as f64;
        let big: f64 = max(b[3] - b[0], b[5] - b[2]) as f64;
        let mut g: f64 = 1.;
        for o in Kin::family(k).iter() {
            if o.here() {
                let s: f64 = Kin::grown(c, &o) * 2.03 * Kin::MOST / Kin::LEAST;
                let a: Arr<f64> = Kin::st().SIZE.get(&o.key());
                g = max(g, max(a[0] * s / tall, a[1] * s / big));
            }
        }
        Kin::st().GREAT.put_quiet(k, g);
        g
    }
    /// Its way through doors: a body may be larger than the place it needs.
    pub fn fits(was: f64, now: f64, door: f64) -> f64 { if now <= door { now } else { max(was, door) } }
    pub fn f(k: actor::Kind, tall: f64, n: &Arr<Str>) {
        for i in 0..n.len() {
            let c: i32 = n[i].index_of(':' as u16 as i32);
            Kin::st().ALL.add(One::new(&n[i].substring_to(0, c), k, i, tall * (0.92 + i as f64 * 0.05), 0, &n[i].substring(c + 1)));
        }
    }
    pub fn p(n: &Str, tall: f64, gift: i32, about: &Str) { Kin::st().ALL.add(One::new(n, actor::Kind::PAL, 1, tall, gift, about)); }
    pub fn of(name: &Str) -> Ref<One> {
        for o in Kin::st().ALL.look() {
            if o.name.equals(name) { return o.clone(); }
        }
        Ref::NULL
    }
    pub fn family(k: actor::Kind) -> List<Ref<One>> { Kin::st().BY.get_or_default(&k, List::new()) }
    /// One of a family that has a body, rare ones rarely. Null when there is none.
    pub fn pick(k: actor::Kind, r: &Random) -> Ref<One> {
        let l: List<Ref<One>> = List::new();
        for o in Kin::family(k).iter() {
            if o.here() {
                {
                    let mut i: i32 = 0;
                    while i < (if k == actor::Kind::PAL { 1 } else { 5 - o.tier }) {
                        l.add(o.clone());
                        i += 1;
                    }
                }
            }
        }
        if l.is_empty() { Ref::NULL } else { l.get(r.next_int_below(l.size())) }
    }
    /// Swims for fun, or lives in water.
    pub fn wet(o: &Ref<One>) -> bool {
        match o.name.as_str() {
            "Brook Otter" | "Rain Peeper" | "Pond Duck" | "Teacup Wyrm" | "Hearth Corgi" => { true }
            _ => { false }
        }
    }
    pub fn voice(o: &Ref<One>, pain: bool) -> Str {
        match o.name.as_str() {
            "Hearth Corgi" => { if pain { s!("yelp") } else { s!("bark") } }
            "Truffle Pig" => { s!("pig") }
            "Woolly Lamb" => { s!("sheep") }
            "Pond Duck" | "Bookmark Owl" => { s!("hen") }
            "Loaf Cat" => { if pain { s!("yelp") } else { s!("sniff") } }
            "Kettle Sprite" | "Teacup Wyrm" => { s!("clink") }
            "Honey Puff" | "Quilt Moth" => { s!("flap") }
            "Rain Peeper" => { s!("croak") }
            "Dew Gecko" => { s!("blob") }
            "Stitch Beetle" => { s!("chitter") }
            _ => { if pain { s!("squeak") } else { s!("sniff") } }
        }
    }
    /// How a small moth moves.
    pub fn flutter(a: &Ref<Actor>, dt: f64) {
        let p: Ref<Pose> = a.pose.get();
        p.clear();
        let v: f64 = min(1., hypot(a.m.vx(), a.m.vz()) / 3.);
        let mut m: Ref<Mob> = Default::default();
        let nap: f64 = if a.bind_to(&mut m) { m.sunk() } else { 0. };
        let t: f64 = a.age();
        let beat: f64 = 1. - nap;
        let w: f64 = (t * 13.).sin() * beat;
        p.root.set(1, (0.16 + (t * 2.1).sin() * 0.05 - w * 0.03) * beat);
        p.set(&s!("hips"), 0.35 + v * 0.4, 0., (t * 1.3).sin() * 0.06);
        p.set(&s!("head"), -0.3 - v * 0.2, 0., 0.);
        {
            let mut i: i32 = 1;
            while i >= -1 {
                let n: Str = if i > 0 { s!("L") } else { s!("R") };
                p.set(&cat!("flap", n), 0., i as f64 * (-0.2 - 0.75 * w * beat - 0.9 * nap), 0.);
                p.set(&cat!("low", n), 0., i as f64 * (-0.1 - 0.5 * (t * 13. - 0.6).sin() * beat - 0.7 * nap), 0.);
                i -= 2;
            }
        }
    }
    /// The body, made at start-up.
    pub fn body(o: &Ref<One>) -> Ref<cast::Model> {
        let n: Str = o.key();
        let h: f64 = o.tall;
        let z: Map<Str, Any> = Models::size(&n);
        let j: Map<Str, Arr<f64>> = Models::joints(&n);
        if j.contains_key(&s!("flapL")) { return Beasts::moth(&n, h); }
        if j.contains_key(&s!("leg0L")) { return Beasts::crawler(&n, h); }
        if j.contains_key(&s!("wingL")) { return Beasts::bird(&n, h); }
        if !z.is_null() && z.contains_key(&s!("torso")) {
            let b: Ref<Biped> = Biped::new();
            Models::measure(&n, &b);
            return if j.contains_key(&s!("wingAL")) { Beasts::flier_3(&n, &b, h) } else { Beasts::walker(&b, h) };
        }
        if j.contains_key(&s!("sideL")) || j.contains_key(&s!("sideR")) { Beasts::heads(&n, h) } else if j.contains_key(&s!("wingAL")) { Beasts::winged(&n,
            h) } else { Beasts::beast(&n, h) }
    }
}

/// name: also the name of its model. of: whose ways it has. tier: 0 common to 4 rare. tall: metres. gift: what a companion finds, 0 for none.
#[derive(Default)]
#[repr(C)]
pub struct One {
    pub name: Str,
    pub of: actor::Kind,
    pub tier: i32,
    pub tall: f64,
    pub gift: i32,
    pub about: Str,
}
impl rt::Obj for One {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 287, name: "hp.Kin$One", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.of, to); }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.name, &o.name) && rt::Key::same(&self.of, &o.of) && rt::Key::same(&self.tier, &o.tier) && rt::Key::same(&self.tall, &o.tall)
            && rt::Key::same(&self.gift, &o.gift) && rt::Key::same(&self.about, &o.about))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.name)), rt::Key::hash(&self.of)),
            rt::Key::hash(&self.tier)), rt::Key::hash(&self.tall)), rt::Key::hash(&self.gift)), rt::Key::hash(&self.about)))
    }
}
#[allow(dead_code)]
impl One {
    pub fn new(name: &Str, of: actor::Kind, tier: i32, tall: f64, gift: i32, about: &Str) -> Ref<One> { Ref::new(One { name: name.clone(), of, tier, tall,
        gift, about: about.clone() }) }
    pub fn pal(&self) -> bool { self.of == actor::Kind::PAL }
    pub fn key(&self) -> Str { self.name.to_lower_case() }
    pub fn here(&self) -> bool { Models::has(&self.name) }
}

