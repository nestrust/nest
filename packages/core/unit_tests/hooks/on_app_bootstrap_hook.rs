use crate::{
    hooks::{HookPhase, on_app_bootstrap_hook::callModuleBootstrapHook},
    unit_tests::support::executor::block_on,
    unit_tests::support::lifecycle::*,
};
#[test]
fn calls_provider_and_module_in_order() {
    let log = Log::default();
    let module = fixture(HookPhase::Bootstrap, &log);
    block_on(callModuleBootstrapHook(&module)).unwrap();
    assert_eq!(*log.lock().unwrap(), vec!["provider", "module"]);
}
#[test]
fn failure_stops_startup_before_module_hook() {
    let log = Log::default();
    let module = fixture(HookPhase::Bootstrap, &log);
    add(
        &module,
        "broken",
        HookPhase::Bootstrap,
        fail("startup error"),
    );
    assert_eq!(
        block_on(callModuleBootstrapHook(&module)).unwrap_err(),
        "startup error"
    );
    assert_eq!(*log.lock().unwrap(), vec!["provider"]);
}
