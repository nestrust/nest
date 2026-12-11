use axum::Json;
use axum::http::{HeaderMap, StatusCode};
use nest::common::decorators::Injectable;
use nest::core::metadata::{InjectionToken, ProviderMetadata};
use serde_json::Value;

use crate::app_module::{AppState, http_error};
use crate::auth::JwtAuthGuard;
use crate::user::dtos::AuthUser;
use crate::user::user_service::UserService;

pub struct AdminGuard;

impl AdminGuard {
    pub fn provider() -> ProviderMetadata {
        Injectable::new().metadata_for(InjectionToken::of::<Self>())
    }

    pub async fn can_activate(
        state: &AppState,
        headers: &HeaderMap,
    ) -> Result<AuthUser, (StatusCode, Json<Value>)> {
        let claims = JwtAuthGuard::can_activate(state, headers)?;
        let user_id = claims
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| http_error(StatusCode::UNAUTHORIZED, "invalid token payload"))?;
        let user = UserService::find_auth_user_by_id(state, user_id)
            .await?
            .ok_or_else(|| http_error(StatusCode::UNAUTHORIZED, "user not found"))?;
        if !user.is_active || user.is_banned || !user.is_admin {
            return Err(http_error(StatusCode::FORBIDDEN, "forbidden"));
        }
        Ok(user)
    }
}
