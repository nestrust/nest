use sequelize::{
    ConnectionTokenInput, EntitiesMetadataStorage, ModelClass, SequelizeCoreModule,
    SequelizeModule, SequelizeModuleAsyncOptions, SequelizeModuleOptions, SequelizeProvider,
    get_connection_prefix, get_connection_token, get_model_token,
};

struct Photo;

static TEST_STATE: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn token_helpers_match_upstream_naming_rules() {
    let _guard = TEST_STATE.lock().expect("test state lock");
    let photo = ModelClass::of::<Photo>();

    assert_eq!(
        get_model_token(Some(&photo), ConnectionTokenInput::Name("default")).unwrap(),
        "PhotoRepository"
    );
    assert_eq!(
        get_model_token(Some(&photo), ConnectionTokenInput::Name("albums")).unwrap(),
        "albums_PhotoRepository"
    );
    assert_eq!(
        get_connection_token(ConnectionTokenInput::Name("default")),
        "Sequelize"
    );
    assert_eq!(
        get_connection_token(ConnectionTokenInput::Name("albums")),
        "albumsConnection"
    );
    assert_eq!(
        get_connection_prefix(ConnectionTokenInput::Name("albums")),
        "albums_"
    );
}

#[test]
fn for_feature_registers_model_providers_and_entity_metadata() {
    let _guard = TEST_STATE.lock().expect("test state lock");
    EntitiesMetadataStorage::clear();
    let entities = vec![ModelClass::of::<Photo>()];

    let module =
        SequelizeModule::for_feature(entities.clone(), Some(ConnectionTokenInput::Name("albums")))
            .expect("feature module should build");

    assert_eq!(module.module, "SequelizeModule");
    assert_eq!(module.providers.len(), 1);
    assert_eq!(module.providers[0].provide, "albums_PhotoRepository");
    assert_eq!(module.providers[0].inject, vec!["albumsConnection"]);
    assert_eq!(module.providers[0].target_model, Some("Photo".to_string()));
    assert_eq!(module.exports, vec!["albums_PhotoRepository"]);
    assert_eq!(
        EntitiesMetadataStorage::get_entities_by_connection("albums"),
        entities
    );
}

#[test]
fn for_root_builds_global_connection_provider() {
    let _guard = TEST_STATE.lock().expect("test state lock");
    let module = SequelizeCoreModule::for_root(SequelizeModuleOptions::named("albums"))
        .expect("root module should build");

    assert_eq!(module.module, "SequelizeCoreModule");
    assert!(module.global);
    assert_eq!(module.exports, vec!["albumsConnection"]);
    assert!(
        module
            .providers
            .iter()
            .any(|provider| provider.provide == "SequelizeModuleOptions")
    );
}

#[test]
fn for_root_name_argument_overrides_options_name() {
    let _guard = TEST_STATE.lock().expect("test state lock");
    let module =
        SequelizeModule::for_root(Some(SequelizeModuleOptions::named("ignored")), Some("real"))
            .expect("root module should build");

    assert_eq!(module.module, "SequelizeModule");
    assert_eq!(module.imports, vec!["SequelizeCoreModule"]);
}

#[test]
fn async_options_shape_matches_upstream_branches() {
    let _guard = TEST_STATE.lock().expect("test state lock");
    let module = SequelizeCoreModule::for_root_async(SequelizeModuleAsyncOptions {
        name: Some("async".to_string()),
        imports: vec!["DatabaseModule".to_string()],
        use_factory: Some(std::sync::Arc::new(SequelizeModuleOptions::default)),
        inject: vec!["ConfigService".to_string()],
        extra_providers: vec![SequelizeProvider::value("Extra", "extra")],
        ..Default::default()
    })
    .expect("async root module should build");

    assert_eq!(module.module, "SequelizeCoreModule");
    assert_eq!(module.imports, vec!["DatabaseModule"]);
    assert!(module.exports.contains(&"asyncConnection".to_string()));
    assert!(
        module
            .providers
            .iter()
            .any(|provider| provider.provide == "SequelizeModuleOptions"
                && provider.use_factory == "useFactory"
                && provider.inject == vec!["ConfigService"])
    );
    assert!(
        module
            .providers
            .iter()
            .any(|provider| provider.provide == "Extra")
    );
}
