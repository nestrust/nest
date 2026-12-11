use crate::{
    hooks::{HookPhase, before_app_shutdown_hook::callBeforeAppShutdownHook},
    unit_tests::support::executor::block_on,
    unit_tests::support::lifecycle::*,
};
#[test]
fn calls_provider_and_module_in_order() {
    let log = Log::default();
    let module = fixture(HookPhase::BeforeShutdown, &log);
    block_on(callBeforeAppShutdownHook(&module, Some("SIGTERM".into()))).unwrap();
    assert_eq!(
        *log.lock().unwrap(),
        vec!["provider:SIGTERM", "module:SIGTERM"]
    );
}
#[test]
fn failed_and_panicking_hooks_log_and_allow_remaining_cleanup() {
    teardown_contract(HookPhase::BeforeShutdown, Some("SIGTERM".into()));
}
