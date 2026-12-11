use std::any::TypeId;
use std::sync::{Arc, Mutex};

use cqrs::{AsyncContext, CommandBus, EventBus, EventPublisher, QueryBus};

mod fixtures;

use fixtures::heroes::{
    ANCIENT_ITEM_ID, DRAGON_ID, DragonDiedEvent, DragonDiedHandler, DropAncientItemCommand,
    EnemyRepository, GetHeroQuery, GetHeroesQuery, HERO_ID, Hero, HeroCalls, HeroFoundItemEvent,
    HeroKilledDragonAggregate, HeroKilledDragonEvent, KillDragonCommand,
    bind_hero_command_handlers, bind_hero_event_handlers, bind_hero_query_handlers,
    dragon_killed_saga,
};
use fixtures::noop::{NoopCalls, NoopEvent, bind_noop_handler};

#[test]
fn heroes_queries_return_repository_fixtures() {
    let mut query_bus = QueryBus::new();
    bind_hero_query_handlers(&mut query_bus);

    let heroes = query_bus
        .execute::<GetHeroesQuery, Vec<Hero>>(GetHeroesQuery)
        .expect("get heroes query should execute");
    let hero = query_bus
        .execute::<GetHeroQuery, Hero>(GetHeroQuery { id: 1234 })
        .expect("get hero query should execute");

    assert_eq!(heroes, vec![Hero::new(HERO_ID)]);
    assert_eq!(hero, Hero::new(HERO_ID));
    assert_eq!(
        query_bus.published(),
        &[TypeId::of::<GetHeroesQuery>(), TypeId::of::<GetHeroQuery>()]
    );
}

#[test]
fn kill_dragon_command_uses_hero_fixture_and_stages_dragon_death_from_event_handler() {
    let calls = Arc::new(Mutex::new(HeroCalls::default()));
    let event_bus = Arc::new(Mutex::new(EventBus::new()));
    bind_hero_event_handlers(
        &mut event_bus.lock().expect("event bus lock"),
        Arc::clone(&calls),
    );

    let mut command_bus = CommandBus::new();
    bind_hero_command_handlers(&mut command_bus, Arc::clone(&event_bus), Arc::clone(&calls));

    let command = KillDragonCommand {
        hero_id: HERO_ID.to_string(),
        dragon_id: DRAGON_ID.to_string(),
    };

    command_bus
        .execute::<KillDragonCommand, ()>(command.clone())
        .expect("kill dragon command should execute");

    let calls = calls.lock().expect("hero calls lock");
    assert_eq!(calls.kill_dragon_commands, vec![command]);
    assert_eq!(
        calls.hero_killed_dragon_events,
        vec![HeroKilledDragonEvent {
            hero_id: HERO_ID.to_string(),
            dragon_id: DRAGON_ID.to_string(),
        }]
    );
    assert_eq!(
        calls.dragon_died_events,
        vec![fixtures::heroes::DragonDiedEvent {
            dragon_id: DRAGON_ID.to_string()
        }]
    );
    assert!(calls.hero_found_item_events.is_empty());
    assert_eq!(
        event_bus.lock().expect("event bus lock").published(),
        &[TypeId::of::<HeroKilledDragonEvent>()]
    );
    assert_eq!(
        command_bus.published(),
        &[TypeId::of::<KillDragonCommand>()]
    );
}

#[test]
fn event_publisher_commits_hero_killed_dragon_aggregate_event() {
    let calls = Arc::new(Mutex::new(HeroCalls::default()));
    let mut event_bus = EventBus::new();
    event_bus.bind::<HeroKilledDragonEvent, _>(fixtures::heroes::HeroKilledDragonHandler {
        repository: EnemyRepository,
        calls: Arc::clone(&calls),
    });

    let mut hero = HeroKilledDragonAggregate::new(HERO_ID);
    hero.kill_enemy(DRAGON_ID);

    EventPublisher::new(&mut event_bus)
        .merge_object_context(hero.aggregate_mut())
        .expect("hero killed dragon aggregate event should commit");

    assert_eq!(
        event_bus.published(),
        &[TypeId::of::<HeroKilledDragonEvent>()]
    );
    assert_eq!(
        calls
            .lock()
            .expect("hero calls lock")
            .hero_killed_dragon_events,
        vec![HeroKilledDragonEvent {
            hero_id: HERO_ID.to_string(),
            dragon_id: DRAGON_ID.to_string(),
        }]
    );
    assert!(hero.aggregate_mut().get_uncommitted_events().is_empty());
}

