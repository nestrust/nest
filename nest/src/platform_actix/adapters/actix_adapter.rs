//! Actix Web-backed Rust port of upstream `adapters/fastify-adapter.ts`.

use crate::common::enums::{HttpStatus, RequestMethod};
use crate::common::interfaces::{
    CorsOptions, CorsOrigin, StaticOrigin, VersionValue, VersioningOptions,
};
use crate::core::adapters::{HttpAdapter, HttpAdapterError};
use crate::core::metadata::RouteMetadata;
use crate::platform_actix::decorators::ActixRouteMetadata;
use crate::platform_actix::interfaces::{
    ActixStaticOptions, ActixViewOptions, NestActixBodyParserOptions,
};
use actix_web::dev::ResourceDef;
use actix_web::http::Method as ActixHttpMethod;
use actix_web::http::header::HeaderName;
use actix_web::{HttpResponse, Resource, Route, web};
use serde_json::{Map as JsonMap, Value as JsonValue};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActixInstanceState {
    pub supported_methods: BTreeSet<String>,
    pub routes: Vec<ActixRegisteredRoute>,
    pub app_plan: ActixAppPlan,
    pub plugins: Vec<ActixPluginRegistration>,
    pub content_type_parsers: Vec<ActixBodyParserRegistration>,
    pub middleware: Vec<Vec<JsonValue>>,
    pub listen_options: Vec<ActixListenOptions>,
    pub closed: bool,
    pub initial_config: ActixServerOptions,
    pub static_assets: Vec<ActixStaticOptions>,
    pub view_engine: Option<ActixViewOptions>,
    pub cors: Option<CorsOptions>,
}

impl ActixInstanceState {
    pub fn new() -> Self {
        let mut instance = Self::default();
        for method in ["DELETE", "GET", "HEAD", "PATCH", "POST", "PUT", "OPTIONS"] {
            instance.supported_methods.insert(method.to_owned());
        }
        instance
    }

    pub fn add_http_method(&mut self, method: impl Into<String>) {
        self.supported_methods.insert(method.into());
    }

    pub fn route(&mut self, route: ActixRegisteredRoute) {
        self.app_plan.routes.push(ActixRouteRecord::from(&route));
        self.routes.push(route);
    }

    pub fn use_middleware(&mut self, args: Vec<JsonValue>) {
        self.app_plan
            .middleware
            .push(ActixMiddlewareRecord::from_args(&args));
        self.middleware.push(args);
    }

    pub fn enable_cors(&mut self, options: Option<CorsOptions>) {
        self.app_plan.cors = Some(ActixCorsRecord::new(options.clone()));
        self.cors = options;
    }

    pub fn use_static_assets(&mut self, options: ActixStaticOptions) {
        self.app_plan
            .static_assets
            .push(ActixStaticAssetRecord::from(&options));
        self.static_assets.push(options);
    }

