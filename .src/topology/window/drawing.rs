//! A publisher's reusable drawing plan, owned by its existing window.

use super::Window;
use crate::snapshot::Beneath;
use crate::topology::{TopologyNode, relate::Member};

impl Window {
    /// Members drawn from current records with an unchanged shape reused.
    /// Scope, roles, membership and Subscription changes invalidate the plan.
    pub fn members(
        &mut self,
        beneath: &Beneath<'_>,
        root: &str,
        members: &[Member],
    ) -> Vec<TopologyNode> {
        self.drawing.members(beneath, root, members)
    }
}
