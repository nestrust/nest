//! Source: nestjs-upstream/packages/core/exceptions/exceptions-handler.ts.

use crate::core::exceptions::{
    ArgumentsHost, BaseExceptionFilter, Exception, ExceptionObject, ExceptionResponse,
    RuntimeException, RuntimeExceptionKind,
};

pub trait ExceptionFilter {
    fn catch(
        &self,
        _exception: &ExceptionObject,
        _host: &ArgumentsHost,
    ) -> Option<ExceptionResponse> {
        None
    }
}

pub struct ExceptionFilterMetadata<'a> {
    pub func: &'a dyn ExceptionFilter,
    pub exception_metatypes: Vec<RuntimeExceptionKind>,
}

impl<'a> ExceptionFilterMetadata<'a> {
    pub fn new(
        func: &'a dyn ExceptionFilter,
        exception_metatypes: Vec<RuntimeExceptionKind>,
    ) -> Self {
        Self {
            func,
            exception_metatypes,
        }
    }

    fn matches(&self, exception: &ExceptionObject) -> bool {
        self.exception_metatypes.is_empty()
            || exception
                .runtime_kind()
                .is_some_and(|kind| self.exception_metatypes.contains(&kind))
    }
}

#[derive(Default)]
pub struct ExceptionsHandler<'a> {
    filters: Vec<ExceptionFilterMetadata<'a>>,
    base_filter: BaseExceptionFilter,
}

impl<'a> ExceptionsHandler<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_custom_filters(
        &mut self,
        filters: Vec<ExceptionFilterMetadata<'a>>,
    ) -> Result<(), RuntimeException> {
        self.filters = filters;
        Ok(())
    }

    pub fn next(&self, exception: &ExceptionObject, ctx: &ArgumentsHost) -> ExceptionResponse {
        self.invoke_custom_filters(exception, ctx)
            .unwrap_or_else(|| self.base_filter.catch(exception, ctx))
    }

    pub fn handle(
        &self,
        exception: &Exception,
        filters: &[&dyn ExceptionFilter],
    ) -> ExceptionResponse {
        let exception = ExceptionObject::from(exception.clone());
        for filter in filters {
            if let Some(response) = filter.catch(&exception, &ArgumentsHost::default()) {
                return response;
            }
        }
        self.base_filter
            .catch(&exception, &ArgumentsHost::default())
    }

    pub fn invoke_custom_filters(
        &self,
        exception: &ExceptionObject,
        ctx: &ArgumentsHost,
    ) -> Option<ExceptionResponse> {
        select_exception_filter_metadata(&self.filters, exception)
            .and_then(|filter| filter.func.catch(exception, ctx))
    }
}

pub fn select_exception_filter_metadata<'a>(
    filters: &'a [ExceptionFilterMetadata<'a>],
    exception: &ExceptionObject,
) -> Option<&'a ExceptionFilterMetadata<'a>> {
    filters.iter().find(|filter| filter.matches(exception))
}
