use std::any::{Any, TypeId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderIntrospectionEntry {
    pub type_id: TypeId,
    pub type_name: &'static str,
}

impl ProviderIntrospectionEntry {
    pub fn of<T: Any>() -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            type_name: std::any::type_name::<T>(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProvidersIntrospectionResult {
    pub events: Vec<ProviderIntrospectionEntry>,
    pub queries: Vec<ProviderIntrospectionEntry>,
    pub commands: Vec<ProviderIntrospectionEntry>,
    pub sagas: Vec<ProviderIntrospectionEntry>,
}
