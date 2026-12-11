//! Router runtime pieces ported from upstream `packages/core/router`.

pub mod interfaces;
pub mod legacy_route_converter;
pub mod paths_explorer;
pub mod request;
pub mod route_params_factory;
pub mod route_path_factory;
pub mod router_exception_filters;
pub mod router_execution_context;
pub mod router_explorer;
pub mod router_module;
pub mod router_proxy;
pub mod router_response_controller;
pub mod routes_resolver;
pub mod sse_stream;
pub mod utils;

pub use interfaces::{
    ExceptionsFilter, ExcludeRouteMetadata, ExcludeRouteRequestMethod, IRouteParamsFactory,
    Resolver, RouteInfo, RoutePathMetadata, RoutePathRegex, RouteTreeItem, Routes,
    request_method_label,
};
pub use legacy_route_converter::{LegacyRouteConversion, LegacyRouteConverter};
pub use paths_explorer::{PathsExplorer, RouteDefinition};
pub use request::{REQUEST, REQUEST_CONTEXT_ID, request_provider};
pub use route_params_factory::{RouteParamValue, RouteParamsFactory, RouteRequest, RouteValue};
pub use route_path_factory::RoutePathFactory;
pub(crate) use route_path_factory::{
    add_leading_slash, append_path, normalize_path, split_path_variants,
};
pub use router_exception_filters::ExceptionsFilter as RouterExceptionsFilter;
pub use router_execution_context::RouteExecutionContext;
pub use router_explorer::RouterExplorer;
pub use router_module::RouterModule;
pub use router_proxy::{RouterProxy, RouterProxyError};
pub use router_response_controller::{
    CustomHeader, HeaderValue, InMemoryRouterHttpServer, RedirectResponse, RouterHttpServer,
    RouterResponse, RouterResponseController, RouterSseError, RouterSseOptions,
};
pub use routes_resolver::RoutesResolver;
pub use sse_stream::{AdditionalHeaders, MessageEvent, SseStream, WritableHeaderStream};
pub use utils::{
    FlattenedRoutePath, flatten_route_paths, is_request_method_all, is_route_excluded,
};
