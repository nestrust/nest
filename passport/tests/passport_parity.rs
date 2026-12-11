use passport::{
    AuthGuard, AuthGuardTemplate, AuthModuleAsyncOptions, AuthModuleOptions, AuthStrategyType,
    ExecutionContext, IAuthGuard, PassportModule, PassportStrategy, Strategy, globalPassport,
    memoize,
};
use serde_json::{Value, json};

struct LocalStrategy;

impl Strategy for LocalStrategy {
    fn name(&self) -> Option<&str> {
        Some("local")
    }

    fn authenticate(&self, request: &Value, done: passport::passport::AuthCallback) {
        if request["username"] == "john" {
            done(Ok((
                json!({ "id": 1, "username": "john" }),
                Some(json!("ok")),
                None,
            )));
        } else {
            done(Err(passport::passport::PassportError::AuthenticationFailed));
        }
    }
}

#[test]
fn auth_guard_registers_user_on_configured_property() {
    globalPassport().clear();
    let _strategy = PassportStrategy::new(LocalStrategy, None);

    let options = AuthModuleOptions {
        defaultStrategy: Some(AuthStrategyType::from("local")),
        property: Some("account".to_string()),
        ..AuthModuleOptions::default()
    };
    let mut guard = AuthGuardTemplate::new(None, Some(options));
    let mut context = ExecutionContext::new(passport::AuthRequest::new(json!({
        "username": "john"
    })));

    assert!(guard.canActivate(&mut context).unwrap());
    assert_eq!(context.request.authInfo, Some(json!("ok")));
    assert_eq!(
        context.request.properties["account"],
        json!({ "id": 1, "username": "john" })
    );
}

#[test]
fn passport_module_register_async_factory_matches_upstream_shape() {
    fn factory(_: Vec<Value>) -> AuthModuleOptions {
        AuthModuleOptions {
            defaultStrategy: Some(AuthStrategyType::from("jwt")),
            ..AuthModuleOptions::default()
        }
    }

    let module = PassportModule::registerAsync(AuthModuleAsyncOptions {
        useFactory: Some(factory),
        inject: vec!["ConfigService".to_string()],
        ..AuthModuleAsyncOptions::default()
    });

    assert_eq!(module.module, "PassportModule");
    assert_eq!(module.exports, vec!["AuthModuleOptions"]);
    assert_eq!(module.providers.len(), 1);
}

#[test]
fn memoize_uses_default_key_for_none_and_caches_by_key() {
    let factory = memoize(|key: Option<String>| key.unwrap_or_else(|| "default".to_string()));

    let first_default = factory(None);
    let second_default = factory(None);
    let local = factory(Some("local".to_string()));

    assert!(std::sync::Arc::ptr_eq(&first_default, &second_default));
    assert_eq!(first_default.as_ref(), "default");
    assert_eq!(local.as_ref(), "local");
}

#[test]
fn auth_guard_factory_is_memoized_like_upstream() {
    let first = AuthGuard(Some(AuthStrategyType::from("jwt")));
    let second = AuthGuard(Some(AuthStrategyType::from("jwt")));

    assert!(std::sync::Arc::ptr_eq(&first, &second));
}
