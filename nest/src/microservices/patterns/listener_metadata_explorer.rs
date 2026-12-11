//! Port of upstream `packages/microservices/listener-metadata-explorer.ts`.

use std::collections::BTreeMap;

use crate::microservices::enums::{PatternHandler, Transport};
use crate::microservices::options::ClientOptions;
use crate::microservices::patterns::MicroservicePattern;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientProperties {
    pub property: String,
    pub metadata: ClientOptions,
}

impl ClientProperties {
    pub fn new(property: impl Into<String>, metadata: ClientOptions) -> Self {
        Self {
            property: property.into(),
            metadata,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventOrMessageListenerDefinition {
    pub patterns: Vec<MicroservicePattern>,
    pub method_key: String,
    pub is_event_handler: bool,
    pub transport: Option<Transport>,
    pub extras: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageRequestProperties {
    pub request_pattern: MicroservicePattern,
    pub reply_pattern: MicroservicePattern,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListenerMethodMetadata {
    pub method_key: String,
    pub patterns: Vec<MicroservicePattern>,
    pub handler_type: Option<PatternHandler>,
    pub transport: Option<Transport>,
    pub extras: BTreeMap<String, String>,
}

impl ListenerMethodMetadata {
    pub fn message(method_key: impl Into<String>, patterns: Vec<MicroservicePattern>) -> Self {
        Self::new(method_key, patterns, PatternHandler::Message)
    }

    pub fn event(method_key: impl Into<String>, patterns: Vec<MicroservicePattern>) -> Self {
        Self::new(method_key, patterns, PatternHandler::Event)
    }

    pub fn new(
        method_key: impl Into<String>,
        patterns: Vec<MicroservicePattern>,
        handler_type: PatternHandler,
    ) -> Self {
        Self {
            method_key: method_key.into(),
            patterns,
            handler_type: Some(handler_type),
            transport: None,
            extras: BTreeMap::new(),
        }
    }

    pub fn undecorated(method_key: impl Into<String>) -> Self {
        Self {
            method_key: method_key.into(),
            patterns: Vec::new(),
            handler_type: None,
            transport: None,
            extras: BTreeMap::new(),
        }
    }

    pub fn with_transport(mut self, transport: Transport) -> Self {
        self.transport = Some(transport);
        self
    }

    pub fn with_extra(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.extras.insert(key.into(), value.into());
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListenerControllerMetadata {
    pub methods: Vec<ListenerMethodMetadata>,
    pub clients: Vec<ClientProperties>,
}

impl ListenerControllerMetadata {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_method(mut self, method: ListenerMethodMetadata) -> Self {
        self.methods.push(method);
        self
    }

    pub fn with_client(mut self, client: ClientProperties) -> Self {
        self.clients.push(client);
        self
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ListenerMetadataExplorer;

impl ListenerMetadataExplorer {
    pub fn explore(
        &self,
        controller: &ListenerControllerMetadata,
    ) -> Vec<EventOrMessageListenerDefinition> {
        controller
            .methods
            .iter()
            .filter_map(|method| self.explore_method_metadata(method))
            .collect()
    }

    pub fn explore_method_metadata(
        &self,
        method: &ListenerMethodMetadata,
    ) -> Option<EventOrMessageListenerDefinition> {
        let handler_type = method.handler_type?;

        Some(EventOrMessageListenerDefinition {
            patterns: method.patterns.clone(),
            method_key: method.method_key.clone(),
            is_event_handler: handler_type == PatternHandler::Event,
            transport: method.transport,
            extras: method.extras.clone(),
        })
    }

    pub fn scan_for_client_hooks<'a>(
        &self,
        controller: &'a ListenerControllerMetadata,
    ) -> impl Iterator<Item = ClientProperties> + 'a {
        controller.clients.iter().cloned()
    }
}
