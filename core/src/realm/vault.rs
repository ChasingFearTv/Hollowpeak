use crate::build::plan::{Gen, Plan};
use crate::build::sites::Den;
use std::sync::Arc;
impl Gen<'_> {
    pub fn vault(&mut self, _s: Arc<Den>) -> Option<Plan> {
        None
    }
}
