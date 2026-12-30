//! Small native subset of the original Home furniture interactions.
//! IDs follow the immutable registration order in hp.Home; other roles remain
//! explicitly unimplemented rather than pretending all furniture is identical.
pub(crate) fn bed(id: u8) -> bool { matches!(id, 111 | 209 | 240) }
pub(crate) fn cook(id: u8) -> bool { matches!(id, 109 | 199 | 203 | 243) }
pub(crate) fn looks(id: u8) -> bool { matches!(id, 211 | 248) }
// Original Props.ANVIL; Home.as leaves this ID unchanged.
pub(crate) fn anvil(id: u8) -> bool { id == 128 }
#[test]
fn original_home_role_mapping() {
    for id in 0..=u8::MAX {
        let expected=include_str!("../tools/home_roles.txt").lines().nth(id as usize).unwrap();
        assert_eq!(bed(id),expected=="bed");
        assert_eq!(cook(id),expected=="cook");
        assert_eq!(looks(id),expected=="looks");
        assert_eq!(anvil(id), id == 128);
    }
}
