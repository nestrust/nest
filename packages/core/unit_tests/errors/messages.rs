use crate::{
    errors::messages::{
        INVALID_MODULE_MESSAGE, INVALID_PROVIDER_MESSAGE, InvalidClassKind, ModuleMetadataKey,
        UNDEFINED_MODULE_ENTRY_MESSAGE, UNDEFINED_MODULE_MESSAGE, UNKNOWN_DEPENDENCIES_MESSAGE,
        UNKNOWN_EXPORT_MESSAGE, USING_INVALID_CLASS_AS_A_MODULE_MESSAGE,
    },
    injector::{injector::InjectorDependencyContext, instance_wrapper::InjectionToken},
};

#[test]
fn dependency_diagnostic_disambiguates_named_tokens_and_keeps_search_context() {
    for (token, label) in [
        (InjectionToken::named("DATABASE_URL"), "\"DATABASE_URL\""),
        (InjectionToken::Symbol(7), "Symbol(7)"),
    ] {
        let context = InjectorDependencyContext {
            key: None,
            name: Some(token.clone()),
            index: Some(1),
            dependencies: vec![InjectionToken::named("CacheService"), token.clone()],
        };
        let message = UNKNOWN_DEPENDENCIES_MESSAGE("UserService", &context, None);
        assert!(
            message.starts_with(
                "Nest can't resolve dependencies of the UserService (CacheService, ?)."
            )
        );
        assert!(message.contains(&format!("argument {label} at index [1]")));
        assert!(message.contains("available in the current module"));
        assert!(message.contains("part of the current Module"));
        assert!(INVALID_PROVIDER_MESSAGE(&token, "AppModule").contains(label));
    }
    let message = UNKNOWN_EXPORT_MESSAGE("UserService", "UsersModule");
    assert!(
        message.contains("UserService part of the relevant providers/imports within UsersModule")
    );
    assert!(message.contains("https://docs.nestjs.com/faq/common-errors"));
}

#[test]
fn module_diagnostics_preserve_scope_indices_values_and_registration_hints() {
    let scope = ["AppModule", "CatsModule"];
    for (value, kind, formatted) in [
        ("null", "null", "null"),
        ("false", "boolean", "false"),
        ("0", "number", "0"),
        ("", "string", "\"\""),
    ] {
        let message = INVALID_MODULE_MESSAGE("CatsModule", 2, &scope, value, kind);
        assert!(message.contains("at index [2] of the CatsModule \"imports\" array"));
        assert!(message.contains(&format!(
            "received value `{formatted}` is of type \"{kind}\""
        )));
        assert!(message.contains("Scope [AppModule -> CatsModule]"));
    }
    let undefined = UNDEFINED_MODULE_MESSAGE("CatsModule", 0, &scope);
    assert!(undefined.contains("module at index [0] of the CatsModule \"imports\" array"));
    assert!(undefined.contains("Scope [AppModule -> CatsModule]"));
    let entry = UNDEFINED_MODULE_ENTRY_MESSAGE("CatsModule", ModuleMetadataKey::Controllers, 3);
    assert!(entry.contains("controller at index [3] of the CatsModule \"controllers\" array"));

    for (kind, decorator, destination) in [
        (
            InvalidClassKind::Controller,
            "@Controller()",
            "\"controllers\"",
        ),
        (InvalidClassKind::Provider, "@Injectable()", "\"providers\""),
        (InvalidClassKind::Filter, "@Catch()", "@UseFilters()"),
    ] {
        let message = USING_INVALID_CLASS_AS_A_MODULE_MESSAGE("Invalid", &scope, kind);
        assert!(message.contains(decorator));
        assert!(message.contains(destination));
        if kind == InvalidClassKind::Filter {
            assert!(message.contains("APP_FILTER"));
        }
    }
}
