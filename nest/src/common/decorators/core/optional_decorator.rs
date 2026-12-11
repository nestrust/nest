use crate::core::metadata::{DependencyMetadata, InjectionToken};

pub fn optional(token: InjectionToken) -> DependencyMetadata {
    DependencyMetadata::optional(token)
}
