use crate::command_bus::CommandBus;
use crate::event_bus::EventBus;
use crate::interfaces::{CqrsModuleAsyncOptions, CqrsModuleOptions};
use crate::query_bus::QueryBus;
use crate::services::{ExplorerService, ProvidersIntrospectionResult};
use nest_core::{
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, ModuleMetadata, NativeProvider},
};
use std::sync::{Arc, Mutex};

pub struct CqrsModule {
    options: CqrsModuleOptions,
    explorer_service: ExplorerService,
    command_bus: CommandBus,
    query_bus: QueryBus,
    event_bus: EventBus,
    bootstrapped: bool,
}

impl CqrsModule {
    pub const fn name() -> &'static str {
        "CqrsModule"
    }

    pub fn new() -> Self {
        Self::for_root(CqrsModuleOptions::default())
    }

    pub fn for_root(options: CqrsModuleOptions) -> Self {
        Self::with_explorer(options, ExplorerService::new())
    }

    pub fn module_metadata() -> ModuleMetadata {
        let mut module = ModuleMetadata::new::<CqrsModule>("CqrsModule");
        module.providers = vec![
            NativeProvider::value(
                InjectionToken::of::<Mutex<CommandBus>>(),
                "CommandBus",
                Arc::new(Mutex::new(CommandBus::new())),
            ),
            NativeProvider::value(
                InjectionToken::of::<Mutex<QueryBus>>(),
                "QueryBus",
                Arc::new(Mutex::new(QueryBus::new())),
            ),
            NativeProvider::value(
                InjectionToken::of::<Mutex<EventBus>>(),
                "EventBus",
                Arc::new(Mutex::new(EventBus::new())),
            ),
            NativeProvider::value(
                InjectionToken::of::<Mutex<ExplorerService>>(),
                "ExplorerService",
                Arc::new(Mutex::new(ExplorerService::new())),
            ),
        ];
        module.exports = module
            .providers
            .iter()
            .map(|provider| provider.registration.token.clone())
            .collect();
        module
    }

    pub fn definition() -> ModuleDefinition {
        ModuleDefinition::static_module(Self::module_metadata())
    }

    pub fn with_explorer(options: CqrsModuleOptions, explorer_service: ExplorerService) -> Self {
        let event_bus = EventBus::with_rethrow_unhandled(options.rethrow_unhandled);
        Self {
            options,
            explorer_service,
            command_bus: CommandBus::new(),
            query_bus: QueryBus::new(),
            event_bus,
            bootstrapped: false,
        }
    }

    pub fn for_root_async(options: CqrsModuleAsyncOptions) -> Result<Self, &'static str> {
        let resolved = Self::resolve_async_options(options)?;
        Ok(Self::for_root(resolved))
    }

    pub fn resolve_async_options(
        mut options: CqrsModuleAsyncOptions,
    ) -> Result<CqrsModuleOptions, &'static str> {
        if let Some(value) = options.use_value {
            return Ok(value);
        }

        if let Some(factory) = options.use_factory.take() {
            return Ok(factory());
        }

        if options.use_class.is_some() || options.use_existing.is_some() {
            return Err(
                "use_class/use_existing require an external dependency injection container in Rust",
            );
        }

        Err("Invalid CqrsModuleAsyncOptions configuration")
    }

    pub fn on_application_bootstrap(&mut self) -> ProvidersIntrospectionResult<'_> {
        let result = self.explorer_service.explore();

        for event in &result.events {
            event.bind(&mut self.event_bus);
        }
        for command in &result.commands {
            command.bind(&mut self.command_bus);
        }
        for query in &result.queries {
            query.bind(&mut self.query_bus);
        }

        self.bootstrapped = true;
        result
    }

    pub fn options(&self) -> &CqrsModuleOptions {
        &self.options
    }

    pub fn explorer_service(&self) -> &ExplorerService {
        &self.explorer_service
    }

    pub fn explorer_service_mut(&mut self) -> &mut ExplorerService {
        &mut self.explorer_service
    }

    pub fn command_bus(&self) -> &CommandBus {
        &self.command_bus
    }

    pub fn command_bus_mut(&mut self) -> &mut CommandBus {
        &mut self.command_bus
    }

    pub fn query_bus(&self) -> &QueryBus {
        &self.query_bus
    }

    pub fn query_bus_mut(&mut self) -> &mut QueryBus {
        &mut self.query_bus
    }

    pub fn event_bus(&self) -> &EventBus {
        &self.event_bus
    }

    pub fn event_bus_mut(&mut self) -> &mut EventBus {
        &mut self.event_bus
    }

    pub fn is_bootstrapped(&self) -> bool {
        self.bootstrapped
    }
}

