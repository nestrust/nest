pub mod aggregate_root_interface;
pub mod commands;
pub mod cqrs_module_options_interface;
pub mod events;
pub mod exceptions;
pub mod providers_introspection_result_interface;
pub mod queries;
pub mod saga_type;

pub use aggregate_root_interface::{AggregateApplyOptions, IAggregateRoot};
pub use commands::{
    Command, CommandHandler, CommandMetadata, FallibleCommandHandler, ICommandBus,
    ICommandPublisher,
};
pub use cqrs_module_options_interface::{
    CommandPublisher, CqrsModuleAsyncOptions, CqrsModuleOptions, CqrsModuleOptionsFactory,
    EventIdProvider as CqrsModuleEventIdProvider, EventPublisher, QueryPublisher,
    UnhandledExceptionPublisher,
};
pub use events::{
    Event, EventHandler, EventIdProvider, FallibleEventHandler, IEventBus, IEventPublisher,
    IMessageSource,
};
pub use exceptions::{IUnhandledExceptionPublisher, UnhandledExceptionInfo};
pub use providers_introspection_result_interface::{
    ProviderIntrospectionEntry, ProvidersIntrospectionResult,
};
pub use queries::{
    IQueryBus, IQueryPublisher, IQueryResult, Query, QueryHandler, QueryMetadata, QueryResult,
};
pub use saga_type::{IFallibleSaga, ISaga, Saga};

#[cfg(test)]
mod tests {
    use std::any::{Any, TypeId};

    use super::*;

    struct TestCommand;
    struct TestEvent;

    #[test]
    fn provider_entry_captures_type_identity() {
        let entry = ProviderIntrospectionEntry::of::<TestCommand>();

        assert_eq!(entry.type_id, TypeId::of::<TestCommand>());
        assert!(entry.type_name.ends_with("TestCommand"));
    }

    #[test]
    fn event_publisher_default_publish_all_calls_publish_for_each_event() {
        #[derive(Default)]
        struct Publisher {
            count: usize,
        }

        impl IEventPublisher<TestEvent> for Publisher {
            type Output = usize;

            fn publish(
                &mut self,
                _event: TestEvent,
                _dispatcher_context: Option<&dyn Any>,
                _async_context: Option<&dyn Any>,
            ) -> Self::Output {
                self.count += 1;
                self.count
            }
        }

        let mut publisher = Publisher::default();
        let outputs = publisher.publish_all([TestEvent, TestEvent], None, None);

        assert_eq!(outputs, vec![1, 2]);
        assert_eq!(publisher.count, 2);
    }
}
