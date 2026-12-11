//! Source: nestjs-upstream/packages/core/helpers/rethrow.ts.

pub fn rethrow<T, E>(err: E) -> Result<T, E> {
    Err(err)
}
