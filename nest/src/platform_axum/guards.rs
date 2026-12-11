//! Axum guard bridge for Nest-style `@UseGuards` metadata.

use axum::body::Body;
use axum::extract::State;
use axum::http::Request;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::core::guards::FORBIDDEN_MESSAGE;
use crate::core::helpers::{ContextCreator, ExecutionContextHost};
use crate::core::metadata::{ControllerMetadata, RouteMetadata};

#[derive(Clone)]
pub struct AxumGuardContext<S, G> {
    pub state: S,
    pub controller: ControllerMetadata,
    pub route: RouteMetadata,
    pub guard: G,
}

impl<S, G> AxumGuardContext<S, G> {
    pub fn new(state: S, controller: ControllerMetadata, route: RouteMetadata, guard: G) -> Self {
        Self {
            state,
            controller,
            route,
            guard,
        }
    }

    pub fn execution_context(&self) -> ExecutionContextHost {
        let mut context = ContextCreator::create_http(&self.route.handler_id, Vec::<String>::new());
        context.set_class_name(self.controller.token.label());
        context
    }
}

pub trait AxumCanActivate<S>: Clone + Send + Sync + 'static {
    fn can_activate(
        &self,
        state: &S,
        request: &mut Request<Body>,
        context: &ExecutionContextHost,
    ) -> Result<(), Response>;
}

#[allow(non_snake_case)]
pub async fn UseGuard<S, G>(
    State(context): State<AxumGuardContext<S, G>>,
    mut request: Request<Body>,
    next: Next,
) -> Result<Response, Response>
where
    S: Clone + Send + Sync + 'static,
    G: AxumCanActivate<S>,
{
    let execution_context = context.execution_context();
    context
        .guard
        .can_activate(&context.state, &mut request, &execution_context)?;
    Ok(next.run(request).await)
}

pub fn forbidden_response() -> Response {
    (axum::http::StatusCode::FORBIDDEN, FORBIDDEN_MESSAGE).into_response()
}
