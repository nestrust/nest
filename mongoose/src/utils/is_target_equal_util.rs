//! Port map for upstream `lib/utils/is-target-equal-util.ts`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetHost {
    pub target: String,
}

pub fn isTargetEqual(a: &str, b: &str) -> bool {
    a == b
}
