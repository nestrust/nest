//! Decorators mapped from upstream `packages/platform-fastify/decorators`.

use serde_json::Value as JsonValue;
use std::collections::BTreeMap;

pub mod route_config_decorator;
pub mod route_constraints_decorator;
pub mod route_schema_decorator;

pub use route_config_decorator::{RouteConfig, route_config};
pub use route_constraints_decorator::{RouteConstraints, route_constraints};
pub use route_schema_decorator::{RouteSchema, route_schema};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActixRouteMetadata {
    values: BTreeMap<&'static str, JsonValue>,
}

impl ActixRouteMetadata {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, key: &'static str, value: impl Into<JsonValue>) {
        self.values.insert(key, value.into());
    }

    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        self.values.get(key)
    }

    pub fn route_config(&self) -> Option<&JsonValue> {
        self.get(crate::platform_actix::constants::ACTIX_ROUTE_CONFIG_METADATA)
    }

    pub fn route_constraints(&self) -> Option<&JsonValue> {
        self.get(crate::platform_actix::constants::ACTIX_ROUTE_CONSTRAINTS_METADATA)
    }

    pub fn route_schema(&self) -> Option<&JsonValue> {
        self.get(crate::platform_actix::constants::ACTIX_ROUTE_SCHEMA_METADATA)
    }
}
