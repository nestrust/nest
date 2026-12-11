//! Port path for upstream `packages/common/interfaces/abstract.interface`.

use super::Type;

pub trait Abstract<T = ()>: Type {
    fn prototype(&self) -> &T;
}
