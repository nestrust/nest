use axum::http::{HeaderMap, StatusCode};
use axum::{Json, extract::Path, extract::State};
use serde_json::{Value, json};

use crate::app_module::{AppState, http_error};
use crate::auth::{JwtAuthGuard, RateLimitGuard};
use crate::user::dtos::{UpdatePublicUserDto, UserEntity};
use crate::user::guards::AdminGuard;
use crate::user::user_service::UserService;

pub struct UserController;

impl UserController {
    pub async fn profile(
        State(state): State<AppState>,
        headers: HeaderMap,
    ) -> Result<Json<UserEntity>, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "UserController", "profile")?;
        let claims = JwtAuthGuard::can_activate(&state, &headers)?;
        let user_id = claims
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| http_error(StatusCode::UNAUTHORIZED, "invalid token payload"))?;
        UserService::get_profile(&state, user_id).await.map(Json)
    }

    pub async fn update_profile(
        State(state): State<AppState>,
        headers: HeaderMap,
        Json(payload): Json<UpdatePublicUserDto>,
    ) -> Result<Json<UserEntity>, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "UserController", "update_profile")?;
        validate_dto(payload.validate())?;
        let claims = JwtAuthGuard::can_activate(&state, &headers)?;
        let user_id = claims
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| http_error(StatusCode::UNAUTHORIZED, "invalid token payload"))?;
        UserService::update_profile(&state, user_id, payload)
            .await
            .map(Json)
    }

    pub async fn find_all(
        State(state): State<AppState>,
        headers: HeaderMap,
    ) -> Result<Json<Vec<UserEntity>>, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "UserController", "find_all")?;
        AdminGuard::can_activate(&state, &headers).await?;
        UserService::find_all(&state).await.map(Json)
    }

    pub async fn find_one(
        State(state): State<AppState>,
        headers: HeaderMap,
        Path(id): Path<String>,
    ) -> Result<Json<UserEntity>, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "UserController", "find_one")?;
        AdminGuard::can_activate(&state, &headers).await?;
        UserService::get_user_by_id(&state, &id).await.map(Json)
    }

    pub async fn delete_forever(
        State(state): State<AppState>,
        headers: HeaderMap,
        Path(id): Path<String>,
    ) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "UserController", "delete_forever")?;
        let actor = AdminGuard::can_activate(&state, &headers).await?;
        if actor.id == id {
            return Err(http_error(
                StatusCode::FORBIDDEN,
                "Invalid request parameters.",
            ));
        }
        UserService::delete_forever(&state, &id)
            .await
            .map(|deleted| Json(json!(deleted)))
    }
}

fn validate_dto(result: Result<(), String>) -> Result<(), (StatusCode, Json<Value>)> {
    result.map_err(|message| http_error(StatusCode::BAD_REQUEST, message))
}
