use axum::Json;
use axum::http::{HeaderMap, StatusCode, header};
use nest::common::decorators::Injectable;
use nest::core::metadata::{InjectionToken, ProviderMetadata};
use serde_json::Value;
use throttler::ExecutionContext as ThrottleContext;

use crate::app_module::{AppState, http_error};

pub struct JwtAuthGuard;

impl JwtAuthGuard {
    pub fn provider() -> ProviderMetadata {
        Injectable::new().metadata_for(InjectionToken::of::<Self>())
    }

    pub fn can_activate(
        state: &AppState,
        headers: &HeaderMap,
    ) -> Result<Value, (StatusCode, Json<Value>)> {
        let token = bearer_token(headers)?;
        state
            .jwt
            .verify(&token, None)
            .map_err(|err| http_error(StatusCode::UNAUTHORIZED, err.to_string()))
    }
}

pub struct RateLimitGuard;

impl RateLimitGuard {
    pub fn provider() -> ProviderMetadata {
        Injectable::new().metadata_for(InjectionToken::of::<Self>())
    }

    pub fn can_activate(
        state: &AppState,
        class_name: &str,
        handler_name: &str,
    ) -> Result<(), (StatusCode, Json<Value>)> {
        let guard = state
            .throttler
            .lock()
            .map_err(|_| http_error(StatusCode::INTERNAL_SERVER_ERROR, "throttler lock failed"))?;
        let mut storage = state.throttler_storage.lock().map_err(|_| {
            http_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "throttler storage lock failed",
            )
        })?;
        let mut context = ThrottleContext::new(class_name, handler_name, "127.0.0.1");
        guard
            .canActivate(&mut context, &mut *storage)
            .map(|_| ())
            .map_err(|err| http_error(StatusCode::TOO_MANY_REQUESTS, err.to_string()))
    }
}

pub fn bearer_token(headers: &HeaderMap) -> Result<String, (StatusCode, Json<Value>)> {
    let auth = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| http_error(StatusCode::UNAUTHORIZED, "missing Authorization header"))?;
    auth.strip_prefix("Bearer ")
        .map(ToOwned::to_owned)
        .ok_or_else(|| http_error(StatusCode::UNAUTHORIZED, "Authorization must be Bearer"))
}
