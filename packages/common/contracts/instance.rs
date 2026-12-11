use std::{
    any::{Any, TypeId},
    sync::Arc,
};
pub type Instance = Arc<dyn Any + Send + Sync>;
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum InjectionToken {
    Type(TypeId),
    String(String),
    Symbol(u64),
}
impl InjectionToken {
    pub fn of<T: 'static>() -> Self {
        Self::Type(TypeId::of::<T>())
    }
    pub fn named(name: impl Into<String>) -> Self {
        Self::String(name.into())
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scope {
    #[default]
    DEFAULT,
    TRANSIENT,
    REQUEST,
}
pub type InjectionFuture =
    std::pin::Pin<Box<dyn std::future::Future<Output = Result<Instance, String>> + Send>>;
pub type ProviderFactory = Arc<dyn Fn(Vec<Option<Instance>>) -> InjectionFuture + Send + Sync>;
