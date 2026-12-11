#[derive(Clone, Copy)]
pub struct GetOrResolveOptions {
    pub strict: bool,
    pub each: bool,
}
impl Default for GetOrResolveOptions {
    fn default() -> Self {
        Self {
            strict: true,
            each: false,
        }
    }
}
use crate::InjectionToken;
use std::{future::Future, pin::Pin};
pub type ApplicationFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, String>> + Send + 'a>>;
#[derive(Clone, Default)]
pub struct SelectOptions {
    pub strict: bool,
}
pub trait INestApplicationContext: Send + Sync {
    type InstanceResult;
    fn get(
        &self,
        token: &InjectionToken,
        options: Option<GetOrResolveOptions>,
    ) -> Result<Self::InstanceResult, String>;
    fn close(&self, signal: Option<String>) -> ApplicationFuture<'_, ()>;
}
