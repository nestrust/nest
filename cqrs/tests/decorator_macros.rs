struct KillDragonCommand;
struct HeroQuery;
struct HeroKilledDragonEvent;

#[cqrs::CommandHandler(KillDragonCommand)]
struct KillDragonHandler;

#[cqrs::QueryHandler(HeroQuery)]
struct HeroQueryHandler;

#[cqrs::EventsHandler(HeroKilledDragonEvent)]
struct HeroEventsHandler;

#[cqrs::Sagas]
impl HeroSagas {
    #[Saga]
    fn dragon_killed() {}
}

struct HeroSagas;

#[test]
fn cqrs_macros_generate_handler_metadata() {
    assert!(
        KillDragonHandler::command_handler_metadata()
            .command_id
            .ends_with("KillDragonCommand")
    );
    assert!(
        HeroQueryHandler::query_handler_metadata()
            .query_id
            .ends_with("HeroQuery")
    );
    assert_eq!(
        HeroEventsHandler::events_handler_metadata().event_ids.len(),
        1
    );
    assert_eq!(HeroSagas::saga_metadata()[0].1.method_name, "dragon_killed");
}
