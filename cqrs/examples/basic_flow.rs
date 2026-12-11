use std::sync::{Arc, Mutex};

use cqrs::{
    AggregateRoot, CommandBus, CommandHandler, EventBus, EventHandler, QueryBus, QueryHandler,
};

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

fn main() {
    let mut command_bus = CommandBus::new();
    command_bus.bind::<KillDragonCommand, String, _>(KillDragonHandler);
    let command_result = command_bus
        .execute::<KillDragonCommand, String>(KillDragonCommand {
            hero_id: "hero-1".to_string(),
        })
        .expect("command should execute");
    assert_eq!(command_result, "hero-1 killed the dragon");

    let mut query_bus = QueryBus::new();
    query_bus.bind::<GetHeroQuery, String, _>(GetHeroHandler);
    let hero_id = query_bus
        .execute::<GetHeroQuery, String>(GetHeroQuery {
            hero_id: "hero-1".to_string(),
        })
        .expect("query should execute");
    assert_eq!(hero_id, "hero-1");

    let calls = Arc::new(Mutex::new(0));
    let mut event_bus = EventBus::new();
    event_bus.bind::<HeroKilledDragonEvent, _>(HeroKilledDragonHandler {
        calls: Arc::clone(&calls),
    });

    let mut aggregate = AggregateRoot::new();
    aggregate
        .apply(HeroKilledDragonEvent, None)
        .expect("event should be staged");
    aggregate
        .commit(&mut event_bus)
        .expect("event should publish on commit");

    assert_eq!(*calls.lock().expect("handler call count lock"), 1);
}
