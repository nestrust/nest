#[path = "rejected-by-pipes.rs"]
pub mod rejected_by_pipes;
#[path = "request/index.rs"]
pub mod request;

pub use request::REQUEST;

#[path = "legacy-route-converter.rs"]
pub mod legacy_route_converter;

#[path = "route-conflict-detector.rs"]
pub mod route_conflict_detector;

#[path = "route-specificity-sorter.rs"]
pub mod route_specificity_sorter;

#[path = "interfaces/index.rs"]
pub mod interfaces;

#[path = "utils/index.rs"]
pub mod utils;

#[path = "route-path-factory.rs"]
pub mod route_path_factory;

#[path = "route-params-factory.rs"]
pub mod route_params_factory;

#[path = "router-exception-filters.rs"]
pub mod router_exception_filters;

#[path = "router-proxy.rs"]
pub mod router_proxy;

#[path = "router-response-controller.rs"]
pub mod router_response_controller;

#[path = "router-execution-context.rs"]
pub mod router_execution_context;

#[path = "paths-explorer.rs"]
pub mod paths_explorer;

#[path = "router-explorer.rs"]
pub mod router_explorer;

#[path = "routes-resolver.rs"]
pub mod routes_resolver;

#[path = "router-module.rs"]
pub mod router_module;

#[path = "streaming-body.rs"]
pub mod streaming_body;

#[path = "sse-stream.rs"]
pub mod sse_stream;

pub use interfaces::{
    ConflictKind, NestedRoutes, ResolvedRoute, ResolvedRouteHandler, RouteConflict,
    RouteConflictKind, RouteObserver, RouteResolutionOptions, RouteTree, RouteTreeChild,
    RouteTreeEntry, RouteTreeNode, Routes,
};
pub use router_module::{MountConflictPolicy, RouterModule};
