//! Port of the host-matching subset of upstream router-explorer.spec.ts.
use crate::{
    adapters::{HttpRequest, HttpValue, MemoryHttpAdapter},
    application_config::ApplicationConfig,
    router::{
        interfaces::resolved_route_interface::ResolvedRoute,
        router_execution_context::HandlerMetadata, router_explorer::RouterExplorer,
        routes_resolver::RoutesResolver,
    },
};
use std::sync::Arc;
fn route(host: &str) -> ResolvedRoute {
    let mut route = ResolvedRoute::new(
        "GET",
        "/host",
        HandlerMetadata::new(
            "host",
            Arc::new(|_, _, _, _| {
                Box::pin(async { Ok(Arc::new(()) as crate::injector::instance_wrapper::Instance) })
            }),
        ),
    )
    .unwrap();
    route.host = Some(host.to_owned());
    route
}
#[test]
fn host_parameters_optional_group_and_case() {
    for (pattern, host, region) in [
        (":tenant.example.com", "ACME.Example.COM", None),
        ("{www.}:tenant.example.com", "www.acme.example.com", None),
        ("{www.}:tenant.example.com", "acme.example.com", None),
        (
            "{:region.}:tenant.example.com",
            "eu.acme.example.com",
            Some("eu"),
        ),
        ("{:region.}:tenant.example.com", "acme.example.com", None),
    ] {
        let matches = RouterExplorer::matchHost(&route(pattern), Some(host))
            .unwrap()
            .unwrap();
        assert_eq!(
            matches.get("tenant"),
            Some(&HttpValue::from(if host.starts_with("ACME") {
                "ACME"
            } else {
                "acme"
            }))
        );
        assert_eq!(matches.get("region").cloned(), region.map(HttpValue::from));
    }
    assert!(
        RouterExplorer::matchHost(&route(":tenant.example.com"), Some("example.org"))
            .unwrap()
            .is_none()
    );
}
#[test]
fn nonmatching_host_does_not_publish_stale_captures() {
    let resolver = RoutesResolver::new(
        Arc::new(ApplicationConfig::default()),
        Arc::new(MemoryHttpAdapter),
    );
    resolver
        .resolve(vec![route(":tenant.example.com")])
        .unwrap();
    let mut request = HttpRequest::new("GET", "/host");
    request.setHeader("host", "acme.example.com:8080");
    assert!(resolver.resolveRoute(&mut request).unwrap().is_some());
    assert_eq!(request.hosts.get("tenant"), Some(&HttpValue::from("acme")));
    request.setHeader("host", "example.org");
    assert!(resolver.resolveRoute(&mut request).unwrap().is_none());
    assert!(request.hosts.is_empty());
}
