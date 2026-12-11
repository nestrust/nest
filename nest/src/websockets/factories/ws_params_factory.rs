//! Source: nestjs-upstream/packages/websockets/factories/ws-params-factory.ts.

use crate::websockets::params::{WsParamValue, WsParamtype};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WsParamsFactory;

impl WsParamsFactory {
    pub fn new() -> Self {
        Self
    }

    pub fn exchange_key_for_value<'a>(
        &self,
        param_type: WsParamtype,
        data: Option<&str>,
        args: Option<&'a [WsParamValue]>,
    ) -> Option<&'a WsParamValue> {
        let args = args?;

        match param_type {
            WsParamtype::Socket => args.first(),
            WsParamtype::Payload => {
                let payload = args.get(1)?;
                match data.filter(|key| !key.is_empty()) {
                    Some(key) => payload.get_property(key),
                    None => Some(payload),
                }
            }
            WsParamtype::Ack => args
                .iter()
                .find(|arg| matches!(arg, WsParamValue::Function(_))),
            WsParamtype::Unknown(_) => None,
        }
    }

    pub fn exchange_number_for_value<'a>(
        &self,
        param_type: i16,
        data: Option<&str>,
        args: Option<&'a [WsParamValue]>,
    ) -> Option<&'a WsParamValue> {
        self.exchange_key_for_value(WsParamtype::from_number(param_type), data, args)
    }
}
