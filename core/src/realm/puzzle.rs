//! What can be done in the deep places. A puzzle is a list of small numbers, its state, and things to use that change them. The game asks for
//! every use, and the solver walks through all of it before a place is built: a layout nobody could finish is never used.
use crate::gen_rng::Rng;
use std::collections::HashMap;

pub type State = Vec<u8>;
/// The gate to the goal, the shortcut back, a room nobody has to see.
pub const GOAL: i32 = 1;
pub const BACK: i32 = 2;
pub const EXTRA: i32 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Do {
    /// The lever that opens the shortcut from the inside.
    Back,
    /// Something to read.
    Clue(u8),
    // Crypt
    Bell(u8),
    // Abbey
    Turn(u8),
    Reset,
    // Mint
    Sluice,
    Die,
    Press,
    Slot,
    Weight,
    // Refuge
    Archive,
    Pumps,
    Vault,
    Reader,
    Pump,
    Actuator,
    // Emberworks
    Feed(u8),
    Bypass,
    Try(u8),
    Release,
    Vent,
    // White Signal
    Dial(u8),
}
/// Something to use, and the room it is in.
#[derive(Clone, Copy, Debug)]
pub struct Act {
    pub what: Do,
    pub room: usize,
    pub at: [i32; 3],
    /// Where one stands to use it.
    pub stand: [i32; 3],
}
#[derive(Clone, Debug)]
pub enum Kind {
    /// Which saint walks first, second and third; which relief each saint has; which relief hangs at which place in the loft.
    Crypt { walk: [u8; 3], relief: [u8; 3], loft: [u8; 3] },
    /// Both halves of the channels, and how the six elbows stand at first.
    Abbey { flip: [bool; 2], first: [u8; 6] },
    Mint,
    Refuge,
    /// The pressure that is needed.
    Ember { want: u8 },
    /// Quarters round from north for the three antennas, and how their dials stand at first.
    Signal { bearing: [u8; 3], first: [u8; 3] },
}
#[derive(Clone, Debug)]
pub struct Puzzle {
    pub kind: Kind,
}
pub const SAINTS: [&str; 3] = ["Harper", "Reader", "Lamplighter"];
pub const RELIEFS: [&str; 3] = ["bones", "beast", "clover"];
pub const SIGNS: [&str; 3] = ["Crown", "Wave", "Thorn"];
pub const WINDS: [&str; 4] = ["north", "east", "south", "west"];
pub const RATE: [u8; 3] = [2, 3, 4];
const LEAK: u8 = 1;

