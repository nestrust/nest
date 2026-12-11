use super::{
    routes_mapper::RouteInfo,
    utils::{CompiledRoute, mapToExcludeRoute},
};
use crate::{
    exceptions::base_exception_filter::HttpError,
    injector::{
        instance_wrapper::{ContextId, InjectionToken},
        module_ref::ModuleRef,
    },
};
pub use nest_common::contracts::middleware::*;
use std::sync::Arc;
/// Bind a class lazily to the actual request context, without creating a second DI container.
pub type MiddlewareFactory = Arc<dyn Fn(&ContextId) -> Middleware + Send + Sync>;
#[derive(Clone)]
pub enum MiddlewareEntry {
    Callback(Middleware),
    Class(MiddlewareFactory),
}
impl MiddlewareEntry {
    pub fn di<T: NestMiddleware>(module: ModuleRef) -> Self {
        Self::diToken::<T>(module, InjectionToken::of::<T>())
    }
    pub fn diToken<T: NestMiddleware>(module: ModuleRef, token: InjectionToken) -> Self {
        Self::Class(Arc::new(move |context| {
            let (module, token, context) = (module.clone(), token.clone(), context.clone());
            Arc::new(move |request, response, next| {
                let (module, token, context) = (module.clone(), token.clone(), context.clone());
                Box::pin(async move {
                    let instance = module
                        .resolve(&token, Some(context), Default::default())
                        .await
                        .map_err(HttpError::Unknown)?
                        .one()
                        .map_err(HttpError::Unknown)?;
                    let instance = instance.downcast::<T>().map_err(|_| {
                        HttpError::Unknown("middleware provider type mismatch".into())
                    })?;
                    instance.r#use(request, response, next).await
                })
            })
        }))
    }
}
impl From<Middleware> for MiddlewareEntry {
    fn from(value: Middleware) -> Self {
        Self::Callback(value)
    }
}
#[derive(Clone)]
pub struct MiddlewareConfiguration {
    pub middleware: Vec<MiddlewareEntry>,
    pub forRoutes: Vec<CompiledRoute>,
    pub exclude: Vec<CompiledRoute>,
}
/// A module's synchronous configure hook uses its existing DI-created instance.
pub trait NestModule: Send + Sync + 'static {
    fn configure(&self, consumer: &mut MiddlewareBuilder, module: ModuleRef) -> Result<(), String>;
}
pub type MiddlewareConfigurer = fn(
    crate::injector::instance_wrapper::Instance,
    &mut MiddlewareBuilder,
    ModuleRef,
) -> Result<(), String>;
#[derive(Default)]
pub struct MiddlewareBuilder {
    middlewareCollection: Vec<MiddlewareConfiguration>,
    pathExtractor: Option<super::route_info_path_extractor::RouteInfoPathExtractor>,
    caseInsensitive: bool,
}
pub struct ConfigProxy<'a> {
    builder: &'a mut MiddlewareBuilder,
    middleware: Vec<MiddlewareEntry>,
    excludedRoutes: Vec<RouteInfo>,
}
impl MiddlewareBuilder {
    pub fn new() -> Self {
        Self::default()
    }
    /// Translate logical route paths to global-prefix/URI-version paths.
    /// Default builder still accepts already-served paths for compatibility.
    pub fn forApplication(config: Arc<crate::application_config::ApplicationConfig>) -> Self {
        Self {
            pathExtractor: Some(
                super::route_info_path_extractor::RouteInfoPathExtractor::new(config),
            ),
            ..Self::default()
        }
    }
    pub fn forApplicationWithRoutes(
        config: Arc<crate::application_config::ApplicationConfig>,
        routes: &[crate::router::interfaces::resolved_route_interface::ResolvedRoute],
    ) -> Self {
        Self {
            pathExtractor: Some(
                super::route_info_path_extractor::RouteInfoPathExtractor::new(config)
                    .withControllerRoutes(routes),
            ),
            ..Self::default()
        }
    }
    pub fn withCaseSensitivity(mut self, caseSensitive: bool) -> Self {
        self.caseInsensitive = !caseSensitive;
        self.pathExtractor = self
            .pathExtractor
            .take()
            .map(|e| e.withCaseSensitivity(caseSensitive));
        self
    }
    pub fn apply(&mut self, middleware: Vec<Middleware>) -> ConfigProxy<'_> {
        self.applyEntries(middleware.into_iter().map(MiddlewareEntry::from).collect())
    }
    pub fn applyDi<T: NestMiddleware>(&mut self, module: ModuleRef) -> ConfigProxy<'_> {
        self.applyEntries(vec![MiddlewareEntry::di::<T>(module)])
    }
    pub fn applyEntries(&mut self, middleware: Vec<MiddlewareEntry>) -> ConfigProxy<'_> {
        ConfigProxy {
            builder: self,
            middleware,
            excludedRoutes: vec![],
        }
    }
    pub fn build(&self) -> Vec<MiddlewareConfiguration> {
        self.middlewareCollection.clone()
    }
}
impl ConfigProxy<'_> {
    pub fn exclude(mut self, routes: Vec<RouteInfo>) -> Self {
        self.excludedRoutes.extend(routes);
        self
    }
    pub fn getExcludedRoutes(&self) -> &[RouteInfo] {
        &self.excludedRoutes
    }
    pub fn forRoutes(self, routes: Vec<RouteInfo>) -> Result<(), String> {
        let forRoutes = self.compileMountPaths(routes)?;
        let excluded = match &self.builder.pathExtractor {
            Some(extractor) => self
                .excludedRoutes
                .iter()
                .flat_map(|r| extractor.extractExclusionsFrom(r))
                .collect(),
            None => self.excludedRoutes,
        };
        let exclude = mapToExcludeRoute(excluded)?
            .into_iter()
            .map(|r| r.withCaseSensitivity(!self.builder.caseInsensitive))
            .collect();
        self.builder
            .middlewareCollection
            .push(MiddlewareConfiguration {
                middleware: self.middleware,
                forRoutes,
                exclude,
            });
        Ok(())
    }
    fn compileMountPaths(&self, routes: Vec<RouteInfo>) -> Result<Vec<CompiledRoute>, String> {
        let mut result = Vec::new();
        let routes = match &self.builder.pathExtractor {
            Some(extractor) => routes
                .iter()
                .flat_map(|r| extractor.extractMountRoutesFrom(r))
                .collect(),
            None => routes,
        };
        for route in routes {
            if !result
                .iter()
                .any(|r: &CompiledRoute| r.routeInfo() == &route)
            {
                result.push(
                    CompiledRoute::new(route)?.withCaseSensitivity(!self.builder.caseInsensitive),
                );
            }
        }
        Ok(result)
    }
}
