//! Middleware runtime pieces ported from upstream `packages/core/middleware`.

pub mod builder;
pub mod container;
pub mod middleware_module;
pub mod resolver;
pub mod route_info_path_extractor;
pub mod routes_mapper;
pub mod utils;

pub use builder::{MiddlewareBuilder, MiddlewareDefinition, MiddlewareRouteBuilder};
pub use container::MiddlewareContainer;
pub use middleware_module::{MiddlewareModule, MiddlewareRequest, NestMiddleware};
pub use resolver::MiddlewareResolver;
pub use route_info_path_extractor::{
    MiddlewareVersioningOptions, MiddlewareVersioningType, RouteInfoPathExtractor, VersionValue,
};
pub use routes_mapper::{MiddlewareRouteInput, RoutesMapper};
pub use utils::{
    MiddlewareClass, MiddlewareClassKind, MiddlewareHttpAdapter, MiddlewareHttpRequest,
    assign_token, filter_middleware, is_middleware_class, is_middleware_route_excluded,
    map_to_class, map_to_exclude_route,
};
