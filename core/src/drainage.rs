//! Where water goes from a resting point: the search of Rivers.next. By ItzAngel90, from the native port.
use std::{cmp::Ordering, collections::{BinaryHeap, HashMap}};

pub(crate) const MAX_POPPED: usize = 420;
const MAX_VISITED: usize = 1 + 8 * MAX_POPPED;
pub(crate) const WORDS: usize = 5 + 2 * MAX_POPPED;
type Point = [i32; 2];

#[derive(Clone, Copy)]
struct Node {
    point: Point,
    parent: usize,
}
#[derive(Clone, Copy)]
struct Candidate {
    point: Point,
    height: f32,
    index: usize,
}
impl Ord for Candidate {
    fn cmp(&self, other: &Self) -> Ordering {
        // Java orders ascending by height, then signed x, then signed z.
        // Both heights are finite; +0/-0 compare equal in the original.
        other.height.partial_cmp(&self.height).unwrap()
            .then_with(|| other.point.cmp(&self.point))
    }
}
impl PartialOrd for Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}
impl PartialEq for Candidate {
    fn eq(&self, other: &Self) -> bool { self.cmp(other) == Ordering::Equal }
}
impl Eq for Candidate {}

/// Scratch is reusable across searches; at most 3361 points can be discovered.
/// The output is [success, flooded, goal_x, goal_z, path_len, x,z ...].
/// Failure (nonfinite height) publishes no partial path. Unused output words are unspecified.
#[derive(Default)]
pub struct Search {
    nodes: Vec<Node>,
    visited: HashMap<Point, usize>,
    open: BinaryHeap<Candidate>,
    reverse: Vec<Point>,
}
impl Search {
    pub(crate) fn run(&mut self, start: Point, mut height: impl FnMut(Point) -> f32,
                      out: &mut [i32; WORDS]) {
        out[0] = 0;
        self.nodes.clear(); self.visited.clear(); self.open.clear(); self.reverse.clear();
        let h0 = height(start);
        if !h0.is_finite() { return; }
        self.nodes.push(Node { point: start, parent: 0 });
        self.visited.insert(start, 0);
        self.open.push(Candidate { point: start, height: h0, index: 0 });
        let h0 = f64::from(h0);
        let mut popped = 0;
        let mut goal = 0;
        while popped < MAX_POPPED {
            let Some(current) = self.open.pop() else { break; };
            let h = f64::from(current.height);
            if h < h0 - 0.04 { goal = current.index; break; }
            if h > h0 + 11.0 { break; }
            popped += 1;
            for dz in -1i32..=1 {
                for dx in -1i32..=1 {
                    if dx == 0 && dz == 0 { continue; }
                    let point = [current.point[0].wrapping_add(dx), current.point[1].wrapping_add(dz)];
                    // Original marks on discovery, not when popped. Parent must not change.
                    if let std::collections::hash_map::Entry::Vacant(entry) = self.visited.entry(point) {
                        let h = height(point);
                        if !h.is_finite() { return; }
                        let index = self.nodes.len();
                        debug_assert!(index < MAX_VISITED);
                        entry.insert(index);
                        self.nodes.push(Node { point, parent: current.index });
                        self.open.push(Candidate { point, height: h, index });
                    }
                }
            }
        }
        let mut cursor = goal;
        while cursor != 0 {
            let node = self.nodes[cursor];
            self.reverse.push(node.point);
            cursor = node.parent;
        }
        debug_assert!(self.reverse.len() <= MAX_POPPED);
        out[1] = popped as i32 - 1;
        let target = self.nodes[goal].point;
        out[2] = target[0]; out[3] = target[1]; out[4] = self.reverse.len() as i32;
        for (pair, point) in out[5..].chunks_exact_mut(2).zip(self.reverse.iter().rev()) {
            pair.copy_from_slice(point);
        }
        out[0] = 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn height(mode: i32, seed: i32, point: Point, start: Point) -> f32 {
        let x = point[0].wrapping_sub(start[0]);
        let z = point[1].wrapping_sub(start[1]);
        let mut h = (point[0] as u32).wrapping_mul(0x9e3779b9)
            ^ (point[1] as u32).wrapping_mul(0x85ebca6b) ^ seed as u32;
        h ^= h >> 16; h = h.wrapping_mul(0x7feb352d); h ^= h >> 15;
        match mode {
            0 => 120., // flat plateau: exact 420-pop cap and tie ordering
            1 => if x == 0 && z == 0 { 120. } else { 132. },
            2 => 120. + x as f32 * 0.125 + z as f32 * 0.0625,
            3 => 120. + (h % 33) as f32 * 0.25,
            4 => if x == 8 && z == -5 { 119. } else { 120. + (x.abs().max(z.abs()) % 3) as f32 * 0.25 },
            5 => if x == -9 && z == 6 { 119. } else { 120. + (x.abs()+z.abs()) as f32 * 0.125 },
            6 => if x == 1 && z == 1 { 119.96875 } else if x == 2 && z == 2 { 119.9375 } else { 120. },
            _ => if h & 1 == 0 { 0. } else { -0. },
        }
    }
    #[test]
    fn original_java_search_paths() {
        let mut search = Search::default();
        let mut out = [0; WORDS];
        let mut cases = 0;
        for line in include_str!("../tests/drainage_search_fixtures.txt").lines() {
            let mut p = line.split_whitespace();
            let mode: i32 = p.next().unwrap().parse().unwrap();
            let seed: i32 = p.next().unwrap().parse().unwrap();
            let start = [p.next().unwrap().parse().unwrap(), p.next().unwrap().parse().unwrap()];
            let expected: Vec<i32> = p.map(|v| v.parse().unwrap()).collect();
            search.run(start, |q| height(mode, seed, q, start), &mut out);
            assert_eq!(out[0], 1);
            let count = out[4] as usize;
            assert_eq!(&out[1..5 + 2 * count], expected.as_slice(), "fixture {cases}");
            cases += 1;
        }
        assert_eq!(cases, 256);
    }
    #[test]
    fn invalid_height_clears_success_and_reuse() {
        let mut search = Search::default(); let mut out = [0; WORDS];
        search.run([0,0], |_| 120., &mut out); assert_eq!(&out[..5], &[1,419,0,0,0]);
        search.run([0,0], |p| if p == [0,0] { 120. } else { f32::NAN }, &mut out);
        assert_eq!(out[0], 0);
        search.run([0,0], |p| 120. + p[0] as f32, &mut out);
        assert_eq!(&out[..7], &[1,0,-1,-1,1,-1,-1]);
    }
}
