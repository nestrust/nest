//! Source: nestjs-upstream/packages/core/exceptions/external-exceptions-handler.ts.

use crate::core::exceptions::{
    ArgumentsHost, BaseExceptionFilter, Exception, ExceptionObject, ExceptionResponse,
    ExternalExceptionFilter, RuntimeException, RuntimeExceptionKind,
};

pub trait ExternalExceptionFilterFn {
    fn catch(&self, exception: &ExceptionObject, host: &ArgumentsHost) -> Option<String>;
}

pub struct ExternalExceptionFilterMetadata<'a> {
    pub func: &'a dyn ExternalExceptionFilterFn,
    pub exception_metatypes: Vec<RuntimeExceptionKind>,
}

impl<'a> ExternalExceptionFilterMetadata<'a> {
    pub fn new(
        func: &'a dyn ExternalExceptionFilterFn,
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
pub struct ExternalExceptionsHandler<'a> {
    filters: Vec<ExternalExceptionFilterMetadata<'a>>,
    fallback: ExternalExceptionFilter,
}

impl<'a> ExternalExceptionsHandler<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_custom_filters(
        &mut self,
        filters: Vec<ExternalExceptionFilterMetadata<'a>>,
    ) -> Result<(), RuntimeException> {
        self.filters = filters;
        Ok(())
    }

    pub fn next(
        &self,
        exception: ExceptionObject,
        host: &ArgumentsHost,
    ) -> Result<String, ExceptionObject> {
        if let Some(result) = self.invoke_custom_filters(&exception, host) {
            return Ok(result);
        }
        self.fallback.catch(exception, host)
    }

    pub fn invoke_custom_filters(
        &self,
        exception: &ExceptionObject,
        host: &ArgumentsHost,
    ) -> Option<String> {
        self.filters
            .iter()
            .find(|filter| filter.matches(exception))
            .and_then(|filter| filter.func.catch(exception, host))
    }

    pub fn next_result(
        &self,
        result: Result<String, Exception>,
    ) -> Result<String, ExceptionResponse> {
        result.map_err(|exception| {
            BaseExceptionFilter::default()
                .catch(&ExceptionObject::from(exception), &ArgumentsHost::default())
        })
    }
}
