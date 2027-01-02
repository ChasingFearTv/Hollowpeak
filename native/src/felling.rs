//! hp.Harvest.fell. Collect both breadth-first traversals before publishing
//! anything. Unknown chunks defer a cut instead of leaving a partial tree.
use crate::{journal::Edit, world::World};
use glam::IVec3;
use std::collections::{HashSet, VecDeque};

#[derive(Debug)]
pub(crate) struct Tree {
    pub edits: Vec<Edit>,
    pub trunks: u16,
    pub fruit: u16,
    pub first_leaf: Option<u8>,
}
pub(crate) fn natural(v: u16) -> bool {
    v & 0x8000 == 0 && matches!(v as u8, 32..=37)
}
impl Tree {
    pub fn plan(w: &World, p: IVec3) -> Option<Self> {
        Self::collect(p, |q| w.word(q))
    }
    fn collect(p: IVec3, word: impl Fn(IVec3) -> Option<u16>) -> Option<Self> {
        let trunk = word(p)?;
        if !natural(trunk) {
            return None;
        }
        let mut queue = VecDeque::from([p]);
        let mut seen = HashSet::from([p]);
        let mut edits = Vec::new();
        while edits.len() < 700 {
            let Some(c) = queue.pop_front() else { break };
            edits.push((c, 0));
            for x in -1..=1 {
                for y in -1..=1 {
                    for z in -1..=1 {
                        let q = c + IVec3::new(x, y, z);
                        let d = q - p;
                        if q.y < p.y || q.y >= 512 || d.x * d.x + d.z * d.z > 81 {
                            continue;
                        }
                        let v = word(q)?;
                        if natural(v) && v as u8 == trunk as u8 && seen.insert(q) {
                            queue.push_back(q)
                        }
                    }
                }
            }
        }
        let trunks = edits.len();
        let mut leaves: VecDeque<_> = edits.iter().map(|&(q, _)| (q, 0)).collect();
        let mut fruit = 0;
        let mut first_leaf = None;
        while edits.len() - trunks < 5000 {
            let Some((c, depth)) = leaves.pop_front() else {
                break;
            };
            if depth >= 6 {
                continue;
            }
            for delta in [
                IVec3::X,
                IVec3::NEG_X,
                IVec3::Y,
                IVec3::NEG_Y,
                IVec3::Z,
                IVec3::NEG_Z,
            ] {
                let q = c + delta;
                if !(1..512).contains(&q.y) {
                    continue;
                }
                let id = word(q)? as u8;
                if matches!(id, 40..=49 | 61 | 67) && seen.insert(q) {
                    fruit += u16::from(id == 67);
                    first_leaf.get_or_insert(id);
                    edits.push((q, 0));
                    leaves.push_back((q, depth + 1));
                }
            }
        }
        Some(Self {
            edits,
            trunks: trunks as u16,
            fruit,
            first_leaf,
        })
    }
}

#[test]
fn diagonal_canopy_and_player_logs() {
    let p = IVec3::new(-1, 99, 31);
    let t = Tree::collect(p, |q| {
        let d = q - p;
        Some(match (d.x, d.y, d.z) {
            (0, -1..=1, 0) | (1, 2, 1) => 32,
            (1, 3, 1) => 32 | 0x8000,
            (2, 2, 1) => 33,
            (1, 2, 2..=7) => 40,
            (1, 2, 8) => 44,
            (1, 3, 2) => 67,
            _ => 0,
        })
    })
    .unwrap();
    assert_eq!(
        (t.trunks, t.fruit, t.edits.len(), t.first_leaf),
        (3, 1, 10, Some(40))
    );
    assert!(!natural(38));
    assert!(Tree::collect(p, |q| (q == p).then_some(32)).is_none());
}
