pub use nest_common::contracts::route_conflict_kind::RouteConflictKind;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteConflict {
    pub winner: usize,
    pub shadowed: usize,
    pub kind: RouteConflictKind,
    pub path: String,
}

/// Upstream public name; retain the native RouteConflictKind spelling.
pub type ConflictKind = RouteConflictKind;

impl RouteConflict {
    /// The conflict keeps compact indices to preserve the native API. Resolve
    /// both original descriptors against the same route snapshot on demand.
    pub fn routes<'a>(
        &self,
        routes: &'a [super::resolved_route_interface::ResolvedRoute],
    ) -> Option<(
        &'a super::resolved_route_interface::ResolvedRoute,
        &'a super::resolved_route_interface::ResolvedRoute,
    )> {
        Some((routes.get(self.winner)?, routes.get(self.shadowed)?))
    }
}
