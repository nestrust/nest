//! Actix Web-backed Rust adapter for upstream `packages/platform-fastify`.
//!
//! NestJS does not have a Rust Fastify runtime. For this port, Fastify's
//! high-performance adapter behavior is mapped onto the reputable Rust
//! `actix-web` ecosystem while preserving source-path comments for upstream
//! traceability.

pub mod adapters;
pub mod constants;
pub mod decorators;
pub mod interfaces;

pub use adapters::{
    ActixAdapter, ActixAppPlan, ActixAppPlanBuilder, ActixCorsRecord, ActixHandlerMetadata,
    ActixInstanceState, ActixListenOptions, ActixMiddlewareRecord, ActixRegisteredRoute,
    ActixReplyBody, ActixRequestState, ActixResponseState, ActixRouteOptions, ActixRouteRecord,
    ActixStaticAssetRecord, ActixStreamableFile, ActixVersionConstraint, ActixVersionedHandler,
    ActixViewRecord, actix_http_method_from_request_method, actix_http_method_from_token,
    actix_route_path_pattern,
};
pub use constants::{
    ACTIX_ROUTE_CONFIG_METADATA, ACTIX_ROUTE_CONSTRAINTS_METADATA, ACTIX_ROUTE_SCHEMA_METADATA,
};
pub use decorators::{
    ActixRouteMetadata, RouteConfig, RouteConstraints, RouteSchema, route_config,
    route_constraints, route_schema,
};
pub use interfaces::{
    ActixBodyParserKind, ActixCorsOptions, ActixStaticOptions, ActixViewOptions,
    NestActixApplication, NestActixBodyParserOptions,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::interfaces::{VersionValue, VersioningOptions};
    use serde_json::json;

    #[test]
    fn route_decorators_store_upstream_metadata_keys() {
        let mut metadata = ActixRouteMetadata::default();

        route_config(json!({ "logLevel": "debug" })).apply(&mut metadata);
        route_constraints(json!({ "version": "1.2.x" })).apply(&mut metadata);
        route_schema(json!({ "body": { "type": "object" } })).apply(&mut metadata);

        assert_eq!(
            metadata.get(ACTIX_ROUTE_CONFIG_METADATA),
            Some(&json!({ "logLevel": "debug" }))
        );
        assert_eq!(
            metadata.get(ACTIX_ROUTE_CONSTRAINTS_METADATA),
            Some(&json!({ "version": "1.2.x" }))
        );
        assert_eq!(
            metadata.get(ACTIX_ROUTE_SCHEMA_METADATA),
            Some(&json!({ "body": { "type": "object" } }))
        );
    }

    #[test]
    fn adapter_injects_config_constraints_schema_and_version_like_upstream() {
        let mut adapter = ActixAdapter::default();
        let mut route_metadata = ActixRouteMetadata::default();
        route_config(json!({ "secure": true })).apply(&mut route_metadata);
        route_constraints(json!({ "host": "api.example.com" })).apply(&mut route_metadata);
        route_schema(json!({ "response": { "200": { "type": "object" } } }))
            .apply(&mut route_metadata);

        let handler = ActixHandlerMetadata::new("CatsController::find")
            .with_metadata(route_metadata)
            .with_version(VersionValue::from("2"));

        adapter.get("/cats", handler);

        let route = &adapter.instance().routes[0];
        assert_eq!(route.method, "GET");
        assert_eq!(route.url, "/cats");
        assert_eq!(route.options.constraints["host"], json!("api.example.com"));
        assert_eq!(route.options.constraints["version"], json!("2"));
        assert_eq!(route.options.config["secure"], json!(true));
        assert_eq!(
            route.options.schema["response"]["200"]["type"],
            json!("object")
        );
        assert_eq!(
            route.actix_http_method(),
            Some(actix_web::http::Method::GET)
        );
    }

    #[test]
    fn version_constraint_matches_storage_and_header_derivation() {
        let options = VersioningOptions::Header {
            header: "x-api-version".to_owned(),
            default_version: None,
        };
        let mut constraint = ActixVersionConstraint::new(Some(options));

        constraint.set(VersionValue::from("1"), "v1");
        constraint.set(
            VersionValue::Many(vec![VersionValue::from("2"), VersionValue::from("3")]),
            "v2-or-v3",
        );

        assert_eq!(constraint.get(&VersionValue::from("1")), Some(&"v1"));
        assert_eq!(constraint.get(&VersionValue::from("3")), Some(&"v2-or-v3"));

        let request = adapters::ActixRequestState::default().with_header("X-API-Version", "3");
        assert_eq!(
            constraint.derive_constraint(&request),
            Some(VersionValue::from("3"))
        );
    }

    #[test]
    fn adapter_reply_preserves_actix_stream_and_error_content_type_rules() {
        let mut adapter = ActixAdapter::default();
        let mut response = ActixResponseState::default();
        response.header("Content-Type", "text/html");

        adapter.reply(
            &mut response,
            ActixReplyBody::ErrorObject {
                status_code: 500,
                body: json!({ "statusCode": 500 }),
            },
            None,
        );

        assert_eq!(
            response.get_header("Content-Type").as_deref(),
            Some("application/json")
        );
        assert_eq!(response.warnings.len(), 1);

        let mut stream_response = ActixResponseState::default();
        adapter.reply(
            &mut stream_response,
            ActixReplyBody::StreamableFile(
                ActixStreamableFile::new("file")
                    .content_type("image/png")
                    .disposition("inline")
                    .length(42),
            ),
            Some(201),
        );

        assert_eq!(stream_response.status_code, Some(201));
        assert_eq!(
            stream_response.get_header("Content-Length").as_deref(),
            Some("42")
        );
        assert!(stream_response.sent);
    }

    #[test]
    fn middie_decodes_paths_before_matching_encoded_prefixes() {
        let mut engine =
            adapters::middie::MiddieEngine::new(adapters::middie::MiddieConfig::default());
        engine.use_path("/admin/:id", "admin");

        let mut req = adapters::middie::MiddieRequest::new("/admin/%E2%9C%93?x=1");
        let mut res = adapters::middie::MiddieResponse::default();
        let completed = engine.run(&mut req, &mut res, ());

        assert_eq!(completed.executed, vec!["admin"]);
        assert_eq!(req.original_url.as_deref(), Some("/admin/%E2%9C%93?x=1"));
    }
}
