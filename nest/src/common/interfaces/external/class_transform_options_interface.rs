//! Port path for upstream `packages/common/interfaces/external/class-transform-options.interface`.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClassTransformOptions {
    pub groups: Vec<String>,
    pub version: Option<String>,
}
