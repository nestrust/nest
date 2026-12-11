use super::{HookPhase, call_module};
use crate::injector::module::Module;
pub async fn callModuleBootstrapHook(moduleRef: &Module) -> Result<(), String> {
    call_module(moduleRef, HookPhase::Bootstrap, None).await
}
