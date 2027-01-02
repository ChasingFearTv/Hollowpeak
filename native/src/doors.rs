//! Original two-cell door encoding from hp.Player.placeHeld / Harvest.door.
//! Plans contain every affected cell before persistence or world publication.
use crate::{journal::Edit, world::World};
use glam::{IVec3, Vec3};
pub(crate) const DOOR: u8 = 77;
const OPEN: u16 = 4 << 8;
const UPPER: u16 = 8 << 8;
#[derive(Clone, Copy, Debug)]
pub(crate) struct Plan {
    edits: [Edit; 2],
    len: usize,
}
impl Plan {
    fn one(p: IVec3, word: u16) -> Self {
        Self { edits: [(p, word), (IVec3::ZERO, 0)], len: 1 }
    }
    fn pair(p: IVec3, word: u16, q: IVec3, other: u16) -> Self {
        Self { edits: [(p, word), (q, other)], len: 2 }
    }
    pub(crate) fn edits(&self) -> &[Edit] { &self.edits[..self.len] }
}
pub(crate) fn door_word(d: Vec3) -> u16 {
    let dir = if d.x.abs() > d.z.abs() { if d.x > 0. { 0 } else { 1 } }
        else if d.z < 0. { 3 } else { 2 };
    u16::from(DOOR) | (dir << 8)
}
pub(crate) fn placement(w: &World, p: IVec3, word: u16, blocked: impl Fn(IVec3) -> bool) -> Option<Plan> {
    // Keep the current native empty-cell placement policy. Both door cells
    // are preflighted, including the original build-height limit.
    let free = |q: IVec3| w.can_edit(q) && q.y < 511 && w.word(q) == Some(0) && !blocked(q);
    if word == 0 || !free(p) { return None; }
    if word as u8 != DOOR { return Some(Plan::one(p, word)); }
    let q = p + IVec3::Y;
    if !free(q) { return None; }
    let lower = u16::from(DOOR) | (word & 0x0300);
    Some(Plan::pair(p, lower, q, lower | UPPER))
}
fn mate(w: &World, p: IVec3, word: u16) -> Option<(IVec3, u16)> {
    let q = p + if word & UPPER == 0 { IVec3::Y } else { -IVec3::Y };
    let other = w.word(q)?;
    // Protect unrelated adjacent doors in old worlds. Repair a matching pair's
    // open state together even if earlier versions left their flags divergent.
    (other as u8 == DOOR && (other ^ word) & UPPER != 0
        && (other ^ word) & 0x0300 == 0 && w.can_edit(q)).then_some((q, other))
}
pub(crate) fn removal(w: &World, p: IVec3) -> Option<Plan> {
    let word = w.word(p)?;
    if word == 0 || !w.can_edit(p) { return None; }
    if word as u8 == DOOR && let Some((q, _)) = mate(w, p, word) {
        return Some(Plan::pair(p, 0, q, 0));
    }
    Some(Plan::one(p, 0))
}
/// Reject a door action if any newly occupied panel intersects a living body.
/// The upstream Java version can slide one occupant aside; the native safety
/// subset deliberately refuses instead of moving an actor without qualification.
pub(crate) fn panel_clear(w: &World, plan: &Plan, bodies: impl IntoIterator<Item=(glam::DVec3, glam::DVec3)>) -> bool {
    let Some(table) = &w.collision else { return false; };
    for (lo, hi) in bodies {
        if !lo.is_finite() || !hi.is_finite() || !lo.cmplt(hi).all() { return false; }
        if plan.edits().iter().any(|&(p,v)| crate::collision::intersects(p, table.boxes(v), lo, hi)) { return false; }
    }
    true
}
pub(crate) fn toggle(w: &World, p: IVec3) -> Option<(Plan, bool)> {
    let word = w.word(p)?;
    if word as u8 != DOOR || !w.can_edit(p) { return None; }
    let open = word & OPEN == 0;
    let change = |v: u16| (v & !OPEN) | if open { OPEN } else { 0 };
    let plan = if let Some((q, other)) = mate(w, p, word) {
        Plan::pair(p, change(word), q, change(other))
    } else { Plan::one(p, change(word)) };
    Some((plan, open))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Chunk, Key};
    fn world() -> World {
        let mut w = World { chunks: Default::default(), solid_ids: [0; 256],
            collision: None, ray_rules: None, start: Vec3::ZERO };
        w.chunks.insert(Key::new(-1, -1), Chunk { cells: vec![0;32*32*512],
            density: vec![-128;32*32*512], bio: [0;1024], farm:false });
        w
    }
    fn apply(w: &mut World, plan: Plan) {
        for &(p, word) in plan.edits() { assert!(w.edit(p, word)); }
    }
    #[test]
    fn original_door_words_and_complete_interaction() {
        let mut w=world(); let p=IVec3::new(-1,120,-32); let q=p+IVec3::Y;
        for (d, dir) in [(Vec3::X,0),(Vec3::NEG_X,1),(Vec3::Z,2),(Vec3::NEG_Z,3)] {
            let word=door_word(d); assert_eq!(word,77|(dir<<8));
            let plan=placement(&w,p,word,|_|false).unwrap();
            assert_eq!(plan.edits(),&[(p,word),(q,word|UPPER)]);
            apply(&mut w,plan);
            let (plan,open)=toggle(&w,q).unwrap(); assert!(open); apply(&mut w,plan);
            assert_eq!(w.word(p),Some(word|OPEN)); assert_eq!(w.word(q),Some(word|OPEN|UPPER));
            let (plan,open)=toggle(&w,p).unwrap(); assert!(!open); apply(&mut w,plan);
            let plan=removal(&w,q).unwrap(); assert_eq!(plan.edits().len(),2); apply(&mut w,plan);
            assert_eq!(w.word(p),Some(0)); assert_eq!(w.word(q),Some(0));
        }
    }
    #[test]
    fn original_java_door_action_oracle() {
        let mut w=world();let p=IVec3::new(-1,120,-32);let q=p+IVec3::Y;
        for line in include_str!("../tools/door_fixtures.txt").lines() {
            let row:Vec<u16>=line.split_whitespace().map(|x|x.parse().unwrap()).collect();
            assert_eq!(row.len(),5);
            assert!(w.edit(p,row[0]));assert!(w.edit(q,row[1]));
            let (plan,_)=toggle(&w,if row[2]==0 {p}else{q}).unwrap();
            apply(&mut w,plan);
            assert_eq!(w.word(p),Some(row[3]));assert_eq!(w.word(q),Some(row[4]));
        }
    }
    #[test]
    fn new_panel_rejects_occupants_in_either_half() {
        use glam::DVec3;
        let mut w=world(); let p=IVec3::new(-1,120,-32); let q=p+IVec3::Y;
        let panel=[[0.,0.,0.,1.,1.,0.16]];
        let data=crate::collision::fixture(&[&[],&panel], |v| u16::from(v as u8==DOOR && v & OPEN != 0));
        w.collision=Some(crate::collision::CollisionTable::read(&mut &data[..]).unwrap());
        w.edit(p,77); w.edit(q,77|UPPER);
        let (plan,_)=toggle(&w,p).unwrap();
        let origin=p.as_dvec3();
        for y in [0.1,1.1] {
            let lo=origin+DVec3::new(0.3,y,0.05);
            assert!(!panel_clear(&w,&plan,[(lo,lo+DVec3::splat(0.1))]));
        }
        let lo=origin+DVec3::new(0.3,0.1,0.5);
        assert!(panel_clear(&w,&plan,[(lo,lo+DVec3::splat(0.1))]));
        assert_eq!(w.word(p),Some(77)); assert_eq!(w.word(q),Some(77|UPPER));
    }
    #[test]
    fn refuses_partial_placement_and_preserves_unrelated_neighbors() {
        let mut w=world(); let p=IVec3::new(-1,120,-32); let q=p+IVec3::Y;
        assert!(placement(&w,p,77,|v|v==q).is_none());
        assert!(placement(&w,IVec3::new(p.x,510,p.z),77,|_|false).is_none());
        assert!(placement(&w,p+IVec3::X,77,|_|false).is_none());
        assert!(w.edit(q,80)); assert!(placement(&w,p,77,|_|false).is_none());
        assert!(w.edit(p,77)); assert!(w.edit(q,77|0x0100|UPPER));
        let plan=removal(&w,p).unwrap(); assert_eq!(plan.edits(),&[(p,0)]);
        apply(&mut w,plan); assert_eq!(w.word(q),Some(77|0x0100|UPPER));
    }
}
