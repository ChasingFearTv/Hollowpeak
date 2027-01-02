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
// BEGIN GENERATED UPGRADE DATA (Evidence/upgrade_oracle.py)
// Tree.java prices and edges; negative Java group IDs mapped to reserved sentinels.
const UPGRADE_PLANK: u16 = 65535;
const UPGRADE_STONE: u16 = 65533;
static HEAD_NEXT: [&[u16]; 17] = [
    &[1, 6, 7],
    &[2, 3],
    &[3],
    &[4, 9, 10, 12],
    &[5, 11],
    &[13],
    &[14, 15],
    &[11],
    &[],
    &[],
    &[],
    &[8, 13],
    &[13],
    &[],
    &[16],
    &[16],
    &[],
];
static GUARD_NEXT: [&[u16]; 25] = [
    &[1, 2],
    &[18],
    &[3, 17],
    &[19],
    &[5],
    &[6, 9, 10, 12],
    &[13, 11],
    &[11],
    &[],
    &[],
    &[],
    &[8, 14],
    &[14],
    &[14],
    &[],
    &[16],
    &[20],
    &[19, 21],
    &[15],
    &[21],
    &[],
    &[],
    &[14],
    &[24, 7],
    &[4, 5, 22],
];
static SHIELD_NEXT: [&[u16]; 25] = [
    &[2],
    &[],
    &[3, 17],
    &[19],
    &[5],
    &[6, 9, 10, 12],
    &[13, 11],
    &[11],
    &[],
    &[],
    &[],
    &[8, 14],
    &[14],
    &[14],
    &[],
    &[],
    &[],
    &[19, 21],
    &[],
    &[21],
    &[],
    &[],
    &[14],
    &[24, 7],
    &[4, 5, 22],
];
static HEAD_PRICE: [[usize; 17]; 18] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
    [17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33],
    [34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50],
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
    [34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50],
    [17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33],
    [34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50],
    [51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67],
    [17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33],
    [68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84],
    [85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101],
    [102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118],
    [119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135],
    [136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152],
    [85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101],
    [153, 154, 155, 88, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168],
];
static GUARD_PRICE: [[usize; 25]; 6] = [
    [169, 170, 171, 172, 19, 20, 21, 24, 25, 26, 27, 28, 29, 22, 30, 173, 174, 23, 175, 176, 177, 178, 179, 17, 18],
    [180, 181, 182, 183, 87, 88, 89, 92, 93, 94, 95, 96, 97, 90, 98, 184, 185, 91, 186, 187, 188, 189, 190, 85, 86],
    [191, 192, 193, 194, 2, 3, 4, 7, 8, 9, 10, 11, 12, 5, 13, 195, 196, 6, 197, 198, 199, 200, 201, 0, 1],
    [169, 170, 171, 172, 19, 20, 21, 24, 25, 26, 27, 28, 29, 22, 30, 173, 174, 23, 175, 176, 177, 178, 179, 17, 18],
    [202, 181, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225],
    [226, 227, 228, 229, 53, 54, 55, 58, 59, 60, 61, 62, 63, 56, 64, 230, 231, 57, 232, 233, 234, 235, 236, 51, 52],
];
static UPGRADE_PRICES: [&[(u16, u16)]; 237] = [
    &[(65535, 2), (283, 2)],
    &[(65533, 2), (283, 2)],
    &[(261, 2), (257, 1), (270, 1)],
    &[(262, 2), (257, 2), (270, 1)],
    &[(263, 2), (257, 3), (264, 1)],
    &[(266, 2), (263, 2), (267, 1)],
    &[(277, 2), (269, 2), (283, 2)],
    &[(24, 2), (322, 1), (68, 1)],
    &[(301, 2), (262, 2), (365, 1)],
    &[(296, 2), (257, 4), (264, 1)],
    &[(297, 2), (257, 4), (265, 1)],
    &[(298, 2), (68, 2), (267, 1)],
    &[(299, 2), (271, 4), (267, 1)],
    &[(300, 2), (266, 1), (267, 2)],
    &[(362, 2), (270, 2), (363, 1)],
    &[(366, 2), (365, 1), (270, 1)],
    &[(371, 2), (263, 2), (363, 1)],
    &[(65535, 1), (283, 2)],
    &[(65533, 1), (283, 2)],
    &[(261, 1), (257, 1), (270, 1)],
    &[(262, 1), (257, 2), (270, 1)],
    &[(263, 1), (257, 3), (264, 1)],
    &[(266, 1), (263, 2), (267, 1)],
    &[(277, 1), (269, 2), (283, 2)],
    &[(24, 1), (322, 1), (68, 1)],
    &[(301, 1), (262, 2), (365, 1)],
    &[(296, 1), (257, 4), (264, 1)],
    &[(297, 1), (257, 4), (265, 1)],
    &[(298, 1), (68, 2), (267, 1)],
    &[(299, 1), (271, 4), (267, 1)],
    &[(300, 1), (266, 1), (267, 2)],
    &[(362, 1), (270, 2), (363, 1)],
    &[(366, 1), (365, 1), (270, 1)],
    &[(371, 1), (263, 2), (363, 1)],
    &[(65535, 5), (283, 2)],
    &[(65533, 5), (283, 2)],
    &[(261, 5), (257, 1), (270, 1)],
    &[(262, 5), (257, 2), (270, 1)],
    &[(263, 5), (257, 3), (264, 1)],
    &[(266, 5), (263, 2), (267, 1)],
    &[(277, 5), (269, 2), (283, 2)],
    &[(24, 5), (322, 1), (68, 1)],
    &[(301, 5), (262, 2), (365, 1)],
    &[(296, 5), (257, 4), (264, 1)],
    &[(297, 5), (257, 4), (265, 1)],
    &[(298, 5), (68, 2), (267, 1)],
    &[(299, 5), (271, 4), (267, 1)],
    &[(300, 5), (266, 1), (267, 2)],
    &[(362, 5), (270, 2), (363, 1)],
    &[(366, 5), (365, 1), (270, 1)],
    &[(371, 5), (263, 2), (363, 1)],
    &[(65535, 3), (283, 2)],
    &[(65533, 3), (283, 2)],
    &[(261, 3), (257, 1), (270, 1)],
    &[(262, 3), (257, 2), (270, 1)],
    &[(263, 3), (257, 3), (264, 1)],
    &[(266, 3), (263, 2), (267, 1)],
    &[(277, 3), (269, 2), (283, 2)],
    &[(24, 3), (322, 1), (68, 1)],
    &[(301, 3), (262, 2), (365, 1)],
    &[(296, 3), (257, 4), (264, 1)],
    &[(297, 3), (257, 4), (265, 1)],
    &[(298, 3), (68, 2), (267, 1)],
    &[(299, 3), (271, 4), (267, 1)],
    &[(300, 3), (266, 1), (267, 2)],
    &[(362, 3), (270, 2), (363, 1)],
    &[(366, 3), (365, 1), (270, 1)],
    &[(371, 3), (263, 2), (363, 1)],
    &[(65535, 1), (283, 2), (267, 1)],
    &[(65533, 1), (283, 2), (267, 1)],
    &[(261, 1), (257, 1), (270, 1), (267, 1)],
    &[(262, 1), (257, 2), (270, 1), (267, 1)],
    &[(263, 1), (257, 3), (264, 1), (267, 1)],
    &[(266, 1), (263, 2), (267, 2)],
    &[(277, 1), (269, 2), (283, 2), (267, 1)],
    &[(24, 1), (322, 1), (68, 1), (267, 1)],
    &[(301, 1), (262, 2), (365, 1), (267, 1)],
    &[(296, 1), (257, 4), (264, 1), (267, 1)],
    &[(297, 1), (257, 4), (265, 1), (267, 1)],
    &[(298, 1), (68, 2), (267, 2)],
    &[(299, 1), (271, 4), (267, 2)],
    &[(300, 1), (266, 1), (267, 3)],
    &[(362, 1), (270, 2), (363, 1), (267, 1)],
    &[(366, 1), (365, 1), (270, 1), (267, 1)],
    &[(371, 1), (263, 2), (363, 1), (267, 1)],
    &[(65535, 4), (283, 2)],
    &[(65533, 4), (283, 2)],
    &[(261, 4), (257, 1), (270, 1)],
    &[(262, 4), (257, 2), (270, 1)],
    &[(263, 4), (257, 3), (264, 1)],
    &[(266, 4), (263, 2), (267, 1)],
    &[(277, 4), (269, 2), (283, 2)],
    &[(24, 4), (322, 1), (68, 1)],
    &[(301, 4), (262, 2), (365, 1)],
    &[(296, 4), (257, 4), (264, 1)],
    &[(297, 4), (257, 4), (265, 1)],
    &[(298, 4), (68, 2), (267, 1)],
    &[(299, 4), (271, 4), (267, 1)],
    &[(300, 4), (266, 1), (267, 2)],
    &[(362, 4), (270, 2), (363, 1)],
    &[(366, 4), (365, 1), (270, 1)],
    &[(371, 4), (263, 2), (363, 1)],
    &[(65535, 3), (283, 2), (286, 3)],
    &[(65533, 3), (283, 2), (286, 3)],
    &[(261, 3), (257, 1), (270, 1), (286, 3)],
    &[(262, 3), (257, 2), (270, 1), (286, 3)],
    &[(263, 3), (257, 3), (264, 1), (286, 3)],
    &[(266, 3), (263, 2), (267, 1), (286, 3)],
    &[(277, 3), (269, 2), (283, 2), (286, 3)],
    &[(24, 3), (322, 1), (68, 1), (286, 3)],
    &[(301, 3), (262, 2), (365, 1), (286, 3)],
    &[(296, 3), (257, 4), (264, 1), (286, 3)],
    &[(297, 3), (257, 4), (265, 1), (286, 3)],
    &[(298, 3), (68, 2), (267, 1), (286, 3)],
    &[(299, 3), (271, 4), (267, 1), (286, 3)],
    &[(300, 3), (266, 1), (267, 2), (286, 3)],
    &[(362, 3), (270, 2), (363, 1), (286, 3)],
    &[(366, 3), (365, 1), (270, 1), (286, 3)],
    &[(371, 3), (263, 2), (363, 1), (286, 3)],
    &[(65535, 6), (283, 2), (286, 3)],
    &[(65533, 6), (283, 2), (286, 3)],
    &[(261, 6), (257, 1), (270, 1), (286, 3)],
    &[(262, 6), (257, 2), (270, 1), (286, 3)],
    &[(263, 6), (257, 3), (264, 1), (286, 3)],
    &[(266, 6), (263, 2), (267, 1), (286, 3)],
    &[(277, 6), (269, 2), (283, 2), (286, 3)],
    &[(24, 6), (322, 1), (68, 1), (286, 3)],
    &[(301, 6), (262, 2), (365, 1), (286, 3)],
    &[(296, 6), (257, 4), (264, 1), (286, 3)],
    &[(297, 6), (257, 4), (265, 1), (286, 3)],
    &[(298, 6), (68, 2), (267, 1), (286, 3)],
    &[(299, 6), (271, 4), (267, 1), (286, 3)],
    &[(300, 6), (266, 1), (267, 2), (286, 3)],
    &[(362, 6), (270, 2), (363, 1), (286, 3)],
    &[(366, 6), (365, 1), (270, 1), (286, 3)],
    &[(371, 6), (263, 2), (363, 1), (286, 3)],
    &[(65535, 5), (283, 2), (286, 3)],
    &[(65533, 5), (283, 2), (286, 3)],
    &[(261, 5), (257, 1), (270, 1), (286, 3)],
    &[(262, 5), (257, 2), (270, 1), (286, 3)],
    &[(263, 5), (257, 3), (264, 1), (286, 3)],
    &[(266, 5), (263, 2), (267, 1), (286, 3)],
    &[(277, 5), (269, 2), (283, 2), (286, 3)],
    &[(24, 5), (322, 1), (68, 1), (286, 3)],
    &[(301, 5), (262, 2), (365, 1), (286, 3)],
    &[(296, 5), (257, 4), (264, 1), (286, 3)],
    &[(297, 5), (257, 4), (265, 1), (286, 3)],
    &[(298, 5), (68, 2), (267, 1), (286, 3)],
    &[(299, 5), (271, 4), (267, 1), (286, 3)],
    &[(300, 5), (266, 1), (267, 2), (286, 3)],
    &[(362, 5), (270, 2), (363, 1), (286, 3)],
    &[(366, 5), (365, 1), (270, 1), (286, 3)],
    &[(371, 5), (263, 2), (363, 1), (286, 3)],
    &[(65535, 3), (283, 2), (262, 1)],
    &[(65533, 3), (283, 2), (262, 1)],
    &[(261, 3), (257, 1), (270, 1), (262, 1)],
    &[(263, 3), (257, 3), (264, 1), (262, 1)],
    &[(266, 3), (263, 2), (267, 1), (262, 1)],
    &[(277, 3), (269, 2), (283, 2), (262, 1)],
    &[(24, 3), (322, 1), (68, 1), (262, 1)],
    &[(301, 3), (262, 3), (365, 1)],
    &[(296, 3), (257, 4), (264, 1), (262, 1)],
    &[(297, 3), (257, 4), (265, 1), (262, 1)],
    &[(298, 3), (68, 2), (267, 1), (262, 1)],
    &[(299, 3), (271, 4), (267, 1), (262, 1)],
    &[(300, 3), (266, 1), (267, 2), (262, 1)],
    &[(362, 3), (270, 2), (363, 1), (262, 1)],
    &[(366, 3), (365, 1), (270, 1), (262, 1)],
    &[(371, 3), (263, 2), (363, 1), (262, 1)],
    &[(283, 3)],
    &[(104, 1), (283, 3)],
    &[(270, 1), (283, 3)],
    &[(269, 1), (363, 1)],
    &[(68, 1), (365, 2), (265, 1)],
    &[(267, 1), (365, 3), (263, 1)],
    &[(365, 1), (104, 2)],
    &[(367, 1), (363, 1), (270, 1)],
    &[(369, 1), (365, 2), (298, 1)],
    &[(370, 1), (263, 2), (363, 1)],
    &[(374, 1), (262, 2), (363, 1)],
    &[(283, 6)],
    &[(104, 4), (283, 3)],
    &[(270, 4), (283, 3)],
    &[(269, 4), (363, 1)],
    &[(68, 4), (365, 2), (265, 1)],
    &[(267, 4), (365, 3), (263, 1)],
    &[(365, 4), (104, 2)],
    &[(367, 4), (363, 1), (270, 1)],
    &[(369, 4), (365, 2), (298, 1)],
    &[(370, 4), (263, 2), (363, 1)],
    &[(374, 4), (262, 2), (363, 1)],
    &[(283, 4)],
    &[(104, 2), (283, 3)],
    &[(270, 2), (283, 3)],
    &[(269, 2), (363, 1)],
    &[(68, 2), (365, 2), (265, 1)],
    &[(267, 2), (365, 3), (263, 1)],
    &[(365, 2), (104, 2)],
    &[(367, 2), (363, 1), (270, 1)],
    &[(369, 2), (365, 2), (298, 1)],
    &[(370, 2), (263, 2), (363, 1)],
    &[(374, 2), (262, 2), (363, 1)],
    &[(283, 4), (104, 2)],
    &[(270, 2), (283, 3), (104, 2)],
    &[(269, 2), (363, 1), (104, 2)],
    &[(261, 2), (257, 1), (270, 1), (104, 2)],
    &[(262, 2), (257, 2), (270, 1), (104, 2)],
    &[(263, 2), (257, 3), (264, 1), (104, 2)],
    &[(24, 2), (322, 1), (68, 1), (104, 2)],
    &[(301, 2), (262, 2), (365, 1), (104, 2)],
    &[(296, 2), (257, 4), (264, 1), (104, 2)],
    &[(297, 2), (257, 4), (265, 1), (104, 2)],
    &[(298, 2), (68, 2), (267, 1), (104, 2)],
    &[(299, 2), (271, 4), (267, 1), (104, 2)],
    &[(266, 2), (263, 2), (267, 1), (104, 2)],
    &[(300, 2), (266, 1), (267, 2), (104, 2)],
    &[(68, 2), (365, 2), (265, 1), (104, 2)],
    &[(267, 2), (365, 3), (263, 1), (104, 2)],
    &[(277, 2), (269, 2), (283, 2), (104, 2)],
    &[(365, 2), (104, 4)],
    &[(367, 2), (363, 1), (270, 1), (104, 2)],
    &[(369, 2), (365, 2), (298, 1), (104, 2)],
    &[(370, 2), (263, 2), (363, 1), (104, 2)],
    &[(374, 2), (262, 2), (363, 1), (104, 2)],
    &[(65535, 2), (283, 2), (104, 2)],
    &[(65533, 2), (283, 2), (104, 2)],
    &[(283, 5)],
    &[(104, 3), (283, 3)],
    &[(270, 3), (283, 3)],
    &[(269, 3), (363, 1)],
    &[(68, 3), (365, 2), (265, 1)],
    &[(267, 3), (365, 3), (263, 1)],
    &[(365, 3), (104, 2)],
    &[(367, 3), (363, 1), (270, 1)],
    &[(369, 3), (365, 2), (298, 1)],
    &[(370, 3), (263, 2), (363, 1)],
    &[(374, 3), (262, 2), (363, 1)],
];
const UPGRADE_PLANK_IDS: &[u16] = &[80, 81, 82, 83, 84];
const UPGRADE_STONE_IDS: &[u16] = &[3, 6, 8, 9, 11, 118];
// END GENERATED UPGRADE DATA

