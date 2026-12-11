pub mod auth_controller;
pub mod auth_service;
pub mod dtos;
pub mod guards;

use axum::Router;
use axum::routing::{get, patch, post};
use jwt::{JwtModuleOptions, JwtService};

use crate::app_module::AppState;
use crate::auth::auth_controller::AuthController;

pub struct AuthModule {
    pub jwt_service: JwtService,
}

impl AuthModule {
    pub fn register(secret: String) -> Self {
        Self {
            jwt_service: JwtService::new(JwtModuleOptions {
                secret: Some(secret.into()),
                ..Default::default()
            }),
        }
    }

    pub fn routes() -> Router<AppState> {
        Router::new()
            .route("/auth/login/{mode}", post(AuthController::login))
            .route("/auth/logout", post(AuthController::logout))
            .route("/auth/tokens/{mode}", patch(AuthController::refresh_token))
            .route("/auth/register/email", post(AuthController::register_email))
            .route(
                "/auth/email/get-verification-token",
                post(AuthController::get_verification_token),
            )
            .route("/auth/email/active", post(AuthController::active_email))
            .route(
                "/auth/password/forgot",
                post(AuthController::forgot_password),
            )
            .route(
                "/auth/password/reset",
                patch(AuthController::reset_password),
            )
            .route(
                "/auth/password/change",
                patch(AuthController::change_password),
            )
            .route("/auth/tokens/check", get(AuthController::check))
    }
}

pub use guards::JwtAuthGuard;
pub use guards::RateLimitGuard;
