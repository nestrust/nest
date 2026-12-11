use crate::{
    adapters::HttpRequest,
    middleware::{
        builder::{Middleware, MiddlewareBuilder},
        resolver::MiddlewareResolver,
        routes_mapper::RouteInfo,
    },
};
use std::sync::Arc;
#[test]
fn duplicate_mounts_only_run_once_and_exclude_exact() {
    let mw: Middleware = Arc::new(|_, _, next| next());
    let mut builder = MiddlewareBuilder::default();
    builder
        .apply(vec![mw])
        .exclude(vec![RouteInfo::new("/users/me", None)])
        .forRoutes(vec![
            RouteInfo::new("/users", None),
            RouteInfo::new("/users/:id", Some("GET")),
        ])
        .unwrap();
    let configs = builder.build();
    let resolve = |p| {
        MiddlewareResolver
            .resolveInstances(&configs, &HttpRequest::new("GET", p))
            .unwrap()
            .len()
    };
    assert_eq!(resolve("/users/me"), 0);
    assert_eq!(resolve("/users/me/sub"), 1);
    assert_eq!(resolve("/users/123"), 1);
    assert_eq!(resolve("/users2"), 0);
}
#[test]
fn version_exclusions_and_get_head_mount_do_not_skip_unrelated_requests() {
    use crate::application_config::{VersioningOptions, VersioningType};
    let options = VersioningOptions {
        strategy: VersioningType::MediaType("v=".into()),
        defaultVersion: vec![],
    };
    let mut builder = MiddlewareBuilder::default();
    let mw: Middleware = Arc::new(|_, _, next| next());
    builder
        .apply(vec![mw])
        .exclude(vec![
            RouteInfo::new("/users", Some("GET")).withVersion(vec![Some("2".into())]),
        ])
        .forRoutes(vec![RouteInfo::new("/users", Some("GET"))])
        .unwrap();
    let c = builder.build();
    let mut req = HttpRequest::new("GET", "/users");
    req.setHeader("Accept", r#"text/html, application/json;v="2""#);
    let resolve = |r: &HttpRequest| {
        MiddlewareResolver
            .resolveInstancesInContext(&c, r, None, Some(&options))
            .unwrap()
            .len()
    };
    assert_eq!(resolve(&req), 0);
    req.setHeader("Accept", "application/json;v=3");
    assert_eq!(resolve(&req), 1);
    req.method = "HEAD".into();
    req.setHeader("Accept", "application/json;v=2");
    assert_eq!(resolve(&req), 1); // inclusion GET covers HEAD; exclusion GET stays conservative.
}
