use std::sync::Arc;

pub trait CommandPublisher: Send + Sync {}

impl<T> CommandPublisher for T where T: Send + Sync {}

pub trait EventPublisher: Send + Sync {}

impl<T> EventPublisher for T where T: Send + Sync {}

pub trait QueryPublisher: Send + Sync {}

impl<T> QueryPublisher for T where T: Send + Sync {}

pub trait UnhandledExceptionPublisher: Send + Sync {}

impl<T> UnhandledExceptionPublisher for T where T: Send + Sync {}

pub trait EventIdProvider: Send + Sync {}

impl<T> EventIdProvider for T where T: Send + Sync {}

#[derive(Default)]
pub struct CqrsModuleOptions {
    pub command_publisher: Option<Arc<dyn CommandPublisher>>,
    pub event_publisher: Option<Arc<dyn EventPublisher>>,
    pub query_publisher: Option<Arc<dyn QueryPublisher>>,
    pub unhandled_exception_publisher: Option<Arc<dyn UnhandledExceptionPublisher>>,
    pub event_id_provider: Option<Arc<dyn EventIdProvider>>,
    pub rethrow_unhandled: bool,
}

pub trait CqrsModuleOptionsFactory {
    fn create_cqrs_options(&self) -> CqrsModuleOptions;
}

#[derive(Default)]
pub struct CqrsModuleAsyncOptions {
    pub imports: Vec<String>,
    pub use_existing: Option<String>,
    pub use_class: Option<String>,
    pub use_factory: Option<Box<dyn Fn() -> CqrsModuleOptions + Send + Sync>>,
    pub use_value: Option<CqrsModuleOptions>,
    pub inject: Vec<String>,
    pub extra_providers: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Factory;

    impl CqrsModuleOptionsFactory for Factory {
        fn create_cqrs_options(&self) -> CqrsModuleOptions {
            CqrsModuleOptions {
                rethrow_unhandled: true,
                ..Default::default()
            }
        }
    }

    #[test]
    fn module_options_default_matches_typescript_default_rethrow_behavior() {
        let options = CqrsModuleOptions::default();

        assert!(!options.rethrow_unhandled);
        assert!(options.command_publisher.is_none());
        assert!(options.event_publisher.is_none());
        assert!(options.query_publisher.is_none());
        assert!(options.unhandled_exception_publisher.is_none());
        assert!(options.event_id_provider.is_none());
    }

    #[test]
    fn options_factory_returns_module_options() {
        let options = Factory.create_cqrs_options();

        assert!(options.rethrow_unhandled);
    }

    #[test]
    fn async_options_can_hold_factory_or_value_configuration() {
        let async_options = CqrsModuleAsyncOptions {
            imports: vec!["app".to_string()],
            use_factory: Some(Box::new(|| CqrsModuleOptions {
                rethrow_unhandled: true,
                ..Default::default()
            })),
            ..Default::default()
        };

        assert_eq!(async_options.imports, ["app"]);
        assert!(
            async_options
                .use_factory
                .expect("factory should be configured")()
            .rethrow_unhandled
        );
    }
}
