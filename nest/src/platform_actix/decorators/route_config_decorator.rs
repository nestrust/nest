//! Port path for upstream `packages/platform-fastify/decorators/route-config.decorator.ts`.

use super::ActixRouteMetadata;
use crate::platform_actix::constants::ACTIX_ROUTE_CONFIG_METADATA;
use serde_json::Value as JsonValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteConfig {
    pub config: JsonValue,
}

impl RouteConfig {
    pub fn new(config: impl Into<JsonValue>) -> Self {
        Self {
            config: config.into(),
        }
    }

    pub fn apply(&self, metadata: &mut ActixRouteMetadata) {
        metadata.set(ACTIX_ROUTE_CONFIG_METADATA, self.config.clone());
    }
}

pub fn route_config(config: impl Into<JsonValue>) -> RouteConfig {
    RouteConfig::new(config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform_actix::decorators::ActixRouteMetadata;
    use serde_json::json;

    #[test]
    fn enhances_method_with_expected_actix_route_config() {
        // Mapped from upstream platform-fastify/test/decorators/router-config.decorator.spec.ts to Actix.
        let route_config_value = json!({ "testKey": "testValue" });
        let mut metadata = ActixRouteMetadata::new();

        route_config(route_config_value.clone()).apply(&mut metadata);

        assert_eq!(
            metadata.get(ACTIX_ROUTE_CONFIG_METADATA),
            Some(&route_config_value)
        );
    }
}
