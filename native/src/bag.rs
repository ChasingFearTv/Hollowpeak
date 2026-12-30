//! Item rules baked from hp.Items. Forged stacks use reserved IDs and store remaining uses in the count word.
use std::str::SplitWhitespace;
pub type Stack = (u16, u16);
pub type Bag = [Stack; 36];
#[derive(Default)]
pub struct Item {
    pub name: String,
    pub max: u16,
    pub heal: f32,
    pub stamina: f32,
}
pub struct Recipe {
    pub output: Stack,
    pub bench: bool,
    pub needs: Vec<(u16, Vec<u16>)>,
}
enum Drops {
    Roll(Vec<Drops>),
    Give(Vec<Stack>),
}
fn num(it: &mut SplitWhitespace) -> u16 {
    it.next().unwrap().parse().unwrap()
}
fn next_int(state:&mut u64,bound:u32)->u32 {
                // java.util.Random.nextInt(bound)
                
                loop {
                    *state = state.wrapping_mul(0x5deece66d).wrapping_add(11) & ((1 << 48) - 1);
                    let bits = (*state >> 17) as u32;
                    let v = if bound.is_power_of_two() {
                        ((bits as u64 * bound as u64) >> 31) as u32
                    } else {
                        let n = bits % bound;
                        if bits - n + bound - 1 > i32::MAX as u32 {
                            continue;
                        }
                        n
                    };
                    return v;
                }
}
impl Drops {
    fn parse(it: &mut SplitWhitespace) -> Self {
        match num(it) {
            0 => Self::Give((0..num(it)).map(|_| (num(it), num(it))).collect()),
            n => Self::Roll((0..n).map(|_| Self::parse(it)).collect()),
        }
    }
    fn roll(&self, state: &mut u64) -> &[Stack] {
        match self {
            Self::Give(items) => items,
            Self::Roll(options) => {
                options[next_int(state,options.len() as u32) as usize].roll(state)
            }
        }
    }
}
pub const TOOL: u16 = 1024;
pub fn tool_id([kind, h, d, g]: [u16; 4]) -> u16 {
    TOOL + kind * 2048 + h * 96 + d * 8 + g
}
pub struct Tool {
    pub parts: [String; 4],
    pub recipe: Recipe,
    pub tier: u16,
    mask: u16,
    speed: f32,
    wear: [u16; 4],
    pub mends: bool,
    pub weapon: [f32; 5],
}
pub struct Block {
    need: u16,
    wears: bool,
    pub seconds: f32,
    pub tier: u16,
    drops: [Drops; 2],
}
impl Block {
    pub fn mining(&self, t: Option<&Tool>) -> (f32, bool) {
        let Some(t) = t else {
            return (self.seconds, self.tier == 0);
        };
        let fits = t.mask & (1 << self.need) != 0;
        let speed = if self.need == 0 {
            1.
        } else if fits {
            t.speed
        } else {
            1.15
        };
        let penalty = |tier: u16| 1. + 0.6 * self.tier.saturating_sub(tier.max(1)) as f32;
        (
            self.seconds * penalty(if fits { t.tier } else { 0 }) / penalty(1) / speed,
            self.tier == 0 || t.mask & 2 != 0 && t.tier >= self.tier,
        )
    }
}
pub const ARMOR: u16 = 40000;
pub struct Wear {
    pub recipe: Recipe,
    pub stop: f32,
    pub load: f32,
    pub hide: u16,
}
pub struct Rules {
    pub armor: std::collections::HashMap<u16, Wear>,
    pub materials: u16,
    pub starter: [Stack; 6],
    pub fists: [f32; 5],
    pub fuel: std::collections::HashMap<u16, u16>,
    pub storage: std::collections::HashMap<u8, bool>,
    pub tools: std::collections::HashMap<u16, Tool>,
    pub dimensions: [u16; 4],
    pub smelt: std::collections::HashMap<u16, u16>,
    pub items: Vec<Item>,
    pub recipes: Vec<Recipe>,
    pub blocks: Vec<Block>,
    pub bench: u16,
    pub kit: Bag,
}
impl Rules {
    pub fn load() -> Self {
        let data = std::fs::read_to_string(
            crate::paths::root().join("target/rules.hp1"),
        )
        .expect("Run hp.Rules");
        let mut lines = data.lines();
        let mut header = lines.next().unwrap().split_whitespace();
        assert_eq!(header.next(), Some("HPR3"));
        let mut kit = [(0, 0); 36];
        kit[0] = (num(&mut header), 5);
        kit[1] = (num(&mut header), 6);
        let mut rules = Self {
            fuel: Default::default(),
            storage: Default::default(),
            tools: Default::default(),
            dimensions: [0; 4],
            smelt: Default::default(),
            fists: [0.; 5],
            armor: Default::default(),
            materials: 0,
            starter: [(0, 0); 6],
            kit,
            bench: num(&mut header),
            recipes: vec![],
            items: vec![],
            blocks: vec![],
        };
        for line in lines {
            let mut it = line.split_whitespace();
            match it.next().unwrap() {
                "A" => rules.fists = std::array::from_fn(|_| it.next().unwrap().parse().unwrap()),
                "W" => {
                    let id = num(&mut it);
                    let uses = num(&mut it);
                    let stop = it.next().unwrap().parse().unwrap();
                    let load = it.next().unwrap().parse().unwrap();
                    let hide = num(&mut it);
                    let name = it.next().unwrap().replace('_', " ");
                    let needs = it
                        .map(|s| {
                            let (n, list) = s.split_once(':').unwrap();
                            (
                                n.parse().unwrap(),
                                list.split_terminator(',')
                                    .map(|v| v.parse().unwrap())
                                    .collect(),
                            )
                        })
                        .collect();
                    let recipe = Recipe {
                        output: (id, uses),
                        bench: true,
                        needs,
                    };
                    if rules.items.len() <= id as usize {
                        rules.items.resize_with(id as usize + 1, Item::default);
                    }
                    rules.items[id as usize] = Item {
                        name,
                        max: uses,
                        ..Default::default()
                    };
                    if (id - ARMOR) % 64 == 63 {
                        rules.starter[((id - ARMOR) / 64) as usize] = (id, uses)
                    } else {
                        rules.materials = rules.materials.max((id - ARMOR) % 64 + 1)
                    }
                    rules.armor.insert(
                        id,
                        Wear {
                            recipe,
                            stop,
                            load,
                            hide,
                        },
                    );
                }
                "I" => {
                    let id = num(&mut it) as usize;
                    rules.items.resize_with(id + 1, Item::default);
                    rules.items[id] = Item {
                        max: num(&mut it),
                        heal: it.next().unwrap().parse().unwrap(),
                        stamina: it.next().unwrap().parse().unwrap(),
                        name: it.collect::<Vec<_>>().join(" "),
                    };
                }
                "D" => {
                    assert_eq!(num(&mut it) as usize, rules.blocks.len());
                    rules.blocks.push(Block {
                        seconds: it.next().unwrap().parse().unwrap(),
                        tier: num(&mut it),
                        need: num(&mut it),
                        wears: num(&mut it) != 0,
                        drops: [Drops::parse(&mut it), Drops::parse(&mut it)],
                    });
                }
                "F" => {
                    rules.fuel.insert(num(&mut it), num(&mut it));
                }
                "C" => {
                    rules.storage.insert(num(&mut it) as u8, num(&mut it) != 0);
                }
                "S" => {
                    rules.smelt.insert(num(&mut it), num(&mut it));
                }
                "T" => {
                    let ix = std::array::from_fn(|i| {
                        let n = num(&mut it);
                        rules.dimensions[i] = rules.dimensions[i].max(n + 1);
                        n
                    });
                    let id = tool_id(ix);
                    let uses = num(&mut it);
                    let tier = num(&mut it);
                    let mask = num(&mut it);
                    let speed = it.next().unwrap().parse().unwrap();
                    let wear = std::array::from_fn(|_| num(&mut it));
                    let mends = num(&mut it) != 0;
                    let weapon = std::array::from_fn(|_| it.next().unwrap().parse().unwrap());
                    let parts: [String; 4] =
                        std::array::from_fn(|_| it.next().unwrap().replace('_', " "));
                    let needs = it
                        .map(|s| {
                            let (n, list) = s.split_once(':').unwrap();
                            (
                                n.parse().unwrap(),
                                list.split_terminator(',')
                                    .map(|v| v.parse().unwrap())
                                    .collect(),
                            )
                        })
                        .collect();
                    let recipe = Recipe {
                        output: (id, uses),
                        bench: true,
                        needs,
                    };
                    if rules.items.len() <= id as usize {
                        rules.items.resize_with(id as usize + 1, Item::default);
                    }
                    rules.items[id as usize] = Item {
                        name: format!("{} {}", parts[1], parts[0]),
                        max: uses,
                        ..Default::default()
                    };
                    assert!(
                        rules
                            .tools
                            .insert(
                                id,
                                Tool {
                                    parts,
                                    recipe,
                                    tier,
                                    mask,
                                    speed,
                                    wear,
                                    weapon,
                                    mends
                                }
                            )
                            .is_none()
                    );
                }
                "R" => rules.recipes.push(Recipe {
                    output: (num(&mut it), num(&mut it)),
                    bench: num(&mut it) != 0,
                    needs: it
                        .map(|s| {
                            let (n, ids) = s.split_once(':').unwrap();
                            (
                                n.parse().unwrap(),
                                ids.split_terminator(',')
                                    .map(|i| i.parse().unwrap())
                                    .collect(),
                            )
                        })
                        .collect(),
                }),
                _ => panic!("Invalid rules"),
            }
        }
        rules
    }
    pub fn valid_stack(&self, (id, n): Stack) -> bool {
        if id == 0 { return n == 0; }
        n > 0 && self.items.get(id as usize).is_some_and(|item| !item.name.is_empty() && n <= item.max)
            && (id < TOOL || self.tools.contains_key(&id) || self.armor.contains_key(&id))
    }
    pub fn add(&self, bag: &mut Bag, (id, mut n): Stack) -> bool {
        if n == 0 {
            return true;
        }
        if id == 0 || self.items.get(id as usize).is_none_or(|item| item.max == 0 || item.name.is_empty()) { return false; }
        if id >= TOOL {
            if !self.valid_stack((id,n)) { return false; }
            if let Some(s) = bag.iter_mut().find(|s| s.0 == 0) {
                *s = (id, n);
                return true;
            }
            return false;
        }
        let cap = self.items[id as usize].max;
        let room: u32 = bag.iter().map(|&(i, count)| {
            if i == id { u32::from(cap.saturating_sub(count)) }
            else if i == 0 { u32::from(cap) } else { 0 }
        }).sum();
        if room < u32::from(n) { return false; }
        for want in [id, 0] {
            for slot in &mut *bag {
                if slot.0 == want {
                    let take = n.min(cap - slot.1);
                    *slot = (id, slot.1 + take);
                    n -= take;
                    if n == 0 {
                        return true;
                    }
                }
            }
        }
        false
    }
    pub fn craft(&self, bag: &Bag, recipe: &Recipe, bench: bool) -> Option<Bag> {
        if recipe.bench && !bench {
            return None;
        }
        let mut next = *bag;
        for (count, ids) in &recipe.needs {
            let mut left = *count;
            for slot in next.iter_mut().rev() {
                if ids.contains(&slot.0) {
                    let take = slot.1.min(left);
                    left -= take;
                    slot.1 -= take;
                    if slot.1 == 0 {
                        slot.0 = 0
                    }
                    if left == 0 {
                        break;
                    }
                }
            }
            if left != 0 {
                return None;
            }
        }
        self.add(&mut next, recipe.output).then_some(next)
    }
    pub fn fell(&self,bag:&Bag,v:u16,slot:usize,wet:bool,rng:&mut u64,tree:&crate::felling::Tree)->Option<Bag>{
        let mut trial=*rng;
        let mut next=self.harvest(bag,v,slot,wet,&mut trial)?;
        let item=self.blocks[v as u8 as usize].drops[0].roll(&mut trial).first()?.0;
        let held=bag[slot].0;
        let bonus=if self.tools.contains_key(&held)&&(held-TOOL)%8==5{tree.trunks/3}else{0};
        if !self.add(&mut next,(item,tree.trunks-1+bonus))||!self.add(&mut next,(67,tree.fruit)){return None}
        if let Some(first)=tree.first_leaf{
            if matches!(first,40|44)&&!self.add(&mut next,(379,1+next_int(&mut trial,3) as u16)){return None}
            if !self.add(&mut next,(64,1+next_int(&mut trial,2) as u16))||
                !self.add(&mut next,(256,1+next_int(&mut trial,4) as u16)){return None}
        }
        *rng=trial;
        Some(next)
    }
    pub(crate) fn support_rewards(&self, bag: &Bag, words: &[u16], cactus_yields: bool, rng: &mut u64) -> Option<Bag> {
        let mut next = *bag;
        let mut trial = *rng;
        for &v in words {
            if v as u8 == 38 && !cactus_yields { continue; }
            for &stack in self.blocks[v as u8 as usize].drops[(v >> 15) as usize].roll(&mut trial) {
                if !self.add(&mut next, stack) { return None; }
            }
        }
        *rng = trial;
        Some(next)
    }
    pub fn harvest(&self, bag: &Bag, v: u16, slot: usize, wet: bool, rng: &mut u64) -> Option<Bag> {
        let mut next = *bag;
        let mut trial_rng = *rng;
        let block = &self.blocks[v as u8 as usize];
        let id = bag[slot].0;
        let tool = self.tools.get(&id);
        if block.mining(tool).1 {
            for &stack in block.drops[(v >> 15) as usize].roll(&mut trial_rng) {
                let stack = if !crate::felling::natural(v) && tool.is_some() && (id - TOOL) % 8 == 2 {
                    (*self.smelt.get(&stack.0).unwrap_or(&stack.0), stack.1)
                } else {
                    stack
                };
                if !self.add(&mut next, stack) {
                    return None;
                }
            }
        }
        if let Some(t) = tool.filter(|_| block.wears) {
            let n = next[slot]
                .1
                .saturating_sub(t.wear[wet as usize * 2 + (block.need == 1) as usize]);
            next[slot] = if n == 0 { (0, 0) } else { (id, n) };
        }
        *rng = trial_rng;
        Some(next)
    }
}
#[test]
#[ignore = "requires hp.Rules"]
fn crafting() {
    let r = Rules::load();
    let mut seed = 5;
    let bag = r.harvest(&r.kit, 32, 0, false, &mut seed).unwrap();
    assert_eq!(bag[2], (85, 1));
    let planks = r.craft(&bag, &r.recipes[0], false).unwrap();
    assert_eq!(planks[2], (80, 4));
    let bench = r.craft(&planks, &r.recipes[8], false).unwrap();
    assert_eq!(bench[2], (108, 1));
    let mut mixed = [(0, 0); 36];
    mixed[0] = (81, 4);
    mixed[35] = (80, 4);
    let chest = r.recipes.iter().find(|q| q.output.0 == 110).unwrap();
    assert!(r.craft(&mixed, chest, false).is_none());
    assert!(r.craft(&mixed, chest, true).is_some());
    assert!(r.craft(&[(80, 99); 36], &r.recipes[5], false).is_none());
    for q in &r.recipes {
        assert!(!r.items[q.output.0 as usize].name.is_empty());
    }
}

