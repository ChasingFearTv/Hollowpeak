#[allow(unused_imports)]
use crate::prelude::*;

/// What people tell each other. Every town has its own talk: rumours of the day about real people who live there, the land
/// around, the ruler, the neighbours, whoever got hurt, and what the hero has done. Words in braces stand for names.
#[derive(Default)]
#[repr(C)]
pub struct Gossip {
    pub g: Fin<Ref<Game>>,
    pub rnd: Fin<Random>,
    pub said: Fin<Deque<Str>>,
    pub near: Fin<Map<i64, Arr<Str>>>,
    pub day_key: Var<i64>,
    pub today: Var<List<List<Str>>>,
}
impl rt::Obj for Gossip {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 244, name: "hp.Gossip", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.rnd, to);
        rt::cycles::see(&self.said, to);
        rt::cycles::see(&self.near, to);
        rt::cycles::see(&self.today, to);
    }
}
/// What all of `Gossip` share.
#[derive(Default)]
pub struct GossipStatics {
    /// Talk of the region, in the order of the styles: market town, stone town, timber hold, oasis, garden town, reed village, camp, elder grove.
    pub LAND: Fin<Arr<Arr<Str>>>,
    /// Talk about people: {a} and {b} live here, {j} and {k} are their trades, {t} is the town, {n} the next one. By topic: joke, gossip, bad news, business,
    /// quarrel, something sweet, plans.
    pub PEOPLE: Fin<Arr<Arr<Str>>>,
    pub RULER: Fin<Arr<Str>>,
    pub BOTH: Fin<Arr<Str>>,
    pub SCALED: Fin<Arr<Str>>,
    pub DEEP: Fin<Arr<Str>>,
    // ------------------------------------------------------------ kindness
    pub HELP: Fin<Arr<Str>>,
    pub THANKS: Fin<Arr<Str>>,
    pub GREET: Fin<Arr<Str>>,
    pub LATE: Fin<Arr<Str>>,
    pub VIGIL: Fin<Arr<Str>>,
}
static GOSSIP_STATICS: rt::shared::Statics<GossipStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Gossip {
    #[inline]
    pub fn st() -> &'static GossipStatics { GOSSIP_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static GossipStatics) {
        Fin::init(&st.LAND, arr![arr![s!("The market smelled of plums all week."), s!("Three carts went through before noon. One of them did not pay."),
            s!("Somebody let the geese into the tax office. I say thank them."), s!("The hay is in, and nobody lost a finger this year."),
            s!("They want to paint the bell red. Red!"), s!("Prices went up again. Even the turnips look proud.")],
            arr![s!("The quarry sang last night. Old stone does that before the frost."),
            s!("Another wall is leaning. We build them straight, and the hill disagrees."),
            s!("They found stairs under the cellar. Going down. Nobody has counted them yet."), s!("The mortar froze in the bucket. In the kitchen!"),
            s!("Every stone here has been somebody's doorstep before."), s!("My roof has more moss than my garden.")],
            arr![s!("The woodpile is lower than it should be by now."), s!("Bear tracks behind the smokehouse. Big ones. Polite ones, they went around the fence."), s!("The old pine came down at last. It missed three houses out of kindness."), s!("Whoever snores on the north side: the snow comes off the roofs because of you."), s!("They brewed the dark one again. Two people are still asleep."), s!("The wolves were quiet. I like it better when they complain.")], arr![s!("The well tasted of iron today. The deep water is coming up."), s!("The wind moved a whole dune. My cousin's fence is somewhere inside."), s!("A caravan came in with one camel too many. Nobody knows whose it is."), s!("The dates are sweet this year. That means a dry one is coming."), s!("Sand in the bread again. We call it seasoning."), s!("Somebody heard singing from under the sand. Everybody else heard the wind.")], arr![s!("The first blossom fell on the bridge. That is good luck, if you leave it there."), s!("The koi know who feeds them. They are ignoring me now."), s!("Somebody raked the gravel garden into the shape of a duck. The gardener is thinking about it."), s!("The tea is better when it rains. So I am told. By people who sell umbrellas."), s!("They hung new lanterns. The moths had a meeting."), s!("The poem on the gate has a new last line. Nobody will say who wrote it.")], arr![s!("The water stands a hand higher than last week."), s!("The eels are back. So are the people who tell you how big theirs was."), s!("A boat came home by itself. With fish in it. We ate them, and nobody talks about it."), s!("My floor grows mushrooms. My guests think it is on purpose."), s!("The frogs stopped all at once last night. I counted to ten before they went on."), s!("Fog until noon. I said good morning to a post.")], arr![s!("The herd wants to move. You can hear it in how they chew."), s!("Somebody's tent went over the hill in the wind, with the pot still in it."), s!("The grass is bent to the east. Riders, I say. Wind, says everybody else."), s!("The foals are up already, and faster than the children."), s!("We should not stay another winter. We say that every winter."), s!("The sky was so big last night that I went back inside.")], arr![s!("The old tree has dropped a branch. It pointed at the hall. Make of that what you like."), s!("The lights were out between the roots again. I left them some bread."), s!("Somebody carved a name into the ancient wood. By morning it had closed over it."), s!("The deer walked right through the square. They looked as if they were counting us."), s!("The moss says rain. The moss is always right."), s!("I dreamed of the tree again. So did you, did you not? Everybody did.")]]);
        Fin::init(&st.PEOPLE, arr![arr![s!("{a} fell into the trough again. Third time this month. The horse has started waiting for it."),
            s!("{a} tried to teach the hen to stay. The hen taught {a} to leave."), s!("Never ask {a} for the short version. There is none."),
            s!("{a} bowed to a scarecrow yesterday. In my opinion it was the right thing to do.")],
            arr![s!("{a} was seen at {b}'s door. With flowers. The good ones."), s!("{a} has not slept at home since the full moon, and says it is the roof."),
            s!("They say {a} has a chest under the floor, and not a word about what is in it."),
            s!("{b} told {a} something, and now {a} will not look at the well."), s!("{a} the {j} and {b} the {k}. Mark my words."),
            s!("{a} came home from {n} with new boots and no story.")], arr![s!("{a}'s back is bad again. I carry the water over in the mornings."),
            s!("{b} lost the good knife, the one from {b}'s mother. We are all looking."), s!("It is quiet at {a}'s place. Too quiet. I will knock later."),
            s!("{a} got a letter from {n}, read it twice and put it in the fire.")], arr![s!("{a} wants twice the price. {b} will pay it, too."),
            s!("If {a} the {j} gets the new tools, I want the old ones."), s!("{b} owes me two sacks, and I owe {a} three. We should all just meet."),
            s!("They need hands in {n}. Good pay, bad beds.")], arr![s!("{a} moved the fence. By a foot! In the night!"),
            s!("Do not start with {b}. I have said what I have to say about {b}."), s!("{a} says I snore. From across the street!"),
            s!("{b} the {k} promised it for yesterday. It has been yesterday for a week.")], arr![s!("I made too much. Take some home, and take some to {a}."),
            s!("{a} mended my gate and said nothing. I only saw it this morning."), s!("Sit with us tonight. {b} is bringing the big pot."),
            s!("You look tired. Go home, I will finish this for you.")], arr![s!("{a} wants to plant a tree on the square. I said I would dig."),
            s!("We should build a bench where {b} always stands."), s!("{a} and I are walking to {n} when the weather holds."),
            s!("Next feast day {b} cooks. Bring something, in case.")]]);
        Fin::init(&st.RULER, arr![s!("{r} walked through the streets alone last night. Just looking at the windows."),
            s!("{r} paid for the new roof out of the family silver. I saw the empty shelf."),
            s!("They argued until midnight up at the manor. The candles were out before the voices."), s!("{r} asked my name. And remembered it!"),
            s!("{r} wants to lower the gate toll. The guards are pretending to be sad."),
            s!("The terrace at the manor has new shrubs. The old ones heard too much.")]);
        Fin::init(&st.BOTH, arr![s!("The scaled ones pay in warm stones. I have stopped asking, my bed has never been better."),
            s!("{l} says our doors are for children. So we made the door higher."),
            s!("{l} taught my youngest to count in their tongue. Now the dog is a number."),
            s!("Under their mountain they have a waterfall inside a house. {l} told me, and {l} does not joke."),
            s!("It took a winter until {l} sat at our table. Now there is a chair for the tail.")]);
        Fin::init(&st.SCALED, arr![s!("The upstairs folk cook everything twice. Once is for the smell."),
            s!("{a} knocked before coming in. They are learning."), s!("I miss the falls. But here they have rain, and nobody even built it."),
            s!("I asked {a} why they shake hands. They did not know either."), s!("They put a roof over a warm place, and then a fire under the roof. Clever.")]);
        Fin::init(&st.DEEP, arr![s!("The water spoke lower today. It has rained up there."),
            s!("{a} counted the lamps, and there is one more than yesterday."), s!("The kiln wants feeding. It has eaten all the slow wood."),
            s!("Somebody sang down the well. I sang back. Now we wait."), s!("{b} brought a leaf from above. It is dying very beautifully."),
            s!("The rock moved a finger's width this year. It is in no hurry, and neither are we."),
            s!("{a} traded three beads for a hat. Nobody has the heart to say it."),
            s!("The young ones want to see snow. I told them: it is stone that gave up.")]);
        Fin::init(&st.HELP, arr![s!("Hold still, {a}. This will sting."), s!("Who did this to you, {a}? No, tell me later. Sit."),
            s!("I have you, {a}. Breathe."), s!("You are bleeding on your good shirt, {a}. Come here.")]);
        Fin::init(&st.THANKS, arr![s!("I owe you one."), s!("Better. Much better. Thank you, {a}."), s!("What would I do without you, {a}?"),
            s!("Do not tell the others I made that noise.")]);
        Fin::init(&st.GREET, arr![s!("Morning, {a}."), s!("{a}! How is the back?"), s!("Good to see you, {a}."), s!("Come by later, {a}."),
            s!("{a}. You forgot your hat again.")]);
        Fin::init(&st.LATE, arr![s!("Get home safe, {a}."), s!("Evening, {a}."), s!("Sleep well, {a}.")]);
        Fin::init(&st.VIGIL, arr![s!("We are all thinking of you, {a}."), s!("I left bread on the step, {a}. Eat something."),
            s!("Get well, {a}. It is too quiet without you.")]);
    }
    pub fn new(g: &Ref<Game>) -> Ref<Gossip> {
        let it = Ref::<Gossip>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.rnd, Random::fresh());
        Fin::init(&self.said, Deque::new());
        Fin::init(&self.near, Map::new());
        self.day_key.set(-1);
        self.today.set(List::new());
        Fin::init(&self.g, g.clone());
    }
    // ------------------------------------------------------------ choosing the words
    /// A rumour for this conversation, or null to use one of the lines that have been recorded.
    pub fn tell(&self, m: &Ref<Mob>, o: &Ref<Mob>, topic: i32) -> Str {
        if m.life.peek().is_null() { return Str::NULL; }
        if m.life.peek().town.is_null() && m.life.peek().place.is_null() { return Str::NULL; }
        if self.rnd.next_int_below(10) < 3 { return Str::NULL; }
        let l: List<Str> = List::new();
        let t: Ref<Town> = m.life.peek().town.clone();
        if topic == 5 { l.add_all(&self.day(m).get(5)); } else {
            if !t.is_null() && topic < 3 && self.rnd.next_int_below(10) < 4 { self.news(&t, &l); }
            if l.is_empty() {
                l.add_all(&self.day(m).get(topic));
                if topic == 1 || topic == 6 || topic == 2 { l.add_all(&self.day(m).get(7)); }
                if topic == 0 || topic == 1 { l.add_all(&self.day(m).get(8)); }
            }
        }
        l.remove_if(|s: &Str| self.said.contains(s) || s.contains(&m.name.get()) || !o.is_null() && s.contains(&o.name.get()));
        if l.is_empty() { return Str::NULL; }
        let s: Str = l.get(self.rnd.next_int_below(l.size()));
        self.said.add(s.clone());
        if self.said.size() > 14 { self.said.poll(); }
        s
    }
    /// What this person tells the hero about the town; the same words for the same k all day long.
    pub fn told(&self, m: &Ref<Mob>, k: i32) -> Str {
        let t: Ref<Town> = m.town();
        if t.is_null() { return Str::NULL; }
        let l: List<Str> = List::new();
        self.news(&t, &l);
        let n: i32 = l.size();
        for i in arr![1, 2, 7, 8, 0].iter() { l.add_all(&self.day(m).get(i)); }
        l.remove_if(|s: &Str| s.contains(&m.name.get()));
        if l.is_empty() { return Str::NULL; }
        if floor_mod(k, 2) == 0 && n > 0 && n <= l.size() { l.get(floor_mod(k / 2, n)) } else { l.get(floor_mod(k * 7 + (m.npc_key() % 97) as i32, l.size())) }
    }
    /// What has really happened: who was hurt, what the hero did, what the ruler and the lizard folk are up to.
    pub fn news(&self, t: &Ref<Town>, l: &List<Str>) {
        let h: Str = if self.g.player.peek().a.person.peek().is_null() { s!("the stranger") } else { self.g.player.peek().a.person.peek().name.get() };
        for n in self.g.missing(t).iter() {
            let s: Str = t.name_2(&n, 0);
            l.add(cat!("They carried ", s, " to the healer more dead than alive. I am bringing soup tonight."));
            l.add(cat!("I set a place for ", s, " anyway. By tomorrow it will be needed."));
            l.add(cat!("If ", s, " does not pull through, I will not forgive whoever did it."));
        }
        let r: i32 = self.g.renown(&t.site);
        if r >= 12 {
            l.add(cat!("The children play ", h, " now. Nobody wants to be the monster."));
            l.add(cat!("They want to name the new bridge after ", h, ". We do not have a new bridge yet."));
        } else if r >= 4 {
            l.add(cat!("That ", h, " is all right. Put the good cup out."));
            l.add(cat!(h, " helped without being asked. I had almost forgotten that people do that."));
        } else if r <= Game::OUTLAW { l.add(cat!("If you see ", h, ", close the shutters and call the guards.")); } else if r < 0 { l.add(cat!("Keep an eye on ", h, ". I heard things. Bad ones.")); }
        if r >= 0 && self.g.player.peek().growth.level.get() >= 10 {
            l.add(cat!("Level ", self.g.player.peek().growth.level.get(), ", they say. ", h, ", I mean. I am still working on my stairs."));
        }
        if self.g.day.get() > 0 && self.g.done.contains(&s!("robbed")) { l.add(cat!("There are quick fingers on the road. Ask ", h, ".")); }
        let d: Str = self.g.delve.word(t, self.rnd.next_int_below(3));
        if !d.is_null() { l.add(d.clone()); }
        if self.g.time.get() > 0.72 { l.add(s!("Bar the door tonight. I do not like how the dogs are looking at the gate.")); }
    }
    /// The rumours of this place today, sorted: 0 to 6 by topic, 7 about the land and the ruler, 8 about living together.
    pub fn day(&self, m: &Ref<Mob>) -> List<List<Str>> {
        let t: Ref<Town> = m.life.peek().town.clone();
        let p: Ref<Place> = m.life.peek().place.clone();
        let key: i64 = (if !t.is_null() { Settle::key(t.site.x.get(), t.site.z.get()) } else { Settle::key(p.site.x.get(), p.site.z.get()) ^ 77 }) * 1000003
            + self.g.day.get() as i64;
        let scaled: bool = m.lizard() >= 0;
        if key * 2 + (if scaled { 1 } else { 0 }) as i64 == self.day_key.get() { return self.today.get(); }
        let q: Random = Random::new(key * 0x9e3779b97f4a7c15_u64 as i64);
        q.next_int();
        let l: List<List<Str>> = List::new();
        for i in 0..9 { l.add(List::new()); }
        let who: List<Arr<Str>> = self.people(m, false);
        let lizards: List<Arr<Str>> = self.people(m, true);
        if who.is_empty() { return l; }
        for i in 0..7 {
            for s in Gossip::some(&Gossip::st().PEOPLE[i], 3, &q).iter() { l.at(i).add(self.fill(&s, &t, &who, &lizards, &q)); }
        }
        if !p.is_null() {
            for s in Gossip::some(&Gossip::st().DEEP, 5, &q).iter() { l.at(7).add(self.fill(&s, &t, &who, &lizards, &q)); }
        } else {
            let k: i32 = List::of([Houses::st().VALE.clone(), Houses::st().HILL.clone(), Houses::st().PINE.clone(), Houses::st().DESERT.clone(),
                Houses::st().BLOSSOM.clone(), Houses::st().FEN.clone(), Houses::st().STEPPE.clone(), Houses::st().GROVE.clone()]).index_of(&t.site.style.get());
            for s in Gossip::some(&Gossip::st().LAND[max(0, k)], 3, &q).iter() { l.at(7).add(s.clone()); }
            if !t.ruler().is_empty() {
                for s in Gossip::some(&Gossip::st().RULER, 2, &q).iter() { l.at(7).add(self.fill(&s, &t, &who, &lizards, &q)); }
            }
            if scaled {
                for s in Gossip::some(&Gossip::st().SCALED, 3, &q).iter() { l.at(8).add(self.fill(&s, &t, &who, &lizards, &q)); }
            } else if !lizards.is_empty() {
                for s in Gossip::some(&Gossip::st().BOTH, 2, &q).iter() { l.at(8).add(self.fill(&s, &t, &who, &lizards, &q)); }
            }
        }
        self.day_key.set(key * 2 + (if scaled { 1 } else { 0 }) as i64);
        self.today.put(l.clone())
    }
    pub fn some(all: &Arr<Str>, n: i32, q: &Random) -> List<Str> {
        let l: List<Str> = List::copy_all(&List::of_arr(all));
        l.shuffle(q);
        l.sub_list(0, min(n, l.size()))
    }
    /// Names and trades of those who live in the same place.
    pub fn people(&self, m: &Ref<Mob>, scaled: bool) -> List<Arr<Str>> {
        let l: List<Arr<Str>> = List::new();
        let t: Ref<Town> = m.life.peek().town.clone();
        if !t.is_null() {
            for n in t.folk().iter() {
                let j: Job = Job::of(n[7]);
                if j != Job::RULER && j != Job::CHILD && (!scaled || n[8] >> 20 > 0) { l.add(arr![t.name_2(&n, 0), j.title.to_lower_case()]); }
            }
            return l;
        }
        for o in self.g.mobs.look() {
            if !o.life.peek().is_null() && o.life.peek().place == m.life.peek().place && (!scaled || o.lizard() >= 0) { l.add(arr![o.name.get(),
                o.job().title.to_lower_case()]); }
        }
        l
    }
    pub fn fill(&self, s: &Str, t: &Ref<Town>, who: &List<Arr<Str>>, lizards: &List<Arr<Str>>, q: &Random) -> Str {
        let mut s = s.clone();
        let a: Arr<Str> = who.get(q.next_int_below(who.size()));
        let mut b: Arr<Str> = who.get(q.next_int_below(who.size()));
        {
            let mut i: i32 = 0;
            while i < 9 && b[0].equals(&a[0].clone()) {
                b = who.get(q.next_int_below(who.size()));
                i += 1;
            }
        }
        s = s.replace(&s!("{a}"), &a[0].clone()).replace(&s!("{b}"), &b[0].clone()).replace(&s!("{j}"), &a[1].clone()).replace(&s!("{k}"), &b[1].clone());
        if !lizards.is_empty() { s = s.replace(&s!("{l}"), &lizards.get(q.next_int_below(lizards.size()))[0].clone()); }
        if !t.is_null() {
            let n: Arr<Str> = self.towns(t);
            s = s.replace(&s!("{t}"), &t.site.name.get()).replace(&s!("{r}"), &t.ruler()).replace(&s!("{n}"),
                &(if n.len() == 0 { s!("the next town") } else { n[q.next_int_below(n.len())].clone() }));
        }
        s.clone()
    }
    /// The towns next to this one. They are looked up in the background, since the land out there has to be measured first.
    pub fn towns(&self, t: &Ref<Town>) -> Arr<Str> {
        let k: i64 = Settle::key(t.site.x.get(), t.site.z.get());
        let n: Arr<Str> = self.near.get(&k);
        if !n.is_null() { return n; }
        self.near.put_quiet(k, Arr::<Str>::new(0));
        let w: Ref<World> = self.g.world.get();
        let gx: i32 = floor_div(t.site.x.get(), w.main.spacing());
        let gz: i32 = floor_div(t.site.z.get(), w.main.spacing());
        w.jobs.submit(40, &{
            let w = w.clone();
            let t = t.clone();
            let this = me(self);
            fun!(move || {
                let l: List<Str> = List::new();
                for i in -1..=1 {
                    for j in -1..=1 {
                        if i != 0 || j != 0 {
                            let s: Ref<town::Site> = w.gen_().site(gx + i, gz + j);
                            if !s.is_null() && !s.name.peek().equals(&t.site.name.get()) { l.add(s.name.get()); }
                        }
                    }
                }
                this.g.later.add({
                    let w = w.clone();
                    let l = l.clone();
                    let this = this.clone();
                    fun!(move || {
                        if this.g.world.get() == w {
                            this.near.put_quiet(k, l.to_arr());
                            this.day_key.set(-1);
                        }
                    })
                });
            })
        });
        self.near.get(&k)
    }
    pub fn clear(&self) {
        self.near.clear();
        self.said.clear();
        self.day_key.set(-1);
        self.today.set(List::new());
    }
    pub fn help(&self, to: &Ref<Mob>) -> Str {
        Gossip::st().HELP[self.rnd.next_int_below(Gossip::st().HELP.len())].clone().replace(&s!("{a}"), &Gossip::first(to.name.peek()))
    }
    pub fn thanks(&self, to: &Ref<Mob>) -> Str {
        Gossip::st().THANKS[self.rnd.next_int_below(Gossip::st().THANKS.len())].clone().replace(&s!("{a}"), &Gossip::first(to.name.peek()))
    }
    pub fn greet(&self, to: &Ref<Mob>) -> Str {
        if to.job() == Job::RULER { return cat!("Good day, ", to.name.get(), "."); }
        let l: Arr<Str> = if self.g.time.get() > 0.68 { Gossip::st().LATE.clone() } else if self.g.time.get() < 0.45 { Gossip::st().GREET.clone() } else { Gossip::st().GREET.copy_of_range(1, Gossip::st().GREET.len()) };
        l[self.rnd.next_int_below(l.len())].clone().replace(&s!("{a}"), &Gossip::first(to.name.peek()))
    }
    pub fn vigil(&self, name: &Str) -> Str {
        Gossip::st().VIGIL[self.rnd.next_int_below(Gossip::st().VIGIL.len())].clone().replace(&s!("{a}"), &Gossip::first(name))
    }
    pub fn first(s: &Str) -> Str {
        let i: i32 = s.index_of_str(&s!(" the "));
        if i > 0 { s.substring_to(0, i) } else { s.clone() }
    }
}

