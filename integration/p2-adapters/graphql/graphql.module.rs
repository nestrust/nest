use nest_common::HttpRequest;
use nest_core::{
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, NativeProvider},
};
use nest_idempotency::graphql::{Executor, Request, Response, execute_http};
use std::sync::Arc;

pub fn get_graphql_token(name: Option<&str>) -> InjectionToken {
    InjectionToken::named(format!("GraphQLSchema:{}", name.unwrap_or("default")))
}

#[derive(Default)]
pub struct GraphQLModule;

impl GraphQLModule {
    pub fn for_root<S: Executor + Send + Sync + 'static>(
        name: Option<&str>,
        schema: S,
    ) -> ModuleDefinition {
        let token = get_graphql_token(name);
        let provider = NativeProvider::value(token.clone(), "GraphQLSchema", Arc::new(schema));
        crate::module::<Self>("GraphQLModule", token, provider)
    }

    pub async fn execute(
        schema: &impl Executor,
        request: Request,
        http_request: Arc<HttpRequest>,
    ) -> Response {
        execute_http(schema, request, http_request).await
    }
}
