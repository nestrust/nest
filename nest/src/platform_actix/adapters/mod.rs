//! Actix adapters mapped from upstream `packages/platform-fastify/adapters`.

pub mod actix_adapter;
pub mod middie;

pub use actix_adapter::{
    ActixAdapter, ActixAppPlan, ActixAppPlanBuilder, ActixCorsRecord, ActixHandlerMetadata,
    ActixInstanceState, ActixListenOptions, ActixMiddlewareRecord, ActixRegisteredRoute,
    ActixReplyBody, ActixRequestState, ActixResponseState, ActixRouteOptions, ActixRouteRecord,
    ActixStaticAssetRecord, ActixStreamableFile, ActixVersionConstraint, ActixVersionedHandler,
    ActixViewRecord, actix_http_method_from_request_method, actix_http_method_from_token,
    actix_route_path_pattern,
};
