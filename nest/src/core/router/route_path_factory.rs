//! Source: nestjs-upstream/packages/core/router/route-path-factory.ts.

use crate::core::router::RoutePathMetadata;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoutePathFactory;

impl RoutePathFactory {
    pub fn create(
        &self,
        global_prefix: Option<&str>,
        controller_path: &str,
        route_path: &str,
    ) -> String {
        let parts = [
            global_prefix.unwrap_or_default(),
            controller_path,
            route_path,
        ];
        let path = parts
            .iter()
            .filter_map(|part| {
                let trimmed = part.trim_matches('/');
                (!trimmed.is_empty()).then_some(trimmed)
            })
            .collect::<Vec<_>>()
            .join("/");

        format!("/{path}")
    }

    pub fn create_from_metadata(&self, metadata: &RoutePathMetadata<'_>) -> Vec<String> {
        let mut paths = vec![String::new()];

        if let Some(version) = metadata.method_version.or(metadata.controller_version) {
            paths = paths
                .into_iter()
                .map(|path| append_path(&path, &format!("v{version}")))
                .collect();
        }

        for fragment in [
            metadata.module_path,
            metadata.controller_path,
            metadata.method_path,
        ]
        .into_iter()
        .flatten()
        {
            paths = paths
                .into_iter()
                .flat_map(|path| {
                    split_path_variants(fragment)
                        .into_iter()
                        .map(move |fragment| append_path(&path, &fragment))
                })
                .collect();
        }

        paths
            .into_iter()
            .map(|path| match metadata.global_prefix {
                Some(prefix) => append_path(prefix, &path),
                None => path,
            })
            .map(|path| normalize_path(&path))
            .collect()
    }
}

pub(crate) fn split_path_variants(path: &str) -> Vec<String> {
    path.split('|').map(normalize_path).collect()
}

pub(crate) fn normalize_path(path: &str) -> String {
    let joined = path
        .split('/')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("/");
    if joined.is_empty() {
        "/".to_owned()
    } else {
        format!("/{joined}")
    }
}

pub(crate) fn append_path(base: &str, fragment: &str) -> String {
    let base = base.trim_matches('/');
    let fragment = fragment.trim_matches('/');
    match (base.is_empty(), fragment.is_empty()) {
        (true, true) => String::new(),
        (true, false) => format!("/{fragment}"),
        (false, true) => format!("/{base}"),
        (false, false) => format!("/{base}/{fragment}"),
    }
}

pub(crate) fn add_leading_slash(path: &str) -> String {
    if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    }
}
