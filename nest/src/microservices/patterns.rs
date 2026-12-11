//! Pattern metadata for upstream `pattern.interface.ts` and decorators.

pub mod listener_metadata_explorer;

pub use listener_metadata_explorer::{
    ClientProperties, EventOrMessageListenerDefinition, ListenerControllerMetadata,
    ListenerMetadataExplorer, ListenerMethodMetadata, MessageRequestProperties,
};

use std::collections::BTreeMap;

use super::enums::{PatternHandler, Transport};

pub const DEFAULT_MAX_PATTERN_DEPTH: usize = 5;
pub const DEFAULT_MAX_PATTERN_KEYS: usize = 20;
const MAX_DEPTH_REACHED: &str = "[MAX_DEPTH_REACHED]";
const TOO_MANY_KEYS: &str = "[TOO_MANY_KEYS]";

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MicroservicePattern {
    String(String),
    Number(i64),
    Object(BTreeMap<String, MicroservicePattern>),
}

impl MicroservicePattern {
    pub fn as_route_key(&self) -> String {
        transform_pattern_to_route(self)
    }
}

/// Port of upstream `utils/transform-pattern.utils.ts`.
pub fn transform_pattern_to_route(pattern: &MicroservicePattern) -> String {
    transform_pattern_to_route_with_limits(
        pattern,
        DEFAULT_MAX_PATTERN_DEPTH,
        DEFAULT_MAX_PATTERN_KEYS,
    )
}

pub fn transform_pattern_to_route_with_limits(
    pattern: &MicroservicePattern,
    max_depth: usize,
    max_keys: usize,
) -> String {
    transform_pattern_to_route_at_depth(pattern, 0, max_depth, max_keys)
}

fn transform_pattern_to_route_at_depth(
    pattern: &MicroservicePattern,
    depth: usize,
    max_depth: usize,
    max_keys: usize,
) -> String {
    match pattern {
        MicroservicePattern::String(value) => value.clone(),
        MicroservicePattern::Number(value) => value.to_string(),
        MicroservicePattern::Object(values) => {
            if depth > max_depth {
                return MAX_DEPTH_REACHED.to_owned();
            }

            if values.len() > max_keys {
                return TOO_MANY_KEYS.to_owned();
            }

            let parts = values
                .iter()
                .map(|(key, value)| {
                    let value_route =
                        transform_pattern_to_route_at_depth(value, depth + 1, max_depth, max_keys);
                    match value {
                        MicroservicePattern::String(_) => {
                            format!(
                                "\"{}\":\"{}\"",
                                escape_pattern_part(key),
                                escape_pattern_part(&value_route)
                            )
                        }
                        _ => format!("\"{}\":{}", escape_pattern_part(key), value_route),
                    }
                })
                .collect::<Vec<_>>()
                .join(",");

            format!("{{{parts}}}")
        }
    }
}

