use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::{Json, extract::Path, extract::State};
use nest::common::decorators::{Controller, Route};
use nest::core::metadata::{ControllerMetadata, HandlerId, InjectionToken, RouteMetadata};
use serde_json::{Value, json};

use crate::app_module::{AppState, http_error};
use crate::auth::auth_service::AuthService;
use crate::auth::dtos::{
    ChangePasswordRequestDto, ForgotPasswordRequestDto, LoginRequestDto, RefreshTokenRequestDto,
    RegisterByEmailRequestDto, ResetPasswordRequestDto, TokenOnlyRequestDto, TokenResponseDto,
};
use crate::auth::guards::{JwtAuthGuard, RateLimitGuard, bearer_token};
use crate::user::UserService;

pub struct AuthController;

impl AuthController {
    pub fn controller() -> ControllerMetadata {
        let mut metadata = Controller::new("auth").metadata_for(InjectionToken::of::<Self>());
        metadata
            .enhancers
            .guards
            .push(InjectionToken::of::<crate::auth::guards::RateLimitGuard>());
        metadata
    }

    pub fn routes_metadata() -> Vec<RouteMetadata> {
        vec![
            Route::post("login/:mode")
                .with_status(200)
                .metadata_for(HandlerId::for_type::<Self>("login")),
            Route::post("logout")
                .with_status(200)
                .metadata_for(HandlerId::for_type::<Self>("logout")),
            Route::patch("tokens/:mode")
                .with_status(200)
                .metadata_for(HandlerId::for_type::<Self>("refresh_token")),
            Route::post("register/email")
                .with_status(200)
                .metadata_for(HandlerId::for_type::<Self>("register_email")),
            Route::post("email/get-verification-token")
                .with_status(200)
                .metadata_for(HandlerId::for_type::<Self>("get_verification_token")),
            Route::post("email/active")
                .with_status(200)
                .metadata_for(HandlerId::for_type::<Self>("active_email")),
            Route::post("password/forgot")
                .with_status(200)
                .metadata_for(HandlerId::for_type::<Self>("forgot_password")),
            Route::patch("password/reset")
                .with_status(200)
                .metadata_for(HandlerId::for_type::<Self>("reset_password")),
            Route::patch("password/change")
                .with_status(200)
                .metadata_for(HandlerId::for_type::<Self>("change_password")),
            Route::get("tokens/check")
                .with_status(200)
                .metadata_for(HandlerId::for_type::<Self>("check")),
        ]
    }

