use crate::{
    contracts::http::{HttpRequest, ResponseRef},
    contracts::http_error::HttpError,
};
use std::{future::Future, pin::Pin, sync::Arc};
pub type FilterFuture = Pin<Box<dyn Future<Output = Result<bool, String>> + Send>>;
pub type ExceptionFilter =
    Arc<dyn Fn(HttpError, Arc<HttpRequest>, ResponseRef) -> FilterFuture + Send + Sync>;
#[derive(Clone)]
pub struct ExceptionFilterMetadata {
    pub statuses: Vec<u16>,
    pub func: ExceptionFilter,
}
impl ExceptionFilterMetadata {
    pub fn matches(&self, error: &HttpError) -> bool {
        self.statuses.is_empty() || self.statuses.contains(&error.status())
    }
}

/// Match by native exception type and/or status. An empty selector catches all.
#[derive(Clone, Default)]
pub struct ExceptionFilterSelector {
    pub statuses: Vec<u16>,
    pub types: Vec<std::any::TypeId>,
}
impl ExceptionFilterSelector {
    pub fn matches(&self, error: &HttpError) -> bool {
        (self.statuses.is_empty() && self.types.is_empty())
            || self.statuses.contains(&error.status())
            || self.types.iter().any(|ty| error.matchesType(*ty))
    }
    pub fn forType<T: Send + Sync + 'static>() -> Self {
        Self {
            statuses: vec![],
            types: vec![std::any::TypeId::of::<T>()],
        }
    }
}
#[derive(Clone)]
pub struct SelectedExceptionFilter {
    pub selector: ExceptionFilterSelector,
    pub func: ExceptionFilter,
}
impl From<ExceptionFilterMetadata> for SelectedExceptionFilter {
    fn from(filter: ExceptionFilterMetadata) -> Self {
        Self {
            selector: ExceptionFilterSelector {
                statuses: filter.statuses,
                types: vec![],
            },
            func: filter.func,
        }
    }
}
