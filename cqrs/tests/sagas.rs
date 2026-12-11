use std::any::TypeId;
use std::sync::{Arc, Mutex};

use cqrs::{CommandBus, CommandHandler, CqrsError, Saga, SagaBus};

const HERO_ID: &str = "hero-1";
const DRAGON_ID: &str = "dragon-1";
const ITEM_ID: &str = "item-1";

#[derive(Clone, Debug, PartialEq, Eq)]
struct HeroKilledDragonEvent {
    hero_id: String,
    dragon_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct HeroRestedEvent {
    hero_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DropAncientItemCommand {
    hero_id: String,
    item_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct AwardExperienceCommand {
    hero_id: String,
    amount: u32,
}

#[derive(Default)]
struct Calls {
    dropped_items: Vec<DropAncientItemCommand>,
    awarded_experience: Vec<AwardExperienceCommand>,
}

struct DropAncientItemHandler {
    calls: Arc<Mutex<Calls>>,
}

impl CommandHandler<DropAncientItemCommand, ()> for DropAncientItemHandler {
    fn execute(&self, command: &DropAncientItemCommand) {
        self.calls
            .lock()
            .expect("calls lock")
            .dropped_items
            .push(command.clone());
    }
}

struct AwardExperienceHandler {
    calls: Arc<Mutex<Calls>>,
}

impl CommandHandler<AwardExperienceCommand, ()> for AwardExperienceHandler {
    fn execute(&self, command: &AwardExperienceCommand) {
        self.calls
            .lock()
            .expect("calls lock")
            .awarded_experience
            .push(command.clone());
    }
}

#[test]
fn saga_maps_event_to_command_and_dispatches_through_command_bus() {
    let calls = Arc::new(Mutex::new(Calls::default()));
    let mut command_bus = CommandBus::new();
    command_bus.bind::<DropAncientItemCommand, (), _>(DropAncientItemHandler {
        calls: Arc::clone(&calls),
    });

    let mut saga_bus = SagaBus::new();
    saga_bus.bind::<HeroKilledDragonEvent, DropAncientItemCommand, _>(
        |event: &HeroKilledDragonEvent| {
            Some(DropAncientItemCommand {
                hero_id: event.hero_id.clone(),
                item_id: ITEM_ID.to_string(),
            })
        },
    );

    let dispatched = saga_bus
        .execute(
            &HeroKilledDragonEvent {
                hero_id: HERO_ID.to_string(),
                dragon_id: DRAGON_ID.to_string(),
            },
            &mut command_bus,
        )
        .expect("saga should dispatch command");

    assert_eq!(dispatched, vec![TypeId::of::<DropAncientItemCommand>()]);
    assert_eq!(
        calls.lock().expect("calls lock").dropped_items,
        vec![DropAncientItemCommand {
            hero_id: HERO_ID.to_string(),
            item_id: ITEM_ID.to_string(),
        }]
    );
    assert_eq!(
        command_bus.published(),
        &[TypeId::of::<DropAncientItemCommand>()]
    );
}

#[test]
fn saga_ignores_none_without_dispatching_a_command() {
    let calls = Arc::new(Mutex::new(Calls::default()));
    let mut command_bus = CommandBus::new();
    command_bus.bind::<AwardExperienceCommand, (), _>(AwardExperienceHandler {
        calls: Arc::clone(&calls),
    });

    let mut saga_bus = SagaBus::new();
    saga_bus.bind::<HeroRestedEvent, AwardExperienceCommand, _>(|_event: &HeroRestedEvent| None);

    let dispatched = saga_bus
        .execute(
            &HeroRestedEvent {
                hero_id: HERO_ID.to_string(),
            },
            &mut command_bus,
        )
        .expect("none saga should be ignored");

    assert!(dispatched.is_empty());
    assert!(
        calls
            .lock()
            .expect("calls lock")
            .awarded_experience
            .is_empty()
    );
    assert!(command_bus.published().is_empty());
}

#[test]
fn multiple_sagas_for_same_event_dispatch_in_registration_order() {
    let calls = Arc::new(Mutex::new(Calls::default()));
    let mut command_bus = CommandBus::new();
    command_bus.bind::<DropAncientItemCommand, (), _>(DropAncientItemHandler {
        calls: Arc::clone(&calls),
    });
    command_bus.bind::<AwardExperienceCommand, (), _>(AwardExperienceHandler {
        calls: Arc::clone(&calls),
    });

    let mut saga_bus = SagaBus::new();
    saga_bus.bind::<HeroKilledDragonEvent, DropAncientItemCommand, _>(
        |event: &HeroKilledDragonEvent| {
            Some(DropAncientItemCommand {
                hero_id: event.hero_id.clone(),
                item_id: ITEM_ID.to_string(),
            })
        },
    );
    saga_bus.bind::<HeroKilledDragonEvent, AwardExperienceCommand, _>(
        |event: &HeroKilledDragonEvent| {
            Some(AwardExperienceCommand {
                hero_id: event.hero_id.clone(),
                amount: 10,
            })
        },
    );

    let dispatched = saga_bus
        .execute(
            &HeroKilledDragonEvent {
                hero_id: HERO_ID.to_string(),
                dragon_id: DRAGON_ID.to_string(),
            },
            &mut command_bus,
        )
        .expect("sagas should dispatch commands");

    assert_eq!(
        dispatched,
        vec![
            TypeId::of::<DropAncientItemCommand>(),
            TypeId::of::<AwardExperienceCommand>(),
        ]
    );
    assert_eq!(
        command_bus.published(),
        &[
            TypeId::of::<DropAncientItemCommand>(),
            TypeId::of::<AwardExperienceCommand>(),
        ]
    );
}

#[test]
fn invalid_optional_saga_returns_invalid_saga_error() {
    let mut saga_bus = SagaBus::new();
    let error = saga_bus
        .register_optional::<HeroKilledDragonEvent, DropAncientItemCommand>(None)
        .expect_err("missing saga should be invalid");

    assert_eq!(error, CqrsError::InvalidSaga);
    assert_eq!(saga_bus.saga_count_for::<HeroKilledDragonEvent>(), 0);
}

#[test]
fn boxed_saga_registration_uses_same_execution_path() {
    let calls = Arc::new(Mutex::new(Calls::default()));
    let mut command_bus = CommandBus::new();
    command_bus.bind::<AwardExperienceCommand, (), _>(AwardExperienceHandler {
        calls: Arc::clone(&calls),
    });

    let saga: Saga<HeroKilledDragonEvent, AwardExperienceCommand> = Box::new(|event| {
        Some(AwardExperienceCommand {
            hero_id: event.hero_id.clone(),
            amount: 25,
        })
    });

    let mut saga_bus = SagaBus::new();
    saga_bus.register(saga).expect("boxed saga should register");

    saga_bus
        .execute(
            &HeroKilledDragonEvent {
                hero_id: HERO_ID.to_string(),
                dragon_id: DRAGON_ID.to_string(),
            },
            &mut command_bus,
        )
        .expect("boxed saga should dispatch");

    assert_eq!(
        calls.lock().expect("calls lock").awarded_experience,
        vec![AwardExperienceCommand {
            hero_id: HERO_ID.to_string(),
            amount: 25,
        }]
    );
}
