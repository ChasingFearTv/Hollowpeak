#[allow(unused_imports)]
use crate::prelude::*;

/// Computer-controlled creatures: villagers with a daily routine, animals, and enemies that circle, attack and block.
#[derive(Default)]
#[repr(C)]
pub struct Mob {
    pub base: Actor,
    pub horse: Var<Ref<Horse>>,
    pub target_is: Var<Ref<Actor>>,
    pub strafe: Var<f64>,
    /// Job, home and daily round of a villager.
    pub life: Var<Ref<Folk>>,
    pub shop: Var<Ref<Shop>>,
    pub name: Var<Str>,
    pub home: Var<bool>,
    /// Where a raider is heading, x and z, or null.
    pub march: Var<Arr<f64>>,
    /// Who hurt them last.
    pub last_is: Var<Ref<Actor>>,
    pub lost: Var<i32>,
    pub mate_is: Var<Ref<Mob>>,
    /// The dungeon this one lives in, which of its people it is, and what it is there.
    pub den: Var<Ref<Dungeon>>,
    pub spot: Var<i32>,
    pub breed: Var<dungeon::Breed>,
    pub book: Var<Arr<Spell>>,
    /// The summit this one belongs to, or null.
    pub peak: Var<Ref<Summit>>,
    /// What somebody on the road is up to, or null.
    pub road: Var<Ref<road::Walk>>,
    /// The building it holds against everybody, and its post there.
    pub place: Var<Ref<Place>>,
    pub post: Var<i32>,
    /// What they did at home, and the number their looks come from.
    pub trade: Var<Job>,
    pub seed: Var<i32>,
    /// Which smaller relative this is, or null.
    pub kin: Var<Ref<kin::One>>,
    /// Belongs to the hero, or null.
    pub tame: Var<Ref<Tame>>,
    pub drowsy: Var<i32>,
    // Becomes one of the smaller relatives: another body, less strength, a name of its own.
    // A fleshed variant of the roaming undead. Share Boneling combat and quest credit.
    pub zombie: Var<bool>,
    /// How this person usually feels.
    pub nature: Var<face::Feel>,
    pub years: Var<i32>,
    pub pitch: Var<f64>,
    pub amazed: Var<f64>,
    pub mourned: Var<Ref<Actor>>,
    pub topic: Var<i32>,
    /// Lines said in this conversation.
    pub step: Var<i32>,
    pub teller: Var<bool>,
    /// Keep an answer stable until the next conversation.
    pub visits: Var<i32>,
    pub written: Var<i32>,
    pub response: Var<Str>,
    /// In the water, see Swim.
    pub swim: Fin<Ref<Swim>>,
}
impl std::ops::Deref for Mob { type Target = Actor; #[inline] fn deref(&self) -> &Actor { &self.base } }
impl rt::Obj for Mob {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 319, name: "hp.Mob", above: &[126] };
    const WATCHED: bool = true;
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::Obj::trace_(&self.base, to);
        rt::cycles::see(&self.horse, to);
        rt::cycles::see(&self.target_is, to);
        rt::cycles::see(&self.life, to);
        rt::cycles::see(&self.shop, to);
        rt::cycles::see(&self.march, to);
        rt::cycles::see(&self.last_is, to);
        rt::cycles::see(&self.mate_is, to);
        rt::cycles::see(&self.den, to);
        rt::cycles::see(&self.breed, to);
        rt::cycles::see(&self.book, to);
        rt::cycles::see(&self.peak, to);
        rt::cycles::see(&self.road, to);
        rt::cycles::see(&self.place, to);
        rt::cycles::see(&self.trade, to);
        rt::cycles::see(&self.kin, to);
        rt::cycles::see(&self.tame, to);
        rt::cycles::see(&self.nature, to);
        rt::cycles::see(&self.mourned, to);
        rt::cycles::see(&self.swim, to);
    }
}
/// What all of `Mob` share.
#[derive(Default)]
pub struct MobStatics {
    pub NAMES: Fin<Arr<Str>>,
    pub NATURES: Fin<Arr<face::Feel>>,
    pub THROW: Fin<Ref<motion::Clip>>,
}
static MOB_STATICS: rt::shared::Statics<MobStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Mob {
    #[inline]
    pub fn st() -> &'static MobStatics { MOB_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MobStatics) {
        Fin::init(&st.NAMES, arr![s!("Pim"), s!("Oswin"), s!("Tansy"), s!("Bram"), s!("Ferra"), s!("Mosley"), s!("Juniper"), s!("Holt"), s!("Wenna"),
            s!("Corbin"), s!("Sorrel"), s!("Alder"), s!("Mirrin"), s!("Tobin"), s!("Hazel"), s!("Quill"), s!("Nettie"), s!("Rufus"), s!("Posy"), s!("Garrick"),
            s!("Ansel"), s!("Bettany"), s!("Cole"), s!("Dorrie"), s!("Edric"), s!("Fennel"), s!("Greer"), s!("Hollis"), s!("Ida"), s!("Jory"), s!("Kestrel"),
            s!("Linnet"), s!("Marlo"), s!("Nell"), s!("Orrin"), s!("Perrin"), s!("Quince"), s!("Rosalind"), s!("Silas"), s!("Thea"), s!("Ulric"), s!("Vesper"),
            s!("Wilmot"), s!("Yara"), s!("Zeb"), s!("Isolde"), s!("Barnaby"), s!("Clover"), s!("Dunstan"), s!("Elspeth"), s!("Finch"), s!("Gwenna"), s!("Hob"),
            s!("Ivo"), s!("Jessamy"), s!("Lorcan"), s!("Maud"), s!("Odette"), s!("Piers"), s!("Rue")]);
        Fin::init(&st.NATURES, arr![face::Feel::CALM, face::Feel::CALM, face::Feel::GLAD, face::Feel::GLAD, face::Feel::CURIOUS, face::Feel::PROUD,
            face::Feel::FOND, face::Feel::THINK, face::Feel::WORRY]);
        Fin::init(&st.THROW, motion::Clip::new(&Motion::rest(), &arr![s!("0:"), s!(".20: cyaw=-.7 r=-.42,1.55,-.18 l=.2,1.3,.4 hyaw=-.3"),
            s!(".32: cyaw=.5 cpit=.25 r=-.05,1.45,.65 l=.35,1.0,-.1 hyaw=.2"), s!(".6: end")]));
    }
    #[inline]
    pub fn sup(&self) -> &Actor { &self.base }
    pub fn new(g: &Ref<Game>, k: actor::Kind, x: f64, y: f64, z: f64) -> Ref<Mob> {
        let it = Ref::<Mob>::alloc(); it.construct(g, k, x, y, z); it
    }
    pub fn construct(&self, g: &Ref<Game>, k: actor::Kind, x: f64, y: f64, z: f64) {
        self.base.construct(g, k, x, y, z);
        { self.set_goal(f64::NAN); }
        { self.side_1(1); }
        { self.set_npc_key(-1); }
        self.breed.set(dungeon::Breed::PLAIN);
        self.book.set(Arr::<Spell>::new(0));
        { self.set_cast_t(2.); }
        self.post.set(-1);
        {
            // Some foes wear pieces of armor, better ones the mightier they are.
            // For pictures: shows somebody without their own clothes.
            // Has everything been taken from this body?
            // Which kind of lizard folk this is, 0 to 4, or -1 for everybody else.
            self.lizard_1(-1);
        }
        self.nature.set(face::Feel::CALM);
        self.years.set(30);
        self.pitch.set(1.);
        Fin::init(&self.swim, Swim::new(&me(self)));
        {
            // One of the lizard folk: always the same for the same seed, as humans are.
            // What they take up when somebody raises a hand against one of them.
            // Is the ruler with this seed a woman? Known before anybody meets them.
            // the same bodies as the hero, dressed for the trade
            // Clothes that fit somebody's trade and purse. They are real: whoever falls leaves them behind.
            // How this person usually feels.
            // Lines said in this conversation.
            // How high this person speaks.
            // Makes a sound with this person's own voice.
            // Says something in words if this person's voice has them, and makes the old sound otherwise (which may be null).
            // Keep an answer stable until the next conversation.
            // A word of welcome that fits the hour.
            // Is fighting the hero, a companion or the people of a town right now.
            // Fair game for the hero's helpers: whoever attacks the hero, and every foe that has not made peace.
            // ------------------------------------------------------------ hunger, fear and company
            // Seconds until a wolf is hungry again. A fed wolf leaves everybody alone who leaves it alone.
            // Smells food right now.
            // Seconds a bear has been telling somebody to leave; 0 when it has not.
            // The hero looks this way.
            // Runs from a place and takes the herd along.
            // What animals think of a few times a second.
            // Animals that eat grass look out for hunters and for people in a hurry.
            // a donkey keeps wolves off the flock
            // Does it eat this? Bears take almost everything.
            // 1 for all hunters, 2 for bears.
            // Predators look for food that lies around first, then for prey of their size.
            // Eats, and is content for some minutes.
            // Herds stay together.
            // One moment of life: a decision a few times a second, then where to go, then the step itself.
            // Lets time pass for everything that waits, and gives a sound now and then. Returns how fast they can run.
            // Those who fight side by side, whatever else happens.
            // Monsters of different peoples cannot stand each other: raiders and undead, golems and hives. Those who hold the same dungeon, building or raid
            // keep the peace, and nobody picks a fight with a dragon.
            // Whom to attack and whom to run from.
            // mind.rs does the same: change both
            // whoever holds a place does not leave it for a quarrel with the wildlife
            // the lizard folk do not run from monsters
            // Takes up arms against a monster, which changes nothing between this one and the hero.
            // A bear does not start a fight. It stands up and roars at whoever comes close, and only then loses its temper.
            // Where to go now: a speed along x and z, and where to look (NaN for straight ahead).
            // Runs away, marches or wanders about.
            // mind.rs does the same: change both
            // How far to turn from the wanted way to get past something in it, and for how long that still holds.
            // Do they already know their way, along a route they looked up?
            // Is there a wall that way, too high to hop over?
            // Turns away from walls: the smallest turn that leads somewhere, to the same side as before when it can.
            // In the water, see Swim.
            // Is on the way to the far shore.
            // Walks, hops or climbs that way, keeping out of trouble: walls, water, long drops, each other.
            // life.rs does the same: change both
            // over one block, also when frames are long
            // Somebody without a home or a trade still talks and looks at people.
            // A conversation with the mate: taking turns, laughing, parting.
            // Starts a conversation about one of Moods.KINDS topics.
            // Greets the hero in this person's own way.
            // Approach, circle at the edge of reach, strike, step back.
            // How far the weapon reaches.
            // In the middle of a blow of its own.
            // What everybody does in a fight. mind.rs does the same: change both.
            // How an animal fights: boars ram, donkeys and camels kick, bears strike with both paws, the others bite.
            // creeps closer while nobody looks, and waits when somebody does
            // The blow of an animal lands.
            // Those who stalk and leap.
            // Called out of the ground by somebody: carries nothing.
            // The master of a lair.
            // In the middle of a leap at somebody.
            // Until its own power, and its own blows, are ready again; seconds of running faster.
            self.set_power(2.);
            self.set_feat(1.5);
        }
        {
            // The blow that has just begun hurts nobody by touch.
            // Moves by leaps. Whether it is stuck shows from one leap to the next, since it rests in between.
            // Where the last leap began.
            self.set_leap_x(f64::NAN);
        }
        self.set_hx(x);
        self.set_hy(y);
        self.set_hz(z);
        self.set_yaw(self.rnd.next_double() * 6.28);
        self.set_sound(4. + self.rnd.next_double() * 12.);
        self.set_cool(0.6);
        match k {
            actor::Kind::SHEEP | actor::Kind::HEN | actor::Kind::DEER | actor::Kind::BOAR | actor::Kind::WOLF | actor::Kind::COW | actor::Kind::PIG | actor::Kind::RABBIT | actor::Kind::GATOR | actor::Kind::DONKEY | actor::Kind::HORSE | actor::Kind::CAMEL | actor::Kind::BEAR | actor::Kind::CAT => {
                self.set_scale((if k == actor::Kind::RABBIT { 1.1 } else { 0.9 }) + self.rnd.next_double() * 0.22);
                let c: Arr<i32> = Wilds::coat(k, g.world.peek().biome(x, z), &self.rnd);
                if !c.is_null() {
                    self.tint_a.set(c[0]);
                    self.tint_b.set(c[1]);
                }
            }
            actor::Kind::GLOB => {
                let c: Arr<i32> = arr![0x62c060, 0x5a9ad8, 0xc87ad0, 0xe0a040];
                self.tint_a.set(c[self.rnd.next_int_below(4)]);
                self.set_scale(0.8 + self.rnd.next_double() * 0.7);
                self.set_max(self.set_hp(self.kind.get().hp.get() * self.scale()));
            }
            actor::Kind::GRUK => {
                self.set_size(1.);
                let r: i32 = self.rnd.next_int_below(10);
                self.set_thrower(r > 7);
                self.hold(&(if self.thrower() { Ref::NULL } else {
                    items::Tool::new(if r < 3 { items::Type::AXE } else if r < 5 { items::Type::MACE } else if r < 7 { items::Type::SPEAR } else { items::Type::DAGGERS }, self.rnd.next_int_below(3), self.rnd.next_int_below(2), 0)
                }));
                self.arms(4, 0.24);
            }
            actor::Kind::BONELING => {
                let r: i32 = self.rnd.next_int_below(6);
                self.hold(&items::Tool::new(if r < 3 { items::Type::SWORD } else if r < 4 { items::Type::RAPIER } else if r < 5 { items::Type::SCYTHE } else { items::Type::GREATSWORD }, 1 + self.rnd.next_int_below(3), 1, 0));
                self.arms(3, 0.38);
            }
            actor::Kind::GOLEM => {
                self.set_size(1.55);
                self.f.peek().tempo.set(0.62);
                self.f.peek().weapon.peek().thickness.set(0.28);
            }
            actor::Kind::FOLK => { self.folk(Job::VILLAGER, self.rnd.next_int_below(1000)); }
            _ => {}
        }
        if !self.f.peek().is_null() && k != actor::Kind::FOLK {
            self.f.peek().weapon.peek().damage.set(k.dmg.get());
            self.f.peek().tempo.mul(if k == actor::Kind::GRUK { 0.82 } else if k == actor::Kind::BONELING { 0.86 } else { 1. });
            self.f.peek().max_stamina.set(self.f.peek().stamina.put(1000.));
        }
        if !Fiend::is(k) {
            self.set_scale(self.scale() * Kin::great(&g.cast, k));
            self.m.set_w(k.w.get() * self.scale());
            self.m.set_h(k.h.get() * self.scale());
        }
        if k.foe() && !Fiend::is(k) && k != actor::Kind::GLOB {
            let v: f64 = 0.81 + self.rnd.next_double() * 0.39;
            self.set_scale(self.scale() * v);
            self.m.set_w(self.m.w() * v);
            self.m.set_h(self.m.h() * v);
            self.set_size(self.size() * v);
        }
        if k == actor::Kind::HORSE { self.horse.set(Horse::new(&me(self))); }
    }
    pub fn target(&self) -> Ref<Actor> {
        let r: i64 = crate::engine::phys::body::Body::whole(self.rec.get(), 50);
        if r == 0 { return self.target_is.put(Ref::NULL); }
        if self.target_is.peek().is_null() || self.target_is.peek().rec.get() != r {
            // Rust chose somebody else
            self.target_is.set(self.g.minds.who(r));
            if self.target_is.peek().is_null() { crate::engine::phys::body::Body::whole_3(self.rec.get(), 50, 0); }
        }
        self.target_is.get()
    }
    pub fn set_target(&self, v: &Ref<Actor>) -> Ref<Actor> {
        crate::engine::phys::body::Body::whole_3(self.rec.get(), 50, if v.is_null() { 0 } else { v.rec.get() });
        self.target_is.put(v.clone())
    }
    pub fn hx(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 51) }
    pub fn set_hx(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 51, v) }
    pub fn hy(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 52) }
    pub fn set_hy(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 52, v) }
    pub fn hz(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 53) }
    pub fn set_hz(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 53, v) }
    /// Seconds a marksman's mark still shows, see Perk.MARKED.
    pub fn marked(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 54) }
    pub fn set_marked(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 54, v) }
    pub fn pause(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 55) }
    pub fn set_pause(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 55, v) }
    pub fn goal(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 56) }
    pub fn set_goal(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 56, v) }
    pub fn tx(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 57) }
    pub fn set_tx(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 57, v) }
    pub fn tz(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 58) }
    pub fn set_tz(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 58, v) }
    pub fn cool(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 59) }
    pub fn set_cool(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 59, v) }
    pub fn think(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 60) }
    pub fn set_think(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 60, v) }
    pub fn calmed(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 61) }
    pub fn set_calmed(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 61, v) }
    pub fn last_x(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 62) }
    pub fn set_last_x(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 62, v) }
    pub fn last_z(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 63) }
    pub fn set_last_z(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 63, v) }
    pub fn sound(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 64) }
    pub fn set_sound(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 64, v) }
    pub fn stuck(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 65) }
    pub fn set_stuck(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 65, v) }
    pub fn side(&self) -> i32 { crate::engine::phys::body::Body::whole(self.rec.get(), 66) as i32 }
    pub fn side_1(&self, v: i32) -> i32 {
        crate::engine::phys::body::Body::whole_3(self.rec.get(), 66, v as i64);
        v
    }
    /// Seconds of plain fear: somebody blew a horn.
    pub fn scared(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 67) }
    pub fn set_scared(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 67, v) }
    pub fn thrower(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 68) }
    pub fn set_thrower(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 68, v) }
    pub fn last(&self) -> Ref<Actor> {
        let r: i64 = crate::engine::phys::body::Body::whole(self.rec.get(), 69);
        if r == 0 { return self.last_is.put(Ref::NULL); }
        if self.last_is.peek().is_null() || self.last_is.peek().rec.get() != r {
            // Rust chose somebody else
            self.last_is.set(self.g.minds.who(r));
            if self.last_is.peek().is_null() { crate::engine::phys::body::Body::whole_3(self.rec.get(), 69, 0); }
        }
        self.last_is.get()
    }
    pub fn set_last(&self, v: &Ref<Actor>) -> Ref<Actor> {
        crate::engine::phys::body::Body::whole_3(self.rec.get(), 69, if v.is_null() { 0 } else { v.rec.get() });
        self.last_is.put(v.clone())
    }
    /// Has lost heart and only wants to get away.
    pub fn routed(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 70) }
    pub fn set_routed(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 70, v) }
    pub fn hop_t(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 71) }
    pub fn set_hop_t(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 71, v) }
    pub fn flee(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 72) }
    pub fn set_flee(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 72, v) }
    pub fn mate(&self) -> Ref<Mob> { self.mate_is.get() }
    pub fn set_mate(&self, v: &Ref<Mob>) -> Ref<Mob> {
        crate::engine::phys::body::Body::whole_3(self.rec.get(), 73, if v.is_null() { 0 } else { v.rec.get() });
        self.mate_is.put(v.clone())
    }
    pub fn chat(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 74) }
    pub fn set_chat(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 74, v) }
    pub fn trust(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 75) }
    pub fn set_trust(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 75, v) }
    pub fn npc_key(&self) -> i64 { crate::engine::phys::body::Body::whole(self.rec.get(), 76) }
    pub fn set_npc_key(&self, v: i64) -> i64 { crate::engine::phys::body::Body::whole_3(self.rec.get(), 76, v) }
    pub fn jump_cd(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 77) }
    pub fn set_jump_cd(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 77, v) }
    pub fn role(&self) -> i32 { crate::engine::phys::body::Body::whole(self.rec.get(), 78) as i32 }
    pub fn set_role(&self, v: i32) -> i32 {
        crate::engine::phys::body::Body::whole_3(self.rec.get(), 78, v as i64);
        v
    }
    pub fn cast_t(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 79) }
    pub fn set_cast_t(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 79, v) }
    pub fn furious(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 80) }
    pub fn set_furious(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 80, v) }
    /// Whom this one knows by that record, see Minds.who.
    pub fn known(&self, r: i64) -> Ref<Actor> {
        if !self.target_is.peek().is_null() && self.target_is.peek().rec.get() == r { self.target_is.get() } else if !self.last_is.peek().is_null()
            && self.last_is.peek().rec.get() == r { self.last_is.get() } else { Ref::NULL }
    }
    /// Any creature: the great monsters have minds of their own.
    pub fn of(g: &Ref<Game>, k: actor::Kind, x: f64, y: f64, z: f64) -> Ref<Mob> {
        if Fiend::is(k) { Fiend::new(g, k, x, y, z).up_to::<Mob>().clone() } else { Mob::new(g, k, x, y, z) }
    }
    /// Takes the place of one of a dungeon's people.
    pub fn settle(&self, d: &Ref<Dungeon>, w: &Ref<dungeon::Dweller>) {
        if let Some(it) = rt::shared::under::<_, Fiend>(self) { return it.settle_own(d, w); }
        self.settle_own(d, w)
    }
    /// `settle` as `Mob` does it.
    pub fn settle_own(&self, d: &Ref<Dungeon>, w: &Ref<dungeon::Dweller>) {
        self.den.set(d.clone());
        self.spot.set(w.id.get());
        self.set_role(w.role.get());
        self.breed.set(w.breed.get());
        self.set_might(w.might.get());
        self.name.set(w.name.get());
        let boss: bool = self.role() == Dungeon::BOSS;
        let warden: bool = self.role() == Dungeon::WARDEN;
        let mut big: f64 = if boss {
            if self.kind.get() == actor::Kind::GLOB { 2.4 } else if self.kind.get() == actor::Kind::WOLF { 1.7 } else if self.kind.get() == actor::Kind::GOLEM { 1.22 } else { 1.40 }
        } else if warden { 1.15 } else { 1. };
        let gr: f64 = Kin::great(&self.g.cast, self.kind.get());
        if gr > 1.3 { big = 1. + (big - 1.) * 0.4; }
        if self.kind.get() == actor::Kind::GLOB && boss { self.set_scale(1.); }
        self.set_scale(self.scale() * big);
        self.set_size(self.size() * big);
        self.m.set_w(Kin::fits(self.kind.get().w.get(), self.kind.get().w.get() * self.scale(), 0.85));
        self.m.set_h(Kin::fits(self.kind.get().h.get(), self.kind.get().h.get() * self.scale(), 2.75));
        self.set_max(self.set_hp(self.kind.get().hp.get() * (if self.kind.get() == actor::Kind::GLOB { self.scale() } else { 1. }) * (1.
            + self.might() * 0.9) * (if self.kind.get() == actor::Kind::GOLEM { if boss { 1.5 } else if warden { 0.7 } else { 1. } } else if boss { 4.4 } else { (if warden { 2 } else { 1 }) as f64 })));
        if self.breed.get() != dungeon::Breed::PLAIN {
            self.tint_a.set(self.breed.get().color.get());
            if self.kind.get() != actor::Kind::GLOB { self.tint_b.set(self.breed.get().color.get()); }
        }
        if self.kind.get() == actor::Kind::GRUK || self.kind.get() == actor::Kind::BONELING {
            self.worn.fill(Ref::NULL);
            self.arms(if self.kind.get() == actor::Kind::GRUK { 4 } else { 3 }, if boss { 0.9 } else if warden { 0.6 } else { 0.2 });
        }
        if self.role() == Dungeon::SORCERER || boss && self.kind.get() == actor::Kind::BONELING && (self.breed.get() == dungeon::Breed::TIDE
            || self.breed.get() == dungeon::Breed::STAR) {
            self.set_thrower(false);
            self.hold(&(if boss {
                Loot::weapon_4(&self.rnd, items::Type::STAFF, Rarity::at(2 + (if self.might() > 1.4 { 1 } else { 0 })), 1. + self.might() * 2.)
            } else { items::Tool::new(items::Type::STAFF, 1 + self.rnd.next_int_below(3), 1, 0) }));
        } else if boss && !self.f.peek().is_null() && self.kind.get() != actor::Kind::GOLEM {
            self.set_thrower(false);
            self.hold(&Loot::weapon_4(&self.rnd, if self.kind.get() == actor::Kind::GRUK { if self.rnd.next_boolean() { items::Type::GREATAXE } else { items::Type::MACE } } else if self.rnd.next_boolean() { items::Type::GREATSWORD } else { items::Type::SCYTHE }, Rarity::at(2 + (if self.might() > 1.4 { 1 } else { 0 })), 1. + self.might() * 2.));
        }
        if self.role() == Dungeon::SORCERER || boss {
            self.book.set(match self.breed.get() {
                dungeon::Breed::GRAVE => { if boss { arr![Spell::CHAIN, Spell::BOLT] } else { arr![Spell::BOLT] } }
                dungeon::Breed::EMBER => { arr![Spell::FIREBALL] }
                dungeon::Breed::FROST => { arr![Spell::BOLT, Spell::FROSTRING] }
                dungeon::Breed::TIDE => {
                    if boss { arr![Spell::FROSTRING, Spell::BOLT, Spell::CHAIN] } else { arr![Spell::BOLT, Spell::FROSTRING] }
                }
                dungeon::Breed::STAR => {
                    if boss { arr![Spell::STARFALL, Spell::BOLT, Spell::CHAIN] } else { arr![Spell::BOLT, Spell::BLINK] }
                }
                dungeon::Breed::CRYSTAL => { arr![Spell::CHAIN] }
                _ => { if self.role() == Dungeon::SORCERER { arr![Spell::BOLT] } else { Arr::<Spell>::new(0) } }
            });
        }
        if !self.f.peek().is_null() {
            self.f.peek().weapon.peek().damage.set(self.kind.get().dmg.get() * (1. + self.might() * 0.45) * (if boss { 1.35 } else { 1. }));
            self.f.peek().tempo.mul(if boss { 0.9 } else { 1. });
            self.f.peek().max_stamina.set(self.f.peek().stamina.put(1000.));
        }
        if self.name.peek().is_null() && self.breed.get() != dungeon::Breed::PLAIN {
            self.name.set(cat!(self.breed.get().title, " ", if self.role() == Dungeon::SORCERER { s!("Sorcerer") } else { cat!(upper(self.kind.get().name().char_at(0)), self.kind.get().name().substring(1).to_lower_case()) }));
        }
        self.set_hx(self.m.x());
        self.set_hy(self.m.y());
        self.set_hz(self.m.z());
    }
    /// How a blow of fire or frost suits this breed.
    pub fn weak(&self, b: &Ref<actor::Blow>) -> f64 {
        if let Some(it) = rt::shared::under::<_, Fiend>(self) { return it.weak_own(b); }
        self.weak_own(b)
    }
    /// `weak` as `Mob` does it.
    pub fn weak_own(&self, b: &Ref<actor::Blow>) -> f64 {
        let e: i32 = b.gem.get();
        if e == 2 {
            if self.breed.get() == dungeon::Breed::EMBER { 0.2 } else if self.breed.get() == dungeon::Breed::FROST
                || self.breed.get() == dungeon::Breed::MOSS { 1.5 } else { 1. }
        } else if e == 3 {
            if self.breed.get() == dungeon::Breed::FROST { 0.2 } else if self.breed.get() == dungeon::Breed::EMBER { 1.6 } else if self.breed.get() == dungeon::Breed::TIDE { 1.3 } else { 1. }
        } else { 1. }
    }
    /// Spells of sorcerers and keepers. True while casting.
    pub fn conjure(&self, o: &Ref<Actor>, d: f64, dt: f64) -> bool {
        self.set_cast_t(self.cast_t() - dt);
        if self.book.peek().len() == 0 || self.cast_t() > 0. || self.stun() > 0. || !self.f.peek().is_null() && !self.f.peek().attack.peek().is_null()
            || d > 22. || !self.sees(o, 24.) { return false; }
        let mut s: Spell = Spell::NULL;
        {
            let mut i: i32 = 0;
            while i < 6 && s.is_null() {
                'c1: {
                    let q: Spell = self.book.get()[self.rnd.next_int_below(self.book.peek().len())];
                    if q == Spell::FROSTRING && d > 5.5 || q == Spell::BLINK && d > 4. || q == Spell::STARFALL && d < 5. { break 'c1; }
                    s = q;
                }
                i += 1;
            }
        }
        if s.is_null() {
            self.set_cast_t(0.5);
            return false;
        }
        let up: bool = s == Spell::STARFALL || s == Spell::FROSTRING;
        self.set_cast_t((if self.role() == Dungeon::BOSS { 3.4 } else { 2.6 }) + self.rnd.next_double() * 1.8
            + (if s == Spell::STARFALL { 3 } else { 0 }) as f64);
        if self.furious() { self.set_cast_t(self.cast_t() * 0.65); }
        if !self.f.peek().is_null() && self.kind.get() != actor::Kind::GOLEM {
            self.f.peek().play(&s!("cast"), &(if up { Style::st().CASTUP.clone() } else { Style::st().CAST.clone() }), &Motion::st().ALL, 1.);
        }
        let c: i32 = 0xff000000_u32 as i32 | s.color.get();
        for i in 0..14 {
            self.g.fx.add(Fx::STAR, self.m.x() + self.rnd.next_gaussian() * 0.5, self.m.y() + self.m.h() * (0.4 + self.rnd.next_double() * 0.6), self.m.z()
                + self.rnd.next_gaussian() * 0.5, 0., 0.8, 0., 0.16, 0.5, c, 6., 0., 0.);
        }
        self.g.sound.at(&s!("spell_soft"), self.m.x(), self.m.y() + 1., self.m.z(), 0.6, 1.4);
        let q: Spell = s;
        let power: f64 = (0.32 + self.might() * 0.22) * self.g.foe_damage();
        self.g.later(0.55, &{
            let o = o.clone();
            let this = me(self);
            fun!(move || {
                if this.dead() || this.stun() > 0. { return; }
                let at: Arr<f64> = if q == Spell::BLINK { arr![this.m.x() * 2. - o.m.x(), this.m.y() + 1., this.m.z() * 2. - o.m.z()] } else { o.mid() };
                if q == Spell::BLINK {
                    let l: f64 = hypot(at[0] - this.m.x(), at[2] - this.m.z()) + 0.1;
                    at.set(0, this.m.x() + (at[0] - this.m.x()) / l * 8.);
                    at.set(2, this.m.z() + (at[2] - this.m.z()) / l * 8.);
                }
                this.g.magic.cast(q, this.up_to::<Actor>(), &at, power);
            })
        });
        true
    }
    /// A thief who has shown it: fair game for everybody.
    pub fn outlaw(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 81) }
    pub fn set_outlaw(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 81, v) }
    /// Walked out of sight and is taken away.
    pub fn left(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 82) }
    pub fn set_left(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 82, v) }
    pub fn foe_own(&self) -> bool { self.tame.peek().is_null() && (self.outlaw() || self.kind.get().foe()) }
    pub fn civil_own(&self) -> bool { self.kind.get() == actor::Kind::FOLK && !self.outlaw() }
    /// Stays where it stands.
    pub fn rooted(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 83) }
    pub fn set_rooted(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 83, v) }
    pub fn job(&self) -> Job {
        if !self.life.peek().is_null() { self.life.peek().job.get() } else if !self.road.peek().is_null() { self.road.peek().job.get() } else if !self.trade.get().is_null() { self.trade.get() } else { Job::VILLAGER }
    }
    /// The village they belong to, or null.
    pub fn town(&self) -> Ref<Town> { if self.life.peek().is_null() { Ref::NULL } else { self.life.peek().town.clone() } }
    /// Goods and money of this villager; new goods arrive every other day.
    pub fn shop(&self) -> Ref<Shop> {
        if self.shop.peek().is_null() || self.shop.peek().period.get() != Shop::period(self.g.day.get()) {
            self.shop.set(Shop::new(self.job(), self.npc_key(), self.g.day.get(), self.g.luck()));
            self.shop.peek().restore(&self.g.shops.get(&self.npc_key()));
            self.g.shops.put_quiet(self.npc_key(), self.shop.peek().state());
        }
        self.shop.get()
    }
    pub fn purse_own(&self) -> i32 {
        if self.kind.get() == actor::Kind::FOLK { self.shop().purse.get() } else { self.sup().purse_own() }
    }
    /// Seconds of sleep from drowse bread, loaves eaten and meals had while asleep.
    pub fn slumber(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 84) }
    pub fn set_slumber(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 84, v) }
    pub fn fed_by(&self) -> i32 { crate::engine::phys::body::Body::whole(self.rec.get(), 85) as i32 }
    pub fn set_fed_by(&self, v: i32) -> i32 {
        crate::engine::phys::body::Body::whole_3(self.rec.get(), 85, v as i64);
        v
    }
    pub fn nap(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 86) }
    pub fn set_nap(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 86, v) }
    pub fn risen(&self) {
        self.zombie.set(true);
        self.hold(&Ref::NULL);
        self.worn.fill(Ref::NULL);
        self.model(&self.g.cast.get(&s!("hero")));
        let p: Ref<Person> = Person::new();
        p.female.set(self.rnd.next_boolean());
        p.skin.set(0x84946a);
        p.hair_color.set(0x3c382d);
        p.eyes.set(0xffb851);
        p.shade.set(0x544130);
        p.height.set(self.rnd.next_double() * 1.6 - 0.8);
        p.build.set(-0.5);
        p.age.set(8);
        self.looks(&p);
        self.name.set(s!("Rotwalker"));
        self.tint_a.set(0x705243);
        self.tint_b.set(0x393b36);
        self.m.set_w(0.32 * self.scale());
        self.m.set_h(1.64 * self.scale());
        self.f.peek().tempo.set(0.72);
        self.set_hp(self.set_max(29.));
    }
    pub fn kin(&self, o: &Ref<kin::One>) -> Ref<Mob> {
        if let Some(it) = rt::shared::under::<_, Fiend>(self) { return it.kin_own(o); }
        self.kin_own(o)
    }
    /// `kin` as `Mob` does it.
    pub fn kin_own(&self, o: &Ref<kin::One>) -> Ref<Mob> {
        self.kin.set(o.clone());
        self.model(&self.g.cast.get(&o.key()));
        let full: f64 = self.g.cast.get(&self.kind.get().model).height.get();
        let k: f64 = if o.pal() { 1. } else { o.tall / full };
        let grown: f64 = Kin::grown(&self.g.cast, o);
        self.set_scale(grown * (0.94 + self.rnd.next_double() * 0.12));
        self.set_size(max(0.3, self.model.peek().height.get() * grown / 1.75));
        self.m.set_w(self.wide() * self.scale());
        self.m.set_h(self.high() * self.scale());
        if !o.pal() { self.set_max(max(8., self.kind.get().hp.get() * (0.24 + 0.07 * o.tier as f64))); } else { self.set_max(20.); }
        self.set_hp(self.max());
        self.tint_a.set(self.tint_b.put(0xffffff));
        if !self.f.peek().is_null() {
            self.f.peek().weapon.peek().damage.set(self.kind.get().dmg.get() * (0.4 + 0.06 * o.tier as f64));
            self.f.peek().tempo.mul(1.12);
        }
        self.c.set(if self.model.peek().crawl.peek().is_null() { Ref::NULL } else { crawler::State::new() });
        if self.model.peek().quad.peek().is_null() { self.q.set(Ref::NULL); } else if self.q.peek().is_null() { self.q.set(quad::State::new()); }
        me(self)
    }
    pub fn fed_by_now(&self) -> i32 { self.fed_by() }
    pub fn wide(&self) -> f64 {
        if self.kin.peek().is_null() { self.kind.get().w.get() } else if self.kin.peek().pal() { 0.22 * self.kin.peek().tall / 0.5 } else {
            max(0.16, self.kind.get().w.get() * self.kin.peek().tall / self.g.cast.get(&self.kind.get().model).height.get())
        }
    }
    pub fn high(&self) -> f64 {
        if self.kin.peek().is_null() { self.kind.get().h.get() } else if self.kin.peek().pal() { self.kin.peek().tall * 0.9 } else {
            self.kind.get().h.get() * self.kin.peek().tall / self.g.cast.get(&self.kind.get().model).height.get()
        }
    }
    /// What to call this one.
    pub fn title(&self) -> Str {
        if !self.name.peek().is_null() { self.name.get() } else { cat!("The ", Tame::kind(&me(self)).to_lower_case()) }
    }
    /// Wakes from its own sleep, for those who have one.
    pub fn asleep_now(&self, on: bool) {
        if let Some(it) = rt::shared::under::<_, Fiend>(self) { return it.asleep_now_own(on); }
        self.asleep_now_own(on)
    }
    /// `asleep_now` as `Mob` does it.
    pub fn asleep_now_own(&self, on: bool) {}
    pub fn force_own(&self) -> f64 { if !self.tame.peek().is_null() { 1.25 } else { self.sup().force_own() } }
    /// A friendly hand between the ears.
    pub fn pat(&self) {
        if let Some(it) = rt::shared::under::<_, Pet>(self) { return it.pat_own(); }
        self.pat_own()
    }
    /// `pat` as `Mob` does it.
    pub fn pat_own(&self) {
        self.set_hp(min(self.max(), self.hp() + self.max() * 0.1));
        self.g.sound.at(&self.voice(false), self.m.x(), self.m.y() + self.m.h(), self.m.z(), 0.7, 1.2);
        if self.m.ground() && self.m.h() < 1.4 {
            self.m.set_vy(3.);
            self.m.set_ground(false);
        }
        for i in 0..9 {
            self.g.fx.add(self.g.fx.or(&s!("Heart"), Fx::STAR), self.m.x() + self.rnd.next_gaussian() * 0.22, self.m.y() + self.m.h() + 0.1, self.m.z()
                + self.rnd.next_gaussian() * 0.22, 0., 0.8, 0., 0.15, 0.9, 0xffff8ab0_u32 as i32, 4., -0.4, 1.);
        }
        self.g.player.peek().a.act(Gesture::NOD);
        self.g.player.peek().a.feel(face::Feel::FOND, 2.);
    }
    /// Lies down and sleeps, or gets up again.
    pub fn doze(&self, dt: f64) {
        if self.slumber() > 0. {
            self.set_slumber(self.slumber() - dt);
            if self.slumber() <= 0. {
                self.set_fed_by(0);
                if !self.foe() { self.set_flee(3.); } else { self.set_target(&Ref::NULL); }
                self.g.sound.at(&self.voice(false), self.m.x(), self.m.y() + self.m.h() * 0.8, self.m.z(), 0.7, 1.);
            }
            if self.rnd.next_double() < dt * 1.3 {
                self.g.fx.add(Fx::STAR, self.m.x() + hpcore::exact::sin(self.yaw()) * self.m.w(), self.m.y() + self.m.h() * 0.6, self.m.z()
                    + hpcore::exact::cos(self.yaw()) * self.m.w(), 0.15, 0.5, 0.1, 0.14, 1.6, 0xffb8c8ff_u32 as i32, 1., -0.1, 0.5);
            }
        }
        self.set_nap(self.nap() + ((if self.slumber() > 0. { 1 } else { 0 }) as f64 - self.nap()) * min(1., dt * 2.2));
        if self.nap() < 0.004 {
            if self.nap() > 0. {
                self.set_nap(0.);
                if !self.f.peek().is_null() && self.seat.peek().is_null() { self.f.peek().travel.seat.set(0.); }
            }
            return;
        }
        if !self.f.peek().is_null() && self.seat.peek().is_null() {
            self.f.peek().travel.seat.set(self.nap());
            self.f.peek().travel.seat_y.set(0.10);
            self.f.peek().travel.doze.set(true);
        } else if !self.q.peek().is_null() { self.q.peek().rest.set(max(self.q.peek().rest.get(), self.nap())); }
        if !self.face.peek().is_null() { self.face.peek().set_mood(face::Feel::ASLEEP); }
    }
    /// How far a body without a way of its own to lie sinks down.
    pub fn sunk(&self) -> f64 { self.nap() }
    // Some foes wear pieces of armor, better ones the mightier they are.
    /// For pictures: shows somebody without their own clothes.
    pub fn undress(&self) { self.bared.set(7); }
    /// Has everything been taken from this body?
    pub fn stripped(&self) -> bool { Fallen::best(me(self).up_to::<Actor>()) < 0 }
    pub fn arms(&self, cut: i32, chance: f64) {
        self.set_fit(cut);
        for s in wear::Slot::values().iter() {
            if s == wear::Slot::CLOAK || s == wear::Slot::SHIELD && (self.tool.peek().is_null() || !self.tool.peek().weapon.kind.get().one_hand())
                || self.rnd.next_double() > (chance + self.might() * 0.2) * (if s == wear::Slot::HEAD
                || s == wear::Slot::CHEST { 1.2 } else { 0.7 }) { continue; }
            self.worn.set(s.ordinal(), Loot::wear_4(&self.rnd, s, Rarity::roll(&self.rnd, self.might() * 1.6), 0.7 + self.might()));
        }
    }
    /// Which kind of lizard folk this is, 0 to 4, or -1 for everybody else.
    pub fn lizard(&self) -> i32 { crate::engine::phys::body::Body::whole(self.rec.get(), 87) as i32 }
    pub fn lizard_1(&self, v: i32) -> i32 {
        crate::engine::phys::body::Body::whole_3(self.rec.get(), 87, v as i64);
        v
    }
    pub fn bow(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 88) }
    pub fn set_bow(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 88, v) }
    /// One of the lizard folk: always the same for the same seed, as humans are.
    pub fn lizard_3(&self, j: Job, kind: i32, seed: i32) {
        let r: Random = Random::new(seed as i64 * 7919);
        r.next_int();
        self.lizard_1(kind);
        self.person.set(Ref::NULL);
        self.flesh.set(Ref::NULL);
        self.cut.set(self.bared.put(0));
        self.wear.set(Arr::<Str>::new(0));
        self.worn.fill(Ref::NULL);
        self.model(&self.g.cast.get(&Lizard::key(kind)));
        self.years.set(if j == Job::ECHO { 90 + r.next_int_below(60) } else { 20 + r.next_int_below(60) });
        self.set_size(1.2);
        self.set_scale(1. + (r.next_double() - 0.5) * 0.03);
        self.m.set_w(0.36);
        self.m.set_h(1.92);
        self.tint_a.set(self.tint_b.put(0xffffff));
        self.name.set(Lizard::name(seed, 0, true, &Str::NULL));
        self.set_max(self.set_hp(58.));
        self.pitch.set(0.66 + r.next_double() * 0.16);
        self.nature.set(Mob::st().NATURES[r.next_int_below(Mob::st().NATURES.len())]);
        self.hold(&Ref::NULL);
        self.f.peek().weapon.peek().damage.set(7.);
        self.f.peek().max_stamina.set(self.f.peek().stamina.put(1000.));
    }
    /// What they take up when somebody raises a hand against one of them.
    pub fn rise_actor(&self, by: &Ref<Actor>) {
        if self.dead() || self.slumber() > 0. { return; }
        if self.tool.peek().is_null() {
            self.hold(&items::Tool::new(arr![items::Type::HAMMER, items::Type::DAGGERS, items::Type::SPEAR, items::Type::AXE, items::Type::STAFF][max(0,
                self.lizard())], 2, 1, 0));
            self.f.peek().weapon.peek().damage.set(6.);
        }
        self.stand();
        self.set_target(by);
        self.set_flee(-1.);
        self.set_trust(min(self.trust(), -1.));
        self.feel(face::Feel::ANGRY, 6.);
    }
    /// Is the ruler with this seed a woman? Known before anybody meets them.
    pub fn lady(j: Job, seed: i32) -> bool {
        let r: Random = Random::new((seed & 0xfffff) as i64 * 7919);
        r.next_int();
        let y: i32 = 36 + r.next_int_below(32);
        r.next_boolean();
        Person::folk(&r, y as f64).female.get()
    }
    pub fn folk(&self, j: Job, mut seed: i32) {
        self.trade.set(j);
        self.seed.set(seed);
        let scaly: i32 = if j.scaly() >= 0 { j.scaly() } else { (seed >> 20 & 7) - 1 };
        if scaly >= 0 {
            self.lizard_3(j, min(4, scaly), seed & 0xfffff);
            return;
        }
        seed &= 0xfffff;
        self.lizard_1(-1);
        let r: Random = Random::new(seed as i64 * 7919);
        r.next_int();
        self.years.set(if j == Job::CHILD { 8 + r.next_int_below(6) } else if j == Job::ELDER { 62 + r.next_int_below(20) } else if j == Job::GUARD { 20
            + r.next_int_below(22) } else if j == Job::RULER { 36 + r.next_int_below(32) } else if r.next_int_below(5) == 0 { 60
            + r.next_int_below(18) } else { 18 + r.next_int_below(42) });
        let apron: bool = j == Job::BAKER || j == Job::SMITH || j == Job::INNKEEPER || j == Job::CARPENTER || j == Job::POTTER || j == Job::GUNSMITH
            || j == Job::CANDLEMAKER || j == Job::MASON;
        let build: i32 = if j == Job::CHILD || j == Job::GUARD { 1 } else if apron || r.next_boolean() { 0 } else { 1 };
        self.person.set(Person::folk(&r, self.years.get() as f64));
        self.person.peek().looks(&self.looks);
        let kid: bool = j == Job::CHILD;
        if kid {
            self.cut.set(2 - build);
            self.model(&self.g.cast.get(&cat!("folk", build + r.next_int_below(3) * 2 + (if self.person.peek().female.get() { 0 } else { 6 }))));
            self.person.peek().into_(self.pose.peek());
            self.set_fit(-1);
        } else {
            // the same bodies as the hero, dressed for the trade
            self.cut.set(0);
            self.person.peek().ears.set(r.next_int_below(3));
            self.model(&self.g.cast.get(&s!("hero")));
            self.looks(&self.person.get());
            self.m.set_h(1.62);
        }
        let st: Ref<planet::State> = if self.town().is_null() { Ref::NULL } else { self.town().site.state.get() };
        let cl: Arr<i32> = j.cloth(&r, if st.is_null() { 0x2f5fa8 } else { st.a.get() }, if st.is_null() { 0xf0d070 } else { st.b.get() });
        self.tint_a.set(cl[0]);
        self.tint_b.set(cl[1]);
        self.name.set(Mob::st().NAMES[r.next_int_below(Mob::st().NAMES.len())].clone());
        let w: List<Str> = List::new();
        if !j.hat.is_empty() { w.add(j.hat.clone()); } else if j != Job::CHILD && r.next_int_below(4) == 0 { w.add(arr![s!("straw"), s!("cap"),
            s!("hood")][r.next_int_below(3)].clone()); }
        if r.next_int_below(4) == 0 { w.add(s!("scarf")); }
        self.worn.fill(Ref::NULL);
        if j == Job::GUARD {
            for s in arr![wear::Slot::HEAD, wear::Slot::CHEST, wear::Slot::LEGS, wear::Slot::FEET].iter() {
                let a: Ref<Wear> = Wear::new(s, 5, if r.next_int_below(3) == 0 { Rarity::RARE } else { Rarity::UNCOMMON }, wear::Boon::NONE);
                self.worn.set(s.ordinal(), a.clone());
            }
            self.set_max(self.set_hp(46.));
            let arm: i32 = r.next_int_below(4);
            self.hold(&items::Tool::new(if arm == 0 { items::Type::SWORD } else if arm == 1 { items::Type::HALBERD } else if arm == 2 { items::Type::MACE } else { items::Type::SPEAR }, 3, 1, 0));
            if self.f.peek().weapon.peek().kind.get().one_hand() {
                self.worn.set(wear::Slot::SHIELD.ordinal(), Wear::new(wear::Slot::SHIELD, 5, Rarity::UNCOMMON, wear::Boon::NONE));
            }
        }
        if !kid && j != Job::GUARD { self.dressed(j, &r, self.person.peek()); }
        self.wear.set(w.to_arr());
        if !kid {
            self.set_scale(self.person.peek().scale() * (if self.years.get() < 20 { 0.955 } else if self.years.get() > 62 { 0.965 } else { 1. }));
            self.set_size(1.);
        } else {
            self.set_scale((if self.years.get() < 15 { 0.64 + (self.years.get() - 8) as f64 * 0.025 } else if self.years.get() < 20 { 0.90 } else { 0.95 })
                + r.next_double() * (if self.years.get() < 15 { 0.04 } else { 0.11 }));
        }
        if kid { self.set_size(0.82); }
        self.pitch.set(0.78 + r.next_double() * 0.5 + (if self.years.get() < 15 { 0.45 } else if self.years.get() < 20 { 0.12 } else { 0. }) - (if self.person.peek().beard.get() > 0 { 0.10 } else { 0. }));
        self.nature.set(if j == Job::CHILD { face::Feel::JOY } else { Mob::st().NATURES[r.next_int_below(Mob::st().NATURES.len())] });
        if j != Job::GUARD { self.f.peek().weapon.peek().damage.set(2.); } else { self.f.peek().max_stamina.set(self.f.peek().stamina.put(1000.)); }
    }
    /// Clothes that fit somebody's trade and purse. They are real: whoever falls leaves them behind.
    pub fn dressed(&self, j: Job, r: &Random, p: &Ref<Person>) {
        let rough: bool = j == Job::SMITH || j == Job::GUNSMITH || j == Job::MINER || j == Job::HUNTER || j == Job::MASON;
        let rich: bool = j == Job::ELDER || j == Job::RULER || j == Job::MERCHANT || j == Job::JEWELLER || j == Job::ENCHANTER;
        let fine: bool = rich || j == Job::SCRIBE || j == Job::BARD || j == Job::STARGAZER || j == Job::TAILOR || r.next_int_below(4) == 0;
        let cloth: i32 = if r.next_boolean() { 1 } else { 0 };
        let a: Ref<Wear> = Wear::new(wear::Slot::CHEST, if rough && r.next_int_below(3) > 0 { 2 } else { cloth },
            if j == Job::RULER { Rarity::VERY_RARE } else if rich { Rarity::RARE } else if fine { Rarity::UNCOMMON } else { Rarity::COMMON }, wear::Boon::NONE);
        let b: Ref<Wear> = Wear::new(wear::Slot::LEGS, cloth, if fine { Rarity::UNCOMMON } else { Rarity::COMMON }, wear::Boon::NONE);
        let c: Ref<Wear> = Wear::new(wear::Slot::FEET, 2, if fine { Rarity::UNCOMMON } else { Rarity::COMMON }, wear::Boon::NONE);
        a.dye.set(self.tint_a.get());
        b.dye.set(arr![0x7a6248, 0x5a4a3c, 0x4a4f5a, 0x6a5a48, 0x545a44, 0x8a7a62][r.next_int_below(6)]);
        self.worn.set(wear::Slot::CHEST.ordinal(), a.clone());
        self.worn.set(wear::Slot::LEGS.ordinal(), b.clone());
        self.worn.set(wear::Slot::FEET.ordinal(), c.clone());
        if j == Job::ELDER || j == Job::RULER || j == Job::STARGAZER || !self.road.peek().is_null() && r.next_int_below(3) > 0 {
            let k: Ref<Wear> = Wear::new(wear::Slot::CLOAK, cloth, if rich { Rarity::UNCOMMON } else { Rarity::COMMON }, wear::Boon::NONE);
            k.dye.set(self.tint_b.get());
            self.worn.set(wear::Slot::CLOAK.ordinal(), k.clone());
        }
    }
    pub fn turn_t(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 89) }
    pub fn set_turn_t(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 89, v) }
    /// How high this person speaks.
    pub fn tone(&self) -> f64 { self.pitch.get() }
    /// Makes a sound with this person's own voice.
    pub fn cry(&self, s: &Str, loud: f64) {
        let k: Str = match s.as_str() {
            "hello" | "day" => { s!("hello") }
            "morning" | "evening" | "grumble" | "bye" | "thanks" => { s.clone() }
            "shout" => { if self.job() == Job::GUARD { s!("fear") } else { Str::NULL } }
            "sob" => { s!("sorrow") }
            _ => { Str::NULL }
        };
        if !k.is_null() && self.kind.get() == actor::Kind::FOLK && self.g.voices.person(&me(self), &k, loud) { return; }
        if self.dist(&self.g.player.peek().a) < 26. {
            self.g.sound.at(&(if self.person.peek().is_null() && self.lizard() < 0 { s.clone() } else { cat!(s, self.sex()) }), self.m.x(), self.m.y() + 1.2,
                self.m.z(), loud, self.pitch.get());
        }
    }
    /// Says something in words if this person's voice has them, and makes the old sound otherwise (which may be null).
    pub fn tell(&self, words: &Str, old: &Str, loud: f64) {
        if !self.g.voices.person(&me(self), words, loud) && !old.is_null() { self.cry(old, loud); }
    }
    /// A word of welcome that fits the hour.
    pub fn greet(&self, loud: f64) {
        if !self.g.voices.of(&me(self)).is_null() {
            let early: bool = self.g.time.get() > 0.2 && self.g.time.get() < 0.42;
            let late: bool = self.g.time.get() > 0.72 || self.g.time.get() < 0.2;
            let r: i32 = self.rnd.next_int_below(5);
            self.cry(&(if early && r < 2 { s!("morning") } else if late && r < 2 { s!("evening") } else { s!("hello") }), loud);
            if r == 4 && (late || self.g.player.peek().a.hp() < self.g.player.peek().a.max() * 0.5) { self.tell(&s!("warn"), &Str::NULL, loud); }
            return;
        }
        let timed: bool = !self.person.peek().is_null() && self.person.peek().female.get() && self.rnd.next_int_below(5) < 2;
        self.cry(&(if !timed { s!("hello") } else if self.g.time.get() < 0.23 || self.g.time.get() > 0.72 { s!("evening") } else if self.g.time.get() < 0.5 { s!("morning") } else { s!("day") }), loud);
    }
    pub fn chatting(&self) -> bool { self.chat() > 0. }
    pub fn provoked(&self, by: &Ref<Actor>) {
        if let Some(it) = rt::shared::under::<_, Fiend>(self) { return it.provoked_own(by); }
        self.provoked_own(by)
    }
    /// `provoked` as `Mob` does it.
    pub fn provoked_own(&self, by: &Ref<Actor>) {
        if by.is_null() { return; }
        if !self.horse.peek().is_null() {
            self.set_target(&Ref::NULL);
            self.set_slumber(0.);
            if !self.horse.peek().busy.get() { self.bolt(by.x(), by.z(), false); }
            return;
        }
        if !self.tame.peek().is_null() {
            self.set_last(by);
            let mut o: Ref<Mob> = Default::default();
            if by.bind_to(&mut o) && o.fair() { self.set_target(by); }
            return;
        }
        if self.slumber() > 0. {
            self.set_slumber(0.);
            self.set_fed_by(0);
        }
        self.set_calmed(0.);
        self.set_last(by);
        if !self.life.peek().is_null() && !self.life.peek().place.is_null() {
            self.g.places.wrath(&me(self), by);
            return;
        }
        if !self.road.peek().is_null() { self.g.road.hurt(&me(self), by); }
        if !self.road.peek().is_null() && self.road.peek().part.get().crook() { return; }
        if self.kind.get() == actor::Kind::FOLK {
            self.g.watch.violence(by);
            if *by == self.g.player.peek().a && !self.town().is_null() { self.g.renown_2(&self.town().site, -1); }
        }
        if self.kind.get().proud() || self.foe() {
            self.set_target(by);
            self.set_warned(0.);
            for o in self.g.mobs.look() {
                if *o != me(self) && o.kind.get() == self.kind.get() && self.foe() && o.foe() && o.target().is_null()
                    && o.dist(me(self).up_to::<Actor>()) < 14. { o.set_target(by); }
            }
        } else {
            self.bolt(by.m.x(), by.m.z(), self.prey());
            self.set_flee(6.);
            if self.kind.get() == actor::Kind::FOLK {
                self.act(if self.dist(by) < 4. { Gesture::RECOIL } else { Gesture::GASP });
                if self.job() != Job::GUARD {
                    self.tell(&(if self.hp() < self.max() * 0.5 && self.rnd.next_boolean() { s!("help") } else { s!("fear") }), &Str::NULL, 1.);
                }
                self.feel(face::Feel::FEAR, 4.);
                self.set_trust(self.trust() - 1.);
                for o in self.g.mobs.look() {
                    if !o.life.peek().is_null() && o.job() == Job::GUARD && !o.dead() && o.dist(me(self).up_to::<Actor>()) < 24. {
                        o.set_target(by);
                        o.set_trust(min(o.trust(), -1.));
                    }
                }
                if self.job() == Job::GUARD {
                    self.set_target(by);
                    self.set_flee(0.);
                }
            }
        }
    }
    pub fn sees(&self, o: &Ref<Actor>, r: f64) -> bool {
        let k: i32 = self.g.minds.sees(&me(self), o, r);
        if k >= 0 { return k == 1; }
        let d: f64 = self.dist(o);
        if d > r || o.dead() { return false; }
        if d < 4. { return true; }
        let a: Arr<f64> = arr![self.m.x(), self.m.y() + self.m.h() * 0.85, self.m.z()];
        let b: Arr<f64> = o.mid();
        let dx: f64 = b[0] - a[0];
        let dy: f64 = b[1] - a[1];
        let dz: f64 = b[2] - a[2];
        let l: f64 = (dx * dx + dy * dy + dz * dz).sqrt();
        {
            let mut t: f64 = 0.6;
            while t < l - 0.4 {
                if self.g.world.peek().solid_at(a[0] + dx / l * t, a[1] + dy / l * t, a[2] + dz / l * t) { return false; }
                t += 0.6;
            }
        }
        true
    }
    /// Is fighting the hero, a companion or the people of a town right now.
    pub fn engaged(&self) -> bool {
        let mut o: Ref<Mob> = Default::default();
        self.fair() && !self.civil() && (self.target() == self.g.player.peek().a || self.foe() && (!self.target().is_null() && !(self.target().bind_to(&mut o)
            && o.foe()) || self.last() == self.g.player.peek().a))
    }
    /// Fair game for the hero's helpers: whoever attacks the hero, and every foe that has not made peace.
    pub fn fair(&self) -> bool {
        if let Some(it) = rt::shared::under::<_, Pet>(self) { return it.fair_own(); }
        self.fair_own()
    }
    /// `fair` as `Mob` does it.
    pub fn fair_own(&self) -> bool {
        !self.dead() && self.slumber() <= 0. && self.tame.peek().is_null() && (self.target() == self.g.player.peek().a || self.foe() && !self.routed()
            && (!self.last().is_null() || !self.target().is_null() || !(!self.den.peek().is_null() && self.g.delve.peaceful(self.den.peek()) || self.fed() > 0.
            || self.lured() > 0.)))
    }
    // ------------------------------------------------------------ hunger, fear and company
    /// Seconds until a wolf is hungry again. A fed wolf leaves everybody alone who leaves it alone.
    pub fn fed(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 90) }
    pub fn set_fed(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 90, v) }
    /// Smells food right now.
    pub fn lured(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 91) }
    pub fn set_lured(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 91, v) }
    pub fn prey(&self) -> bool {
        if let Some(it) = rt::shared::under::<_, Pet>(self) { return it.prey_own(); }
        self.prey_own()
    }
    /// `prey` as `Mob` does it.
    pub fn prey_own(&self) -> bool { self.kind.get().prey() }
    /// Seconds a bear has been telling somebody to leave; 0 when it has not.
    pub fn warned(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 92) }
    pub fn set_warned(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 92, v) }
    /// The hero looks this way.
    pub fn watched(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 93) }
    pub fn set_watched(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 93, v) }
    /// Runs from a place and takes the herd along.
    pub fn bolt(&self, x: f64, z: f64, lead: bool) {
        self.set_flee(4. + self.rnd.next_double() * 2.);
        self.set_tx(self.m.x() * 2. - x + self.rnd.next_gaussian());
        self.set_tz(self.m.z() * 2. - z + self.rnd.next_gaussian());
        if lead {
            for o in self.g.mobs.look() {
                if *o != me(self) && o.kind.get() == self.kind.get() && !o.dead() && o.flee() < 0. && o.dist(me(self).up_to::<Actor>()) < 14. { o.bolt(x, z,
                    false); }
            }
        }
    }
    /// What animals think of a few times a second.
    pub fn nature(&self, p: &Ref<Actor>) {
        if self.prey() { self.graze(p); } else { self.hunt(p); }
    }
    /// Animals that eat grass look out for hunters and for people in a hurry.
    pub fn graze(&self, p: &Ref<Actor>) {
        if self.flee() > 0. || !self.target().is_null() { return; }
        for o in self.g.mobs.look() {
            if !o.kind.get().hunter() || o.dead() || !(o.target().same_as(&me(self)) && self.dist(o.up_to::<Actor>()) < 15.
                || self.dist(o.up_to::<Actor>()) < 7. && o.fed() <= 0.) { continue; }
            if self.kind.get() == actor::Kind::DONKEY && o.kind.get() == actor::Kind::WOLF {
                self.set_target(o.up_to::<Actor>());
                return;
            }
            // a donkey keeps wolves off the flock
            self.bolt(o.m.x(), o.m.z(), true);
            return;
        }
        if !self.g.player.peek().crouch.get() && self.dist(p) < Wilds::wary(self.kind.get(), hypot(p.m.vx(), p.m.vz())) {
            self.bolt(p.m.x(), p.m.z(), true);
            return;
        }
        if self.kind.get() == actor::Kind::PIG && self.q.peek().graze.get() > 0.5 && self.dist(p) < 26. && self.rnd.next_int_below(420) == 0 { self.truffle(); }
    }
    pub fn truffle(&self) {
        self.g.drop_(&items::Stack::new_2(Items::SHROOM, 1), self.m.x() + self.yaw().sin() * 0.7, self.m.y() + 0.2, self.m.z() + self.yaw().cos() * 0.7, 0.,
            2., 0.);
        self.g.sound.at(&s!("pig"), self.m.x(), self.m.y() + 0.5, self.m.z(), 0.8, 1.15);
    }
    /// Does it eat this? Bears take almost everything.
    pub fn tasty(&self, id: i32) -> bool { Mob::smells(id) & (if self.kind.get() == actor::Kind::BEAR { 3 } else { 1 }) != 0 }
    /// 1 for all hunters, 2 for bears.
    pub fn smells(id: i32) -> i32 {
        if Meat::set_raw(id) || Meat::roasted(id) { 1 } else if id == Items::FISH || id == Items::GRILLED_FISH || id == Items::HONEY
            || id == Items::BERRIES { 2 } else { 0 }
    }
    /// Predators look for food that lies around first, then for prey of their size.
    pub fn hunt(&self, p: &Ref<Actor>) {
        if self.routed() || !self.march.peek().is_null() { return; }
        if self.fed() > 0. {
            if self.last().is_null() { self.set_target(&Ref::NULL); }
            return;
        }
        if self.cat() {
            let dx: f64 = self.m.x() - p.m.x();
            let dz: f64 = self.m.z() - p.m.z();
            let d: f64 = hypot(dx, dz) + 1e-6;
            self.set_watched((dx * hpcore::exact::sin(self.g.player.peek().yaw.get()) - dz * hpcore::exact::cos(self.g.player.peek().yaw.get())) / d > 0.72);
            if self.hp() < self.max() * 0.3 && !self.last().is_null() {
                self.set_target(&Ref::NULL);
                self.set_last(&Ref::NULL);
                self.set_fed(60.);
                self.bolt(p.m.x(), p.m.z(), false);
                self.set_flee(8.);
                return;
            }
        }
        if !self.last().is_null() { return; }
        let mut meal: Ref<game::Drop> = Ref::NULL;
        let mut best: f64 = 14.;
        for d in self.g.drops.look() {
            if self.tasty(d.s.peek().id.get()) {
                let q: f64 = hypot(d.x() - self.m.x(), d.z() - self.m.z()) + (d.y() - self.m.y()).abs() * 2.;
                if q < best {
                    best = q;
                    meal = d.clone();
                }
            }
        }
        if !meal.is_null() {
            self.set_goal(best);
            self.set_pause(0.);
            self.set_tx(meal.x());
            self.set_tz(meal.z());
            if best < 1.2 + self.m.w() {
                if meal.s.peek().n.dec() - 1 <= 0 { self.g.drops.remove(&meal); }
                self.eat();
            } else { self.set_lured(0.7); }
            self.set_target(&Ref::NULL);
            self.set_warned(0.);
            return;
        }
        if !self.target().is_null() { return; }
        let mut o: Ref<Mob> = Ref::NULL;
        best = (if self.kind.get() == actor::Kind::GATOR { 7 } else if self.kind.get() == actor::Kind::BEAR { 9 } else { 26 }) as f64;
        for q in self.g.mobs.look() {
            if q.prey() && !q.dead() && (self.kind.get() != actor::Kind::WOLF || !q.kind.get().large()) && self.dist(q.up_to::<Actor>()) < best
                && self.sees(q.up_to::<Actor>(), 26.) {
                best = self.dist(q.up_to::<Actor>());
                o = q.clone();
            }
        }
        if !o.is_null() { self.set_target(o.up_to::<Actor>()); }
    }
    /// Eats, and is content for some minutes.
    pub fn eat(&self) {
        self.set_fed(260.);
        self.set_target(&Ref::NULL);
        self.set_last(&Ref::NULL);
        if self.dist(&self.g.player.peek().a) < 24. { self.g.sound.at(&s!("eat"), self.m.x(), self.m.y() + 0.5, self.m.z(), 0.8, 0.7); }
    }
    /// Herds stay together.
    pub fn company(&self) {
        let mut x: f64 = 0.;
        let mut z: f64 = 0.;
        let mut n: i32 = 0;
        for o in self.g.mobs.look() {
            if *o != me(self) && o.kind.get() == self.kind.get() && !o.dead() && o.dist(me(self).up_to::<Actor>()) < 26. {
                x += o.m.x();
                z += o.m.z();
                n += 1;
            }
        }
        if n == 0 { return; }
        x /= n as f64;
        z /= n as f64;
        let d: f64 = hypot(x - self.m.x(), z - self.m.z());
        if d > 5.5 {
            self.set_tx(x + self.rnd.next_gaussian() * 2.);
            self.set_tz(z + self.rnd.next_gaussian() * 2.);
            self.set_goal(d);
        }
    }
    /// One moment of life: a decision a few times a second, then where to go, then the step itself.
    pub fn update(&self, dt: f64) {
        if let Some(it) = rt::shared::under::<_, Pet>(self) { return it.update_own(dt); }
        if let Some(it) = rt::shared::under::<_, Fiend>(self) { return it.update_own(dt); }
        self.update_own(dt)
    }
    /// `update` as `Mob` does it.
    pub fn update_own(&self, dt: f64) {
        if self.dead() { return; }
        let run: f64 = self.tick(dt);
        self.doze(dt);
        if !self.horse.peek().is_null() {
            self.set_target(&Ref::NULL);
            if self.horse.peek().busy.get() { return; }
            if self.slumber() <= 0. && self.think() < 0. {
                for o in self.g.mobs.look() {
                    if *o != me(self) && !o.dead() && o.horse.peek().is_null() && (o.target().same_as(&me(self)) || o.foe() && !Tame::own(o.up_to::<Actor>())
                        || !o.f.peek().is_null() && !o.f.peek().attack.peek().is_null()) && self.dist(o.up_to::<Actor>()) < 7. {
                        self.bolt(o.x(), o.z(), false);
                        break;
                    }
                }
            }
            if !self.tame.peek().is_null() && self.slumber() <= 0. {
                self.set_think(if self.think() < 0. { 0.32 } else { self.think() });
                self.tame.peek().stay.set(true);
                if self.hurt_by() > 5. {
                    self.set_hp(min(self.max(), self.hp() + self.max() * 0.006 * dt));
                    self.set_last(&Ref::NULL);
                }
                if self.flee() > 0. {
                    let v: Arr<f64> = self.intent(dt, run);
                    self.go(dt, v[0], v[1], v[2]);
                } else {
                    let r: f64 = hypot(self.hx() - self.x(), self.hz() - self.z());
                    let k: f64 = if r > 0.55 { min(2., self.kind.get().walk.get() / r) } else { 0. };
                    self.set_pause(1.);
                    self.go(dt, (self.hx() - self.x()) * k, (self.hz() - self.z()) * k, f64::NAN);
                }
                return;
            }
        }
        if self.think() < 0. {
            self.set_think(0.25 + self.rnd.next_double() * 0.2);
            if self.slumber() > 0. { self.set_target(&Ref::NULL); } else if !self.tame.peek().is_null() { self.tame.peek().mind(); } else if !Tame::tempted(&me(self)) { self.mind(); }
        }
        let v: Arr<f64> = if self.slumber() > 0. { arr![0., 0., f64::NAN] } else if !self.tame.peek().is_null()
            && self.stun() <= 0. { self.tame.get().intent(dt, run) } else if self.stun() <= 0. { self.intent(dt, run) } else { arr![0., 0., f64::NAN] };
        self.go(dt, v[0], v[1], v[2]);
        self.treads();
    }
    /// Lets time pass for everything that waits, and gives a sound now and then. Returns how fast they can run.
    pub fn tick(&self, dt: f64) -> f64 {
        self.set_fed(self.fed() - dt);
        self.set_lured(self.lured() - dt);
        self.set_scared(self.scared() - dt);
        self.set_think(self.think() - dt);
        self.set_pause(self.pause() - dt);
        self.set_cool(self.cool() - dt);
        self.set_flee(self.flee() - dt);
        self.set_stun(self.stun() - dt);
        self.set_power(self.power() - dt);
        self.set_feat(self.feat() - dt);
        self.set_haste(self.haste() - dt);
        self.set_jump_cd(self.jump_cd() - dt);
        self.set_marked(self.marked() - dt);
        self.set_calmed(self.calmed() + dt);
        if !self.f.peek().is_null() { self.f.peek().guard.set(false); }
        self.set_sound(self.sound() - dt);
        if self.sound() < 0. {
            self.set_sound(7. + self.rnd.next_double() * 16.);
            if self.dist(&self.g.player.peek().a) < 40. && self.kind.get() != actor::Kind::FOLK {
                self.g.sound.at(&self.voice(false), self.m.x(), self.m.y() + self.m.h() * 0.8, self.m.z(), 0.6, 0.9 + self.rnd.next_double() * 0.25);
            }
        }
        (if self.horse.peek().is_null() { self.kind.get().run.get() } else { self.horse.peek().speed.get() }) * (if self.haste() > 0. { 1.22 } else { 1. }) * (if self.frozen() > 0. { 0.5 } else { 1. }) * (if self.webbed() > 0. { 0.4 } else { 1. })
    }
    /// Those who fight side by side, whatever else happens.
    pub fn side_kind(k: actor::Kind) -> i32 {
        match k {
            actor::Kind::GRUK | actor::Kind::OGRE | actor::Kind::GUTTER => { 1 }
            actor::Kind::BONELING | actor::Kind::WRAITH | actor::Kind::HOUND | actor::Kind::TOLLKEEPER | actor::Kind::LICH | actor::Kind::BARROW | actor::Kind::SEXTON | actor::Kind::WAX | actor::Kind::SALT => { 2 }
            actor::Kind::GOLEM | actor::Kind::GARGOYLE => { 3 }
            actor::Kind::SKITTER | actor::Kind::QUEEN => { 4 }
            _ => { 10 + k.ordinal() }
        }
    }
    /// Monsters of different peoples cannot stand each other: raiders and undead, golems and hives. Those who hold the same dungeon, building or raid keep the
    /// peace, and nobody picks a fight with a dragon.
    pub fn rivals(&self, o: &Ref<Mob>) -> bool {
        *o != me(self) && self.foe() && o.foe() && !Tame::own(me(self).up_to::<Actor>()) && !Tame::own(o.up_to::<Actor>())
            && Mob::side_kind(self.kind.get()) != Mob::side_kind(o.kind.get()) && (self.den.peek().is_null() || self.den.get() != o.den.get())
            && (self.place.peek().is_null() || self.place.get() != o.place.get()) && !(!self.march.peek().is_null() && !o.march.peek().is_null())
            && !self.g.watch.together(&me(self), o)
    }
    pub fn rival(&self, mut r: f64) -> Ref<Mob> {
        if self.rooted() || !self.march.peek().is_null() || self.kind.get() == actor::Kind::MIMIC || self.kind.get().hunter()
            && (self.kind.get() == actor::Kind::GATOR || self.fed() > 0.) { return Ref::NULL; }
        let mut best: Ref<Mob> = Ref::NULL;
        for o in self.g.mobs.look() {
            let mut z: Ref<Fiend> = Default::default();
            if o.dead() || o.kind.get() == actor::Kind::DRAGON || o.kind.get() == actor::Kind::MIMIC || !self.rivals(o) || o.bind_to(&mut z) && (z.stone.get()
                || z.asleep.get()) { continue; }
            let d: f64 = self.dist(o.up_to::<Actor>());
            if d < r && self.sees(o.up_to::<Actor>(), r) {
                r = d;
                best = o.clone();
            }
        }
        best
    }
    /// Whom to attack and whom to run from.
    pub fn mind(&self) {
        if let Some(it) = rt::shared::under::<_, Pet>(self) { return it.mind_own(); }
        if let Some(it) = rt::shared::under::<_, Fiend>(self) { return it.mind_own(); }
        self.mind_own()
    }
    /// `mind` as `Mob` does it.
    pub fn mind_own(&self) {
        if self.g.minds.mind(&me(self)) { return; }
        // mind.rs does the same: change both
        let p: Ref<Actor> = self.g.player.peek().a.clone();
        if self.kind.get().beast() { self.nature(&p); }
        // whoever holds a place does not leave it for a quarrel with the wildlife
        if !self.place.peek().is_null() && self.target().is_a::<Mob>() && self.target() != self.last() && hypot(self.m.x() - self.hx(),
            self.m.z() - self.hz()) > 20. { self.set_target(&Ref::NULL); }
        if self.routed() || self.scared() > 0. || self.kind.get() == actor::Kind::GUTTER && self.flee() > 0. || !self.den.peek().is_null()
            && self.last().is_null() && self.g.delve.peaceful(self.den.peek()) || (self.fed() > 0. || self.lured() > 0.)
            && self.last().is_null() { self.set_target(&Ref::NULL); } else if !self.road.peek().is_null()
            && self.road.peek().leaving.get() { self.set_target(&Ref::NULL); } else if self.foe() && !self.g.peaceful.get() {
            if !self.target().is_null() {
                if self.target().dead() || self.dist(&self.target()) > Wilds::chase(self.kind.get()) {
                    self.set_target(&Ref::NULL);
                    if self.kind.get() == actor::Kind::GATOR || self.kind.get() == actor::Kind::BEAR { self.set_last(&Ref::NULL); }
                }
            } else if self.kind.get() == actor::Kind::BEAR && self.last().is_null() { self.warn(&p); } else {
                let mut r: f64 = Wilds::reach(self.kind.get());
                if self.g.player.peek().crouch.get() { r *= 0.5; }
                r *= self.g.player.peek().perks.less(perk::Bonus::QUIET) * self.g.player.peek().hush();
                if !self.g.player.peek().perks.hidden() && self.sees(&p, r) {
                    self.set_target(&p);
                    self.g.noticed(&me(self));
                } else {
                    for o in self.g.mobs.look() {
                        if o.civil() && !o.dead() && self.dist(o.up_to::<Actor>()) < 14. && self.sees(o.up_to::<Actor>(), 14.) {
                            self.set_target(o.up_to::<Actor>());
                            break;
                        }
                    }
                }
                let enemy: Ref<Mob> = if !self.place.peek().is_null() && hypot(self.m.x() - self.hx(), self.m.z() - self.hz()) > 16. { Ref::NULL } else {
                    self.rival(if self.target().is_null() { (if !self.place.peek().is_null() { 11 } else { 17 }) as f64 } else { self.dist(&self.target()) * 0.6 })
                };
                if !enemy.is_null() { self.set_target(enemy.up_to::<Actor>()); }
                if !self.target().is_null() {
                    for o in self.g.mobs.look() {
                        if *o != me(self) && o.kind.get() == self.kind.get() && o.foe() && o.target().is_null()
                            && self.dist(o.up_to::<Actor>()) < 10. { o.set_target(&self.target()); }
                    }
                }
            }
        }
        if !self.life.peek().is_null() && !self.life.peek().place.is_null() && !self.target().is_null() {
            if self.target().dead() || self.dist(&self.target()) > 44. || self.target() == p && !self.g.places.angry(&self.life.peek().place) {
                self.set_target(&Ref::NULL);
                self.hold(&Ref::NULL);
            }
        } else if self.kind.get() == actor::Kind::FOLK && self.job() == Job::GUARD {
            if self.target().is_null() && !p.dead() && !self.town().is_null() && self.g.renown(&self.town().site) <= Game::OUTLAW && self.sees(&p, 14.) {
                self.set_target(&p);
                self.cry(&s!("shout"), 1.);
            }
            if self.target().is_null() {
                for o in self.g.mobs.look() {
                    if !o.dead() && o.foe() && o.dist(me(self).up_to::<Actor>()) < 20. && self.sees(o.up_to::<Actor>(), 20.) {
                        self.set_target(o.up_to::<Actor>());
                        self.cry(&s!("shout"), 1.);
                        break;
                    }
                }
            } else if self.target().dead() || self.dist(&self.target()) > 26. { self.set_target(&Ref::NULL); }
        } else if self.lizard() >= 0 && self.civil() && !self.target().is_null() {
            if self.target().dead() || self.dist(&self.target()) > 44. {
                self.set_target(&Ref::NULL);
                self.hold(&Ref::NULL);
            }
        } else if self.civil() && self.flee() < 0. {
            for o in self.g.mobs.look() {
                if !o.dead() && o.foe() && o.dist(me(self).up_to::<Actor>()) < 11. {
                    // the lizard folk do not run from monsters
                    if self.lizard() >= 0 {
                        self.rises(o.up_to::<Actor>());
                        break;
                    }
                    self.set_flee(3.);
                    self.set_tx(self.m.x() * 2. - o.m.x());
                    self.set_tz(self.m.z() * 2. - o.m.z());
                    self.frightened();
                    break;
                }
            }
        }
        if self.kind.get() == actor::Kind::DEER && self.flee() < 0. && !self.g.player.peek().crouch.get() && self.dist(&p) < 9. && hypot(p.m.vx(),
            p.m.vz()) > 2. {
            self.set_flee(4.);
            self.set_tx(self.m.x() * 2. - p.m.x());
            self.set_tz(self.m.z() * 2. - p.m.z());
        }
        if self.kind.get().proud() && !self.target().is_null() && (self.target().dead() || self.dist(&self.target()) > 24.) { self.set_target(&Ref::NULL); }
        if self.g.peaceful.get() && self.foe() { self.set_target(&Ref::NULL); }
    }
    /// Takes up arms against a monster, which changes nothing between this one and the hero.
    pub fn rises(&self, o: &Ref<Actor>) {
        let t: f64 = self.trust();
        self.rise_actor(o);
        self.set_trust(t);
        self.cry(&s!("shout"), 1.);
    }
    pub fn frightened(&self) {
        if !self.face.peek().feels(face::Feel::FEAR) {
            self.act(Gesture::RECOIL);
            self.tell(&(if self.hp() < self.max() * 0.5 && self.rnd.next_boolean() { s!("help") } else { s!("fear") }), &s!("gasp"), 0.9);
        }
        self.feel(face::Feel::FEAR, 3.);
    }
    /// A bear does not start a fight. It stands up and roars at whoever comes close, and only then loses its temper.
    pub fn warn(&self, p: &Ref<Actor>) {
        let d: f64 = self.dist(p);
        let near: bool = !self.g.peaceful.get() && !p.dead() && !self.g.player.peek().perks.hidden()
            && d < (if self.g.player.peek().crouch.get() { 6 } else { 12 }) as f64 && self.sees(p, 12.);
        if !near {
            self.set_warned(max(0., self.warned() - 0.1));
            return;
        }
        if self.warned() == 0. {
            self.q.peek().kind.set(2);
            self.q.peek().attack.set(0.);
            self.set_bit(true);
            self.warns();
        }
        self.set_warned(self.warned() + 0.35);
        self.set_pause(max(self.pause(), 1.));
        self.q.peek().look.set(max(-1., min(1., Actor::wrap(self.yaw_to(p.m.x(), p.m.z()) - self.yaw()))));
        if d < 4.5 || self.warned() > 5. {
            self.set_target(p);
            self.set_warned(0.);
            self.g.noticed(&me(self));
        }
    }
    pub fn warns(&self) {
        self.g.sound.at(&s!("bear"), self.m.x(), self.m.y() + 1.2, self.m.z(), 1., 0.85);
        self.g.shake(0.12);
        if self.g.done.add(s!("bear")) { self.g.toast(&s!("The bear is warning you. Walk away, or drop it something to eat")); }
    }
    /// Where to go now: a speed along x and z, and where to look (NaN for straight ahead).
    pub fn intent(&self, dt: f64, run: f64) -> Arr<f64> {
        if let Some(it) = rt::shared::under::<_, Pet>(self) { return it.intent_own(dt, run); }
        if let Some(it) = rt::shared::under::<_, Fiend>(self) { return it.intent_own(dt, run); }
        self.intent_own(dt, run)
    }
    /// `intent` as `Mob` does it.
    pub fn intent_own(&self, dt: f64, run: f64) -> Arr<f64> {
        if !self.horse.peek().is_null() { self.set_target(&Ref::NULL); }
        if !self.target().is_null() { return self.fight(dt, run); }
        if self.flee() > 0. { return self.roam(dt, run); }
        if !self.life.peek().is_null() { self.life.get().step(dt) } else if self.kind.get() == actor::Kind::FOLK && (self.chatting()
            || self.g.talking.get() == me(self)) { self.visit(dt) } else if !self.road.peek().is_null() { self.g.road.step(&me(self), dt,
            run) } else { self.roam(dt, run) }
    }
    /// Runs away, marches or wanders about.
    pub fn roam(&self, dt: f64, run: f64) -> Arr<f64> {
        let r: Arr<f64> = self.g.minds.roam(&me(self), dt, run);
        if !r.is_null() { return r; }
        // mind.rs does the same: change both
        if self.flee() > 0. {
            if hypot(self.tx() - self.m.x(), self.tz() - self.m.z()) < 1.5 {
                self.set_tx(self.m.x() + hpcore::exact::sin(self.yaw()) * 9.);
                self.set_tz(self.m.z() + hpcore::exact::cos(self.yaw()) * 9.);
            }
            let a: f64 = (self.tx() - self.m.x()).atan2(self.tz() - self.m.z()) + (if self.kind.get() == actor::Kind::RABBIT { hpcore::exact::sin(self.age() * 5. + self.hx()) * 0.95 } else { hpcore::exact::sin(self.age() * 1.3 + self.hx()) * 0.5 });
            if self.stuck() > 0.5 {
                self.set_tx(self.m.x() + self.rnd.next_gaussian() * 9.);
                self.set_tz(self.m.z() + self.rnd.next_gaussian() * 9.);
                self.set_stuck(0.);
            }
            return arr![hpcore::exact::sin(a) * run, hpcore::exact::cos(a) * run, f64::NAN];
        }
        if !self.march.peek().is_null() { self.march() } else { self.wander(dt) }
    }
    /// How far to turn from the wanted way to get past something in it, and for how long that still holds.
    pub fn bend(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 94) }
    pub fn set_bend(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 94, v) }
    pub fn bend_t(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 95) }
    pub fn set_bend_t(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 95, v) }
    /// Do they already know their way, along a route they looked up?
    pub fn guided(&self) -> bool {
        if let Some(it) = rt::shared::under::<_, Pet>(self) { return it.guided_own(); }
        self.guided_own()
    }
    /// `guided` as `Mob` does it.
    pub fn guided_own(&self) -> bool { !self.life.peek().is_null() && self.target().is_null() && self.flee() <= 0. }
    /// Is there a wall that way, too high to hop over?
    pub fn shut(&self, dx: f64, dz: f64) -> bool {
        {
            let mut far: f64 = self.m.w() + 0.5;
            while far < self.m.w() + 1.4 {
                for s in -1..=1 {
                    let x: f64 = self.m.x() + dx * far - dz * s as f64 * self.m.w() * 0.7;
                    let z: f64 = self.m.z() + dz * far + dx * s as f64 * self.m.w() * 0.7;
                    if self.g.world.peek().solid_at(x, self.m.y() + 1.3, z) || s == 0 && self.swim.feared(x, z) { return true; }
                }
                far += 0.7;
            }
        }
        false
    }
    /// Turns away from walls: the smallest turn that leads somewhere, to the same side as before when it can.
    pub fn detour(&self, dt: f64, wx: f64, wz: f64, sp: f64) -> f64 {
        self.set_bend_t(self.bend_t() - dt);
        if self.bend_t() > 0. { return self.bend(); }
        if !self.target().is_null() && self.dist(&self.target()) < 1.6 || !self.shut(wx / sp, wz / sp) {
            self.set_bend_t(if self.bend() == 0. { 0.12 } else { 0.35 });
            self.set_bend(0.);
            return 0.;
        }
        for i in 1..6 {
            for k in 0..2 {
                let a: f64 = i as f64 * 0.5 * self.side() as f64 * (if k == 0 { 1 } else { -1 }) as f64;
                let c: f64 = hpcore::exact::cos(a);
                let s: f64 = hpcore::exact::sin(a);
                let dx: f64 = (wx * c - wz * s) / sp;
                let dz: f64 = (wx * s + wz * c) / sp;
                if self.shut(dx, dz) { continue; }
                if k == 1 { self.side_1(-self.side()); }
                self.set_bend_t(0.5);
                self.set_bend(a);
                return a;
            }
        }
        self.set_bend_t(0.3);
        self.set_bend(0.);
        0.
    }
    pub fn running(&self) -> bool { self.flee() > 0. }
    /// Is on the way to the far shore.
    pub fn crossing(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 96) }
    pub fn set_crossing(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 96, v) }
    /// Walks, hops or climbs that way, keeping out of trouble: walls, water, long drops, each other.
    pub fn go(&self, dt: f64, wx: f64, wz: f64, face: f64) {
        if let Some(it) = rt::shared::under::<_, Fiend>(self) { return it.go_own(dt, wx, wz, face); }
        self.go_own(dt, wx, wz, face)
    }
    /// `go` as `Mob` does it.
    pub fn go_own(&self, dt: f64, mut wx: f64, mut wz: f64, face: f64) {
        if self.g.minds.go(&me(self), dt, wx, wz, face) { return; }
        // life.rs does the same: change both
        if self.swim.step(dt, wx, wz, face) {
            self.set_stuck(0.);
            return;
        }
        let sp: f64 = hypot(wx, wz);
        if sp > 0.1 && self.m.ground() && !self.guided() {
            let a: f64 = self.detour(dt, wx, wz, sp);
            if a != 0. {
                let c: f64 = hpcore::exact::cos(a);
                let s: f64 = hpcore::exact::sin(a);
                let x: f64 = wx * c - wz * s;
                wz = wx * s + wz * c;
                wx = x;
            }
        }
        if sp > 0.1 && self.m.ground() {
            let ax: f64 = self.m.x() + wx / sp * (0.7 + self.m.w());
            let az: f64 = self.m.z() + wz / sp * (0.7 + self.m.w());
            let md: i32 = self.g.space.peek().medium(ax, self.m.y() - 0.3, az);
            let drop: bool = !self.g.world.peek().solid_at(ax, self.m.y() + 0.35, az) && !self.g.world.peek().solid_at(ax, self.m.y() - 0.1, az)
                && !self.g.world.peek().solid_at(ax, self.m.y() - 0.6, az) && !self.g.world.peek().solid_at(ax, self.m.y() - 1.6, az)
                && !self.g.world.peek().solid_at(ax, self.m.y() - 2.6, az) && !self.g.world.peek().solid_at(ax, self.m.y() - 3.4, az);
            let pool: bool = md == 1 || drop && self.swim.depth(ax, az) > 0.;
            let brave: bool = !self.target().is_null() || self.flee() >= 0. || self.crossing() || self.kind.get() == actor::Kind::GATOR
                || Tame::own(me(self).up_to::<Actor>());
            if md == 2 || pool && (self.swim.feared(ax, az) || !brave && self.m.wet() < 0.2) || !pool && drop && (self.target().is_null()
                || self.rnd.next_int_below(3) > 0) {
                self.set_goal(f64::NAN);
                self.set_crossing(false);
                wx = { wz = 0.; wz };
                self.set_pause(0.6);
            }
        }
        for o in self.g.mobs.look() {
            if *o != me(self) && !o.dead() {
                let dx: f64 = self.m.x() - o.m.x();
                let dz: f64 = self.m.z() - o.m.z();
                let r: f64 = self.m.w() + o.m.w() + 0.12;
                let mut d: f64 = dx * dx + dz * dz;
                if d < r * r && d > 1e-6 && (self.m.y() - o.m.y()).abs() < 1.4 {
                    d = d.sqrt();
                    self.m.set_vx(self.m.vx() + dx / d * (r - d) * 9. * dt * 8.);
                    self.m.set_vz(self.m.vz() + dz / d * (r - d) * 9. * dt * 8.);
                }
            }
        }
        if self.kind.get() == actor::Kind::GLOB || self.kind.get() == actor::Kind::MIMIC { self.hopping(dt, wx, wz, sp); } else {
            let drive: f64 = if self.f.peek().is_null() { 0. } else { self.f.peek().drive() * self.size() * 0.8 };
            if drive > 0. {
                wx = hpcore::exact::sin(self.yaw()) * drive;
                wz = hpcore::exact::cos(self.yaw()) * drive;
            } else if !self.f.peek().is_null() && !self.f.peek().attack.peek().is_null() {
                wx *= 0.25;
                wz *= 0.25;
            }
            if self.stun() > 0. {
                wx = { wz = 0.; wz };
            }
            self.steer(wx, wz, if self.m.ground() { 8. } else { 1.2 }, dt);
            if sp > 0.15 || !face.is_nan() {
                self.turn_to(if face.is_nan() { wx.atan2(wz) } else { face }, dt * (if !self.f.peek().is_null()
                    && !self.f.peek().attack.peek().is_null() { 2.2 } else if self.kind.get() == actor::Kind::GOLEM
                    || self.kind.get() == actor::Kind::DRAGON { 2.4 } else if self.kind.get() == actor::Kind::OGRE
                    || self.kind.get() == actor::Kind::QUEEN { 3.4 } else { 7. }));
            }
        }
        if sp > 0.5 && self.kind.get() != actor::Kind::GLOB && self.kind.get() != actor::Kind::MIMIC {
            let mv: f64 = hypot(self.m.x() - self.last_x(), self.m.z() - self.last_z());
            self.set_stuck(if mv < sp * dt * 0.3 { self.stuck() + dt } else { max(0., self.stuck() - dt * 2.) });
            if self.m.wall() && self.m.ground() && self.jump_cd() < 0. && self.stuck() > 0.12 && self.kind.get() != actor::Kind::GOLEM
                && self.kind.get() != actor::Kind::DRAGON {
                self.m.set_vy(if self.horse.peek().is_null() { 7.6 } else { self.horse.peek().jump.get() });
                // over one block, also when frames are long
                self.m.set_ground(false);
                self.set_jump_cd(0.8);
            }
            if self.stuck() > 1.6 {
                self.set_goal(f64::NAN);
                self.set_stuck(0.);
                self.side_1(-self.side());
            }
        }
        self.set_last_x(self.m.x());
        self.set_last_z(self.m.z());
        if !self.q.peek().is_null() {
            self.q.peek().turn.set(0.);
            self.q.peek().alert.set(self.q.peek().alert.get() + ((if !self.target().is_null() { 1 } else { 0 }) as f64 - self.q.peek().alert.get()) * min(1.,
                dt * 4.));
            self.q.peek().graze.set(self.q.peek().graze.get() + ((if self.pause() > 0.4 && self.target().is_null() && self.flee() < 0. && self.prey()
                && hpcore::exact::sin(self.age() * 0.37 + self.hz()) > -0.2 { 1 } else { 0 }) as f64 - self.q.peek().graze.get()) * min(1., dt * 2.4));
            if !self.target().is_null() {
                let a: f64 = Actor::wrap(self.yaw_to(self.target().m.x(), self.target().m.z()) - self.yaw());
                self.q.peek().look.add((max(-1., min(1., a)) - self.q.peek().look.get()) * min(1., dt * 6.));
            } else { self.q.peek().look.mul(1. - min(1., dt * 2.)); }
        }
        self.physics(dt, 22.);
    }
    /// Somebody without a home or a trade still talks and looks at people.
    pub fn visit(&self, dt: f64) -> Arr<f64> {
        let still: Arr<f64> = arr![0., 0., f64::NAN];
        if self.g.talking.get() == me(self) {
            still.set(2, self.yaw_to(self.g.player.peek().a.m.x(), self.g.player.peek().a.m.z()));
            return still;
        }
        self.chatter(dt, &still)
    }
    pub fn march(&self) -> Arr<f64> {
        let dx: f64 = self.march.peek()[0] - self.m.x();
        let dz: f64 = self.march.peek()[1] - self.m.z();
        let d: f64 = hypot(dx, dz);
        if d < 1.4 { return arr![0., 0., f64::NAN]; }
        let s: f64 = if self.routed() { self.kind.get().run.get() } else if d > 9. { self.kind.get().run.get() * 0.72 } else { self.kind.get().walk.get() * 1.5 };
        arr![dx / d * s, dz / d * s, f64::NAN]
    }
    pub fn wander(&self, dt: f64) -> Arr<f64> {
        if self.rooted() || self.pause() > 0. { return arr![0., 0., f64::NAN]; }
        if self.goal().is_nan() {
            let a: f64 = self.rnd.next_double() * 6.283;
            let r: f64 = 3. + self.rnd.next_double() * 9.;
            self.set_tx(self.m.x() + hpcore::exact::sin(a) * r);
            self.set_tz(self.m.z() + hpcore::exact::cos(a) * r);
            if hypot(self.tx() - self.hx(), self.tz() - self.hz()) > (if !self.den.peek().is_null() { 5 } else if !self.place.peek().is_null() { 11 } else if self.kind.get() == actor::Kind::GATOR { 9 } else { 40 }) as f64 {
                self.set_tx(self.hx());
                self.set_tz(self.hz());
            }
            self.set_goal(r);
            self.set_crossing(false);
            if self.den.peek().is_null() && self.kind.get() != actor::Kind::GATOR && self.kind.get() != actor::Kind::WRAITH && self.rnd.next_int_below(4) == 0
                && self.swim.able() {
                let far: Arr<f64> = self.swim.across(hpcore::exact::sin(a), hpcore::exact::cos(a), 30.);
                if !far.is_null() {
                    self.set_tx(far[0]);
                    self.set_tz(far[1]);
                    self.set_crossing(true);
                }
            }
            if !self.crossing() && (self.prey() || self.kind.get() == actor::Kind::WOLF && self.den.peek().is_null()) { self.company(); }
        }
        let d: f64 = hypot(self.tx() - self.m.x(), self.tz() - self.m.z());
        if d < 0.8 {
            self.set_goal(f64::NAN);
            self.set_crossing(false);
            self.set_pause((2. + self.rnd.next_double() * 7.) * (if self.kind.get() == actor::Kind::GATOR { 3 } else { 1 }) as f64);
            return arr![0., 0., f64::NAN];
        }
        let s: f64 = self.kind.get().walk.get();
        arr![(self.tx() - self.m.x()) / d * s, (self.tz() - self.m.z()) / d * s, f64::NAN]
    }
    /// A conversation with the mate: taking turns, laughing, parting.
    pub fn chatter(&self, dt: f64, still: &Arr<f64>) -> Arr<f64> {
        if self.mate().is_null() || self.mate().dead() {
            self.set_chat(0.);
            self.set_mate(&Ref::NULL);
            return still.clone();
        }
        self.set_chat(self.chat() - dt);
        still.set(2, self.yaw_to(self.mate().m.x(), self.mate().m.z()));
        self.set_turn_t(self.turn_t() - dt);
        if self.f.peek().act().is_null() && self.turn_t() < 0. {
            let end: bool = self.chat() < 2.6;
            self.set_turn_t(if end { 9. } else { 0.5 + self.rnd.next_double() * 1.1 });
            let says: bool = self.teller.get();
            if !Moods::chat(&me(self), says, self.topic.get(), end) && self.rnd.next_int_below(3) == 0 { self.teller.set(!self.teller.get()); }
        }
        if self.chat() <= 0. { self.set_mate(&Ref::NULL); }
        still.clone()
    }
    /// Starts a conversation about one of Moods.KINDS topics.
    pub fn meet(&self, o: &Ref<Mob>, about: i32) {
        self.set_mate(o);
        self.set_chat(6. + self.rnd.next_double() * 8.);
        o.set_mate(&me(self));
        o.set_chat(self.chat());
        self.topic.set(o.topic.put(about));
        self.teller.set(true);
        o.teller.set(false);
        self.step.set(o.step.put(0));
        self.set_turn_t(0.);
        o.set_turn_t(0.5);
    }
    /// Greets the hero in this person's own way.
    pub fn hello(&self) {
        self.act(if self.trust() < 0. { Gesture::SHAKE } else if self.nature.get() == face::Feel::FOND { Gesture::SHY } else if self.nature.get() == face::Feel::PROUD { Gesture::NOD } else { arr![Gesture::WAVE, Gesture::GREET, Gesture::BOW][self.rnd.next_int_below(3)] });
        if self.trust() < 0. { self.feel(face::Feel::ANGRY, 2.5); } else { self.greet(0.7); }
    }
    /// Approach, circle at the edge of reach, strike, step back.
    pub fn fight(&self, dt: f64, run: f64) -> Arr<f64> {
        if let Some(it) = rt::shared::under::<_, Fiend>(self) { return it.fight_own(dt, run); }
        self.fight_own(dt, run)
    }
    /// `fight` as `Mob` does it.
    pub fn fight_own(&self, dt: f64, run: f64) -> Arr<f64> {
        let o: Ref<Actor> = self.target();
        if o.is_null() { return arr![0., 0., f64::NAN]; }
        let dx: f64 = o.m.x() - self.m.x();
        let dz: f64 = o.m.z() - self.m.z();
        let d: f64 = hypot(dx, dz) + 1e-6;
        let ux: f64 = dx / d;
        let uz: f64 = dz / d;
        let face: f64 = dx.atan2(dz);
        let r: Arr<f64> = arr![0., 0., face];
        let gap: f64 = d - o.m.w() - self.m.w();
        if self.role() == Dungeon::BOSS && !self.furious() && self.hp() < self.max() * 0.45 {
            self.set_furious(true);
            if !self.f.peek().is_null() { self.f.peek().tempo.mul(1.22); }
            self.g.hud.word(&cat!(self.name.get(), " is furious"));
            self.g.sound.at(&self.voice(false), self.m.x(), self.m.y() + self.m.h(), self.m.z(), 1., 0.6);
            for i in 0..24 {
                self.g.fx.add(Fx::SPARK, self.m.x() + self.rnd.next_gaussian() * 0.5, self.m.y() + self.rnd.next_double() * self.m.h(), self.m.z()
                    + self.rnd.next_gaussian() * 0.5, 0., 2., 0., 0.12, 0.8, 0xffff5040_u32 as i32, 5., -1., 1.);
            }
        }
        if self.conjure(&o, d, dt) { return r; }
        if self.role() == Dungeon::SORCERER {
            let sp: f64 = if d < 6. { -run * 0.7 } else if d > 13. { run * 0.8 } else { 0. };
            let st: f64 = if d < 15. { self.kind.get().walk.get() * 0.8 * self.side() as f64 } else { 0. };
            if self.rnd.next_double() < dt * 0.4 { self.side_1(-self.side()); }
            r.set(0, ux * sp + uz * st);
            r.set(1, uz * sp - ux * st);
            if d > 2.6 { return r; }
        }
        if !self.f.peek().is_null() && self.q.peek().is_null() && self.kind.get() != actor::Kind::GLOB {
            self.f.peek().ready.set(2.);
            self.f.peek().stamina.set(1000.);
        }
        let w: Arr<f64> = self.g.minds.duel(&me(self), dt, run);
        if !w.is_null() { w.clone() } else { self.duel(&r, &o, dt, run, d, ux, uz, face, gap) }
    }
    /// How far the weapon reaches.
    pub fn reach(&self) -> f64 {
        (if self.f.peek().weapon.peek().kind.get() == weapon::Kind::FISTS { 0.75 } else { self.f.peek().weapon.peek().kind.get().to.get() * 0.92
            + 0.35 }) * self.size()
    }
    /// In the middle of a blow of its own.
    pub fn busy(&self) -> bool {
        !self.f.peek().act().is_null() && (self.f.peek().playing(&s!("rake")) || self.f.peek().playing(&s!("butt")) || self.f.peek().playing(&s!("lunge"))
            || self.f.peek().playing(&s!("stamp")) || self.f.peek().playing(&s!("buffet")) || self.f.peek().playing(&s!("whip"))
            || self.f.peek().playing(&s!("roar")))
    }
    pub fn throwing(&self) { self.f.peek().play(&s!("throw"), &Mob::st().THROW, &Motion::st().UPPER, 1.); }
    pub fn throws_at(&self, o: &Ref<Actor>, d: f64, ux: f64, uz: f64) {
        let h: Arr<f64> = self.hand(0, self.model.peek().scale.get() * self.scale());
        let vy: f64 = (o.m.y() + 1. - h[1]) / (d / 15.) + 9.8 * d / 30.;
        self.g.rock(me(self).up_to::<Actor>(), h[0], h[1], h[2], ux * 15. + self.rnd.next_gaussian() * 0.5, vy, uz * 15. + self.rnd.next_gaussian() * 0.5);
    }
    /// What everybody does in a fight. mind.rs does the same: change both.
    pub fn duel(&self, r: &Arr<f64>, o: &Ref<Actor>, dt: f64, run: f64, d: f64, ux: f64, uz: f64, face: f64, gap: f64) -> Arr<f64> {
        if self.kind.get() == actor::Kind::GLOB {
            r.set(0, ux * run);
            r.set(1, uz * run);
            if gap < 0.35 && (o.m.y() - self.m.y()).abs() < 1.2 && self.cool() < 0. {
                self.set_cool(1.1);
                self.bump(o, ux, uz, 5.);
            }
            return r.clone();
        }
        if !self.q.peek().is_null() { return self.maul(r, o, run, ux, uz, face, gap); }
        let reach: f64 = self.reach();
        if self.thrower() {
            if d < 5. {
                r.set(0, -ux * run * 0.7);
                r.set(1, -uz * run * 0.7);
            } else if d > 14. {
                r.set(0, ux * run);
                r.set(1, uz * run);
            } else if self.cool() < 0. && self.sees(o, 20.) {
                self.set_cool(2.4 + self.rnd.next_double());
                self.throwing();
                self.set_throw_t(0.30);
            }
            if self.throw_t() > 0. {
                self.set_throw_t(self.throw_t() - dt);
                if self.throw_t() <= 0. { self.throws_at(o, d, ux, uz); }
            }
            return r.clone();
        }
        if !self.f.peek().attack.peek().is_null() {
            if self.f.peek().time.get() > self.f.peek().attack.peek().cancel.get() && self.combo() > 0 && gap < reach * 1.25 {
                self.set_combo(self.combo() - 1);
                self.f.peek().press(1);
            }
            return r.clone();
        }
        if self.busy() {
            r.set(0, r.put(1, 0.));
            return r.clone();
        }
        if self.cool() < 0.3 && Wild::feat(&me(self), o, gap, ux, uz) { return r.clone(); }
        if self.cool() < 0. && gap < reach {
            self.set_combo(self.rnd.next_int_below(if self.kind.get() == actor::Kind::GOLEM { 2 } else { 3 }));
            self.f.peek().press(if self.rnd.next_int_below(5) == 0 { 2 } else { 1 });
            self.set_cool((if self.kind.get() == actor::Kind::GOLEM { 1.5 } else { 1. }) + self.rnd.next_double() * 1.5 + self.combo() as f64 * 0.5);
            self.g.sound.at(&self.voice(false), self.m.x(), self.m.y() + self.m.h() * 0.8, self.m.z(), 0.8, 1.05);
            return r.clone();
        }
        if !o.f.peek().is_null() && !o.f.peek().attack.peek().is_null() && d < 3.4 && self.kind.get() == actor::Kind::BONELING
            && hpcore::exact::sin(self.age() * 1.7 + self.hx()) > 0.1 && self.mask() >> 5 & 1 != 0 {
            self.f.peek().guard.set(true);
            return r.clone();
        }
        let want: f64 = if self.cool() < 0.25 { reach * 0.7 } else { reach + 1.6 };
        let sp: f64 = if gap > want + (if self.cool() < 0.25 { 0.12 } else { 0.5 }) { if gap > 5. { run } else { run * 0.62 } } else if gap < want - 0.8 { -self.kind.get().walk.get() * 1.3 } else { 0. };
        if self.rnd.next_double() < dt * 0.5 { self.side_1(-self.side()); }
        let mut st: f64 = if gap < want + 1.6 { self.kind.get().walk.get() * 0.9 * self.side() as f64 } else { 0. };
        if self.kind.get() == actor::Kind::GOLEM { st *= 0.3; }
        r.set(0, ux * sp + uz * st);
        r.set(1, uz * sp - ux * st);
        r.clone()
    }
    /// How an animal fights: boars ram, donkeys and camels kick, bears strike with both paws, the others bite.
    pub fn maul(&self, r: &Arr<f64>, o: &Ref<Actor>, run: f64, ux: f64, uz: f64, face: f64, gap: f64) -> Arr<f64> {
        let ram: bool = self.kind.get() == actor::Kind::BOAR || self.kind.get() == actor::Kind::BARROW;
        let kick: bool = self.kind.get() == actor::Kind::DONKEY || self.kind.get() == actor::Kind::CAMEL || self.kind.get() == actor::Kind::BEAR;
        let mut reach: f64 = if ram { 1.1 } else if self.cat() { 1.4 } else { 1.3 };
        let mut at: f64 = Wild::lands(self.q.peek().kind.get());
        let tail: bool = self.q.peek().kind.get() == Wild::TAIL;
        if tail { reach += 0.7; }
        if self.q.peek().attack.get() >= 0. {
            if self.q.peek().kind.get() == Wild::SHAKE && self.hits() < 3 {
                let n: i32 = if self.q.peek().attack.get() < 0.43 { 0 } else if self.q.peek().attack.get() < 0.59 { 1 } else { 2 };
                if n > self.hits() {
                    self.set_hits(n);
                    self.set_bit(false);
                }
                at += 0.16 * n as f64;
            }
            if self.q.peek().attack.get() > at && self.q.peek().attack.get() < at + 0.12 && !self.bit() && gap < reach && (tail
                || hpcore::exact::cos(Actor::wrap(face - self.yaw())) > 0.5) {
                self.set_bit(true);
                let part: f64 = if self.q.peek().kind.get() == Wild::SHAKE { 0.5 } else if self.q.peek().kind.get() == Wild::CLAW { 0.85 } else { 1. };
                self.strikes_5(o, ux, uz, if self.q.peek().kind.get() == Wild::SHAKE { 1. } else if tail { 8. } else if self.kind.get() == actor::Kind::BARROW { 9. } else if ram { 8. } else if kick { 7. } else if self.leap() { 6.5 } else { 4. }, part);
            }
            // a wolf that stood still before it bites would lose whatever runs from it
            let mut game: Ref<Mob> = Default::default();
            let chase: bool = self.kind.get() == actor::Kind::WOLF && o.bind_to(&mut game) && game.prey() && game.flee() > 0.;
            let k: f64 = if self.q.peek().attack.get() > 0.16 && self.q.peek().attack.get() < 0.42 { run * (if self.leap() { 1.5 } else { 1.15 }) } else if chase && self.q.peek().attack.get() <= 0.16 { run } else { 0. };
            r.set(0, hpcore::exact::sin(self.yaw()) * k);
            r.set(1, hpcore::exact::cos(self.yaw()) * k);
            if self.q.peek().attack.get() > 0.5 { self.set_leap(false); }
            return r.clone();
        }
        if Wild::power(&me(self), o, gap, ux, uz) { return r.clone(); }
        if self.kind.get().proud() && gap > 3. {
            r.set(0, ux * run);
            r.set(1, uz * run);
            if self.g.dist(o) > 24. { self.set_target(&Ref::NULL); }
            return r.clone();
        }
        if self.cat() && *o == self.g.player.peek().a && self.last().is_null() && gap > 4.6 {
            // creeps closer while nobody looks, and waits when somebody does
            self.q.peek().alert.set(0.);
            if self.watched() && gap < 13. { return r.clone(); }
            let sp: f64 = if gap > 14. { run * 0.55 } else { self.kind.get().walk.get() * 1.5 };
            r.set(0, ux * sp);
            r.set(1, uz * sp);
            return r.clone();
        }
        if self.cat() && gap > 2.4 && gap < 5.2 && self.cool() < 0. && self.m.ground() {
            self.set_leap(true);
            self.set_bit(false);
            self.set_hits(0);
            self.q.peek().kind.set(if self.rnd.next_boolean() { Wild::CLAW } else { Wild::BITE });
            self.q.peek().attack.set(0.10);
            self.set_cool(2. + self.rnd.next_double() * 1.6);
            self.m.set_vy(4.2);
            self.m.set_vx(ux * run * 1.15);
            self.m.set_vz(uz * run * 1.15);
            self.m.set_ground(false);
            self.g.sound.at(&self.voice(false), self.m.x(), self.m.y() + 0.7, self.m.z(), 1., 1.);
            return r.clone();
        }
        if self.cool() < 0. && gap < reach + 0.5 {
            self.q.peek().attack.set(0.);
            self.set_bit(false);
            self.set_hits(0);
            self.q.peek().kind.set(Wild::blow(&me(self), gap));
            self.q.peek().paw.set(if self.rnd.next_boolean() { 1 } else { -1 });
            self.set_cool((if self.kind.get() == actor::Kind::BEAR { 1.1 } else { 1.5 }) + self.rnd.next_double() * 1.4);
            self.g.sound.at(&self.voice(false), self.m.x(), self.m.y() + 0.7, self.m.z(), 0.9, 1.1);
            return r.clone();
        }
        let want: f64 = if self.cool() < 0.3 { 0. } else if self.kind.get() == actor::Kind::BEAR { 1.6 } else { 3.2 };
        let sp: f64 = if gap > want + 1. { run } else if gap < want - 0.6 { -self.kind.get().walk.get() * 1.6 } else { 0. };
        let st: f64 = if self.cool() > 0.3 && gap < 6. && self.kind.get() != actor::Kind::GATOR { self.kind.get().walk.get() * 1.9 * self.side() as f64 } else { 0. };
        r.set(0, ux * sp + uz * st);
        r.set(1, uz * sp - ux * st);
        if st.abs() > 0.1 && sp <= 0. { r.set(2, f64::NAN); }
        r.clone()
    }
    /// The blow of an animal lands.
    pub fn strikes_5(&self, o: &Ref<Actor>, ux: f64, uz: f64, push: f64, part: f64) {
        self.bump_5(o, ux, uz, push, part);
        Wild::struck(&me(self), o, self.q.peek().kind.get(), ux, uz);
        if self.kind.get() == actor::Kind::LYNX && (o.f.peek().is_null() || o.f.peek().safe.get() <= 0.) { o.set_frozen(max(o.frozen(), 1.4)); }
    }
    /// Those who stalk and leap.
    pub fn cat(&self) -> bool { self.kind.get() == actor::Kind::CAT || self.kind.get() == actor::Kind::LYNX }
    /// Called out of the ground by somebody: carries nothing.
    pub fn called(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 97) }
    pub fn set_called(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 97, v) }
    /// The master of a lair.
    pub fn lord(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 98) }
    pub fn set_lord(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 98, v) }
    /// In the middle of a leap at somebody.
    pub fn leap(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 99) }
    pub fn set_leap(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 99, v) }
    /// Until its own power, and its own blows, are ready again; seconds of running faster.
    pub fn power(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 100) }
    pub fn set_power(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 100, v) }
    pub fn feat(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 101) }
    pub fn set_feat(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 101, v) }
    pub fn haste(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 102) }
    pub fn set_haste(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 102, v) }
    pub fn hits(&self) -> i32 { crate::engine::phys::body::Body::whole(self.rec.get(), 103) as i32 }
    pub fn set_hits(&self, v: i32) -> i32 {
        crate::engine::phys::body::Body::whole_3(self.rec.get(), 103, v as i64);
        v
    }
    /// The blow that has just begun hurts nobody by touch.
    pub fn spent(&self) {
        self.set_bit(true);
        self.set_hits(9);
        self.set_cool(1.2 + self.rnd.next_double() * 1.2);
    }
    pub fn bit(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 104) }
    pub fn set_bit(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 104, v) }
    pub fn combo(&self) -> i32 { crate::engine::phys::body::Body::whole(self.rec.get(), 105) as i32 }
    pub fn set_combo(&self, v: i32) -> i32 {
        crate::engine::phys::body::Body::whole_3(self.rec.get(), 105, v as i64);
        v
    }
    pub fn throw_t(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 106) }
    pub fn set_throw_t(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 106, v) }
    pub fn bump(&self, o: &Ref<Actor>, ux: f64, uz: f64, push: f64) { self.bump_5(o, ux, uz, push, 1.); }
    pub fn bump_5(&self, o: &Ref<Actor>, ux: f64, uz: f64, push: f64, part: f64) {
        if !o.reachable_from(me(self).up_to::<Actor>()) { return; }
        if !o.f.peek().is_null() && o.f.peek().safe.get() > 0. {
            self.g.dodged(o, me(self).up_to::<Actor>());
            return;
        }
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.by.set(me(self).up_to::<Actor>().clone());
        b.dx.set(ux);
        b.dz.set(uz);
        b.dy.set(0.2);
        b.push.set(push);
        b.lift.set((if push > 6. { 3 } else { 0 }) as f64);
        b.damage.set(self.kind.get().dmg.get() * self.force() * part);
        o.take(&b);
        if o.kind.get() == actor::Kind::HERO { self.g.shake(0.35); }
    }
    /// Moves by leaps. Whether it is stuck shows from one leap to the next, since it rests in between.
    pub fn hopping(&self, dt: f64, wx: f64, wz: f64, sp: f64) {
        if !self.m.ground() { return; }
        self.m.set_vx(self.m.vx() * hpcore::exact::exp(-dt * 9.));
        self.m.set_vz(self.m.vz() * hpcore::exact::exp(-dt * 9.));
        if sp <= 0.1 || self.stun() > 0. {
            self.set_hop_t(0.);
            self.set_want_hop(0.);
            self.set_leap_x(f64::NAN);
            return;
        }
        let fast: bool = !self.target().is_null() || Tame::own(me(self).up_to::<Actor>());
        self.turn_to(wx.atan2(wz), dt * 6.);
        self.set_hop_t(self.hop_t() + dt * (if fast { 2.1 } else { 1.1 }));
        self.set_want_hop(max(0., self.hop_t() - 0.45) / 0.55);
        if self.hop_t() <= 1. { return; }
        if !self.leap_x().is_nan() {
            self.set_stuck(if hypot(self.m.x() - self.leap_x(), self.m.z() - self.leap_z()) < 0.3 { self.stuck() + 0.3 } else { 0. });
            if self.stuck() > 1.6 {
                self.set_goal(f64::NAN);
                self.set_stuck(0.);
                self.side_1(-self.side());
            }
        }
        self.set_leap_x(self.m.x());
        self.set_leap_z(self.m.z());
        self.set_hop_t(0.);
        self.set_want_hop(0.);
        self.m.set_vy(if fast || self.stuck() > 0. { 6.4 } else { 4.6 });
        self.m.set_ground(false);
        let k: f64 = if fast { 1.45 } else { 1.1 };
        self.m.set_vx(wx * k);
        self.m.set_vz(wz * k);
        self.hopped();
    }
    pub fn hopped(&self) {
        if self.dist(&self.g.player.peek().a) < 24. { self.g.sound.at(&s!("hop"), self.m.x(), self.m.y(), self.m.z(), 0.5, 1.3 - self.scale() * 0.3); }
    }
    /// Where the last leap began.
    pub fn leap_x(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 107) }
    pub fn set_leap_x(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 107, v) }
    pub fn leap_z(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 108) }
    pub fn set_leap_z(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 108, v) }
    /// What they say when spoken to.
    pub fn line(&self) -> Str {
        let k: i32 = (self.npc_key() % 5) as i32 + self.g.day.get() + (self.g.clock.get() / 14.) as i32;
        let thanks: Str = self.g.quests.memory(&me(self));
        if !thanks.is_null() && floor_mod(k, 2) == 0 { return thanks; }
        if !self.town().is_null() && self.job() != Job::CHILD && floor_mod(k, 5) < 2 { return self.town().tale(k / 5 * 2 + floor_mod(k, 5)); }
        if !self.town().is_null() && self.job() != Job::CHILD && floor_mod(k, 5) == 2 {
            let s: Str = self.g.delve.rumor(&self.town(), k / 5);
            if !s.is_null() { return s; }
        }
        if !self.town().is_null() && self.job() != Job::CHILD && floor_mod(k, 5) == 4 {
            let s: Str = self.g.gossip.told(&me(self), k / 5);
            if !s.is_null() { return s; }
        }
        let night: bool = self.g.time.get() < 0.23 || self.g.time.get() > 0.80;
        if self.trust() >= 2. && floor_mod(k, 5) == 3 {
            let h: Str = self.g.player.peek().a.person.peek().name.get();
            let f: Arr<Str> = arr![cat!(h, "! Good to see you again."), cat!("I told my family about you, ", h, "."), cat!("Sit down a moment, ", h,
                ". You look tired."), cat!(h, ", for you I keep the good things under the counter."), cat!("They speak well of you here, ", h, "."),
                cat!("Careful out there, ", h, ". Come back in one piece.")];
            return f[floor_mod(k / 5 + (self.npc_key() % 6) as i32, 6)].clone();
        }
        self.job().line((self.npc_key() % 7) as i32 + self.g.day.get() * 3 + (self.g.clock.get() / 12.) as i32, night,
            &(if !self.town().is_null() { self.town().site.name.get() } else if !self.life.peek().is_null()
            && !self.life.peek().place.is_null() { self.life.peek().place.site.name.get() } else { s!("this place") }))
    }
}

