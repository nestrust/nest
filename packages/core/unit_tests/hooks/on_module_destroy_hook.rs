use crate::{
    hooks::{HookPhase, on_module_destroy_hook::callModuleDestroyHook},
    unit_tests::support::executor::block_on,
    unit_tests::support::lifecycle::*,
};
#[test]
fn calls_provider_and_module_in_order() {
    let log = Log::default();
    let module = fixture(HookPhase::Destroy, &log);
    block_on(callModuleDestroyHook(&module)).unwrap();
    assert_eq!(*log.lock().unwrap(), vec!["provider", "module"]);
}
#[test]
fn failed_and_panicking_hooks_log_and_allow_remaining_cleanup() {
    teardown_contract(HookPhase::Destroy, None);
}
#[test]
fn unresolved_detached_alias_and_request_instances_are_not_called() {
    unresolved_and_alias_contract(HookPhase::Destroy);
}
