//! RPC context, filters, and params factory for upstream `context` and `factories`.

use std::any::{Any, TypeId};
use std::collections::BTreeMap;
use std::fmt;

use super::enums::RpcParamtype;
#[cfg(test)]
use super::utils::{
    RpcParamArgsMetadata, RpcParamDecoratorInput, RpcParamMetadata,
    create_pipes_rpc_param_decorator_metadata, create_rpc_param_decorator_metadata,
    default_callback_metadata, default_grpc_callback_metadata,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RpcParamValue {
    Null,
    Bool(bool),
    Number(i64),
    String(String),
    Object(BTreeMap<String, RpcParamValue>),
}

impl RpcParamValue {
    pub fn object(entries: impl IntoIterator<Item = (impl Into<String>, RpcParamValue)>) -> Self {
        Self::Object(
            entries
                .into_iter()
                .map(|(key, value)| (key.into(), value))
                .collect(),
        )
    }

    pub fn get(&self, key: &str) -> Option<&Self> {
        match self {
            Self::Object(values) => values.get(key),
            _ => None,
        }
    }
}

impl From<&str> for RpcParamValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for RpcParamValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<i64> for RpcParamValue {
    fn from(value: i64) -> Self {
        Self::Number(value)
    }
}

impl From<bool> for RpcParamValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcContext<T = String> {
    pub args: Vec<T>,
    pub context_type: &'static str,
}

impl<T> RpcContext<T> {
    pub fn new(args: Vec<T>) -> Self {
        Self {
            args,
            context_type: "rpc",
        }
    }

    pub fn len(&self) -> usize {
        self.args.len()
    }

    pub fn is_empty(&self) -> bool {
        self.args.is_empty()
    }

    pub fn payload(&self) -> Option<&T> {
        self.args.first()
    }

    pub fn transport_context(&self) -> Option<&T> {
        self.args.get(1)
    }

    pub fn grpc_call(&self) -> Option<&T> {
        self.args.get(2)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcException {
    error: RpcExceptionPayload,
    pub message: String,
}

impl RpcException {
    pub fn new(error: impl Into<RpcExceptionPayload>) -> Self {
        let error = error.into();
        let message = match &error {
            RpcExceptionPayload::String(message) => message.clone(),
            RpcExceptionPayload::Object(values) => values
                .get("message")
                .cloned()
                .unwrap_or_else(|| "Rpc Exception".to_owned()),
        };

        Self { error, message }
    }

    pub fn get_error(&self) -> &RpcExceptionPayload {
        &self.error
    }
}

impl fmt::Display for RpcException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for RpcException {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RpcExceptionPayload {
    String(String),
    Object(BTreeMap<String, String>),
}

impl From<&str> for RpcExceptionPayload {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for RpcExceptionPayload {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<BTreeMap<String, String>> for RpcExceptionPayload {
    fn from(value: BTreeMap<String, String>) -> Self {
        Self::Object(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RpcError {
    Rpc(RpcException),
    Unknown(String),
    Custom {
        type_id: TypeId,
        type_name: &'static str,
        message: String,
    },
}

impl RpcError {
    pub fn rpc(error: impl Into<RpcExceptionPayload>) -> Self {
        Self::Rpc(RpcException::new(error))
    }

    pub fn unknown(message: impl Into<String>) -> Self {
        Self::Unknown(message.into())
    }

    pub fn custom<T: Any>(message: impl Into<String>) -> Self {
        Self::Custom {
            type_id: TypeId::of::<T>(),
            type_name: std::any::type_name::<T>(),
            message: message.into(),
        }
    }

    fn type_id(&self) -> TypeId {
        match self {
            Self::Rpc(_) => TypeId::of::<RpcException>(),
            Self::Unknown(_) => TypeId::of::<UnknownRpcError>(),
            Self::Custom { type_id, .. } => *type_id,
        }
    }
}

#[derive(Debug)]
struct UnknownRpcError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RpcExceptionResponse {
    Message { status: String, message: String },
    Object(BTreeMap<String, String>),
}

impl RpcExceptionResponse {
    pub fn message(message: impl Into<String>) -> Self {
        Self::Message {
            status: "error".to_owned(),
            message: message.into(),
        }
    }
}

pub trait RpcExceptionFilter {
    type Output;

    fn catch(&self, exception: &RpcError, context: &RpcContext) -> Self::Output;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BaseRpcExceptionFilter;

impl RpcExceptionFilter for BaseRpcExceptionFilter {
    type Output = RpcExceptionResponse;

    fn catch(&self, exception: &RpcError, _context: &RpcContext) -> Self::Output {
        match exception {
            RpcError::Rpc(exception) => match exception.get_error() {
                RpcExceptionPayload::String(message) => RpcExceptionResponse::message(message),
                RpcExceptionPayload::Object(values) => RpcExceptionResponse::Object(values.clone()),
            },
            RpcError::Unknown(_) | RpcError::Custom { .. } => {
                RpcExceptionResponse::message("Internal server error")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestContextHost<TData, TContext = RpcContext> {
    pattern: String,
    data: TData,
    context: TContext,
}

impl<TData, TContext> RequestContextHost<TData, TContext> {
    pub fn new(pattern: impl Into<String>, data: TData, context: TContext) -> Self {
        Self {
            pattern: pattern.into(),
            data,
            context,
        }
    }

    pub fn create(pattern: impl Into<String>, data: TData, context: TContext) -> Self {
        Self::new(pattern, data, context)
    }

    pub fn get_data(&self) -> &TData {
        &self.data
    }

    pub fn get_pattern(&self) -> &str {
        &self.pattern
    }

    pub fn get_context(&self) -> &TContext {
        &self.context
    }
}

type RpcFilterFn = dyn Fn(&RpcError, &RpcContext) -> RpcExceptionResponse;

pub struct RpcExceptionFilterMetadata {
    exception_metatypes: Vec<TypeId>,
    func: Box<RpcFilterFn>,
}

impl RpcExceptionFilterMetadata {
    pub fn for_type<T: Any>(
        func: impl Fn(&RpcError, &RpcContext) -> RpcExceptionResponse + 'static,
    ) -> Self {
        Self {
            exception_metatypes: vec![TypeId::of::<T>()],
            func: Box::new(func),
        }
    }

    pub fn catch_all(
        func: impl Fn(&RpcError, &RpcContext) -> RpcExceptionResponse + 'static,
    ) -> Self {
        Self {
            exception_metatypes: Vec::new(),
            func: Box::new(func),
        }
    }

    fn matches(&self, exception: &RpcError) -> bool {
        self.exception_metatypes.is_empty()
            || self
                .exception_metatypes
                .iter()
                .any(|type_id| *type_id == exception.type_id())
    }
}

#[derive(Default)]
pub struct RpcExceptionsHandler {
    filters: Vec<RpcExceptionFilterMetadata>,
    base_filter: BaseRpcExceptionFilter,
}

impl RpcExceptionsHandler {
    pub fn handle(&self, exception: &RpcError, host: &RpcContext) -> RpcExceptionResponse {
        self.invoke_custom_filters(exception, host)
            .unwrap_or_else(|| self.base_filter.catch(exception, host))
    }

    pub fn set_custom_filters(&mut self, filters: Vec<RpcExceptionFilterMetadata>) {
        self.filters = filters;
    }

    pub fn invoke_custom_filters(
        &self,
        exception: &RpcError,
        host: &RpcContext,
    ) -> Option<RpcExceptionResponse> {
        self.filters
            .iter()
            .find(|filter| filter.matches(exception))
            .map(|filter| (filter.func)(exception, host))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RpcProxyResult<T, E = RpcExceptionResponse> {
    Value(T),
    Stream(Vec<Result<T, E>>),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RpcProxy;

impl RpcProxy {
    pub fn create<T, F>(
        target_callback: F,
        exceptions_handler: RpcExceptionsHandler,
    ) -> impl Fn(Vec<String>) -> Result<RpcProxyResult<T, RpcExceptionResponse>, RpcExceptionResponse>
    where
        F: Fn(Vec<String>) -> Result<RpcProxyResult<T, RpcError>, RpcError>,
        T: Clone,
    {
        move |args| {
            let callback_result: Result<RpcProxyResult<T, RpcError>, RpcError> =
                target_callback(args.clone());
            match callback_result {
                Ok(RpcProxyResult::Value(value)) => Ok(RpcProxyResult::Value(value)),
                Ok(RpcProxyResult::Stream(items)) => {
                    let host = RpcContext::new(args);
                    Ok(RpcProxyResult::Stream(
                        items
                            .into_iter()
                            .map(|item| {
                                item.map_err(|error| exceptions_handler.handle(&error, &host))
                            })
                            .collect(),
                    ))
                }
                Err(error) => {
                    let host = RpcContext::new(args);
                    Err(exceptions_handler.handle(&error, &host))
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmptyResponseException {
    pub pattern: String,
    pub message: String,
}

impl EmptyResponseException {
    pub fn new(pattern: impl Into<String>) -> Self {
        let pattern = pattern.into();
        Self {
            message: format!(
                "Empty response. There are no subscribers listening to that message (\"{pattern}\")"
            ),
            pattern,
        }
    }
}

impl fmt::Display for EmptyResponseException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for EmptyResponseException {}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RpcParamsFactory;

impl RpcParamsFactory {
    pub fn exchange_key_for_value<'a, T>(
        &self,
        param_type: RpcParamtype,
        context: &'a RpcContext<T>,
    ) -> Option<&'a T> {
        match param_type {
            RpcParamtype::Payload => context.payload(),
            RpcParamtype::Context => context.transport_context(),
            RpcParamtype::GrpcCall => context.grpc_call(),
        }
    }

    pub fn exchange_key_for_value_with_data<'a>(
        &self,
        param_type: RpcParamtype,
        data: Option<&str>,
        context: &'a RpcContext<RpcParamValue>,
    ) -> Option<&'a RpcParamValue> {
        match param_type {
            RpcParamtype::Payload => {
                let payload = context.payload()?;
                match data.filter(|key| !key.is_empty()) {
                    Some(key) => payload.get(key),
                    None => Some(payload),
                }
            }
            RpcParamtype::Context => context.transport_context(),
            RpcParamtype::GrpcCall => context.grpc_call(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rpc_params_factory_selects_payload_context_and_grpc_call() {
        let context = RpcContext::new(vec!["payload", "ctx", "call"]);
        let factory = RpcParamsFactory;

        assert_eq!(
            factory.exchange_key_for_value(RpcParamtype::Payload, &context),
            Some(&"payload")
        );
        assert_eq!(
            factory.exchange_key_for_value(RpcParamtype::Context, &context),
            Some(&"ctx")
        );
        assert_eq!(
            factory.exchange_key_for_value(RpcParamtype::GrpcCall, &context),
            Some(&"call")
        );
    }

    #[test]
    fn rpc_params_factory_extracts_payload_property_like_payload_decorator_data() {
        let context = RpcContext::new(vec![
            RpcParamValue::object([
                ("id", RpcParamValue::from(42)),
                ("name", RpcParamValue::from("Ada")),
            ]),
            RpcParamValue::from("ctx"),
            RpcParamValue::from("call"),
        ]);
        let factory = RpcParamsFactory;

        assert_eq!(
            factory
                .exchange_key_for_value_with_data(RpcParamtype::Payload, Some("name"), &context,),
            Some(&RpcParamValue::from("Ada"))
        );
        assert_eq!(
            factory.exchange_key_for_value_with_data(RpcParamtype::Payload, Some(""), &context),
            context.payload()
        );
        assert_eq!(
            factory.exchange_key_for_value_with_data(
                RpcParamtype::Payload,
                Some("missing"),
                &context,
            ),
            None
        );
        assert_eq!(
            factory.exchange_key_for_value_with_data(
                RpcParamtype::Context,
                Some("ignored"),
                &context
            ),
            Some(&RpcParamValue::from("ctx"))
        );
        assert_eq!(
            factory.exchange_key_for_value_with_data(
                RpcParamtype::GrpcCall,
                Some("ignored"),
                &context,
            ),
            Some(&RpcParamValue::from("call"))
        );
    }

    #[test]
    fn base_rpc_exception_filter_returns_exception_message() {
        let filter = BaseRpcExceptionFilter;
        let context = RpcContext::new(Vec::new());

        assert_eq!(
            filter.catch(&RpcError::rpc("boom"), &context),
            RpcExceptionResponse::message("boom")
        );
    }

    #[test]
    fn rpc_exception_preserves_object_payloads_and_message_field() {
        let payload = BTreeMap::from([
            ("message".to_owned(), "Unauthorized".to_owned()),
            ("custom".to_owned(), "true".to_owned()),
        ]);
        let exception = RpcException::new(payload.clone());

        assert_eq!(exception.message, "Unauthorized");
        assert_eq!(exception.get_error(), &RpcExceptionPayload::Object(payload));
    }

    #[test]
    fn request_context_host_returns_data_pattern_and_context() {
        let context = RpcContext::new(vec!["transport".to_owned()]);
        let host = RequestContextHost::create("test", "data".to_owned(), context.clone());

        assert_eq!(host.get_data(), "data");
        assert_eq!(host.get_pattern(), "test");
        assert_eq!(host.get_context(), &context);
    }

    #[test]
    fn default_callback_metadata_matches_upstream_rpc_metadata_constants() {
        assert_eq!(
            default_callback_metadata(),
            BTreeMap::from([("3:0".to_owned(), RpcParamMetadata::new(0, None, Vec::new()))])
        );
        assert_eq!(
            default_grpc_callback_metadata(),
            BTreeMap::from([
                ("3:0".to_owned(), RpcParamMetadata::new(0, None, Vec::new())),
                ("6:1".to_owned(), RpcParamMetadata::new(1, None, Vec::new())),
                ("9:2".to_owned(), RpcParamMetadata::new(2, None, Vec::new())),
            ])
        );
    }

    #[test]
    fn create_rpc_param_decorator_metadata_assigns_pipe_only_args() {
        let metadata = create_rpc_param_decorator_metadata(
            RpcParamArgsMetadata::new(),
            RpcParamtype::Context,
            1,
            vec!["ValidationPipe".to_owned()],
        );

        assert_eq!(
            metadata.get("6:1"),
            Some(&RpcParamMetadata::new(
                1,
                None,
                vec!["ValidationPipe".to_owned()]
            ))
        );
    }

    #[test]
    fn create_pipes_rpc_param_decorator_metadata_splits_data_from_pipe_like_upstream() {
        let with_data = create_pipes_rpc_param_decorator_metadata(
            RpcParamArgsMetadata::new(),
            RpcParamtype::Payload,
            0,
            Some(RpcParamDecoratorInput::data("user")),
            vec!["ParsePipe".to_owned()],
        );
        let with_pipe_as_first_arg = create_pipes_rpc_param_decorator_metadata(
            RpcParamArgsMetadata::new(),
            RpcParamtype::Payload,
            0,
            Some(RpcParamDecoratorInput::pipe("CustomPipe")),
            vec!["ParsePipe".to_owned()],
        );

        assert_eq!(
            with_data.get("3:0"),
            Some(&RpcParamMetadata::new(
                0,
                Some("user".to_owned()),
                vec!["ParsePipe".to_owned()]
            ))
        );
        assert_eq!(
            with_pipe_as_first_arg.get("3:0"),
            Some(&RpcParamMetadata::new(
                0,
                None,
                vec!["CustomPipe".to_owned(), "ParsePipe".to_owned()]
            ))
        );
    }

    #[test]
    fn rpc_exceptions_handler_falls_back_to_base_filter() {
        let handler = RpcExceptionsHandler::default();
        let host = RpcContext::new(Vec::new());

        assert_eq!(
            handler.handle(&RpcError::unknown("boom"), &host),
            RpcExceptionResponse::message("Internal server error")
        );
        assert_eq!(
            handler.handle(&RpcError::rpc("Unauthorized"), &host),
            RpcExceptionResponse::message("Unauthorized")
        );
    }

    #[test]
    fn rpc_exceptions_handler_dispatches_matching_custom_filters() {
        #[derive(Debug)]
        struct TestException;

        let mut handler = RpcExceptionsHandler::default();
        handler.set_custom_filters(vec![RpcExceptionFilterMetadata::for_type::<TestException>(
            |_, host| RpcExceptionResponse::message(format!("handled:{}", host.len())),
        )]);
        let host = RpcContext::new(vec!["payload".to_owned()]);

        assert_eq!(
            handler.invoke_custom_filters(&RpcError::custom::<TestException>("test"), &host),
            Some(RpcExceptionResponse::message("handled:1"))
        );
        assert_eq!(
            handler.invoke_custom_filters(&RpcError::rpc("test"), &host),
            None
        );
    }

    #[test]
    fn rpc_proxy_routes_callback_errors_through_exception_handler() {
        let proxy = RpcProxy::create(
            |_| Err::<RpcProxyResult<String, RpcError>, RpcError>(RpcError::rpc("test")),
            RpcExceptionsHandler::default(),
        );

        assert_eq!(
            proxy(vec!["payload".to_owned()]),
            Err(RpcExceptionResponse::message("test"))
        );
    }

    #[test]
    fn rpc_proxy_routes_stream_errors_through_exception_handler() {
        let proxy = RpcProxy::create(
            |_| {
                Ok(RpcProxyResult::<String, RpcError>::Stream(vec![
                    Ok("first".to_owned()),
                    Err(RpcError::rpc("stream failed")),
                ]))
            },
            RpcExceptionsHandler::default(),
        );

        assert_eq!(
            proxy(vec![]),
            Ok(RpcProxyResult::Stream(vec![
                Ok("first".to_owned()),
                Err(RpcExceptionResponse::message("stream failed")),
            ]))
        );
    }

    #[test]
    fn empty_response_exception_matches_upstream_message() {
        assert_eq!(
            EmptyResponseException::new("sum").to_string(),
            "Empty response. There are no subscribers listening to that message (\"sum\")"
        );
    }
}
