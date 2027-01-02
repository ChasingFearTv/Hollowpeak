use crate::bag::{Bag, Rules, Stack, TOOL};

#[derive(Default, Clone, Debug, PartialEq)]
pub struct Container {
    pub slots: [Stack; 27],
    pub furnace: bool,
    pub burn: f32,
    pub work: f32,
    pub maximum: f32,
}
impl Container {
    pub fn encode(&self, b: &mut [u8]) {
        for (&(id, n), c) in self.slots.iter().zip(b.as_chunks_mut::<4>().0.iter_mut()) {
            c[..2].copy_from_slice(&id.to_le_bytes());
            c[2..].copy_from_slice(&n.to_le_bytes());
        }
        for (c, v) in b[108..].as_chunks_mut::<4>().0.iter_mut().zip([
            self.burn,
            self.work,
            if self.furnace { self.maximum } else { -1. },
        ]) {
            c.copy_from_slice(&v.to_le_bytes())
        }
    }
    pub fn decode(b: &[u8]) -> std::io::Result<Self> {
        if b.len() != 120 { return Err(std::io::ErrorKind::InvalidData.into()); }
        let mut s = Self::default();
        for (slot, c) in s.slots.iter_mut().zip(b.as_chunks::<4>().0.iter()) {
            *slot = (
                u16::from_le_bytes([c[0], c[1]]),
                u16::from_le_bytes([c[2], c[3]]),
            )
        }
        let mut floats = b[108..]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c));
        s.burn = floats.next().unwrap();
        s.work = floats.next().unwrap();
        let max = floats.next().unwrap();
        if !s.burn.is_finite() || !s.work.is_finite() || !max.is_finite()
            || s.burn < 0. || !(0. ..1.).contains(&s.work)
            || (max < 0. && max != -1.)
            || (max >= 0. && s.burn > max)
            || (max < 0. && (s.burn != 0. || s.work != 0.))
            || (max >= 0. && s.slots[3..].iter().any(|&v| v != (0,0)))
        { return Err(std::io::ErrorKind::InvalidData.into()); }
        s.furnace = max >= 0.;
        s.maximum = max.max(0.);
        Ok(s)
    }
    pub fn occupied(&self) -> bool {
        self.slots.iter().any(|s| s.0 != 0)
    }
    /// Original Ease.all: visit source slots in order, even after a partial move.
    pub(crate) fn take_all(&mut self, bag: &mut Bag, r: &Rules) -> u32 {
        if self.furnace { return 0; }
        self.slots.iter_mut().map(|s| r.move_partial(s, bag)).sum()
    }
    /// Original Ease.stow for one open chest. Protect the hotbar and forged gear;
    /// only deposit item types already represented in that chest.
    pub(crate) fn stow_matching(&mut self, bag: &mut Bag, r: &Rules) -> u32 {
        if self.furnace { return 0; }
        let mut moved = 0;
        for s in &mut bag[9..] {
            if s.0 != 0 && s.0 < TOOL && self.slots.iter().any(|q| q.0 == s.0) {
                moved += r.move_partial(s, &mut self.slots);
            }
        }
        moved
    }
    /// Original shift-deposit routing. Furnaces accept only compatible input
    /// or fuel, never swap an incompatible stack or write to output.
    pub(crate) fn quick_store(&mut self, source: &mut Stack, r: &Rules) -> u32 {
        if source.0 == 0 || !r.valid_stack(*source) { return 0; }
        if !self.furnace { return r.move_partial(source, &mut self.slots); }
        let id = source.0;
        let fuel = r.fuel.contains_key(&id);
        let smelt = id < TOOL && r.smelt.contains_key(&id);
        let i = if fuel && (!smelt || self.slots[0].0 != 0 && self.slots[0].0 != id) { 1 }
            else if smelt { 0 } else { return 0; };
        r.move_partial(source, &mut self.slots[i..i + 1])
    }
    pub fn transfer(&mut self, i: usize, hand: &mut Stack, right: bool, r: &Rules) -> bool {
        let slot = &mut self.slots[i];
        if self.furnace
            && hand.0 != 0
            && match i {
                0 => !r.smelt.contains_key(&hand.0),
                1 => !r.fuel.contains_key(&hand.0),
                _ => true,
            }
        {
            return false;
        }
        if hand.0 == 0 || hand.0 >= TOOL || slot.0 != 0 && slot.0 != hand.0 {
            std::mem::swap(hand, slot);
            return true;
        }
        let take = (if right { 1 } else { hand.1 }).min(r.items[hand.0 as usize].max - slot.1);
        *slot = (hand.0, slot.1 + take);
        hand.1 -= take;
        if hand.1 == 0 {
            hand.0 = 0
        }
        take > 0
    }
    // Game.smelt at base perks. Return whether a stack changed.
    pub fn tick(&mut self, r: &Rules, dt: f32) -> bool {
        let [input, fuel, out, ..] = &mut self.slots;
        let to = r.smelt.get(&input.0).copied().unwrap_or(0);
        let can = to != 0 && (out.0 == 0 || out.0 == to && out.1 < r.items[to as usize].max);
        self.burn = (self.burn - dt).max(0.);
        let mut changed = false;
        let spend = |s: &mut Stack| {
            s.1 -= 1;
            if s.1 == 0 {
                s.0 = 0
            }
        };
        if can
            && self.burn <= 0.
            && let Some(n) = r.fuel.get(&fuel.0)
        {
            self.maximum = *n as f32 * 4.;
            self.burn = self.maximum;
            spend(fuel);
            changed = true;
        }
        if can && self.burn > 0. {
            self.work += dt / 3.4;
            if self.work >= 1. {
                self.work = 0.;
                *out = (to, out.1 + 1);
                spend(input);
                changed = true
            }
        } else {
            self.work = (self.work - dt).max(0.)
        }
        changed
    }
}

