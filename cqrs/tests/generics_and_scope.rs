use std::any::TypeId;
use std::sync::{Arc, Mutex};

use cqrs::classes::{
    Command as CommandMarker, CommandResult, HasCommandResult, HasQueryResult,
    Query as QueryMarker, QueryResult,
};
use cqrs::{
    AggregateRoot, AggregateRootStorage, AsyncContext, CommandBus, CommandHandler, EventBus,
    EventHandler, QueryBus, QueryHandler,
};

#[derive(Clone, Debug, PartialEq, Eq)]
struct HeroSummary {
    id: String,
    victories: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CustomCommand {
    value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CustomQuery {
    id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct HeroLeveledUp {
    hero_id: String,
    level: u32,
}

struct PublishableHeroAggregate;

struct MarkerCommandHandler;

impl CommandHandler<CommandMarker<String>, String> for MarkerCommandHandler {
    fn execute(&self, _command: &CommandMarker<String>) -> String {
        "typed command result".to_string()
    }
}

struct CustomCommandHandler;

impl CommandHandler<CustomCommand, HeroSummary> for CustomCommandHandler {
    fn execute(&self, command: &CustomCommand) -> HeroSummary {
        HeroSummary {
            id: command.value.clone(),
            victories: 7,
        }
    }
}

struct MarkerQueryHandler;

impl QueryHandler<QueryMarker<HeroSummary>, HeroSummary> for MarkerQueryHandler {
    fn execute(&self, _query: &QueryMarker<HeroSummary>) -> HeroSummary {
        HeroSummary {
            id: "hero-query".to_string(),
            victories: 3,
        }
    }
}

struct CustomQueryHandler;

impl QueryHandler<CustomQuery, Vec<HeroSummary>> for CustomQueryHandler {
    fn execute(&self, query: &CustomQuery) -> Vec<HeroSummary> {
        vec![HeroSummary {
            id: query.id.clone(),
            victories: 1,
        }]
    }
}

struct HeroLeveledUpHandler {
    seen: Arc<Mutex<Vec<HeroLeveledUp>>>,
}

impl EventHandler<HeroLeveledUp> for HeroLeveledUpHandler {
    fn handle(&self, event: &HeroLeveledUp) {
        self.seen
            .lock()
            .expect("seen events lock")
            .push(event.clone());
    }
}

#[test]
fn command_marker_result_type_and_explicit_custom_command_result_are_preserved() {
    fn accept_marker_result(_: CommandResult<CommandMarker<String>>) {}

    accept_marker_result("compile-time string".to_string());

    let mut command_bus = CommandBus::new();
    command_bus.bind::<CommandMarker<String>, String, _>(MarkerCommandHandler);
    command_bus.bind::<CustomCommand, HeroSummary, _>(CustomCommandHandler);

    let marker_result = command_bus
        .execute::<CommandMarker<String>, String>(CommandMarker::new())
        .expect("marker command should execute with its result type");
    let custom_result = command_bus
        .execute::<CustomCommand, HeroSummary>(CustomCommand {
            value: "hero-custom".to_string(),
        })
        .expect("custom command should execute with explicit result type");

    assert_eq!(marker_result, "typed command result");
    assert_eq!(
        custom_result,
        HeroSummary {
            id: "hero-custom".to_string(),
            victories: 7,
        }
    );
    assert_eq!(
        command_bus.published(),
        &[
            TypeId::of::<CommandMarker<String>>(),
            TypeId::of::<CustomCommand>()
        ]
    );
}

#[test]
fn query_marker_result_type_and_explicit_custom_query_result_are_preserved() {
    fn accept_marker_result(_: QueryResult<QueryMarker<HeroSummary>>) {}

    accept_marker_result(HeroSummary {
        id: "compile-time hero".to_string(),
        victories: 2,
    });

    let mut query_bus = QueryBus::new();
    query_bus.bind::<QueryMarker<HeroSummary>, HeroSummary, _>(MarkerQueryHandler);
    query_bus.bind::<CustomQuery, Vec<HeroSummary>, _>(CustomQueryHandler);

    let marker_result = query_bus
        .execute::<QueryMarker<HeroSummary>, HeroSummary>(QueryMarker::new())
        .expect("marker query should execute with its result type");
    let custom_result = query_bus
        .execute::<CustomQuery, Vec<HeroSummary>>(CustomQuery {
            id: "hero-custom".to_string(),
        })
        .expect("custom query should execute with explicit result type");

    assert_eq!(
        marker_result,
        HeroSummary {
            id: "hero-query".to_string(),
            victories: 3,
        }
    );
    assert_eq!(
        custom_result,
        vec![HeroSummary {
            id: "hero-custom".to_string(),
            victories: 1,
        }]
    );
    assert_eq!(
        query_bus.published(),
        &[
            TypeId::of::<QueryMarker<HeroSummary>>(),
            TypeId::of::<CustomQuery>()
        ]
    );
}

#[test]
fn command_and_query_handler_traits_enforce_marker_result_types() {
    struct StrictCommand;
    impl HasCommandResult for StrictCommand {
        type Result = HeroSummary;
    }

    struct StrictQuery;
    impl HasQueryResult for StrictQuery {
        type Result = Vec<HeroSummary>;
    }

    struct StrictCommandHandler;
    impl CommandHandler<StrictCommand, CommandResult<StrictCommand>> for StrictCommandHandler {
        fn execute(&self, _command: &StrictCommand) -> CommandResult<StrictCommand> {
            HeroSummary {
                id: "strict-command".to_string(),
                victories: 5,
            }
        }
    }

    struct StrictQueryHandler;
    impl QueryHandler<StrictQuery, QueryResult<StrictQuery>> for StrictQueryHandler {
        fn execute(&self, _query: &StrictQuery) -> QueryResult<StrictQuery> {
            vec![HeroSummary {
                id: "strict-query".to_string(),
                victories: 8,
            }]
        }
    }

    let mut command_bus = CommandBus::new();
    command_bus.bind::<StrictCommand, CommandResult<StrictCommand>, _>(StrictCommandHandler);
    let command_result = command_bus
        .execute::<StrictCommand, CommandResult<StrictCommand>>(StrictCommand)
        .expect("strict command should execute");

    let mut query_bus = QueryBus::new();
    query_bus.bind::<StrictQuery, QueryResult<StrictQuery>, _>(StrictQueryHandler);
    let query_result = query_bus
        .execute::<StrictQuery, QueryResult<StrictQuery>>(StrictQuery)
        .expect("strict query should execute");

    assert_eq!(
        command_result,
        HeroSummary {
            id: "strict-command".to_string(),
            victories: 5,
        }
    );
    assert_eq!(
        query_result,
        vec![HeroSummary {
            id: "strict-query".to_string(),
            victories: 8,
        }]
    );
}

#[test]
fn async_context_ids_are_unique_and_attach_returns_context() {
    AsyncContext::detach_all();

    let first = AsyncContext::new();
    let second = AsyncContext::new();
    let command = CustomCommand {
        value: "hero-context".to_string(),
    };

    first.attach_to(&command);

    assert_ne!(first.id(), second.id());
    assert_eq!(AsyncContext::of(&command), Some(first));
    assert!(AsyncContext::is_attached(&command));

    AsyncContext::detach_all();
}

#[test]
fn aggregate_root_storage_tracks_aggregate_types_not_only_event_types() {
    let mut storage = AggregateRootStorage::new();
    storage.add::<PublishableHeroAggregate>();

    assert_eq!(storage.len(), 1);
    assert_eq!(
        storage.drain(),
        vec![TypeId::of::<PublishableHeroAggregate>()]
    );
    assert!(storage.is_empty());
}

#[test]
fn aggregate_load_from_history_does_not_stage_events() {
    let mut aggregate = AggregateRoot::<HeroLeveledUp>::new();

    aggregate
        .load_from_history(vec![
            HeroLeveledUp {
                hero_id: "hero-1".to_string(),
                level: 2,
            },
            HeroLeveledUp {
                hero_id: "hero-1".to_string(),
                level: 3,
            },
        ])
        .expect("history should load");

    assert!(aggregate.get_uncommitted_events().is_empty());
}

#[test]
fn aggregate_auto_commit_publishes_new_events_without_staging_them() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let mut event_bus = EventBus::new();
    event_bus.bind::<HeroLeveledUp, _>(HeroLeveledUpHandler {
        seen: Arc::clone(&seen),
    });

    let mut aggregate = AggregateRoot::<HeroLeveledUp>::new();
    aggregate.set_auto_commit(true);

    let event = HeroLeveledUp {
        hero_id: "hero-1".to_string(),
        level: 4,
    };
    aggregate
        .apply(event.clone(), Some(&mut event_bus))
        .expect("auto-commit event should publish");

    assert!(aggregate.get_uncommitted_events().is_empty());
    assert_eq!(seen.lock().expect("seen events lock").as_slice(), &[event]);
    assert_eq!(event_bus.published(), &[TypeId::of::<HeroLeveledUp>()]);
}
