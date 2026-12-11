use crate::{
    adapters::HttpRequest,
    application_config::{
        ApplicationConfig, ExcludeRouteMetadata, GlobalPrefixOptions, VersioningOptions,
        VersioningType,
    },
    middleware::{
        Middleware, MiddlewareBuilder, RouteInfo, resolver::MiddlewareResolver,
        route_info_path_extractor::RouteInfoPathExtractor,
    },
};
use std::sync::Arc;

#[test]
fn an_empty_uri_version_list_mounts_without_the_default_segment() {
    let config = Arc::new(ApplicationConfig::default());
    config.setGlobalPrefix("api");
    config.enableVersioning(VersioningOptions {
        strategy: VersioningType::Uri,
        defaultVersion: vec!["1".into()],
    });
    let extractor = RouteInfoPathExtractor::new(config);
    let route = RouteInfo::new("/cats", Some("GET")).withVersion(vec![]);

    assert_eq!(extractor.extractPathsFrom(&route), ["/api/cats"]);
    assert_eq!(extractor.extractPathFrom(&route), ["/api/cats"]);
}

#[test]
fn unversioned_wildcard_exclusions_keep_the_original_path() {
    let config = Arc::new(ApplicationConfig::default());
    config.setGlobalPrefix("api");
    config.enableVersioning(VersioningOptions {
        strategy: VersioningType::Uri,
        defaultVersion: vec!["1".into()],
    });
    config.setGlobalPrefixOptions(GlobalPrefixOptions {
        exclude: vec![ExcludeRouteMetadata {
            path: "/health".into(),
            method: None,
        }],
    });
    let extractor = RouteInfoPathExtractor::new(config);
    let route = RouteInfo::new("/*path", Some("GET"));

    assert_eq!(extractor.extractPathFrom(&route), ["/*path"]);
    assert_eq!(
        extractor.extractExclusionsFrom(&route),
        std::slice::from_ref(&route)
    );
    assert_eq!(
        extractor.extractPathFrom(&route.withVersion(vec![Some("2".into())])),
        ["/api/v2/*path"],
    );
}

#[test]
fn wildcard_mount_covers_prefix_root_and_excluded_paths_at_any_uri_version() {
    let config = Arc::new(ApplicationConfig::default());
    config.setGlobalPrefix("api");
    config.enableVersioning(VersioningOptions {
        strategy: VersioningType::Uri,
        defaultVersion: vec!["1".into()],
    });
    config.setGlobalPrefixOptions(GlobalPrefixOptions {
        exclude: ["/health", "/status/:code"]
            .into_iter()
            .map(|path| ExcludeRouteMetadata {
                path: path.into(),
                method: Some("GET".into()),
            })
            .collect(),
    });
    let extractor = RouteInfoPathExtractor::new(config.clone());
    let neutral = RouteInfo::new("/*path", None).withVersion(vec![Some("1".into()), None]);
    assert_eq!(
        extractor.extractPathsFrom(&neutral),
        [
            "/api",
            "/api/*path",
            "/health",
            "/v:nestUriVersion/health",
            "/status/:code",
            "/v:nestUriVersion/status/:code",
        ],
    );

    let restricted = RouteInfo::new("/*path", None).withVersion(vec![Some("2".into())]);
    assert_eq!(
        extractor.extractPathsFrom(&restricted),
        ["/api/v2", "/api/v2/*path", "/v2/health", "/v2/status/:code"],
    );

    for (route, matched, unmatched) in [
        (
            neutral,
            vec![
                "/api",
                "/api/v2",
                "/health",
                "/v42/health",
                "/v42/status/200",
            ],
            vec!["/v42/health/child", "/v42/status"],
        ),
        (
            restricted,
            vec!["/api/v2", "/api/v2/users", "/v2/health", "/v2/status/200"],
            vec!["/api", "/api/v1/users", "/v42/health", "/v42/status/200"],
        ),
    ] {
        let mut builder = MiddlewareBuilder::forApplication(config.clone());
        let middleware: Middleware = Arc::new(|_, _, next| next());
        builder
            .apply(vec![middleware])
            .forRoutes(vec![route])
            .unwrap();
        let middleware_config = builder.build();
        for path in matched {
            assert_eq!(
                MiddlewareResolver
                    .resolveInstances(&middleware_config, &HttpRequest::new("GET", path))
                    .unwrap()
                    .len(),
                1,
                "{path}",
            );
        }
        for path in unmatched {
            assert!(
                MiddlewareResolver
                    .resolveInstances(&middleware_config, &HttpRequest::new("GET", path))
                    .unwrap()
                    .is_empty(),
                "{path}",
            );
        }
    }
}

