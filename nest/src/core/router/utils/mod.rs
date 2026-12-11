//! Source: nestjs-upstream/packages/core/router/utils/index.ts.

pub mod exclude_route_util;
pub mod flatten_route_paths_util;

pub use exclude_route_util::{is_request_method_all, is_route_excluded};
pub use flatten_route_paths_util::{FlattenedRoutePath, flatten_route_paths};
