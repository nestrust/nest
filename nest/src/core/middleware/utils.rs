//! Source: nestjs-upstream/packages/core/middleware/utils.ts.

use crate::core::metadata::RequestMethod;
use crate::core::router::{
    ExcludeRouteMetadata, LegacyRouteConverter, RouteInfo, RoutePathRegex, is_route_excluded,
};

pub trait MiddlewareHttpAdapter {
    fn get_request_method(&self, request: &MiddlewareHttpRequest) -> Option<String>;
    fn get_request_url(&self, request: &MiddlewareHttpRequest) -> Option<String>;
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MiddlewareHttpRequest {
    pub method: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MiddlewareClass {
    pub token: String,
    pub kind: MiddlewareClassKind,
    pub excluded_routes: Vec<ExcludeRouteMetadata>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiddlewareClassKind {
    Class,
    FunctionHost,
}

pub fn map_to_exclude_route(routes: &[RouteInfo]) -> Vec<ExcludeRouteMetadata> {
    routes
        .iter()
        .map(|route| {
            let path = LegacyRouteConverter::try_convert(&route.path, true);
            let regex = route_path_regex_from_path_to_regexp(&path);
            let method = RequestMethod::from_label(&route.method).unwrap_or(RequestMethod::All);
            ExcludeRouteMetadata {
                path,
                path_regex: regex,
                request_method: method.into(),
            }
        })
        .collect()
}

pub fn filter_middleware(
    middleware: &[MiddlewareClass],
    routes: &[RouteInfo],
) -> Vec<MiddlewareClass> {
    let excluded_routes = map_to_exclude_route(routes);
    middleware
        .iter()
        .map(|item| map_to_class(item, &excluded_routes))
        .collect()
}

pub fn map_to_class(
    middleware: &MiddlewareClass,
    excluded_routes: &[ExcludeRouteMetadata],
) -> MiddlewareClass {
    if is_middleware_class(middleware) && excluded_routes.is_empty() {
        return middleware.clone();
    }

    MiddlewareClass {
        token: assign_token(Some(&middleware.token)),
        kind: if is_middleware_class(middleware) {
            MiddlewareClassKind::Class
        } else {
            MiddlewareClassKind::FunctionHost
        },
        excluded_routes: excluded_routes.to_vec(),
    }
}

pub fn is_middleware_class(middleware: &MiddlewareClass) -> bool {
    middleware.kind == MiddlewareClassKind::Class
}

pub fn assign_token(token: Option<&str>) -> String {
    token
        .map(str::to_owned)
        .unwrap_or_else(|| "generated-middleware-token".to_owned())
}

pub fn is_middleware_route_excluded(
    req: &MiddlewareHttpRequest,
    excluded_routes: &[ExcludeRouteMetadata],
    http_adapter: &dyn MiddlewareHttpAdapter,
) -> bool {
    if excluded_routes.is_empty() {
        return false;
    }
    let Some(req_method) = http_adapter.get_request_method(req) else {
        return false;
    };
    let Some(original_url) = http_adapter.get_request_url(req) else {
        return false;
    };
    let pathname = original_url
        .split_once('?')
        .map_or(original_url.as_str(), |(path, _)| path);

    is_route_excluded(
        excluded_routes,
        pathname,
        RequestMethod::from_label(&req_method),
    )
}

fn route_path_regex_from_path_to_regexp(path: &str) -> RoutePathRegex {
    match path {
        "*" | "/*" | "/{*path}" | "{*path}" => RoutePathRegex::any(),
        path if path.contains("*path") || path.contains("{*path}") => {
            let prefix = path
                .replace("{*path}", "")
                .replace("*path", "")
                .trim_end_matches('/')
                .to_owned();
            RoutePathRegex::prefix(if prefix.is_empty() { "/" } else { &prefix })
        }
        _ => RoutePathRegex::exact(path),
    }
}

trait RequestMethodFromLabel {
    fn from_label(label: &str) -> Option<Self>
    where
        Self: Sized;
}

impl RequestMethodFromLabel for RequestMethod {
    fn from_label(label: &str) -> Option<Self> {
        match label.to_ascii_uppercase().as_str() {
            "GET" => Some(Self::Get),
            "POST" => Some(Self::Post),
            "PUT" => Some(Self::Put),
            "PATCH" => Some(Self::Patch),
            "DELETE" => Some(Self::Delete),
            "OPTIONS" => Some(Self::Options),
            "HEAD" => Some(Self::Head),
            "ALL" => Some(Self::All),
            _ => None,
        }
    }
}
