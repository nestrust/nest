use std::any::TypeId;
use std::sync::{Arc, Mutex};

use cqrs::{
    AsyncContext, CommandBus, CommandHandler, EventHandler, QueryBus, QueryHandler, SagaBus,
};

const HERO_ID: &str = "1234";
const DRAGON_ID: &str = "4567";
const ANCIENT_ITEM_ID: &str = "12456789";

#[derive(Clone, Debug, PartialEq, Eq)]
struct ScopedKillDragonCommand {
    hero_id: String,
    dragon_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ScopedDropAncientItemCommand {
    hero_id: String,
    item_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ScopedGetHeroesQuery;

#[derive(Clone, Debug, PartialEq, Eq)]
struct ScopedHero {
    id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ScopedHeroKilledDragonEvent {
    hero_id: String,
    dragon_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ScopedHeroFoundItemEvent {
    hero_id: String,
    item_id: String,
}

#[derive(Default)]
struct ScopedCalls {
    kill_commands: Vec<ScopedKillDragonCommand>,
    drop_commands: Vec<ScopedDropAncientItemCommand>,
    killed_events: Vec<ScopedHeroKilledDragonEvent>,
    found_item_events: Vec<ScopedHeroFoundItemEvent>,
    kill_command_contexts: Vec<Option<AsyncContext>>,
    drop_command_contexts: Vec<Option<AsyncContext>>,
    saga_command_contexts: Vec<Option<AsyncContext>>,
    query_contexts: Vec<Option<AsyncContext>>,
}

type SharedScopedCalls = Arc<Mutex<ScopedCalls>>;

struct ScopedKillDragonHandler {
    calls: SharedScopedCalls,
}

impl CommandHandler<ScopedKillDragonCommand, ScopedHeroKilledDragonEvent>
    for ScopedKillDragonHandler
{
    fn execute(&self, command: &ScopedKillDragonCommand) -> ScopedHeroKilledDragonEvent {
        self.calls
            .lock()
            .expect("scoped calls lock")
            .kill_commands
            .push(command.clone());
        self.calls
            .lock()
            .expect("scoped calls lock")
            .kill_command_contexts
            .push(AsyncContext::of(command));

        ScopedHeroKilledDragonEvent {
            hero_id: command.hero_id.clone(),
            dragon_id: command.dragon_id.clone(),
        }
    }
}

struct ScopedDropAncientItemHandler {
    calls: SharedScopedCalls,
}

impl CommandHandler<ScopedDropAncientItemCommand, ()> for ScopedDropAncientItemHandler {
    fn execute(&self, command: &ScopedDropAncientItemCommand) {
        self.calls
            .lock()
            .expect("scoped calls lock")
            .drop_commands
            .push(command.clone());
        self.calls
            .lock()
            .expect("scoped calls lock")
            .drop_command_contexts
            .push(AsyncContext::of(command));
    }
}

struct ScopedGetHeroesHandler {
    calls: SharedScopedCalls,
}

impl QueryHandler<ScopedGetHeroesQuery, Vec<ScopedHero>> for ScopedGetHeroesHandler {
    fn execute(&self, query: &ScopedGetHeroesQuery) -> Vec<ScopedHero> {
        self.calls
            .lock()
            .expect("scoped calls lock")
            .query_contexts
            .push(AsyncContext::of(query));

        vec![ScopedHero {
            id: HERO_ID.to_string(),
        }]
    }
}

struct ScopedHeroKilledDragonHandler {
    calls: SharedScopedCalls,
}

impl EventHandler<ScopedHeroKilledDragonEvent> for ScopedHeroKilledDragonHandler {
    fn handle(&self, event: &ScopedHeroKilledDragonEvent) {
        self.calls
            .lock()
            .expect("scoped calls lock")
            .killed_events
            .push(event.clone());
    }
}

struct ScopedHeroFoundItemHandler {
    calls: SharedScopedCalls,
}

impl EventHandler<ScopedHeroFoundItemEvent> for ScopedHeroFoundItemHandler {
    fn handle(&self, event: &ScopedHeroFoundItemEvent) {
        self.calls
            .lock()
            .expect("scoped calls lock")
            .found_item_events
            .push(event.clone());
    }
}

#[test]
fn scoped_command_event_and_saga_flow_merges_context_from_event_to_command() {
    AsyncContext::detach_all();

    let calls = Arc::new(Mutex::new(ScopedCalls::default()));
    let mut command_bus = CommandBus::new();
    command_bus.bind::<ScopedKillDragonCommand, ScopedHeroKilledDragonEvent, _>(
        ScopedKillDragonHandler {
            calls: Arc::clone(&calls),
        },
    );
    command_bus.bind::<ScopedDropAncientItemCommand, (), _>(ScopedDropAncientItemHandler {
        calls: Arc::clone(&calls),
    });

    let context = AsyncContext::new();
    let kill_command = ScopedKillDragonCommand {
        hero_id: HERO_ID.to_string(),
        dragon_id: DRAGON_ID.to_string(),
    };
    context.attach_to(&kill_command);
    assert_eq!(AsyncContext::of(&kill_command), Some(context));

    let killed_event = command_bus
        .execute::<ScopedKillDragonCommand, ScopedHeroKilledDragonEvent>(kill_command)
        .expect("scoped kill dragon command should return an event");
    context.attach_to(&killed_event);
    assert_eq!(AsyncContext::of(&killed_event), Some(context));

    let mut saga_bus = SagaBus::new();
    saga_bus.bind::<ScopedHeroKilledDragonEvent, ScopedDropAncientItemCommand, _>({
        let calls = Arc::clone(&calls);
        move |event: &ScopedHeroKilledDragonEvent| {
            let command = ScopedDropAncientItemCommand {
                hero_id: event.hero_id.clone(),
                item_id: ANCIENT_ITEM_ID.to_string(),
            };
            calls
                .lock()
                .expect("scoped calls lock")
                .saga_command_contexts
                .push(AsyncContext::of(&command));
            Some(command)
        }
    });

    let dispatched = saga_bus
        .execute(&killed_event, &mut command_bus)
        .expect("scoped saga should dispatch drop ancient item command");

    assert_eq!(
        dispatched,
        vec![TypeId::of::<ScopedDropAncientItemCommand>()]
    );
    assert_eq!(
        command_bus.published(),
        &[
            TypeId::of::<ScopedKillDragonCommand>(),
            TypeId::of::<ScopedDropAncientItemCommand>(),
        ]
    );

    let calls = calls.lock().expect("scoped calls lock");
    assert_eq!(
        calls.kill_commands,
        vec![ScopedKillDragonCommand {
            hero_id: HERO_ID.to_string(),
            dragon_id: DRAGON_ID.to_string(),
        }]
    );
    assert_eq!(
        calls.drop_commands,
        vec![ScopedDropAncientItemCommand {
            hero_id: HERO_ID.to_string(),
            item_id: ANCIENT_ITEM_ID.to_string(),
        }]
    );
    assert_eq!(calls.saga_command_contexts, vec![None]);
    assert_eq!(calls.drop_command_contexts, vec![Some(context)]);

    AsyncContext::detach_all();
}

#[test]
fn scoped_event_handlers_can_observe_context_on_events_by_public_trait_api() {
    AsyncContext::detach_all();

    let calls = Arc::new(Mutex::new(ScopedCalls::default()));
    let handler = ScopedHeroKilledDragonHandler {
        calls: Arc::clone(&calls),
    };
    let context = AsyncContext::new();
    let event = ScopedHeroKilledDragonEvent {
        hero_id: HERO_ID.to_string(),
        dragon_id: DRAGON_ID.to_string(),
    };

    context.attach_to(&event);
    assert_eq!(AsyncContext::of(&event), Some(context));

    handler.handle(&event);

    assert_eq!(
        calls.lock().expect("scoped calls lock").killed_events,
        vec![ScopedHeroKilledDragonEvent {
            hero_id: HERO_ID.to_string(),
            dragon_id: DRAGON_ID.to_string(),
        }]
    );
    assert_eq!(AsyncContext::of(&event), Some(context));

    AsyncContext::detach_all();
}

#[test]
fn scoped_kill_dragon_command_without_context_returns_expected_event() {
    AsyncContext::detach_all();

    let calls = Arc::new(Mutex::new(ScopedCalls::default()));
    let mut command_bus = CommandBus::new();
    command_bus.bind::<ScopedKillDragonCommand, ScopedHeroKilledDragonEvent, _>(
        ScopedKillDragonHandler {
            calls: Arc::clone(&calls),
        },
    );

    let command = ScopedKillDragonCommand {
        hero_id: HERO_ID.to_string(),
        dragon_id: DRAGON_ID.to_string(),
    };
    let event = command_bus
        .execute::<ScopedKillDragonCommand, ScopedHeroKilledDragonEvent>(command.clone())
        .expect("scoped kill dragon command without context should execute");

    assert_eq!(
        event,
        ScopedHeroKilledDragonEvent {
            hero_id: HERO_ID.to_string(),
            dragon_id: DRAGON_ID.to_string(),
        }
    );
    assert_eq!(AsyncContext::of(&event), None);
    assert_eq!(
        calls.lock().expect("scoped calls lock").kill_commands,
        vec![command]
    );
    assert_eq!(
        calls
            .lock()
            .expect("scoped calls lock")
            .kill_command_contexts,
        vec![None]
    );
    assert_eq!(
        command_bus.published(),
        &[TypeId::of::<ScopedKillDragonCommand>()]
    );

    AsyncContext::detach_all();
}

#[test]
fn scoped_command_and_query_execute_with_context_preserves_handler_context() {
    AsyncContext::detach_all();

    let calls = Arc::new(Mutex::new(ScopedCalls::default()));
    let mut command_bus = CommandBus::new();
    command_bus.bind::<ScopedKillDragonCommand, ScopedHeroKilledDragonEvent, _>(
        ScopedKillDragonHandler {
            calls: Arc::clone(&calls),
        },
    );
    let mut query_bus = QueryBus::new();
    query_bus.bind::<ScopedGetHeroesQuery, Vec<ScopedHero>, _>(ScopedGetHeroesHandler {
        calls: Arc::clone(&calls),
    });

    let context = AsyncContext::new();
    command_bus
        .execute_with_context::<ScopedKillDragonCommand, ScopedHeroKilledDragonEvent>(
            ScopedKillDragonCommand {
                hero_id: HERO_ID.to_string(),
                dragon_id: DRAGON_ID.to_string(),
            },
            &context,
        )
        .expect("scoped command should execute with context");
    query_bus
        .execute_with_context::<ScopedGetHeroesQuery, Vec<ScopedHero>>(
            ScopedGetHeroesQuery,
            &context,
        )
        .expect("scoped query should execute with context");

    let calls = calls.lock().expect("scoped calls lock");
    assert_eq!(calls.kill_command_contexts, vec![Some(context)]);
    assert_eq!(calls.query_contexts, vec![Some(context)]);

    AsyncContext::detach_all();
}

#[test]
fn scoped_found_item_handler_matches_drop_ancient_item_event_shape() {
    let calls = Arc::new(Mutex::new(ScopedCalls::default()));
    let handler = ScopedHeroFoundItemHandler {
        calls: Arc::clone(&calls),
    };
    let event = ScopedHeroFoundItemEvent {
        hero_id: HERO_ID.to_string(),
        item_id: ANCIENT_ITEM_ID.to_string(),
    };

    handler.handle(&event);

    assert_eq!(
        calls.lock().expect("scoped calls lock").found_item_events,
        vec![ScopedHeroFoundItemEvent {
            hero_id: HERO_ID.to_string(),
            item_id: ANCIENT_ITEM_ID.to_string(),
        }]
    );
}

#[test]
fn scoped_get_heroes_query_documents_bus_value_move_context_boundary() {
    AsyncContext::detach_all();

    let calls = Arc::new(Mutex::new(ScopedCalls::default()));
    let direct_handler = ScopedGetHeroesHandler {
        calls: Arc::clone(&calls),
    };
    let mut query_bus = QueryBus::new();
    query_bus.bind::<ScopedGetHeroesQuery, Vec<ScopedHero>, _>(ScopedGetHeroesHandler {
        calls: Arc::clone(&calls),
    });

    let context = AsyncContext::new();
    let query_with_context = ScopedGetHeroesQuery;
    context.attach_to(&query_with_context);

    let direct_heroes = direct_handler.execute(&query_with_context);
    let heroes_with_context = query_bus
        .execute::<ScopedGetHeroesQuery, Vec<ScopedHero>>(query_with_context)
        .expect("scoped get heroes query should execute after value move");
    let heroes_without_context = query_bus
        .execute::<ScopedGetHeroesQuery, Vec<ScopedHero>>(ScopedGetHeroesQuery)
        .expect("scoped get heroes query without context should execute");

    assert_eq!(
        direct_heroes,
        vec![ScopedHero {
            id: HERO_ID.to_string(),
        }]
    );
    assert_eq!(
        heroes_with_context,
        vec![ScopedHero {
            id: HERO_ID.to_string(),
        }]
    );
    assert_eq!(heroes_without_context, heroes_with_context);
    // Direct handler calls preserve the attached message identity. QueryBus currently
    // accepts messages by value, so moving the query into the bus gives the handler a
    // new stack identity; automatic scoped-provider context propagation remains
    // runtime work for nest::core.
    assert_eq!(
        calls.lock().expect("scoped calls lock").query_contexts,
        vec![Some(context), None, None]
    );
    assert_eq!(
        query_bus.published(),
        &[
            TypeId::of::<ScopedGetHeroesQuery>(),
            TypeId::of::<ScopedGetHeroesQuery>(),
        ]
    );

    AsyncContext::detach_all();
}
