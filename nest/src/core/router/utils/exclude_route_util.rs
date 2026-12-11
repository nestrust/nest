//! Source: nestjs-upstream/packages/core/router/utils/exclude-route.util.ts.

use crate::core::metadata::RequestMethod;
use crate::core::router::{ExcludeRouteMetadata, ExcludeRouteRequestMethod, add_leading_slash};

pub fn is_request_method_all(method: ExcludeRouteRequestMethod) -> bool {
    matches!(
        method,
        ExcludeRouteRequestMethod::Method(RequestMethod::All)
            | ExcludeRouteRequestMethod::LegacyAll
    )
}

pub fn is_route_excluded(
    excluded_routes: &[ExcludeRouteMetadata],
    path: &str,
    request_method: Option<RequestMethod>,
) -> bool {
    let path = add_leading_slash(path);
    excluded_routes.iter().any(|route| {
        if is_request_method_all(route.request_method)
            || request_method.is_some_and(|method| {
                route.request_method == ExcludeRouteRequestMethod::Method(method)
            })
        {
            route.path_regex.exec(&path)
        } else {
            false
        }
    })
}
