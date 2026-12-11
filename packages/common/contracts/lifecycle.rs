use super::instance::Instance;
use std::{future::Future, pin::Pin, sync::Arc};
pub type HookFuture = Pin<Box<dyn Future<Output = Result<(), String>> + Send>>;
pub type HookCallback = Arc<dyn Fn(Instance, Option<String>) -> HookFuture + Send + Sync>;
#[derive(Clone, Default)]
pub struct NativeLifecycle {
    pub onModuleInit: Option<HookCallback>,
    pub onModuleDestroy: Option<HookCallback>,
    pub onApplicationBootstrap: Option<HookCallback>,
    pub beforeApplicationShutdown: Option<HookCallback>,
    pub onApplicationShutdown: Option<HookCallback>,
}