    pub fn set_view_engine(&mut self, options: ActixViewOptions) {
        self.app_plan.view_engine = Some(ActixViewRecord::from(&options));
        self.view_engine = Some(options);
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActixServerOptions {
    pub body_limit: Option<usize>,
    pub ignore_duplicate_slashes: Option<bool>,
    pub ignore_trailing_slash: Option<bool>,
    pub case_sensitive: Option<bool>,
    pub use_semicolon_delimiter: Option<bool>,
    pub router_options: ActixRouterOptions,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActixRouterOptions {
    pub ignore_duplicate_slashes: Option<bool>,
    pub ignore_trailing_slash: Option<bool>,
    pub case_sensitive: Option<bool>,
    pub use_semicolon_delimiter: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixPluginRegistration {
    pub plugin: String,
    pub options: Option<JsonValue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixBodyParserRegistration {
    pub content_type: String,
    pub raw_body: bool,
    pub options: NestActixBodyParserOptions,
    pub parser: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixListenOptions {
    pub port: Option<u16>,
    pub host: Option<String>,
    pub path: Option<String>,
    pub backlog: Option<u32>,
}

impl ActixListenOptions {
    pub fn port(port: u16) -> Self {
        Self {
            port: Some(port),
            host: None,
            path: None,
            backlog: None,
        }
    }

    pub fn with_host(mut self, host: impl Into<String>) -> Self {
        self.host = Some(host.into());
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActixHandlerMetadata {
    pub name: String,
    pub version: Option<VersionValue>,
    pub metadata: ActixRouteMetadata,
}

impl ActixHandlerMetadata {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: None,
            metadata: ActixRouteMetadata::default(),
        }
    }

    pub fn with_version(mut self, version: VersionValue) -> Self {
        self.version = Some(version);
        self
    }

    pub fn with_metadata(mut self, metadata: ActixRouteMetadata) -> Self {
        self.metadata = metadata;
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActixRouteOptions {
    pub constraints: JsonMap<String, JsonValue>,
    pub config: JsonMap<String, JsonValue>,
    pub schema: JsonValue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixRegisteredRoute {
    pub method: String,
    pub url: String,
    pub handler: String,
    pub options: ActixRouteOptions,
}

impl ActixRegisteredRoute {
    pub fn actix_http_method(&self) -> Option<ActixHttpMethod> {
        actix_http_method_from_token(&self.method)
    }

    pub fn actix_path_pattern(&self) -> String {
        actix_route_path_pattern(&self.url)
    }

    pub fn actix_resource_def(&self) -> ResourceDef {
        ResourceDef::new(self.actix_path_pattern())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActixAppPlan {
    pub routes: Vec<ActixRouteRecord>,
    pub middleware: Vec<ActixMiddlewareRecord>,
    pub static_assets: Vec<ActixStaticAssetRecord>,
    pub cors: Option<ActixCorsRecord>,
    pub view_engine: Option<ActixViewRecord>,
}

impl ActixAppPlan {
    pub fn builder() -> ActixAppPlanBuilder {
        ActixAppPlanBuilder::default()
    }

    pub fn from_instance(instance: &ActixInstanceState) -> Self {
        let mut builder = Self::builder();
        for route in &instance.routes {
            builder = builder.route(route);
        }
        for middleware in &instance.middleware {
            builder = builder.middleware_args(middleware);
        }
        for static_assets in &instance.static_assets {
            builder = builder.static_assets(static_assets);
        }
        if let Some(cors) = instance.cors.as_ref() {
            builder = builder.cors(cors.clone());
        }
        if let Some(view_engine) = instance.view_engine.as_ref() {
            builder = builder.view_engine(view_engine);
        }
        builder.build()
    }

    pub fn configure_services(&self, cfg: &mut web::ServiceConfig) {
        if let Some(view_engine) = self.view_engine.as_ref() {
            cfg.app_data(view_engine.to_actix_app_data());
        }

        for static_assets in &self.static_assets {
            if let Some(files) = static_assets.to_actix_files() {
                cfg.service(files);
            }
        }

        for route in &self.routes {
            cfg.service(route.to_actix_resource());
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActixAppPlanBuilder {
    plan: ActixAppPlan,
}

impl ActixAppPlanBuilder {
    pub fn route(mut self, route: &ActixRegisteredRoute) -> Self {
        self.plan.routes.push(ActixRouteRecord::from(route));
        self
    }

    pub fn middleware_args(mut self, args: &[JsonValue]) -> Self {
        self.plan
            .middleware
            .push(ActixMiddlewareRecord::from_args(args));
        self
    }

    pub fn static_assets(mut self, options: &ActixStaticOptions) -> Self {
        self.plan
            .static_assets
            .push(ActixStaticAssetRecord::from(options));
        self
    }

    pub fn cors(mut self, options: CorsOptions) -> Self {
        self.plan.cors = Some(ActixCorsRecord::new(Some(options)));
        self
    }

    pub fn view_engine(mut self, options: &ActixViewOptions) -> Self {
        self.plan.view_engine = Some(ActixViewRecord::from(options));
        self
    }

    pub fn build(self) -> ActixAppPlan {
        self.plan
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixRouteRecord {
    pub method_token: String,
    pub method: Option<ActixHttpMethod>,
    pub path: String,
    pub actix_path: String,
    pub resource: ResourceDef,
    pub handler: String,
    pub options: ActixRouteOptions,
}

impl ActixRouteRecord {
    pub fn to_actix_route(&self) -> Route {
        match self.method.clone() {
            Some(method) => web::method(method),
            None => web::route(),
        }
    }

    pub fn to_actix_resource(&self) -> Resource {
        let handler = self.handler.clone();
        let route = self.to_actix_route().to(move || {
            let handler = handler.clone();
            async move {
                HttpResponse::Ok()
                    .insert_header(("x-nest-handler", handler))
                    .finish()
            }
        });
        web::resource(self.actix_path.clone()).route(route)
    }
}

impl From<&ActixRegisteredRoute> for ActixRouteRecord {
    fn from(route: &ActixRegisteredRoute) -> Self {
        let actix_path = route.actix_path_pattern();
        Self {
            method_token: route.method.clone(),
            method: route.actix_http_method(),
            path: route.url.clone(),
            resource: ResourceDef::new(actix_path.clone()),
            actix_path,
            handler: route.handler.clone(),
            options: route.options.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixMiddlewareRecord {
    pub path: Option<String>,
    pub actix_path: Option<String>,
    pub resource: Option<ResourceDef>,
    pub handler: String,
}

impl ActixMiddlewareRecord {
    pub fn from_args(args: &[JsonValue]) -> Self {
        let path = args
            .first()
            .and_then(JsonValue::as_str)
            .filter(|_| args.len() > 1)
            .map(ToOwned::to_owned);
        let handler = args
            .iter()
            .skip(usize::from(path.is_some()))
            .find_map(JsonValue::as_str)
            .unwrap_or("<middleware>")
            .to_owned();
        let actix_path = path.as_deref().map(actix_route_path_pattern);
        let resource = actix_path
            .as_deref()
            .map(|path| ResourceDef::prefix(path.to_owned()));

        Self {
            path,
            actix_path,
            resource,
            handler,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixStaticAssetRecord {
    pub mount_path: String,
    pub actix_mount_path: String,
    pub resource: ResourceDef,
    pub roots: Vec<PathBuf>,
    pub options: ActixStaticOptions,
}

impl ActixStaticAssetRecord {
    pub fn to_actix_files(&self) -> Option<actix_files::Files> {
        self.roots
            .first()
            .map(|root| actix_files::Files::new(&self.mount_path, root))
    }
}

impl From<&ActixStaticOptions> for ActixStaticAssetRecord {
    fn from(options: &ActixStaticOptions) -> Self {
        let mount_path = options.prefix.clone().unwrap_or_else(|| "/".to_owned());
        let actix_mount_path = actix_route_path_pattern(&mount_path);
        Self {
            resource: ResourceDef::prefix(actix_mount_path.clone()),
            actix_mount_path,
            mount_path,
            roots: options.root.iter().map(PathBuf::from).collect(),
            options: options.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixCorsRecord {
    pub options: Option<CorsOptions>,
    pub allowed_methods: Vec<ActixHttpMethod>,
    pub allowed_headers: Vec<HeaderName>,
    pub exposed_headers: Vec<HeaderName>,
    pub origins: Vec<String>,
    pub supports_credentials: bool,
    pub max_age: Option<usize>,
}

impl ActixCorsRecord {
    pub fn new(options: Option<CorsOptions>) -> Self {
        let allowed_methods = options
            .as_ref()
            .and_then(|options| options.methods.as_ref())
            .map(|methods| {
                methods
                    .iter()
                    .filter_map(|method| actix_http_method_from_token(method))
                    .collect()
            })
            .unwrap_or_default();
        let allowed_headers = options
            .as_ref()
            .and_then(|options| options.allowed_headers.as_ref())
            .map(|headers| parse_header_names(headers))
            .unwrap_or_default();
        let exposed_headers = options
            .as_ref()
            .and_then(|options| options.exposed_headers.as_ref())
            .map(|headers| parse_header_names(headers))
            .unwrap_or_default();
        let origins = options
            .as_ref()
            .and_then(|options| options.origin.as_ref())
            .map(cors_origins)
            .unwrap_or_default();
        let supports_credentials = options
            .as_ref()
            .and_then(|options| options.credentials)
            .unwrap_or(false);
        let max_age = options
            .as_ref()
            .and_then(|options| options.max_age)
            .map(|max_age| max_age as usize);

        Self {
            options,
            allowed_methods,
            allowed_headers,
            exposed_headers,
            origins,
            supports_credentials,
            max_age,
        }
    }

    pub fn to_actix_cors(&self) -> actix_cors::Cors {
        let mut cors = actix_cors::Cors::default();

        if self.origins.iter().any(|origin| origin == "*") {
            cors = cors.send_wildcard();
        } else {
            for origin in &self.origins {
                cors = cors.allowed_origin(origin);
            }
        }

        if !self.allowed_methods.is_empty() {
            cors = cors.allowed_methods(self.allowed_methods.clone());
        }
        if !self.allowed_headers.is_empty() {
            cors = cors.allowed_headers(self.allowed_headers.clone());
        }
        if !self.exposed_headers.is_empty() {
            cors = cors.expose_headers(self.exposed_headers.clone());
        }
        if self.supports_credentials {
            cors = cors.supports_credentials();
        }
        if let Some(max_age) = self.max_age {
            cors = cors.max_age(max_age);
        }

        cors
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixViewRecord {
    pub templates: Vec<PathBuf>,
    pub root: Option<PathBuf>,
    pub view_ext: Option<String>,
    pub property_name: Option<String>,
    pub options: ActixViewOptions,
}

impl ActixViewRecord {
    pub fn to_actix_app_data(&self) -> web::Data<ActixViewOptions> {
        web::Data::new(self.options.clone())
    }
}

impl From<&ActixViewOptions> for ActixViewRecord {
    fn from(options: &ActixViewOptions) -> Self {
        Self {
            templates: options.templates.iter().map(PathBuf::from).collect(),
            root: options.root.as_ref().map(PathBuf::from),
            view_ext: options.view_ext.clone(),
            property_name: options.property_name.clone(),
            options: options.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixVersionedHandler {
    pub handler: String,
    pub version: VersionValue,
    pub versioning_options: VersioningOptions,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActixRequestState {
    pub method: Option<String>,
    pub url: Option<String>,
    pub original_url: Option<String>,
    pub hostname: Option<String>,
    pub headers: BTreeMap<String, JsonValue>,
}

impl ActixRequestState {
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<JsonValue>) -> Self {
        self.headers.insert(name.into(), value.into());
        self
    }

    pub fn header(&self, name: &str) -> Option<&JsonValue> {
        self.headers
            .iter()
            .find_map(|(key, value)| key.eq_ignore_ascii_case(name).then_some(value))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActixResponseState {
    pub status_code: Option<u16>,
    pub headers: BTreeMap<String, String>,
    pub body: Option<ActixReplyBody>,
    pub ended_message: Option<String>,
    pub render: Option<ActixRenderDecision>,
    pub redirect: Option<ActixRedirectDecision>,
    pub sent: bool,
    pub raw_ended: bool,
    pub warnings: Vec<String>,
}

impl ActixResponseState {
    pub fn status(&mut self, status_code: u16) -> &mut Self {
        self.status_code = Some(status_code);
        self
    }

    pub fn header(&mut self, name: impl Into<String>, value: impl Into<String>) -> &mut Self {
        self.headers.insert(name.into(), value.into());
        self
    }

    pub fn get_header(&self, name: &str) -> Option<String> {
        self.headers
            .iter()
            .find_map(|(key, value)| key.eq_ignore_ascii_case(name).then(|| value.clone()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActixReplyBody {
    Nil,
    Text(String),
    Json(JsonValue),
    ErrorObject { status_code: u16, body: JsonValue },
    StreamableFile(ActixStreamableFile),
}

impl From<&str> for ActixReplyBody {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixStreamableFile {
    pub stream_id: String,
    pub content_type: Option<String>,
    pub disposition: Option<String>,
    pub length: Option<usize>,
}

impl ActixStreamableFile {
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
pub struct ActixRenderDecision {
    pub view: String,
    pub options: JsonValue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixRedirectDecision {
    pub status_code: u16,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixVersionConstraint<TStore = String> {
    versioning_options: Option<VersioningOptions>,
    storage: BTreeMap<String, TStore>,
}

impl<TStore> ActixVersionConstraint<TStore> {
    pub fn new(versioning_options: Option<VersioningOptions>) -> Self {
        Self {
            versioning_options,
            storage: BTreeMap::new(),
        }
    }

    pub fn validate(value: &VersionValue) -> Result<(), String> {
        match value {
            VersionValue::Single(_) | VersionValue::Many(_) => Ok(()),
            VersionValue::Neutral => {
                Err("Version constraint should be a string or an array of strings.".to_owned())
            }
        }
    }

    pub fn get(&self, version: &VersionValue) -> Option<&TStore> {
        match version {
            VersionValue::Single(version) => self.storage.get(version),
            VersionValue::Many(versions) => versions.iter().find_map(|version| self.get(version)),
            VersionValue::Neutral => None,
        }
    }

    pub fn set(&mut self, version_or_versions: VersionValue, store: TStore)
    where
        TStore: Clone,
    {
        match version_or_versions {
            VersionValue::Single(version) => {
                self.storage.insert(version, store);
            }
            VersionValue::Many(versions) => {
                for version in versions {
                    if let VersionValue::Single(version) = version {
                        self.storage.insert(version, store.clone());
                    }
                }
            }
            VersionValue::Neutral => {}
        }
    }

    pub fn del(&mut self, version_or_versions: &VersionValue) {
        match version_or_versions {
            VersionValue::Single(version) => {
                self.storage.remove(version);
            }
            VersionValue::Many(versions) => {
                for version in versions {
                    self.del(version);
                }
            }
            VersionValue::Neutral => {}
        }
    }

    pub fn empty(&mut self) {
        self.storage.clear();
    }

    pub fn derive_constraint(&self, req: &ActixRequestState) -> Option<VersionValue> {
        match self.versioning_options.as_ref()? {
            VersioningOptions::MediaType { key, .. } => {
                let accept = req.header("Accept").and_then(json_header_to_string)?;
                let version = accept.split(';').nth(1)?.split(key).nth(1)?;
                Some(VersionValue::Single(version.to_owned()))
            }
            VersioningOptions::Header { header, .. } => {
                let value = req.header(header).and_then(json_header_to_string);
                Some(value.map_or(VersionValue::Neutral, VersionValue::Single))
            }
            VersioningOptions::Custom { extractor, .. } => {
                let value = req.header(extractor).and_then(json_header_to_string);
                Some(value.map_or(VersionValue::Neutral, VersionValue::Single))
            }
            VersioningOptions::Uri { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixAdapter {
    instance: ActixInstanceState,
    path_prefix: Option<String>,
    is_parser_registered: bool,
    is_middie_registered: bool,
    pending_middlewares: Vec<Vec<JsonValue>>,
    versioning_options: Option<VersioningOptions>,
    on_request_hook: Option<String>,
    on_response_hook: Option<String>,
}

impl Default for ActixAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl ActixAdapter {
    pub fn new() -> Self {
        Self {
            instance: ActixInstanceState::new(),
            path_prefix: None,
            is_parser_registered: false,
            is_middie_registered: false,
            pending_middlewares: Vec::new(),
            versioning_options: None,
            on_request_hook: None,
            on_response_hook: None,
        }
    }

    pub fn skip_middie(mut self) -> Self {
        self.is_middie_registered = true;
        self
    }

    pub fn instance(&self) -> &ActixInstanceState {
        &self.instance
    }

    pub fn instance_mut(&mut self) -> &mut ActixInstanceState {
        &mut self.instance
    }

    pub fn app_plan(&self) -> &ActixAppPlan {
        &self.instance.app_plan
    }

    pub fn configure_services(&self, cfg: &mut web::ServiceConfig) {
        self.instance.app_plan.configure_services(cfg);
    }

    pub fn is_parser_registered(&self) -> bool {
        self.is_parser_registered
    }

    pub fn set_on_request_hook(&mut self, hook: impl Into<String>) {
        self.on_request_hook = Some(hook.into());
    }

    pub fn set_on_response_hook(&mut self, hook: impl Into<String>) {
        self.on_response_hook = Some(hook.into());
    }

    pub fn init(&mut self) {
        if !self.is_middie_registered {
            self.register_middie();
        }
        let pending_middlewares = std::mem::take(&mut self.pending_middlewares);
        for args in pending_middlewares {
            self.instance.use_middleware(args);
        }
    }

    pub fn listen_options(&mut self, options: ActixListenOptions) {
        self.instance.listen_options.push(options);
    }

    pub fn listen_port(&mut self, port: u16, host: Option<&str>) {
        let mut options = ActixListenOptions::port(port);
        options.host = host.map(ToOwned::to_owned);
        self.listen_options(options);
    }

    pub fn get(&mut self, url: impl Into<String>, handler: ActixHandlerMetadata) {
        self.inject_route_options("GET", url, handler);
    }

    pub fn post(&mut self, url: impl Into<String>, handler: ActixHandlerMetadata) {
        self.inject_route_options("POST", url, handler);
    }

    pub fn head(&mut self, url: impl Into<String>, handler: ActixHandlerMetadata) {
        self.inject_route_options("HEAD", url, handler);
    }

    pub fn delete(&mut self, url: impl Into<String>, handler: ActixHandlerMetadata) {
        self.inject_route_options("DELETE", url, handler);
    }

    pub fn put(&mut self, url: impl Into<String>, handler: ActixHandlerMetadata) {
        self.inject_route_options("PUT", url, handler);
    }

    pub fn patch(&mut self, url: impl Into<String>, handler: ActixHandlerMetadata) {
        self.inject_route_options("PATCH", url, handler);
    }

    pub fn options(&mut self, url: impl Into<String>, handler: ActixHandlerMetadata) {
        self.inject_route_options("OPTIONS", url, handler);
    }

    pub fn search(&mut self, url: impl Into<String>, handler: ActixHandlerMetadata) {
        self.inject_route_options("SEARCH", url, handler);
    }

    pub fn propfind(&mut self, url: impl Into<String>, handler: ActixHandlerMetadata) {
        self.inject_route_options("PROPFIND", url, handler);
    }

    pub fn proppatch(&mut self, url: impl Into<String>, handler: ActixHandlerMetadata) {
        self.inject_route_options("PROPPATCH", url, handler);
    }

    pub fn mkcol(&mut self, url: impl Into<String>, handler: ActixHandlerMetadata) {
        self.inject_route_options("MKCOL", url, handler);
    }

    pub fn copy(&mut self, url: impl Into<String>, handler: ActixHandlerMetadata) {
        self.inject_route_options("COPY", url, handler);
    }

    pub fn move_(&mut self, url: impl Into<String>, handler: ActixHandlerMetadata) {
        self.inject_route_options("MOVE", url, handler);
    }

    pub fn lock(&mut self, url: impl Into<String>, handler: ActixHandlerMetadata) {
        self.inject_route_options("LOCK", url, handler);
    }

    pub fn unlock(&mut self, url: impl Into<String>, handler: ActixHandlerMetadata) {
        self.inject_route_options("UNLOCK", url, handler);
    }

    pub fn apply_version_filter(
        &mut self,
        handler: impl Into<String>,
        version: VersionValue,
        versioning_options: VersioningOptions,
    ) -> ActixVersionedHandler {
        if self.versioning_options.is_none() {
            self.versioning_options = Some(versioning_options.clone());
        }
        ActixVersionedHandler {
            handler: handler.into(),
            version,
            versioning_options,
        }
    }

    pub fn reply(
        &mut self,
        response: &mut ActixResponseState,
        mut body: ActixReplyBody,
        status_code: Option<u16>,
    ) {
        if let Some(status_code) = status_code {
            response.status(status_code);
        }

        if let ActixReplyBody::StreamableFile(streamable) = &body {
            set_header_if_absent(response, "Content-Type", streamable.content_type.clone());
            set_header_if_absent(
                response,
                "Content-Disposition",
                streamable.disposition.clone(),
            );
            set_header_if_absent(
                response,
                "Content-Length",
                streamable.length.map(|length| length.to_string()),
            );
        }

        if body_status_code(&body)
            .is_some_and(|status_code| status_code >= HttpStatus::BadRequest.as_u16())
            && response
                .get_header("Content-Type")
                .is_some_and(|content_type| content_type != "application/json")
        {
            response.warnings.push(
                "Content-Type doesn't match Reply body, you might need a custom ExceptionFilter for non-JSON responses"
                    .to_owned(),
            );
            response.header("Content-Type", "application/json");
        }

        if matches!(body, ActixReplyBody::Nil) {
            body = ActixReplyBody::Json(JsonValue::Null);
        }

        response.body = Some(body);
        response.sent = true;
    }

    pub fn status(&self, response: &mut ActixResponseState, status_code: u16) {
        response.status(status_code);
    }

    pub fn end(&self, response: &mut ActixResponseState, message: Option<impl Into<String>>) {
        response.ended_message = message.map(Into::into);
        response.raw_ended = true;
        response.sent = true;
    }

    pub fn render(
        &self,
        response: &mut ActixResponseState,
        view: impl Into<String>,
        options: impl Into<JsonValue>,
    ) {
        response.render = Some(ActixRenderDecision {
            view: view.into(),
            options: options.into(),
        });
        response.sent = true;
    }

    pub fn redirect(
        &self,
        response: &mut ActixResponseState,
        status_code: Option<u16>,
        url: impl Into<String>,
    ) {
        let status_code = status_code.unwrap_or(HttpStatus::Found.as_u16());
        response.status(status_code);
        response.redirect = Some(ActixRedirectDecision {
            status_code,
            url: url.into(),
        });
        response.sent = true;
    }

    pub fn is_headers_sent(&self, response: &ActixResponseState) -> bool {
        response.sent
    }

    pub fn get_header(&self, response: &ActixResponseState, name: &str) -> Option<String> {
        response.get_header(name)
    }

    pub fn set_header(
        &self,
        response: &mut ActixResponseState,
        name: impl Into<String>,
        value: impl Into<String>,
    ) {
        response.header(name, value);
    }

    pub fn append_header(
        &self,
        response: &mut ActixResponseState,
        name: impl Into<String>,
        value: impl Into<String>,
    ) {
        response.header(name, value);
    }

    pub fn get_request_hostname<'a>(&self, request: &'a ActixRequestState) -> Option<&'a str> {
        request.hostname.as_deref()
    }

    pub fn get_request_method<'a>(&self, request: &'a ActixRequestState) -> Option<&'a str> {
        request.method.as_deref()
    }

    pub fn get_request_url<'a>(&self, request: &'a ActixRequestState) -> Option<&'a str> {
        request.original_url.as_deref().or(request.url.as_deref())
    }

    pub fn enable_cors(&mut self, options: Option<CorsOptions>) {
        self.instance.enable_cors(options);
        self.register("actix-cors", None);
    }

    pub fn register_parser_middleware(&mut self, prefix: Option<&str>, raw_body: bool) {
        if self.is_parser_registered {
            return;
        }

        self.register_urlencoded_content_parser(raw_body);
        self.register_json_content_parser(raw_body);
        self.is_parser_registered = true;
        self.path_prefix = prefix.map(normalize_prefix);
    }

    pub fn use_body_parser(
        &mut self,
        content_type: impl Into<String>,
        raw_body: bool,
        options: Option<NestActixBodyParserOptions>,
        parser: Option<impl Into<String>>,
    ) {
        let mut options = options.unwrap_or_default();
        options.content_type = None;
        self.instance
            .content_type_parsers
            .push(ActixBodyParserRegistration {
                content_type: content_type.into(),
                raw_body,
                options,
                parser: parser.map(Into::into),
            });
        self.is_parser_registered = true;
    }

    pub fn create_middleware_factory(
        &mut self,
        _request_method: RequestMethod,
    ) -> impl Fn(&mut Self, &str, JsonValue) {
        if !self.is_middie_registered {
            self.register_middie();
        }

        |adapter, path, callback| {
            let normalized = adapter.normalize_middleware_path(path);
            adapter
                .instance
                .use_middleware(vec![JsonValue::String(normalized), callback]);
        }
    }

    pub fn get_type(&self) -> &str {
        "actix"
    }

    pub fn use_middleware(&mut self, args: Vec<JsonValue>) -> &mut Self {
        if !self.is_middie_registered {
            self.pending_middlewares.push(args);
            return self;
        }
        self.instance.use_middleware(args);
        self
    }

    pub fn register(&mut self, plugin: impl Into<String>, options: Option<JsonValue>) {
        self.instance.plugins.push(ActixPluginRegistration {
            plugin: plugin.into(),
            options,
        });
    }

    pub fn use_static_assets(&mut self, options: ActixStaticOptions) {
        self.register("actix-files", None);
        self.instance.use_static_assets(options);
    }

    pub fn set_view_engine(&mut self, options: ActixViewOptions) {
        self.register("actix-web-template-engine", None);
        self.instance.set_view_engine(options);
    }

    pub fn close(&mut self) {
        self.instance.closed = true;
    }

    fn inject_route_options(
        &mut self,
        router_method_key: &str,
        url: impl Into<String>,
        handler: ActixHandlerMetadata,
    ) {
        if !self.instance.supported_methods.contains(router_method_key) {
            self.instance.add_http_method(router_method_key);
        }

        let is_versioned = handler
            .version
            .as_ref()
            .is_some_and(|version| !matches!(version, VersionValue::Neutral));
        let mut options = ActixRouteOptions::default();

        if let Some(route_constraints) = handler.metadata.route_constraints() {
            merge_json_object(&mut options.constraints, route_constraints);
        }

        if is_versioned && let Some(version) = handler.version.as_ref() {
            options
                .constraints
                .insert("version".to_owned(), version_to_json(version));
        }

        if let Some(route_config) = handler.metadata.route_config() {
            merge_json_object(&mut options.config, route_config);
        }

        if let Some(route_schema) = handler.metadata.route_schema() {
            options.schema = route_schema.clone();
        }

        self.instance.route(ActixRegisteredRoute {
            method: router_method_key.to_owned(),
            url: url.into(),
            handler: handler.name,
            options,
        });
    }

    fn register_json_content_parser(&mut self, raw_body: bool) {
        let body_limit = self.instance.initial_config.body_limit;
        self.use_body_parser(
            "application/json",
            raw_body,
            Some(NestActixBodyParserOptions {
                body_limit,
                ..NestActixBodyParserOptions::default()
            }),
            Some("defaultJsonParser"),
        );
    }

    fn register_urlencoded_content_parser(&mut self, raw_body: bool) {
        let body_limit = self.instance.initial_config.body_limit;
        self.use_body_parser(
            "application/x-www-form-urlencoded",
            raw_body,
            Some(NestActixBodyParserOptions {
                body_limit,
                ..NestActixBodyParserOptions::default()
            }),
            Some("fast-querystring.parse"),
        );
    }

    fn register_middie(&mut self) {
        self.is_middie_registered = true;
        self.register("actix-web-middleware", None);
    }

    fn normalize_middleware_path(&self, path: &str) -> String {
        let has_end_of_string_character = path.ends_with('$');
        let mut normalized = if has_end_of_string_character {
            path.trim_end_matches('$').to_owned()
        } else {
            path.to_owned()
        };

        if normalized == "/*path" {
            normalized = "*path".to_owned();
        }

        if let Some(prefix) = self.path_prefix.as_ref()
            && !normalized.starts_with(prefix)
        {
            normalized = format!("{prefix}{normalized}");
            if normalized.ends_with('/') {
                normalized.push_str("{*path}");
            }
        }

        if has_end_of_string_character {
            normalized.push('$');
        }

        normalized
    }

    pub fn sanitize_url(&self, mut url: String) -> String {
        let initial = &self.instance.initial_config;
        let router = &initial.router_options;

        if router
            .ignore_duplicate_slashes
            .or(initial.ignore_duplicate_slashes)
            .unwrap_or(false)
        {
            url = remove_duplicate_slashes(&url);
        }

        if router
            .ignore_trailing_slash
            .or(initial.ignore_trailing_slash)
            .unwrap_or(false)
        {
            url = trim_last_slash(&url);
        }

        if router
            .case_sensitive
            .or(initial.case_sensitive)
            .is_some_and(|case_sensitive| !case_sensitive)
        {
            url = url.to_lowercase();
        }

        safe_decode_uri(&url)
    }
}

impl HttpAdapter for ActixAdapter {
    fn name(&self) -> &str {
        "actix"
    }

    fn register_route(&mut self, route: &RouteMetadata) -> Result<(), HttpAdapterError> {
        let method = match route.method {
            crate::core::metadata::RequestMethod::Get => "GET",
            crate::core::metadata::RequestMethod::Post => "POST",
            crate::core::metadata::RequestMethod::Put => "PUT",
            crate::core::metadata::RequestMethod::Patch => "PATCH",
            crate::core::metadata::RequestMethod::Delete => "DELETE",
            crate::core::metadata::RequestMethod::Options => "OPTIONS",
            crate::core::metadata::RequestMethod::Head => "HEAD",
            crate::core::metadata::RequestMethod::All => "ALL",
        };
        self.inject_route_options(
            method,
            route.path.clone(),
            ActixHandlerMetadata::new(route.handler_id.as_str()),
        );
        Ok(())
    }

    fn listen(&mut self, address: &str) -> Result<(), HttpAdapterError> {
        self.instance.listen_options.push(ActixListenOptions {
            port: None,
            host: Some(address.to_owned()),
            path: None,
            backlog: None,
        });
        Ok(())
    }

    fn close(&mut self) -> Result<(), HttpAdapterError> {
        self.close();
        Ok(())
    }
}

fn body_status_code(body: &ActixReplyBody) -> Option<u16> {
    match body {
        ActixReplyBody::ErrorObject { status_code, .. } => Some(*status_code),
        _ => None,
    }
}

fn set_header_if_absent(response: &mut ActixResponseState, name: &str, value: Option<String>) {
    if let Some(value) = value
        && response.get_header(name).is_none()
    {
        response.header(name, value);
    }
}

fn merge_json_object(target: &mut JsonMap<String, JsonValue>, value: &JsonValue) {
    if let JsonValue::Object(object) = value {
        for (key, value) in object {
            target.insert(key.clone(), value.clone());
        }
    }
}

fn version_to_json(version: &VersionValue) -> JsonValue {
    match version {
        VersionValue::Neutral => JsonValue::Null,
        VersionValue::Single(version) => JsonValue::String(version.clone()),
        VersionValue::Many(versions) => {
            JsonValue::Array(versions.iter().map(version_to_json).collect())
        }
    }
}

fn json_header_to_string(value: &JsonValue) -> Option<String> {
    match value {
        JsonValue::String(value) => Some(value.clone()),
        JsonValue::Array(values) => values.first().and_then(json_header_to_string),
        _ => None,
    }
}

pub fn actix_http_method_from_request_method(method: RequestMethod) -> Option<ActixHttpMethod> {
    match method {
        RequestMethod::All => None,
        method => actix_http_method_from_token(method.as_str()),
    }
}

pub fn actix_http_method_from_token(method: &str) -> Option<ActixHttpMethod> {
    if method.eq_ignore_ascii_case("ALL") {
        return None;
    }
    ActixHttpMethod::from_bytes(method.as_bytes()).ok()
}

pub fn actix_route_path_pattern(path: &str) -> String {
    let with_leading_slash = if path.is_empty() {
        "/".to_owned()
    } else if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    };

    let mut converted = Vec::new();
    for segment in with_leading_slash.split('/') {
        converted.push(convert_route_segment(segment));
    }
    let pattern = converted.join("/");
    if pattern.is_empty() {
        "/".to_owned()
    } else {
        pattern
    }
}

fn convert_route_segment(segment: &str) -> String {
    if segment.is_empty() || (segment.starts_with('{') && segment.ends_with('}')) {
        return segment.to_owned();
    }

    if segment == "*" {
        return "{path}*".to_owned();
    }

    if let Some(name) = segment.strip_prefix('*') {
        return format!("{{{}}}*", route_param_name(name, "path"));
    }

    if let Some(rest) = segment.strip_prefix(':') {
        let (name, regex) = split_param_regex(rest);
        let name = route_param_name(name, "param");
        return regex.map_or_else(
            || format!("{{{name}}}"),
            |regex| format!("{{{name}:{regex}}}"),
        );
    }

    segment.to_owned()
}

fn split_param_regex(value: &str) -> (&str, Option<&str>) {
    if let Some(open) = value.find('(')
        && value.ends_with(')')
    {
        return (&value[..open], Some(&value[open + 1..value.len() - 1]));
    }
    (value, None)
}

fn route_param_name<'a>(name: &'a str, fallback: &'a str) -> &'a str {
    let trimmed = name.trim_matches(['{', '}']);
    if trimmed.is_empty() {
        fallback
    } else {
        trimmed
    }
}

fn parse_header_names(headers: &[String]) -> Vec<HeaderName> {
    headers
        .iter()
        .filter_map(|header| HeaderName::from_bytes(header.as_bytes()).ok())
        .collect()
}

fn cors_origins(origin: &CorsOrigin) -> Vec<String> {
    match origin {
        CorsOrigin::Static(StaticOrigin::Bool(true)) => vec!["*".to_owned()],
        CorsOrigin::Static(StaticOrigin::Bool(false)) => Vec::new(),
        CorsOrigin::Static(StaticOrigin::String(origin)) => vec![origin.clone()],
        CorsOrigin::Static(StaticOrigin::Regex(origin)) => vec![origin.clone()],
        CorsOrigin::Static(StaticOrigin::List(patterns)) => patterns
            .iter()
            .map(|pattern| match pattern {
                crate::common::interfaces::CorsOriginPattern::String(value) => value.clone(),
                crate::common::interfaces::CorsOriginPattern::Regex(value) => value.clone(),
            })
            .collect(),
        CorsOrigin::Custom(origin) => vec![origin.clone()],
    }
}

fn normalize_prefix(prefix: &str) -> String {
    if prefix.starts_with('/') {
        prefix.to_owned()
    } else {
        format!("/{prefix}")
    }
}

fn remove_duplicate_slashes(path: &str) -> String {
    let mut output = String::with_capacity(path.len());
    let mut previous_was_slash = false;
    for ch in path.chars() {
        if ch == '/' {
            if !previous_was_slash {
                output.push(ch);
            }
            previous_was_slash = true;
        } else {
            output.push(ch);
            previous_was_slash = false;
        }
    }
    output
}

fn trim_last_slash(path: &str) -> String {
    if path.len() > 1 && path.ends_with('/') {
        path[..path.len() - 1].to_owned()
    } else {
        path.to_owned()
    }
}

fn safe_decode_uri(url: &str) -> String {
    let bytes = url.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(high), Some(low)) = (hex_value(bytes[i + 1]), hex_value(bytes[i + 2]))
        {
            output.push(high * 16 + low);
            i += 3;
            continue;
        }
        output.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(output).unwrap_or_else(|_| url.to_owned())
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::interfaces::{CorsOptions, CorsOrigin, StaticOrigin};
    use serde_json::json;

    #[test]
    fn route_path_pattern_converts_fastify_style_params_to_actix_resources() {
        // Mapped from upstream platform-fastify adapter route registration semantics to Actix.
        assert_eq!(actix_route_path_pattern("cats/:id"), "/cats/{id}");
        assert_eq!(
            actix_route_path_pattern("/cats/:id(\\d+)/files/*path"),
            "/cats/{id:\\d+}/files/{path}*"
        );
        assert_eq!(actix_route_path_pattern("*"), "/{path}*");
    }

    #[test]
    fn adapter_sanitizes_urls_with_router_options_before_matching() {
        // Mapped from upstream Fastify router option handling to Actix path normalization.
        let mut adapter = ActixAdapter::default();
        adapter
            .instance_mut()
            .initial_config
            .router_options
            .ignore_duplicate_slashes = Some(true);
        adapter
            .instance_mut()
            .initial_config
            .router_options
            .ignore_trailing_slash = Some(true);
        adapter
            .instance_mut()
            .initial_config
            .router_options
            .case_sensitive = Some(false);

        assert_eq!(
            adapter.sanitize_url("/API//Cats/%E2%9C%93/".to_owned()),
            "/api/cats/✓"
        );
    }

    #[test]
    fn pending_middlewares_are_flushed_when_actix_middie_is_registered() {
        // Mapped from upstream platform-fastify middie registration flow to Actix middleware records.
        let mut adapter = ActixAdapter::default();
        adapter.use_middleware(vec![json!("/cats"), json!("CatsMiddleware")]);

        assert!(adapter.instance().middleware.is_empty());

        adapter.init();

        assert_eq!(adapter.instance().plugins[0].plugin, "actix-web-middleware");
        assert_eq!(adapter.instance().middleware.len(), 1);
        assert_eq!(adapter.instance().middleware[0][0], json!("/cats"));
        assert_eq!(
            adapter.app_plan().middleware[0].handler,
            "CatsMiddleware".to_owned()
        );
        assert_eq!(
            adapter.app_plan().middleware[0].actix_path.as_deref(),
            Some("/cats")
        );
    }

    #[test]
    fn extended_fastify_http_methods_are_recorded_as_actix_methods() {
        // Mapped from upstream fastify-adapter.ts extended HTTP verb helpers to Actix Method records.
        let mut adapter = ActixAdapter::default();

        adapter.search(
            "/search",
            ActixHandlerMetadata::new("SearchController::find"),
        );
        adapter.propfind(
            "/files",
            ActixHandlerMetadata::new("FilesController::propfind"),
        );
        adapter.unlock(
            "/locks",
            ActixHandlerMetadata::new("LocksController::unlock"),
        );

        assert!(adapter.instance().supported_methods.contains("SEARCH"));
        assert!(adapter.instance().supported_methods.contains("PROPFIND"));
        assert!(adapter.instance().supported_methods.contains("UNLOCK"));
        assert_eq!(
            adapter.instance().routes[0].actix_http_method(),
            Some(ActixHttpMethod::from_bytes(b"SEARCH").unwrap())
        );
        assert_eq!(adapter.app_plan().routes[1].method_token, "PROPFIND");
        assert_eq!(adapter.app_plan().routes[2].path, "/locks");
    }

    #[test]
    fn app_plan_configures_live_actix_route_services() {
        actix_web::rt::System::new().block_on(async {
            let mut adapter = ActixAdapter::default();
            adapter.get(
                "/cats/:id",
                ActixHandlerMetadata::new("CatsController::find_one"),
            );

            let app = actix_web::test::init_service(
                actix_web::App::new().configure(|cfg| adapter.configure_services(cfg)),
            )
            .await;
            let request = actix_web::test::TestRequest::get()
                .uri("/cats/42")
                .to_request();
            let response = actix_web::test::call_service(&app, request).await;

            assert!(response.status().is_success());
            assert_eq!(
                response.headers().get("x-nest-handler"),
                Some(&actix_web::http::header::HeaderValue::from_static(
                    "CatsController::find_one"
                ))
            );
        });
    }

    #[test]
    fn app_plan_tracks_actix_service_primitives_for_static_view_and_cors() {
        let mut adapter = ActixAdapter::default();
        adapter.enable_cors(Some(CorsOptions {
            origin: Some(CorsOrigin::Static(StaticOrigin::String(
                "https://example.com".to_owned(),
            ))),
            methods: Some(vec!["GET".to_owned(), "POST".to_owned()]),
            allowed_headers: Some(vec!["x-api-key".to_owned()]),
            exposed_headers: Some(vec!["x-total-count".to_owned()]),
            credentials: Some(true),
            max_age: Some(60),
            ..CorsOptions::default()
        }));
        adapter.use_static_assets(ActixStaticOptions::new("public"));
        adapter.set_view_engine(ActixViewOptions {
            root: Some("views".to_owned()),
            view_ext: Some("hbs".to_owned()),
            ..ActixViewOptions::default()
        });

        let plan = adapter.app_plan();
        assert_eq!(plan.static_assets[0].mount_path, "/");
        assert_eq!(
            plan.view_engine
                .as_ref()
                .and_then(|view| view.root.as_ref()),
            Some(&PathBuf::from("views"))
        );

        let cors = plan.cors.as_ref().expect("cors record");
        assert_eq!(cors.origins, vec!["https://example.com"]);
        assert_eq!(
            cors.allowed_methods,
            vec![ActixHttpMethod::GET, ActixHttpMethod::POST]
        );
        assert_eq!(cors.allowed_headers.len(), 1);
        assert_eq!(cors.exposed_headers.len(), 1);
        assert!(cors.supports_credentials);
        assert_eq!(cors.max_age, Some(60));
        let _actix_cors = cors.to_actix_cors();
    }
}
