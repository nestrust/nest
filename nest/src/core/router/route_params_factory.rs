//! Source: nestjs-upstream/packages/core/router/route-params-factory.ts.

use std::collections::BTreeMap;

use crate::common::enums::RouteParamtypes;
use crate::core::router::interfaces::IRouteParamsFactory;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteValue {
    Null,
    String(String),
    Number(i64),
    Bool(bool),
    Bytes(Vec<u8>),
    Object(BTreeMap<String, RouteValue>),
    Array(Vec<RouteValue>),
    Function(String),
}

impl RouteValue {
    pub fn string(value: impl Into<String>) -> Self {
        Self::String(value.into())
    }

    pub fn object(entries: impl IntoIterator<Item = (impl Into<String>, RouteValue)>) -> Self {
        Self::Object(
            entries
                .into_iter()
                .map(|(key, value)| (key.into(), value))
                .collect(),
        )
    }

    pub fn get(&self, key: &str) -> Option<&RouteValue> {
        match self {
            Self::Object(values) => values.get(key),
            _ => None,
        }
    }

    pub(crate) fn as_sse_data(&self) -> String {
        match self {
            Self::Null => "null".to_owned(),
            Self::String(value) => value.clone(),
            Self::Number(value) => value.to_string(),
            Self::Bool(value) => value.to_string(),
            Self::Bytes(value) => String::from_utf8_lossy(value).into_owned(),
            Self::Array(values) => {
                let values = values
                    .iter()
                    .map(Self::as_sse_json)
                    .collect::<Vec<_>>()
                    .join(",");
                format!("[{values}]")
            }
            Self::Object(_) => self.as_sse_json(),
            Self::Function(name) => name.clone(),
        }
    }

    pub(crate) fn as_sse_json(&self) -> String {
        match self {
            Self::Null => "null".to_owned(),
            Self::String(value) | Self::Function(value) => format!("\"{}\"", escape_json(value)),
            Self::Number(value) => value.to_string(),
            Self::Bool(value) => value.to_string(),
            Self::Bytes(value) => format!("\"{}\"", escape_json(&String::from_utf8_lossy(value))),
            Self::Array(values) => {
                let values = values
                    .iter()
                    .map(Self::as_sse_json)
                    .collect::<Vec<_>>()
                    .join(",");
                format!("[{values}]")
            }
            Self::Object(values) => {
                let values = values
                    .iter()
                    .map(|(key, value)| format!("\"{}\":{}", escape_json(key), value.as_sse_json()))
                    .collect::<Vec<_>>()
                    .join(",");
                format!("{{{values}}}")
            }
        }
    }

    pub(crate) fn is_sse_field_truthy(&self) -> bool {
        match self {
            Self::Null => false,
            Self::String(value) | Self::Function(value) => !value.is_empty(),
            Self::Number(value) => *value != 0,
            Self::Bool(value) => *value,
            Self::Bytes(_) | Self::Object(_) | Self::Array(_) => true,
        }
    }
}

impl From<&str> for RouteValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for RouteValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<i64> for RouteValue {
    fn from(value: i64) -> Self {
        Self::Number(value)
    }
}

impl From<bool> for RouteValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouteRequest {
    pub ip: Option<String>,
    pub session: Option<RouteValue>,
    pub raw_body: Option<Vec<u8>>,
    pub body: Option<RouteValue>,
    pub headers: BTreeMap<String, RouteValue>,
    pub params: BTreeMap<String, RouteValue>,
    pub hosts: BTreeMap<String, RouteValue>,
    pub query: BTreeMap<String, RouteValue>,
    pub file: Option<RouteValue>,
    pub files: Option<RouteValue>,
    pub extra: BTreeMap<String, RouteValue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteParamValue {
    Request(Box<RouteRequest>),
    Response(RouteValue),
    Next(RouteValue),
    Value(RouteValue),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouteParamsFactory;

impl IRouteParamsFactory for RouteParamsFactory {
    fn exchange_key_for_value(
        &self,
        key: RouteParamtypes,
        data: Option<&str>,
        req: &RouteRequest,
        res: RouteValue,
        next: RouteValue,
    ) -> Option<RouteParamValue> {
        Self::exchange_key_for_value(self, key, data, req, res, next)
    }
}

impl RouteParamsFactory {
    /// Port of `packages/core/router/route-params-factory.ts`.
    pub fn exchange_key_for_value(
        &self,
        key: RouteParamtypes,
        data: Option<&str>,
        req: &RouteRequest,
        res: RouteValue,
        next: RouteValue,
    ) -> Option<RouteParamValue> {
        match key {
            RouteParamtypes::Next => Some(RouteParamValue::Next(next)),
            RouteParamtypes::Request => Some(RouteParamValue::Request(Box::new(req.clone()))),
            RouteParamtypes::Response => Some(RouteParamValue::Response(res)),
            RouteParamtypes::Body => select_object_or_whole(req.body.as_ref(), data),
            RouteParamtypes::RawBody => req
                .raw_body
                .as_ref()
                .map(|raw_body| RouteParamValue::Value(RouteValue::Bytes(raw_body.clone()))),
            RouteParamtypes::Param => select_map_or_whole(&req.params, data),
            RouteParamtypes::Host => select_map_or_whole(&req.hosts, data),
            RouteParamtypes::Query => select_map_or_whole(&req.query, data),
            RouteParamtypes::Headers => {
                let header_key = data
                    .filter(|field| !field.is_empty())
                    .map(str::to_ascii_lowercase);
                select_map_or_whole(&req.headers, header_key.as_deref())
            }
            RouteParamtypes::Session => req.session.clone().map(RouteParamValue::Value),
            RouteParamtypes::File => match data.filter(|field| !field.is_empty()) {
                Some(field) => req.extra.get(field).cloned().map(RouteParamValue::Value),
                None => req.file.clone().map(RouteParamValue::Value),
            },
            RouteParamtypes::Files => req.files.clone().map(RouteParamValue::Value),
            RouteParamtypes::Ip => req.ip.clone().map(|ip| RouteParamValue::Value(ip.into())),
            RouteParamtypes::Ack => None,
        }
    }
}

fn select_object_or_whole(
    value: Option<&RouteValue>,
    data: Option<&str>,
) -> Option<RouteParamValue> {
    let data = data.filter(|field| !field.is_empty());
    match (value, data) {
        (Some(RouteValue::Object(values)), Some(key)) => values.get(key).cloned(),
        (Some(value), None) => Some(value.clone()),
        (Some(value), Some(_)) => Some(value.clone()),
        (None, _) => None,
    }
    .map(RouteParamValue::Value)
}

fn select_map_or_whole(
    values: &BTreeMap<String, RouteValue>,
    data: Option<&str>,
) -> Option<RouteParamValue> {
    match data.filter(|field| !field.is_empty()) {
        Some(key) => values.get(key).cloned().map(RouteParamValue::Value),
        None => Some(RouteParamValue::Value(RouteValue::Object(values.clone()))),
    }
}

fn escape_json(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}
