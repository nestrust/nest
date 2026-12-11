use std::any::Any;

use super::{of_type, of_type_ref};

#[derive(Debug, PartialEq, Eq)]
struct HeroFoundItemEvent {
    hero_id: String,
}

#[derive(Debug, PartialEq, Eq)]
struct HeroKilledDragonEvent;

#[test]
fn filters_events_by_type_like_upstream_of_type_operator() {
    let events: Vec<Box<dyn Any + Send + Sync>> = vec![
        Box::new(HeroKilledDragonEvent),
        Box::new(HeroFoundItemEvent {
            hero_id: "hero-1".to_string(),
        }),
    ];

    let output: Vec<HeroFoundItemEvent> = of_type::<HeroFoundItemEvent, _>(events).collect();

    assert_eq!(
        output,
        vec![HeroFoundItemEvent {
            hero_id: "hero-1".to_string()
        }]
    );
}

#[test]
fn filters_event_references_by_type() {
    let found = HeroFoundItemEvent {
        hero_id: "hero-2".to_string(),
    };
    let killed = HeroKilledDragonEvent;
    let events: Vec<&dyn Any> = vec![&killed, &found];

    let output: Vec<&HeroFoundItemEvent> = of_type_ref::<HeroFoundItemEvent, _>(events).collect();

    assert_eq!(output, vec![&found]);
}
