//! Harvest.grow. Only planted saplings tick, and only while resident.
use crate::{
    journal::Edit,
    world::{Key, World, index, key},
};
use glam::IVec3;
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(crate) struct Garden {
    seed: i32,
    planted: HashMap<Key, HashMap<IVec3, u16>>,
    dirty: HashSet<IVec3>,
}
impl Garden {
    pub fn new(seed: i32) -> Self {
        Self {
            seed,
            ..Default::default()
        }
    }
    fn random(&self, p: IVec3, salt: i32) -> f64 {
        crate::world_hash::hash(self.seed ^ salt, p.x, p.y, p.z)
    }
    pub fn changed(&mut self, p: IVec3, id: u16) {
        if id as u8 == 64 {
            let time = 150 + (self.random(p, 1) * 120.) as u16;
            self.planted.entry(key(p)).or_default().insert(p, time);
        } else if let Some(group) = self.planted.get_mut(&key(p)) {
            group.remove(&p);
            if group.is_empty() {
                self.planted.remove(&key(p));
            }
        }
        self.dirty.remove(&p);
    }
    pub fn restore(&mut self, p: IVec3, t: u16) -> bool {
        let Some(v) = self.planted.get_mut(&key(p)).and_then(|g| g.get_mut(&p)) else {
            return false;
        };
        if t > *v {
            return false;
        }
        *v = t;
        true
    }
    pub fn pending(&self) -> Vec<(IVec3, u16)> {
        self.dirty
            .iter()
            .map(|&p| (p, self.planted[&key(p)][&p]))
            .collect()
    }
    pub fn saved(&mut self) {
        self.dirty.clear()
    }
    pub fn tick(&mut self, w: &World) -> Vec<Edit> {
        if self.planted.is_empty() {
            return Vec::new();
        }
        let mut ready = Vec::new();
        for k in w.chunks.keys() {
            if let Some(group) = self.planted.get_mut(k) {
                for (&p, t) in group {
                    if *t > 0 {
                        *t -= 1;
                        self.dirty.insert(p);
                    }
                    if *t == 0 && w.get(p) == 64 {
                        ready.push(p)
                    }
                }
            }
        }
        // Deterministic conflict order and one tree per second even after reload.
        ready.sort_unstable_by_key(|p| p.to_array());
        for p in ready {
            let bio = w.chunks[&key(p)].bio[index(p) / 512];
            let kind = match bio {
                1 => 3,
                2 => 1,
                3 => 5,
                7..=9 => 4,
                _ if self.random(p, 2) < 1. / 3. => 3,
                _ => 0,
            };
            let seed = (self.random(p, 3) * 1_000_000.) as i32;
            let mut cells = HashMap::new();
            let mut loaded = true;
            crate::trees::grow(kind, seed, &mut |d, id| {
                let q = p + IVec3::from_array(d);
                if !(1..512).contains(&q.y) {
                    return;
                }
                let Some(v) = w.word(q) else {
                    loaded = false;
                    return;
                };
                let old = cells.get(&q).copied().unwrap_or(v);
                if q == p
                    || old == 0
                    || w.ray_rules.as_ref().is_some_and(|r| r.plant_id(old))
                    || (matches!(old as u8, 40..=49) && matches!(id, 32..=38))
                {
                    cells.insert(q, id as u16);
                }
            });
            if loaded {
                let mut edits: Vec<_> = cells.into_iter().collect();
                edits.sort_unstable_by_key(|(q, _)| q.to_array());
                return edits;
            }
        }
        Vec::new()
    }
}

#[test]
#[ignore = "requires forest fixture"]
fn grow_reload_both_modes() {
    use crate::journal::Journal;
    let path = std::env::temp_dir().join(format!("hp-garden-{}.save", std::process::id()));
    for survival in [false, true] {
        let state = survival.then_some([0; 168]);
        let mut w = World::decode(&std::fs::read("target/forest.hp1").unwrap()).unwrap();
        let p = IVec3::new(95, 433, 95);
        w.chunks.get_mut(&key(p)).unwrap().bio[index(p) / 512] = 7;
        w.edit(p, 64);
        w.edit(p + IVec3::Y, 80);
        let mut j = Journal::load(&path, 1337, state).unwrap();
        j.append(p, 64).unwrap();
        let seconds = j.garden.planted[&key(p)][&p];
        assert!((150..270).contains(&seconds));
        for _ in 0..seconds - 1 {
            assert!(j.garden.tick(&w).is_empty())
        }
        j.save_garden().unwrap();
        drop(j);
        let mut j = Journal::load(&path, 1337, state).unwrap();
        let missing = key(p + IVec3::X);
        let chunk = w.chunks.remove(&missing).unwrap();
        assert!(j.garden.tick(&w).is_empty());
        w.chunks.insert(missing, chunk);
        let tree = j.garden.tick(&w);
        assert!(tree.len() > 10 && tree.contains(&(p, 34)));
        assert!(tree.iter().all(|&(q, _)| q != p + IVec3::Y));
        j.batch(&tree, state.map(|s| (s, [(0, 0); 6]))).unwrap();
        drop(j);
        let j = Journal::load(&path, 1337, state).unwrap();
        for &(q, id) in &tree {
            assert_eq!(j.edits[&key(q)][&index(q)], id)
        }
        assert!(j.garden.planted.is_empty());
        drop(j);
        std::fs::remove_file(&path).unwrap();
    }
}