/// Sides of a tile: -x +x -z +z as bits.
const W: u8 = 1;
const E: u8 = 2;
const N: u8 = 4;
const S: u8 = 8;
/// The four ways an elbow can lie.
const ELBOW: [u8; 4] = [W | N, N | E, E | S, S | W];
/// Where the water ends up beyond the edge of a grid.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Beyond {
    On,
    Drain,
}
/// A tile: which sides are open, or the number of the elbow that lies there.
#[derive(Clone, Copy)]
enum Tile {
    Solid,
    Fixed(u8),
    Turns(usize),
    /// A basin that may fill: open to all sides.
    Basin,
}
use Tile::*;
/// The halves of the abbey by rows. The water enters the first at the left of the first row, and the second at the right of the second.
const GRID: [[[Tile; 3]; 3]; 2] = [
    [[Fixed(W | E), Fixed(W | E), Turns(0)], [Fixed(W | E), Fixed(S | W), Fixed(N | S)], [Solid, Turns(2), Turns(1)]],
    [[Turns(4), Fixed(W | E), Fixed(W | N)], [Turns(3), Fixed(W | E), Fixed(W | E | S)], [Solid, Basin, Turns(5)]],
];
const ENTER: [([i32; 2], u8); 2] = [([0, 0], W), ([2, 1], E)];
const RIGHT: [u8; 6] = [3, 0, 1, 1, 2, 0];
fn beyond(half: usize, x: i32, y: i32) -> Option<Beyond> {
    match (half, x, y) {
        (0, -1, 1) | (1, 2, -1) => Some(Beyond::On),
        (0, 1, 3) | (1, 3, 2) => Some(Beyond::Drain),
        _ => None,
    }
}
/// What the water does.
pub struct Flow {
    pub wet: [[[bool; 3]; 3]; 2],
    pub leak: bool,
    pub drain: [bool; 2],
    pub root: bool,
    /// It gets from the first half to the second.
    pub across: bool,
}
pub fn open_sides(half: usize, x: usize, y: usize, turn: &[u8]) -> u8 {
    match GRID[half][y][x] {
        Solid => 0,
        Fixed(m) => m,
        Turns(k) => ELBOW[turn[k] as usize & 3],
        Basin => W | E | N | S,
    }
}
pub fn elbow_at(half: usize, x: usize, y: usize) -> Option<usize> {
    if let Turns(k) = GRID[half][y][x] { Some(k) } else { None }
}
pub fn flow(turn: &[u8]) -> Flow {
    let mut f = Flow { wet: Default::default(), leak: false, drain: [false; 2], root: false, across: false };
    for half in 0..2 {
        if half == 1 && !f.across {
            break;
        }
        let ([x, y], from) = ENTER[half];
        let mut todo = vec![(x, y, from)];
        while let Some((x, y, from)) = todo.pop() {
            if !(0..3).contains(&x) || !(0..3).contains(&y) {
                match beyond(half, x, y) {
                    Some(Beyond::On) if half == 0 => f.across = true,
                    Some(Beyond::On) => f.root = true,
                    Some(Beyond::Drain) => f.drain[half] = true,
                    None => f.leak = true,
                }
                continue;
            }
            let m = open_sides(half, x as usize, y as usize, turn);
            if m & from == 0 {
                f.leak = true;
                continue;
            }
            let was = &mut f.wet[half][y as usize][x as usize];
            if std::mem::replace(was, true) || matches!(GRID[half][y as usize][x as usize], Basin) {
                continue;
            }
            for (bit, dx, dy, back) in [(W, -1, 0, E), (E, 1, 0, W), (N, 0, -1, S), (S, 0, 1, N)] {
                if m & bit != 0 && bit != from {
                    todo.push((x + dx, y + dy, back));
                }
            }
        }
    }
    f
}

