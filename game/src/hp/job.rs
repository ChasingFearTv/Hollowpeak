#[allow(unused_imports)]
use crate::prelude::*;

/// What people do for a living. The job decides the building they work in, the sign over its door, their clothes and tool,
/// how they move at work, what they say, and what they sell and buy (see Shop).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Job(pub i16);
#[derive(Default)]
pub struct JobData {
    /// Emblem on the sign, -1 for none; kind of trade: 0 found everywhere, 1 useful, 2 decorative, 3 no trade, 4 the lizard folk's own; pesoGems they carry.
    pub title: Fin<Str>,
    pub sign: Fin<i32>,
    pub kind: Fin<i32>,
    pub wealth: Fin<i32>,
    pub hat: Fin<Str>,
    pub tool: Fin<items::Type>,
    pub craft: Fin<Gesture>,
    pub lines: Fin<Arr<Str>>,
}
rt::kinds!(Job, JobData, JobStatics, "hp.Job", ["ELDER", "GUARD", "SCRIBE", "SMITH", "FARMER", "ENCHANTER", "INNKEEPER", "MERCHANT", "BAKER", "MILLER",
    "TAILOR", "CARPENTER", "MASON", "HERBALIST", "HUNTER", "GUNSMITH", "JEWELLER", "FISHER", "MINER", "FLORIST", "PAINTER", "POTTER", "BARD", "BEEKEEPER",
    "STARGAZER", "CANDLEMAKER", "DOLLMAKER", "CHILD", "VILLAGER", "HEWER", "TENDER", "KEEPER", "KILNER", "ECHO", "RULER"]);
