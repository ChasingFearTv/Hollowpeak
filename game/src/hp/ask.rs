#[allow(unused_imports)]
use crate::prelude::*;

/// What people ask of the hero, and why. Written per job: somebody needs something for a reason, says thank you in their own way,
/// and still talks about it later. In the texts {town}, {other}, {lair}, {way} and {name} stand for the next village, the place that
/// troubles the town, the way there, and somebody the person knows. Saved by name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Ask(pub i16);
#[derive(Default)]
pub struct AskData {
    pub job: Fin<Job>,
    pub kind: Fin<Kind>,
    /// Item to bring or kind of foe.
    pub what: Fin<i32>,
    pub n: Fin<i32>,
    pub title: Fin<Str>,
    pub text: Fin<Str>,
    pub thanks: Fin<Str>,
    pub later: Fin<Str>,
}
rt::kinds!(Ask, AskData, AskStatics, "hp.Ask", ["COLD_FORGE", "OLD_BLADE", "LAMP_OIL", "SLIME_SHAFT", "KEYSTONE", "ROOF_LEAK", "EMPTY_BOARD", "STRANGE_GUEST",
    "LAMBS", "BLIGHT", "DOUGH", "HONEYCAKE", "WINGS", "NETS", "PIGS", "PELTS", "FEVER", "MIDNIGHT", "DIM_CRYSTAL", "TOO_MANY_BONES", "OLD_PAGES", "ROLL",
    "COMET", "RED_DYE", "GUNPOWDER", "RING", "BLUE", "LAST_VERSE", "URN", "BEES", "CANDLES", "GRAVES", "DOLL_HAIR", "BARTER", "THE_TROUBLE", "COUNCIL",
    "NIGHT_WATCH", "BAD_NIGHT", "FROG", "PRESENT", "COUSIN", "HEN"]);
