//! Source: nestjs-upstream/packages/core/router/router-response-controller.ts.

use std::collections::BTreeMap;
use std::fmt;

use crate::common::enums::HttpStatus;
use crate::core::metadata::RequestMethod;
use crate::core::router::{
    AdditionalHeaders, MessageEvent, RouteValue, SseStream, WritableHeaderStream,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomHeader {
    pub name: String,
    pub value: HeaderValue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeaderValue {
    Static(String),
    Deferred(String),
}

impl HeaderValue {
    pub fn resolve(&self) -> &str {
        match self {
            Self::Static(value) | Self::Deferred(value) => value,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedirectResponse {
    pub url: String,
    pub status_code: Option<u16>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouterResponse {
    pub status_code: Option<u16>,
    pub headers: BTreeMap<String, String>,
    pub body: Option<RouteValue>,
    pub redirect: Option<(u16, String)>,
    pub render: Option<(String, RouteValue)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouterSseOptions {
    pub additional_headers: Option<AdditionalHeaders>,
    pub status_code: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouterSseError {
    pub message: String,
}

impl fmt::Display for RouterSseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.message)
    }
}

impl std::error::Error for RouterSseError {}

pub trait RouterHttpServer {
    fn reply(&self, response: &mut RouterResponse, result: RouteValue, status_code: Option<u16>);
    fn redirect(&self, response: &mut RouterResponse, status_code: u16, url: &str);
    fn render(&self, response: &mut RouterResponse, template: &str, result: RouteValue);
    fn set_header(&self, response: &mut RouterResponse, name: &str, value: &str);
    fn status(&self, response: &mut RouterResponse, status_code: u16);
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InMemoryRouterHttpServer;

impl RouterHttpServer for InMemoryRouterHttpServer {
    fn reply(&self, response: &mut RouterResponse, result: RouteValue, status_code: Option<u16>) {
        response.body = Some(result);
        if let Some(status_code) = status_code {
            response.status_code = Some(status_code);
        }
    }

    fn redirect(&self, response: &mut RouterResponse, status_code: u16, url: &str) {
        response.redirect = Some((status_code, url.to_owned()));
        response.status_code = Some(status_code);
    }

    fn render(&self, response: &mut RouterResponse, template: &str, result: RouteValue) {
        response.render = Some((template.to_owned(), result));
    }

    fn set_header(&self, response: &mut RouterResponse, name: &str, value: &str) {
        response.headers.insert(name.to_owned(), value.to_owned());
    }

    fn status(&self, response: &mut RouterResponse, status_code: u16) {
        response.status_code = Some(status_code);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouterResponseController<TServer = InMemoryRouterHttpServer> {
    application_ref: TServer,
}

impl Default for RouterResponseController<InMemoryRouterHttpServer> {
    fn default() -> Self {
        Self::new(InMemoryRouterHttpServer)
    }
}

impl<TServer: RouterHttpServer> RouterResponseController<TServer> {
    pub fn new(application_ref: TServer) -> Self {
        Self { application_ref }
    }

    /// Port of `RouterResponseController.apply`.
    pub fn apply(
        &self,
        result: RouteValue,
        response: &mut RouterResponse,
        http_status_code: Option<u16>,
    ) {
        self.application_ref
            .reply(response, result, http_status_code);
    }

    /// Port of `RouterResponseController.redirect`.
    pub fn redirect(
        &self,
        result: Option<RedirectResponse>,
        response: &mut RouterResponse,
        redirect_response: RedirectResponse,
    ) {
        let status_code = result
            .as_ref()
            .and_then(|value| value.status_code)
            .or(redirect_response.status_code)
            .unwrap_or(HttpStatus::Found.as_u16());
        let url = result
            .as_ref()
            .map(|value| value.url.as_str())
            .unwrap_or(redirect_response.url.as_str());

        self.application_ref.redirect(response, status_code, url);
    }

    /// Port of `RouterResponseController.render`.
    pub fn render(&self, result: RouteValue, response: &mut RouterResponse, template: &str) {
        self.application_ref.render(response, template, result);
    }

    pub fn transform_to_result(&self, result_or_deferred: RouteValue) -> RouteValue {
        result_or_deferred
    }

    pub fn get_status_by_method(&self, request_method: RequestMethod) -> u16 {
        match request_method {
            RequestMethod::Post => HttpStatus::Created.as_u16(),
            _ => HttpStatus::Ok.as_u16(),
        }
    }

    pub fn set_headers(&self, response: &mut RouterResponse, headers: &[CustomHeader]) {
        for header in headers {
            self.application_ref
                .set_header(response, &header.name, header.value.resolve());
        }
    }

    pub fn set_status(&self, response: &mut RouterResponse, status_code: u16) {
        self.application_ref.status(response, status_code);
    }

    /// Rust analogue of `RouterResponseController.sse`.
    ///
    /// Upstream accepts an RxJS Observable and validates that shape at runtime.
    /// Rust callers provide an iterator of message results instead. Errors
    /// before header commit are returned so filters can still set status; errors
    /// after commit are written as SSE `error` events.
    pub fn sse(
        &self,
        result: impl IntoIterator<Item = Result<MessageEvent, String>>,
        response: &mut WritableHeaderStream,
        options: Option<RouterSseOptions>,
    ) -> Result<(), RouterSseError> {
        if response.writable_ended {
            return Ok(());
        }

        let options = options.unwrap_or_default();
        let mut stream = SseStream::default();
        let status_code = options.status_code.or(response.status_code).unwrap_or(200);
        stream.pipe(response, options.additional_headers, Some(status_code));

        for item in result {
            match item {
                Ok(mut message) => stream.write_message(response, &mut message),
                Err(message) if stream.headers_committed() => {
                    let mut error_message = MessageEvent {
                        data: Some(RouteValue::String(message)),
                        event_type: Some("error".to_owned()),
                        id: None,
                        retry: None,
                    };
                    stream.write_message(response, &mut error_message);
                    break;
                }
                Err(message) => return Err(RouterSseError { message }),
            }
        }

        response.writable_ended = true;
        Ok(())
    }
}