/// A single legal material edge with an immutable source-derived price.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Upgrade {
    pub(crate) id: u16,
    pub(crate) needs: &'static [(u16, u16)],
}
impl Upgrade {
    fn matches(want: u16, id: u16) -> bool {
        match want {
            UPGRADE_PLANK => UPGRADE_PLANK_IDS.contains(&id),
            UPGRADE_STONE => UPGRADE_STONE_IDS.contains(&id),
            _ => want == id,
        }
    }
    pub(crate) fn have(bag: &Bag, want: u16) -> u32 {
        bag.iter().filter(|&&(id, _)| id != 0 && id < TOOL && Self::matches(want, id))
            .map(|&(_, n)| u32::from(n)).sum()
    }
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
    /// Derive branches from the persisted HPR3 ID. Retain kind, handle and gem;
    /// reject unregistered IDs, terminal materials and special starter variants.
    /// No per-gear graph copies or dynamic allocation, even in the menu.
    pub(crate) fn upgrade_options(&self, id: u16) -> impl Iterator<Item = Upgrade> + '_ {
        let (edges, prices, base, stride): (&[u16], &[usize], u16, u16) =
            if self.tools.contains_key(&id) {
                let x = id - TOOL;
                let kind = usize::from(x / 2048);
                let head = usize::from(x % 2048 / 96);
                match (HEAD_NEXT.get(head), HEAD_PRICE.get(kind)) {
                    (Some(edges), Some(prices)) => (*edges, prices.as_slice(), id - head as u16 * 96, 96),
                    _ => (&[], &[], 0, 0),
                }
            } else if self.armor.contains_key(&id) {
                let x = id - ARMOR;
                let slot = usize::from(x / 64);
                let made = usize::from(x % 64);
                let graph = if slot == 5 { &SHIELD_NEXT } else { &GUARD_NEXT };
                match (graph.get(made), GUARD_PRICE.get(slot)) {
                    (Some(edges), Some(prices)) => (*edges, prices.as_slice(), id - made as u16, 1),
                    _ => (&[], &[], 0, 0),
                }
            } else { (&[], &[], 0, 0) };
        edges.iter().filter_map(move |&to| {
            let target = base + to * stride;
            if !(self.tools.contains_key(&target) || self.armor.contains_key(&target)) { return None; }
            let needs = UPGRADE_PRICES[*prices.get(usize::from(to))?];
            Some(Upgrade { id: target, needs })
        })
    }
    pub(crate) fn upgrade_name(&self, want: u16) -> &str {
        match want {
            UPGRADE_PLANK => "Any planks",
            UPGRADE_STONE => "Any stone",
            _ => self.items.get(usize::from(want)).map_or("Unknown ingredient", |i| i.name.as_str()),
        }
    }
    /// Pure transaction plan. No insertion, because the original object is
    /// replaced in its own bag or worn slot. A full bag is therefore allowed.
    pub(crate) fn upgrade(&self, bag: &Bag, source: Stack, target: u16) -> Option<(Bag, Stack)> {
        if !self.valid_stack(source) { return None; }
        let edge = self.upgrade_options(source.0).find(|edge| edge.id == target)?;
        let output = (target, self.items.get(usize::from(target))?.max);
        if !self.valid_stack(output) { return None; }
        let mut next = *bag;
        for &(want, count) in edge.needs {
            let mut left = count;
            for slot in next.iter_mut().rev() {
                if slot.0 == 0 || slot.0 >= TOOL || !Upgrade::matches(want, slot.0) { continue; }
                let take = left.min(slot.1);
                left -= take;
                slot.1 -= take;
                if slot.1 == 0 { *slot = (0, 0); }
                if left == 0 { break; }
            }
            if left != 0 { return None; }
        }
        Some((next, output))
    }
    pub fn valid_stack(&self, (id, n): Stack) -> bool {
        if id == 0 { return n == 0; }
        n > 0 && self.items.get(id as usize).is_some_and(|item| !item.name.is_empty() && n <= item.max)
            && (id < TOOL || self.tools.contains_key(&id) || self.armor.contains_key(&id))
    }
    pub fn add(&self, bag: &mut Bag, stack: Stack) -> bool {
        self.insert(bag, stack, true) == 0
    }
    // Insert ordinary stacks in existing-stack/empty-slot order (Java Bag.add).
    // Atomic callers must preflight the entire amount: harvest, craft and loot
    // cannot leave partial rewards on failure. Bulk storage explicitly opts out.
    fn insert(&self, slots: &mut [Stack], (id, mut n): Stack, atomic: bool) -> u16 {
        if n == 0 {
            return 0;
        }
        if id == 0 || self.items.get(id as usize).is_none_or(|item| item.max == 0 || item.name.is_empty()) {
            return n;
        }
        if id >= TOOL {
            if self.valid_stack((id, n))
                && let Some(s) = slots.iter_mut().find(|s| s.0 == 0)
            {
                *s = (id, n);
                return 0;
            }
            return n;
        }
        let cap = self.items[id as usize].max;
        if atomic {
            let room: u32 = slots.iter().map(|&(i, count)| {
                if i == id { u32::from(cap.saturating_sub(count)) }
                else if i == 0 { u32::from(cap) } else { 0 }
            }).sum();
            if room < u32::from(n) { return n; }
        }
        for want in [id, 0] {
            for slot in &mut *slots {
                if slot.0 == want {
                    let take = n.min(cap.saturating_sub(slot.1));
                    if take == 0 { continue; }
                    *slot = (id, slot.1 + take);
                    n -= take;
                    if n == 0 {
                        return 0;
                    }
                }
            }
        }
        n
    }
    /// Move as much as fits, keeping leftovers in their original slot.
    /// Forged gear's count encodes remaining uses, not quantity: move it whole.
    pub(crate) fn move_partial(&self, source: &mut Stack, dest: &mut [Stack]) -> u32 {
        let (id, n) = *source;
        if id == 0 || !self.valid_stack(*source) { return 0; }
        let left = self.insert(dest, *source, false);
        *source = if left == 0 { (0, 0) } else { (id, left) };
        if id >= TOOL { u32::from(left == 0) } else { u32::from(n - left) }
    }
    // HPR3 encodes the original Type ordinal in the tool ID and Wear.Slot
    // ordinal in the armor ID. Original rarity is not stored for forged gear.
    fn sort_key(&self, (id, n): Stack) -> (u8, u16, std::cmp::Reverse<u16>) {
        let (group, kind) = match id {
            ARMOR.. => (1, (id - ARMOR) / 64),
            TOOL..ARMOR => (0, (id - TOOL) / 2048),
            279 => (2, id), // PESO
            303..=316 => (3, id), // Items.BOOK0 + Spell ordinal
            289 | 326..=337 => (4, id), // TONIC and Brew.BREW0 + ordinal
            _ if self.items[id as usize].heal != 0. || self.items[id as usize].stamina != 0. => (5, id),
            256.. => (6, id),
            _ => (7, id),
        };
        // Durability is not quantity. Preserve equal-kind gear order, as in
        // Java's stable sort of equal-rarity, single-object stacks.
        (group, kind, std::cmp::Reverse(if id >= TOOL { 1 } else { n }))
    }
    /// Compact and sort a bag subsection or chest without heap allocation.
    /// Commit only if every valid input stack fits; preserve gear separately.
    pub(crate) fn sort_slots(&self, slots: &mut [Stack]) -> bool {
        if slots.len() > 36 { return false; }
        let mut scratch = [(0, 0); 36];
        let next = &mut scratch[..slots.len()];
        for &s in slots.iter() {
            if !self.valid_stack(s) { return false; }
            if s.0 != 0 && self.insert(next, s, false) != 0 { return false; }
        }
        let used = next.iter().position(|s| s.0 == 0).unwrap_or(next.len());
        // Stable insertion sort: at most 36 elements, no allocation, not a frame loop.
        for i in 1..used {
            let mut j = i;
            let key = self.sort_key(next[i]);
            while j > 0 && self.sort_key(next[j - 1]) > key {
                next.swap(j - 1, j);
                j -= 1;
            }
        }
        if slots == next { return false; }
        slots.copy_from_slice(next);
        true
    }
    /// Original shift transfer between hotbar and backpack: first empty
    /// destination, no swap, no stack merge. Keep the source if full.
    pub(crate) fn quick_move(&self, bag: &mut Bag, i: usize) -> bool {
        if i >= bag.len() || bag[i].0 == 0 || !self.valid_stack(bag[i]) { return false; }
        let mut range = if i < 9 { 9..36 } else { 0..9 };
        if let Some(j) = range.find(|&j| bag[j] == (0, 0)) {
            bag.swap(i, j);
            true
        } else { false }
    }
    /// Refill only a hand emptied by a successful gameplay consumption.
    /// Search backpack in slot order; replacement tools may differ in material
    /// but must be the same original Type. No automatic inventory-menu refill.
    pub(crate) fn refill(&self, bag: &mut Bag, i: usize, previous: u16) -> bool {
        if i >= 9 || previous == 0 || bag[i] != (0, 0) { return false; }
        let is_tool = self.tools.contains_key(&previous);
        let same = |id| {
            if is_tool {
                self.tools.contains_key(&id) && (id - TOOL) / 2048 == (previous - TOOL) / 2048
            } else { previous < TOOL && id == previous }
        };
        if let Some(j) = (9..36).find(|&j| same(bag[j].0) && self.valid_stack(bag[j])) {
            bag.swap(i, j);
            true
        } else { false }
    }
    /// Up to the original Java bulk limit. Each craft is atomic; never consume
    /// ingredients for output that cannot fit. No dropped-output subsystem yet.
    pub(crate) fn craft_many(&self, bag: &Bag, recipe: &Recipe, bench: bool, limit: u16) -> (Bag, u16) {
        let mut next = *bag;
        let mut made = 0;
        for _ in 0..limit.min(99) {
            let Some(trial) = self.craft(&next, recipe, bench) else { break; };
            next = trial;
            made += 1;
        }
        (next, made)
    }
    pub fn craft(&self, bag: &Bag, recipe: &Recipe, bench: bool) -> Option<Bag> {
        if recipe.bench && !bench {
            return None;
        }
        let mut next = *bag;
        for (count, ids) in &recipe.needs {
            let mut left = *count;
            for slot in next.iter_mut().rev() {
                if slot.0 != 0 && slot.0 < TOOL && ids.contains(&slot.0) {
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

#[test]
#[ignore = "requires hp.Rules"]
fn inventory_sort_refill_and_quick_move() {
    let r = Rules::load();
    let cap = r.items[80].max;
    let alternate_pick = tool_id([0, 1, 0, 0]);
    let axe = tool_id([1, 0, 0, 0]);
    let mut bag = [(0, 0); 36];
    bag[0] = (80, 1);
    bag[1] = (TOOL, 1);
    bag[2] = (81, 1);
    bag[9] = (80, cap - 1);
    bag[10] = (80, 2);
    bag[11] = (axe, 4);
    bag[12] = (alternate_pick, 8);
    bag[13] = (TOOL, 3);
    bag[14] = (ARMOR, 5);
    bag[15] = (280, 1);
    bag[16] = (256, 5);
    let hotbar = bag[..9].to_vec();
    assert!(r.sort_slots(&mut bag[9..]));
    assert_eq!(&bag[..9], hotbar.as_slice());
    assert_eq!(&bag[9..17], &[(alternate_pick, 8), (TOOL, 3), (axe, 4), (ARMOR, 5), (280, 1), (256, 5), (80, cap), (80, 1)]);
    assert!(!r.sort_slots(&mut bag[9..]));
    assert!(r.quick_move(&mut bag, 2));
    assert_eq!(bag[17], (81, 1));
    assert!(r.quick_move(&mut bag, 17));
    assert_eq!(bag[2], (81, 1));
    bag[0] = (0, 0);
    assert!(r.refill(&mut bag, 0, 80));
    assert_eq!(bag[0], (80, cap));
    bag[1] = (0, 0);
    assert!(r.refill(&mut bag, 1, TOOL));
    assert_eq!(bag[1], (alternate_pick, 8));
    assert_eq!(bag[9], (0, 0));
    assert!(!r.refill(&mut bag, 1, TOOL));
    assert!(!r.refill(&mut bag, 17, 80));
    let mut full = [(80, cap); 36];
    assert!(!r.quick_move(&mut full, 0));
    assert_eq!(full, [(80, cap); 36]);
    let mut invalid = [(0, 0), (80, 1), (0, 1)];
    let before = invalid;
    assert!(!r.sort_slots(&mut invalid));
    assert_eq!(invalid, before);
}

#[test]
#[ignore = "requires hp.Rules"]
fn bulk_craft_limits_and_atomic_output() {
    let r = Rules::load();
    let recipe = Recipe { output: (80, 4), bench: false, needs: vec![(1, vec![85])] };
    let mut bag = [(0, 0); 36];
    bag[35] = (85, 99);
    bag[34] = (85, 2);
    let (next, made) = r.craft_many(&bag, &recipe, false, 1000);
    assert_eq!(made, 99);
    assert_eq!(next.iter().filter(|s| s.0 == 85).map(|s| u32::from(s.1)).sum::<u32>(), 2);
    assert_eq!(next.iter().filter(|s| s.0 == 80).map(|s| u32::from(s.1)).sum::<u32>(), 396);
    let cap = r.items[80].max;
    let mut blocked = [(81, r.items[81].max); 36];
    blocked[0] = (80, cap - 4);
    blocked[35] = (85, 3);
    let (next, made) = r.craft_many(&blocked, &recipe, false, 99);
    assert_eq!(made, 1);
    assert_eq!(next[0], (80, cap));
    assert_eq!(next[35], (85, 2));
    let bench = Recipe { bench: true, ..recipe };
    assert_eq!(r.craft_many(&bag, &bench, false, 99), (bag, 0));
    assert_eq!(r.craft_many(&bag, &bench, true, 0), (bag, 0));
    let gear = Recipe { output: (80, 1), bench: false, needs: vec![(1, vec![TOOL])] };
    let mut bag = [(0, 0); 36];
    bag[0] = (TOOL, 2);
    assert_eq!(r.craft_many(&bag, &gear, false, 99), (bag, 0));
}

#[test]
fn upgrade_tables_are_bounded_and_disjoint() {
    for (graph, cap) in [(&HEAD_NEXT[..], 17), (&GUARD_NEXT[..], 25), (&SHIELD_NEXT[..], 25)] {
        for (from, edges) in graph.iter().enumerate() {
            assert!(edges.len() <= 4);
            for (i, &to) in edges.iter().enumerate() {
                assert!(usize::from(to) < cap && usize::from(to) != from);
                assert!(!edges[..i].contains(&to));
            }
        }
    }
    for &price in &UPGRADE_PRICES {
        assert!(!price.is_empty() && price.len() <= 5);
        for (i, &(want, n)) in price.iter().enumerate() {
            assert!(n > 0 && (want < TOOL || matches!(want, UPGRADE_PLANK | UPGRADE_STONE)));
            assert!(price[..i].iter().all(|&(other, _)| other != want));
            // Canonical upgrade needs do not overlap ingredient groups.
            assert!(price[..i].iter().all(|&(other, _)| !Upgrade::matches(other, want) && !Upgrade::matches(want, other)));
        }
    }
}

#[test]
#[ignore = "requires hp.Rules"]
fn upgrade_every_registered_edge() {
    let rules = Rules::load();
    assert_eq!(rules.dimensions, [18, 17, 10, 6]);
    assert_eq!(rules.materials, 25);
    let mut count = 0;
    for &id in rules.tools.keys().chain(rules.armor.keys()) {
        let source = (id, 1);
        assert!(rules.valid_stack(source));
        for edge in rules.upgrade_options(id) {
            count += 1;
            if id < ARMOR {
                assert_eq!((id - TOOL) / 2048, (edge.id - TOOL) / 2048);
                assert_eq!((id - TOOL) % 2048 % 96, (edge.id - TOOL) % 2048 % 96);
            } else {
                assert_eq!((id - ARMOR) / 64, (edge.id - ARMOR) / 64);
            }
            let mut bag = [(85, 1); 36];
            bag[0] = source;
            for (i, &(want, n)) in edge.needs.iter().enumerate() {
                let item = match want { UPGRADE_PLANK => 84, UPGRADE_STONE => 118, _ => want };
                bag[i + 1] = (item, n);
                assert!(rules.valid_stack(bag[i + 1]));
            }
            let (next, output) = rules.upgrade(&bag, source, edge.id).unwrap();
            assert_eq!(output, (edge.id, rules.items[usize::from(edge.id)].max));
            assert!(rules.valid_stack(output));
            assert_eq!(next[0], source); // caller replaces in place, no extra slot used
            assert!(next[1..=edge.needs.len()].iter().all(|&s| s == (0, 0)));
            assert_eq!(next[edge.needs.len() + 1..], bag[edge.needs.len() + 1..]);
            let mut missing = bag;
            missing[1] = (85, 1);
            assert!(rules.upgrade(&missing, source, edge.id).is_none());
            assert!(rules.upgrade(&bag, (id, 0), edge.id).is_none());
            assert!(rules.upgrade(&bag, source, id).is_none());
        }
    }
    let heads = HEAD_NEXT.iter().map(|e| e.len()).sum::<usize>() * 18 * 10 * 6;
    let guards = GUARD_NEXT.iter().map(|e| e.len()).sum::<usize>() * 5
        + SHIELD_NEXT.iter().map(|e| e.len()).sum::<usize>();
    assert_eq!(count, heads + guards);
    for &(id, _) in &rules.starter { assert_eq!(rules.upgrade_options(id).count(), 0); }
    assert_eq!(rules.upgrade_options(u16::MAX).count(), 0);
    assert_eq!(rules.upgrade_options(80).count(), 0);
}