/// What all of `Ask` share.
#[derive(Default)]
pub struct AskStatics {
    pub ALL: Fin<Arr<Ask>>,
    pub all: rt::shared::Kinds<Ask, AskData>,
}
static ASK_STATICS: rt::shared::Statics<AskStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Ask {
    // smiths, miners and builders
    pub const COLD_FORGE: Ask = Ask(0);
    pub const OLD_BLADE: Ask = Ask(1);
    pub const LAMP_OIL: Ask = Ask(2);
    pub const SLIME_SHAFT: Ask = Ask(3);
    pub const KEYSTONE: Ask = Ask(4);
    pub const ROOF_LEAK: Ask = Ask(5);
    // food and land
    pub const EMPTY_BOARD: Ask = Ask(6);
    pub const STRANGE_GUEST: Ask = Ask(7);
    pub const LAMBS: Ask = Ask(8);
    pub const BLIGHT: Ask = Ask(9);
    pub const DOUGH: Ask = Ask(10);
    pub const HONEYCAKE: Ask = Ask(11);
    pub const WINGS: Ask = Ask(12);
    pub const NETS: Ask = Ask(13);
    pub const PIGS: Ask = Ask(14);
    pub const PELTS: Ask = Ask(15);
    // magic, medicine, paper
    pub const FEVER: Ask = Ask(16);
    pub const MIDNIGHT: Ask = Ask(17);
    pub const DIM_CRYSTAL: Ask = Ask(18);
    pub const TOO_MANY_BONES: Ask = Ask(19);
    pub const OLD_PAGES: Ask = Ask(20);
    pub const ROLL: Ask = Ask(21);
    pub const COMET: Ask = Ask(22);
    // craft and beauty
    pub const RED_DYE: Ask = Ask(23);
    pub const GUNPOWDER: Ask = Ask(24);
    pub const RING: Ask = Ask(25);
    pub const BLUE: Ask = Ask(26);
    pub const LAST_VERSE: Ask = Ask(27);
    pub const URN: Ask = Ask(28);
    pub const BEES: Ask = Ask(29);
    pub const CANDLES: Ask = Ask(30);
    pub const GRAVES: Ask = Ask(31);
    pub const DOLL_HAIR: Ask = Ask(32);
    pub const BARTER: Ask = Ask(33);
    // the hall
    pub const THE_TROUBLE: Ask = Ask(34);
    pub const COUNCIL: Ask = Ask(35);
    pub const NIGHT_WATCH: Ask = Ask(36);
    pub const BAD_NIGHT: Ask = Ask(37);
    // people without a trade
    pub const FROG: Ask = Ask(38);
    pub const PRESENT: Ask = Ask(39);
    pub const COUSIN: Ask = Ask(40);
    pub const HEN: Ask = Ask(41);
    #[inline]
    pub fn st() -> &'static AskStatics { ASK_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static AskStatics) {
        st.all.make(42, Ask);
        Ask::COLD_FORGE.construct(Job::SMITH, Kind::BRING, Items::IRON_BAR, 4, &s!("A Cold Forge"),
            &s!("The cart from the mine never came. I have a fire, I have an order for hinges, and I have nothing to hit. Four iron bars would save my week."),
            &s!("Listen to that ring. That is {town} getting its doors back."), &s!("The hinges you paid for in sweat are on every second door here."));
        Ask::OLD_BLADE.construct_8(Job::SMITH, Kind::HUNT, actor::Kind::BONELING, 4, &s!("Good Steel, Bad Hands"),
            &s!("My grandfather's blades are out there in dead hands. I know his mark. Put four of those bones to rest and let the steel be quiet."),
            &s!("He would have stood up for you. I will do it for him."), &s!("I sleep better, knowing whose hands those blades are not in."));
        Ask::LAMP_OIL.construct(Job::MINER, Kind::BRING, Items::COALS, 12, &s!("Lights Out Below"),
            &s!("We work with our hands on each other's shoulders because there is no light. Twelve lumps of coal and we can see who we are talking to."),
            &s!("Turns out {name} has been working next to me the whole time. Who knew."),
            &s!("Lamps are still burning down there. We say your name when we light them."));
        Ask::SLIME_SHAFT.construct_8(Job::MINER, Kind::HUNT, actor::Kind::GLOB, 5, &s!("Something Wet in the Shaft"),
            &s!("They came up through the new shaft, green and wobbling, and they ate my lunch and my lunchbox. Five of them at least. Clear them out before they find the ladders."), &s!("I bought a new lunchbox. I scratched your name on it."), &s!("Not a drop of slime since you were here."));
        Ask::KEYSTONE.construct(Job::MASON, Kind::BRING, Blocks::MARBLE, 8, &s!("The Last Stones"),
            &s!("There is a gap over the door of the hall where the arch should close. Two winters now. Eight pieces of marble, white ones, and I can finally stop looking up when I walk under it."), &s!("I pressed my palm into the last one. Yours would fit beside it."), &s!("The arch stands. I look up again, but for pleasure."));
        Ask::ROOF_LEAK.construct(Job::CARPENTER, Kind::BRING, Blocks::LOG_PINE, 10, &s!("Rain in the Cradle"),
            &s!("{name}'s roof leaks right over the cradle. I have the tools and the nails, but the good pine is a long way out and my back is a short way in. Ten logs?"), &s!("Dry as a biscuit. The little one slept through a thunderstorm."), &s!("That roof will outlive all of us. Good pine."));
        Ask::EMPTY_BOARD.construct(Job::INNKEEPER, Kind::BRING, Items::ROAST, 5, &s!("Guests and No Supper"),
            &s!("Eleven guests tonight and the hunter came back with a story instead of a deer. Five pieces of roast meat, and I can keep my good name."),
            &s!("They licked the plates. I hardly had to wash them."), &s!("Those guests came back, you know. They asked if you cook."));
        Ask::STRANGE_GUEST.construct(Job::INNKEEPER, Kind::CARRY, 0, 1, &s!("The Forgotten Letter"),
            &s!("A guest left without her letter. It is sealed, it is addressed to the elder of {other}, and she ran out as if it burned. Would you carry it? I have an inn to keep."), &s!("A letter from her? After all this time. Sit down, please. This is worth more than you know."), &s!("The elder of {other} sent word. The letter arrived. I still do not know what was in it, and it is killing me."));
        Ask::LAMBS.construct_8(Job::FARMER, Kind::HUNT, actor::Kind::WOLF, 3, &s!("Nine Lambs, Then Six"),
            &s!("I had nine lambs on Monday. I do not hate the wolves, they are hungry, but so are my children. Three less of them near {town} and the rest will learn to stay in the hills."), &s!("Six lambs, still six. I counted twice this morning, just for the joy of it."), &s!("Lambs are sheep now. One of them is named after you. It bites."));
        Ask::BLIGHT.construct(Job::FARMER, Kind::BRING, Items::BONES, 8, &s!("Tired Soil"),
            &s!("The far field gives nothing any more. My mother always ground bones into it, and it always came back. Eight will do. I will not ask where from."), &s!("Give it a month. There will be green where you are standing."), &s!("The far field is up to my knees. Come and take a pumpkin."));
        Ask::DOUGH.construct(Job::BAKER, Kind::BRING, Props::WHEAT, 12, &s!("Bread for the Feast"),
            &s!("It is {name}'s wedding in two days and the mill is empty. Twelve sheaves of wheat, before the bride's mother hears about it."),
            &s!("They danced until the bread ran out, and the bread ran out late."), &s!("They are expecting a child now. I like to think the bread helped."));
        Ask::HONEYCAKE.construct(Job::BAKER, Kind::BRING, Items::HONEY, 3, &s!("A Cake for Someone Who Is Leaving"),
            &s!("My son goes to sea on the next boat. He pretends he does not care about the cake. Three jars of honey and I will watch him pretend a little less."), &s!("He ate it standing up, with his back to me. Then he hugged me for a long time."), &s!("A letter came. He says the food on the boat is terrible. I read it every night."));
        Ask::WINGS.construct(Job::MILLER, Kind::BRING, Blocks::WOOL, 8, &s!("Torn Sails"),
            &s!("The storm went through my sails like a fist. Without cloth there is no wind, without wind there is no flour. Eight bales of wool, any colour. I am past being proud."), &s!("Look at her go. Like a big, slow bird."), &s!("She turns so well now that the birds complain."));
        Ask::NETS.construct(Job::FISHER, Kind::BRING, Items::FIBER, 10, &s!("The Big One Got Away With My Net"),
            &s!("It was as long as a door, I swear it, and it took the net with it. Ten handfuls of plant fibre and I can knot a new one. Then he and I will talk again."), &s!("Tomorrow at dawn. Him or me."), &s!("I had him on the line last week. We looked at each other. I let him go."));
        Ask::PIGS.construct_8(Job::HUNTER, Kind::HUNT, actor::Kind::BOAR, 3, &s!("Tuskers in the Barley"),
            &s!("Three old tuskers have decided that the barley belongs to them. They put {name} up a tree for a whole afternoon. My knee is bad, so it is your turn."), &s!("{name} came down from the tree and says thank you."), &s!("Barley beer this year will be excellent. Thanks to you there was barley."));
        Ask::PELTS.construct(Job::HUNTER, Kind::BRING, Items::HIDE, 6, &s!("Before the Cold"),
            &s!("Six hides. There are six people in this village without a winter coat, and I know their names. That is how I count."),
            &s!("Six coats. I sewed the last button by candlelight."), &s!("It was a cold one, this year. Nobody froze."));
        Ask::FEVER.construct(Job::HERBALIST, Kind::BRING, Blocks::GLOWCAP, 4, &s!("A Fever Going Round"),
            &s!("It started with the children at the well. I know what helps, but it only grows where it is dark, and I am needed at too many bedsides. Four glowcaps. Please hurry."), &s!("The fever broke in the night. All of them. I sat on the floor and cried."), &s!("The children from the well are throwing mud at my door again. I have never been so happy."));
        Ask::MIDNIGHT.construct(Job::HERBALIST, Kind::BRING, Blocks::MOONBLOOM, 2, &s!("Flowers for a Long Night"),
            &s!("Old {name} does not have long now, and has always been afraid of the dark. Moonblooms glow until morning if they are cut with care. Two of them, for the bedside."), &s!("It was a good night. There was light the whole time."), &s!("We planted the moonblooms on the grave. They came up again by themselves."));
        Ask::DIM_CRYSTAL.construct(Job::ENCHANTER, Kind::BRING, Items::LUMINITE_GEM, 3, &s!("The Crystal Has Gone Quiet"),
            &s!("It hummed for sixty years, and on Tuesday it stopped. I believe it is hungry. Three pieces of luminite, and do not laugh, it can tell."),
            &s!("Hear that? That is an A. It has always been an A."), &s!("It hums louder when I say your name. I have tested this."));
        Ask::TOO_MANY_BONES.construct_8(Job::ENCHANTER, Kind::HUNT, actor::Kind::BONELING, 5, &s!("They Are Listening"),
            &s!("The dead stand on the hill at night and listen to my tower. I think it is the humming. It is flattering, but {name} will no longer deliver the milk. Five of them, if you would."), &s!("The milk came this morning. Civilisation is restored."), &s!("The hill is empty at night. I almost miss the audience."));
        Ask::OLD_PAGES.construct(Job::SCRIBE, Kind::READ, 0, 1, &s!("What Really Happened"),
            &s!("Our town book has a hole in it, exactly where {lair} should be. Somebody cut the pages out. But down there, in the {way}, the first writing may still exist. Read it, and tell me what it says."), &s!("So that is how it was. We were not the ones who were wronged. I will write it down as it happened, and they can shout at me."), &s!("I read the new pages aloud in the hall. There was a long silence. It was the good kind."));
        Ask::ROLL.construct(Job::SCRIBE, Kind::BRING, Items::FEATHER, 10, &s!("Nine Generations of Ink"),
            &s!("The roll of {town} has room for one more generation, but I have worn out my last pen. Ten feathers. Hen is fine, I am not writing to a king."), &s!("The first name I wrote with it was a baby's. The second one was yours."), &s!("You are on page two hundred and twelve. I gave you a good adjective."));
        Ask::COMET.construct(Job::STARGAZER, Kind::CARRY, 0, 1, &s!("Two People, One Star"),
            &s!("I see a new star every night just before dawn, and nobody believes me. The elder of {other} used to watch the sky. Carry my drawing there. If someone else sees it, then I am not going mad."), &s!("I see it too. I have seen it since spring and told no one. Tell your friend: it is real."), &s!("It is real! Two people have seen it, so it is real! We have named it after the only person who walked between us."));
        Ask::RED_DYE.construct(Job::TAILOR, Kind::BRING, Blocks::FL_RED, 8, &s!("The Wrong Red"),
            &s!("I promised my sister a dress in poppy red, and what I have is brick. She will smile and say it is lovely, and I will know. Eight poppies."),
            &s!("She did not say it was lovely. She did not say anything. She just turned round and round."),
            &s!("People ask for that red now. I tell them it is a secret, and a long walk."));
        Ask::GUNPOWDER.construct(Job::GUNSMITH, Kind::BRING, Items::POWDER, 6, &s!("Dry Powder"),
            &s!("The guards have rifles, and nothing to put in them but good will. Six measures of spark powder before the next bad night."),
            &s!("Loud and proud. Let them come and hear it."), &s!("The guards held the gate last week. That was your powder talking."));
        Ask::RING.construct(Job::JEWELLER, Kind::BRING, Items::RUBY_GEM, 1, &s!("A Ring, Forty Years Late"),
            &s!("He came in shaking. Married forty years, and she never got a ring, because there was never any money. I am not charging him. But I do not have a ruby."), &s!("You should have seen her. No. You should have seen him."), &s!("They walk past here every evening now. She holds the hand up to the light."));
        Ask::BLUE.construct(Job::PAINTER, Kind::BRING, Items::SAPPHIRE_GEM, 1, &s!("The Sky Is Missing"),
            &s!("It is the best thing I have ever painted, and there is a hole where the sky should be. True blue comes from sapphire, ground to dust. I know how that sounds."), &s!("There. Stand here. No, here. Do you see? You can breathe in it."), &s!("Somebody offered me a fortune for it. I said no, and then I had to sit down."));
        Ask::LAST_VERSE.construct(Job::BARD, Kind::READ, 0, 1, &s!("A Song Without an End"),
            &s!("Everybody knows the song about {lair}, and it stops in the middle. There must be something written down there, in the {way}. Read it for me. I cannot finish a true song with a lie."), &s!("Oh. Oh, that is sad. That is perfect. Give me a moment."), &s!("I sang it to the end last night. Even the smith had something in his eye."));
        Ask::URN.construct(Job::POTTER, Kind::BRING, Blocks::CLAY, 12, &s!("One for Each of Us"),
            &s!("My mother made a cup for everyone in {town}, with their name on the bottom. They are nearly all broken. I would like to make them again. It takes a lot of clay."), &s!("Turn yours over. Go on. Look at the bottom."), &s!("Everyone drinks from their own name again."));
        Ask::BEES.construct(Job::BEEKEEPER, Kind::BRING, Blocks::FL_YELLOW, 8, &s!("Homesick Bees"),
            &s!("I moved the hives and now they are sulking. It is the sunblooms. They grew up with sunblooms. Eight, roots and all, and I will plant them where they can see."), &s!("Listen. That is a happy sound. The other one was lower."), &s!("Forty jars this year. The bees send their regards. One of them, anyway."));
        Ask::CANDLES.construct(Job::CANDLEMAKER, Kind::BRING, Items::HONEY, 3, &s!("A Light for Everyone We Lost"),
            &s!("Once a year we put a candle in the window for each person who did not come home. This year I am short of wax. Three combs, honey and all, and nobody is left in the dark."), &s!("Every window. I walked round twice. Every single window."), &s!("I lit one more than there were names. You never know."));
        Ask::GRAVES.construct(Job::FLORIST, Kind::BRING, Blocks::FL_WHITE, 8, &s!("White, and Nothing Else"),
            &s!("She only liked daisies. Everybody brings roses, and I stand there and think, she only liked daisies. Eight of them. For tomorrow."),
            &s!("It was quiet, and there was a bee. She would have liked the bee."), &s!("I go on Sundays. They have started to grow there."));
        Ask::DOLL_HAIR.construct(Job::DOLLMAKER, Kind::CARRY, 0, 1, &s!("A Doll for a Friend Far Away"),
            &s!("{name} from across the street moved to {other}, and my daughter has not talked since. She made a doll. It is ugly and it is full of love. Bring it to the elder there, they will know the house."), &s!("You came all this way for that? Give it here. I know exactly whose it is."), &s!("A doll came back. Even uglier. They write to each other now, with drawings."));
        Ask::BARTER.construct(Job::MERCHANT, Kind::CARRY, 0, 1, &s!("A Debt I Would Like to Forget"),
            &s!("I owe the elder of {other} an apology and a purse. I have the purse here. The apology is folded inside. I am a coward, so I would like to hire you."), &s!("Well. It is all here. And there is a drawing of a donkey? He remembered the donkey."), &s!("I had an answer. It just says 'about time'. I have it framed."));
        Ask::THE_TROUBLE.construct(Job::ELDER, Kind::LAIR, 0, 1, &s!("The Place They Come From"),
            &s!("I have buried people because of {lair}. It lies in the {way}, and nobody who guards us can be spared to go. End it. With a sword if you must. If there is another way, I would like that one better."), &s!("It is over? Say it again. I want to hear it once more."), &s!("Children play outside the wall. I sit at the window and pretend to work."));
        Ask::COUNCIL.construct(Job::ELDER, Kind::CARRY, 0, 1, &s!("Neighbours"), &s!("{town} and {other} have not spoken since before I was born, and nobody remembers why. I have written that we would like to stop. Somebody has to carry it over."), &s!("They want to stop? So do we. We have wanted to for thirty years. We did not know how to begin."), &s!("They sent a cheese from {other}. We are having a feast about it."));
        Ask::NIGHT_WATCH.construct_8(Job::GUARD, Kind::HUNT, actor::Kind::GRUK, 4, &s!("One of Us Short"),
            &s!("{name} is in bed with a broken arm, and the gruks know it. They count us from the hill. Take four of them out of the sum, and we can hold the gate until the arm is better."), &s!("Four less. {name} says you may have the good chair in the guardhouse."), &s!("The arm is better. The gruks have learned to count to a higher number."));
        Ask::BAD_NIGHT.construct_8(Job::GUARD, Kind::HUNT, actor::Kind::BONELING, 5, &s!("They Do Not Get Tired"),
            &s!("We fight them all night, and then we work all day. They do not get tired, but we do. Five of them, wherever you meet them near {town}. Give us one night of sleep."), &s!("I slept. A whole night. I had forgotten that dreams have colours."), &s!("Quiet nights since you came. I have started to snore again, they tell me."));
        Ask::FROG.construct(Job::CHILD, Kind::BRING, Blocks::LILY, 1, &s!("The Frog Needs a House"),
            &s!("I have a frog. He is a secret. He has a bucket, but he needs a boat, for thinking on. The green ones that swim. One is enough, he is small."),
            &s!("He is sitting on it! He is thinking!"), &s!("The frog is called Captain now."));
        Ask::PRESENT.construct(Job::CHILD, Kind::BRING, Blocks::FL_BLUE, 3, &s!("Flowers, but I Am Not Allowed Outside"),
            &s!("It is Mama's birthday and she likes the blue ones, and I am not allowed outside the wall because of the wolves. Can you get three? I have one pesoGem. It is yours."), &s!("She cried, but the good way. She says you can come to supper."), &s!("Mama put the flowers in a book, so they stay."));
        Ask::COUSIN.construct(Job::VILLAGER, Kind::CARRY, 0, 1, &s!("My Cousin Never Writes"),
            &s!("Three letters I sent to {other}, and not one answer. So I am sending a person. Give this to the elder, and if my cousin is alive, tell them to feel bad."), &s!("The cousin? Broke the writing hand, and is too proud to say so. I will write the answer myself."), &s!("The cousin wrote! With the left hand. It looks like a spider fell in the ink. I love it."));
        Ask::HEN.construct(Job::VILLAGER, Kind::BRING, Items::EGG, 3, &s!("Have You Seen a Hen"),
            &s!("Brown. Answers to nothing. Without her there are no eggs, and without eggs there is no breakfast, and my husband is unbearable without breakfast. Three eggs would buy me a day of peace."), &s!("He ate them. He smiled. I had forgotten that he has a dimple."), &s!("The hen came back! With seven others. I ask no questions."));
        Fin::init(&st.ALL, Ask::values());
    }
    pub fn construct(self, j: Job, k: Kind, what: i32, n: i32, title: &Str, text: &Str, thanks: &Str, later: &Str) {
        Fin::init(&self.job, j);
        Fin::init(&self.kind, k);
        Fin::init(&self.what, what);
        Fin::init(&self.n, n);
        Fin::init(&self.title, title.clone());
        Fin::init(&self.text, text.clone());
        Fin::init(&self.thanks, thanks.clone());
        Fin::init(&self.later, later.clone());
    }
    pub fn construct_8(self, j: Job, k: Kind, foe: actor::Kind, n: i32, title: &Str, text: &Str, thanks: &Str, later: &Str) { self.construct(j, k,
        foe.ordinal(), n, title, text, thanks, later); }
    /// Things are given back to where they are needed; only people of the hall can send word and thanks for whole towns.
    pub fn elsewhere(self) -> bool { self.kind.get() == Kind::CARRY }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Kind(pub i16);
#[derive(Default)]
pub struct KindData {}
rt::kinds!(Kind, KindData, KindStatics, "hp.Ask.Kind", ["BRING", "HUNT", "CARRY", "LAIR", "READ"]);
/// What all of `Kind` share.
#[derive(Default)]
pub struct KindStatics { pub all: rt::shared::Kinds<Kind, KindData>, }
static KIND_STATICS: rt::shared::Statics<KindStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Kind {
    pub const BRING: Kind = Kind(0);
    pub const HUNT: Kind = Kind(1);
    pub const CARRY: Kind = Kind(2);
    pub const LAIR: Kind = Kind(3);
    pub const READ: Kind = Kind(4);
    #[inline]
    pub fn st() -> &'static KindStatics { KIND_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static KindStatics) { st.all.make(5, Kind); }
    pub fn construct(self) {}
}

