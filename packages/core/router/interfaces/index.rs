#[path = "route-path-metadata.interface.rs"]
pub mod route_path_metadata_interface;

#[path = "exclude-route-metadata.interface.rs"]
pub mod exclude_route_metadata_interface;

#[path = "routes.interface.rs"]
pub mod routes_interface;

#[path = "route-params-factory.interface.rs"]
pub mod route_params_factory_interface;

#[path = "exceptions-filter.interface.rs"]
pub mod exceptions_filter_interface;

#[path = "resolved-route.interface.rs"]
pub mod resolved_route_interface;

#[path = "route-conflict.interface.rs"]
pub mod route_conflict_interface;

#[path = "resolver.interface.rs"]
pub mod resolver_interface;

#[path = "route-resolution-options.interface.rs"]
pub mod route_resolution_options_interface;

// Public type barrel corresponding to upstream router/interfaces/index.ts.
pub use resolved_route_interface::{
    HostCaptures, HostMatcher, ResolvedRoute, ResolvedRouteHandler,
};
pub use route_conflict_interface::{ConflictKind, RouteConflict, RouteConflictKind};
pub use route_resolution_options_interface::{RouteObserver, RouteResolutionOptions};
pub use routes_interface::{
    NestedRoutes, RouteTree, RouteTreeChild, RouteTreeEntry, RouteTreeNode, Routes,
};
