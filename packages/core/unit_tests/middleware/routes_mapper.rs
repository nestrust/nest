use crate::{
    application_config::{VersioningOptions, VersioningType},
    middleware::{RouteInfo, routes_mapper::RoutesMapper},
    router::{paths_explorer::RouteDefinition, router_execution_context::HandlerMetadata},
};
use std::sync::Arc;
fn method(path: &str, version: Option<Vec<Option<String>>>) -> RouteDefinition {
    RouteDefinition {
        path: vec![path.into()],
        requestMethod: "GET".into(),
        methodName: "handler".into(),
        version,
        targetCallback: HandlerMetadata::new(
            "handler",
            Arc::new(|_, _, _, _| {
                Box::pin(async { Ok(Arc::new(()) as crate::injector::instance_wrapper::Instance) })
            }),
        ),
        filters: vec![],
    }
}
#[test]
fn mapping_preserves_controller_module_paths_and_neutral_version() {
    let options = VersioningOptions {
        strategy: VersioningType::Uri,
        defaultVersion: vec!["2".into()],
    };
    let routes = RoutesMapper.getRouteInfoFromController(
        &[method("/a", None), method("/b", Some(vec![None]))],
        &["/cats".into()],
        &["/m1".into(), "/m2".into(), "/m1".into()],
        None,
        Some(&options),
    );
    assert_eq!(
        routes,
        vec![
            RouteInfo::new("/m1/cats/a", Some("GET")).withVersion(vec![Some("2".into())]),
            RouteInfo::new("/m1/cats/b", Some("GET")).withVersion(vec![None]),
            RouteInfo::new("/m2/cats/a", Some("GET")).withVersion(vec![Some("2".into())]),
            RouteInfo::new("/m2/cats/b", Some("GET")).withVersion(vec![None])
        ]
    );
}
