use super::{HookPhase, call_module};
use crate::injector::module::Module;
pub async fn callModuleInitHook(moduleRef: &Module) -> Result<(), String> {
    call_module(moduleRef, HookPhase::Init, None).await
}
