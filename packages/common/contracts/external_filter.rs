use super::{
    exception_filter::ExceptionFilterSelector, execution_context_host::ExecutionContextHost,
    http_error::HttpError, instance::Instance,
};
use std::{future::Future, pin::Pin, sync::Arc};
pub type ExternalFilterFuture =
    Pin<Box<dyn Future<Output = Result<Option<Instance>, HttpError>> + Send>>;
pub type ExternalFilterCallback =
    Arc<dyn Fn(HttpError, ExecutionContextHost) -> ExternalFilterFuture + Send + Sync>;
#[derive(Clone)]
pub struct ExternalFilterMetadata {
    pub statuses: Vec<u16>,
    pub func: ExternalFilterCallback,
}
#[derive(Clone)]
pub struct SelectedExternalFilter {
    pub selector: ExceptionFilterSelector,
    pub func: ExternalFilterCallback,
}
impl From<ExternalFilterMetadata> for SelectedExternalFilter {
    fn from(filter: ExternalFilterMetadata) -> Self {
        Self {
            selector: ExceptionFilterSelector {
                statuses: filter.statuses,
                types: vec![],
            },
            func: filter.func,
        }
    }
}
