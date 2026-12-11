//! Application-level configuration ported from upstream `application-config.ts`.

use crate::core::injector::InstanceWrapper;
use crate::core::middleware::{MiddlewareVersioningOptions, VersionValue};
use crate::core::router::ExcludeRouteMetadata;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GlobalPrefixOptions {
    pub exclude: Vec<ExcludeRouteMetadata>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApplicationConfig {
    global_prefix: String,
    global_prefix_options: GlobalPrefixOptions,
    io_adapter: Option<String>,
    versioning_options: Option<MiddlewareVersioningOptions>,
    global_guards: Vec<String>,
    global_interceptors: Vec<String>,
    global_pipes: Vec<String>,
    global_filters: Vec<String>,
    global_request_guards: Vec<InstanceWrapper>,
    global_request_interceptors: Vec<InstanceWrapper>,
    global_request_pipes: Vec<InstanceWrapper>,
    global_request_filters: Vec<InstanceWrapper>,
}

impl ApplicationConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn global_prefix(&self) -> Option<&str> {
        (!self.global_prefix.is_empty()).then_some(self.global_prefix.as_str())
    }

    pub fn get_global_prefix(&self) -> &str {
        &self.global_prefix
    }

    pub fn set_global_prefix(&mut self, prefix: impl Into<String>) {
        self.global_prefix = prefix.into();
    }

    pub fn set_global_prefix_options(&mut self, options: GlobalPrefixOptions) {
        self.global_prefix_options = options;
    }

    pub fn get_global_prefix_options(&self) -> &GlobalPrefixOptions {
        &self.global_prefix_options
    }

    pub fn set_io_adapter(&mut self, io_adapter: impl Into<String>) {
        self.io_adapter = Some(io_adapter.into());
    }

    pub fn get_io_adapter(&self) -> Option<&str> {
        self.io_adapter.as_deref()
    }

    pub fn enable_versioning(&mut self, mut options: MiddlewareVersioningOptions) {
        if let Some(VersionValue::Multiple(versions)) = &mut options.default_version {
            versions.sort();
            versions.dedup();
        }
        self.versioning_options = Some(options);
    }

    pub fn get_versioning(&self) -> Option<&MiddlewareVersioningOptions> {
        self.versioning_options.as_ref()
    }

    pub fn global_guards(&self) -> &[String] {
        &self.global_guards
    }

    pub fn global_interceptors(&self) -> &[String] {
        &self.global_interceptors
    }

    pub fn global_pipes(&self) -> &[String] {
        &self.global_pipes
    }

    pub fn global_filters(&self) -> &[String] {
        &self.global_filters
    }

    pub fn add_global_guard(&mut self, guard: impl Into<String>) {
        self.global_guards.push(guard.into());
    }

    pub fn use_global_guards(&mut self, guards: impl IntoIterator<Item = impl Into<String>>) {
        self.global_guards
            .extend(guards.into_iter().map(Into::into));
    }

    pub fn add_global_interceptor(&mut self, interceptor: impl Into<String>) {
        self.global_interceptors.push(interceptor.into());
    }

    pub fn use_global_interceptors(
        &mut self,
        interceptors: impl IntoIterator<Item = impl Into<String>>,
    ) {
        self.global_interceptors
            .extend(interceptors.into_iter().map(Into::into));
    }

    pub fn add_global_pipe(&mut self, pipe: impl Into<String>) {
        self.global_pipes.push(pipe.into());
    }

    pub fn use_global_pipes(&mut self, pipes: impl IntoIterator<Item = impl Into<String>>) {
        self.global_pipes.extend(pipes.into_iter().map(Into::into));
    }

    pub fn add_global_filter(&mut self, filter: impl Into<String>) {
        self.global_filters.push(filter.into());
    }

    pub fn use_global_filters(&mut self, filters: impl IntoIterator<Item = impl Into<String>>) {
        self.global_filters
            .extend(filters.into_iter().map(Into::into));
    }

    pub fn add_global_request_guard(&mut self, wrapper: InstanceWrapper) {
        self.global_request_guards.push(wrapper);
    }

    pub fn get_global_request_guards(&self) -> &[InstanceWrapper] {
        &self.global_request_guards
    }

    pub fn add_global_request_interceptor(&mut self, wrapper: InstanceWrapper) {
        self.global_request_interceptors.push(wrapper);
    }

    pub fn get_global_request_interceptors(&self) -> &[InstanceWrapper] {
        &self.global_request_interceptors
    }

    pub fn add_global_request_pipe(&mut self, wrapper: InstanceWrapper) {
        self.global_request_pipes.push(wrapper);
    }

    pub fn get_global_request_pipes(&self) -> &[InstanceWrapper] {
        &self.global_request_pipes
    }

    pub fn add_global_request_filter(&mut self, wrapper: InstanceWrapper) {
        self.global_request_filters.push(wrapper);
    }

    pub fn get_global_request_filters(&self) -> &[InstanceWrapper] {
        &self.global_request_filters
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::injector::InstanceWrapper;
    use crate::core::metadata::InjectionToken;
    use crate::core::metadata::RequestMethod;
    use crate::core::middleware::MiddlewareVersioningType;
    use crate::core::router::RoutePathRegex;

    #[test]
    fn application_config_matches_upstream_global_collections_and_adapter_storage() {
        let mut config = ApplicationConfig::new();

        assert_eq!(config.get_global_prefix(), "");
        assert_eq!(config.global_prefix(), None);

        config.set_global_prefix("/api");
        config.set_io_adapter("ws");
        config.add_global_guard("AuthGuard");
        config.use_global_guards(["RolesGuard", "TenantGuard"]);
        config.add_global_interceptor("LoggingInterceptor");
        config.use_global_interceptors(["MetricsInterceptor"]);
        config.add_global_pipe("ValidationPipe");
        config.use_global_pipes(["ParseIntPipe"]);
        config.add_global_filter("HttpExceptionFilter");
        config.use_global_filters(["FallbackFilter"]);

        assert_eq!(config.get_global_prefix(), "/api");
        assert_eq!(config.global_prefix(), Some("/api"));
        assert_eq!(config.get_io_adapter(), Some("ws"));
        assert_eq!(
            config.global_guards(),
            &["AuthGuard", "RolesGuard", "TenantGuard"]
        );
        assert_eq!(
            config.global_interceptors(),
            &["LoggingInterceptor", "MetricsInterceptor"]
        );
        assert_eq!(config.global_pipes(), &["ValidationPipe", "ParseIntPipe"]);
        assert_eq!(
            config.global_filters(),
            &["HttpExceptionFilter", "FallbackFilter"]
        );
    }

    #[test]
    fn application_config_keeps_prefix_options_request_wrappers_and_dedupes_versions() {
        let mut config = ApplicationConfig::new();
        let excluded =
            ExcludeRouteMetadata::new(RoutePathRegex::exact("/health"), RequestMethod::Get);
        config.set_global_prefix_options(GlobalPrefixOptions {
            exclude: vec![excluded.clone()],
        });

        let wrapper = InstanceWrapper::resolved(InjectionToken::named("RequestFilter"));
        config.add_global_request_filter(wrapper.clone());
        config.add_global_request_guard(wrapper.clone());
        config.add_global_request_interceptor(wrapper.clone());
        config.add_global_request_pipe(wrapper);

        config.enable_versioning(MiddlewareVersioningOptions {
            versioning_type: MiddlewareVersioningType::Uri,
            prefix: "v".to_owned(),
            default_version: Some(VersionValue::Multiple(vec![
                "2".to_owned(),
                "1".to_owned(),
                "2".to_owned(),
            ])),
        });

        assert_eq!(config.get_global_prefix_options().exclude, vec![excluded]);
        assert_eq!(config.get_global_request_filters().len(), 1);
        assert_eq!(config.get_global_request_guards().len(), 1);
        assert_eq!(config.get_global_request_interceptors().len(), 1);
        assert_eq!(config.get_global_request_pipes().len(), 1);
        assert_eq!(
            config
                .get_versioning()
                .and_then(|options| options.default_version.as_ref()),
            Some(&VersionValue::Multiple(vec![
                "1".to_owned(),
                "2".to_owned()
            ]))
        );
    }
}