#[test]
#[ignore = "requires hp.Rules"]
fn pick_progression() {
    let r = Rules::load();
    let mut bag = [(0, 0); 36];
    bag[0] = (81, 3);
    bag[1] = (256, 2);
    let pick = &r.tools[&TOOL];
    assert!(r.craft(&bag, &pick.recipe, false).is_none());
    let mut bag = r.craft(&bag, &pick.recipe, true).unwrap();
    assert_eq!(bag[0], (TOOL, 90));
    let mut seed = 0;
    assert_eq!(r.harvest(&bag, 3, 1, false, &mut seed).unwrap(), bag);
    for _ in 0..3 {
        bag = r.harvest(&bag, 3, 0, false, &mut seed).unwrap();
    }
    assert_eq!(bag[0], (TOOL, 84));
    assert_eq!(bag[2], (118, 3));
    let stone = &r.tools[&tool_id([0, 1, 0, 0])];
    let mut bag = r.craft(&bag, &stone.recipe, true).unwrap();
    assert_eq!(bag[1], stone.recipe.output);
    assert_eq!(stone.tier, 2);
    bag[0].1 = 1;
    assert_eq!(r.harvest(&bag, 3, 0, false, &mut seed).unwrap()[0], (0, 0));
}

#[test]
#[ignore = "requires hp.Rules"]
fn failed_inventory_insert_is_atomic() {
    let r = Rules::load();
    let cap = r.items[80].max;
    let mut bag = [(80, cap); 36];
    bag[0].1 -= 1;
    let before = bag;
    assert!(!r.add(&mut bag, (80, 2)));
    assert_eq!(bag, before);
    assert!(r.add(&mut bag, (80, 1)));
    assert_eq!(bag[0].1, cap);
    assert!(!r.valid_stack((0, 1)));
    assert!(!r.valid_stack((u16::MAX, 1)));
    assert!(!r.valid_stack((80, 0)));
    assert!(r.valid_stack((80, cap)));
}
