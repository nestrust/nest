use serde_json::{Map, Value};

use crate::health_indicator::{HealthIndicatorResult, HealthIndicatorStatus};

#[derive(Clone, Default)]
pub struct HealthIndicatorService;

impl HealthIndicatorService {
    pub fn new() -> Self {
        Self
    }

    pub fn check<Key: Into<String>>(&self, key: Key) -> HealthIndicatorSession {
        HealthIndicatorSession { key: key.into() }
    }
}

#[derive(Clone, Debug)]
pub struct HealthIndicatorSession {
    key: String,
}

impl HealthIndicatorSession {
    pub fn down(&self, data: impl IntoAdditionalData) -> HealthIndicatorResult {
        self.result(HealthIndicatorStatus::Down, data.into_additional_data())
    }

    pub fn up(&self, data: impl IntoAdditionalData) -> HealthIndicatorResult {
        self.result(HealthIndicatorStatus::Up, data.into_additional_data())
    }

    fn result(
        &self,
        status: HealthIndicatorStatus,
        data: Map<String, Value>,
    ) -> HealthIndicatorResult {
        if data.contains_key("status") {
            panic!("\"status\" is a reserved key and cannot be used in additional data");
        }

        let mut detail = data;
        detail.insert(
            "status".to_string(),
            Value::String(status.as_str().to_string()),
        );

        let mut result = Map::new();
        result.insert(self.key.clone(), Value::Object(detail));
        result
    }
}

pub trait IntoAdditionalData {
    fn into_additional_data(self) -> Map<String, Value>;
}

impl IntoAdditionalData for () {
    fn into_additional_data(self) -> Map<String, Value> {
        Map::new()
    }
}

impl IntoAdditionalData for &str {
    fn into_additional_data(self) -> Map<String, Value> {
        let mut data = Map::new();
        data.insert("message".to_string(), Value::String(self.to_string()));
        data
    }
}

impl IntoAdditionalData for String {
    fn into_additional_data(self) -> Map<String, Value> {
        let mut data = Map::new();
        data.insert("message".to_string(), Value::String(self));
        data
    }
}

impl IntoAdditionalData for Map<String, Value> {
    fn into_additional_data(self) -> Map<String, Value> {
        self
    }
}

impl IntoAdditionalData for Value {
    fn into_additional_data(self) -> Map<String, Value> {
        match self {
            Value::Object(map) => map,
            Value::String(message) => message.into_additional_data(),
            _ => Map::new(),
        }
    }
}
