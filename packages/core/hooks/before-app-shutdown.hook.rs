use super::{HookPhase, call_module};
use crate::injector::module::Module;
pub async fn callBeforeAppShutdownHook(
    moduleRef: &Module,
    signal: Option<String>,
) -> Result<(), String> {
    call_module(moduleRef, HookPhase::BeforeShutdown, signal).await
}
