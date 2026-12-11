use std::any::TypeId;
use std::sync::{Arc, Mutex};

use cqrs::{
    CommandBus, CommandHandler, CqrsError, EventBus, EventHandler, QueryBus, QueryHandler, Saga,
    UnhandledExceptionBus, UnhandledExceptionInfo,
};

const HERO_ID: &str = "1234";
const DRAGON_ID: &str = "4567";
const ANCIENT_ITEM_ID: &str = "12456789";

#[derive(Clone, Debug, PartialEq, Eq)]
struct Hero {
    id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct KillDragonCommand {
    hero_id: String,
    dragon_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DropAncientItemCommand {
    hero_id: String,
    item_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct GetHeroesQuery;

#[derive(Clone, Debug, PartialEq, Eq)]
struct GetHeroQuery {
    id: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct HeroKilledDragonEvent {
    hero_id: String,
    dragon_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DragonDiedEvent {
    dragon_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct HeroFoundItemEvent {
    hero_id: String,
    item_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NoopEvent;

#[derive(Clone, Debug, PartialEq, Eq)]
struct MissingCommand;

#[derive(Clone, Debug, PartialEq, Eq)]
struct MissingQuery;

#[derive(Clone, Debug, PartialEq, Eq)]
struct UnhandledExceptionEvent {
    fail_at: String,
}

#[derive(Default)]
struct Calls {
    kill_dragon_commands: Vec<KillDragonCommand>,
    drop_ancient_item_commands: Vec<DropAncientItemCommand>,
    hero_killed_dragon_events: Vec<HeroKilledDragonEvent>,
    dragon_died_events: Vec<DragonDiedEvent>,
    hero_found_item_events: Vec<HeroFoundItemEvent>,
    noop_events: Vec<NoopEvent>,
}

struct KillDragonHandler {
    event_bus: Arc<Mutex<EventBus>>,
    calls: Arc<Mutex<Calls>>,
}

impl CommandHandler<KillDragonCommand, ()> for KillDragonHandler {
    fn execute(&self, command: &KillDragonCommand) {
        self.calls
            .lock()
            .expect("calls lock")
            .kill_dragon_commands
            .push(command.clone());

        let mut event_bus = self.event_bus.lock().expect("event bus lock");
        event_bus
            .publish(HeroKilledDragonEvent {
                hero_id: command.hero_id.clone(),
                dragon_id: command.dragon_id.clone(),
            })
            .expect("hero killed dragon event should publish");
        event_bus
            .publish(DragonDiedEvent {
                dragon_id: command.dragon_id.clone(),
            })
            .expect("dragon died event should publish");
    }
}

struct DropAncientItemHandler {
    event_bus: Arc<Mutex<EventBus>>,
    calls: Arc<Mutex<Calls>>,
}

impl CommandHandler<DropAncientItemCommand, ()> for DropAncientItemHandler {
    fn execute(&self, command: &DropAncientItemCommand) {
        self.calls
            .lock()
            .expect("calls lock")
            .drop_ancient_item_commands
            .push(command.clone());

        self.event_bus
            .lock()
            .expect("event bus lock")
            .publish(HeroFoundItemEvent {
                hero_id: command.hero_id.clone(),
                item_id: command.item_id.clone(),
            })
            .expect("hero found item event should publish");
    }
}

struct GetHeroesHandler;

impl QueryHandler<GetHeroesQuery, Vec<Hero>> for GetHeroesHandler {
    fn execute(&self, _query: &GetHeroesQuery) -> Vec<Hero> {
        vec![Hero {
            id: HERO_ID.to_string(),
        }]
    }
}

struct GetHeroHandler;

impl QueryHandler<GetHeroQuery, Hero> for GetHeroHandler {
    fn execute(&self, _query: &GetHeroQuery) -> Hero {
        Hero {
            id: HERO_ID.to_string(),
        }
    }
}

struct HeroKilledDragonHandler {
    calls: Arc<Mutex<Calls>>,
}

impl EventHandler<HeroKilledDragonEvent> for HeroKilledDragonHandler {
    fn handle(&self, event: &HeroKilledDragonEvent) {
        self.calls
            .lock()
            .expect("calls lock")
            .hero_killed_dragon_events
            .push(event.clone());
    }
}

struct DragonDiedHandler {
    calls: Arc<Mutex<Calls>>,
}

impl EventHandler<DragonDiedEvent> for DragonDiedHandler {
    fn handle(&self, event: &DragonDiedEvent) {
        self.calls
            .lock()
            .expect("calls lock")
            .dragon_died_events
            .push(event.clone());
    }
}

struct HeroFoundItemHandler {
    calls: Arc<Mutex<Calls>>,
}

impl EventHandler<HeroFoundItemEvent> for HeroFoundItemHandler {
    fn handle(&self, event: &HeroFoundItemEvent) {
        self.calls
            .lock()
            .expect("calls lock")
            .hero_found_item_events
            .push(event.clone());
    }
}

struct NoopHandler {
    calls: Arc<Mutex<Calls>>,
}

impl EventHandler<NoopEvent> for NoopHandler {
    fn handle(&self, event: &NoopEvent) {
        self.calls
            .lock()
            .expect("calls lock")
            .noop_events
            .push(event.clone());
    }
}

fn bind_event_handlers(event_bus: &mut EventBus, calls: Arc<Mutex<Calls>>) {
    event_bus.bind::<HeroKilledDragonEvent, _>(HeroKilledDragonHandler {
        calls: Arc::clone(&calls),
    });
    event_bus.bind::<DragonDiedEvent, _>(DragonDiedHandler {
        calls: Arc::clone(&calls),
    });
    event_bus.bind::<HeroFoundItemEvent, _>(HeroFoundItemHandler {
        calls: Arc::clone(&calls),
    });
    event_bus.bind::<NoopEvent, _>(NoopHandler { calls });
}

#[test]
fn kill_dragon_command_dispatches_expected_events_without_triggering_noop_handler() {
    let calls = Arc::new(Mutex::new(Calls::default()));
    let event_bus = Arc::new(Mutex::new(EventBus::new()));
    bind_event_handlers(
        &mut event_bus.lock().expect("event bus lock"),
        Arc::clone(&calls),
    );

    let mut command_bus = CommandBus::new();
    command_bus.bind::<KillDragonCommand, (), _>(KillDragonHandler {
        event_bus: Arc::clone(&event_bus),
        calls: Arc::clone(&calls),
    });

    let command = KillDragonCommand {
        hero_id: HERO_ID.to_string(),
        dragon_id: DRAGON_ID.to_string(),
    };

    command_bus
        .execute::<KillDragonCommand, ()>(command.clone())
        .expect("kill dragon command should execute");

    let calls = calls.lock().expect("calls lock");
    assert_eq!(calls.kill_dragon_commands, vec![command.clone()]);
    assert_eq!(
        calls.hero_killed_dragon_events,
        vec![HeroKilledDragonEvent {
            hero_id: command.hero_id,
            dragon_id: command.dragon_id.clone(),
        }]
    );
    assert_eq!(
        calls.dragon_died_events,
        vec![DragonDiedEvent {
            dragon_id: command.dragon_id,
        }]
    );
    assert!(calls.noop_events.is_empty());

    assert_eq!(
        event_bus.lock().expect("event bus lock").published(),
        &[
            TypeId::of::<HeroKilledDragonEvent>(),
            TypeId::of::<DragonDiedEvent>()
        ]
    );
    assert_eq!(
        command_bus.published(),
        &[TypeId::of::<KillDragonCommand>()]
    );
}

#[test]
fn saga_can_map_hero_killed_dragon_event_to_drop_ancient_item_command() {
    let calls = Arc::new(Mutex::new(Calls::default()));
    let event_bus = Arc::new(Mutex::new(EventBus::new()));
    bind_event_handlers(
        &mut event_bus.lock().expect("event bus lock"),
        Arc::clone(&calls),
    );

    let mut command_bus = CommandBus::new();
    command_bus.bind::<DropAncientItemCommand, (), _>(DropAncientItemHandler {
        event_bus: Arc::clone(&event_bus),
        calls: Arc::clone(&calls),
    });

    let dragon_killed_saga: Saga<HeroKilledDragonEvent, DropAncientItemCommand> =
        Box::new(|event| {
            Some(DropAncientItemCommand {
                hero_id: event.hero_id.clone(),
                item_id: ANCIENT_ITEM_ID.to_string(),
            })
        });

    let command = dragon_killed_saga(&HeroKilledDragonEvent {
        hero_id: HERO_ID.to_string(),
        dragon_id: DRAGON_ID.to_string(),
    })
    .expect("saga should return a command");

    command_bus
        .execute::<DropAncientItemCommand, ()>(command.clone())
        .expect("drop ancient item command should execute");

    let calls = calls.lock().expect("calls lock");
    assert_eq!(calls.drop_ancient_item_commands, vec![command.clone()]);
    assert_eq!(
        calls.hero_found_item_events,
        vec![HeroFoundItemEvent {
            hero_id: command.hero_id,
            item_id: command.item_id,
        }]
    );
}

#[test]
fn get_heroes_query_returns_all_heroes() {
    let mut query_bus = QueryBus::new();
    query_bus.bind::<GetHeroesQuery, Vec<Hero>, _>(GetHeroesHandler);

    let heroes = query_bus
        .execute::<GetHeroesQuery, Vec<Hero>>(GetHeroesQuery)
        .expect("get heroes query should execute");

    assert_eq!(
        heroes,
        vec![Hero {
            id: HERO_ID.to_string()
        }]
    );
    assert_eq!(query_bus.published(), &[TypeId::of::<GetHeroesQuery>()]);
}

#[test]
fn get_hero_query_returns_single_hero() {
    let mut query_bus = QueryBus::new();
    query_bus.bind::<GetHeroQuery, Hero, _>(GetHeroHandler);

    let hero = query_bus
        .execute::<GetHeroQuery, Hero>(GetHeroQuery { id: 1234 })
        .expect("get hero query should execute");

    assert_eq!(
        hero,
        Hero {
            id: HERO_ID.to_string()
        }
    );
    assert_eq!(query_bus.published(), &[TypeId::of::<GetHeroQuery>()]);
}

#[test]
fn missing_command_and_query_handlers_return_not_found_errors() {
    let mut command_bus = CommandBus::new();
    let command_error = command_bus
        .execute::<MissingCommand, ()>(MissingCommand)
        .expect_err("missing command handler should return an error");
    assert!(matches!(
        command_error,
        CqrsError::CommandHandlerNotFound { .. }
    ));

    let mut query_bus = QueryBus::new();
    let query_error = query_bus
        .execute::<MissingQuery, ()>(MissingQuery)
        .expect_err("missing query handler should return an error");
    assert!(matches!(
        query_error,
        CqrsError::QueryHandlerNotFound { .. }
    ));
}

#[test]
fn event_without_registered_handler_is_still_published() {
    let mut event_bus = EventBus::new();

    event_bus
        .publish(NoopEvent)
        .expect("event without handlers should publish successfully");

    assert_eq!(event_bus.published(), &[TypeId::of::<NoopEvent>()]);
}

#[test]
fn unhandled_exception_bus_stores_published_exception_info() {
    let mut bus = UnhandledExceptionBus::new();
    let cause = UnhandledExceptionEvent {
        fail_at: "event".to_string(),
    };
    let exception = "Unhandled exception in event".to_string();

    bus.publish(UnhandledExceptionInfo {
        cause: cause.clone(),
        exception: exception.clone(),
    });

    assert_eq!(bus.published().len(), 1);
    assert_eq!(bus.published()[0].cause, cause);
    assert_eq!(bus.published()[0].exception, exception);
}
