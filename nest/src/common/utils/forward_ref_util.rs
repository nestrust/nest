//! Source: nestjs-upstream/packages/common/utils/forward-ref.util.ts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForwardRef<T> {
    pub value: T,
}

pub fn forward_ref<T>(value: T) -> ForwardRef<T> {
    ForwardRef { value }
}
