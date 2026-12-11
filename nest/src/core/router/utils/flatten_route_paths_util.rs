//! Source: nestjs-upstream/packages/core/router/utils/flatten-route-paths.util.ts.

use crate::core::metadata::InjectionToken;
use crate::core::router::{RouteTreeItem, normalize_path};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlattenedRoutePath {
    pub module: InjectionToken,
    pub path: String,
}

/// Port of `packages/core/router/utils/flatten-route-paths.util.ts`.
pub fn flatten_route_paths(routes: &mut [RouteTreeItem]) -> Vec<FlattenedRoutePath> {
    let mut result = Vec::new();

    for item in routes {
        let RouteTreeItem::Route {
            module,
            path,
            children,
        } = item
        else {
            continue;
        };

        if !path.is_empty() {
            result.push(FlattenedRoutePath {
                module: module.clone(),
                path: path.clone(),
            });
        }

        for child in children.iter_mut() {
            match child {
                RouteTreeItem::Route {
                    path: child_path, ..
                } => {
                    *child_path =
                        normalize_path(&(normalize_path(path) + &normalize_path(child_path)));
                }
                RouteTreeItem::Module(child_module) => {
                    result.push(FlattenedRoutePath {
                        module: child_module.clone(),
                        path: path.clone(),
                    });
                }
            }
        }

        result.extend(flatten_route_paths(children));
    }

    result
}
