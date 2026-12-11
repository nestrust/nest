use super::routes_mapper::RouteInfo;
use crate::{
    application_config::{ApplicationConfig, VersioningOptions},
    router::{
        interfaces::route_path_metadata_interface::RoutePathMetadata,
        route_path_factory::RoutePathFactory,
    },
};
use std::sync::Arc;
pub struct RouteInfoPathExtractor {
    config: Arc<ApplicationConfig>,
    factory: RoutePathFactory,
    servedControllerRoutes: Vec<(String, RouteInfo)>,
    caseSensitive: bool,
}
impl RouteInfoPathExtractor {
    pub fn new(config: Arc<ApplicationConfig>) -> Self {
        Self {
            factory: RoutePathFactory::new(config.clone()),
            config,
            servedControllerRoutes: vec![],
            caseSensitive: true,
        }
    }
    pub fn withCaseSensitivity(mut self, caseSensitive: bool) -> Self {
        self.caseSensitive = caseSensitive;
        self
    }
    /// Use the routes already discovered by the router, not another scan of macro descriptors.
    pub fn withControllerRoutes(
        mut self,
        routes: &[crate::router::interfaces::resolved_route_interface::ResolvedRoute],
    ) -> Self {
        let mapper = super::routes_mapper::RoutesMapper;
        self.servedControllerRoutes = routes
            .iter()
            .filter_map(|route| {
                route
                    .rawPath
                    .as_ref()
                    .map(|raw| (raw.clone(), mapper.mapRouteToRouteInfo(route)))
            })
            .collect();
        self
    }
    pub fn extractPathsFrom(&self, route: &RouteInfo) -> Vec<String> {
        self.extractMountRoutesFrom(route)
            .into_iter()
            .map(|r| r.path)
            .collect()
    }
    fn extractNonWildcardPathsFrom(&self, route: &RouteInfo) -> Vec<String> {
        let snapshot = self.config.getVersioningWithDefault();
        let controllerVersion = Self::unversionedRouteDefaults(snapshot.as_ref());
        let versioningOptions = snapshot.map(|(options, _)| options);
        self.factory.create(
            &RoutePathMetadata {
                globalPrefix: self.config.getGlobalPrefix(),
                methodPath: vec![route.path.clone()],
                // An empty URI version array mounts middleware on the bare path.
                controllerVersion: route
                    .version
                    .clone()
                    .or(controllerVersion)
                    .filter(|versions| !versions.is_empty()),
                versioningOptions,
                ..Default::default()
            },
            route.method.as_deref().or(Some("ALL")),
        )
    }
    fn getVersionOfUnversionedRoutes(&self) -> Option<Vec<Option<String>>> {
        Self::unversionedRouteDefaults(self.config.getVersioningWithDefault().as_ref())
    }
    fn unversionedRouteDefaults(
        snapshot: Option<&(
            crate::application_config::VersioningOptions,
            Option<Vec<Option<String>>>,
        )>,
    ) -> Option<Vec<Option<String>>> {
        let (options, defaults) = snapshot?;
        if !options.strategy.is_uri() {
            return None;
        }
        let mut result = vec![None];
        if let Some(defaults) = defaults {
            for version in defaults {
                if !result.contains(version) {
                    result.push(version.clone());
                }
            }
        }
        Some(result)
    }
    pub fn extractPathFrom(&self, route: &RouteInfo) -> Vec<String> {
        if route.version.is_none() && Self::isAWildcard(&route.path) {
            return vec![if route.path.starts_with('/') {
                route.path.clone()
            } else {
                format!("/{}", route.path)
            }];
        }
        self.extractNonWildcardPathsFrom(route)
    }
    fn isAWildcard(path: &str) -> bool {
        matches!(path, "*" | "(.*)" | "/(.*)")
            || path.starts_with("/*")
            || path
                .strip_prefix("/{")
                .is_some_and(|rest| rest.contains('}'))
    }
    /// Mount a logical route and any concrete global-prefix exclusion it covers.
    /// Dynamic controller mounts require a bounded pattern-inclusion proof.
    pub fn extractMountRoutesFrom(&self, route: &RouteInfo) -> Vec<RouteInfo> {
        let mut served = if Self::isAWildcard(&route.path) {
            self.extractWildcardMountRoutesFrom(route)
        } else {
            let mut candidates = vec![route.clone()];
            candidates.extend(self.extractExcludedRoutesCoveredBy(route, true));
            self.toServedRoutes(candidates, Self::extractNonWildcardPathsFrom)
        };
        for additional in self.extractControllerRoutesCoveredBy(route) {
            if !served.contains(&additional) {
                served.push(additional);
            }
        }
        served
    }
    fn extractWildcardMountRoutesFrom(&self, route: &RouteInfo) -> Vec<RouteInfo> {
        let prefix = self.config.getGlobalPrefix();
        let prefix = prefix.trim_matches('/');
        let prefix = if prefix.is_empty() {
            String::new()
        } else {
            format!("/{prefix}")
        };
        let versioningOptions = self.config.getVersioning().filter(|v| v.strategy.is_uri());
        let usesUriVersioning = versioningOptions.is_some();
        let versions = wildcardVersionLimit(route);
        let versionPrefix = self.factory.getVersionPrefix(&RoutePathMetadata {
            versioningOptions,
            ..Default::default()
        });
        let versionPaths = match (usesUriVersioning, versions) {
            (true, Some(versions)) => versions
                .iter()
                .flatten()
                .map(|version| format!("/{versionPrefix}{version}"))
                .collect::<Vec<_>>(),
            _ => vec![String::new()],
        };
        let mut served = Vec::new();
        for path in &versionPaths {
            let base = format!("{prefix}{path}");
            if !base.is_empty() {
                // A method on a literal path requests an exact mount in Core.
                served.push(RouteInfo {
                    path: base.clone(),
                    method: Some(route.method.as_deref().unwrap_or("ALL").into()),
                    ..route.clone()
                });
            }
            served.push(RouteInfo {
                path: format!("{base}/{}", route.path.trim_start_matches('/')),
                ..route.clone()
            });
        }
        if prefix.is_empty() {
            return served;
        }
        let mut exclusionPaths = versionPaths;
        if usesUriVersioning && versions.is_none() {
            exclusionPaths.push(format!("/{versionPrefix}:nestUriVersion"));
        }
        for excluded in self.extractExcludedRoutesCoveredBy(route, true) {
            for versionPath in &exclusionPaths {
                let path = format!("{versionPath}/{}", excluded.path.trim_start_matches('/'));
                let entry = RouteInfo {
                    path,
                    ..excluded.clone()
                };
                if !served.contains(&entry) {
                    served.push(entry);
                }
            }
        }
        served
    }
    /// Inclusion can use the router's known served routes; never use this to broaden an exclusion.
    pub fn extractControllerRoutesCoveredBy(&self, route: &RouteInfo) -> Vec<RouteInfo> {
        use super::utils::CompiledRoute;
        let mut source = route.clone();
        source.method = if route.method.is_none() {
            None
        } else {
            Some("ALL".into())
        };
        let Ok(compiled) =
            CompiledRoute::new(source).map(|r| r.withCaseSensitivity(self.caseSensitive))
        else {
            return vec![];
        };
        let uri = self
            .config
            .getVersioning()
            .is_some_and(|v| v.strategy.is_uri());
        let versions = if Self::isAWildcard(&route.path) {
            wildcardVersionLimit(route).map(<[Option<String>]>::to_vec)
        } else {
            route
                .version
                .clone()
                .or_else(|| self.getVersionOfUnversionedRoutes())
        };
        let mut covered = Vec::new();
        for (raw, target) in &self.servedControllerRoutes {
            let Some(method) =
                Self::coveredMethod(route.method.as_deref(), target.method.as_deref())
            else {
                continue;
            };
            if uri
                && let Some(versions) = &versions
                && !target
                    .version
                    .as_ref()
                    .is_some_and(|vs| vs.iter().any(|v| versions.contains(v)))
            {
                continue;
            }
            if !compiled.coversPathPattern(raw) {
                continue;
            }
            if uri && let Some(versions) = &versions {
                let allowed = self.extractNonWildcardPathsFrom(&RouteInfo {
                    path: raw.clone(),
                    method: Some(method.clone()),
                    version: Some(versions.clone()),
                });
                if !allowed.iter().any(|path| {
                    path == &target.path
                        || (!self.caseSensitive && path.eq_ignore_ascii_case(&target.path))
                }) {
                    continue;
                }
            }
            covered.push(RouteInfo {
                path: target.path.clone(),
                method: Some(method),
                version: route.version.clone(),
            });
        }
        covered
    }
    fn coveredMethod(mount: Option<&str>, served: Option<&str>) -> Option<String> {
        use crate::router::utils::isRequestMethodAll;
        let (a, b) = (mount.unwrap_or("ALL"), served.unwrap_or("ALL"));
        if isRequestMethodAll(mount) {
            Some(b.into())
        } else if isRequestMethodAll(served) || a.eq_ignore_ascii_case(b) {
            Some(a.to_ascii_uppercase())
        } else if (a.eq_ignore_ascii_case("GET") && b.eq_ignore_ascii_case("HEAD"))
            || (a.eq_ignore_ascii_case("HEAD") && b.eq_ignore_ascii_case("GET"))
        {
            Some("HEAD".into())
        } else {
            None
        }
    }
    fn toServedRoutes(
        &self,
        candidates: Vec<RouteInfo>,
        extract: fn(&Self, &RouteInfo) -> Vec<String>,
    ) -> Vec<RouteInfo> {
        let mut result = Vec::new();
        for route in candidates {
            for path in extract(self, &route) {
                let served = RouteInfo {
                    path,
                    ..route.clone()
                };
                if !result.contains(&served) {
                    result.push(served);
                }
            }
        }
        result
    }
    fn extractExcludedRoutesCoveredBy(&self, route: &RouteInfo, mount: bool) -> Vec<RouteInfo> {
        use super::utils::{CompiledRoute, isStaticPath};
        use crate::router::utils::isRequestMethodAll;
        let mut source = route.clone();
        if !mount && source.method.is_none() {
            source.method = Some("ALL".into());
        }
        let Ok(compiled) =
            CompiledRoute::new(source).map(|r| r.withCaseSensitivity(self.caseSensitive))
        else {
            return vec![];
        };
        let wildcardMount = mount && Self::isAWildcard(&route.path);
        let mut result = Vec::new();
        for excluded in self.config.getGlobalPrefixOptions().exclude {
            // Never broaden an exclusion based on a regex overlap or on a dynamic declaration.
            let staticPath = isStaticPath(&excluded.path);
            if !staticPath && !wildcardMount {
                continue;
            }
            let method = if isRequestMethodAll(excluded.method.as_deref()) {
                route.method.clone()
            } else if isRequestMethodAll(route.method.as_deref())
                || excluded
                    .method
                    .as_deref()
                    .zip(route.method.as_deref())
                    .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
            {
                excluded.method.clone()
            } else {
                continue;
            };
            let covered = if !staticPath {
                compiled.coversPathPattern(&excluded.path)
            } else {
                let request = crate::adapters::HttpRequest::new(
                    method
                        .as_deref()
                        .filter(|m| *m != "ALL" && *m != "-1")
                        .unwrap_or("GET"),
                    format!("/{}", excluded.path.trim_matches('/')),
                );
                if mount {
                    compiled.matches(&request).unwrap_or(false)
                } else {
                    compiled.matchesSecurityExclusion(&request.path, &request.method, None)
                }
            };
            if covered {
                // A concrete route here must remain exact even when the original mount was a subtree.
                result.push(RouteInfo {
                    path: excluded.path,
                    method: method.or(Some("ALL".into())),
                    version: route.version.clone(),
                });
            }
        }
        result
    }
    pub fn extractExclusionsFrom(&self, route: &RouteInfo) -> Vec<RouteInfo> {
        let mut candidates = vec![route.clone()];
        if !Self::isAWildcard(&route.path) {
            candidates.extend(self.extractExcludedRoutesCoveredBy(route, false));
        }
        self.toServedRoutes(candidates, Self::extractPathFrom)
    }
    pub fn getVersioningOptions(&self) -> Option<VersioningOptions> {
        self.config.getVersioning()
    }
}

fn wildcardVersionLimit(route: &RouteInfo) -> Option<&[Option<String>]> {
    route
        .version
        .as_deref()
        .filter(|versions| !versions.is_empty() && versions.iter().all(Option::is_some))
}
