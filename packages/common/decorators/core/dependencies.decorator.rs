use crate::{InjectionToken, OptionalFactoryDependency};
pub fn Dependencies(
    tokens: impl IntoIterator<Item = InjectionToken>,
) -> Vec<OptionalFactoryDependency> {
    tokens
        .into_iter()
        .map(OptionalFactoryDependency::required)
        .collect()
}