#[test]
fn event_publisher_commits_aggregate_event_with_context() {
    AsyncContext::detach_all();

    let contexts = Arc::new(Mutex::new(Vec::new()));
    let mut event_bus = EventBus::new();
    event_bus.bind_with_bus::<HeroKilledDragonEvent, _>({
        let contexts = Arc::clone(&contexts);
        move |event, _event_bus| {
            contexts
                .lock()
                .expect("contexts lock")
                .push(AsyncContext::of(event));
            Ok(())
        }
    });

    let context = AsyncContext::new();
    let mut hero = HeroKilledDragonAggregate::new(HERO_ID);
    hero.kill_enemy(DRAGON_ID);

    EventPublisher::new(&mut event_bus)
        .merge_object_context_with_context(hero.aggregate_mut(), &context)
        .expect("hero killed dragon aggregate event should commit with context");

    assert_eq!(
        contexts.lock().expect("contexts lock").as_slice(),
        &[Some(context)]
    );

    AsyncContext::detach_all();
}

#[test]
fn hero_killed_dragon_handler_can_commit_dragon_death_into_same_event_bus() {
    let calls = Arc::new(Mutex::new(HeroCalls::default()));
    let mut event_bus = EventBus::new();

    event_bus.bind_with_bus::<HeroKilledDragonEvent, _>({
        let calls = Arc::clone(&calls);
        move |event, event_bus| {
            calls
                .lock()
                .expect("hero calls lock")
                .hero_killed_dragon_events
                .push(event.clone());

            let repository = EnemyRepository;
            let mut dragon = repository.find_one_by_id(&event.dragon_id);
            dragon.die();

            let mut publisher = EventPublisher::new(event_bus);
            publisher.merge_object_context(dragon.aggregate_mut())
        }
    });
    event_bus.bind::<DragonDiedEvent, _>(DragonDiedHandler {
        calls: Arc::clone(&calls),
    });

    event_bus
        .publish(HeroKilledDragonEvent {
            hero_id: HERO_ID.to_string(),
            dragon_id: DRAGON_ID.to_string(),
        })
        .expect("hero killed dragon event should publish nested dragon death");

    assert_eq!(
        event_bus.published(),
        &[
            TypeId::of::<HeroKilledDragonEvent>(),
            TypeId::of::<DragonDiedEvent>()
        ]
    );

    let calls = calls.lock().expect("hero calls lock");
    assert_eq!(
        calls.hero_killed_dragon_events,
        vec![HeroKilledDragonEvent {
            hero_id: HERO_ID.to_string(),
            dragon_id: DRAGON_ID.to_string(),
        }]
    );
    assert_eq!(
        calls.dragon_died_events,
        vec![DragonDiedEvent {
            dragon_id: DRAGON_ID.to_string(),
        }]
    );
}

#[test]
fn dragon_killed_saga_dispatches_drop_ancient_item_command_and_publishes_item_event() {
    let calls = Arc::new(Mutex::new(HeroCalls::default()));
    let event_bus = Arc::new(Mutex::new(EventBus::new()));
    bind_hero_event_handlers(
        &mut event_bus.lock().expect("event bus lock"),
        Arc::clone(&calls),
    );

    let mut command_bus = CommandBus::new();
    bind_hero_command_handlers(&mut command_bus, Arc::clone(&event_bus), Arc::clone(&calls));

    let saga = dragon_killed_saga();
    let command = saga(&HeroKilledDragonEvent {
        hero_id: HERO_ID.to_string(),
        dragon_id: DRAGON_ID.to_string(),
    })
    .expect("dragon killed saga should emit a command");

    command_bus
        .execute::<DropAncientItemCommand, ()>(command.clone())
        .expect("drop ancient item command should execute");

    let calls = calls.lock().expect("hero calls lock");
    assert_eq!(command.item_id, ANCIENT_ITEM_ID);
    assert_eq!(calls.drop_ancient_item_commands, vec![command]);
    assert_eq!(
        calls.hero_found_item_events,
        vec![HeroFoundItemEvent {
            hero_id: HERO_ID.to_string(),
            item_id: ANCIENT_ITEM_ID.to_string(),
        }]
    );
}

#[test]
fn noop_event_fixture_can_be_bound_without_affecting_hero_events() {
    let hero_calls = Arc::new(Mutex::new(HeroCalls::default()));
    let noop_calls = Arc::new(Mutex::new(NoopCalls::default()));
    let mut event_bus = EventBus::new();
    bind_hero_event_handlers(&mut event_bus, hero_calls);
    bind_noop_handler(&mut event_bus, Arc::clone(&noop_calls));

    event_bus
        .publish(HeroFoundItemEvent {
            hero_id: HERO_ID.to_string(),
            item_id: ANCIENT_ITEM_ID.to_string(),
        })
        .expect("hero event should publish");

    assert!(
        noop_calls
            .lock()
            .expect("noop calls lock")
            .events
            .is_empty()
    );

    event_bus
        .publish(NoopEvent)
        .expect("noop event should publish");

    assert_eq!(
        noop_calls.lock().expect("noop calls lock").events,
        vec![NoopEvent]
    );
    assert_eq!(
        event_bus.published(),
        &[
            TypeId::of::<HeroFoundItemEvent>(),
            TypeId::of::<NoopEvent>()
        ]
    );
}