/// What all of `Job` share.
#[derive(Default)]
pub struct JobStatics { pub all: rt::shared::Kinds<Job, JobData>, }
static JOB_STATICS: rt::shared::Statics<JobStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Job {
    // the main hall
    pub const ELDER: Job = Job(0);
    pub const GUARD: Job = Job(1);
    pub const SCRIBE: Job = Job(2);
    // the backbone of every village
    pub const SMITH: Job = Job(3);
    pub const FARMER: Job = Job(4);
    pub const ENCHANTER: Job = Job(5);
    pub const INNKEEPER: Job = Job(6);
    pub const MERCHANT: Job = Job(7);
    // useful trades
    pub const BAKER: Job = Job(8);
    pub const MILLER: Job = Job(9);
    pub const TAILOR: Job = Job(10);
    pub const CARPENTER: Job = Job(11);
    pub const MASON: Job = Job(12);
    pub const HERBALIST: Job = Job(13);
    pub const HUNTER: Job = Job(14);
    pub const GUNSMITH: Job = Job(15);
    pub const JEWELLER: Job = Job(16);
    pub const FISHER: Job = Job(17);
    pub const MINER: Job = Job(18);
    // the beautiful trades
    pub const FLORIST: Job = Job(19);
    pub const PAINTER: Job = Job(20);
    pub const POTTER: Job = Job(21);
    pub const BARD: Job = Job(22);
    pub const BEEKEEPER: Job = Job(23);
    pub const STARGAZER: Job = Job(24);
    pub const CANDLEMAKER: Job = Job(25);
    pub const DOLLMAKER: Job = Job(26);
    // people without a trade
    pub const CHILD: Job = Job(27);
    pub const VILLAGER: Job = Job(28);
    // the lizard folk of Deepwell and their five trades, see Lizard. New trades go to the end: worlds remember people by their number
    pub const HEWER: Job = Job(29);
    pub const TENDER: Job = Job(30);
    pub const KEEPER: Job = Job(31);
    pub const KILNER: Job = Job(32);
    pub const ECHO: Job = Job(33);
    /// The ruler of a big town, who lives in a manor of their own.
    pub const RULER: Job = Job(34);
    #[inline]
    pub fn st() -> &'static JobStatics { JOB_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static JobStatics) {
        st.all.make(35, Job);
        Job::ELDER.construct(&s!("Elder"), -1, 0, 260, &s!("circlet"), items::Type::NULL, Gesture::READ,
            &arr![s!("Every road in %s ends at my table, sooner or later."), s!("Keep the peace here and %s keeps a bed for you."),
            s!("I was born in the house by the well. I mean to die there too, but not today.")]);
        Job::GUARD.construct(&s!("Guard"), -1, 0, 30, &s!(""), items::Type::SPEAR, Gesture::NOD, &arr![s!("Eyes open, blade dry. That's the whole job."),
            s!("The %s sleeps because we don't."), s!("Saw lights on the ridge last night. Bones, most likely.")]);
        Job::SCRIBE.construct(&s!("Scribe"), -1, 0, 90, &s!("cap"), items::Type::NULL, Gesture::READ, &arr![s!("Write it down or it never happened."),
            s!("The roll of %s goes back nine generations."), s!("Maps, paper, ink. Mind your fingers.")]);
        Job::SMITH.construct(&s!("Smith"), 0, 0, 170, &s!("bandana"), items::Type::MACE, Gesture::HAMMER, &arr![s!("Copper bends, iron holds, diamond bites."),
            s!("Bring me metal and I'll make it worth your while."), s!("Hear that ring? That's a good blade being born.")]);
        Job::FARMER.construct(&s!("Farmer"), 15, 0, 60, &s!("straw"), items::Type::SCYTHE, Gesture::HOE, &arr![s!("The soil of %s is kind this season."),
            s!("Rain on Monday, pumpkins by the moon."), s!("The scarecrow does half the work and none of the talking.")]);
        Job::ENCHANTER.construct(&s!("Enchanter"), 2, 0, 220, &s!("wizard"), items::Type::STAFF, Gesture::READ,
            &arr![s!("Don't touch the crystal. It touches back."), s!("Magic is only patience with better light."),
            s!("Every rune is a question. The blade is the answer.")]);
        Job::INNKEEPER.construct(&s!("Innkeeper"), 10, 0, 130, &s!(""), items::Type::NULL, Gesture::STIR, &arr![s!("Sit down before you fall down, wanderer."),
            s!("The stew is hot and the gossip is hotter."), s!("Best beds in %s. Only beds, too.")]);
        Job::MERCHANT.construct(&s!("Merchant"), 15, 0, 420, &s!("turban"), items::Type::NULL, Gesture::POINT,
            &arr![s!("From the far coast to your hands. Look closely!"), s!("I sell what I find, and I find strange things."),
            s!("Today's treasure won't be here tomorrow.")]);
        Job::BAKER.construct(&s!("Baker"), 1, 1, 80, &s!("chef"), items::Type::NULL, Gesture::KNEAD, &arr![s!("Smell that? Up before the birds for that."),
            s!("Eat something. You look like a boneling."), s!("Bread first, then heroics.")]);
        Job::MILLER.construct(&s!("Miller"), 15, 1, 70, &s!("bandana"), items::Type::NULL, Gesture::STIR,
            &arr![s!("The wind works, I only sweep up after it."), s!("Wool, thatch, wings. What will it be?"),
            s!("Jump from the peak with my glider. You'll thank me.")]);
        Job::TAILOR.construct(&s!("Tailor"), 3, 1, 130, &s!(""), items::Type::NULL, Gesture::WEAVE, &arr![s!("That collar. No. Let me help you."),
            s!("Silk remembers, wool forgives."), s!("Everyone in %s wears my stitches.")]);
        Job::CARPENTER.construct(&s!("Carpenter"), 15, 1, 90, &s!("cap"), items::Type::AXE, Gesture::HAMMER, &arr![s!("Measure twice, curse once."),
            s!("A good chair outlives a bad king."), s!("That beam up there? Mine.")]);
        Job::MASON.construct(&s!("Mason"), 15, 1, 100, &s!("bandana"), items::Type::HAMMER, Gesture::HAMMER, &arr![s!("A good roof makes a good home."),
            s!("Stone is honest. It tells you where it wants to break."), s!("Press [build] and raise a wall. See how easy it is?")]);
        Job::HERBALIST.construct(&s!("Herbalist"), 6, 1, 90, &s!("hood"), items::Type::NULL, Gesture::STIR, &arr![s!("Glowcaps grow where water sleeps."),
            s!("A tonic a day keeps the grave away."), s!("Moonbloom at midnight, never at noon.")]);
        Job::HUNTER.construct(&s!("Hunter"), 15, 1, 80, &s!("hood"), items::Type::SPEAR, Gesture::INSPECT, &arr![s!("Wolves hunt in packs. So should you."),
            s!("Aim for the head. Works on nearly everything."), s!("The deer know me by name by now.")]);
        Job::GUNSMITH.construct(&s!("Gunsmith"), 15, 1, 160, &s!("goggles"), items::Type::PISTOL, Gesture::HAMMER,
            &arr![s!("Loud, isn't it? That's the point."), s!("Keep your powder dry and your ears covered."), s!("A clean barrel never lies.")]);
        Job::JEWELLER.construct(&s!("Jeweller"), 15, 1, 300, &s!("goggles"), items::Type::NULL, Gesture::INSPECT,
            &arr![s!("Hold it to the light. There. You see?"), s!("Purple gems buy houses. Golden ones buy silence."),
            s!("I cut the stone in the elder's ring.")]);
        Job::FISHER.construct(&s!("Fisher"), 12, 1, 60, &s!("straw"), items::Type::NULL, Gesture::KNEAD, &arr![s!("The big one is still down there."),
            s!("Rivers give, if you sit still long enough."), s!("Smell? What smell?")]);
        Job::MINER.construct(&s!("Miner"), 15, 1, 110, &s!("goggles"), items::Type::PICK, Gesture::HAMMER,
            &arr![s!("Green gems up high, purple ones where it's dark."), s!("If the rock hums, run."), s!("Down there it's always the same time.")]);
        Job::FLORIST.construct(&s!("Florist"), 13, 2, 60, &s!("flowers"), items::Type::NULL, Gesture::WEAVE,
            &arr![s!("Blue for sorrow, red for courage, yellow for breakfast."), s!("Every window in %s should have a flower."),
            s!("Talk to them. They grow better. People too.")]);
        Job::PAINTER.construct(&s!("Painter"), 4, 2, 80, &s!("beret"), items::Type::NULL, Gesture::PAINT,
            &arr![s!("Don't move. No, really, the light is perfect."), s!("I have painted that mountain forty times. It keeps winning."),
            s!("Blue is the most expensive way to be sad.")]);
        Job::POTTER.construct(&s!("Potter"), 5, 2, 70, &s!("bandana"), items::Type::NULL, Gesture::SHAPE, &arr![s!("Clay has a memory. Be gentle."),
            s!("Turn, press, breathe. Turn, press, breathe."), s!("The crooked ones are my favourites.")]);
        Job::BARD.construct(&s!("Bard"), 7, 2, 50, &s!("feather"), items::Type::NULL, Gesture::PLAY, &arr![s!("Do something heroic, I'm out of verses."),
            s!("This one is about %s. It's short."), s!("They laughed in the last town. Mostly at the right time.")]);
        Job::BEEKEEPER.construct(&s!("Beekeeper"), 8, 2, 60, &s!("veil"), items::Type::NULL, Gesture::INSPECT, &arr![s!("Move slowly. They hate drama."),
            s!("Forty thousand daughters and not one writes."), s!("Honey never spoils. I do.")]);
        Job::STARGAZER.construct(&s!("Stargazer"), 9, 2, 90, &s!("wizard"), items::Type::NULL, Gesture::INSPECT,
            &arr![s!("One of them fell last week. Did you hear it?"), s!("The sky over %s is older than the word for it."),
            s!("Come back at night. The day is dull.")]);
        Job::CANDLEMAKER.construct(&s!("Candlemaker"), 11, 2, 60, &s!("cap"), items::Type::NULL, Gesture::STIR,
            &arr![s!("One for the table, one for the dead."), s!("Beeswax, never tallow. We have standards."),
            s!("The dark is only a room without me in it.")]);
        Job::DOLLMAKER.construct(&s!("Dollmaker"), 14, 2, 80, &s!("flowers"), items::Type::NULL, Gesture::PAINT,
            &arr![s!("Each one gets a name before it gets a face."), s!("Fired twice, painted three times, loved forever."),
            s!("This one looks like you. I made it before you came.")]);
        Job::CHILD.construct(&s!("Child"), -1, 3, 1, &s!(""), items::Type::NULL, Gesture::GIGGLE, &arr![s!("Are you a real hero? Prove it!"), s!("You're it!"),
            s!("I found a frog. It's a secret. The frog, I mean.")]);
        Job::VILLAGER.construct(&s!("Villager"), -1, 3, 12, &s!(""), items::Type::NULL, Gesture::WAVE, &arr![s!("Lovely day in %s, isn't it?"),
            s!("My cousin moved to the coast. Never writes."), s!("Have you seen a hen? Brown. Answers to nothing.")]);
        Job::HEWER.construct(&s!("Basalt Mason"), -1, 4, 190, &s!(""), items::Type::HAMMER, Gesture::HAMMER,
            &arr![s!("Your houses argue with the hill. Ours asked it first."), s!("Black stone keeps the warmth. Pale stone keeps the count."),
            s!("Strike once, listen twice. The rock tells you the rest.")]);
        Job::TENDER.construct(&s!("Glowcap Tender"), -1, 4, 110, &s!(""), items::Type::NULL, Gesture::STIR,
            &arr![s!("The small ones light the way. The big ones light the mood."), s!("You carry fire in your hand? How tiring. Ours grows."),
            s!("Never pick the blue one that hums. It is counting.")]);
        Job::KEEPER.construct(&s!("Cistern Keeper"), -1, 4, 150, &s!(""), items::Type::SPEAR, Gesture::INSPECT,
            &arr![s!("All of %s drinks from one bowl. So we do not spit."), s!("The water was here first. We only gave it a shape."),
            s!("You smell of rain. Tell me what it is like.")]);
        Job::KILNER.construct(&s!("Ember Potter"), -1, 4, 140, &s!(""), items::Type::NULL, Gesture::SHAPE,
            &arr![s!("A pot is a promise that something will be kept."), s!("Sit by the kiln. Cold blood, warm company."),
            s!("If it cracks, it was not finished talking.")]);
        Job::ECHO.construct(&s!("Echo Elder"), -1, 4, 260, &s!(""), items::Type::STAFF, Gesture::READ,
            &arr![s!("I remember it for all of us. That is why I walk slowly."), s!("Sing down the well, and %s answers. It takes a week."),
            s!("Your kind writes things down. Ours says them until the stone knows them.")]);
        Job::RULER.construct(&s!("Ruler"), -1, 0, 640, &s!("circlet"), items::Type::NULL, Gesture::READ,
            &arr![s!("They think I decide things. Mostly I listen, and then I sign."),
            s!("%s was here before me and will be here after me. I only hold the door."), s!("A fine house is a cold house until somebody knocks. Come in."),
            s!("I know every name in %s. That is the whole secret.")]);
    }
    pub fn construct(self, t: &Str, s: i32, k: i32, w: i32, h: &Str, tl: items::Type, g: Gesture, l: &Arr<Str>) {
        Fin::init(&self.title, t.clone());
        Fin::init(&self.sign, s);
        Fin::init(&self.kind, k);
        Fin::init(&self.wealth, w);
        Fin::init(&self.hat, h.clone());
        Fin::init(&self.tool, tl);
        Fin::init(&self.craft, g);
        Fin::init(&self.lines, l.clone());
    }
    /// Which kind of lizard does this, 0 to 4, or -1 for the trades of humans.
    pub fn scaly(self) -> i32 { if self.kind.get() == 4 { self.ordinal() - Job::HEWER.ordinal() } else { -1 } }
    pub fn trades(self) -> bool { self.kind.get() != 3 && self != Job::GUARD && self != Job::ELDER && self != Job::RULER }
    pub fn of(i: i32) -> Job {
        let v: Arr<Job> = Job::values();
        if i < 0 || i >= v.len() { Job::VILLAGER } else { v[i] }
    }
    pub fn of_2(kind: i32, r: &Random) -> List<Job> {
        let l: List<Job> = List::new();
        for j in Job::values().iter() {
            if j.kind.get() == kind { l.add(j); }
        }
        l.shuffle(r);
        l
    }
    /// Something this person says; place is the name of the village.
    pub fn line(self, n: i32, night: bool, place: &Str) -> Str {
        let dark: Arr<Str> = arr![s!("Late to be walking about, wanderer."), s!("The bones walk at night. Keep your lamp lit."),
            s!("Mind the dark. I'm off to bed.")];
        let s: Str = if night && self.kind.get() < 4 && self != Job::GUARD && self != Job::STARGAZER { dark[floor_mod(n,
            3)].clone() } else { self.lines[floor_mod(n, self.lines.len())].clone() };
        s.replace(&s!("%s"), place)
    }
    /// Colours of the working clothes: cloth and trim. The people of the hall wear the colours of their state.
    pub fn cloth(self, r: &Random, a: i32, b: i32) -> Arr<i32> {
        let own: Arr<Arr<i32>> = match self {
            Job::ELDER | Job::GUARD | Job::SCRIBE | Job::RULER => { arr![arr![a, b]] }
            Job::SMITH | Job::GUNSMITH | Job::MINER => { arr![arr![0x4a4038, 0x8a5a34], arr![0x5a4a44, 0xa8603a], arr![0x3f4650, 0x9a7044]] }
            Job::FARMER | Job::MILLER => { arr![arr![0x7a8f4a, 0xe8d090], arr![0x9a7a3a, 0xf0e0b8], arr![0x5f7f9a, 0xe0c070]] }
            Job::ENCHANTER | Job::STARGAZER => { arr![arr![0x4a2f7e, 0xe8c050], arr![0x23407e, 0xbfd8ff], arr![0x2c5f66, 0xf0d080]] }
            Job::BAKER => { arr![arr![0xf2ead8, 0xc8593a], arr![0xf0e4cc, 0x5f8f9a]] }
            Job::HERBALIST | Job::HUNTER => { arr![arr![0x3f6a44, 0xc8a860], arr![0x5a6a3a, 0x8a5a34]] }
            Job::MERCHANT | Job::JEWELLER => { arr![arr![0x8a2440, 0xf0c050], arr![0x1f6a70, 0xf0c050], arr![0x5a2a6e, 0xf0d890]] }
            Job::FLORIST | Job::DOLLMAKER => { arr![arr![0xe08aa4, 0xfff0e0], arr![0x9ac07a, 0xf8c8d8], arr![0xf0b880, 0xfff4e0]] }
            Job::PAINTER | Job::POTTER => { arr![arr![0x3f5f8a, 0xf0e0c0], arr![0xa8603a, 0xf0d8b0], arr![0x6a8f8a, 0xf0a860]] }
            Job::BARD => { arr![arr![0xc83a3a, 0xf0c850], arr![0x2f7a4a, 0xf0c850]] }
            Job::HEWER | Job::TENDER | Job::KEEPER | Job::KILNER | Job::ECHO => { arr![arr![0xffffff, 0xffffff]] }
            Job::BEEKEEPER | Job::CANDLEMAKER => { arr![arr![0xe8c870, 0x7a5a30], arr![0xf0e6d0, 0xd8a040]] }
            _ => {
                arr![arr![0x4a7a5a, 0xd8b060], arr![0x8a4a3a, 0xe8d8b8], arr![0x3f5f8a, 0xd8b060], arr![0x9a7a3a, 0xa84a38], arr![0x6a4a7a, 0xe8d8b8],
                    arr![0x4a7f86, 0xd8b060], arr![0xa8603a, 0xe8d8b8]]
            }
        };
        own[r.next_int_below(own.len())].clone()
    }
}

