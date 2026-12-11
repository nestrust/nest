//! Port path for upstream `packages/platform-express/adapters/express-adapter.ts`.
//!
//! The Rust runtime target is Axum while preserving the upstream source
//! boundary for parity checks.

use crate::common::enums::HttpStatus;
use crate::core::adapters::{HttpAdapter, HttpAdapterError};
use crate::core::metadata::{RedirectMetadata, RequestMethod, RouteHeaderMetadata, RouteMetadata};
use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{OriginalUri, Path};
use axum::http::header::{CONTENT_TYPE, HeaderName, HeaderValue, LOCATION};
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::Response;
use axum::routing::{any, delete, get, head, options, patch, post, put};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tower_http::cors::{Any as CorsAny, CorsLayer};
use tower_http::services::ServeDir;

use super::utils::get_body_parser_options;
use crate::platform_axum::interfaces::{NestAxumBodyParserOptions, NestAxumBodyParserType};

pub const DEFAULT_JSON_LIMIT_BYTES: usize = 1024 * 1024;
pub const DEFAULT_UPLOAD_FILE_LIMIT_BYTES: usize = 10 * 1024 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlatformResponseState {
    pub status_code: Option<u16>,
    pub headers: Vec<PlatformHeader>,
    pub body: Option<PlatformResponseBody>,
    pub ended_message: Option<String>,
    pub render: Option<RenderDecision>,
    pub redirect: Option<RedirectDecision>,
    pub headers_sent: bool,
    pub sent: bool,
    pub warnings: Vec<String>,
}

impl PlatformResponseState {
    pub fn get_header(&self, name: &str) -> Option<Vec<String>> {
        self.headers
            .iter()
            .find(|header| header.name.eq_ignore_ascii_case(name))
            .map(|header| header.values.clone())
    }

    pub fn get_header_string(&self, name: &str) -> Option<String> {
        self.get_header(name).map(|values| values.join(","))
    }

    pub fn set_header(&mut self, name: impl Into<String>, value: impl Into<String>) {
        let name = name.into();
        let value = value.into();

        if let Some(header) = self
            .headers
            .iter_mut()
            .find(|header| header.name.eq_ignore_ascii_case(&name))
        {
            header.name = name;
            header.values = vec![value];
            return;
        }

        self.headers.push(PlatformHeader {
            name,
            values: vec![value],
        });
    }

    pub fn append_header(&mut self, name: impl Into<String>, value: impl Into<String>) {
        let name = name.into();
        let value = value.into();

        if let Some(header) = self
            .headers
            .iter_mut()
            .find(|header| header.name.eq_ignore_ascii_case(&name))
        {
            header.values.push(value);
            return;
        }

        self.headers.push(PlatformHeader {
            name,
            values: vec![value],
        });
    }