impl Default for CqrsModule {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CommandHandler, CqrsError, EventHandler, FallibleEventHandler, QueryHandler};

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct PingCommand;

    struct PingHandler;

    impl CommandHandler<PingCommand, &'static str> for PingHandler {
        fn execute(&self, _command: &PingCommand) -> &'static str {
            "pong"
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct CountQuery;

    struct CountHandler;

    impl QueryHandler<CountQuery, usize> for CountHandler {
        fn execute(&self, _query: &CountQuery) -> usize {
            7
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct PingedEvent;

    struct PingedHandler;

    impl EventHandler<PingedEvent> for PingedHandler {
        fn handle(&self, _event: &PingedEvent) {}
    }

    struct FailingPingedHandler;

    impl FallibleEventHandler<PingedEvent> for FailingPingedHandler {
        fn handle(&self, _event: &PingedEvent) -> Result<(), CqrsError> {
            Err(CqrsError::InvalidEventsHandler)
        }
    }

    #[test]
    fn module_bootstrap_binds_explorer_handlers_to_buses() {
        let mut explorer = ExplorerService::new();
        explorer
            .add_command_handler::<PingCommand, &'static str, _, _>("PingHandler", || PingHandler)
            .add_query_handler::<CountQuery, usize, _, _>("CountHandler", || CountHandler)
            .add_event_handler::<PingedEvent, _, _>("PingedHandler", || PingedHandler);

        let mut module = CqrsModule::with_explorer(CqrsModuleOptions::default(), explorer);
        let result = module.on_application_bootstrap();

        assert_eq!(result.commands.len(), 1);
        assert_eq!(result.queries.len(), 1);
        assert_eq!(result.events.len(), 1);
        assert!(module.is_bootstrapped());
        assert_eq!(
            module
                .command_bus_mut()
                .execute::<PingCommand, &'static str>(PingCommand)
                .expect("command should execute"),
            "pong"
        );
        assert_eq!(
            module
                .query_bus_mut()
                .execute::<CountQuery, usize>(CountQuery)
                .expect("query should execute"),
            7
        );
        module
            .event_bus_mut()
            .publish(PingedEvent)
            .expect("event should publish");
    }

    #[test]
    fn async_options_value_and_factory_resolve_to_root_options() {
        let value = CqrsModule::resolve_async_options(CqrsModuleAsyncOptions {
            use_value: Some(CqrsModuleOptions {
                rethrow_unhandled: true,
                ..Default::default()
            }),
            ..Default::default()
        })
        .expect("value options should resolve");
        assert!(value.rethrow_unhandled);

        let factory = CqrsModule::resolve_async_options(CqrsModuleAsyncOptions {
            use_factory: Some(Box::new(|| CqrsModuleOptions {
                rethrow_unhandled: true,
                ..Default::default()
            })),
            ..Default::default()
        })
        .expect("factory options should resolve");
        assert!(factory.rethrow_unhandled);
    }

    #[test]
    fn module_metadata_registers_and_exports_cqrs_providers() {
        let metadata = CqrsModule::module_metadata();
        let provider_tokens: Vec<_> = metadata
            .providers
            .iter()
            .map(|provider| provider.registration.token.clone())
            .collect();

        for token in [
            InjectionToken::of::<Mutex<CommandBus>>(),
            InjectionToken::of::<Mutex<QueryBus>>(),
            InjectionToken::of::<Mutex<EventBus>>(),
            InjectionToken::of::<Mutex<ExplorerService>>(),
        ] {
            assert!(provider_tokens.contains(&token));
            assert!(metadata.exports.contains(&token));
        }
    }

    #[test]
    fn module_options_rethrow_unhandled_configures_event_bus() {
        let mut module = CqrsModule::for_root(CqrsModuleOptions {
            rethrow_unhandled: true,
            ..Default::default()
        });
        module
            .event_bus_mut()
            .bind_fallible::<PingedEvent, _>(FailingPingedHandler);

        let error = module
            .event_bus_mut()
            .publish(PingedEvent)
            .expect_err("event bus should rethrow configured handler errors");

        assert_eq!(error, CqrsError::InvalidEventsHandler);
    }
}
