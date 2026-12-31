#[allow(unused_imports)]
use crate::prelude::*;

/// What the world has to say when the hero dies: a title and a joke about whatever did it. Never the same one twice in a row, and everything that kills has
/// its own.
pub struct Epitaph;
/// What all of `Epitaph` share.
#[derive(Default)]
pub struct EpitaphStatics {
    /// Every entry is "Title|line". {n} is the name of who did it.
    pub ALL: Fin<Map<Str, Arr<Str>>>,
    pub SAID: Fin<Deque<Str>>,
}
static EPITAPH_STATICS: rt::shared::Statics<EpitaphStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Epitaph {
    #[inline]
    pub fn st() -> &'static EpitaphStatics { EPITAPH_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static EpitaphStatics) {
        Fin::init(&st.ALL, Map::new());
        {
            // ---------------------------------------------------------------- the world itself
            Epitaph::of(&s!("FALL"), &arr![s!("Gravity works|You tested it, just to be sure."), s!("Splat|The ground says hello."),
                s!("Free fall|The fall was free. The landing was not."), s!("Missed a step|Several dozen of them, actually."),
                s!("Down to earth|You always were."), s!("Flight denied|You are missing one important thing: wings."),
                s!("The ground broke your fall|And also everything else."), s!("Nice view, though|Until about halfway."),
                s!("A leap of faith|Faith did not leap back."), s!("Terminal velocity|Heavy emphasis on terminal."), s!("You had one jump|And you took it.")]);
            Epitaph::of(&s!("DROWN"), &arr![s!("Sleeping with the fishes|They say you snore."),
                s!("Out of breath|You should have come up with something. Yourself, for example."), s!("In too deep|That is what everybody told you."),
                s!("Glub|Glub glub. Glub."), s!("Water you doing?|Sinking, mostly."), s!("Dead in the water|Quite literally, for once."),
                s!("Not a fish|Now you know for certain."), s!("You forgot to breathe|It happens to the best of us, but only once."),
                s!("Sea you later|The tide sends its regards.")]);
            Epitaph::of(&s!("FIRE"), &arr![s!("Well done|Medium rare would have been enough."), s!("You are fired|Effective immediately."),
                s!("Toast|Butter not included."), s!("Hot stuff|Everybody said so. Now it is true."), s!("Burnt out|You really should have taken a break."),
                s!("A blazing success|For the fire."), s!("Stop, drop and... oh|You forgot the rolling."), s!("Ash happens|Mostly to you.")]);
            Epitaph::of(&s!("LAVA"), &arr![s!("The floor was lava|You lost the game."), s!("Warm bath|A little too warm, perhaps."),
                s!("Molten moment|It melted your heart. And the rest."), s!("Not orange juice|An easy mistake to make."),
                s!("Hot tub|Zero stars. Would not soak again."), s!("Magma cum laude|You graduated from living."),
                s!("You went with the flow|The flow was a thousand degrees.")]);
            Epitaph::of(&s!("POISON"), &arr![s!("Bad taste|In food, or in friends."), s!("Pick your poison|You picked this one."),
                s!("Green around the gills|And everywhere else."), s!("Toxic relationship|You should have left earlier."),
                s!("Something you ate?|No. Something that ate at you."), s!("Intoxicating|To the last drop.")]);
            Epitaph::of(&s!("BLEED"), &arr![s!("It was only a scratch|There were a lot of them."), s!("Bloody mess|Somebody has to mop that up."),
                s!("You leaked|Quite a lot, in fact."), s!("Drained|It has been a long day."), s!("Type O no|Wrong time to donate.")]);
            Epitaph::of(&s!("SPIKES"), &arr![s!("Good point|Several good points, really."), s!("To the point|The dungeon does not waste words."),
                s!("You got the point|All of them."), s!("Spiked|And not the drink."), s!("Holier than thou|You are full of holes now."),
                s!("Mind the floor|It minded you.")]);
            Epitaph::of(&s!("ICE"), &arr![s!("Chill|You did. Permanently."), s!("Cold case|Nobody will ever solve it."),
                s!("Freeze!|You did as you were told."), s!("Ice to meet you|The feeling is not mutual."), s!("Stone cold|Do not take it personally."),
                s!("Snow way|Yes way.")]);
            Epitaph::of(&s!("MAGIC"), &arr![s!("Spellbound|And then just bound for the grave."), s!("Abracadaver|The oldest trick in the book."),
                s!("Hex marks the spot|You were standing on it."), s!("Magic trick|You disappeared. Applause!"), s!("Wand-erful|Not for you, of course.")]);
            Epitaph::of(&s!("SHOT"), &arr![s!("Shot down|Just like your last three ideas."), s!("You caught it|With your face."),
                s!("Bullseye|You were the bull. And the eye."), s!("Special delivery|Straight to the heart."), s!("Incoming!|It came in.")]);
            Epitaph::of(&s!("ANY"), &arr![s!("Oops|That was not the plan."), s!("You died doing what you loved|Making questionable decisions."),
                s!("Rest in pieces|Please collect them on your way back."), s!("Well, that happened|Let us never speak of it."),
                s!("Skill issue|The pesoGems are fine, thank you for asking."), s!("Tactical nap|Very tactical. Very long."),
                s!("Not dead, only resting|Under a stone. Forever. For now."), s!("Gravely mistaken|Emphasis on the grave."),
                s!("Plot twist|The hero dies. Then gets up again."), s!("To be continued|After a short lie-down."),
                s!("You had a good run|You should have kept running."), s!("Ghosted|By yourself."), s!("Dying to try again?|You already did the first half."),
                s!("Tombstone acquired|It suits you."), s!("This will be a funny story|Give it a few years."),
                s!("Bed misses you|You are about to see it again.")]);
            // ---------------------------------------------------------------- people
            Epitaph::of(&s!("PEOPLE"), &arr![s!("Death by {n}|There were more polite ways to say goodbye."),
                s!("Robbed of your life|And probably of your lunch."), s!("{n} won that argument|You had no more points. Only holes."),
                s!("People skills|{n} has them. You need practice."), s!("Civil unrest|You are resting. {n} was not civil."),
                s!("Highway to heaven|{n} pointed out the way."), s!("A close shave|{n} did not stop at the beard.")]);
            Epitaph::of(&s!("GUARD"), &arr![s!("Law and order|You were out of order. {n} was the law."), s!("Justice is served|Cold, with a side of sword."),
                s!("Caught off guard|By a guard."), s!("Resisting a rest|You lost. Rest now."), s!("You have the right to remain silent|Very silent.")]);
            Epitaph::of(&s!("LIZARD"), &arr![s!("Cold-blooded|{n} would like to call it self-defence."), s!("A tale of a tail|It hit you from the left."),
                s!("Scaled down|From hero to floor."), s!("See you later|Alligators are cousins, twice removed."),
                s!("Leaping lizards|{n} leapt. You did not."), s!("Reptile dysfunction|Yours. {n} is doing fine."), s!("Heads or tails|It was tails."),
                s!("Tail spin|You were the one spinning."), s!("A venomous review|One star, one bite."), s!("Fangs for nothing|{n} meant it, though."),
                s!("Beaded to it|{n} was quicker."), s!("You had one job|Trade nicely.")]);
            // ---------------------------------------------------------------- animals
            Epitaph::of(&s!("SHEEP"), &arr![s!("Baaad luck|Beaten by a sheep. We will tell nobody."), s!("Ewe lost|Shear humiliation."),
                s!("Wool you look at that|Knocked out by a pullover.")]);
            Epitaph::of(&s!("BOAR"), &arr![s!("Boar-ed to death|You could have left at any time."), s!("Hogged the spotlight|The boar, not you."),
                s!("This little piggy|Went wee wee wee, all over you."), s!("A tusk too far|You could have shared the mushrooms.")]);
            Epitaph::of(&s!("DEER"), &arr![s!("Oh deer|Oh dear, oh deer."), s!("Doe not try that again|It was stag-gering."),
                s!("Buck stops here|So did you.")]);
            Epitaph::of(&s!("HEN"), &arr![s!("Pecking order|You are at the bottom of it."), s!("Fowl play|The hen is not talking."),
                s!("Why did the chicken cross the road?|To get you.")]);
            Epitaph::of(&s!("WOLF"), &arr![s!("Howl did that happen?|It started with a growl."),
                s!("Fast food|You were neither fast enough nor the one eating."), s!("Pack lunch|There was plenty for everyone."),
                s!("Who is a good boy?|Not this one."), s!("Cried wolf|Nobody came."), s!("Fur-midable|The wolf, we mean.")]);
            Epitaph::of(&s!("COW"), &arr![s!("Udderly defeated|There is no bull in that sentence."), s!("Moo-ved on|To a better place."),
                s!("The steaks were high|You were one of them.")]);
            Epitaph::of(&s!("PIG"), &arr![s!("Bacon revenge|It has been a long time coming."), s!("Hamslaughter|The jury is out. The pig is, too."),
                s!("Pig-headed|One of you had to give in.")]);
            Epitaph::of(&s!("RABBIT"), &arr![s!("Bunny business|That is no ordinary rabbit!"), s!("Hare today|Gone tomorrow. Gone today, too."),
                s!("Some bunny got you|And it was fluffy.")]);
            Epitaph::of(&s!("GATOR"), &arr![s!("See you later|You know who."), s!("In a while|You know the rest."), s!("Snap decision|It decided on you."),
                s!("Gator-aid|It did not help."), s!("Make it snappy|It did."), s!("Swamped|You had a lot on your plate. Then you were on one.")]);
            Epitaph::of(&s!("DONKEY"), &arr![s!("Kick the bucket|The donkey missed the bucket."), s!("Made an ass of yourself|With professional help."),
                s!("Hee-haw|It is laughing about you.")]);
            Epitaph::of(&s!("HORSE"), &arr![s!("Neigh|It said no."), s!("Hoof done it?|The horse. It was the horse."),
                s!("Get off your high horse|It helped you with that.")]);
            Epitaph::of(&s!("CAMEL"), &arr![s!("The last straw|It broke your back instead."), s!("Over the hump|You will not get over this one."),
                s!("One hump or two?|It gave you two.")]);
            Epitaph::of(&s!("BEAR"), &arr![s!("Unbearable|Un-bear-ably true."), s!("Bear hug|It only wanted to cuddle."),
                s!("Grin and bear it|It is grinning."), s!("The bear necessities|You were one of them."), s!("Paws for thought|Large ones."),
                s!("Exit, pursued by a bear|You did not make the exit.")]);
            Epitaph::of(&s!("CAT"), &arr![s!("Cat got your tongue|And your arm. And your boots."),
                s!("Curiosity|It was supposed to work the other way round."), s!("Claws and effect|Mostly effect."), s!("Purr-fectly executed|You, that is."),
                s!("Here, kitty|That was your first mistake.")]);
            // ---------------------------------------------------------------- monsters
            Epitaph::of(&s!("GLOB"), &arr![s!("Jelly of your legs|It has none, so it took yours."), s!("Slimed|It will never wash out."),
                s!("A sticky end|There is no other way to put it."), s!("Goo-dbye|It wobbles sadly."), s!("Death by dessert|It was not even flavoured.")]);
            Epitaph::of(&s!("GRUK"), &arr![s!("Gruk smash|Gruk smash good."), s!("Gruk-some|Truly."), s!("Beaten by a Gruk|They will sing about it. Badly."),
                s!("Outsmarted|By something that eats soap."), s!("Club night|You were not on the list. The club was for you.")]);
            Epitaph::of(&s!("BONELING"), &arr![s!("Bone to pick|It picked yours."), s!("Humerus|It thought so, anyway."),
                s!("No body beats you|This one had no body, and it did."), s!("Rattled|To the bone."), s!("Bad to the bone|And there is nothing else to it."),
                s!("Skull issue|Yours was in the way."), s!("Tibia honest|You could have dodged that.")]);
            Epitaph::of(&s!("GOLEM"), &arr![s!("Rock bottom|You hit it. Then it hit you."), s!("Between a rock|And a rock."),
                s!("Taken for granite|Never again."), s!("Stone cold|It has a heart, but that is a drop."), s!("Rock beats hero|Paper would have won."),
                s!("Hard feelings|The hardest."), s!("Boulder than you|By about two tons.")]);
            Epitaph::of(&s!("OGRE"), &arr![s!("Ogre and out|That is the end of the message."), s!("It is all ogre now|Please go home."),
                s!("Ogre-achiever|You should not have set the bar so high."), s!("Like an onion|It made you cry."), s!("Clubbed|Not the dancing kind."),
                s!("Ogre-whelmed|There was a lot of it.")]);
            Epitaph::of(&s!("TROLL"), &arr![s!("You got trolled|Do not feed them."), s!("Do not feed the troll|Especially not yourself."),
                s!("Bridge over troubled hero|You did not pay the troll."), s!("Trolling|It was only joking. It says."), s!("It grows back|You do not.")]);
            Epitaph::of(&s!("BULL"), &arr![s!("That is a load of bull|About nine hundred kilos."), s!("Horns of a dilemma|Left or right? You got both."),
                s!("Bullied|By a professional."), s!("Took the bull by the horns|Wrong end."), s!("Lost in the maze|Found by its owner."),
                s!("No bull|All right, a little bull.")]);
            Epitaph::of(&s!("MIMIC"), &arr![s!("Chest pain|Very bad chest pain."), s!("Loot box|You were the prize."),
                s!("Treasure bites back|You were warned by every story ever told."), s!("Unboxing gone wrong|Please like and subscribe."),
                s!("It takes one to loot one|The chest looted you."), s!("Greed is good|For the chest."), s!("Did you check the hinges?|No, you did not."),
                s!("Think inside the box|You have plenty of time for that now.")]);
            Epitaph::of(&s!("WEAVER"), &arr![s!("World wide web|You got stuck in it."), s!("Hanging by a thread|Not any more."),
                s!("Itsy bitsy|It was neither."), s!("Wrapped up|Like a present, for later."), s!("Eight legs, no mercy|And eight eyes that saw it all."),
                s!("Web of lies|You lie in it."), s!("Spun out|In fine silk, at least.")]);
            Epitaph::of(&s!("SKITTER"), &arr![s!("Bugged|It is a feature."), s!("You bug me|It replied, in its own way."),
                s!("Skittered to death|It tickled at first."), s!("Ant-iclimax|Such a small thing."), s!("What is bugging you?|Oh. That.")]);
            Epitaph::of(&s!("QUEEN"), &arr![s!("Off with your head|Her majesty was not amused."), s!("Royal flush|You were flushed."),
                s!("To bee|Or not to bee. Not to bee, as it turns out."), s!("The buzz kill|She is the buzz. Guess the rest."),
                s!("Un-bee-lievable|You curtsied too late."), s!("Long live the queen|Unlike you."), s!("Hive been better|Clearly.")]);
            Epitaph::of(&s!("WRAITH"), &arr![s!("Boo|That was all it took."), s!("Dead tired|It knows the feeling."),
                s!("Ghosted|It left you on read. And on the floor."), s!("A chilling encounter|It went right through you."),
                s!("That is the spirit|No, really. That was the spirit."), s!("Sheet happens|It wears one.")]);
            Epitaph::of(&s!("GARGOYLE"), &arr![s!("Stone faced|It did not even blink."), s!("Taken for granite|It was only pretending to be a statue."),
                s!("Gar-gone|You, not it."), s!("It moved|You were right all along."), s!("Roof top service|It dropped in on you.")]);
            Epitaph::of(&s!("DRAGON"), &arr![s!("Dragon your feet|You should have run."), s!("Extra crispy|Just how it likes them."),
                s!("Meddle not with dragons|You are crunchy, and good with ketchup."), s!("Tale's end|You reached the tail's end first."),
                s!("It was a hoard fight|All right, a hard one."), s!("Fire breathing|You forgot the second half: running."),
                s!("Scale of one to ten|That was an eleven."), s!("Slain|Is it not supposed to be the other way round?")]);
            Epitaph::of(&s!("HOUND"), &arr![s!("Crypt-ic|The message was: woof."), s!("Bad dog|Very bad dog."), s!("Fetch|It brought you to the graveyard."),
                s!("Its bark was fine|The bite was worse."), s!("Gone to the dogs|One dog, but still."), s!("Buried like a bone|It will come back for you.")]);
            Epitaph::of(&s!("LYNX"), &arr![s!("The missing lynx|You found it."), s!("Cool cat|About twenty below."),
                s!("Rime and punishment|You did the time."), s!("Frost bite|Exactly that."),
                s!("Snow leopard cannot change its spots|But it can change your plans.")]);
            Epitaph::of(&s!("BARROW"), &arr![s!("Barrowed time|It has run out."), s!("Snouted out|It smelled you from three hills away."),
                s!("Bigger boar|Bigger problem."), s!("Pig deal|A very pig deal."), s!("Hog wild|It lives up to it.")]);
            Epitaph::of(&s!("COLOSSUS"), &arr![s!("Rooted out|You were the weed."), s!("Barking up the wrong tree|It barked back."),
                s!("Timber!|Usually the tree falls."), s!("Wood you believe it?|Beaten by a forest."),
                s!("Tree-mendous|You should have asked it about its rings."), s!("Branching out|Straight through you.")]);
            Epitaph::of(&s!("TOLLKEEPER"), &arr![s!("Pay the toll|You paid in full."), s!("No change given|It keeps the rest."),
                s!("For whom the bell tolls|Guess."), s!("Exact fare only|One life, please."), s!("Expensive bridge|It cost you an arm and a leg.")]);
            Epitaph::of(&s!("LICH"), &arr![s!("Lich, please|It did not say please."), s!("Which lich?|That lich."), s!("Undying love|For killing you."),
                s!("Older and wiser|It has had nine hundred years to practise."), s!("Phylactery sold separately|You should have looked for it."),
                s!("Dead man talking|He never stops, and now you listen.")]);
            Epitaph::of(&s!("HAG"), &arr![s!("Witch way?|The wrong way."), s!("Hag-gard|You look it."), s!("In a stew|Quite soon, if you do not hurry."),
                s!("Double, double|You are the toil and trouble."), s!("Bubble trouble|The cauldron is warming up."),
                s!("A curse on both your boots|And everything above them.")]);
            Epitaph::of(&s!("SEXTON"), &arr![s!("Dig it?|He already did. It is your size."), s!("One foot in the grave|He took care of the other one."),
                s!("Grave news|You are the news."), s!("Six feet under|He measured twice."), s!("Dead line|He never misses one."),
                s!("Undertaken|By an undertaker.")]);
            Epitaph::of(&s!("GUTTER"), &arr![s!("Mind in the gutter|The rest of you is there, too."), s!("Gutted|By a gutterkin. It is what they do."),
                s!("Little rascals|There are always more of them."), s!("Down the drain|That is where they live."),
                s!("Short temper|About one metre twelve.")]);
            Epitaph::of(&s!("WAX"), &arr![s!("Waxed|Not the way you hoped."), s!("Snuffed out|Like a candle in the wind."),
                s!("Not the brightest candle|Not you, either."), s!("Wick-ed|It is very proud of that one."),
                s!("Burning at both ends|You ran out of candle."), s!("Lights out|Good night.")]);
            Epitaph::of(&s!("WIDOW"), &arr![s!("Black widow, iron taste|She has been alone since the last hero."), s!("Till death do us part|That was quick."),
                s!("Iron maiden|She was married once."), s!("Another one for the web|She collects."), s!("Heavy metal|Eight legs of it.")]);
            Epitaph::of(&s!("SALT"), &arr![s!("Assalted|With a deadly weapon."), s!("Worth your salt|About eighteen pesoGems."),
                s!("Salty?|You are allowed to be."), s!("Rub it in|It did."), s!("Taken with a pinch of salt|A very large pinch."),
                s!("Davy Jones says hi|There is a locker with your name on it.")]);
            Epitaph::of(&s!("TOAD"), &arr![s!("Croaked|You, not the toad."), s!("Toad you so|Nobody listens."),
                s!("Un-frog-ettable|It will remember your taste."), s!("Warts and all|You kissed the wrong one."), s!("Tongue-tied|And then swallowed."),
                s!("Hopping mad|You should not have stepped on it.")]);
            Epitaph::of(&s!("BASILISK"), &arr![s!("If looks could kill|Oh, they can."), s!("Petrified|In every sense."),
                s!("Do not make eye contact|You made eye contact."), s!("Stare down|You blinked."), s!("Glass half empty|Now it is all empty."),
                s!("Look at that|You should not have.")]);
            Epitaph::of(&s!("DRAKE"), &arr![s!("Rings a bell|It should. It hit you with one."), s!("Saved by the bell?|Not this time."),
                s!("Ding dong|The hero is gone."), s!("Belfry blues|There were more than bats up there."), s!("Dead ringer|You look just like one.")]);
            Epitaph::of(&s!("MANTICORE"), &arr![s!("Sting in the tail|And a lion at the front."), s!("Which end bites?|All of them."),
                s!("To the core|The manti-core."), s!("Lion in wait|It was."), s!("Mane event|You were only the opening act."),
                s!("Tail as old as time|It had a stinger on it.")]);
            Epitaph::of(&s!("HYDRA"), &arr![s!("Two heads are better|Three are unfair."), s!("Head over heels|Over head, over head."),
                s!("Heads up|Too late."), s!("It came to a head|And then to another one."), s!("Heads, you lose|Tails, you also lose."),
                s!("They all agreed|For the first time in years.")]);
            Epitaph::of(&s!("MOON"), &arr![s!("Moonstruck|It struck you."), s!("Like a moth|You were the flame. It put you out."),
                s!("Eclipsed|Just like that."), s!("Over the moon|Under the grass."), s!("Good night, moon|Good night, hero."),
                s!("Moth-eaten|From the inside, too.")]);
            Epitaph::of(&s!("PAL"), &arr![s!("Death by cuteness|You did not stand a chance."), s!("Cuddled to death|There are worse ways."),
                s!("It only wanted to play|You lost.")]);
        }
        Fin::init(&st.SAID, Deque::new());
    }
    pub fn of(k: &Str, l: &Arr<Str>) { Epitaph::st().ALL.put_quiet(k.clone(), l.clone()); }
    /// How many there are.
    pub fn count() -> i32 {
        let mut n: i32 = 0;
        for l in Epitaph::st().ALL.values().iter() { n += l.len(); }
        n
    }
    pub fn knows(k: actor::Kind) -> bool {
        k == actor::Kind::HERO || k == actor::Kind::FOLK || Epitaph::st().ALL.contains_key(&k.name())
    }
    /// Something fitting for this death.
    pub fn about(b: &Ref<actor::Blow>, r: &Random) -> Ref<Page> {
        let l: List<Str> = List::new();
        let mut n: Str = s!("Somebody");
        if !b.is_null() {
            if !b.why.peek().is_null() { Epitaph::add(&l, &b.why.get(), 1); }
            let o: Ref<Actor> = b.by.get();
            if !o.is_null() {
                n = Epitaph::called(&o);
                if o.kind.get() == actor::Kind::FOLK {
                    let mut m: Ref<Mob> = Default::default();
                    Epitaph::add(&l, &(if o.bind_to(&mut m) && m.lizard() >= 0 { s!("LIZARD") } else { s!("PEOPLE") }), 2);
                    let mut m: Ref<Mob> = Default::default();
                    if o.bind_to(&mut m) && m.job() == Job::GUARD { Epitaph::add(&l, &s!("GUARD"), 3); }
                } else if o.kind.get() != actor::Kind::HERO { Epitaph::add(&l, &o.kind.get().name(), 3); }
                if b.gem.get() == 2 { Epitaph::add(&l, &s!("FIRE"), 1); } else if b.gem.get() == 3 { Epitaph::add(&l, &s!("ICE"),
                    1); } else if b.bullet.get() { Epitaph::add(&l, &s!("SHOT"), 1); } else if b.magic.get() { Epitaph::add(&l, &s!("MAGIC"), 1); }
            }
        }
        if l.is_empty() || r.next_int_below(9) == 0 { Epitaph::add(&l, &s!("ANY"), 1); }
        l.remove_if(|s: &Str| Epitaph::st().SAID.contains(s) && l.size() > 1);
        if l.is_empty() { Epitaph::add(&l, &s!("ANY"), 1); }
        let s: Str = l.get(r.next_int_below(l.size()));
        Epitaph::st().SAID.add_last(s.clone());
        if Epitaph::st().SAID.size() > 40 { Epitaph::st().SAID.pop(); }
        let p: Arr<Str> = s.replace(&s!("{n}"), &n).split_most(&s!("\\|"), 2);
        Page::new(&cat!(upper(p[0].clone().char_at(0)), p[0].clone().substring(1)), &p[1].clone())
    }
    pub fn add(l: &List<Str>, k: &Str, times: i32) {
        let a: Arr<Str> = Epitaph::st().ALL.get(k);
        if !a.is_null() {
            for i in 0..times { l.add_all(&List::of_arr(&a)); }
        }
    }
    /// Who it was, in words for the smallest line.
    pub fn by(b: &Ref<actor::Blow>) -> Str {
        if b.is_null() { return Str::NULL; }
        if !b.by.peek().is_null() && b.by.peek().kind.get() != actor::Kind::HERO { return cat!("Defeated by ", Epitaph::called(&b.by.get())); }
        if b.why.peek().is_null() { Str::NULL } else {
            match b.why.get().as_str() {
                "FALL" => { s!("Fell from a high place") }
                "DROWN" => { s!("Drowned") }
                "FIRE" => { s!("Burned") }
                "LAVA" => { s!("Fell into lava") }
                "POISON" => { s!("Poisoned") }
                "BLEED" => { s!("Bled out") }
                "SPIKES" => { s!("Stepped on spikes") }
                _ => { Str::NULL }
            }
        }
    }
    pub fn called(o: &Ref<Actor>) -> Str {
        let mut m: Ref<Mob> = Default::default();
        if o.bind_to(&mut m) && !m.name.peek().is_null() && !m.name.get().is_blank() { return m.name.get(); }
        if o.kind.get() == actor::Kind::FOLK { return s!("a stranger"); }
        let mut m: Ref<Mob> = Default::default();
        if o.bind_to(&mut m) && !m.kin.peek().is_null() { return Epitaph::article(&m.kin.get().name); }
        let f: Arr<Str> = Facts::beast(o.kind.get());
        Epitaph::article(&(if f.is_null() { o.kind.get().model.clone() } else { f[0].clone() }))
    }
    pub fn article(s: &Str) -> Str {
        cat!(if s!("AEIOU").index_of(upper(s.char_at(0)) as i32) >= 0 { s!("an ") } else { s!("a ") }, s)
    }
}

/// What is written: the big words, and the small ones below.
#[derive(Default)]
#[repr(C)]
pub struct Page {
    pub title: Str,
    pub line: Str,
}
impl rt::Obj for Page {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 211, name: "hp.Epitaph$Page", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> { Some(rt::Key::same(&self.title, &o.title) && rt::Key::same(&self.line, &o.line)) }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.title)), rt::Key::hash(&self.line)))
    }
}
#[allow(dead_code)]
impl Page {
    pub fn new(title: &Str, line: &Str) -> Ref<Page> { Ref::new(Page { title: title.clone(), line: line.clone() }) }
}

