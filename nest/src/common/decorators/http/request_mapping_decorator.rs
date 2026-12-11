use crate::common::enums::RequestMethod;
use crate::core::metadata::{HandlerId, RedirectMetadata, RouteHeaderMetadata, RouteMetadata};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub method: RequestMethod,
    pub path: String,
    pub status: Option<u16>,
    pub headers: Vec<RouteHeaderMetadata>,
    pub redirect: Option<RedirectMetadata>,
    pub render: Option<String>,
    pub sse: bool,
    pub version: Option<String>,
}

impl Route {
    pub fn new(method: RequestMethod, path: impl Into<String>) -> Self {
        Self {
            method,
            path: path.into(),
            status: None,
            headers: Vec::new(),
            redirect: None,
            render: None,
            sse: false,
            version: None,
        }
    }

    pub fn get(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::Get, path)
    }

    pub fn post(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::Post, path)
    }

    pub fn put(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::Put, path)
    }

    pub fn patch(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::Patch, path)
    }

    pub fn delete(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::Delete, path)
    }

    pub fn options(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::Options, path)
    }

    pub fn head(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::Head, path)
    }

    pub fn all(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::All, path)
    }

    pub fn search(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::Search, path)
    }

    pub fn propfind(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::Propfind, path)
    }

    pub fn proppatch(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::Proppatch, path)
    }

    pub fn mkcol(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::Mkcol, path)
    }

    pub fn copy(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::Copy, path)
    }

    pub fn move_(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::Move, path)
    }

    pub fn lock(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::Lock, path)
    }

    pub fn unlock(path: impl Into<String>) -> Self {
        Self::new(RequestMethod::Unlock, path)
    }

    pub fn metadata_for(self, handler_id: HandlerId) -> RouteMetadata {
        let mut metadata = RouteMetadata::new(handler_id, self.method.into(), self.path);
        metadata.status = self.status;
        metadata.headers = self.headers;
        metadata.redirect = self.redirect;
        metadata.render = self.render;
        metadata.sse = self.sse;
        metadata.version = self.version;
        metadata
    }
}

impl From<RequestMethod> for crate::core::metadata::RequestMethod {
    fn from(value: RequestMethod) -> Self {
        match value {
            RequestMethod::Get => Self::Get,
            RequestMethod::Post => Self::Post,
            RequestMethod::Put => Self::Put,
            RequestMethod::Delete => Self::Delete,
            RequestMethod::Patch => Self::Patch,
            RequestMethod::All => Self::All,
            RequestMethod::Options => Self::Options,
            RequestMethod::Head => Self::Head,
            RequestMethod::Search
            | RequestMethod::Propfind
            | RequestMethod::Proppatch
            | RequestMethod::Mkcol
            | RequestMethod::Copy
            | RequestMethod::Move
            | RequestMethod::Lock
            | RequestMethod::Unlock => Self::All,
        }
    }
}
