use axios::{
    AXIOS_INSTANCE_TOKEN, AxiosRequestConfig, HTTP_MODULE_ID, HTTP_MODULE_OPTIONS, HttpModule,
    HttpModuleAsyncOptions, HttpModuleOptions, ProviderKind,
};

#[test]
fn register_matches_upstream_provider_tokens() {
    let options = HttpModuleOptions::new(
        AxiosRequestConfig::url("https://example.test").base_url("https://api.example.test"),
    )
    .global(true);

    let module = HttpModule::register(options);

    assert!(module.global);
    assert_eq!(module.module, "HttpModule");
    assert!(module.providers.iter().any(|provider| {
        provider.provide == AXIOS_INSTANCE_TOKEN && provider.kind == ProviderKind::Value
    }));
    assert!(module.providers.iter().any(|provider| {
        provider.provide == HTTP_MODULE_ID && provider.kind == ProviderKind::Value
    }));
}

#[test]
fn register_async_uses_options_and_instance_factories() {
    let module = HttpModule::registerAsync(HttpModuleAsyncOptions {
        use_class: Some("HttpConfigFactory".to_string()),
        extraProviders: vec!["ExtraProvider".to_string()],
        global: true,
        ..Default::default()
    });

    assert!(module.global);
    assert!(module.providers.iter().any(|provider| {
        provider.provide == HTTP_MODULE_OPTIONS && provider.kind == ProviderKind::Factory
    }));
    assert!(module.providers.iter().any(|provider| {
        provider.provide == AXIOS_INSTANCE_TOKEN && provider.inject == vec![HTTP_MODULE_OPTIONS]
    }));
    assert!(
        module
            .providers
            .iter()
            .any(|provider| provider.provide == "ExtraProvider")
    );
}
