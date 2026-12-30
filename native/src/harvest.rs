//! Original Harvest.above and cactus removal, planned before publication.
//! Loot remains direct-to-inventory in the native client; no loose drops yet.
use crate::{journal::Edit, world::World};
use glam::IVec3;

fn supported(id: u8, plant: bool) -> bool {
    // hp.Props.is covers these registered IDs (including Home and Den).
    let prop = matches!(id, 128..=175 | 181..=251 | 254..=255);
    let hangs = matches!(id, 140 | 141 | 166 | 168 | 181..=188 | 197);
    (plant && !matches!(id, 61 | 63 | 67)) || matches!(id, 75 | 76) || (prop && !hangs)
}

pub(crate) struct Removal {
    pub edits: Vec<Edit>,
    // Original words for additional drops, excluding the primary and door mate.
    pub rewards: Vec<u16>,
}
fn extend_column(base: &[Edit], root: IVec3, cactus: bool,
    word: impl Fn(IVec3) -> Option<u16>, plant: impl Fn(u16) -> bool) -> Option<Removal> {
    let mut edits = base.to_vec();
    let mut rewards = Vec::new();
    // A paired door is one item; start above the topmost removed cell.
    let top = base.iter().map(|(p, _)| p.y).max()?;
    let mut cactus = cactus;
    for y in top + 1..512 {
        let p = IVec3::new(root.x, y, root.z);
        let v = word(p)?;
        if v == 0 || !(cactus && v as u8 == 38 || supported(v as u8, plant(v))) { break; }
        cactus &= v as u8 == 38;
        edits.push((p, 0));
        rewards.push(v);
    }
    Some(Removal { edits, rewards })
}
pub(crate) fn removal(w: &World, p: IVec3) -> Option<Removal> {
    let v = w.word(p)?;
    if matches!(v as u8, 0 | 21 | 30 | 31) { return None; }
    let base = crate::doors::removal(w, p)?;
    extend_column(base.edits(), p, v as u8 == 38, |q| w.word(q), |v| {
        w.ray_rules.as_ref().map_or_else(|| matches!(v as u8, 50..=74 | 176..=180), |r| r.plant_id(v))
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_support_classification() {
        let expected=include_str!("../tools/support_fixtures.txt");
        for (id,line) in expected.lines().enumerate() {
            let id=id as u8;
            let plant=matches!(id,50..=74|176..=180);
            assert_eq!(supported(id,plant),line=="1","id {id}");
        }
        assert_eq!(expected.lines().count(),256);
    }
    #[test]
    fn supports_stop_at_hanging_props_and_solid_blocks() {
        let p = IVec3::new(-1, 100, -32);
        let plan = extend_column(&[(p,0)],p,false,|q| Some(match q.y {
            101 => 75, 102 => 132 | 0x8000, 103 => 51, 104 => 140, 105 => 76, _ => 0,
        }),|v| v as u8 == 51).unwrap();
        assert_eq!(plan.edits.len(),4);
        assert_eq!(plan.rewards,[75,132|0x8000,51]);
        for id in [61,63,67,140,141,166,168,181,188,197] {
            assert!(!supported(id, matches!(id,61|63|67)));
        }
        assert!(!supported(80,false));
        assert!(supported(255,false));
    }
    #[test]
    fn cactus_and_door_cascades_are_bounded_and_ordered() {
        let p = IVec3::new(31, 508, 31);
        let plan=extend_column(&[(p,0)],p,true,|_|Some(38),|_|false).unwrap();
        assert_eq!(plan.edits.len(),4);
        assert_eq!(plan.rewards,[38;3]);
        let plan=extend_column(&[(p,0),(p+IVec3::Y,0)],p,false,|q|Some(if q.y==510{76}else{0}),|_|false).unwrap();
        assert_eq!(plan.edits.len(),3);
        assert_eq!(plan.rewards,[76]);
        assert!(extend_column(&[(p,0)],p,false,|_|None,|_|false).is_none());
    }
}
