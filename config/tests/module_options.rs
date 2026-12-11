use config::{
    ConditionalModule, ConfigFactoryRegistration, ConfigHostModule, ConfigModule,
    ConfigModuleOptions, DynamicModule, EnvFilePath,
};
#[cfg(feature = "nest-bridge")]
use nest::core::ProviderFactoryKind;
use serde_json::{Map, Value};

#[test]
fn for_root_constructs_default_dynamic_module() {
    let module = ConfigModule::for_root(ConfigModuleOptions {
        ignore_env_file: true,
        ignore_env_vars: true,
        ..Default::default()
    })
    .expect("default root module should build");

    assert_eq!(module.module, "ConfigModule");
    assert!(!module.global);
    assert_eq!(module.imports.len(), 1);
    assert!(module.exports.contains(&"ConfigService".to_string()));
    assert!(ConfigModule::env_variables_loaded());
}

#[test]
fn for_root_accepts_options_and_load_registrations() {
    let module = ConfigModule::for_root(ConfigModuleOptions {
        is_global: true,
        ignore_env_file: true,
        ignore_env_vars: true,
        env_file_path: Some(EnvFilePath::from(".env.test")),
        load: vec![ConfigFactoryRegistration::new("database", || {
            let mut config = Map::new();
            config.insert("host".to_string(), Value::String("localhost".to_string()));
            config
        })],
        ..Default::default()
    })
    .expect("root module with load registration should build");

    assert!(module.global);
    assert!(module.exports.contains(&"database".to_string()));
    assert!(
        module
            .providers
            .iter()
            .any(|provider| provider.provide == "CONFIGURATION_LOADER")
    );
}

#[test]
fn for_feature_constructs_partial_module() {
    let module = ConfigModule::for_feature(ConfigFactoryRegistration::new("feature", Map::new));

    assert_eq!(module.module, "ConfigModule");
    assert!(module.exports.contains(&"feature".to_string()));
    assert!(
        module
            .providers
            .iter()
            .any(|provider| provider.provide == "feature")
    );
}

#[test]
fn config_host_module_exposes_host_tokens() {
    let module = ConfigHostModule::definition();

    assert_eq!(module.module, "ConfigHostModule");
    assert!(module.global);
    assert!(module.exports.contains(&"CONFIGURATION_TOKEN".to_string()));
    assert!(module.exports.contains(&"CONFIG_SERVICE".to_string()));
}

#[test]
#[cfg(feature = "nest-bridge")]
fn for_root_exports_nest_module_metadata_bridge() {
    let module = ConfigModule::for_root(ConfigModuleOptions {
        is_global: true,
        ignore_env_file: true,
        ignore_env_vars: true,
        load: vec![ConfigFactoryRegistration::new("database", Map::new)],
        ..Default::default()
    })
    .expect("root module with load registration should build");

    let metadata = module.to_nest_module_metadata();

    assert_eq!(metadata.id.as_str(), "ConfigModule");
    assert!(metadata.global);
    assert_eq!(metadata.imports[0].as_str(), "ConfigHostModule");
    assert!(
        metadata
            .exports
            .iter()
            .any(|token| token.label() == "ConfigService")
    );
    assert!(
        metadata
            .exports
            .iter()
            .any(|token| token.label() == "database")
    );

    let service_provider = metadata
        .providers
        .iter()
        .find(|provider| provider.token.label() == "ConfigService")
        .expect("ConfigService provider metadata should be present");
    assert_eq!(service_provider.factory_kind, ProviderFactoryKind::Factory);
    assert_eq!(
        service_provider
            .dependencies
            .iter()
            .map(|dependency| dependency.token.label())
            .collect::<Vec<_>>(),
        vec!["CONFIG_SERVICE", "database"]
    );
}

#[test]
#[cfg(feature = "nest-bridge")]
fn for_root_runtime_registers_real_config_service_in_nest_module_ref() {
    let runtime = ConfigModule::for_root_runtime(ConfigModuleOptions {
        ignore_env_file: true,
        ignore_env_vars: true,
        load: vec![ConfigFactoryRegistration::new("database", || {
            Map::from_iter([("host".to_string(), Value::String("localhost".to_string()))])
        })],
        ..Default::default()
    })
    .expect("runtime root module should build");

    assert_eq!(runtime.metadata.module, "ConfigModule");
    assert_eq!(runtime.module_ref.metadata().name(), "ConfigModule");

    let service = runtime
        .get_config_service()
        .expect("runtime module should expose ConfigService");
    let mut service = service.as_ref().clone();

    assert_eq!(
        service.get("database.host"),
        Some(Value::String("localhost".to_string()))
    );
}

#[test]
#[cfg(feature = "nest-bridge")]
fn config_host_module_exports_nest_metadata_bridge() {
    let metadata = ConfigHostModule::nest_metadata();

    assert_eq!(metadata.id.as_str(), "ConfigHostModule");
    assert!(metadata.global);
    assert!(metadata.imports.is_empty());
    assert!(
        metadata
            .exports
            .iter()
            .any(|token| token.label() == "CONFIGURATION_TOKEN")
    );
    assert!(
        metadata
            .providers
            .iter()
            .any(|provider| provider.token.label() == "CONFIG_SERVICE"
                && provider.factory_kind == ProviderFactoryKind::Type)
    );
}

#[test]
fn conditional_module_skips_when_condition_is_false() {
    let candidate = DynamicModule {
        module: "FeatureModule",
        global: false,
        imports: Vec::new(),
        providers: Vec::new(),
        exports: Vec::new(),
    };

    let module = ConditionalModule::register_when(
        candidate,
        config::Condition::Predicate(Box::new(|_| false)),
        None,
    );

    assert_eq!(module.module, "ConditionalModule");
    assert!(module.imports.is_empty());
    assert!(module.exports.is_empty());
}
