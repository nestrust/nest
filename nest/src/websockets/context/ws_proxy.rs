//! Source: nestjs-upstream/packages/websockets/context/ws-proxy.ts.

use crate::websockets::errors::WsException;
use crate::websockets::exceptions::{ErrorPayload, WsArgumentsHost, WsExceptionsHandler};
use crate::websockets::params::WsParamValue;
pub enum WsProxyResult<T> {
    Value(T),
    Observable(Vec<Result<T, WsException>>),
    Empty,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WsProxy;

impl WsProxy {
    pub fn new() -> Self {
        Self
    }

    pub fn create<'a, F, T>(
        &'a self,
        target_callback: F,
        exceptions_handler: &'a WsExceptionsHandler,
        target_pattern: Option<String>,
    ) -> impl Fn(Vec<WsParamValue>) -> WsProxyResult<T> + 'a
    where
        F: Fn(Vec<WsParamValue>) -> Result<WsProxyResult<T>, WsException> + 'a,
    {
        move |mut args| {
            args.push(WsParamValue::String(
                target_pattern
                    .clone()
                    .unwrap_or_else(|| "unknown".to_owned()),
            ));

            match target_callback(args.clone()) {
                Ok(WsProxyResult::Observable(items)) => {
                    let values = items
                        .into_iter()
                        .filter_map(|item| match item {
                            Ok(value) => Some(Ok(value)),
                            Err(error) => {
                                self.handle_error(exceptions_handler, &args, error);
                                None
                            }
                        })
                        .collect();
                    WsProxyResult::Observable(values)
                }
                Ok(result) => result,
                Err(error) => {
                    self.handle_error(exceptions_handler, &args, error);
                    WsProxyResult::Empty
                }
            }
        }
    }

    pub fn handle_error(
        &self,
        exceptions_handler: &WsExceptionsHandler,
        args: &[WsParamValue],
        error: WsException,
    ) -> Option<ErrorPayload> {
        let pattern = args
            .last()
            .and_then(|value| match value {
                WsParamValue::String(value) => Some(value.as_str()),
                _ => None,
            })
            .unwrap_or("unknown");
        let data = args.get(1).map(ws_value_to_cause_string);
        let host = WsArgumentsHost::new(pattern, data.as_deref());
        exceptions_handler.handle(error, &host)
    }
}

fn ws_value_to_cause_string(value: &WsParamValue) -> String {
    match value {
        WsParamValue::Null => "null".to_owned(),
        WsParamValue::Bool(value) => value.to_string(),
        WsParamValue::Number(value) => value.to_string(),
        WsParamValue::String(value) | WsParamValue::Function(value) => value.clone(),
        WsParamValue::Object(_) => "[object Object]".to_owned(),
    }
}
