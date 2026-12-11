use crate::core::metadata::{DependencyMetadata, InjectionToken};

pub fn inject(token: InjectionToken) -> DependencyMetadata {
    DependencyMetadata::required(token)
}
