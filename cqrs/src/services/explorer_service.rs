use std::any::{Any, type_name};

use crate::command_bus::CommandBus;
use crate::event_bus::EventBus;
use crate::interfaces::{Command, CommandHandler, Event, EventHandler, Query, QueryHandler};
use crate::query_bus::QueryBus;

type CommandRegistrar = Box<dyn Fn(&mut CommandBus) + Send + Sync>;
type QueryRegistrar = Box<dyn Fn(&mut QueryBus) + Send + Sync>;
type EventRegistrar = Box<dyn Fn(&mut EventBus) + Send + Sync>;

pub struct CommandHandlerProvider {
    name: String,
    command_type: &'static str,
    handler_type: &'static str,
    registrar: CommandRegistrar,
}

impl CommandHandlerProvider {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn command_type(&self) -> &'static str {
        self.command_type
    }

    pub fn handler_type(&self) -> &'static str {
        self.handler_type
    }

    pub fn bind(&self, command_bus: &mut CommandBus) {
        (self.registrar)(command_bus);
    }
}

pub struct QueryHandlerProvider {
    name: String,
    query_type: &'static str,
    result_type: &'static str,
    handler_type: &'static str,
    registrar: QueryRegistrar,
}

impl QueryHandlerProvider {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn query_type(&self) -> &'static str {
        self.query_type
    }

    pub fn result_type(&self) -> &'static str {
        self.result_type
    }

    pub fn handler_type(&self) -> &'static str {
        self.handler_type
    }

    pub fn bind(&self, query_bus: &mut QueryBus) {
        (self.registrar)(query_bus);
    }
}

pub struct EventHandlerProvider {
    name: String,
    event_type: &'static str,
    handler_type: &'static str,
    registrar: EventRegistrar,
}

impl EventHandlerProvider {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn event_type(&self) -> &'static str {
        self.event_type
    }

    pub fn handler_type(&self) -> &'static str {
        self.handler_type
    }

    pub fn bind(&self, event_bus: &mut EventBus) {
        (self.registrar)(event_bus);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SagaProvider {
    name: String,
    event_type: &'static str,
    command_type: &'static str,
}

impl SagaProvider {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn event_type(&self) -> &'static str {
        self.event_type
    }

    pub fn command_type(&self) -> &'static str {
        self.command_type
    }
}

#[derive(Clone)]
pub struct ProvidersIntrospectionResult<'a> {
    pub events: Vec<&'a EventHandlerProvider>,
    pub queries: Vec<&'a QueryHandlerProvider>,
    pub commands: Vec<&'a CommandHandlerProvider>,
    pub sagas: Vec<&'a SagaProvider>,
}

#[derive(Default)]
pub struct ExplorerService {
    commands: Vec<CommandHandlerProvider>,
    queries: Vec<QueryHandlerProvider>,
    events: Vec<EventHandlerProvider>,
    sagas: Vec<SagaProvider>,
}