    fn set_header_if_absent(&mut self, name: &str, value: Option<String>) {
        if let Some(value) = value
            && self.get_header(name).is_none()
        {
            self.set_header(name, value);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformHeader {
    pub name: String,
    pub values: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformResponseBody {
    Empty,
    Text(String),
    Json(String),
    Stream(StreamableFileDecision),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamableFileDecision {
    pub stream_id: String,
    pub content_type: Option<String>,
    pub disposition: Option<String>,
    pub length: Option<usize>,
}

impl StreamableFileDecision {
    pub fn new(stream_id: impl Into<String>) -> Self {
        Self {
            stream_id: stream_id.into(),
            content_type: None,
            disposition: None,
            length: None,
        }
    }

    pub fn content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }

    pub fn disposition(mut self, disposition: impl Into<String>) -> Self {
        self.disposition = Some(disposition.into());
        self
    }

    pub fn length(mut self, length: usize) -> Self {
        self.length = Some(length);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterReplyBody {
    Nil,
    Text(String),
    Json(String),
    ErrorObject { status_code: u16, body: String },
    StreamableFile(StreamableFileDecision),
}

impl AdapterReplyBody {
    fn error_status_code(&self) -> Option<u16> {
        match self {
            Self::ErrorObject { status_code, .. } => Some(*status_code),
            _ => None,
        }
    }

    fn into_platform_body(self) -> PlatformResponseBody {
        match self {
            Self::Nil => PlatformResponseBody::Empty,
            Self::Text(body) => PlatformResponseBody::Text(body),
            Self::Json(body) | Self::ErrorObject { body, .. } => PlatformResponseBody::Json(body),
            Self::StreamableFile(streamable) => PlatformResponseBody::Stream(streamable),
        }
    }
}

impl From<&str> for AdapterReplyBody {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for AdapterReplyBody {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderDecision {
    pub view: String,
    pub options: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedirectDecision {
    pub status_code: u16,
    pub url: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AxumAdapterSemantics;

impl AxumAdapterSemantics {
    pub fn reply(
        response: &mut PlatformResponseState,
        body: AdapterReplyBody,
        status_code: Option<u16>,
    ) {
        if let Some(status_code) = status_code {
            response.status_code = Some(status_code);
        }

        if matches!(body, AdapterReplyBody::Nil) {
            response.body = Some(PlatformResponseBody::Empty);
            response.sent = true;
            return;
        }

        if let AdapterReplyBody::StreamableFile(streamable) = body {
            Self::apply_stream_headers(response, &streamable);
            response.body = Some(PlatformResponseBody::Stream(streamable));
            response.sent = true;
            return;
        }

        Self::coerce_error_content_type(response, &body);
        response.body = Some(body.into_platform_body());
        response.sent = true;
    }

    pub fn status(response: &mut PlatformResponseState, status_code: u16) {
        response.status_code = Some(status_code);
    }

    pub fn end(response: &mut PlatformResponseState, message: Option<impl Into<String>>) {
        response.ended_message = message.map(Into::into);
        response.sent = true;
        response.headers_sent = true;
    }

    pub fn render(
        response: &mut PlatformResponseState,
        view: impl Into<String>,
        options: impl Into<String>,
    ) {
        response.render = Some(RenderDecision {
            view: view.into(),
            options: options.into(),
        });
        response.sent = true;
    }

    pub fn redirect(
        response: &mut PlatformResponseState,
        status_code: u16,
        url: impl Into<String>,
    ) {
        response.status_code = Some(status_code);
        response.redirect = Some(RedirectDecision {
            status_code,
            url: url.into(),
        });
        response.sent = true;
    }

    pub fn is_headers_sent(response: &PlatformResponseState) -> bool {
        response.headers_sent
    }

    pub fn get_header(response: &PlatformResponseState, name: &str) -> Option<Vec<String>> {
        response.get_header(name)
    }

    pub fn set_header(
        response: &mut PlatformResponseState,
        name: impl Into<String>,
        value: impl Into<String>,
    ) {
        response.set_header(name, value);
    }

    pub fn append_header(
        response: &mut PlatformResponseState,
        name: impl Into<String>,
        value: impl Into<String>,
    ) {
        response.append_header(name, value);
    }

    fn apply_stream_headers(
        response: &mut PlatformResponseState,
        streamable: &StreamableFileDecision,
    ) {
        response.set_header_if_absent("Content-Type", streamable.content_type.clone());
        response.set_header_if_absent("Content-Disposition", streamable.disposition.clone());
        response.set_header_if_absent(
            "Content-Length",
            streamable.length.map(|length| length.to_string()),
        );
    }

    fn coerce_error_content_type(response: &mut PlatformResponseState, body: &AdapterReplyBody) {
        if !matches!(
            body.error_status_code(),
            Some(status_code) if status_code >= HttpStatus::BadRequest.as_u16()
        ) {
            return;
        }

        if response
            .get_header_string("Content-Type")
            .is_some_and(|content_type| !content_type.starts_with("application/json"))
        {
            response.warnings.push(
                "Content-Type doesn't match Reply body, you might need a custom ExceptionFilter for non-JSON responses"
                    .to_owned(),
            );
            response.set_header("Content-Type", "application/json");
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AxumParserMiddlewareState {
    pub applied_middleware_names: Vec<String>,
    pub registered: Vec<AxumDefaultParserRegistration>,
}

impl AxumParserMiddlewareState {
    pub fn with_applied(mut self, name: impl Into<String>) -> Self {
        self.applied_middleware_names.push(name.into());
        self
    }

    pub fn register_parser_middleware(&mut self, raw_body: bool) {
        let parsers = [
            (
                "jsonParser",
                NestAxumBodyParserType::Json,
                get_body_parser_options(raw_body, None),
            ),
            (
                "urlencodedParser",
                NestAxumBodyParserType::Urlencoded,
                get_body_parser_options(
                    raw_body,
                    Some(NestAxumBodyParserOptions {
                        extra: vec![("extended".to_owned(), "true".to_owned())],
                        ..NestAxumBodyParserOptions::default()
                    }),
                ),
            ),
        ];

        for (middleware_name, parser, options) in parsers {
            if self.is_middleware_applied(middleware_name) {
                continue;
            }

            self.applied_middleware_names
                .push(middleware_name.to_owned());
            self.registered.push(AxumDefaultParserRegistration {
                middleware_name: middleware_name.to_owned(),
                parser,
                options,
            });
        }
    }

    pub fn is_middleware_applied(&self, name: &str) -> bool {
        self.applied_middleware_names
            .iter()
            .any(|applied| applied == name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AxumDefaultParserRegistration {
    pub middleware_name: String,
    pub parser: NestAxumBodyParserType,
    pub options: NestAxumBodyParserOptions,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AxumAdapterConfig {
    pub body: BodyParserConfig,
    pub cors: CorsConfig,
    pub versioning: VersioningConfig,
    pub static_files: Vec<StaticFilesConfig>,
    pub upload: UploadConfig,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyParserConfig {
    pub json: bool,
    pub form: bool,
    pub text: bool,
    pub raw: bool,
    pub limit_bytes: usize,
    pub preserve_raw_body: bool,
}

impl Default for BodyParserConfig {
    fn default() -> Self {
        Self {
            json: true,
            form: true,
            text: true,
            raw: false,
            limit_bytes: DEFAULT_JSON_LIMIT_BYTES,
            preserve_raw_body: false,
        }
    }
}

impl BodyParserConfig {
    pub fn parser_for_content_type(&self, content_type: &str) -> Option<BodyParserKind> {
        let content_type = content_type
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();

        match content_type.as_str() {
            "application/json" | "application/ld+json" if self.json => Some(BodyParserKind::Json),
            "application/x-www-form-urlencoded" if self.form => Some(BodyParserKind::Form),
            "text/plain" if self.text => Some(BodyParserKind::Text),
            "application/octet-stream" if self.raw => Some(BodyParserKind::Raw),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyParserKind {
    Json,
    Form,
    Text,
    Raw,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorsConfig {
    pub enabled: bool,
    pub allow_origins: Vec<String>,
    pub allow_methods: Vec<String>,
    pub allow_headers: Vec<String>,
    pub expose_headers: Vec<String>,
    pub allow_credentials: bool,
    pub max_age_seconds: Option<u64>,
}

impl Default for CorsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            allow_origins: Vec::new(),
            allow_methods: vec![
                "GET".to_owned(),
                "HEAD".to_owned(),
                "PUT".to_owned(),
                "PATCH".to_owned(),
                "POST".to_owned(),
                "DELETE".to_owned(),
            ],
            allow_headers: Vec::new(),
            expose_headers: Vec::new(),
            allow_credentials: false,
            max_age_seconds: None,
        }
    }
}

impl CorsConfig {
    pub fn permissive() -> Self {
        Self {
            enabled: true,
            allow_origins: vec!["*".to_owned()],
            allow_headers: vec!["*".to_owned()],
            ..Self::default()
        }
    }

    pub fn to_cors_layer(&self) -> CorsLayer {
        let mut layer = CorsLayer::new();

        if self.allow_origins.iter().any(|origin| origin == "*") || self.allow_origins.is_empty() {
            layer = layer.allow_origin(CorsAny);
        } else {
            let origins = self
                .allow_origins
                .iter()
                .filter_map(|origin| HeaderValue::from_str(origin).ok())
                .collect::<Vec<_>>();
            if !origins.is_empty() {
                layer = layer.allow_origin(origins);
            }
        }

        if self.allow_methods.iter().any(|method| method == "*") {
            layer = layer.allow_methods(CorsAny);
        } else {
            let methods = self
                .allow_methods
                .iter()
                .filter_map(|method| Method::from_bytes(method.as_bytes()).ok())
                .collect::<Vec<_>>();
            if !methods.is_empty() {
                layer = layer.allow_methods(methods);
            }
        }

        if self.allow_headers.iter().any(|header| header == "*") {
            layer = layer.allow_headers(CorsAny);
        } else {
            let headers = self
                .allow_headers
                .iter()
                .filter_map(|header| HeaderName::from_bytes(header.as_bytes()).ok())
                .collect::<Vec<_>>();
            if !headers.is_empty() {
                layer = layer.allow_headers(headers);
            }
        }

        let exposed_headers = self
            .expose_headers
            .iter()
            .filter_map(|header| HeaderName::from_bytes(header.as_bytes()).ok())
            .collect::<Vec<_>>();
        if !exposed_headers.is_empty() {
            layer = layer.expose_headers(exposed_headers);
        }

        if self.allow_credentials && !self.allow_origins.iter().any(|origin| origin == "*") {
            layer = layer.allow_credentials(true);
        }

        if let Some(max_age) = self.max_age_seconds {
            layer = layer.max_age(Duration::from_secs(max_age));
        }

        layer
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersioningConfig {
    pub strategy: VersioningStrategy,
    pub default_version: Option<String>,
    pub uri_prefix: String,
    pub header_name: String,
    pub media_type_key: String,
}

impl Default for VersioningConfig {
    fn default() -> Self {
        Self {
            strategy: VersioningStrategy::None,
            default_version: None,
            uri_prefix: "v".to_owned(),
            header_name: "X-Version".to_owned(),
            media_type_key: "v".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum VersioningStrategy {
    #[default]
    None,
    Uri,
    Header,
    MediaType,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaticFilesConfig {
    pub mount_path: String,
    pub root_dir: String,
    pub index_file: Option<String>,
    pub fallthrough: bool,
}

impl StaticFilesConfig {
    pub fn new(mount_path: impl Into<String>, root_dir: impl Into<String>) -> Self {
        Self {
            mount_path: normalize_path(&mount_path.into()),
            root_dir: root_dir.into(),
            index_file: Some("index.html".to_owned()),
            fallthrough: true,
        }
    }

    pub fn to_serve_dir(&self) -> ServeDir {
        ServeDir::new(&self.root_dir)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UploadConfig {
    pub multipart: MultipartConfig,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultipartConfig {
    pub enabled: bool,
    pub max_file_size_bytes: usize,
    pub max_files: usize,
    pub storage: UploadStorage,
}

impl Default for MultipartConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            max_file_size_bytes: DEFAULT_UPLOAD_FILE_LIMIT_BYTES,
            max_files: 20,
            storage: UploadStorage::Memory,
        }
    }
}

impl MultipartConfig {
    pub fn memory() -> Self {
        Self {
            enabled: true,
            storage: UploadStorage::Memory,
            ..Self::default()
        }
    }

    pub fn accepts_content_type(&self, content_type: &str) -> bool {
        self.enabled
            && content_type
                .split(';')
                .next()
                .unwrap_or_default()
                .trim()
                .eq_ignore_ascii_case("multipart/form-data")
    }

    pub fn validate_file_count(&self, file_count: usize) -> Result<(), UploadError> {
        if file_count > self.max_files {
            return Err(UploadError::TooManyFiles {
                limit: self.max_files,
                actual: file_count,
            });
        }

        Ok(())
    }

    pub fn validate_file_size(&self, size_bytes: usize) -> Result<(), UploadError> {
        if size_bytes > self.max_file_size_bytes {
            return Err(UploadError::FileTooLarge {
                limit: self.max_file_size_bytes,
                actual: size_bytes,
            });
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum UploadStorage {
    #[default]
    Memory,
    Disk {
        directory: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadError {
    TooManyFiles { limit: usize, actual: usize },
    FileTooLarge { limit: usize, actual: usize },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AxumAdapter {
    config: AxumAdapterConfig,
    routes: Vec<AxumRouteDecision>,
    listen_address: Option<String>,
    closed: bool,
}

impl AxumAdapter {
    pub fn new(config: AxumAdapterConfig) -> Self {
        Self {
            config,
            routes: Vec::new(),
            listen_address: None,
            closed: false,
        }
    }

    pub fn config(&self) -> &AxumAdapterConfig {
        &self.config
    }

    pub fn routes(&self) -> &[AxumRouteDecision] {
        &self.routes
    }

    pub fn listen_address(&self) -> Option<&str> {
        self.listen_address.as_deref()
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    pub fn application_plan(&self) -> AxumApplicationPlan {
        let mut tower_layers = vec![TowerLayerDecision::RequestBodyLimit {
            limit_bytes: self.config.body.limit_bytes,
        }];

        if self.config.cors.enabled {
            tower_layers.push(TowerLayerDecision::Cors(self.config.cors.clone()));
        }

        if self.config.upload.multipart.enabled {
            tower_layers.push(TowerLayerDecision::Multipart {
                max_file_size_bytes: self.config.upload.multipart.max_file_size_bytes,
                max_files: self.config.upload.multipart.max_files,
            });
        }

        AxumApplicationPlan {
            routes: self.routes.clone(),
            tower_layers,
            static_mounts: self.config.static_files.clone(),
            runtime: AxumRuntimeConfig::from(&self.config),
        }
    }

    pub fn create_live_router(&self) -> Router {
        self.application_plan().into_router()
    }

    pub async fn bind_live_listener(
        &self,
        address: impl AsRef<str>,
    ) -> Result<AxumListenerLifecycle, HttpAdapterError> {
        AxumListenerLifecycle::bind(address.as_ref(), self.create_live_router()).await
    }

    pub async fn listen_live(
        &mut self,
        address: &str,
    ) -> Result<AxumListenerLifecycle, HttpAdapterError> {
        self.listen(address)?;
        self.bind_live_listener(address).await
    }
}

impl HttpAdapter for AxumAdapter {
    fn name(&self) -> &str {
        "axum"
    }

    fn register_route(&mut self, route: &RouteMetadata) -> Result<(), HttpAdapterError> {
        if self.closed {
            return Err(HttpAdapterError::new(
                "cannot register route on closed adapter",
            ));
        }

        self.routes.push(AxumRouteDecision::from_route(
            route,
            &self.config.versioning,
        ));
        Ok(())
    }

    fn listen(&mut self, address: &str) -> Result<(), HttpAdapterError> {
        if address.trim().is_empty() {
            return Err(HttpAdapterError::new("listen address cannot be empty"));
        }

        self.closed = false;
        self.listen_address = Some(address.to_owned());
        Ok(())
    }

    fn close(&mut self) -> Result<(), HttpAdapterError> {
        self.closed = true;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AxumApplicationPlan {
    pub routes: Vec<AxumRouteDecision>,
    pub tower_layers: Vec<TowerLayerDecision>,
    pub static_mounts: Vec<StaticFilesConfig>,
    pub runtime: AxumRuntimeConfig,
}

impl AxumApplicationPlan {
    pub fn into_router(self) -> Router {
        let mut router = Router::new();
        let runtime = self.runtime;
        let cors = runtime.cors.clone();

        for route in self.routes {
            let path = route.axum_path.clone();
            let method = route.method;
            let handler_route = route.clone();
            let handler_runtime = runtime.clone();

            router = match method {
                AxumMethodDecision::Method("GET") => router.route(
                    &path,
                    get(
                        move |Path(path_params): Path<HashMap<String, String>>,
                              OriginalUri(uri): OriginalUri,
                              headers: HeaderMap,
                              body: Bytes| {
                            live_route_response(
                                handler_route.clone(),
                                handler_runtime.clone(),
                                path_params,
                                uri,
                                headers,
                                body,
                            )
                        },
                    ),
                ),
                AxumMethodDecision::Method("POST") => router.route(
                    &path,
                    post(
                        move |Path(path_params): Path<HashMap<String, String>>,
                              OriginalUri(uri): OriginalUri,
                              headers: HeaderMap,
                              body: Bytes| {
                            live_route_response(
                                handler_route.clone(),
                                handler_runtime.clone(),
                                path_params,
                                uri,
                                headers,
                                body,
                            )
                        },
                    ),
                ),
                AxumMethodDecision::Method("PUT") => router.route(
                    &path,
                    put(
                        move |Path(path_params): Path<HashMap<String, String>>,
                              OriginalUri(uri): OriginalUri,
                              headers: HeaderMap,
                              body: Bytes| {
                            live_route_response(
                                handler_route.clone(),
                                handler_runtime.clone(),
                                path_params,
                                uri,
                                headers,
                                body,
                            )
                        },
                    ),
                ),
                AxumMethodDecision::Method("PATCH") => router.route(
                    &path,
                    patch(
                        move |Path(path_params): Path<HashMap<String, String>>,
                              OriginalUri(uri): OriginalUri,
                              headers: HeaderMap,
                              body: Bytes| {
                            live_route_response(
                                handler_route.clone(),
                                handler_runtime.clone(),
                                path_params,
                                uri,
                                headers,
                                body,
                            )
                        },
                    ),
                ),
                AxumMethodDecision::Method("DELETE") => router.route(
                    &path,
                    delete(
                        move |Path(path_params): Path<HashMap<String, String>>,
                              OriginalUri(uri): OriginalUri,
                              headers: HeaderMap,
                              body: Bytes| {
                            live_route_response(
                                handler_route.clone(),
                                handler_runtime.clone(),
                                path_params,
                                uri,
                                headers,
                                body,
                            )
                        },
                    ),
                ),
                AxumMethodDecision::Method("OPTIONS") => router.route(
                    &path,
                    options(
                        move |Path(path_params): Path<HashMap<String, String>>,
                              OriginalUri(uri): OriginalUri,
                              headers: HeaderMap,
                              body: Bytes| {
                            live_route_response(
                                handler_route.clone(),
                                handler_runtime.clone(),
                                path_params,
                                uri,
                                headers,
                                body,
                            )
                        },
                    ),
                ),
                AxumMethodDecision::Method("HEAD") => router.route(
                    &path,
                    head(
                        move |Path(path_params): Path<HashMap<String, String>>,
                              OriginalUri(uri): OriginalUri,
                              headers: HeaderMap,
                              body: Bytes| {
                            live_route_response(
                                handler_route.clone(),
                                handler_runtime.clone(),
                                path_params,
                                uri,
                                headers,
                                body,
                            )
                        },
                    ),
                ),
                AxumMethodDecision::Any | AxumMethodDecision::Method(_) => router.route(
                    &path,
                    any(
                        move |Path(path_params): Path<HashMap<String, String>>,
                              OriginalUri(uri): OriginalUri,
                              headers: HeaderMap,
                              body: Bytes| {
                            live_route_response(
                                handler_route.clone(),
                                handler_runtime.clone(),
                                path_params,
                                uri,
                                headers,
                                body,
                            )
                        },
                    ),
                ),
            };
        }

        for static_files in self.static_mounts {
            router = mount_static_files(router, static_files);
        }

        if cors.enabled {
            router = router.layer(cors.to_cors_layer());
        }

        router
    }
}

#[derive(Debug)]
pub struct AxumListenerLifecycle {
    bind_address: String,
    local_addr: SocketAddr,
    shutdown_requested: bool,
    shutdown_signal: Option<oneshot::Sender<()>>,
    server: Option<JoinHandle<Result<(), std::io::Error>>>,
}

impl AxumListenerLifecycle {
    pub async fn bind(address: &str, router: Router) -> Result<Self, HttpAdapterError> {
        if address.trim().is_empty() {
            return Err(HttpAdapterError::new("listen address cannot be empty"));
        }

        let listener = TcpListener::bind(address).await.map_err(|error| {
            HttpAdapterError::new(format!("failed to bind Axum listener: {error}"))
        })?;
        let local_addr = listener.local_addr().map_err(|error| {
            HttpAdapterError::new(format!(
                "failed to read Axum listener local address: {error}"
            ))
        })?;
        let (shutdown_tx, shutdown_rx) = oneshot::channel();

        let server = tokio::spawn(async move {
            axum::serve(listener, router)
                .with_graceful_shutdown(async move {
                    let _ = shutdown_rx.await;
                })
                .await
        });

        Ok(Self {
            bind_address: address.to_owned(),
            local_addr,
            shutdown_requested: false,
            shutdown_signal: Some(shutdown_tx),
            server: Some(server),
        })
    }

    pub fn bind_address(&self) -> &str {
        &self.bind_address
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    pub fn shutdown_requested(&self) -> bool {
        self.shutdown_requested
    }

    pub fn request_shutdown(&mut self) -> bool {
        self.shutdown_requested = true;
        self.shutdown_signal
            .take()
            .is_some_and(|signal| signal.send(()).is_ok())
    }

    pub async fn wait(mut self) -> Result<(), HttpAdapterError> {
        let Some(server) = self.server.take() else {
            return Ok(());
        };

        server
            .await
            .map_err(|error| {
                HttpAdapterError::new(format!("failed to join Axum listener task: {error}"))
            })?
            .map_err(|error| HttpAdapterError::new(format!("Axum listener failed: {error}")))
    }

    pub async fn shutdown_and_wait(mut self) -> Result<(), HttpAdapterError> {
        self.request_shutdown();
        self.wait().await
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TowerLayerDecision {
    RequestBodyLimit {
        limit_bytes: usize,
    },
    Cors(CorsConfig),
    Multipart {
        max_file_size_bytes: usize,
        max_files: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AxumRuntimeConfig {
    pub body: BodyParserConfig,
    pub cors: CorsConfig,
    pub static_files: Vec<StaticFilesConfig>,
    pub upload: UploadConfig,
}

impl AxumRuntimeConfig {
    pub fn snapshot_request(
        &self,
        path_params: HashMap<String, String>,
        uri: Uri,
        headers: &HeaderMap,
        body: &[u8],
    ) -> AxumRuntimeRequest {
        let content_type = header_string(headers, "content-type");
        let body_parser = content_type
            .as_deref()
            .and_then(|value| self.body.parser_for_content_type(value));
        let multipart = content_type
            .as_deref()
            .filter(|value| self.upload.multipart.accepts_content_type(value))
            .map(|value| MultipartRuntimeDecision {
                storage: self.upload.multipart.storage.clone(),
                max_file_size_bytes: self.upload.multipart.max_file_size_bytes,
                max_files: self.upload.multipart.max_files,
                accepted_content_type: value.to_owned(),
            });

        AxumRuntimeRequest {
            path: uri.path().to_owned(),
            query: uri.query().map(str::to_owned),
            path_params,
            content_type,
            body_len: body.len(),
            body: BodyExtractionDecision {
                parser: body_parser,
                body_len: body.len(),
                raw_body: self.body.preserve_raw_body.then(|| body.to_vec()),
            },
            multipart,
        }
    }
}

impl From<&AxumAdapterConfig> for AxumRuntimeConfig {
    fn from(value: &AxumAdapterConfig) -> Self {
        Self {
            body: value.body.clone(),
            cors: value.cors.clone(),
            static_files: value.static_files.clone(),
            upload: value.upload.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AxumRuntimeRequest {
    pub path: String,
    pub query: Option<String>,
    pub path_params: HashMap<String, String>,
    pub content_type: Option<String>,
    pub body_len: usize,
    pub body: BodyExtractionDecision,
    pub multipart: Option<MultipartRuntimeDecision>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyExtractionDecision {
    pub parser: Option<BodyParserKind>,
    pub body_len: usize,
    pub raw_body: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultipartRuntimeDecision {
    pub storage: UploadStorage,
    pub max_file_size_bytes: usize,
    pub max_files: usize,
    pub accepted_content_type: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AxumRouteDecision {
    pub method: AxumMethodDecision,
    pub path: String,
    pub axum_path: String,
    pub path_params: Vec<String>,
    pub handler_id: String,
    pub version: Option<String>,
    pub version_matcher: VersionMatcherDecision,
    pub status_code: Option<u16>,
    pub headers: Vec<RouteHeaderDecision>,
    pub redirect: Option<RedirectDecision>,
    pub render_view: Option<String>,
    pub sse: bool,
}

impl AxumRouteDecision {
    fn from_route(route: &RouteMetadata, versioning: &VersioningConfig) -> Self {
        let version = route
            .version
            .clone()
            .or_else(|| versioning.default_version.clone());
        let path = versioned_path(&route.path, version.as_deref(), versioning);

        Self {
            method: AxumMethodDecision::from(route.method),
            axum_path: axum_path_from_nest_path(&path),
            path_params: path_param_names(&path),
            path,
            handler_id: route.handler_id.as_str().to_owned(),
            version: version.clone(),
            version_matcher: VersionMatcherDecision::from_version(version, versioning),
            status_code: route.status,
            headers: route
                .headers
                .iter()
                .map(RouteHeaderDecision::from)
                .collect(),
            redirect: route.redirect.as_ref().map(RedirectDecision::from),
            render_view: route.render.clone(),
            sse: route.sse,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteHeaderDecision {
    pub name: String,
    pub value: String,
}

impl From<&RouteHeaderMetadata> for RouteHeaderDecision {
    fn from(value: &RouteHeaderMetadata) -> Self {
        Self {
            name: value.name.clone(),
            value: value.value.clone(),
        }
    }
}

impl From<&RedirectMetadata> for RedirectDecision {
    fn from(value: &RedirectMetadata) -> Self {
        Self {
            status_code: value.status_code.unwrap_or(302),
            url: value.url.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxumMethodDecision {
    Method(&'static str),
    Any,
}

impl From<RequestMethod> for AxumMethodDecision {
    fn from(value: RequestMethod) -> Self {
        match value {
            RequestMethod::Get => Self::Method("GET"),
            RequestMethod::Post => Self::Method("POST"),
            RequestMethod::Put => Self::Method("PUT"),
            RequestMethod::Patch => Self::Method("PATCH"),
            RequestMethod::Delete => Self::Method("DELETE"),
            RequestMethod::Options => Self::Method("OPTIONS"),
            RequestMethod::Head => Self::Method("HEAD"),
            RequestMethod::All => Self::Any,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionMatcherDecision {
    None,
    UriSegment { segment: String },
    Header { name: String, value: String },
    MediaType { key: String, value: String },
    Custom,
}

impl VersionMatcherDecision {
    fn from_version(version: Option<String>, versioning: &VersioningConfig) -> Self {
        match (versioning.strategy, version) {
            (VersioningStrategy::None, _) | (_, None) => Self::None,
            (VersioningStrategy::Uri, Some(value)) => Self::UriSegment {
                segment: format!("{}{}", versioning.uri_prefix, value),
            },
            (VersioningStrategy::Header, Some(value)) => Self::Header {
                name: versioning.header_name.clone(),
                value,
            },
            (VersioningStrategy::MediaType, Some(value)) => Self::MediaType {
                key: versioning.media_type_key.clone(),
                value,
            },
            (VersioningStrategy::Custom, Some(_)) => Self::Custom,
        }
    }
}

fn versioned_path(path: &str, version: Option<&str>, versioning: &VersioningConfig) -> String {
    let normalized = normalize_path(path);

    if versioning.strategy != VersioningStrategy::Uri {
        return normalized;
    }

    match version {
        Some(version) => normalize_path(&format!(
            "/{}{}{}",
            versioning.uri_prefix, version, normalized
        )),
        None => normalized,
    }
}

fn normalize_path(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed == "/" {
        return "/".to_owned();
    }

    format!("/{}", trimmed.trim_matches('/'))
}

fn mount_static_files(router: Router, static_files: StaticFilesConfig) -> Router {
    let service = static_files.to_serve_dir();

    if static_files.mount_path == "/" {
        return router.fallback_service(service);
    }

    router.nest_service(&static_files.mount_path, service)
}

async fn live_route_response(
    route: AxumRouteDecision,
    runtime: AxumRuntimeConfig,
    path_params: HashMap<String, String>,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if body.len() > runtime.body.limit_bytes {
        let mut state = PlatformResponseState {
            status_code: Some(StatusCode::PAYLOAD_TOO_LARGE.as_u16()),
            body: Some(PlatformResponseBody::Text("Payload Too Large".to_owned())),
            sent: true,
            ..PlatformResponseState::default()
        };
        apply_cors_headers(&mut state, &runtime.cors);
        return platform_state_to_axum_response(state);
    }

    let request = runtime.snapshot_request(path_params, uri, &headers, &body);
    let mut state = PlatformResponseState::default();

    for header in &route.headers {
        AxumAdapterSemantics::set_header(&mut state, &header.name, &header.value);
    }

    if let Some(parser) = request.body.parser {
        AxumAdapterSemantics::set_header(&mut state, "x-nest-body-parser", format!("{parser:?}"));
    }

    if let Some(multipart) = &request.multipart {
        let storage = match &multipart.storage {
            UploadStorage::Memory => "memory".to_owned(),
            UploadStorage::Disk { directory } => format!("disk:{directory}"),
        };
        AxumAdapterSemantics::set_header(&mut state, "x-nest-multipart-storage", storage);
        AxumAdapterSemantics::set_header(
            &mut state,
            "x-nest-multipart-limits",
            format!(
                "file_size={},files={}",
                multipart.max_file_size_bytes, multipart.max_files
            ),
        );
    }

    if !request.path_params.is_empty() {
        let encoded_params = request
            .path_params
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>()
            .join(",");
        AxumAdapterSemantics::set_header(&mut state, "x-nest-route-params", encoded_params);
    }

    if let Some(redirect) = route.redirect {
        AxumAdapterSemantics::redirect(&mut state, redirect.status_code, redirect.url);
    } else if let Some(view) = route.render_view {
        let render_body = format!("render:{view}");
        AxumAdapterSemantics::render(&mut state, view, "{}");
        state.body = Some(PlatformResponseBody::Text(render_body));
    } else {
        let status_code = route
            .status_code
            .or_else(|| default_status_for(route.method));
        let body = if route.sse {
            AdapterReplyBody::Text(String::new())
        } else {
            AdapterReplyBody::Text(route.handler_id)
        };
        AxumAdapterSemantics::reply(&mut state, body, status_code);
    }

    apply_cors_headers(&mut state, &runtime.cors);
    platform_state_to_axum_response(state)
}

fn platform_state_to_axum_response(state: PlatformResponseState) -> Response {
    let status_code = state.status_code.unwrap_or(200);
    let status = StatusCode::from_u16(status_code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let body_is_json = matches!(state.body, Some(PlatformResponseBody::Json(_)));
    let redirect = state.redirect.clone();
    let body = match state.body {
        Some(PlatformResponseBody::Text(body)) | Some(PlatformResponseBody::Json(body)) => body,
        Some(PlatformResponseBody::Stream(stream)) => stream.stream_id,
        Some(PlatformResponseBody::Empty) | None => state.ended_message.unwrap_or_default(),
    };

    let mut response = Response::builder().status(status);
    if let Some(headers) = response.headers_mut() {
        for header in state.headers {
            if let Ok(name) = HeaderName::from_bytes(header.name.as_bytes()) {
                for value in header.values {
                    if let Ok(value) = HeaderValue::from_str(&value) {
                        headers.append(name.clone(), value);
                    }
                }
            }
        }

        if let Some(redirect) = redirect
            && let Ok(value) = HeaderValue::from_str(&redirect.url)
        {
            headers.insert(LOCATION, value);
        }

        if body_is_json && !headers.contains_key(CONTENT_TYPE) {
            headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        }
    }

    response.body(Body::from(body)).unwrap_or_else(|_| {
        Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Body::empty())
            .expect("valid fallback response")
    })
}

fn default_status_for(method: AxumMethodDecision) -> Option<u16> {
    match method {
        AxumMethodDecision::Method("POST") => Some(201),
        _ => None,
    }
}

fn axum_path_from_nest_path(path: &str) -> String {
    let normalized = normalize_path(path);
    if normalized == "*" || normalized == "/*" {
        return "/{*path}".to_owned();
    }

    normalized
        .split('/')
        .map(|segment| {
            if segment == "*" {
                return "{*path}".to_owned();
            }

            match segment.strip_prefix(':') {
                Some(param) if !param.is_empty() => {
                    let param = param
                        .split_once('(')
                        .map_or(param, |(name, _)| name)
                        .trim_end_matches('?');
                    format!("{{{param}}}")
                }
                _ => segment.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn path_param_names(path: &str) -> Vec<String> {
    normalize_path(path)
        .split('/')
        .filter_map(|segment| {
            if segment == "*" {
                return Some("path".to_owned());
            }

            segment.strip_prefix(':').and_then(|param| {
                let name = param
                    .split_once('(')
                    .map_or(param, |(name, _)| name)
                    .trim_end_matches('?');

                (!name.is_empty()).then(|| name.to_owned())
            })
        })
        .collect()
}

fn apply_cors_headers(response: &mut PlatformResponseState, cors: &CorsConfig) {
    if !cors.enabled {
        return;
    }

    let origins = if cors.allow_origins.is_empty() {
        "*".to_owned()
    } else {
        cors.allow_origins.join(",")
    };
    response.set_header_if_absent("Access-Control-Allow-Origin", Some(origins));

    if !cors.allow_methods.is_empty() {
        response.set_header_if_absent(
            "Access-Control-Allow-Methods",
            Some(cors.allow_methods.join(",")),
        );
    }

    if !cors.allow_headers.is_empty() {
        response.set_header_if_absent(
            "Access-Control-Allow-Headers",
            Some(cors.allow_headers.join(",")),
        );
    }

    if !cors.expose_headers.is_empty() {
        response.set_header_if_absent(
            "Access-Control-Expose-Headers",
            Some(cors.expose_headers.join(",")),
        );
    }

    if cors.allow_credentials {
        response.set_header_if_absent("Access-Control-Allow-Credentials", Some("true".to_owned()));
    }

    if let Some(max_age) = cors.max_age_seconds {
        response.set_header_if_absent("Access-Control-Max-Age", Some(max_age.to_string()));
    }
}

fn header_string(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

#[allow(dead_code)]
fn axum_method_to_http_method(method: AxumMethodDecision) -> Option<Method> {
    match method {
        AxumMethodDecision::Method("GET") => Some(Method::GET),
        AxumMethodDecision::Method("POST") => Some(Method::POST),
        AxumMethodDecision::Method("PUT") => Some(Method::PUT),
        AxumMethodDecision::Method("PATCH") => Some(Method::PATCH),
        AxumMethodDecision::Method("DELETE") => Some(Method::DELETE),
        AxumMethodDecision::Method("OPTIONS") => Some(Method::OPTIONS),
        AxumMethodDecision::Method("HEAD") => Some(Method::HEAD),
        AxumMethodDecision::Any | AxumMethodDecision::Method(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::metadata::{HandlerId, RedirectMetadata, RouteHeaderMetadata};
    use axum::body::to_bytes;
    use axum::http::Request;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};
    use tower::ServiceExt;

    #[tokio::test]
    async fn live_router_dispatches_registered_route_using_axum_reply_semantics() {
        let route = RouteMetadata::new(
            HandlerId::named("CatsController::find_one"),
            RequestMethod::Get,
            "/cats/:id",
        );
        let mut adapter = AxumAdapter::new(AxumAdapterConfig::default());
        adapter.register_route(&route).unwrap();

        let response = adapter
            .create_live_router()
            .oneshot(
                Request::builder()
                    .uri("/cats/42")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get("x-nest-route-params").unwrap(),
            "id=42"
        );
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(&body[..], b"CatsController::find_one");
    }

    #[tokio::test]
    async fn live_router_applies_status_headers_and_post_default_created() {
        let mut route = RouteMetadata::new(
            HandlerId::named("CatsController::create"),
            RequestMethod::Post,
            "/cats",
        );
        route
            .headers
            .push(RouteHeaderMetadata::new("cache-control", "no-store"));

        let mut adapter = AxumAdapter::new(AxumAdapterConfig::default());
        adapter.register_route(&route).unwrap();

        let response = adapter
            .create_live_router()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/cats")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);
        assert_eq!(response.headers().get("cache-control").unwrap(), "no-store");
    }

    #[tokio::test]
    async fn live_router_applies_axum_redirect_metadata() {
        let mut route = RouteMetadata::new(
            HandlerId::named("CatsController::legacy"),
            RequestMethod::Get,
            "/legacy",
        );
        route.redirect = Some(RedirectMetadata {
            url: "/cats".to_owned(),
            status_code: Some(301),
        });

        let mut adapter = AxumAdapter::new(AxumAdapterConfig::default());
        adapter.register_route(&route).unwrap();

        let response = adapter
            .create_live_router()
            .oneshot(
                Request::builder()
                    .uri("/legacy")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::MOVED_PERMANENTLY);
        assert_eq!(response.headers().get(LOCATION).unwrap(), "/cats");
    }

    #[test]
    fn converts_nest_paths_to_axum_paths_and_records_param_names() {
        assert_eq!(axum_path_from_nest_path("/cats/:id"), "/cats/{id}");
        assert_eq!(
            axum_path_from_nest_path("/cats/:id(\\d+)/files/*"),
            "/cats/{id}/files/{*path}"
        );
        assert_eq!(
            path_param_names("/cats/:id(\\d+)/files/*"),
            vec!["id".to_owned(), "path".to_owned()]
        );
    }

    #[tokio::test]
    async fn live_router_applies_cors_and_body_parser_decisions() {
        let route = RouteMetadata::new(
            HandlerId::named("CatsController::create"),
            RequestMethod::Post,
            "/cats",
        );
        let mut adapter = AxumAdapter::new(AxumAdapterConfig {
            cors: CorsConfig::permissive(),
            body: BodyParserConfig {
                preserve_raw_body: true,
                ..BodyParserConfig::default()
            },
            ..AxumAdapterConfig::default()
        });
        adapter.register_route(&route).unwrap();

        let response = adapter
            .create_live_router()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/cats")
                    .header(CONTENT_TYPE, "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);
        assert_eq!(
            response
                .headers()
                .get("access-control-allow-origin")
                .unwrap(),
            "*"
        );
        assert_eq!(
            response.headers().get("x-nest-body-parser").unwrap(),
            "Json"
        );
    }

    #[test]
    fn runtime_request_records_typed_body_and_multipart_decisions() {
        let runtime = AxumRuntimeConfig::from(&AxumAdapterConfig {
            body: BodyParserConfig {
                preserve_raw_body: true,
                ..BodyParserConfig::default()
            },
            upload: UploadConfig {
                multipart: MultipartConfig {
                    enabled: true,
                    max_file_size_bytes: 128,
                    max_files: 2,
                    storage: UploadStorage::Disk {
                        directory: "uploads".to_owned(),
                    },
                },
            },
            ..AxumAdapterConfig::default()
        });
        let mut headers = HeaderMap::new();
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("multipart/form-data; boundary=n"),
        );

        let request = runtime.snapshot_request(
            HashMap::from([("id".to_owned(), "42".to_owned())]),
            "/cats/42?tab=files".parse().unwrap(),
            &headers,
            b"file-body",
        );

        assert_eq!(request.path, "/cats/42");
        assert_eq!(request.query.as_deref(), Some("tab=files"));
        assert_eq!(request.body.body_len, 9);
        assert_eq!(request.body.raw_body.as_deref(), Some(&b"file-body"[..]));
        assert_eq!(request.body.parser, None);
        assert_eq!(
            request.multipart,
            Some(MultipartRuntimeDecision {
                storage: UploadStorage::Disk {
                    directory: "uploads".to_owned()
                },
                max_file_size_bytes: 128,
                max_files: 2,
                accepted_content_type: "multipart/form-data; boundary=n".to_owned(),
            })
        );
    }

    #[tokio::test]
    async fn live_router_serves_static_assets_with_tower_http_serve_dir() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root_dir = std::env::temp_dir().join(format!("nestrs-axum-static-{unique}"));
        fs::create_dir_all(&root_dir).unwrap();
        fs::write(root_dir.join("hello.txt"), "static hello").unwrap();

        let adapter = AxumAdapter::new(AxumAdapterConfig {
            static_files: vec![StaticFilesConfig::new(
                "/assets",
                root_dir.to_string_lossy(),
            )],
            ..AxumAdapterConfig::default()
        });

        let response = adapter
            .create_live_router()
            .oneshot(
                Request::builder()
                    .uri("/assets/hello.txt")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(&body[..], b"static hello");

        let _ = fs::remove_dir_all(root_dir);
    }

    #[tokio::test]
    async fn live_router_reports_multipart_storage_decision() {
        let route = RouteMetadata::new(
            HandlerId::named("CatsController::upload"),
            RequestMethod::Post,
            "/cats/upload",
        );
        let mut adapter = AxumAdapter::new(AxumAdapterConfig {
            upload: UploadConfig {
                multipart: MultipartConfig {
                    enabled: true,
                    max_file_size_bytes: 256,
                    max_files: 3,
                    storage: UploadStorage::Disk {
                        directory: "uploads".to_owned(),
                    },
                },
            },
            ..AxumAdapterConfig::default()
        });
        adapter.register_route(&route).unwrap();

        let response = adapter
            .create_live_router()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/cats/upload")
                    .header(CONTENT_TYPE, "multipart/form-data; boundary=n")
                    .body(Body::from("file-body"))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(
            response.headers().get("x-nest-multipart-storage").unwrap(),
            "disk:uploads"
        );
        assert_eq!(
            response.headers().get("x-nest-multipart-limits").unwrap(),
            "file_size=256,files=3"
        );
    }

    #[tokio::test]
    async fn live_router_rejects_payloads_over_configured_body_limit() {
        let route = RouteMetadata::new(
            HandlerId::named("CatsController::create"),
            RequestMethod::Post,
            "/cats",
        );
        let mut adapter = AxumAdapter::new(AxumAdapterConfig {
            body: BodyParserConfig {
                limit_bytes: 2,
                ..BodyParserConfig::default()
            },
            ..AxumAdapterConfig::default()
        });
        adapter.register_route(&route).unwrap();

        let response = adapter
            .create_live_router()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/cats")
                    .body(Body::from("large"))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[tokio::test]
    async fn live_router_applies_render_decision_as_axum_response() {
        let mut route = RouteMetadata::new(
            HandlerId::named("CatsController::page"),
            RequestMethod::Get,
            "/cats/page",
        );
        route.render = Some("cats/index".to_owned());
        route.status = Some(202);

        let mut adapter = AxumAdapter::new(AxumAdapterConfig::default());
        adapter.register_route(&route).unwrap();

        let response = adapter
            .create_live_router()
            .oneshot(
                Request::builder()
                    .uri("/cats/page")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(&body[..], b"render:cats/index");
    }

    #[tokio::test]
    async fn live_listener_binds_local_addr_and_tracks_shutdown_decision() {
        let route = RouteMetadata::new(
            HandlerId::named("CatsController::find_all"),
            RequestMethod::Get,
            "/cats",
        );
        let mut adapter = AxumAdapter::new(AxumAdapterConfig::default());
        adapter.register_route(&route).unwrap();

        let mut lifecycle = adapter.listen_live("127.0.0.1:0").await.unwrap();

        assert_eq!(adapter.listen_address(), Some("127.0.0.1:0"));
        assert_eq!(lifecycle.bind_address(), "127.0.0.1:0");
        assert!(lifecycle.local_addr().port() > 0);
        assert!(!lifecycle.shutdown_requested());

        assert!(lifecycle.request_shutdown());
        assert!(lifecycle.shutdown_requested());
        lifecycle.wait().await.unwrap();
    }
}
