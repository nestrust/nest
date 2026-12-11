use terminus::{TERMINUS_LOGGER, TERMINUS_MODULE_OPTIONS, TerminusModule, TerminusModuleOptions};

#[test]
fn for_root_preserves_module_tokens_and_exports() {
    let module = TerminusModule::forRoot(TerminusModuleOptions::default());

    assert_eq!(module.module, "TerminusModule");
    assert!(
        module
            .providers
            .iter()
            .any(|p| p.provide == TERMINUS_MODULE_OPTIONS)
    );
    assert!(
        module
            .providers
            .iter()
            .any(|p| p.provide == TERMINUS_LOGGER)
    );
    assert!(module.exports.contains(&"HealthCheckService"));
    assert!(module.exports.contains(&"HealthIndicatorService"));
    assert!(module.exports.contains(&"HttpHealthIndicator"));
}
