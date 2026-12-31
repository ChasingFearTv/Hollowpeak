use crate::build::plan::{Gen, Plan};
use crate::build::sites::Site;
use crate::world::Cell;
use std::sync::Arc;
/// What the game knows about a ruin.
pub struct Ruin {
    pub site: Arc<Site>,
}
impl Gen<'_> {
    pub fn ruined(&mut self, _k: Cell) -> Option<Plan> {
        None
    }
}
