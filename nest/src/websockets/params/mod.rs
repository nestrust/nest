//! Parameter extraction for WebSocket handlers.
//!
//! Source parity:
//! - `packages/websockets/factories/ws-params-factory.ts`

use std::collections::BTreeMap;

pub use crate::websockets::decorators::{ack, connected_socket, message_body};
pub use crate::websockets::enums::WsParamtype;
pub use crate::websockets::factories::WsParamsFactory;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WsParamValue {
    Null,
    Bool(bool),
    Number(i64),
    String(String),
    Object(BTreeMap<String, WsParamValue>),
    Function(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsParamMetadata {
    pub index: usize,
    pub data: Option<String>,
    pub pipes: Vec<String>,
}

impl WsParamMetadata {
    pub fn new(index: usize) -> Self {
        Self {
            index,
            data: None,
            pipes: Vec::new(),
        }
    }

    pub fn with_data(mut self, data: impl Into<String>) -> Self {
        self.data = Some(data.into());
        self
    }

    pub fn with_pipe(mut self, pipe: impl Into<String>) -> Self {
        self.pipes.push(pipe.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsParamDecoratorMetadata {
    pub param_type: WsParamtype,
    pub metadata: WsParamMetadata,
}

impl WsParamDecoratorMetadata {
    pub fn metadata_key(&self) -> String {
        format!("{}:{}", self.param_type.as_number(), self.metadata.index)
    }
}

impl WsParamValue {
    pub fn object(entries: impl IntoIterator<Item = (impl Into<String>, WsParamValue)>) -> Self {
        Self::Object(
            entries
                .into_iter()
                .map(|(key, value)| (key.into(), value))
                .collect(),
        )
    }

    pub fn function(name: impl Into<String>) -> Self {
        Self::Function(name.into())
    }

    pub(crate) fn get_property(&self, key: &str) -> Option<&Self> {
        match self {
            Self::Object(entries) => entries.get(key),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::enums::RouteParamtypes;

    fn sample_args() -> Vec<WsParamValue> {
        vec![
            WsParamValue::String("client-1".to_owned()),
            WsParamValue::object([("data", WsParamValue::Bool(true))]),
        ]
    }

    #[test]
    fn ws_paramtype_reuses_route_paramtype_numbers() {
        assert_eq!(
            WsParamtype::Socket.as_number(),
            RouteParamtypes::Request as i16
        );
        assert_eq!(
            WsParamtype::Payload.as_number(),
            RouteParamtypes::Body as i16
        );
        assert_eq!(WsParamtype::Ack.as_number(), RouteParamtypes::Ack as i16);
    }

    #[test]
    fn ws_params_factory_returns_message_payload() {
        let factory = WsParamsFactory::new();
        let args = sample_args();

        let payload = factory.exchange_key_for_value(WsParamtype::Payload, None, Some(&args));

        assert_eq!(payload, args.get(1));
    }

    #[test]
    fn ws_params_factory_extracts_payload_property() {
        let factory = WsParamsFactory::new();
        let args = sample_args();

        let payload =
            factory.exchange_key_for_value(WsParamtype::Payload, Some("data"), Some(&args));

        assert_eq!(payload, Some(&WsParamValue::Bool(true)));
    }

    #[test]
    fn ws_params_factory_returns_connected_socket() {
        let factory = WsParamsFactory::new();
        let args = sample_args();

        let socket = factory.exchange_key_for_value(WsParamtype::Socket, None, Some(&args));

        assert_eq!(socket, args.first());
    }

    #[test]
    fn ws_params_factory_returns_first_ack_callback() {
        let factory = WsParamsFactory::new();
        let args = vec![
            WsParamValue::String("client-1".to_owned()),
            WsParamValue::Null,
            WsParamValue::function("ack"),
        ];

        let ack = factory.exchange_key_for_value(WsParamtype::Ack, None, Some(&args));

        assert_eq!(ack, Some(&WsParamValue::function("ack")));
    }

    #[test]
    fn ws_params_factory_returns_none_for_unknown_or_missing_args() {
        let factory = WsParamsFactory::new();

        assert_eq!(factory.exchange_number_for_value(-1, None, Some(&[])), None);
        assert_eq!(
            factory.exchange_key_for_value(WsParamtype::Payload, None, None),
            None
        );
    }

    #[test]
    fn ack_decorator_metadata_matches_upstream_param_args_shape() {
        // Upstream: packages/websockets/test/decorators/ack.decorator.spec.ts
        let metadata = ack(0);

        assert_eq!(
            metadata.metadata_key(),
            format!("{}:0", WsParamtype::Ack.as_number())
        );
        assert_eq!(metadata.param_type, WsParamtype::Ack);
        assert_eq!(metadata.metadata.index, 0);
        assert_eq!(metadata.metadata.data, None);
        assert!(metadata.metadata.pipes.is_empty());
    }

    #[test]
    fn connected_socket_decorator_metadata_matches_upstream_param_args_shape() {
        // Upstream: packages/websockets/test/decorators/connected-socket.decorator.spec.ts
        let metadata = connected_socket(0);

        assert_eq!(
            metadata.metadata_key(),
            format!("{}:0", WsParamtype::Socket.as_number())
        );
        assert_eq!(metadata.param_type, WsParamtype::Socket);
        assert_eq!(metadata.metadata.index, 0);
        assert_eq!(metadata.metadata.data, None);
        assert!(metadata.metadata.pipes.is_empty());
    }

    #[test]
    fn message_body_decorator_metadata_records_payload_pipes() {
        // Upstream: packages/websockets/test/decorators/message-body.decorator.spec.ts
        let metadata = message_body(0, None::<String>, ["ValidationPipe"]);

        assert_eq!(
            metadata.metadata_key(),
            format!("{}:0", WsParamtype::Payload.as_number())
        );
        assert_eq!(metadata.param_type, WsParamtype::Payload);
        assert_eq!(metadata.metadata.index, 0);
        assert_eq!(metadata.metadata.data, None);
        assert_eq!(metadata.metadata.pipes, vec!["ValidationPipe".to_owned()]);
    }
}
