pub mod aggregate_root;
extern crate self as cqrs;

pub mod classes;
pub mod command_bus;
pub mod constants;
pub mod cqrs_module;
pub mod decorators;
pub mod event_bus;
pub mod event_publisher;
pub mod exceptions;
pub mod helpers;
pub mod interfaces;
pub mod mixins;
pub mod operators;
pub mod query_bus;
pub mod scopes;
pub mod services;
pub mod storages;
pub mod unhandled_exception_bus;
pub mod utils;

pub use aggregate_root::{AggregateRoot, ApplyOptions};
pub use classes::{
    Command as CqrsCommand, CommandResult as CqrsCommandResult, HasCommandResult, HasQueryResult,
    Query as CqrsQuery, QueryResult as CqrsQueryResult,
};
pub use command_bus::CommandBus;
pub use constants::CQRS_MODULE_OPTIONS;
pub use cqrs_macros::{CommandHandler, EventsHandler, QueryHandler, Sagas};
pub use cqrs_module::CqrsModule;
pub use decorators::{
    CommandHandlerMetadata, EventHandlerMetadata, QueryHandlerMetadata, SagaMetadata,
    command_handler, events_handler, publishable, query_handler, saga,
};
pub use decorators::{
    command_handler as CommandHandlerDecorator, events_handler as EventsHandler,
    publishable as Publishable, query_handler as QueryHandlerDecorator, saga as SagaDecorator,
};
pub use event_bus::{EventBus, SagaBus, UnhandledEventCause, UnhandledSagaCause};
pub use event_publisher::EventPublisher;
pub use exceptions::{
    CommandHandlerNotFoundException, CqrsError, InvalidCommandHandlerException,
    InvalidEventsHandlerException, InvalidQueryHandlerException, InvalidSagaException,
    QueryHandlerNotFoundException, UnsupportedSagaScopeException,
};
pub use helpers::{
    DefaultCommandPubSub, DefaultEventIdProvider, DefaultPubSub, DefaultQueryPubSub,
    DefaultUnhandledExceptionPubSub, EventIdProvider, default_event_id_provider,
};
pub use interfaces::{
    AggregateApplyOptions, Command, CommandHandler, CommandMetadata, Event, EventHandler,
    FallibleCommandHandler, FallibleEventHandler, IAggregateRoot, ICommandBus, ICommandPublisher,
    IEventBus, IEventPublisher, IFallibleSaga, IMessageSource, IQueryBus, IQueryPublisher,
    IQueryResult, ISaga, IUnhandledExceptionPublisher, ProviderIntrospectionEntry, Query,
    QueryHandler, QueryMetadata, QueryResult, Saga, UnhandledExceptionInfo,
};
pub use interfaces::{
    Command as ICommand, CommandHandler as ICommandHandler, Event as IEvent,
    EventHandler as IEventHandler, EventIdProvider as IEventIdProvider, Query as IQuery,
    QueryHandler as IQueryHandler,
};
pub use interfaces::{
    CqrsModuleAsyncOptions, CqrsModuleEventIdProvider, CqrsModuleOptions, CqrsModuleOptionsFactory,
};
pub use nest::common::{
    Injectable, InjectableMetadata, InjectableScope, NoopWarningLogger, OnApplicationBootstrap,
    OnApplicationShutdown, OnModuleDestroy, OnModuleInit, TypeName, TypeToken, WarningLogger,
};
pub use nest::core::{
    NestContextId, NestInMemoryModuleRef, NestInMemoryModulesContainer,
    NestInMemoryRequestContextRegistry, NestInstanceWrapper, NestModuleId, NestModuleMetadata,
    NestModuleRef, NestModulesContainer, NestModulesIntrospection, NestProviderDescriptor,
    NestProviderScope, NestProviderToken, NestProviderWrapper, NestRequestContextRegistry,
};
pub use nest::testing::{
    NestTestingModule, NestTestingModuleBuilderPlaceholder, NestTestingModulePlaceholder,
};
pub use operators::{is_type, of_type, of_type_ref};
pub use query_bus::QueryBus;
pub use scopes::{ASYNC_CONTEXT_ATTRIBUTE, AsyncContext, AsyncContext as ScopedAsyncContext};
pub use services::{
    CommandHandlerProvider, EventHandlerProvider, ExplorerService, ProvidersIntrospectionResult,
    QueryHandlerProvider, SagaProvider,
};
pub use storages::AggregateRootStorage;
pub use unhandled_exception_bus::UnhandledExceptionBus;
pub use utils::ObservableBus;

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;

    struct KillDragonCommand {
        hero_id: String,
    }

    struct KillDragonHandler;

    impl CommandHandler<KillDragonCommand, String> for KillDragonHandler {
        fn execute(&self, command: &KillDragonCommand) -> String {
            format!("{} killed the dragon", command.hero_id)
        }
    }

    struct GetHeroQuery {
        hero_id: String,
    }

    struct GetHeroHandler;

    impl QueryHandler<GetHeroQuery, String> for GetHeroHandler {
        fn execute(&self, query: &GetHeroQuery) -> String {
            query.hero_id.clone()
        }
    }

    #[derive(Debug)]
    struct HeroKilledDragonEvent;

    struct HeroKilledDragonHandler {
        calls: Arc<Mutex<usize>>,
    }

    impl EventHandler<HeroKilledDragonEvent> for HeroKilledDragonHandler {
        fn handle(&self, _event: &HeroKilledDragonEvent) {
            *self.calls.lock().expect("handler call count lock") += 1;
        }
    }

    #[test]
    fn command_bus_executes_registered_handler() {
        let mut command_bus = CommandBus::new();
        command_bus.bind::<KillDragonCommand, String, _>(KillDragonHandler);

        let result = command_bus
            .execute::<KillDragonCommand, String>(KillDragonCommand {
                hero_id: "hero-1".to_string(),
            })
            .expect("command should execute");

        assert_eq!(result, "hero-1 killed the dragon");
        assert_eq!(command_bus.published().len(), 1);
    }

    #[test]
    fn query_bus_executes_registered_handler() {
        let mut query_bus = QueryBus::new();
        query_bus.bind::<GetHeroQuery, String, _>(GetHeroHandler);

        let result = query_bus
            .execute::<GetHeroQuery, String>(GetHeroQuery {
                hero_id: "hero-1".to_string(),
            })
            .expect("query should execute");

        assert_eq!(result, "hero-1");
        assert_eq!(query_bus.published().len(), 1);
    }

    #[test]
    fn event_bus_publishes_to_registered_handlers() {
        let calls = Arc::new(Mutex::new(0));
        let mut event_bus = EventBus::new();
        event_bus.bind::<HeroKilledDragonEvent, _>(HeroKilledDragonHandler {
            calls: Arc::clone(&calls),
        });

        event_bus
            .publish(HeroKilledDragonEvent)
            .expect("event should publish");

        assert_eq!(*calls.lock().expect("handler call count lock"), 1);
        assert_eq!(event_bus.published().len(), 1);
    }

    #[test]
    fn aggregate_root_commits_uncommitted_events() {
        let calls = Arc::new(Mutex::new(0));
        let mut event_bus = EventBus::new();
        event_bus.bind::<HeroKilledDragonEvent, _>(HeroKilledDragonHandler {
            calls: Arc::clone(&calls),
        });
        let mut aggregate = AggregateRoot::new();

        aggregate
            .apply(HeroKilledDragonEvent, None)
            .expect("event should be staged");
        assert_eq!(aggregate.get_uncommitted_events().len(), 1);

        aggregate
            .commit(&mut event_bus)
            .expect("events should commit");

        assert_eq!(aggregate.get_uncommitted_events().len(), 0);
        assert_eq!(*calls.lock().expect("handler call count lock"), 1);
    }
}