    pub async fn login(
        State(state): State<AppState>,
        headers: HeaderMap,
        Path(mode): Path<String>,
        Json(payload): Json<LoginRequestDto>,
    ) -> Result<Response, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "AuthController", "login")?;
        validate_dto(payload.validate())?;
        let ua = user_agent(&headers);
        let ip = real_ip(&headers);
        let user = UserService::validate_login(&state, &payload.email, &payload.password)
            .await?
            .ok_or_else(|| http_error(StatusCode::UNAUTHORIZED, "invalid credentials"))?;
        let tokens = AuthService::login(&state, &user, &ua, &ip).await?;
        token_response(mode, tokens)
    }

    pub async fn logout(
        State(state): State<AppState>,
        headers: HeaderMap,
    ) -> Result<Response, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "AuthController", "logout")?;
        let claims = JwtAuthGuard::can_activate(&state, &headers)?;
        let user_id = claims
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| http_error(StatusCode::UNAUTHORIZED, "invalid token payload"))?;
        let ua = user_agent(&headers);
        AuthService::logout(&state, user_id, &ua).await?;
        let mut response = Json(json!(true)).into_response();
        response.headers_mut().append(
            header::SET_COOKIE,
            HeaderValue::from_static("refreshToken=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax"),
        );
        Ok(response)
    }

    pub async fn refresh_token(
        State(state): State<AppState>,
        headers: HeaderMap,
        Path(mode): Path<String>,
        Json(payload): Json<RefreshTokenRequestDto>,
    ) -> Result<Response, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "AuthController", "refresh_token")?;
        let claims = JwtAuthGuard::can_activate(&state, &headers)?;
        let user_id = claims
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| http_error(StatusCode::UNAUTHORIZED, "invalid token payload"))?;
        let access_token = bearer_token(&headers)?;
        let refresh_token = payload
            .refresh_token
            .or_else(|| header_value(&headers, "x-refresh-token"))
            .or_else(|| cookie_value(&headers, "refreshToken"))
            .ok_or_else(|| http_error(StatusCode::BAD_REQUEST, "refresh token is required"))?;
        let ua = user_agent(&headers);
        let ip = real_ip(&headers);
        let tokens =
            AuthService::refresh_token(&state, user_id, &access_token, &refresh_token, &ua, &ip)
                .await?;
        token_response(mode, tokens)
    }

    pub async fn register_email(
        State(state): State<AppState>,
        Json(payload): Json<RegisterByEmailRequestDto>,
    ) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "AuthController", "register_email")?;
        validate_dto(payload.validate())?;
        AuthService::register(&state, payload).await?;
        Ok(Json(json!(true)))
    }

    pub async fn get_verification_token(
        State(state): State<AppState>,
        Json(payload): Json<ForgotPasswordRequestDto>,
    ) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "AuthController", "get_verification_token")?;
        validate_dto(payload.validate())?;
        AuthService::get_verification_token(&state, &payload.email).await?;
        Ok(Json(json!(true)))
    }

    pub async fn active_email(
        State(state): State<AppState>,
        Json(payload): Json<TokenOnlyRequestDto>,
    ) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "AuthController", "active_email")?;
        let claims: Value = state
            .jwt
            .verify(&payload.token, None)
            .map_err(|err| http_error(StatusCode::BAD_REQUEST, err.to_string()))?;
        let user_id = claims
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| http_error(StatusCode::BAD_REQUEST, "invalid activation token"))?;
        let result = UserService::activate_email(&state, user_id).await?;
        Ok(Json(json!(result)))
    }

    pub async fn forgot_password(
        State(state): State<AppState>,
        Json(payload): Json<ForgotPasswordRequestDto>,
    ) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "AuthController", "forgot_password")?;
        validate_dto(payload.validate())?;
        AuthService::forgot_password(&state, &payload.email).await?;
        Ok(Json(json!(true)))
    }

    pub async fn reset_password(
        State(state): State<AppState>,
        Json(payload): Json<ResetPasswordRequestDto>,
    ) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "AuthController", "reset_password")?;
        validate_dto(payload.validate())?;
        let claims: Value = state
            .jwt
            .verify(&payload.token, None)
            .map_err(|err| http_error(StatusCode::BAD_REQUEST, err.to_string()))?;
        let user_id = claims
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| http_error(StatusCode::BAD_REQUEST, "invalid reset token"))?;
        let result = AuthService::force_password_reset(&state, user_id, &payload.password).await?;
        Ok(Json(json!(result)))
    }

    pub async fn change_password(
        State(state): State<AppState>,
        headers: HeaderMap,
        Json(payload): Json<ChangePasswordRequestDto>,
    ) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "AuthController", "change_password")?;
        validate_dto(payload.validate())?;
        let claims = JwtAuthGuard::can_activate(&state, &headers)?;
        let user_id = claims
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| http_error(StatusCode::UNAUTHORIZED, "invalid token payload"))?;
        let result = UserService::change_password(
            &state,
            user_id,
            &payload.current_password,
            &payload.new_password,
        )
        .await?;
        Ok(Json(json!(result)))
    }

    pub async fn check(
        State(state): State<AppState>,
        headers: HeaderMap,
    ) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "AuthController", "check")?;
        JwtAuthGuard::can_activate(&state, &headers)?;
        Ok(Json(json!(true)))
    }
}

fn validate_dto(result: Result<(), String>) -> Result<(), (StatusCode, Json<Value>)> {
    result.map_err(|message| http_error(StatusCode::BAD_REQUEST, message))
}

fn token_response(
    mode: String,
    mut tokens: TokenResponseDto,
) -> Result<Response, (StatusCode, Json<Value>)> {
    if mode == "cookie" {
        let refresh_token = tokens.refresh_token.take().ok_or_else(|| {
            http_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "refresh token is missing",
            )
        })?;
        let mut response = Json(tokens).into_response();
        let cookie = format!("refreshToken={refresh_token}; Path=/; HttpOnly; SameSite=Lax");
        let value = HeaderValue::from_str(&cookie)
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        response.headers_mut().append(header::SET_COOKIE, value);
        Ok(response)
    } else {
        Ok(Json(tokens).into_response())
    }
}

fn user_agent(headers: &HeaderMap) -> String {
    header_value(headers, "user-agent").unwrap_or_else(|| "unknown".to_string())
}

fn real_ip(headers: &HeaderMap) -> String {
    header_value(headers, "x-real-ip")
        .or_else(|| header_value(headers, "x-forwarded-for"))
        .unwrap_or_else(|| "127.0.0.1".to_string())
}

fn header_value(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(ToOwned::to_owned)
}

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    let cookie = headers.get(header::COOKIE)?.to_str().ok()?;
    cookie.split(';').find_map(|part| {
        let (key, value) = part.trim().split_once('=')?;
        (key == name).then(|| value.to_string())
    })
}
