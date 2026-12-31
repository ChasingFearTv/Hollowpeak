#[allow(unused_imports)]
use crate::prelude::*;

/// Stable keys are the milestones already recorded per world in Game.done.
#[derive(Default)]
#[repr(C)]
pub struct Achievement {
    pub key: Str,
    pub title: Str,
    pub task: Str,
    pub xp: i32,
    pub icon: i32,
}
impl rt::Obj for Achievement {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 125, name: "hp.Achievement", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.key, &o.key) && rt::Key::same(&self.title, &o.title) && rt::Key::same(&self.task, &o.task) && rt::Key::same(&self.xp, &o.xp)
            && rt::Key::same(&self.icon, &o.icon))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.key)), rt::Key::hash(&self.title)),
            rt::Key::hash(&self.task)), rt::Key::hash(&self.xp)), rt::Key::hash(&self.icon)))
    }
}
/// What all of `Achievement` share.
#[derive(Default)]
pub struct AchievementStatics { pub ALL: Fin<Arr<Ref<Achievement>>>, }
static ACHIEVEMENT_STATICS: rt::shared::Statics<AchievementStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Achievement {
    #[inline]
    pub fn st() -> &'static AchievementStatics { ACHIEVEMENT_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static AchievementStatics) {
        Fin::init(&st.ALL, arr![Achievement::new(&s!("tree"), &s!("Timber!"), &s!("Fell your first tree"), 15, Items::STICK), Achievement::new(&s!("stone"),
            &s!("Below the Turf"), &s!("Mine stone with a pickaxe"), 15, Blocks::STONE), Achievement::new(&s!("village"), &s!("Smoke on the Horizon"),
            &s!("Discover a village"), 20, Items::BREAD), Achievement::new(&s!("talk"), &s!("Well Met"), &s!("Speak with a villager"), 15, Items::HONEY),
            Achievement::new(&s!("forge"), &s!("Hammer and Tongs"), &s!("Forge your first tool"), 25, Items::IRON_BAR), Achievement::new(&s!("house"),
            &s!("Under One Roof"), &s!("Build a room or blueprint"), 30, Blocks::BED), Achievement::new(&s!("foe"), &s!("Stand Your Ground"),
            &s!("Defeat an enemy"), 20, Items::FANG), Achievement::new(&s!("dodge"), &s!("By a Hair"), &s!("Dodge at the last moment"), 35, Items::FEATHER),
            Achievement::new(&s!("kept"), &s!("As Good as My Word"), &s!("Keep a promise"), 45, Items::PIE), Achievement::new(&s!("brew"),
            &s!("A Steady Hand"), &s!("Brew your first potion"), 30, Items::TONIC), Achievement::new(&s!("cast"), &s!("A Spark Within"),
            &s!("Cast your first spell"), 30, Spell::FIREBALL.book()), Achievement::new(&s!("enchant"), &s!("Written in Runes"), &s!("Use an enchanter"), 45,
            Items::LUMINITE_GEM), Achievement::new(&s!("tamed"), &s!("Earned Trust"), &s!("Tame a creature"), 50, Items::BERRIES),
            Achievement::new(&s!("foal"), &s!("Little Hooves"), &s!("Breed a foal"), 80, Items::EGG), Achievement::new(&s!("sail"), &s!("Beyond the Shore"),
            &s!("Set sail in a boat"), 40, Items::BOAT), Achievement::new(&s!("glide"), &s!("Borrowed Wings"), &s!("Take flight with a glider"), 40,
            Items::GLIDER), Achievement::new(&s!("depths"), &s!("By Torchlight"), &s!("Map an underground cavern"), 45, Blocks::TORCH),
            Achievement::new(&s!("diamond"), &s!("Light in the Dark"), &s!("Find a diamond"), 60, Items::DIAMOND_GEM), Achievement::new(&s!("summit"),
            &s!("Above the Clouds"), &s!("Reach a high summit"), 70, Items::SKY_BAR), Achievement::new(&s!("golem"), &s!("Heart of Stone"),
            &s!("Defeat a golem"), 85, Items::CORE), Achievement::new(&s!("keeper"), &s!("Last Watch"), &s!("Defeat a dungeon keeper"), 120,
            Items::NIGHTSHARD), Achievement::new(&s!("peace"), &s!("The Quiet Way"), &s!("Settle a dungeon peacefully"), 120, Items::RELIC),
            Achievement::new(&s!("tribute"), &s!("A Dragon's Favour"), &s!("Befriend a dragon with tribute"), 160, Items::GOLD_BAR),
            Achievement::new(&s!("dragon"), &s!("When Wings Fall"), &s!("Defeat a dragon"), 200, Items::EMBER_BAR)]);
    }
    pub fn new(key: &Str, title: &Str, task: &Str, xp: i32, icon: i32) -> Ref<Achievement> {
        Ref::new(Achievement { key: key.clone(), title: title.clone(), task: task.clone(), xp, icon })
    }
    pub fn for_key(key: &Str) -> Ref<Achievement> {
        for a in Achievement::st().ALL.slice() {
            if a.key.equals(key) { return a.clone(); }
        }
        Ref::NULL
    }
    pub fn earned(g: &Ref<Game>) -> i32 {
        let mut n: i32 = 0;
        for a in Achievement::st().ALL.slice() {
            if g.done.contains(&a.key) { n += 1; }
        }
        n
    }
}

