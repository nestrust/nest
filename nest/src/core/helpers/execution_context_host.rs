//! Source: nestjs-upstream/packages/core/helpers/execution-context-host.ts.

use crate::core::metadata::{HandlerId, RouteParamMetadata};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ContextType {
    #[default]
    Http,
    Rpc,
    Ws,
    Custom,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExecutionContextHost {
    handler: Option<String>,
    class_name: Option<String>,
    context_type: ContextType,
    args: Vec<String>,
    route_params: Vec<RouteParamValue>,
}

impl ExecutionContextHost {
    pub fn new(args: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            args: args.into_iter().map(Into::into).collect(),
            ..Self::default()
        }
    }

    pub fn handler(&self) -> Option<&str> {
        self.handler.as_deref()
    }

    pub fn set_handler(&mut self, handler: impl Into<String>) {
        self.handler = Some(handler.into());
    }

    pub fn set_handler_id(&mut self, handler: &HandlerId) {
        self.handler = Some(handler.as_str().to_owned());
    }

    pub fn class_name(&self) -> Option<&str> {
        self.class_name.as_deref()
    }

    pub fn set_class_name(&mut self, class_name: impl Into<String>) {
        self.class_name = Some(class_name.into());
    }

    pub fn context_type(&self) -> ContextType {
        self.context_type
    }

    pub fn set_context_type(&mut self, context_type: ContextType) {
        self.context_type = context_type;
    }

    pub fn args(&self) -> &[String] {
        &self.args
    }

    pub fn get_arg(&self, index: usize) -> Option<&str> {
        self.args.get(index).map(String::as_str)
    }

    pub fn route_params(&self) -> &[RouteParamValue] {
        &self.route_params
    }

    pub fn add_route_param(&mut self, value: RouteParamValue) {
        self.route_params.push(value);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteParamValue {
    pub metadata: RouteParamMetadata,
    pub value: String,
}

impl RouteParamValue {
    pub fn new(metadata: RouteParamMetadata, value: impl Into<String>) -> Self {
        Self {
            metadata,
            value: value.into(),
        }
    }
}
