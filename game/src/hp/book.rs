#[allow(unused_imports)]
use crate::prelude::*;

/// What stands on the shelves of villages, towers and temples. Every shelf holds one book and always the same one.
/// What the books say is true in this world: how foes think, where metals hide, how brews and enchantments work. Saved by name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Book(pub i16);
#[derive(Default)]
pub struct BookData {
    pub title: Fin<Str>,
    pub author: Fin<Str>,
    pub text: Fin<Str>,
    /// What it teaches, or null.
    pub brew: Fin<Brew>,
    pub power: Fin<Power>,
    pub boon: Fin<wear::Boon>,
}
rt::kinds!(Book, BookData, BookStatics, "hp.Book", ["GEMS", "ISLES", "BONES_", "GRUKS", "GLOBS", "PACKS", "GOLEMS", "FIRST_WALL", "LAST_HOUR", "STARS",
    "DEEP_METALS", "WEATHER", "STATES", "CLAY_FACES", "HOUSES", "KITCHEN_WAR", "FOREST_CUP", "RUNNERS", "LAMPLESS", "PEARLS", "GOATS", "GAMBLER", "QUIET_EXIT",
    "RED_THREAD", "BIG_THINGS", "THUNDER_BOOK", "WIND_BOOK", "SUN_BOOK", "HEARTH", "SOFT_LANDING", "HEDGE", "MENDER"]);
