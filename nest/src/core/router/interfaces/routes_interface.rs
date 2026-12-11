//! Source: nestjs-upstream/packages/core/router/interfaces/routes.interface.ts.

use crate::core::metadata::{HandlerId, InjectionToken, RequestMethod, RouteMetadata};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteTreeItem {
    Route {
        module: InjectionToken,
        path: String,
        children: Vec<RouteTreeItem>,
    },
    Module(InjectionToken),
}

pub type Routes = Vec<RouteTreeItem>;

impl RouteTreeItem {
    pub fn route(module: InjectionToken, path: impl Into<String>) -> Self {
        Self::Route {
            module,
            path: path.into(),
            children: Vec::new(),
        }
    }

    pub fn route_with_children(
        module: InjectionToken,
        path: impl Into<String>,
        children: Vec<RouteTreeItem>,
    ) -> Self {
        Self::Route {
            module,
            path: path.into(),
            children,
        }
    }

    pub fn module(module: InjectionToken) -> Self {
        Self::Module(module)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteInfo {
    pub path: String,
    pub method: String,
    pub handler_id: Option<HandlerId>,
    pub method_name: Option<String>,
    pub version: Option<crate::core::middleware::VersionValue>,
}

impl RouteInfo {
    pub fn new(path: impl Into<String>, method: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            method: method.into(),
            handler_id: None,
            method_name: None,
            version: None,
        }
    }

    pub fn with_handler(mut self, handler_id: HandlerId) -> Self {
        self.handler_id = Some(handler_id);
        self
    }

    pub fn with_method_name(mut self, method_name: impl Into<String>) -> Self {
        self.method_name = Some(method_name.into());
        self
    }

    pub fn from_metadata(route: &RouteMetadata) -> Self {
        Self {
            path: route.path.clone(),
            method: request_method_label(route.method).to_owned(),
            handler_id: Some(route.handler_id.clone()),
            method_name: Some(route.handler_id.method_name().to_owned()),
            version: route
                .version
                .clone()
                .map(crate::core::middleware::VersionValue::Single),
        }
    }
}

pub fn request_method_label(method: RequestMethod) -> &'static str {
    match method {
        RequestMethod::Get => "GET",
        RequestMethod::Post => "POST",
        RequestMethod::Put => "PUT",
        RequestMethod::Patch => "PATCH",
        RequestMethod::Delete => "DELETE",
        RequestMethod::Options => "OPTIONS",
        RequestMethod::Head => "HEAD",
        RequestMethod::All => "ALL",
    }
}
