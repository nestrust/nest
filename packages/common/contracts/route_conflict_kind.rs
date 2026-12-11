#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteConflictKind {
    Duplicate,
    Shadow,
}