#[test]
#[ignore = "requires hp.Rules"]
fn smelting_and_storage() {
    let r = Rules::load();
    let mut c = Container {
        furnace: true,
        ..Default::default()
    };
    let mut ore = (258, 2);
    let mut stick = (256, 2);
    assert!(!c.transfer(1, &mut ore, false, &r));
    assert!(c.transfer(0, &mut ore, false, &r));
    assert!(c.transfer(1, &mut stick, true, &r));
    assert_eq!(stick, (256, 1));
    assert!(c.tick(&r, 0.1));
    for _ in 0..35 {
        c.tick(&r, 0.1);
    }
    assert_eq!(c.slots[..3], [(258, 1), (0, 0), (261, 1)]);
    let mut bytes = [0; 120];
    c.encode(&mut bytes);
    assert_eq!(c, Container::decode(&bytes).unwrap());
    for _ in 0..30 {
        c.tick(&r, 0.1);
    }
    assert_eq!((c.burn, c.work), (0., 0.));
    let mut chest = Container::default();
    let mut tool = (TOOL, 78);
    assert!(chest.transfer(26, &mut tool, true, &r));
    assert_eq!(tool, (0, 0));
    assert_eq!(chest.slots[26], (TOOL, 78));
}

#[test]
fn reject_malformed_container_record() {
    let mut bytes = [0;120];
    Container::default().encode(&mut bytes);
    assert!(Container::decode(&bytes[..119]).is_err());
    assert!(Container::decode(&bytes).is_ok());
    bytes[108..112].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(Container::decode(&bytes).is_err());
    bytes[108..112].copy_from_slice(&0f32.to_le_bytes());
    bytes[112..116].copy_from_slice(&1.1f32.to_le_bytes());
    assert!(Container::decode(&bytes).is_err());
    bytes[112..116].copy_from_slice(&0f32.to_le_bytes());
    bytes[116..120].copy_from_slice(&5f32.to_le_bytes());
    bytes[12] = 1;
    assert!(Container::decode(&bytes).is_err());
}

