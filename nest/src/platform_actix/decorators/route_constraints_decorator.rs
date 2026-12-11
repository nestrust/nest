//! Port path for upstream `packages/platform-fastify/decorators/route-constraints.decorator.ts`.

use super::ActixRouteMetadata;
use crate::platform_actix::constants::ACTIX_ROUTE_CONSTRAINTS_METADATA;
use serde_json::Value as JsonValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteConstraints {
    pub config: JsonValue,
}

impl RouteConstraints {
    pub fn new(config: impl Into<JsonValue>) -> Self {
        Self {
            config: config.into(),
        }
    }

    pub fn apply(&self, metadata: &mut ActixRouteMetadata) {
        metadata.set(ACTIX_ROUTE_CONSTRAINTS_METADATA, self.config.clone());
    }
}

pub fn route_constraints(config: impl Into<JsonValue>) -> RouteConstraints {
    RouteConstraints::new(config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform_actix::decorators::ActixRouteMetadata;
    use serde_json::json;

    #[test]
    fn has_a_version_constraint() {
        // Mapped from upstream platform-fastify/test/decorators/router-constraints.decorator.spec.ts to Actix.
        let route_constraints_value = json!({ "version": "1.2.x" });
        let mut metadata = ActixRouteMetadata::new();

        route_constraints(route_constraints_value.clone()).apply(&mut metadata);

        assert_eq!(
            metadata.get(ACTIX_ROUTE_CONSTRAINTS_METADATA),
            Some(&route_constraints_value)
        );
    }

    #[test]
    fn sets_a_custom_constraint() {
        // Mapped from upstream platform-fastify/test/decorators/router-constraints.decorator.spec.ts to Actix.
        let custom_route_constraints = json!({ "something": "foo" });
        let mut metadata = ActixRouteMetadata::new();

        route_constraints(custom_route_constraints.clone()).apply(&mut metadata);

        assert_eq!(
            metadata.get(ACTIX_ROUTE_CONSTRAINTS_METADATA),
            Some(&custom_route_constraints)
        );
    }
}
