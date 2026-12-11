//! Port path for upstream `packages/platform-fastify/decorators/route-schema.decorator.ts`.

use super::ActixRouteMetadata;
use crate::platform_actix::constants::ACTIX_ROUTE_SCHEMA_METADATA;
use serde_json::Value as JsonValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteSchema {
    pub schema: JsonValue,
}

impl RouteSchema {
    pub fn new(schema: impl Into<JsonValue>) -> Self {
        Self {
            schema: schema.into(),
        }
    }

    pub fn apply(&self, metadata: &mut ActixRouteMetadata) {
        metadata.set(ACTIX_ROUTE_SCHEMA_METADATA, self.schema.clone());
    }
}

pub fn route_schema(schema: impl Into<JsonValue>) -> RouteSchema {
    RouteSchema::new(schema)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform_actix::decorators::ActixRouteMetadata;
    use serde_json::json;

    #[test]
    fn enhances_method_with_expected_actix_route_schema() {
        // Mapped from upstream platform-fastify/test/decorators/router-schema.decorator.spec.ts to Actix.
        let route_schema_value = json!({ "body": "testValue" });
        let mut metadata = ActixRouteMetadata::new();

        route_schema(route_schema_value.clone()).apply(&mut metadata);

        assert_eq!(
            metadata.get(ACTIX_ROUTE_SCHEMA_METADATA),
            Some(&route_schema_value)
        );
    }
}
