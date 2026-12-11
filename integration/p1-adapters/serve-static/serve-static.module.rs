use nest_core::{
    NestApplication, StaticAssetsFallbackOptions, StaticAssetsOptions, TransformIndexHtml,
    router::route_conflict_detector::RoutePattern,
};
use regex::Regex;
use serve_static::{RenderPath, ServeStaticModuleOptions, StaticIndexOption};
use std::{path::Path, sync::Arc};

pub struct ServeStaticModule;

impl ServeStaticModule {
    pub fn mount(
        app: &NestApplication,
        config: &ServeStaticModuleOptions,
        global_prefix: &str,
    ) -> Result<(), String> {
        Self::mount_with_transform(app, config, global_prefix, None)
    }

    pub fn mount_with_transform(
        app: &NestApplication,
        config: &ServeStaticModuleOptions,
        global_prefix: &str,
        transform_index_html: Option<TransformIndexHtml>,
    ) -> Result<(), String> {
        let root = config.rootPath.as_deref().unwrap_or(Path::new("client"));
        let mut options = StaticAssetsOptions::default();
        let base = config.serveRoot.as_deref().unwrap_or("/").trim_matches('/');
        let configured_prefix = app.getConfig().getGlobalPrefix();
        let prefix = if config.useGlobalPrefix {
            if global_prefix.is_empty() {
                configured_prefix.trim_matches('/')
            } else {
                global_prefix.trim_matches('/')
            }
        } else {
            ""
        };
        options.mountPath = format!(
            "/{}",
            [prefix, base]
                .into_iter()
                .filter(|item| !item.is_empty())
                .collect::<Vec<_>>()
                .join("/")
        );
        let mut index_files = None;
        if let Some(static_options) = &config.serveStaticOptions {
            options.indexFile = match &static_options.index {
                StaticIndexOption::Default => options.indexFile,
                StaticIndexOption::Disabled => None,
                StaticIndexOption::File(file) => Some(file.clone()),
                StaticIndexOption::Files(files) => {
                    index_files = Some(files.clone());
                    None
                }
            };
            options.allowDotfiles = static_options.dotfiles.as_deref() == Some("allow");
            if static_options.cacheControl == Some(false) {
                options.cacheControl.clear();
            }
        }
        let mount = options.mountPath.trim_end_matches('/').to_string();
        let render = match &config.renderPath {
            Some(RenderPath::Path(path)) => {
                MatchPath::Route(RoutePattern::compile(&route_path(path))?)
            }
            Some(RenderPath::RegExp(pattern)) => {
                MatchPath::Regex(Regex::new(pattern).map_err(|error| error.to_string())?)
            }
            None => MatchPath::Route(RoutePattern::compile("/{*any}")?),
        };
        let excluded = config
            .exclude
            .iter()
            .map(|path| RoutePattern::compile(&route_path(path)))
            .collect::<Result<Vec<_>, _>>()?;
        let case_sensitive = app.getHttpAdapter().getRouteMatchingOptions().caseSensitive;
        app.useStaticAssetsWithFallback(
            root,
            options,
            StaticAssetsFallbackOptions {
                matches: Arc::new(move |path| {
                    let Some(relative) = path.strip_prefix(&mount) else {
                        return false;
                    };
                    if !relative.is_empty() && !relative.starts_with('/') {
                        return false;
                    }
                    let relative = if relative.is_empty() { "/" } else { relative };
                    !excluded
                        .iter()
                        .any(|pattern| matches!(pattern.matches(path, case_sensitive), Ok(Some(_))))
                        && render.matches(relative, case_sensitive)
                }),
                transformIndexHtml: transform_index_html,
                indexFiles: index_files,
            },
        )
    }
}

fn route_path(path: &str) -> String {
    format!("/{}", path.trim_start_matches('/'))
}

enum MatchPath {
    Route(RoutePattern),
    Regex(Regex),
}

impl MatchPath {
    fn matches(&self, path: &str, case_sensitive: bool) -> bool {
        match self {
            Self::Route(pattern) => matches!(pattern.matches(path, case_sensitive), Ok(Some(_))),
            Self::Regex(pattern) => pattern.is_match(path),
        }
    }
}
