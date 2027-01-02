//! hp.Harvest.wake and the water branch of Harvest.update.
use crate::{journal::Edit, world::World};
use glam::IVec3;
use std::collections::{HashSet, VecDeque};
const SIDE: [IVec3; 4] = [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z];
const WATER: u16 = 30;
const LIMIT: usize = 160;

#[derive(Default)]
pub struct Flow {
    elapsed: f32,
    queue: VecDeque<(IVec3, u8)>,
}
impl Flow {
    pub fn wake(&mut self, w: &World, p: IVec3) {
        if w.get(p + IVec3::Y) == 30 {
            self.queue.push_back((p, 0))
        } else if SIDE.iter().any(|&d| w.get(p + d) == 30) {
            self.queue.push_back((p, 1))
        }
    }
    pub fn advance(&mut self, w: &World, dt: f32) -> Vec<Edit> {
        self.elapsed += dt;
        if self.elapsed <= 0.16 || self.queue.is_empty() {
            return Vec::new();
        }
        self.elapsed = 0.;
        let count = self.queue.len().min(LIMIT);
        let mut changed = HashSet::with_capacity(count);
        let mut edits = Vec::with_capacity(count);
        // Match Java's immediately visible writes without publishing anything
        // before the journal has acknowledged this wave.
        let cell = |q: IVec3, changed: &HashSet<IVec3>| {
            if changed.contains(&q) {
                return Some(WATER);
            }
            if q.y < 1 {
                return None;
            }
            w.word(q)
        };
        let open = |v: Option<u16>| {
            v.is_some_and(|v| v == 0 || w.ray_rules.as_ref().is_some_and(|r| r.plant_id(v)))
        };
        for _ in 0..count {
            let (p, distance) = self.queue.pop_front().unwrap();
            if !open(cell(p, &changed)) {
                continue;
            }
            changed.insert(p);
            edits.push((p, WATER));
            let down = p - IVec3::Y;
            let below = cell(down, &changed);
            if open(below) {
                self.queue.push_back((down, 0))
            } else if below != Some(WATER) && distance < 6 {
                for d in SIDE {
                    let q = p + d;
                    if open(cell(q, &changed)) {
                        self.queue.push_back((q, distance + 1))
                    }
                }
            }
        }
        edits
    }
}

#[test]
#[ignore = "requires forest fixture"]
fn bounded_flow() {
    let mut w = World::decode(&std::fs::read("target/forest.hp1").unwrap()).unwrap();
    let p = IVec3::new(95, 421, 95);
    for x in -8..=8 {
        for z in -8..=8 {
            assert!(w.edit(p + IVec3::new(x, -1, z), 3));
            assert!(w.edit(p + IVec3::new(x, 0, z), 0));
        }
    }
    let mut f = Flow::default();
    w.edit(p + 2 * IVec3::Y, WATER);
    f.wake(&w, p + IVec3::Y);
    assert!(f.advance(&w, 0.15).is_empty());
    let edits = f.advance(&w, 0.02);
    assert_eq!(edits, [(p + IVec3::Y, WATER)]);
    for (q, v) in edits {
        w.edit(q, v);
    }
    let mut total = 0;
    for _ in 0..14 {
        let edits = f.advance(&w, 0.17);
        assert!(edits.len() <= LIMIT);
        total += edits.len();
        for (q, v) in edits {
            assert!(w.edit(q, v))
        }
    }
    assert_eq!(total, 85);
    assert_eq!(w.get(p + 6 * IVec3::X), 30);
    assert_eq!(w.get(p + 7 * IVec3::X), 0);
    assert!(f.queue.is_empty());
    for _ in 0..203 {
        f.queue.push_back((p, 0));
    }
    assert!(f.advance(&w, 0.17).is_empty());
    assert_eq!(f.queue.len(), 43);
}
