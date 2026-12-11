use super::instance_wrapper::ContextId;
use std::sync::LazyLock;
pub const CONTROLLER_ID_KEY: &str = "CONTROLLER_ID";
const STATIC_CONTEXT_ID: u64 = 1;
pub static STATIC_CONTEXT: LazyLock<ContextId> = LazyLock::new(|| {
    let context = ContextId::static_context();
    debug_assert_eq!(context.id, STATIC_CONTEXT_ID);
    context
});
