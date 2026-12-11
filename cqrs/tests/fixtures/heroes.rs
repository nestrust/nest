use std::sync::{Arc, Mutex};

use cqrs::{
    AggregateRoot, CommandBus, CommandHandler, EventBus, EventHandler, QueryBus, QueryHandler, Saga,
};

pub const HERO_ID: &str = "1234";
pub const DRAGON_ID: &str = "4567";
pub const ANCIENT_ITEM_ID: &str = "12456789";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hero {
    pub id: String,
}

impl Hero {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }

    pub fn kill_enemy(&self, enemy_id: impl Into<String>) -> HeroKilledDragonEvent {
        HeroKilledDragonEvent {
            hero_id: self.id.clone(),
            dragon_id: enemy_id.into(),
        }
    }

    pub fn add_item(&self, item_id: impl Into<String>) -> HeroFoundItemEvent {
        HeroFoundItemEvent {
            hero_id: self.id.clone(),
            item_id: item_id.into(),
        }
    }
}

#[derive(Debug)]
pub struct HeroKilledDragonAggregate {
    pub id: String,
    aggregate: AggregateRoot<HeroKilledDragonEvent>,
}

impl HeroKilledDragonAggregate {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            aggregate: AggregateRoot::new(),
        }
    }

    pub fn kill_enemy(&mut self, enemy_id: impl Into<String>) {
        self.aggregate
            .apply(
                HeroKilledDragonEvent {
                    hero_id: self.id.clone(),
                    dragon_id: enemy_id.into(),
                },
                None,
            )
            .expect("hero killed dragon event should be staged");
    }

    pub fn aggregate_mut(&mut self) -> &mut AggregateRoot<HeroKilledDragonEvent> {
        &mut self.aggregate
    }
}

#[derive(Debug)]
pub struct Dragon {
    pub id: String,
    aggregate: AggregateRoot<DragonDiedEvent>,
}