#[test]
fn logical_uri_paths_cover_neutral_default_explicit_and_excluded_prefix() {
    let config = Arc::new(ApplicationConfig::default());
    config.setGlobalPrefix("api");
    config.enableVersioning(VersioningOptions {
        strategy: VersioningType::Uri,
        defaultVersion: vec!["1".into(), "1".into()],
    });
    config.setGlobalPrefixOptions(GlobalPrefixOptions {
        exclude: vec![ExcludeRouteMetadata {
            path: "/health".into(),
            method: Some("GET".into()),
        }],
    });
    let extractor = RouteInfoPathExtractor::new(config.clone());
    assert_eq!(
        extractor.extractPathsFrom(&RouteInfo::new("/cats", Some("GET"))),
        ["/api/cats", "/api/v1/cats"]
    );
    assert_eq!(
        extractor.extractPathsFrom(
            &RouteInfo::new("/cats", Some("GET")).withVersion(vec![Some("3".into())])
        ),
        ["/api/v3/cats"]
    );
    assert_eq!(
        extractor.extractPathsFrom(&RouteInfo::new("/health", Some("GET"))),
        ["/health", "/v1/health"]
    );
    let mut builder = MiddlewareBuilder::forApplication(config);
    let m: Middleware = Arc::new(|_, _, next| next());
    builder
        .apply(vec![m])
        .forRoutes(vec![RouteInfo::new("/", None)])
        .unwrap();
    let config = builder.build();
    for path in ["/api/cats", "/api/v1/cats", "/health", "/v1/health"] {
        assert_eq!(
            MiddlewareResolver
                .resolveInstances(&config, &HttpRequest::new("GET", path))
                .unwrap()
                .len(),
            1,
            "{path}"
        );
    }
    assert!(
        MiddlewareResolver
            .resolveInstances(&config, &HttpRequest::new("POST", "/health"))
            .unwrap()
            .is_empty()
    );
    assert!(
        MiddlewareResolver
            .resolveInstances(&config, &HttpRequest::new("GET", "/health/child"))
            .unwrap()
            .is_empty()
    );
}
#[test]
fn controller_routes_on_other_side_of_prefix_are_mounted_without_exclusion_broadening() {
    use crate::router::{
        interfaces::route_path_metadata_interface::RoutePathMetadata,
        paths_explorer::RouteDefinition, router_execution_context::HandlerMetadata,
        router_explorer::RouterExplorer,
    };
    let config = Arc::new(ApplicationConfig::default());
    config.setGlobalPrefix("api");
    config.setGlobalPrefixOptions(GlobalPrefixOptions {
        exclude: vec![ExcludeRouteMetadata {
            path: "/files".into(),
            method: None,
        }],
    });
    let definition = |path: &str| RouteDefinition {
        path: vec![path.into()],
        requestMethod: "GET".into(),
        methodName: "find".into(),
        version: None,
        targetCallback: HandlerMetadata::new(
            "find",
            Arc::new(|_, _, _, _| {
                Box::pin(async { Ok(Arc::new(()) as crate::injector::instance_wrapper::Instance) })
            }),
        ),
        filters: vec![],
    };
    let routes = RouterExplorer::new(config.clone())
        .explore(
            &[definition("/"), definition("/:id")],
            &RoutePathMetadata {
                ctrlPath: vec!["/files".into()],
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(routes[0].path, "/files");
    assert_eq!(routes[1].path, "/api/files/:id");
    assert_eq!(routes[1].rawPath.as_deref(), Some("/files/:id"));
    let extractor = RouteInfoPathExtractor::new(config.clone()).withControllerRoutes(&routes);
    let mounts = extractor.extractMountRoutesFrom(&RouteInfo::new("/files", None));
    assert!(mounts.iter().any(|r| r.path == "/api/files/:id"));
    assert!(
        !extractor
            .extractExclusionsFrom(&RouteInfo::new("/files", None))
            .iter()
            .any(|r| r.path == "/api/files/:id")
    );
    let mut builder = MiddlewareBuilder::forApplicationWithRoutes(config, &routes);
    let m: Middleware = Arc::new(|_, _, next| next());
    builder
        .apply(vec![m])
        .forRoutes(vec![RouteInfo::new("/files", None)])
        .unwrap();
    for path in ["/files", "/api/files/abc"] {
        assert_eq!(
            MiddlewareResolver
                .resolveInstances(&builder.build(), &HttpRequest::new("GET", path))
                .unwrap()
                .len(),
            1
        );
    }
}
