use super::{HookPhase, call_module};
use crate::injector::module::Module;
pub async fn callAppShutdownHook(moduleRef: &Module, signal: Option<String>) -> Result<(), String> {
    call_module(moduleRef, HookPhase::Shutdown, signal).await
}
