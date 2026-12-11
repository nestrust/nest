use crate::{
    application_config::ExcludeRouteMetadata, router::route_conflict_detector::RoutePattern,
};
pub fn isRequestMethodAll(method: Option<&str>) -> bool {
    method.is_none_or(|s| s.eq_ignore_ascii_case("ALL") || s == "-1")
}
pub fn isRouteExcluded(routes: &[ExcludeRouteMetadata], path: &str, method: &str) -> bool {
    routes.iter().any(|r| {
        (isRequestMethodAll(r.method.as_deref())
            || r.method
                .as_deref()
                .is_some_and(|m| m.eq_ignore_ascii_case(method)))
            && RoutePattern::compile(&r.path)
                .ok()
                .and_then(|p| p.matches(path, true).ok().flatten())
                .is_some()
    })
}

/// Excluding an entire declared route is safe only if its complete path
/// language is covered. A literal exclusion must not remove the prefix from
/// every possible value of a parameter. Runtime URLs use isRouteExcluded.
pub fn isRoutePatternExcluded(
    routes: &[ExcludeRouteMetadata],
    pattern: &str,
    method: &str,
) -> bool {
    let Ok(target) = RoutePattern::compile(pattern) else {
        return false;
    };
    let sources = routes
        .iter()
        .filter(|r| {
            isRequestMethodAll(r.method.as_deref())
                || r.method
                    .as_deref()
                    .is_some_and(|m| m.eq_ignore_ascii_case(method))
        })
        .filter_map(|r| RoutePattern::compile(&r.path).ok())
        .take(257)
        .collect::<Vec<_>>();
    RoutePattern::coveredByAny(&target, &sources)
}
