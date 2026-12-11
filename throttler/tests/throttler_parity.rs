use std::collections::HashMap;

use regex::Regex;
use throttler::interfaces::{
    ThrottlerModuleObjectOptions, ThrottlerModuleOptions, ThrottlerOptions,
};
use throttler::throttler_module::ThrottlerModule;
use throttler::{
    ExecutionContext, SkipThrottle, Throttle, ThrottlerGuard, ThrottlerMetadata,
    ThrottlerMethodOrControllerOptions, ThrottlerStorage, ThrottlerStorageService, sha256,
};

#[test]
fn hash_matches_node_crypto_sha256_hex() {
    assert_eq!(
        sha256("AppController-findAll-default-127.0.0.1"),
        "acf21aa60641c27326233ef6b019c08a9b2f3c6814507ccc43f321e9a97eacc1"
    );
}

#[test]
fn storage_blocks_only_after_total_hits_exceeds_limit() {
    let mut storage = ThrottlerStorageService::new();
    let first = storage.increment("key", 60_000, 1, 60_000, "default");
    assert_eq!(first.totalHits, 1);
    assert!(!first.isBlocked);

    let second = storage.increment("key", 60_000, 1, 60_000, "default");
    assert_eq!(second.totalHits, 2);
    assert!(second.isBlocked);
    assert!(second.timeToBlockExpire > 0);
}

#[test]
fn guard_sets_default_headers_and_throws_when_blocked() {
    let options = ThrottlerModuleOptions::Array(vec![ThrottlerOptions::new(1, 60_000)]);
    let mut guard = ThrottlerGuard::new(options);
    guard.onModuleInit();
    let mut storage = ThrottlerStorageService::new();
    let mut context = ExecutionContext::new("AppController", "findAll", "127.0.0.1");

    assert!(guard.canActivate(&mut context, &mut storage).unwrap());
    assert_eq!(context.res.headers["X-RateLimit-Limit"], "1");
    assert_eq!(context.res.headers["X-RateLimit-Remaining"], "0");

    let error = guard.canActivate(&mut context, &mut storage).unwrap_err();
    assert_eq!(error.to_string(), "ThrottlerException: Too Many Requests");
    assert!(context.res.headers.contains_key("Retry-After"));
}

#[test]
fn guard_respects_named_skip_metadata() {
    let mut short = ThrottlerOptions::new(0, 60_000);
    short.name = Some("short".to_string());
    let mut guard = ThrottlerGuard::new(ThrottlerModuleOptions::Array(vec![short]));
    guard.onModuleInit();
    let mut storage = ThrottlerStorageService::new();
    let mut context = ExecutionContext::new("AppController", "findAll", "127.0.0.1");
    context.handlerMetadata = SkipThrottle(Some(HashMap::from([("short".to_string(), true)])));

    assert!(guard.canActivate(&mut context, &mut storage).unwrap());
    assert!(context.res.headers.is_empty());
}

#[test]
fn guard_sets_named_header_suffixes() {
    let mut short = ThrottlerOptions::new(2, 60_000);
    short.name = Some("short".to_string());
    let mut guard = ThrottlerGuard::new(ThrottlerModuleOptions::Array(vec![short]));
    guard.onModuleInit();
    let mut storage = ThrottlerStorageService::new();
    let mut context = ExecutionContext::new("AppController", "findAll", "127.0.0.1");

    assert!(guard.canActivate(&mut context, &mut storage).unwrap());
    assert_eq!(context.res.headers["X-RateLimit-Limit-short"], "2");
    assert_eq!(context.res.headers["X-RateLimit-Remaining-short"], "1");
}

#[test]
fn guard_respects_set_headers_false() {
    let mut options = ThrottlerOptions::new(0, 60_000);
    options.setHeaders = Some(false);
    let mut guard = ThrottlerGuard::new(ThrottlerModuleOptions::Array(vec![options]));
    guard.onModuleInit();
    let mut storage = ThrottlerStorageService::new();
    let mut context = ExecutionContext::new("AppController", "findAll", "127.0.0.1");

    assert!(guard.canActivate(&mut context, &mut storage).is_err());
    assert!(context.res.headers.is_empty());
}

#[test]
fn guard_ignores_matching_user_agent() {
    let mut options = ThrottlerOptions::new(0, 60_000);
    options.ignoreUserAgents = Some(vec![Regex::new("healthcheck").unwrap()]);
    let mut guard = ThrottlerGuard::new(ThrottlerModuleOptions::Array(vec![options]));
    guard.onModuleInit();
    let mut storage = ThrottlerStorageService::new();
    let mut context = ExecutionContext::new("AppController", "findAll", "127.0.0.1");
    context
        .req
        .headers
        .insert("user-agent".to_string(), "healthcheck/1.0".to_string());

    assert!(guard.canActivate(&mut context, &mut storage).unwrap());
    assert!(context.res.headers.is_empty());
}

#[test]
fn guard_uses_static_custom_error_message_from_object_options() {
    let object_options = ThrottlerModuleObjectOptions {
        errorMessage: Some("custom too many".to_string()),
        throttlers: vec![ThrottlerOptions::new(0, 60_000)],
        ..Default::default()
    };
    let mut guard = ThrottlerGuard::new(ThrottlerModuleOptions::Object(object_options));
    guard.onModuleInit();
    let mut storage = ThrottlerStorageService::new();
    let mut context = ExecutionContext::new("AppController", "findAll", "127.0.0.1");

    let error = guard.canActivate(&mut context, &mut storage).unwrap_err();
    assert_eq!(error.to_string(), "custom too many");
}

#[test]
fn throttle_metadata_method_overrides_class_metadata() {
    let class_meta = Throttle(HashMap::from([(
        "default".to_string(),
        ThrottlerMethodOrControllerOptions {
            limit: Some(10),
            ttl: Some(60_000),
            ..Default::default()
        },
    )]));
    let handler_meta = Throttle(HashMap::from([(
        "default".to_string(),
        ThrottlerMethodOrControllerOptions {
            limit: Some(2),
            ..Default::default()
        },
    )]));

    let merged = ThrottlerMetadata::merge_override(Some(&handler_meta), Some(&class_meta));
    assert_eq!(merged.limits["default"], 2);
    assert_eq!(merged.ttls["default"], 60_000);
}

#[test]
fn module_for_root_exports_options_and_storage_provider() {
    let module = ThrottlerModule::forRoot(ThrottlerModuleOptions::Array(vec![]));
    assert!(module.global);
    assert_eq!(module.providers.len(), 2);
    assert!(
        module
            .exports
            .contains(&"THROTTLER:MODULE_OPTIONS".to_string())
    );
    assert!(module.exports.contains(&"ThrottlerStorage".to_string()));
}

#[test]
fn utilities_match_upstream_millisecond_helpers() {
    assert_eq!(throttler::utilities::seconds(2), 2_000);
    assert_eq!(throttler::utilities::minutes(2), 120_000);
    assert_eq!(throttler::utilities::hours(2), 7_200_000);
    assert_eq!(throttler::utilities::days(2), 172_800_000);
    assert_eq!(throttler::utilities::weeks(2), 1_209_600_000);
}
