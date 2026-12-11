use nest_common::{IntoNativeResponse, RouteFailure};
use nest_core::{
    Controller, Injectable, Json,
    adapters::HttpRequest,
    helpers::{context_utils::InterceptorClass, execution_context_host::ExecutionContextHost},
    interceptors::interceptors_consumer::{CallHandler, InterceptorFuture},
};
use nest_dto::{
    class_transformer::plainToInstance,
    mapped_types::{MappedField, MappedType, PickType},
};
use nest_jwt::JwtService;
use nest_passport::{
    AuthCallback, AuthGuard, AuthenticatedUser, PassportError, PassportRegistry, Strategy,
    bearer_token,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;

struct JwtStrategy(Arc<JwtService>);

impl Strategy for JwtStrategy {
    fn authenticate(&self, request: &Value, done: AuthCallback) {
        let result = bearer_token(&request["headers"])
            .and_then(|token| self.0.verify::<Value>(token, None).ok())
            .filter(|claims| claims["sub"].as_str().is_some_and(|sub| !sub.is_empty()))
            .map(|claims| (claims, None, None))
            .ok_or(PassportError::AuthenticationFailed);
        done(result);
    }
}

struct OrdersJwtGuard(AuthGuard);

#[Injectable]
impl OrdersJwtGuard {
    #[Inject]
    fn new(registry: Arc<PassportRegistry>, jwt: Arc<JwtService>) -> Self {
        registry.use_strategy("jwt", Arc::new(JwtStrategy(jwt)));
        Self(AuthGuard::new(registry, "jwt"))
    }
}

impl InterceptorClass for OrdersJwtGuard {
    fn intercept(
        self: Arc<Self>,
        context: ExecutionContextHost,
        next: CallHandler,
    ) -> InterceptorFuture {
        Box::pin(async move {
            let request = context
                .switchToHttp()
                .request()
                .ok_or("missing HTTP request")?;
            if let Err(error) = self.0.authenticate(&request) {
                return RouteFailure(error).into_native_response();
            }
            next().await
        })
    }
}

#[derive(Default)]
pub struct AuthController;

#[derive(Default, Deserialize, Serialize)]
struct ProfileDto {
    sub: String,
}

#[Controller("auth")]
impl AuthController {
    #[Get("profile")]
    #[UseInterceptors(Di(OrdersJwtGuard))]
    fn profile(
        &self,
        #[Req] request: Arc<HttpRequest>,
    ) -> Result<Json<ProfileDto>, nest_core::HttpError> {
        let user = request
            .extensions
            .get::<AuthenticatedUser>()
            .ok_or_else(|| nest_core::HttpError::new(401, "Unauthorized"))?;
        let model = MappedType::new("JwtClaims")
            .with_field(MappedField::new("sub"))
            .with_field(MappedField::new("exp"));
        let profile = PickType(&model, &["sub"]);
        let fields = profile
            .fields
            .keys()
            .map(|name| (name.clone(), user.0[name].clone()))
            .collect::<serde_json::Map<_, _>>();
        let dto = plainToInstance(json!(fields), None)
            .map_err(|error| nest_core::HttpError::Unknown(error.to_string()))?;
        Ok(Json(dto))
    }
}
