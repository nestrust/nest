use crate::{
    adapters::{AbstractHttpAdapter, HttpValue, ResponseRef},
    errors::exception_handler::LogSink,
};
pub use nest_common::contracts::http_error::{HttpError, TypedHttpError};
use std::{collections::BTreeMap, sync::Arc};
pub struct BaseExceptionFilter {
    pub(crate) applicationRef: Arc<dyn AbstractHttpAdapter>,
    logger: Option<LogSink>,
}
impl BaseExceptionFilter {
    pub fn new(applicationRef: Arc<dyn AbstractHttpAdapter>) -> Self {
        Self {
            applicationRef,
            logger: None,
        }
    }
    pub fn withLogger(mut self, logger: LogSink) -> Self {
        self.logger = Some(logger);
        self
    }
    pub fn catch(&self, exception: &HttpError, response: &ResponseRef) -> Result<(), String> {
        match exception.responseError() {
            HttpError::Exception {
                status,
                response: body,
                errorCode,
            } if (400..600).contains(status) => {
                if self.applicationRef.isHeadersSent(response) {
                    return self.applicationRef.end(response);
                }
                let body = match body {
                    HttpValue::Object(_) | HttpValue::Array(_) => body.clone(),
                    _ => {
                        let mut m = BTreeMap::from([
                            ("statusCode".into(), HttpValue::Number(*status as f64)),
                            ("message".into(), body.clone()),
                        ]);
                        if let Some(code) = errorCode {
                            m.insert("errorCode".into(), HttpValue::String(code.clone()));
                        }
                        HttpValue::Object(m)
                    }
                };
                self.applicationRef
                    .reply(response, Some(Arc::new(body)), Some(*status))
            }
            _ => self.handleUnknownError(exception, response),
        }
    }
    pub fn handleUnknownError(
        &self,
        error: &HttpError,
        response: &ResponseRef,
    ) -> Result<(), String> {
        error.logUnhandled(self.logger.as_ref());
        if self.applicationRef.isHeadersSent(response) {
            return self.applicationRef.end(response);
        }
        let (status, msg) = if self.isHttpError(error) {
            (error.status(), self.getHttpErrorMessage(error))
        } else {
            (500, "Internal server error".into())
        };
        self.applicationRef.reply(
            response,
            Some(Arc::new(HttpValue::Object(BTreeMap::from([
                ("statusCode".into(), HttpValue::Number(status as f64)),
                ("message".into(), HttpValue::String(msg)),
            ])))),
            Some(status),
        )
    }
    pub fn isExceptionObject(&self, error: &HttpError) -> bool {
        match error.responseError() {
            HttpError::Unknown(s) | HttpError::Http { message: s, .. } => !s.is_empty(),
            HttpError::Exception { .. } => true,
            HttpError::Typed(_) => unreachable!("responseError unwraps typed errors"),
        }
    }
    pub fn isHttpError(&self, error: &HttpError) -> bool {
        matches!(error.responseError(),HttpError::Http{status,message,..} if (400..600).contains(status)&&!message.is_empty())
    }
    pub fn getHttpErrorMessage(&self, error: &HttpError) -> String {
        Self::publicHttpErrorMessage(error)
    }
    pub(crate) fn publicHttpErrorMessage(error: &HttpError) -> String {
        if let HttpError::Http {
            status,
            message,
            expose,
        } = error.responseError()
        {
            if *expose {
                return message.clone();
            }
            return match status {
                400 => "Bad Request",
                401 => "Unauthorized",
                403 => "Forbidden",
                404 => "Not Found",
                405 => "Method Not Allowed",
                406 => "Not Acceptable",
                408 => "Request Timeout",
                409 => "Conflict",
                410 => "Gone",
                412 => "Precondition Failed",
                413 => "Payload Too Large",
                415 => "Unsupported Media Type",
                422 => "Unprocessable Entity",
                429 => "Too Many Requests",
                500 => "Internal Server Error",
                502 => "Bad Gateway",
                503 => "Service Unavailable",
                504 => "Gateway Timeout",
                other => {
                    return hyper::StatusCode::from_u16(*other)
                        .ok()
                        .and_then(|status| status.canonical_reason())
                        .unwrap_or("Internal server error")
                        .to_owned();
                }
            }
            .into();
        }
        "Internal server error".into()
    }
}
