//! Source: nestjs-upstream/packages/core/router/legacy-route-converter.ts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyRouteConversion {
    pub route: String,
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LegacyRouteConverter;

impl LegacyRouteConverter {
    const UNSUPPORTED_PATH_MESSAGE: &'static str = "Unsupported route path";

    /// Port of `packages/core/router/legacy-route-converter.ts`.
    pub fn try_convert(route: &str, logs: bool) -> String {
        Self::try_convert_result(route, logs).route
    }

    pub fn try_convert_result(route: &str, logs: bool) -> LegacyRouteConversion {
        let route_with_leading_slash = if route.starts_with('/') {
            route.to_owned()
        } else {
            format!("/{route}")
        };
        let normalized_route = if route.ends_with('/') {
            route_with_leading_slash
        } else {
            format!("{route_with_leading_slash}/")
        };

        if normalized_route.ends_with("/(.*)/") {
            let warning = (normalized_route != "/(.*)/" && logs).then(|| Self::warning(route));
            return LegacyRouteConversion {
                route: route.replacen("(.*)", "{*path}", 1),
                warning,
            };
        }

        if normalized_route.ends_with("/*/") {
            let warning = (normalized_route != "/*/" && logs).then(|| Self::warning(route));
            return LegacyRouteConversion {
                route: route.replacen('*', "{*path}", 1),
                warning,
            };
        }

        if normalized_route.ends_with("/+/") {
            return LegacyRouteConversion {
                route: route.replacen("/+", "/*path", 1),
                warning: logs.then(|| Self::warning(route)),
            };
        }

        if normalized_route.contains("/*/") {
            return LegacyRouteConversion {
                route: replace_middle_wildcard_segments(route),
                warning: logs.then(|| Self::warning(route)),
            };
        }

        LegacyRouteConversion {
            route: route.to_owned(),
            warning: None,
        }
    }

    pub fn print_error(route: &str) -> String {
        format!(
            "{}: \"{}\". In previous versions, the symbols ?, *, and + were used to denote optional or repeating path parameters. The latest version of \"path-to-regexp\" now requires the use of named parameters. For example, instead of using a route like /users/* to capture all routes starting with \"/users\", you should use /users/*path. For more details, refer to the migration guide.",
            Self::UNSUPPORTED_PATH_MESSAGE,
            route
        )
    }

    pub fn print_warning(route: &str) -> String {
        Self::warning(route)
    }

    fn warning(route: &str) -> String {
        format!("{} Attempting to auto-convert...", Self::print_error(route))
    }
}

fn replace_middle_wildcard_segments(route: &str) -> String {
    let mut converted = String::with_capacity(route.len());
    let mut remainder = route;
    let mut consumed = 0;

    while let Some(index) = remainder.find("/*/") {
        let offset = consumed + index;
        converted.push_str(&remainder[..index]);
        converted.push_str(&format!("/*path{offset}/"));
        consumed += index + 3;
        remainder = &remainder[index + 3..];
    }

    converted.push_str(remainder);
    converted
}
