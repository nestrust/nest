use crate::router::interfaces::resolved_route_interface::ResolvedRoute;
pub use nest_common::contracts::route_info::RouteInfo;
pub struct RoutesMapper;
impl RoutesMapper {
    /// Explicit route registration is already at its served path, including URI version.
    pub fn mapRouteToRouteInfo(&self, route: &ResolvedRoute) -> RouteInfo {
        self.getRouteInfoFromObject(&RouteInfo {
            path: route.path.clone(),
            method: Some(route.method.clone()),
            version: route.version.clone(),
        })
    }
    pub fn mapControllersToRouteInfo(&self, routes: &[ResolvedRoute]) -> Vec<RouteInfo> {
        let mut result = Vec::new();
        for route in routes {
            let info = self.mapRouteToRouteInfo(route);
            if !result.contains(&info) {
                result.push(info);
            }
        }
        result
    }
    pub fn getRouteInfoFromPath(&self, path: &str) -> RouteInfo {
        // None retains the native bare-path subtree matching API.
        RouteInfo::new(Self::normalizeGlobalPath(path), None)
    }
    pub fn getRouteInfoFromObject(&self, route: &RouteInfo) -> RouteInfo {
        RouteInfo {
            path: Self::normalizeGlobalPath(&route.path),
            ..route.clone()
        }
    }
    fn normalizeGlobalPath(path: &str) -> String {
        if path.starts_with('/') || path.starts_with("{/") {
            path.to_owned()
        } else {
            format!("/{path}")
        }
    }
    /// The Rust descriptor replaces prototype reflection; caller supplies every host module path.
    pub fn getRouteInfoFromController(
        &self,
        methods: &[crate::router::paths_explorer::RouteDefinition],
        controllerPaths: &[String],
        modulePaths: &[String],
        controllerVersion: Option<Vec<Option<String>>>,
        versioning: Option<&crate::application_config::VersioningOptions>,
    ) -> Vec<RouteInfo> {
        let default = versioning
            .filter(|v| !v.defaultVersion.is_empty())
            .map(|v| {
                v.defaultVersion
                    .iter()
                    .cloned()
                    .map(Some)
                    .collect::<Vec<_>>()
            });
        self.getRouteInfoFromControllerWithDefault(
            methods,
            controllerPaths,
            modulePaths,
            controllerVersion,
            versioning.is_some(),
            default,
        )
    }
    /// Typed counterpart for configurations with VERSION_NEUTRAL defaults.
    pub fn getRouteInfoFromControllerWithDefault(
        &self,
        methods: &[crate::router::paths_explorer::RouteDefinition],
        controllerPaths: &[String],
        modulePaths: &[String],
        controllerVersion: Option<Vec<Option<String>>>,
        versioning: bool,
        default: Option<Vec<Option<String>>>,
    ) -> Vec<RouteInfo> {
        let root = [String::new()];
        let controllers = if controllerPaths.is_empty() {
            &root[..]
        } else {
            controllerPaths
        };
        let modules = if modulePaths.is_empty() {
            &root[..]
        } else {
            modulePaths
        };
        let mut result = Vec::new();
        for controller in controllers {
            for module in modules {
                for method in methods {
                    for path in &method.path {
                        let version = if versioning {
                            method
                                .version
                                .clone()
                                .or_else(|| controllerVersion.clone())
                                .or_else(|| default.clone())
                        } else {
                            None
                        };
                        let info = Self::toRouteInfo(
                            module,
                            controller,
                            path,
                            &method.requestMethod,
                            version,
                        );
                        if !result.contains(&info) {
                            result.push(info);
                        }
                    }
                }
            }
        }
        result
    }
    fn toRouteInfo(
        module: &str,
        controller: &str,
        path: &str,
        method: &str,
        version: Option<Vec<Option<String>>>,
    ) -> RouteInfo {
        let mut joined = String::new();
        for fragment in [module, controller, path]
            .into_iter()
            .filter(|p| !p.is_empty())
        {
            if joined.ends_with('/') {
                joined.pop();
            }
            joined.push_str(&Self::normalizeGlobalPath(fragment));
        }
        if joined.len() > 1 && joined.ends_with('/') {
            joined.pop();
        }
        if joined.is_empty() {
            joined.push('/');
        }
        RouteInfo {
            path: joined,
            method: Some(method.to_ascii_uppercase()),
            version,
        }
    }
}
