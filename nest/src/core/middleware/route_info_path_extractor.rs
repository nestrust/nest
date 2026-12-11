//! Source: nestjs-upstream/packages/core/middleware/route-info-path-extractor.ts.

use crate::core::application_config::ApplicationConfig;
use crate::core::metadata::RequestMethod;
use crate::core::router::{ExcludeRouteMetadata, RouteInfo, add_leading_slash, is_route_excluded};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiddlewareVersioningType {
    Uri,
    Header,
    MediaType,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionValue {
    Single(String),
    Multiple(Vec<String>),
    Neutral,
}

impl From<&str> for VersionValue {
    fn from(value: &str) -> Self {
        Self::Single(value.to_owned())
    }
}

impl From<String> for VersionValue {
    fn from(value: String) -> Self {
        Self::Single(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MiddlewareVersioningOptions {
    pub versioning_type: MiddlewareVersioningType,
    pub prefix: String,
    pub default_version: Option<VersionValue>,
}

impl Default for MiddlewareVersioningOptions {
    fn default() -> Self {
        Self {
            versioning_type: MiddlewareVersioningType::Uri,
            prefix: "v".to_owned(),
            default_version: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteInfoPathExtractor {
    prefix_path: String,
    excluded_global_prefix_routes: Vec<ExcludeRouteMetadata>,
    versioning_config: Option<MiddlewareVersioningOptions>,
}

impl RouteInfoPathExtractor {
    /// Port of `packages/core/middleware/route-info-path-extractor.ts`.
    pub fn new(application_config: &ApplicationConfig) -> Self {
        Self {
            prefix_path: normalize_prefix_path(application_config.get_global_prefix()),
            excluded_global_prefix_routes: application_config
                .get_global_prefix_options()
                .exclude
                .clone(),
            versioning_config: application_config.get_versioning().cloned(),
        }
    }

    pub fn with_prefix_path(mut self, prefix_path: impl AsRef<str>) -> Self {
        self.prefix_path = normalize_prefix_path(prefix_path.as_ref());
        self
    }

    pub fn with_excluded_global_prefix_routes(mut self, routes: Vec<ExcludeRouteMetadata>) -> Self {
        self.excluded_global_prefix_routes = routes;
        self
    }

    pub fn with_versioning(mut self, versioning: MiddlewareVersioningOptions) -> Self {
        self.versioning_config = Some(versioning);
        self
    }

    pub fn extract_paths_from(&self, route: &RouteInfo) -> Vec<String> {
        let version_paths = self.extract_version_path_from(route.version.as_ref());

        if self.is_a_wildcard(&route.path) {
            let mut entries = if !version_paths.is_empty() {
                version_paths
                    .iter()
                    .flat_map(|version_path| {
                        [
                            format!("{}{version_path}$", self.prefix_path),
                            format!(
                                "{}{}{}",
                                self.prefix_path,
                                version_path,
                                add_leading_slash(&route.path)
                            ),
                        ]
                    })
                    .collect::<Vec<_>>()
            } else if self.prefix_path.is_empty() {
                vec![add_leading_slash(&route.path)]
            } else {
                vec![
                    format!("{}$", self.prefix_path),
                    format!("{}{}", self.prefix_path, add_leading_slash(&route.path)),
                ]
            };

            entries.extend(self.excluded_global_prefix_routes.iter().flat_map(|route| {
                if version_paths.is_empty() {
                    vec![add_leading_slash(&route.path)]
                } else {
                    version_paths
                        .iter()
                        .map(|version_path| {
                            format!("{version_path}{}", add_leading_slash(&route.path))
                        })
                        .collect()
                }
            }));
            return entries;
        }

        self.extract_non_wildcard_paths_from(route)
    }

    pub fn extract_path_from(&self, route: &RouteInfo) -> Vec<String> {
        if self.is_a_wildcard(&route.path) && route.version.is_none() {
            return vec![add_leading_slash(&route.path)];
        }

        self.extract_non_wildcard_paths_from(route)
    }

    fn is_a_wildcard(&self, path: &str) -> bool {
        matches!(path, "*" | "/*" | "/*/" | "(.*)" | "/(.*)")
            || path.starts_with("/{")
            || path.starts_with("/*")
    }

    fn extract_non_wildcard_paths_from(&self, route: &RouteInfo) -> Vec<String> {
        let version_paths = self.extract_version_path_from(route.version.as_ref());
        let request_method = RequestMethod::from_label(&route.method);

        if is_route_excluded(
            &self.excluded_global_prefix_routes,
            &route.path,
            request_method,
        ) {
            if version_paths.is_empty() {
                return vec![add_leading_slash(&route.path)];
            }

            return version_paths
                .iter()
                .map(|version_path| format!("{version_path}{}", add_leading_slash(&route.path)))
                .collect();
        }

        if version_paths.is_empty() {
            return vec![format!(
                "{}{}",
                self.prefix_path,
                add_leading_slash(&route.path)
            )];
        }

        version_paths
            .iter()
            .map(|version_path| {
                format!(
                    "{}{}{}",
                    self.prefix_path,
                    version_path,
                    add_leading_slash(&route.path)
                )
            })
            .collect()
    }

    fn extract_version_path_from(&self, version_value: Option<&VersionValue>) -> Vec<String> {
        let Some(version_value) = version_value else {
            return Vec::new();
        };
        let Some(versioning_config) = &self.versioning_config else {
            return Vec::new();
        };
        if versioning_config.versioning_type != MiddlewareVersioningType::Uri {
            return Vec::new();
        }

        match version_value {
            VersionValue::Single(version) => {
                vec![add_leading_slash(&format!(
                    "{}{}",
                    versioning_config.prefix, version
                ))]
            }
            VersionValue::Multiple(versions) => versions
                .iter()
                .map(|version| {
                    add_leading_slash(&format!("{}{}", versioning_config.prefix, version))
                })
                .collect(),
            VersionValue::Neutral => Vec::new(),
        }
    }
}

fn normalize_prefix_path(path: &str) -> String {
    if path.is_empty() {
        String::new()
    } else {
        strip_end_slash(&add_leading_slash(path))
    }
}

fn strip_end_slash(path: &str) -> String {
    if path != "/" {
        path.trim_end_matches('/').to_owned()
    } else {
        path.to_owned()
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
