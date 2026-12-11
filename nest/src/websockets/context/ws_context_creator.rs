//! Source: nestjs-upstream/packages/websockets/context/ws-context-creator.ts.

use crate::common::interfaces::{ArgumentsHost, ContextType, ExecutionContext};
use crate::websockets::context::ws_metadata_constants::CallbackMetadata;
use crate::websockets::errors::WsException;
use crate::websockets::metadata::HandlerId;
use crate::websockets::params::{WsParamValue, WsParamtype};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsContext {
    pub gateway: String,
    pub handler: HandlerId,
    pub pattern: String,
    pub args_len: usize,
}

impl WsContext {
    pub fn new(
        gateway: impl Into<String>,
        handler: HandlerId,
        pattern: impl Into<String>,
        args_len: usize,
    ) -> Self {
        Self {
            gateway: gateway.into(),
            handler,
            pattern: pattern.into(),
            args_len,
        }
    }
}

impl ArgumentsHost for WsContext {
    fn get_type(&self) -> ContextType {
        ContextType::Ws
    }

    fn len(&self) -> usize {
        self.args_len
    }
}

impl ExecutionContext for WsContext {
    fn get_class(&self) -> Option<&str> {
        Some(&self.gateway)
    }

    fn get_handler(&self) -> Option<&str> {
        Some(self.handler.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsHandlerContext {
    pub context: WsContext,
    pub module_key: String,
    pub method_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsGuard {
    pub name: String,
    pub can_activate: bool,
}

impl WsGuard {
    pub fn new(name: impl Into<String>, can_activate: bool) -> Self {
        Self {
            name: name.into(),
            can_activate,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsParamProperties {
    pub index: usize,
    pub param_type: WsParamtype,
    pub data: Option<String>,
    pub pipes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipeTransformPlan {
    pub value: WsParamValue,
    pub metatype: Option<String>,
    pub param_type: WsParamtype,
    pub data: Option<String>,
    pub transforms: Vec<String>,
}

pub type WsGuardsFn = Box<dyn Fn(&[WsParamValue]) -> Result<(), WsException>>;
pub type WsPipesFn = Box<dyn Fn(&mut Vec<Option<WsParamValue>>, &[WsParamValue])>;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WsContextCreator;

impl WsContextCreator {
    pub fn new() -> Self {
        Self
    }

    pub fn create(
        &self,
        gateway: impl Into<String>,
        handler: HandlerId,
        pattern: impl Into<String>,
        module_key: impl Into<String>,
        method_name: impl Into<String>,
        args_len: usize,
    ) -> WsHandlerContext {
        WsHandlerContext {
            context: WsContext::new(gateway, handler, pattern, args_len),
            module_key: module_key.into(),
            method_name: method_name.into(),
        }
    }

    pub fn create_guards_fn(&self, guards: Vec<WsGuard>) -> Option<WsGuardsFn> {
        if guards.is_empty() {
            return None;
        }

        Some(Box::new(move |_| {
            if guards.iter().all(|guard| guard.can_activate) {
                Ok(())
            } else {
                Err(WsException::new("Forbidden resource"))
            }
        }))
    }

    pub fn exchange_keys_for_values(
        &self,
        keys: &[String],
        metadata: &[(String, CallbackMetadata)],
    ) -> Vec<WsParamProperties> {
        keys.iter()
            .filter_map(|key| {
                let callback_metadata = metadata
                    .iter()
                    .find(|(metadata_key, _)| metadata_key == key)
                    .map(|(_, metadata)| metadata)?;
                let param_type = key
                    .split_once(':')
                    .and_then(|(param_type, _)| param_type.parse::<i16>().ok())
                    .map(WsParamtype::from_number)
                    .unwrap_or(WsParamtype::Unknown(-1));

                Some(WsParamProperties {
                    index: callback_metadata.index,
                    param_type,
                    data: callback_metadata.data.clone(),
                    pipes: callback_metadata.pipes.clone(),
                })
            })
            .collect()
    }

    pub fn get_param_value(
        &self,
        value: WsParamValue,
        param: &WsParamProperties,
        transforms: Vec<String>,
    ) -> PipeTransformPlan {
        PipeTransformPlan {
            value,
            metatype: None,
            param_type: param.param_type,
            data: param.data.clone(),
            transforms,
        }
    }

    pub fn create_pipes_fn(&self, params_options: Vec<WsParamProperties>) -> Option<WsPipesFn> {
        if params_options.is_empty() {
            return None;
        }

        Some(Box::new(move |target_args, source_args| {
            for option in &params_options {
                if target_args.len() <= option.index {
                    target_args.resize(option.index + 1, None);
                }
                target_args[option.index] = source_args.get(option.index).cloned();
            }
        }))
    }
}
