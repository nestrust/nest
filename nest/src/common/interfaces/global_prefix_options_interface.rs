//! Port path for upstream `packages/common/interfaces/global-prefix-options.interface`.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GlobalPrefixOptions<T = String> {
    pub exclude: Vec<T>,
}
