use super::execution_context_host::ExecutionContextHost;
use std::{future::Future, pin::Pin, sync::Arc};
pub type GuardFuture = Pin<Box<dyn Future<Output = Result<bool, String>> + Send>>;
pub type Guard = Arc<dyn Fn(ExecutionContextHost) -> GuardFuture + Send + Sync>;