impl Dragon {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            aggregate: AggregateRoot::new(),
        }
    }

    pub fn die(&mut self) {
        self.aggregate
            .apply(
                DragonDiedEvent {
                    dragon_id: self.id.clone(),
                },
                None,
            )
            .expect("dragon death should be staged");
    }

    pub fn staged_events(&self) -> &[DragonDiedEvent] {
        self.aggregate.get_uncommitted_events()
    }

    pub fn aggregate_mut(&mut self) -> &mut AggregateRoot<DragonDiedEvent> {
        &mut self.aggregate
    }

    pub fn commit(&mut self, event_bus: &mut EventBus) -> Result<(), cqrs::CqrsError> {
        self.aggregate.commit(event_bus)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillDragonCommand {
    pub hero_id: String,
    pub dragon_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropAncientItemCommand {
    pub hero_id: String,
    pub item_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetHeroesQuery;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetHeroQuery {
    pub id: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeroKilledDragonEvent {
    pub hero_id: String,
    pub dragon_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DragonDiedEvent {
    pub dragon_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeroFoundItemEvent {
    pub hero_id: String,
    pub item_id: String,
}

#[derive(Default)]
pub struct HeroRepository;

impl HeroRepository {
    pub fn find_one_by_id(&self, _id: u32) -> Hero {
        Hero::new(HERO_ID)
    }

    pub fn find_all(&self) -> Vec<Hero> {
        vec![Hero::new(HERO_ID)]
    }
}

#[derive(Default)]
pub struct EnemyRepository;

impl EnemyRepository {
    pub fn find_one_by_id(&self, _id: &str) -> Dragon {
        Dragon::new(DRAGON_ID)
    }

    pub fn find_all(&self) -> Vec<Dragon> {
        vec![Dragon::new(DRAGON_ID)]
    }
}

#[derive(Default)]
pub struct HeroCalls {
    pub kill_dragon_commands: Vec<KillDragonCommand>,
    pub drop_ancient_item_commands: Vec<DropAncientItemCommand>,
    pub hero_killed_dragon_events: Vec<HeroKilledDragonEvent>,
    pub dragon_died_events: Vec<DragonDiedEvent>,
    pub hero_found_item_events: Vec<HeroFoundItemEvent>,
}

pub type SharedHeroCalls = Arc<Mutex<HeroCalls>>;

pub struct KillDragonHandler {
    pub repository: HeroRepository,
    pub event_bus: Arc<Mutex<EventBus>>,
    pub calls: SharedHeroCalls,
}

impl CommandHandler<KillDragonCommand, ()> for KillDragonHandler {
    fn execute(&self, command: &KillDragonCommand) {
        self.calls
            .lock()
            .expect("hero calls lock")
            .kill_dragon_commands
            .push(command.clone());

        let hero = self
            .repository
            .find_one_by_id(command.hero_id.parse().expect("hero id should be numeric"));
        let event = hero.kill_enemy(command.dragon_id.clone());
        self.event_bus
            .lock()
            .expect("event bus lock")
            .publish(event)
            .expect("hero killed dragon event should publish");
    }
}

pub struct DropAncientItemHandler {
    pub repository: HeroRepository,
    pub event_bus: Arc<Mutex<EventBus>>,
    pub calls: SharedHeroCalls,
}

impl CommandHandler<DropAncientItemCommand, ()> for DropAncientItemHandler {
    fn execute(&self, command: &DropAncientItemCommand) {
        self.calls
            .lock()
            .expect("hero calls lock")
            .drop_ancient_item_commands
            .push(command.clone());

        let hero = self
            .repository
            .find_one_by_id(command.hero_id.parse().expect("hero id should be numeric"));
        let event = hero.add_item(command.item_id.clone());
        self.event_bus
            .lock()
            .expect("event bus lock")
            .publish(event)
            .expect("hero found item event should publish");
    }
}

pub struct GetHeroesHandler {
    pub repository: HeroRepository,
}

impl QueryHandler<GetHeroesQuery, Vec<Hero>> for GetHeroesHandler {
    fn execute(&self, _query: &GetHeroesQuery) -> Vec<Hero> {
        self.repository.find_all()
    }
}

pub struct GetHeroHandler {
    pub repository: HeroRepository,
}

impl QueryHandler<GetHeroQuery, Hero> for GetHeroHandler {
    fn execute(&self, query: &GetHeroQuery) -> Hero {
        self.repository.find_one_by_id(query.id)
    }
}

pub struct HeroKilledDragonHandler {
    pub repository: EnemyRepository,
    pub calls: SharedHeroCalls,
}

impl EventHandler<HeroKilledDragonEvent> for HeroKilledDragonHandler {
    fn handle(&self, event: &HeroKilledDragonEvent) {
        self.calls
            .lock()
            .expect("hero calls lock")
            .hero_killed_dragon_events
            .push(event.clone());

        let mut dragon = self.repository.find_one_by_id(&event.dragon_id);
        dragon.die();
        self.calls
            .lock()
            .expect("hero calls lock")
            .dragon_died_events
            .extend_from_slice(dragon.staged_events());
    }
}

pub struct DragonDiedHandler {
    pub calls: SharedHeroCalls,
}

impl EventHandler<DragonDiedEvent> for DragonDiedHandler {
    fn handle(&self, event: &DragonDiedEvent) {
        self.calls
            .lock()
            .expect("hero calls lock")
            .dragon_died_events
            .push(event.clone());
    }
}

pub struct HeroFoundItemHandler {
    pub calls: SharedHeroCalls,
}

impl EventHandler<HeroFoundItemEvent> for HeroFoundItemHandler {
    fn handle(&self, event: &HeroFoundItemEvent) {
        self.calls
            .lock()
            .expect("hero calls lock")
            .hero_found_item_events
            .push(event.clone());
    }
}

pub fn bind_hero_event_handlers(event_bus: &mut EventBus, calls: SharedHeroCalls) {
    event_bus.bind::<HeroKilledDragonEvent, _>(HeroKilledDragonHandler {
        repository: EnemyRepository,
        calls: Arc::clone(&calls),
    });
    event_bus.bind::<DragonDiedEvent, _>(DragonDiedHandler {
        calls: Arc::clone(&calls),
    });
    event_bus.bind::<HeroFoundItemEvent, _>(HeroFoundItemHandler { calls });
}

pub fn bind_hero_command_handlers(
    command_bus: &mut CommandBus,
    event_bus: Arc<Mutex<EventBus>>,
    calls: SharedHeroCalls,
) {
    command_bus.bind::<KillDragonCommand, (), _>(KillDragonHandler {
        repository: HeroRepository,
        event_bus: Arc::clone(&event_bus),
        calls: Arc::clone(&calls),
    });
    command_bus.bind::<DropAncientItemCommand, (), _>(DropAncientItemHandler {
        repository: HeroRepository,
        event_bus,
        calls,
    });
}

pub fn bind_hero_query_handlers(query_bus: &mut QueryBus) {
    query_bus.bind::<GetHeroesQuery, Vec<Hero>, _>(GetHeroesHandler {
        repository: HeroRepository,
    });
    query_bus.bind::<GetHeroQuery, Hero, _>(GetHeroHandler {
        repository: HeroRepository,
    });
}

pub fn dragon_killed_saga() -> Saga<HeroKilledDragonEvent, DropAncientItemCommand> {
    Box::new(|event| {
        Some(DropAncientItemCommand {
            hero_id: event.hero_id.clone(),
            item_id: ANCIENT_ITEM_ID.to_string(),
        })
    })
}