/// What all of `Book` share.
#[derive(Default)]
pub struct BookStatics {
    pub ALL: Fin<Arr<Book>>,
    pub all: rt::shared::Kinds<Book, BookData>,
}
static BOOK_STATICS: rt::shared::Statics<BookStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Book {
    // ------------------------------------------------------------ the world
    pub const GEMS: Book = Book(0);
    pub const ISLES: Book = Book(1);
    pub const BONES_: Book = Book(2);
    pub const GRUKS: Book = Book(3);
    pub const GLOBS: Book = Book(4);
    pub const PACKS: Book = Book(5);
    pub const GOLEMS: Book = Book(6);
    pub const FIRST_WALL: Book = Book(7);
    pub const LAST_HOUR: Book = Book(8);
    pub const STARS: Book = Book(9);
    pub const DEEP_METALS: Book = Book(10);
    pub const WEATHER: Book = Book(11);
    pub const STATES: Book = Book(12);
    pub const CLAY_FACES: Book = Book(13);
    pub const HOUSES: Book = Book(14);
    // ------------------------------------------------------------ brews
    pub const KITCHEN_WAR: Book = Book(15);
    pub const FOREST_CUP: Book = Book(16);
    pub const RUNNERS: Book = Book(17);
    pub const LAMPLESS: Book = Book(18);
    pub const PEARLS: Book = Book(19);
    pub const GOATS: Book = Book(20);
    pub const GAMBLER: Book = Book(21);
    pub const QUIET_EXIT: Book = Book(22);
    // ------------------------------------------------------------ enchantments
    pub const RED_THREAD: Book = Book(23);
    pub const BIG_THINGS: Book = Book(24);
    pub const THUNDER_BOOK: Book = Book(25);
    pub const WIND_BOOK: Book = Book(26);
    pub const SUN_BOOK: Book = Book(27);
    pub const HEARTH: Book = Book(28);
    pub const SOFT_LANDING: Book = Book(29);
    pub const HEDGE: Book = Book(30);
    pub const MENDER: Book = Book(31);
    #[inline]
    pub fn st() -> &'static BookStatics { BOOK_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BookStatics) {
        st.all.make(32, Book);
        Book::GEMS.construct(&s!("The Gem That Is Money"), &s!("Orla Penrose, counting-house keeper"),
            &s!("People ask who decided that a stone should buy bread. Nobody did. The gems grow in the rock everywhere, a few here, a few there, and they do not rust, rot or burn.\nGreen ones lie close to the grass. Blue and red ones like company and depth. The purple sit where no lamp has been, and a golden one buys a house.\nMonsters collect them for the shine. Look at the colour that falls from one and you know how long it has been collecting."));
        Book::ISLES.construct(&s!("Why the Isles Do Not Fall"), &s!("Brother Emmet of the high hospice"),
            &s!("I have asked the isles myself, lying on my back in the grass below. They did not answer, but I noticed three things.\nThe rock up there is pale and weighs a third of what it should. Water runs off the edge and never seems to run out. And where the grass below bends upward on a still day, the wind goes up like smoke in a chimney.\nA person with a glider and more courage than I have could ride it."));
        Book::BONES_.construct(&s!("What the Dead Want"), &s!("Written by a gravedigger, unsigned"),
            &s!("They are not angry. That is the first mistake people make.\nThe ones that walk at night walk because something was taken out of their house: a cup, a bell, a crown, it does not matter what. They look for it in our cellars because they cannot tell our cellars from theirs.\nI brought one its own ring back once, all the way down. It sat down on the steps, put the ring on, and that was the end of forty years of trouble."));
        Book::GRUKS.construct(&s!("Manners Among Gruks"), &s!("Tamsin Vole, travelling merchant"),
            &s!("A gruk does not steal. A gruk collects. In their mind the road is theirs, the bridge is theirs, and you are late with the rent.\nSo I pay. I walk up with open hands, put down what their chief likes best, and look at my boots while he counts. In eleven years I have lost two hats and no blood.\nThe ones who draw a sword first pay more."));
        Book::GLOBS.construct(&s!("On Slime"), &s!("Doctor Hedda Quill"), &s!("I kept a glob in a tub for a year. It ate leaves, soap and one of my shoes. It was never wicked, only thirsty.\nThey were clear once, like spring water. Then the light went out of the wells they come from. Put a shining stone back into such a well and watch: the green goes out of them from the bottom up.\nCopper hurts them more than iron. The shoe was iron-tipped."));
        Book::PACKS.construct(&s!("The Hungry Months"), &s!("Old Corvin, hunter"),
            &s!("Count the deer before you count the wolves. When the herd is fat you will not see a grey back all winter. When the herd is gone they come to the fence, and they do not come for fun.\nThrow meat. Walk away slowly. They remember a face for longer than most people do.\nIf you must fight, put your back to a rock. They always send one behind you."));
        Book::GOLEMS.construct(&s!("Who Built the Golems"), &s!("From the papers of a wall-builder"),
            &s!("We did. It is in none of the songs, but it is in the bills. So much for clay, so much for a warm stone to put in the chest.\nThey were made to carry blocks for the first walls. When the walls were done, nobody went back down to tell them.\nThey are not guarding anything. They are waiting for the foreman. A hammer opens the plates best, may we be forgiven."));
        Book::FIRST_WALL.construct(&s!("The First Wall"), &s!("Reader for the village schools, page nine"),
            &s!("A hundred masons raised the first wall of the first town. It took them a summer. On the last evening they put their hands into the wet mortar, all hundred, side by side.\nThe town is gone and the wall is a hill now. But masons still press one palm into the last stone when nobody is looking, and some say that when a house is about to fall on a child, there are suddenly more hands holding it up than there are people."));
        Book::LAST_HOUR.construct(&s!("The Hour That Was Left Over"), &s!("A bedtime story"),
            &s!("When the days were made, they were cut from one long piece, and at the end an hour was left. It did not fit anywhere.\nIt could have been thrown away. Instead it was let go. It has been walking ever since, very quietly, and wherever it stops, everything stops with it: the rain, the clock, the wolf in the air.\nIf you ever have time for one more breath than you should have had, say thank you."));
        Book::STARS.construct(&s!("Where They Come Down"), &s!("Ilse Thorn, stargazer"),
            &s!("A falling star is a stone with a long journey behind it. It hits hard, burns the grass in a ring, and then it lies there and hums.\nThe metal inside is the heaviest I have ever lifted and the best I have ever seen worked. You will not scratch it with anything less than diamond.\nLook for round holes in flat land. The land itself does not make round holes."));
        Book::DEEP_METALS.construct(&s!("Four Metals Nobody Sells"), &s!("Aldous Fenn, miner, before his cough"),
            &s!("Emberite sits where it is hot, near the burning rock. Froststeel sits where snow has not melted since my grandmother. Moonsilver is in the dark of the deep, and it only looks like tin until midnight. Skysilver is not below us at all.\nBring a diamond pick or go home.\nNightglass is not a metal, it is a bad temper. Sharp enough to shave with, and it breaks if you say the wrong word."));
        Book::WEATHER.construct(&s!("Things My Knee Knows"), &s!("Collected by a fisher"),
            &s!("Cloud like fish scales: tomorrow is wet. Cloud like a wall: it is wet already, you just have not noticed.\nFog lies in valleys in the morning because it is lazy. Walk up and you are out of it.\nStay out of open water in a storm, and off the ridge. Trees are not shelter, trees are invitations."));
        Book::STATES.construct(&s!("A Short Book of Long Quarrels"), &s!("Schoolmaster Pell"),
            &s!("There are many flags in the world and all of them claim the same hill.\nThe borders you see on a map were mostly drawn by rivers, and the rivers have moved since. Ask in any village and they will tell you their lord is the sensible one.\nWhat matters is this. Your good name does not travel as fast as you do, but it does travel. Hurt a town and the next one will have heard of a stranger. Help it, and they will have heard of a friend."));
        Book::CLAY_FACES.construct(&s!("Fired Twice"), &s!("Wen Marrable, dollmaker"),
            &s!("People here have round faces, so I make round faces. White slip, fired. Red for the cheeks, fired again. The mouth last, because the mouth decides.\nA doll with a closed mouth is keeping a secret. A doll with an open one has just told it.\nI never paint fear. There is enough of that about for nothing."));
        Book::HOUSES.construct(&s!("How to Build on a Slope"), &s!("Garrick Moss, carpenter"),
            &s!("Do not fight the hill. Set the floor to the highest corner and let the wall go down to meet the ground on the other side, all the way, no gaps. A house with air under it is a table.\nRoof first in your head, walls second, door last. Put the door where you would come home from.\nAnd leave one window toward the thing you like looking at."));
        Book::KITCHEN_WAR.construct_4(&s!("The Butcher's Cup"), &s!("A camp cook"),
            &s!("Before a hard day I give them this: one piece of raw meat, two poppies, water, a quarter of an hour. It tastes of coins.\nThey call it Ox Blood, though there never was an ox. They swing harder and complain less. Do not give it to children or to accountants."), Brew::OXBLOOD);
        Book::FOREST_CUP.construct_4(&s!("What the Oak Drinks"), &s!("Mother Sedge, herbalist"),
            &s!("Three fronds of fern, one bone, slowly. Stir against the sun.\nThe skin does not turn to bark, whatever they tell you. It only forgets to be soft for a while. I have seen a woman walk out of a bramble hedge laughing."), Brew::BARKSKIN);
        Book::RUNNERS.construct_4(&s!("The Post Must Arrive"), &s!("Regulations for messengers, appendix"),
            &s!("Item one: a messenger who is caught by wolves has not delivered.\nItem two: two feathers and two sunblooms in hot water make the drink called Harefoot. It is to be taken at the last house, not at the first.\nItem three: running indoors remains forbidden."), Brew::HAREFOOT);
        Book::LAMPLESS.construct_4(&s!("Without a Lamp"), &s!("A tomb robber's notebook"),
            &s!("Lamps give you away. Better: two glowcaps, two carrots, boil until the water looks back at you.\nFor some minutes the dark is only a kind of grey. The bones do not know why you do not stumble. I have retired on this recipe and I am leaving it here because my conscience is bad."), Brew::OWL);
        Book::PEARLS.construct_4(&s!("Songs of the Pearl Women"), &s!("Written down on the coast"),
            &s!("Fish for the breath, reed for the throat, lily for the lightness.\nOne fish, two reeds, one lily, and down we go. Otter Oil, our mothers called it. We come up when the song is over, and it is a long song."), Brew::OTTER);
        Book::GOATS.construct_4(&s!("In Praise of Goats"), &s!("A shepherd with time on her hands"),
            &s!("The goat does not climb because it is strong. It climbs because nobody told it about falling.\nTwo sprigs of heather and an antler, ground fine, in warm milk if you have it. After that you will not have heard about falling either, for a while."), Brew::CLIFFMILK);
        Book::GAMBLER.construct_4(&s!("The Fox and the Amber"), &s!("A card player, name scratched out"),
            &s!("I do not cheat. I drink. One amber, three skybells, and wait until the stone lets go of its colour.\nLuck is a fox. It does not come when called. But it likes to sit near warm things."), Brew::FOX);
        Book::QUIET_EXIT.construct_4(&s!("How to Leave a Party"), &s!("A thief, probably"),
            &s!("Two bones, a mushroom, one moonbloom picked at the proper hour. You will have half a minute in which you were never here.\nDo not hit anybody. The moment your hand means harm, the mist is gone and everyone turns round at once. Ask me how I know."), Brew::GRAVEMIST);
        Book::RED_THREAD.construct_stringstringstringpower(&s!("The Red Thread"), &s!("Magistra Yole"),
            &s!("There is a thread from every wound back to the hand that made it. Most hands let go of it.\nLay a ruby on the blade and say so, and the blade will hold on. What leaves the other comes home to you. A little. It is always only a little, and it is never free."), Power::LEECH);
        Book::BIG_THINGS.construct_stringstringstringpower(&s!("On Bringing Down Large Things"), &s!("Bardolph the Short"),
            &s!("Hit the knee. If there is no knee, hit what holds the rest up.\nThe rune for this wants a golem's warm heart beside it, for a large thing knows best where a large thing breaks."), Power::GIANT);
        Book::THUNDER_BOOK.construct_stringstringstringpower(&s!("Lightning Is Lonely"), &s!("Magistra Yole"),
            &s!("Lightning never wants the one it strikes. It wants to go on, to the next and to the next, until it finds the ground.\nBind it with a sapphire, which is cold and patient, and let it go a little at a time. Stand apart from your friends."), Power::THUNDER);
        Book::WIND_BOOK.construct_stringstringstringpower(&s!("The Edge Beyond the Edge"), &s!("Sword-dancer Ghis"),
            &s!("A good cut does not end where the steel ends. Swing until you hear the air tear. Then swing as if the air were the blade.\nFor those who cannot spare twenty years there is the rune. It asks for feathers, a good many."), Power::WIND);
        Book::SUN_BOOK.construct_stringstringstringpower(&s!("Noon, Kept"), &s!("The lamp-keepers of the mountain hospice"),
            &s!("Hold luminite to the steel from sunrise to sunset and do not let a shadow cross it. Whoever carries it afterwards carries a piece of noon.\nThings that live in the dark have never met noon. Be kind and introduce them slowly."), Power::SUN);
        Book::HEARTH.construct_stringstringstringboon(&s!("Sewing for Soldiers"), &s!("A mother of four"),
            &s!("A stitch over the heart, a stitch over the heart, a stitch over the heart. It is the only part they never check.\nUse red thread and a ruby, small, on the inside. It will give them one beat more than they came with."), wear::Boon::HEARTY);
        Book::SOFT_LANDING.construct_stringstringstringboon(&s!("Falling, a Beginner's Guide"), &s!("Glider-maker, third floor"),
            &s!("Everybody can fall. Landing is the trade.\nTen feathers sewn into the hem and the right word on each of them. You will still feel foolish, but you will feel it standing up."), wear::Boon::FEATHER);
        Book::HEDGE.construct_stringstringstringboon(&s!("The Hedge Knight"), &s!("A ballad, abridged"),
            &s!("He had no shield, he had no horse, he had a coat of briar. And every hand that struck at him went home and sat by the fire.\nThe weaver who made it used fangs for the thorns. She said they remember what they are for."), wear::Boon::THORNS);
        Book::MENDER.construct_stringstringstringboon(&s!("Cloth That Minds Itself"), &s!("Tailors' guild, not for sale"),
            &s!("Ancient wood keeps growing for a hundred years after it is cut. A splinter of it, woven in, and the cloth picks up the habit.\nTell the customer it was expensive work. It was, once."), wear::Boon::MENDING);
        Fin::init(&st.ALL, Book::values());
    }
    pub fn construct(self, t: &Str, a: &Str, x: &Str) { self.construct_6(t, a, x, Brew::NULL, Power::NULL, wear::Boon::NULL); }
    pub fn construct_4(self, t: &Str, a: &Str, x: &Str, b: Brew) { self.construct_6(t, a, x, b, Power::NULL, wear::Boon::NULL); }
    pub fn construct_stringstringstringpower(self, t: &Str, a: &Str, x: &Str, p: Power) { self.construct_6(t, a, x, Brew::NULL, p, wear::Boon::NULL); }
    pub fn construct_stringstringstringboon(self, t: &Str, a: &Str, x: &Str, b: wear::Boon) { self.construct_6(t, a, x, Brew::NULL, Power::NULL, b); }
    pub fn construct_6(self, t: &Str, a: &Str, x: &Str, b: Brew, p: Power, w: wear::Boon) {
        Fin::init(&self.title, t.clone());
        Fin::init(&self.author, a.clone());
        Fin::init(&self.text, x.clone());
        Fin::init(&self.brew, b);
        Fin::init(&self.power, p);
        Fin::init(&self.boon, w);
    }
    /// The book on this shelf. Shelves that belong together hold different ones.
    pub fn on(seed: i32, x: i32, y: i32, z: i32) -> Book {
        let mut h: i64 = x as i64 * 0x9e3779b97f4a7c15_u64 as i64 ^ z as i64 * 0xc2b2ae3d27d4eb4f_u64 as i64 ^ y as i64 * 0x165667b19e3779f9 ^ seed as i64 * 31;
        h ^= (h as u64 >> 31) as i64;
        h *= 0xbf58476d1ce4e5b9_u64 as i64;
        h ^= (h as u64 >> 29) as i64;
        Book::st().ALL[(floor_mod_l(h, Book::st().ALL.len() as i64) as i32)]
    }
    /// What it teaches in a few words, or null.
    pub fn teaches(self) -> Str {
        if !self.brew.get().is_null() { cat!("Recipe: ", self.brew.get().title) } else if !self.power.get().is_null() { cat!("Enchantment: ",
            self.power.get().title) } else if !self.boon.get().is_null() { cat!("Enchantment: ", self.boon.get().title) } else { Str::NULL }
    }
}