#[test]
#[ignore = "requires hp.Rules"]
fn bulk_storage_partial_and_gear() {
    let r = Rules::load();
    let cap = r.items[80].max;
    let mut bag = [(81, 1); 36];
    bag[0] = (80, cap - 2);
    bag[1] = (TOOL, 10);
    let mut chest = Container::default();
    chest.slots[..4].copy_from_slice(&[(80, 5), (TOOL, 20), (80, 1), (crate::bag::ARMOR, 15)]);
    assert_eq!(chest.take_all(&mut bag, &r), 2);
    assert_eq!(bag[0], (80, cap));
    assert_eq!(chest.slots[..4], [(80, 3), (TOOL, 20), (80, 1), (crate::bag::ARMOR, 15)]);
    bag[2] = (0, 0);
    bag[3] = (0, 0);
    assert_eq!(chest.take_all(&mut bag, &r), 5);
    assert_eq!(bag[2], (80, 4));
    assert_eq!(bag[3], (TOOL, 20));
    assert_eq!(chest.slots[3], (crate::bag::ARMOR, 15));
    // 4 planks and one tool move in source order; the later plank merges.
    // Tool counts remain distinct, and a full bag cannot take the armor.
    bag[4] = (0, 0);
    assert_eq!(chest.take_all(&mut bag, &r), 1);
    assert_eq!(bag[4], (crate::bag::ARMOR, 15));
    assert!(!chest.occupied());

    let mut chest = Container { slots: [(81, 1); 27], ..Default::default() };
    chest.slots[0] = (80, cap - 2);
    bag[9] = (80, 5);
    bag[10] = (256, 1);
    bag[11] = (TOOL, 30);
    bag[12] = (crate::bag::ARMOR, 12);
    let hotbar = bag[..9].to_vec();
    // All other backpack slots contain matching 81s; they fit in chest stacks.
    let expected_81 = bag[13..].iter().map(|s| u32::from(s.1)).sum::<u32>();
    assert_eq!(chest.stow_matching(&mut bag, &r), 2 + expected_81);
    assert_eq!(&bag[..9], hotbar.as_slice());
    assert_eq!(bag[9..13], [(80, 3), (256, 1), (TOOL, 30), (crate::bag::ARMOR, 12)]);
    assert_eq!(chest.slots[0], (80, cap));
    assert_eq!(chest.stow_matching(&mut bag, &r), 0);
    chest.furnace = true;
    let before = (bag, chest.clone());
    assert_eq!(chest.take_all(&mut bag, &r), 0);
    assert_eq!(chest.stow_matching(&mut bag, &r), 0);
    assert_eq!((bag, chest), before);
}

#[test]
#[ignore = "requires hp.Rules"]
fn quick_store_furnace_routes_and_partial_capacity() {
    let r = Rules::load();
    let mut c = Container { furnace: true, ..Default::default() };
    let mut ore = (258, 4);
    assert_eq!(c.quick_store(&mut ore, &r), 4);
    assert_eq!(c.slots[0], (258, 4));
    assert_eq!(ore, (0, 0));
    let cap = r.items[257].max;
    c.slots[1] = (257, cap - 1);
    let mut coal = (257, 3);
    assert_eq!(c.quick_store(&mut coal, &r), 1);
    assert_eq!(coal, (257, 2));
    assert_eq!(c.slots[1], (257, cap));
    let before = c.clone();
    let mut different_ore = (259, 3);
    assert_eq!(c.quick_store(&mut different_ore, &r), 0);
    let mut gear = (TOOL, 3);
    assert_eq!(c.quick_store(&mut gear, &r), 0);
    assert_eq!(c, before);
    assert_eq!(different_ore, (259, 3));
    assert_eq!(gear, (TOOL, 3));
    assert_eq!(c.slots[2], (0, 0));
    c.furnace = false;
    assert_eq!(c.quick_store(&mut gear, &r), 1);
    assert_eq!(c.slots[2], (TOOL, 3));
    assert_eq!(gear, (0, 0));
}
