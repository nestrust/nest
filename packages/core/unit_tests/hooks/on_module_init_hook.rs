use crate::{
    hooks::{HookPhase, on_module_init_hook::callModuleInitHook},
    unit_tests::support::executor::block_on,
    unit_tests::support::lifecycle::*,
};
#[test]
fn calls_provider_and_module_in_order() {
    let log = Log::default();
    let module = fixture(HookPhase::Init, &log);
    block_on(callModuleInitHook(&module)).unwrap();
    assert_eq!(*log.lock().unwrap(), vec!["provider", "module"]);
}
#[test]
fn failure_stops_startup_before_module_hook() {
    let log = Log::default();
    let module = fixture(HookPhase::Init, &log);
    add(&module, "broken", HookPhase::Init, fail("startup error"));
    assert_eq!(
        block_on(callModuleInitHook(&module)).unwrap_err(),
        "startup error"
    );
    assert_eq!(*log.lock().unwrap(), vec!["provider"]);
}
