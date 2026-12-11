use std::any::TypeId;
use std::collections::HashMap;

use crate::interfaces::Event;

pub trait EventIdProvider {
    fn get_event_id<EventBase: Event>(&self) -> Option<&str>;
}

#[derive(Debug, Default)]
pub struct DefaultEventIdProvider {
    event_ids: HashMap<TypeId, String>,
}

impl DefaultEventIdProvider {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_event_id<EventBase: Event>(mut self, id: impl Into<String>) -> Self {
        self.register::<EventBase>(id);
        self
    }

    pub fn register<EventBase: Event>(&mut self, id: impl Into<String>) {
        self.event_ids.insert(TypeId::of::<EventBase>(), id.into());
    }
}

impl EventIdProvider for DefaultEventIdProvider {
    fn get_event_id<EventBase: Event>(&self) -> Option<&str> {
        self.event_ids
            .get(&TypeId::of::<EventBase>())
            .map(String::as_str)
    }
}

pub fn default_event_id_provider() -> DefaultEventIdProvider {
    DefaultEventIdProvider::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct HeroKilledDragonEvent;

    struct HeroLeveledUpEvent;

    #[test]
    fn default_provider_returns_none_for_unregistered_event() {
        let provider = default_event_id_provider();

        assert_eq!(provider.get_event_id::<HeroKilledDragonEvent>(), None);
    }

    #[test]
    fn provider_returns_registered_event_id() {
        let provider =
            DefaultEventIdProvider::new().with_event_id::<HeroKilledDragonEvent>("hero.killed");

        assert_eq!(
            provider.get_event_id::<HeroKilledDragonEvent>(),
            Some("hero.killed")
        );
        assert_eq!(provider.get_event_id::<HeroLeveledUpEvent>(), None);
    }
}
