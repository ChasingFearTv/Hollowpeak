//! Stable near-to-far chunk order. Opaque geometry benefits from early depth;
//! transparent water is drawn in reverse. This is chunk-level ordering, not
//! per-triangle transparency sorting. No per-frame heap allocation.
use std::cmp::Ordering;
pub fn compare(a: (f32, i32, i32), b: (f32, i32, i32)) -> Ordering {
    a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)).then_with(|| a.2.cmp(&b.2))
}
#[test]
fn stable_order_includes_distance_ties() {
    let mut a = [(4., 1, 0), (1., 0, 1), (4., -1, 0), (0., 0, 0), (1., 0, -1)];
    a.sort_unstable_by(|a,b| compare(*a,*b));
    assert_eq!(a, [(0.,0,0),(1.,0,-1),(1.,0,1),(4.,-1,0),(4.,1,0)]);
    let mut b = a; b.reverse(); b.sort_unstable_by(|a,b| compare(*a,*b));
    assert_eq!(a,b);
}
