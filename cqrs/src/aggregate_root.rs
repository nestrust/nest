use crate::AsyncContext;
use crate::event_bus::EventBus;
use crate::exceptions::CqrsError;
use crate::interfaces::Event;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ApplyOptions {
    pub from_history: bool,
    pub skip_handler: bool,
}

#[derive(Debug, Default)]
pub struct AggregateRoot<E: Event> {
    auto_commit: bool,
    uncommitted_events: Vec<E>,
}

impl<E: Event> AggregateRoot<E> {
    pub fn new() -> Self {
        Self {
            auto_commit: false,
            uncommitted_events: Vec::new(),
        }
    }

    pub fn auto_commit(&self) -> bool {
        self.auto_commit
    }

    pub fn set_auto_commit(&mut self, auto_commit: bool) {
        self.auto_commit = auto_commit;
    }

    pub fn apply(&mut self, event: E, event_bus: Option<&mut EventBus>) -> Result<(), CqrsError> {
        self.apply_with_options(event, ApplyOptions::default(), event_bus)
    }

    pub fn apply_from_history(&mut self, event: E) -> Result<(), CqrsError> {
        self.apply_with_options(
            event,
            ApplyOptions {
                from_history: true,
                skip_handler: false,
            },
            None,
        )
    }

    pub fn apply_with_options(
        &mut self,
        event: E,
        options: ApplyOptions,
        event_bus: Option<&mut EventBus>,
    ) -> Result<(), CqrsError> {
        if options.from_history {
            return Ok(());
        }

        if self.auto_commit {
            if let Some(event_bus) = event_bus {
                return event_bus.publish(event);
            }
        }

        self.uncommitted_events.push(event);
        Ok(())
    }

    pub fn load_from_history(
        &mut self,
        history: impl IntoIterator<Item = E>,
    ) -> Result<(), CqrsError> {
        for event in history {
            self.apply_from_history(event)?;
        }
        Ok(())
    }

    pub fn commit(&mut self, event_bus: &mut EventBus) -> Result<(), CqrsError> {
        let events = self.uncommitted_events.drain(..);
        event_bus.publish_all(events)
    }

    pub fn commit_with_context(
        &mut self,
        event_bus: &mut EventBus,
        async_context: &AsyncContext,
    ) -> Result<(), CqrsError> {
        let events = self.uncommitted_events.drain(..);
        event_bus.publish_all_with_context(events, async_context)
    }

    pub fn uncommit(&mut self) {
        self.uncommitted_events.clear();
    }

    pub fn get_uncommitted_events(&self) -> &[E] {
        &self.uncommitted_events
    }
}
