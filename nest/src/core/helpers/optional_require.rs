//! Source: nestjs-upstream/packages/core/helpers/optional-require.ts.

pub fn optional_require<T, E>(loader_fn: impl FnOnce() -> Result<T, E>) -> Option<T> {
    loader_fn().ok()
}
