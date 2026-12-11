//! Source: nestjs-upstream/packages/core/router/interfaces/exclude-route-metadata.interface.ts.

use crate::core::metadata::RequestMethod;
use crate::core::router::add_leading_slash;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExcludeRouteMetadata {
    pub path: String,
    pub path_regex: RoutePathRegex,
    pub request_method: ExcludeRouteRequestMethod,
}

impl ExcludeRouteMetadata {
    pub fn new(path_regex: RoutePathRegex, request_method: RequestMethod) -> Self {
        Self {
            path: path_regex.pattern().to_owned(),
            path_regex,
            request_method: request_method.into(),
        }
    }

    pub fn legacy_all(path_regex: RoutePathRegex) -> Self {
        Self {
            path: path_regex.pattern().to_owned(),
            path_regex,
            request_method: ExcludeRouteRequestMethod::LegacyAll,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExcludeRouteRequestMethod {
    Method(RequestMethod),
    LegacyAll,
}

impl From<RequestMethod> for ExcludeRouteRequestMethod {
    fn from(method: RequestMethod) -> Self {
        Self::Method(method)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutePathRegex {
    matcher: RoutePathMatcher,
}

impl RoutePathRegex {
    pub fn exact(path: impl Into<String>) -> Self {
        Self {
            matcher: RoutePathMatcher::Exact(add_leading_slash(&path.into())),
        }
    }

    pub fn prefix(path: impl Into<String>) -> Self {
        Self {
            matcher: RoutePathMatcher::Prefix(add_leading_slash(&path.into())),
        }
    }

    pub fn any() -> Self {
        Self {
            matcher: RoutePathMatcher::Any,
        }
    }

    pub fn exec(&self, path: &str) -> bool {
        match &self.matcher {
            RoutePathMatcher::Exact(expected) => path == expected,
            RoutePathMatcher::Prefix(prefix) => {
                path == prefix || path.starts_with(&format!("{prefix}/"))
            }
            RoutePathMatcher::Any => true,
        }
    }

    pub fn pattern(&self) -> &str {
        match &self.matcher {
            RoutePathMatcher::Exact(pattern) | RoutePathMatcher::Prefix(pattern) => pattern,
            RoutePathMatcher::Any => "*",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum RoutePathMatcher {
    Exact(String),
    Prefix(String),
    Any,
}