impl ExplorerService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_command_handler<C, R, H, F>(
        &mut self,
        name: impl Into<String>,
        handler_factory: F,
    ) -> &mut Self
    where
        C: Command,
        R: Any + Send + Sync,
        H: CommandHandler<C, R> + 'static,
        F: Fn() -> H + Send + Sync + 'static,
    {
        self.commands.push(CommandHandlerProvider {
            name: name.into(),
            command_type: type_name::<C>(),
            handler_type: type_name::<H>(),
            registrar: Box::new(move |command_bus| {
                command_bus.bind::<C, R, H>(handler_factory());
            }),
        });
        self
    }

    pub fn add_query_handler<Q, R, H, F>(
        &mut self,
        name: impl Into<String>,
        handler_factory: F,
    ) -> &mut Self
    where
        Q: Query,
        R: Any + Send + Sync,
        H: QueryHandler<Q, R> + 'static,
        F: Fn() -> H + Send + Sync + 'static,
    {
        self.queries.push(QueryHandlerProvider {
            name: name.into(),
            query_type: type_name::<Q>(),
            result_type: type_name::<R>(),
            handler_type: type_name::<H>(),
            registrar: Box::new(move |query_bus| {
                query_bus.bind::<Q, R, H>(handler_factory());
            }),
        });
        self
    }

    pub fn add_event_handler<E, H, F>(
        &mut self,
        name: impl Into<String>,
        handler_factory: F,
    ) -> &mut Self
    where
        E: Event,
        H: EventHandler<E> + 'static,
        F: Fn() -> H + Send + Sync + 'static,
    {
        self.events.push(EventHandlerProvider {
            name: name.into(),
            event_type: type_name::<E>(),
            handler_type: type_name::<H>(),
            registrar: Box::new(move |event_bus| {
                event_bus.bind::<E, H>(handler_factory());
            }),
        });
        self
    }

    pub fn add_saga<E, C>(&mut self, name: impl Into<String>) -> &mut Self
    where
        E: Event,
        C: Command,
    {
        self.sagas.push(SagaProvider {
            name: name.into(),
            event_type: type_name::<E>(),
            command_type: type_name::<C>(),
        });
        self
    }

    pub fn explore(&self) -> ProvidersIntrospectionResult<'_> {
        ProvidersIntrospectionResult {
            events: self.events.iter().collect(),
            queries: self.queries.iter().collect(),
            commands: self.commands.iter().collect(),
            sagas: self.sagas.iter().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct CreateHeroCommand;

    struct CreateHeroHandler;

    impl CommandHandler<CreateHeroCommand, &'static str> for CreateHeroHandler {
        fn execute(&self, _command: &CreateHeroCommand) -> &'static str {
            "created"
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct GetHeroQuery;

    struct GetHeroHandler;

    impl QueryHandler<GetHeroQuery, u32> for GetHeroHandler {
        fn execute(&self, _query: &GetHeroQuery) -> u32 {
            42
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct HeroCreatedEvent;

    struct HeroCreatedHandler {
        calls: Arc<Mutex<usize>>,
    }

    impl EventHandler<HeroCreatedEvent> for HeroCreatedHandler {
        fn handle(&self, _event: &HeroCreatedEvent) {
            *self.calls.lock().expect("calls lock") += 1;
        }
    }

    #[test]
    fn explorer_collects_and_binds_registered_providers() {
        let calls = Arc::new(Mutex::new(0));
        let mut explorer = ExplorerService::new();
        explorer
            .add_command_handler::<CreateHeroCommand, &'static str, _, _>(
                "CreateHeroHandler",
                || CreateHeroHandler,
            )
            .add_query_handler::<GetHeroQuery, u32, _, _>("GetHeroHandler", || GetHeroHandler)
            .add_event_handler::<HeroCreatedEvent, _, _>("HeroCreatedHandler", {
                let calls = Arc::clone(&calls);
                move || HeroCreatedHandler {
                    calls: Arc::clone(&calls),
                }
            })
            .add_saga::<HeroCreatedEvent, CreateHeroCommand>("hero_created_saga");

        let result = explorer.explore();
        assert_eq!(result.commands.len(), 1);
        assert_eq!(result.queries.len(), 1);
        assert_eq!(result.events.len(), 1);
        assert_eq!(result.sagas.len(), 1);

        let mut command_bus = CommandBus::new();
        let mut query_bus = QueryBus::new();
        let mut event_bus = EventBus::new();
        result.commands[0].bind(&mut command_bus);
        result.queries[0].bind(&mut query_bus);
        result.events[0].bind(&mut event_bus);

        assert_eq!(
            command_bus
                .execute::<CreateHeroCommand, &'static str>(CreateHeroCommand)
                .expect("command should execute"),
            "created"
        );
        assert_eq!(
            query_bus
                .execute::<GetHeroQuery, u32>(GetHeroQuery)
                .expect("query should execute"),
            42
        );
        event_bus
            .publish(HeroCreatedEvent)
            .expect("event should publish");
        assert_eq!(*calls.lock().expect("calls lock"), 1);
    }
}
