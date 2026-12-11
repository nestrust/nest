//! Listener binding helpers for upstream `listeners-controller.ts`.

use crate::microservices::patterns::{
    EventOrMessageListenerDefinition, ListenerControllerMetadata, ListenerMetadataExplorer,
    MicroservicePattern,
};
use crate::microservices::server::{BoxedMessageHandler, RoutingServer};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListenersController {
    explorer: ListenerMetadataExplorer,
}

impl ListenersController {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn explore(
        &self,
        controller: &ListenerControllerMetadata,
    ) -> Vec<EventOrMessageListenerDefinition> {
        self.explorer.explore(controller)
    }

    pub fn register_handler(
        &self,
        server: &mut RoutingServer,
        pattern: MicroservicePattern,
        handler: BoxedMessageHandler,
        metadata: &EventOrMessageListenerDefinition,
    ) {
        server.add_handler_with_options(
            pattern,
            handler,
            metadata.is_event_handler,
            metadata.extras.clone(),
        );
    }
}