fn escape_pattern_part(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

impl From<&str> for MicroservicePattern {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for MicroservicePattern {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<i64> for MicroservicePattern {
    fn from(value: i64) -> Self {
        Self::Number(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternMetadata {
    pub pattern: MicroservicePattern,
    pub handler_type: PatternHandler,
    pub transport: Option<Transport>,
    pub extras: BTreeMap<String, String>,
}

impl PatternMetadata {
    pub fn message(pattern: impl Into<MicroservicePattern>) -> Self {
        Self::new(pattern, PatternHandler::Message)
    }

    pub fn event(pattern: impl Into<MicroservicePattern>) -> Self {
        Self::new(pattern, PatternHandler::Event)
    }

    pub fn new(pattern: impl Into<MicroservicePattern>, handler_type: PatternHandler) -> Self {
        Self {
            pattern: pattern.into(),
            handler_type,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::microservices::options::ClientOptions;

    #[test]
    fn metadata_preserves_pattern_handler_transport_and_extras() {
        let metadata = PatternMetadata::message("hero.kill")
            .with_transport(Transport::Tcp)
            .with_extra("queue", "heroes");

        assert_eq!(metadata.pattern.as_route_key(), "hero.kill");
        assert_eq!(metadata.handler_type, PatternHandler::Message);
        assert_eq!(metadata.transport, Some(Transport::Tcp));
        assert_eq!(metadata.extras.get("queue"), Some(&"heroes".to_owned()));
    }

    #[test]
    fn listener_metadata_explorer_skips_methods_without_handler_metadata() {
        let explorer = ListenerMetadataExplorer;
        let method = ListenerMethodMetadata::undecorated("noPattern");

        assert_eq!(explorer.explore_method_metadata(&method), None);
    }

    #[test]
    fn listener_metadata_explorer_returns_message_patterns() {
        let explorer = ListenerMetadataExplorer;
        let method = ListenerMethodMetadata::message(
            "testMultipleMessage",
            vec![
                MicroservicePattern::from("testMultipleMsg1"),
                MicroservicePattern::from("testMultipleMsg2"),
            ],
        )
        .with_transport(Transport::Redis)
        .with_extra("queue", "heroes");

        let metadata = explorer.explore_method_metadata(&method).unwrap();

        assert_eq!(metadata.method_key, "testMultipleMessage");
        assert!(!metadata.is_event_handler);
        assert_eq!(
            metadata.patterns,
            vec![
                MicroservicePattern::from("testMultipleMsg1"),
                MicroservicePattern::from("testMultipleMsg2"),
            ]
        );
        assert_eq!(metadata.transport, Some(Transport::Redis));
        assert_eq!(metadata.extras.get("queue"), Some(&"heroes".to_owned()));
    }

    #[test]
    fn listener_metadata_explorer_returns_event_patterns_and_client_hooks() {
        let explorer = ListenerMetadataExplorer;
        let controller = ListenerControllerMetadata::new()
            .with_method(ListenerMethodMetadata::undecorated("noPattern"))
            .with_method(ListenerMethodMetadata::event(
                "testMultipleEvent",
                vec![
                    MicroservicePattern::from("testMultipleEvt1"),
                    MicroservicePattern::from("testMultipleEvt2"),
                ],
            ))
            .with_client(ClientProperties::new("client", ClientOptions::default()))
            .with_client(ClientProperties::new(
                "redisClient",
                ClientOptions::Redis(crate::microservices::options::RedisOptions::default()),
            ));

        let listeners = explorer.explore(&controller);
        let hooks = explorer
            .scan_for_client_hooks(&controller)
            .collect::<Vec<_>>();

        assert_eq!(listeners.len(), 1);
        assert!(listeners[0].is_event_handler);
        assert_eq!(listeners[0].method_key, "testMultipleEvent");
        assert_eq!(listeners[0].patterns.len(), 2);
        assert_eq!(hooks.len(), 2);
        assert_eq!(hooks[0].property, "client");
        assert_eq!(hooks[1].property, "redisClient");
    }

    #[test]
    fn transform_pattern_to_route_returns_string_and_number_patterns() {
        assert_eq!(
            transform_pattern_to_route(&MicroservicePattern::from("pattern1")),
            "pattern1"
        );
        assert_eq!(
            transform_pattern_to_route(&MicroservicePattern::from(12345)),
            "12345"
        );
    }

    #[test]
    fn transform_pattern_to_route_sorts_object_keys_and_quotes_strings() {
        let pattern = MicroservicePattern::Object(BTreeMap::from([
            ("service".to_owned(), MicroservicePattern::from("one")),
            ("use".to_owned(), MicroservicePattern::from("getHello")),
            ("controller".to_owned(), MicroservicePattern::from("app")),
            ("id".to_owned(), MicroservicePattern::from(150)),
        ]));

        assert_eq!(
            transform_pattern_to_route(&pattern),
            "{\"controller\":\"app\",\"id\":150,\"service\":\"one\",\"use\":\"getHello\"}"
        );
        assert_eq!(pattern.as_route_key(), transform_pattern_to_route(&pattern));
    }

    #[test]
    fn transform_pattern_to_route_handles_nested_objects() {
        let pattern = MicroservicePattern::Object(BTreeMap::from([
            (
                "use".to_owned(),
                MicroservicePattern::Object(BTreeMap::from([
                    ("p1".to_owned(), MicroservicePattern::from("path1")),
                    (
                        "p2".to_owned(),
                        MicroservicePattern::Object(BTreeMap::from([(
                            "pp1".to_owned(),
                            MicroservicePattern::from("ppath1"),
                        )])),
                    ),
                ])),
            ),
            (
                "controller".to_owned(),
                MicroservicePattern::Object(BTreeMap::from([(
                    "p1".to_owned(),
                    MicroservicePattern::Object(BTreeMap::from([
                        ("pp1".to_owned(), MicroservicePattern::from("ppath1")),
                        ("id".to_owned(), MicroservicePattern::from(180)),
                    ])),
                )])),
            ),
        ]));

        assert_eq!(
            transform_pattern_to_route(&pattern),
            "{\"controller\":{\"p1\":{\"id\":180,\"pp1\":\"ppath1\"}},\"use\":{\"p1\":\"path1\",\"p2\":{\"pp1\":\"ppath1\"}}}"
        );
    }

    #[test]
    fn transform_pattern_to_route_escapes_keys_and_string_values() {
        let pattern = MicroservicePattern::Object(BTreeMap::from([(
            "quote\"key".to_owned(),
            MicroservicePattern::from("path\\with\"quote"),
        )]));

        assert_eq!(
            transform_pattern_to_route(&pattern),
            "{\"quote\\\"key\":\"path\\\\with\\\"quote\"}"
        );
    }

    #[test]
    fn transform_pattern_to_route_applies_depth_and_key_limits() {
        let deep = MicroservicePattern::Object(BTreeMap::from([(
            "a".to_owned(),
            MicroservicePattern::Object(BTreeMap::from([(
                "b".to_owned(),
                MicroservicePattern::Object(BTreeMap::from([(
                    "c".to_owned(),
                    MicroservicePattern::Object(BTreeMap::from([(
                        "d".to_owned(),
                        MicroservicePattern::Object(BTreeMap::from([(
                            "e".to_owned(),
                            MicroservicePattern::Object(BTreeMap::from([(
                                "f".to_owned(),
                                MicroservicePattern::Object(BTreeMap::from([(
                                    "g".to_owned(),
                                    MicroservicePattern::from("too deep"),
                                )])),
                            )])),
                        )])),
                    )])),
                )])),
            )])),
        )]));
        let too_many = MicroservicePattern::Object(
            (0..25)
                .map(|index| {
                    (
                        format!("key{index}"),
                        MicroservicePattern::from(format!("value{index}")),
                    )
                })
                .collect(),
        );

        assert_eq!(
            transform_pattern_to_route(&deep),
            "{\"a\":{\"b\":{\"c\":{\"d\":{\"e\":{\"f\":[MAX_DEPTH_REACHED]}}}}}}"
        );
        assert_eq!(transform_pattern_to_route(&too_many), "[TOO_MANY_KEYS]");
    }
}