/// What came of a use: the new state and what the hero is told.
pub struct Step {
    pub state: State,
    pub word: String,
    /// It did what it is there for.
    pub good: bool,
}
impl Puzzle {
    pub fn new(kind: crate::build::ids::Den, r: &mut Rng) -> Puzzle {
        use crate::build::ids::Den as D;
        let mut deal = |r: &mut Rng| {
            let mut l = [0u8, 1, 2];
            for i in (1..3).rev() {
                l.swap(i, r.n(i as i32 + 1) as usize);
            }
            l
        };
        let kind = match kind {
            D::Abbey => {
                let mut first = RIGHT;
                while first.iter().zip(RIGHT).filter(|(a, b)| **a != *b).count() < 4 || flow(&first).root {
                    first = std::array::from_fn(|_| r.n(4) as u8);
                }
                Kind::Abbey { flip: [r.n(2) == 0, r.n(2) == 0], first }
            },
            D::Mint => Kind::Mint,
            D::Refuge => Kind::Refuge,
            D::Ember => Kind::Ember { want: 5 + r.n(3) as u8 },
            D::Signal => {
                let bearing: [u8; 3] = std::array::from_fn(|_| r.n(4) as u8);
                Kind::Signal { bearing, first: bearing.map(|b| (b + 1 + r.n(3) as u8) & 3) }
            },
            _ => Kind::Crypt { walk: deal(r), relief: deal(r), loft: deal(r) },
        };
        Puzzle { kind }
    }
    pub fn start(&self) -> State {
        match &self.kind {
            // rung so far, open, back
            Kind::Crypt { .. } => vec![0, 0, 0],
            // open, back, elbows
            Kind::Abbey { first, .. } => [&[0, 0], &first[..]].concat(),
            // gate, back, sluice (0: east dry), die, token, counting room
            Kind::Mint => vec![0, 0, 0, 0, 0, 0],
            // vault, -, power to the archive, the pumps and the vault, may enter, drained
            Kind::Refuge => vec![0, 0, 0, 0, 0, 0, 0],
            // open, -, three feeds, bypass, two small valves
            Kind::Ember { .. } => vec![0, 0, 0, 0, 0, 1, 0, 0],
            // open, -, dials
            Kind::Signal { first, .. } => [&[0, 0], &first[..]].concat(),
        }
    }
    fn won(&self) -> usize {
        if matches!(self.kind, Kind::Crypt { .. }) { 1 } else { 0 }
    }
    /// The way to the goal stands open.
    pub fn done(&self, s: &[u8]) -> bool {
        s[self.won()] != 0
    }
    pub fn open(&self, s: &[u8], gate: i32) -> bool {
        match gate {
            GOAL => self.done(s),
            BACK => s[self.won() + 1] != 0,
            EXTRA => s[5] != 0,
            _ => true,
        }
    }
    /// Does this look like a state of this puzzle? What was saved may be damaged.
    pub fn sane(&self, s: &[u8]) -> bool {
        let n = self.start().len();
        s.len() == n
            && match self.kind {
                Kind::Crypt { .. } => s[0] < 4 && s[1..].iter().all(|&v| v < 2),
                Kind::Abbey { .. } | Kind::Signal { .. } => s[..2].iter().all(|&v| v < 2) && s[2..].iter().all(|&v| v < 4),
                _ => s.iter().all(|&v| v < 2),
            }
    }
    pub fn pressure(s: &[u8]) -> u8 {
        let sum: u8 = (0..3).map(|i| s[2 + i] * RATE[i]).sum();
        sum.saturating_sub(s[5] * LEAK)
    }
    /// What the prompt says.
    pub fn ask(&self, what: Do) -> String {
        match what {
            Do::Back => "pull the lever of the shortcut".into(),
            Do::Clue(_) => "look at it closely".into(),
            Do::Bell(k) => {
                let Kind::Crypt { loft, .. } = &self.kind else { return String::new() };
                format!("ring the bell with the {}", RELIEFS[loft[k as usize] as usize])
            },
            Do::Turn(_) => "turn the channel".into(),
            Do::Reset => "let the channels fall back".into(),
            Do::Sluice => "turn the sluice".into(),
            Do::Die => "take the stamped die".into(),
            Do::Press => "work the press".into(),
            Do::Slot => "put a token in the gate".into(),
            Do::Weight => "let down the counterweight".into(),
            Do::Archive => "switch the archive reader, 1 unit".into(),
            Do::Pumps => "switch the pumps, 2 units".into(),
            Do::Vault => "switch the vault motor, 1 unit".into(),
            Do::Reader => "ask the archive".into(),
            Do::Pump => "start the pumps".into(),
            Do::Actuator => "open the reserve vault".into(),
            Do::Feed(k) => format!("turn the feed rated {}", RATE[k as usize]),
            Do::Bypass => "turn the bypass".into(),
            Do::Try(k) => format!("turn the small valve rated {}", k + 1),
            Do::Release => "release the steam into the foundry".into(),
            Do::Vent => "vent the steam".into(),
            Do::Dial(k) => format!("turn the dial of the {}", SIGNS[k as usize]),
        }
    }
    pub fn act(&self, s: &[u8], what: Do) -> Step {
        let mut n = s.to_vec();
        let mut good = false;
        let over = self.done(s);
        let word: String = match (&self.kind, what) {
            (_, Do::Back) => {
                let k = self.won() + 1;
                good = n[k] == 0;
                n[k] = 1;
                if good { "Bars rise somewhere ahead. The short way back is open" } else { "The short way back is open already" }.into()
            },
            (_, Do::Clue(k)) => self.clue(s, k),

            (Kind::Crypt { walk, relief, loft }, Do::Bell(k)) => {
                let has = loft[k as usize];
                if over {
                    "The bell hums. The choir is open".into()
                } else if relief[walk[n[0] as usize] as usize] == has {
                    n[0] += 1;
                    good = true;
                    if n[0] == 3 {
                        n[1] = 1;
                        "The third arch lights up, and the bars of the choir rise".into()
                    } else {
                        format!("An arch lights up over the choir. {} of 3", n[0])
                    }
                } else {
                    n[0] = 0;
                    "A false note. The arches go dark: this saint does not walk here. Begin with the first in the procession".into()
                }
            },

            (Kind::Abbey { .. }, Do::Turn(k)) => {
                if over {
                    "The root holds the channel fast. The garden is open".into()
                } else {
                    let q = 2 + k as usize;
                    n[q] = (n[q] + 1) & 3;
                    let f = flow(&n[2..]);
                    if f.root && !f.leak && !f.drain[0] && !f.drain[1] {
                        n[0] = 1;
                        good = true;
                        "The root drinks. The bars of the garden rise".into()
                    } else if f.drain[0] || f.drain[1] {
                        "The water runs off through the grate".into()
                    } else if f.root {
                        "Water reaches the root, but some of it leaks away".into()
                    } else if f.across {
                        "The water runs on below the cloister, and stops in the west wing".into()
                    } else {
                        "The water stops in the east wing".into()
                    }
                }
            },
            (Kind::Abbey { first, .. }, Do::Reset) => {
                if over {
                    "The root holds the channels fast".into()
                } else {
                    n[2..].copy_from_slice(first);
                    "All channels in both wings turn back to where they were".into()
                }
            },

            (Kind::Mint, Do::Sluice) => {
                n[2] ^= 1;
                good = true;
                if n[2] == 1 { "The water runs from the west floor to the east floor" } else { "The water runs from the east floor to the west floor" }.into()
            },
            (Kind::Mint, Do::Die) => {
                if n[2] == 1 {
                    "The floor is under water. The sluice drains it".into()
                } else if n[3] == 1 {
                    "The rest is empty. You carry the die".into()
                } else {
                    n[3] = 1;
                    good = true;
                    "You take the stamped die. It fits a press, and the press stands on the west floor".into()
                }
            },
            (Kind::Mint, Do::Press) => {
                if n[2] == 0 {
                    "The press is under water. The sluice drains it".into()
                } else if n[4] == 1 {
                    "You have a token already".into()
                } else if n[3] == 0 {
                    "The press lacks its die. It was left on the east floor".into()
                } else {
                    n[4] = 1;
                    good = true;
                    "The press comes down. A gate token falls into your hand".into()
                }
            },
            (Kind::Mint, Do::Slot) => {
                if over {
                    "The strongroom is open".into()
                } else if n[4] == 0 {
                    "The slot takes a token of this mint. They were struck on the west floor".into()
                } else {
                    n[0] = 1;
                    good = true;
                    "The token drops, and the bars to the strongroom rise".into()
                }
            },
            (Kind::Mint, Do::Weight) => {
                good = n[5] == 0;
                n[5] = 1;
                if good { "A weight sinks in the wall. Somewhere a small door opens" } else { "The weight is down. The counting room is open" }.into()
            },

            (Kind::Refuge, Do::Archive | Do::Pumps | Do::Vault) => {
                let (k, name) = match what {
                    Do::Archive => (2, "archive reader"),
                    Do::Pumps => (3, "pumps"),
                    _ => (4, "vault motor"),
                };
                n[k] ^= 1;
                let load = n[2] + 2 * n[3] + n[4];
                if load > 2 {
                    n[k] = 0;
                    format!("Overload: the {name} would make {load} of 2 units. Switch something else off first")
                } else {
                    good = true;
                    format!("The {name} {} power. {load} of 2 units in use", if n[k] == 1 { "has" } else { "has no more" })
                }
            },
            (Kind::Refuge, Do::Reader) => {
                if n[5] == 1 {
                    "Authorization is on record".into()
                } else if n[2] == 0 {
                    "The reader is dark. The board in shelter control gives it power, 1 unit".into()
                } else {
                    n[5] = 1;
                    good = true;
                    "The archive finds your name on an empty line and puts it there. Authorization is on record and stays there".into()
                }
            },
            (Kind::Refuge, Do::Pump) => {
                if n[6] == 1 {
                    "The vault shaft is dry".into()
                } else if n[3] == 0 {
                    "The pumps are dead. The board in shelter control gives them power, 2 units".into()
                } else {
                    n[6] = 1;
                    good = true;
                    "The pumps shudder and run. The vault shaft is dry and stays dry".into()
                }
            },
            (Kind::Refuge, Do::Actuator) => {
                if over {
                    "The reserve vault is open".into()
                } else if n[5] == 0 || n[6] == 0 {
                    match (n[5], n[6]) {
                        (0, 0) => "Two lamps are dark: AUTHORIZATION and DRAINAGE",
                        (0, _) => "One lamp is dark: AUTHORIZATION. The archive reader is on the residential deck",
                        _ => "One lamp is dark: DRAINAGE. The pump room is on this deck",
                    }
                    .into()
                } else if n[4] == 0 {
                    "Both lamps burn, but the motor has no power, 1 unit".into()
                } else {
                    n[0] = 1;
                    good = true;
                    "The reserve vault grinds open. Far above, a second hatch unlocks".into()
                }
            },

            (Kind::Ember { want }, Do::Feed(_) | Do::Bypass) => {
                if over {
                    "The wheel is locked. The foundry has cooled".into()
                } else {
                    let k = if let Do::Feed(k) = what { 2 + k as usize } else { 5 };
                    n[k] ^= 1;
                    good = true;
                    let p = Self::pressure(&n);
                    format!("{} {}. The gauge shows {p}, the mark is at {want}{}", if k == 5 { "The leaking bypass is" } else { "The feed is" }, if n[k] == 1 { "open" } else { "shut" }, if n[5] == 1 { ". The bypass loses 1" } else { "" })
                }
            },
            (Kind::Ember { .. }, Do::Try(k)) => {
                n[6 + k as usize] ^= 1;
                good = true;
                format!("The small gauge shows {}: open valves add up", n[6] + 2 * n[7])
            },
            (Kind::Ember { want }, Do::Release) => {
                let p = Self::pressure(&n);
                if over {
                    "The foundry has cooled".into()
                } else if n[5] == 1 {
                    "The bypass leaks. Nothing holds until it is shut".into()
                } else if p < *want {
                    format!("Not enough: the gauge shows {p}, the mark is at {want}")
                } else if p > *want {
                    format!("Too much: the gauge shows {p}, the mark is at {want}. The valve lets nothing through. Shut a feed or vent")
                } else {
                    n[0] = 1;
                    good = true;
                    "Steam roars through the foundry. The slag turns black, and the bars rise".into()
                }
            },
            (Kind::Ember { .. }, Do::Vent) => {
                if over {
                    "There is nothing left to vent".into()
                } else {
                    n[2..5].fill(0);
                    good = true;
                    "The steam goes up the chimney. All feeds are shut".into()
                }
            },

            (Kind::Signal { bearing, .. }, Do::Dial(k)) => {
                if over {
                    "The array listens. The dial is locked".into()
                } else {
                    let q = 2 + k as usize;
                    n[q] = (n[q] + 1) & 3;
                    good = true;
                    let fits = (0..3).filter(|&i| n[2 + i] == bearing[i]).count();
                    let own = n[q] == bearing[k as usize];
                    if fits == 3 {
                        n[0] = 1;
                        "Three steady lights. The array hears something, and the signal archive opens".into()
                    } else {
                        format!("The {} looks {}. Its light is {}", SIGNS[k as usize], WINDS[n[q] as usize], if own { "steady" } else { "dark" })
                    }
                }
            },
            _ => return Step { state: n, word: "Nothing happens".into(), good: false },
        };
        Step { state: n, word, good }
    }
    fn clue(&self, s: &[u8], k: u8) -> String {
        match &self.kind {
            Kind::Crypt { walk, relief, .. } => {
                if k == 0 {
                    format!("Three saints walk in procession: the {} first, then the {}, the {} last", SAINTS[walk[0] as usize], SAINTS[walk[1] as usize], SAINTS[walk[2] as usize])
                } else {
                    let q = k as usize - 1;
                    format!("The {}. The stone behind the statue shows a {} relief, like one of the bells", SAINTS[q], RELIEFS[relief[q] as usize])
                }
            },
            Kind::Abbey { .. } => "A carved plan: water comes in at the east wing, runs below the cloister and through the west wing to the root in the garden. Nothing may leak, nothing may reach a grate".into(),
            Kind::Mint => "The last entry: die left on the east floor when the water rose. No die, no token; no token, no strongroom".into(),
            Kind::Refuge => format!("Two units of power are left. Authorization is {}, drainage is {}. What is done stays done when the power goes", if s[5] == 1 { "on record" } else { "missing" }, if s[6] == 1 { "complete" } else { "missing" }),
            Kind::Ember { want } => format!("The gauge shows {}. The gold mark is at {want}. Feeds rated 2, 3 and 4 add up, the leaking bypass takes 1 away", Self::pressure(s)),
            Kind::Signal { bearing, .. } => format!("The gold stone marks north. Seen from the middle, the Crown stands {}, the Wave {}, the Thorn {}", WINDS[bearing[0] as usize], WINDS[bearing[1] as usize], WINDS[bearing[2] as usize]),
        }
    }
}

