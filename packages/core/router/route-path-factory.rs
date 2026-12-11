use crate::{
    application_config::{
        ApplicationConfig, ExcludeRouteMetadata, GlobalPrefixOptions, VersioningType,
    },
    router::{
        interfaces::route_path_metadata_interface::RoutePathMetadata, utils::isRoutePatternExcluded,
    },
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};
#[derive(Default)]
struct ExclusionVersionPrefixes {
    options: Option<Arc<GlobalPrefixOptions>>,
    entries: BTreeMap<usize, Vec<String>>,
}
/// Single concrete path paired with its declared, unversioned path.
pub struct RoutePathEntry {
    pub path: String,
    pub rawPath: String,
    pub version: Option<Vec<Option<String>>>,
}
pub struct RoutePathFactory {
    applicationConfig: Arc<ApplicationConfig>,
    excludedRouteVersionPrefixes: Mutex<ExclusionVersionPrefixes>,
}
impl RoutePathFactory {
    pub fn new(applicationConfig: Arc<ApplicationConfig>) -> Self {
        Self {
            applicationConfig,
            excludedRouteVersionPrefixes: Mutex::new(ExclusionVersionPrefixes::default()),
        }
    }
    pub fn create(&self, metadata: &RoutePathMetadata, requestMethod: Option<&str>) -> Vec<String> {
        self.createEntries(metadata, requestMethod)
            .into_iter()
            .map(|entry| entry.path)
            .collect()
    }
    pub fn createEntries(
        &self,
        metadata: &RoutePathMetadata,
        requestMethod: Option<&str>,
    ) -> Vec<RoutePathEntry> {
        let options = self.applicationConfig.global_prefix_options_snapshot();
        let versions = self.getVersion(metadata);
        let uri = metadata
            .versioningOptions
            .as_ref()
            .is_some_and(|v| v.strategy.is_uri());
        let prefixes = if uri {
            versions
                .unwrap_or_else(|| vec![None])
                .into_iter()
                .map(|v| {
                    let prefix = v.as_ref().map_or(String::new(), |v| {
                        format!("/{}{v}", self.getVersionPrefix(metadata))
                    });
                    (prefix, Some(vec![v]))
                })
                .collect()
        } else {
            vec![(String::new(), versions)]
        };
        let mut result = vec![];
        let mut seen = std::collections::HashSet::new();
        for (prefix, version) in prefixes {
            let mut paths = vec![prefix.clone()];
            for part in [
                &metadata.modulePath,
                &metadata.ctrlPath,
                &metadata.methodPath,
            ] {
                paths = self.appendToAllIfDefined(paths, part)
            }
            for path in paths {
                let unversioned = path.strip_prefix(&prefix).unwrap_or(&path);
                let route = if metadata.globalPrefix.trim_matches('/').is_empty() {
                    path.clone()
                } else if let Some(method) = requestMethod
                    .filter(|m| isRoutePatternExcluded(&options.exclude, unversioned, m))
                {
                    self.trackExcludedRoute(unversioned, method, &prefix, metadata, &options);
                    path.clone()
                } else {
                    format!(
                        "/{}{}",
                        metadata.globalPrefix.trim_matches('/'),
                        Self::leading_slash(&path)
                    )
                };
                let route = Self::leading_slash(&route);
                let path = Self::normalizePath(&route);
                let rawPath = Self::normalizePath(unversioned);
                if seen.insert((path.clone(), rawPath.clone(), version.clone())) {
                    result.push(RoutePathEntry {
                        path,
                        rawPath,
                        version: version.clone(),
                    });
                }
            }
        }
        result
    }
    fn normalizePath(path: &str) -> String {
        if path.is_empty() || path == "/" {
            return "/".into();
        }
        let path = Self::leading_slash(path);
        path.strip_suffix('/').unwrap_or(&path).to_owned()
    }
    fn leading_slash(path: &str) -> String {
        if path.is_empty() || path.starts_with('/') || path.starts_with("{/") {
            path.into()
        } else {
            format!("/{path}")
        }
    }
    pub fn getVersion(&self, metadata: &RoutePathMetadata) -> Option<Vec<Option<String>>> {
        metadata
            .methodVersion
            .clone()
            .or_else(|| metadata.controllerVersion.clone())
    }
    pub fn getVersionPrefix(&self, metadata: &RoutePathMetadata) -> String {
        match metadata.versioningOptions.as_ref().map(|v| &v.strategy) {
            Some(VersioningType::UriPrefix(prefix)) => metadata
                .uriPrefix
                .clone()
                .unwrap_or_else(|| prefix.clone().unwrap_or_default()),
            Some(VersioningType::Uri) => metadata.uriPrefix.clone().unwrap_or_else(|| "v".into()),
            _ => "v".into(),
        }
    }
    pub fn appendToAllIfDefined(&self, paths: Vec<String>, fragments: &[String]) -> Vec<String> {
        if fragments.is_empty() {
            return paths;
        }
        paths
            .iter()
            .flat_map(|p| fragments.iter().map(move |f| Self::concatPaths(p, f)))
            .collect()
    }
    fn concatPaths(a: &str, b: &str) -> String {
        if b.is_empty() {
            return a.to_owned();
        }
        format!(
            "{}{}",
            a.strip_suffix('/').unwrap_or(a),
            Self::leading_slash(b)
        )
    }
    pub fn isExcludedFromGlobalPrefix(&self, unversioned: &str, method: &str) -> bool {
        isRoutePatternExcluded(
            &self.applicationConfig.getGlobalPrefixOptions().exclude,
            unversioned,
            method,
        )
    }
    fn trackExcludedRoute(
        &self,
        path: &str,
        method: &str,
        prefix: &str,
        metadata: &RoutePathMetadata,
        options: &Arc<GlobalPrefixOptions>,
    ) {
        if metadata.versioningOptions.is_none() && self.applicationConfig.getVersioning().is_some()
        {
            return;
        }
        let mut tracked = self.excludedRouteVersionPrefixes.lock().unwrap();
        if !Arc::ptr_eq(
            options,
            &self.applicationConfig.global_prefix_options_snapshot(),
        ) {
            return;
        }
        if !tracked
            .options
            .as_ref()
            .is_some_and(|old| Arc::ptr_eq(old, options))
        {
            tracked.options = Some(options.clone());
            tracked.entries.clear();
        }
        let Ok(target) = super::route_conflict_detector::RoutePattern::compile(path) else {
            return;
        };
        for (index, r) in options.exclude.iter().enumerate() {
            if (super::utils::isRequestMethodAll(r.method.as_deref())
                || r.method
                    .as_deref()
                    .is_some_and(|m| m.eq_ignore_ascii_case(method)))
                && super::route_conflict_detector::RoutePattern::compile(&r.path)
                    .is_ok_and(|p| p.overlaps(&target))
            {
                let v = tracked.entries.entry(index).or_default();
                if !v.iter().any(|p| p == prefix) {
                    v.push(prefix.into())
                }
            }
        }
    }
    pub fn getExcludedRoutePaths(&self) -> Vec<ExcludeRouteMetadata> {
        let options = self.applicationConfig.global_prefix_options_snapshot();
        let tracked = self.excludedRouteVersionPrefixes.lock().unwrap();
        let entries = tracked
            .options
            .as_ref()
            .filter(|old| Arc::ptr_eq(old, &options))
            .map(|_| &tracked.entries);
        options
            .exclude
            .iter()
            .enumerate()
            .flat_map(|(index, r)| {
                entries
                    .and_then(|entries| entries.get(&index))
                    .cloned()
                    .unwrap_or_else(|| vec![String::new()])
                    .into_iter()
                    .map(move |p| ExcludeRouteMetadata {
                        path: if p.is_empty() {
                            r.path.clone()
                        } else {
                            format!("{}{}", p, Self::leading_slash(&r.path))
                        },
                        method: r.method.clone(),
                    })
            })
            .collect()
    }
}