/// Rooms and what joins them, for the solver.
pub struct Graph<'a> {
    pub rooms: usize,
    /// Two rooms and the gate between them.
    pub ties: &'a [(usize, usize, i32)],
    pub acts: &'a [Act],
    pub entry: usize,
    /// Where the reward is.
    pub goal: usize,
    /// The other way out, if there is one.
    pub exit: Option<usize>,
}
pub struct Solved {
    /// What to use, in this order, from the first state.
    pub way: Vec<Act>,
    /// Rooms and states a hero can be in.
    pub states: usize,
}
/// Walks through everything a hero can do. Fails when the goal cannot be reached, or when there is a place or a state from which it, and
/// the way out, cannot be reached any more.
pub fn solve(p: &Puzzle, g: &Graph) -> Result<Solved, String> {
    let mut ids: HashMap<(usize, State), usize> = HashMap::new();
    let mut l: Vec<(usize, State)> = vec![(g.entry, p.start())];
    let mut from: Vec<Option<(usize, Option<Act>)>> = vec![None];
    let mut back: Vec<Vec<u32>> = vec![vec![]];
    ids.insert(l[0].clone(), 0);
    let mut i = 0;
    while i < l.len() {
        let (room, s) = l[i].clone();
        let mut next: Vec<(usize, State, Option<Act>)> = vec![];
        for &(a, b, gate) in g.ties {
            if (a == room || b == room) && p.open(&s, gate) {
                next.push((a + b - room, s.clone(), None));
            }
        }
        for a in g.acts.iter().filter(|a| a.room == room) {
            let o = p.act(&s, a.what);
            if !p.sane(&o.state) {
                return Err(format!("{:?} leads to {:?}", a.what, o.state));
            }
            if o.state != s {
                // what is open stays open
                if (1..=3).any(|q| (q != EXTRA || matches!(p.kind, Kind::Mint)) && p.open(&s, q) && !p.open(&o.state, q)) {
                    return Err(format!("{:?} shuts a gate", a.what));
                }
                next.push((room, o.state, Some(*a)));
            }
        }
        for (room, s, by) in next {
            let n = l.len();
            let k = *ids.entry((room, s)).or_insert_with_key(|k| {
                l.push(k.clone());
                from.push(Some((i, by)));
                back.push(vec![]);
                n
            });
            back[k].push(i as u32);
        }
        i += 1;
        if i > 400_000 {
            return Err("too many states".into());
        }
    }
    let ways = |end: &dyn Fn(usize, &State) -> bool| {
        let mut can = vec![false; l.len()];
        let mut todo: Vec<usize> = (0..l.len()).filter(|&i| end(l[i].0, &l[i].1)).collect();
        todo.iter().for_each(|&i| can[i] = true);
        while let Some(i) = todo.pop() {
            for &j in &back[i] {
                if !std::mem::replace(&mut can[j as usize], true) {
                    todo.push(j as usize);
                }
            }
        }
        can
    };
    let mut ends: Vec<(&str, usize)> = vec![("the goal", g.goal), ("the way in", g.entry)];
    if let Some(e) = g.exit {
        ends.push(("the other way out", e));
    }
    for (name, room) in ends {
        let can = ways(&|r, s| r == room && p.done(s));
        if let Some(i) = can.iter().position(|c| !c) {
            return Err(format!("{name} is out of reach from room {} in state {:?}", l[i].0, l[i].1));
        }
    }
    for r in 0..g.rooms {
        if !l.iter().any(|q| q.0 == r) {
            return Err(format!("nobody gets to room {r}"));
        }
    }
    let mut at = l.iter().position(|(r, s)| *r == g.goal && p.done(s)).ok_or("no end")?;
    let mut way = vec![];
    while let Some((q, by)) = from[at] {
        way.extend(by);
        at = q;
    }
    way.reverse();
    Ok(Solved { way, states: l.len() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::ids::Den as D;
    #[test]
    fn water_runs() {
        let f = flow(&RIGHT);
        assert!(f.root && !f.leak && f.drain == [false; 2], "{} {} {:?} {}", f.root, f.leak, f.drain, f.across);
        // the only way it can be, and both grates can be reached
        let (mut ok, mut drain) = (0, [false; 2]);
        for n in 0..4096usize {
            let t: Vec<u8> = (0..6).map(|i| (n >> (2 * i) & 3) as u8).collect();
            let f = flow(&t);
            ok += i32::from(f.root && !f.leak && f.drain == [false; 2]);
            drain = [drain[0] | f.drain[0], drain[1] | f.drain[1]];
        }
        assert_eq!(ok, 1);
        assert_eq!(drain, [true; 2]);
    }
    /// A place whose prerequisite lies behind its own gate must be turned down.
    #[test]
    fn impossible_is_turned_down() {
        let p = Puzzle::new(D::Mint, &mut Rng::of(1));
        let act = |what, room| Act { what, room, at: [0; 3], stand: [0; 3] };
        let ties = [(0, 1, 0), (1, 2, GOAL)];
        let mut acts = vec![act(Do::Sluice, 0), act(Do::Die, 1), act(Do::Press, 1), act(Do::Slot, 1)];
        let g = |acts: &[Act]| solve(&p, &Graph { rooms: 3, ties: &ties, acts, entry: 0, goal: 2, exit: None }).map(|s| s.way.len());
        assert_eq!(g(&acts), Ok(4));
        acts[1].room = 2;
        assert!(g(&acts).is_err());
    }
}
