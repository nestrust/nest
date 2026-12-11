pub mod auth_controller;
pub mod auth_service;
pub mod dtos;
pub mod guards;

use axum::Router;
use axum::routing::{get, patch, post};
use jwt::{JwtModuleOptions, JwtService};
use nest::common::decorators::Module;
use nest::core::metadata::{InjectionToken, MetadataRegistry, ModuleId, ModuleMetadata};

use crate::app_module::AppState;
use crate::auth::auth_controller::AuthController;
use crate::auth::auth_service::AuthService;

pub struct AuthModule {
    pub jwt_service: JwtService,
}

impl AuthModule {
    pub fn metadata() -> ModuleMetadata {
        Module::new()
            .with_import(ModuleId::of::<crate::user::UserModule>())
            .with_provider(AuthService::provider())
            .with_provider(guards::JwtAuthGuard::provider())
            .with_provider(guards::RateLimitGuard::provider())
            .with_controller(AuthController::controller())
            .with_export(InjectionToken::of::<AuthService>())
            .metadata_for(ModuleId::of::<Self>())
    }

    pub fn register_metadata(registry: &mut MetadataRegistry) {
        registry.register_module(Self::metadata());
        for route in AuthController::routes_metadata() {
            registry.register_route(route);
        }
    }

    pub fn register(secret: String) -> Self {
        let _jwt_module = jwt::JwtModule::register(JwtModuleOptions {
            secret: Some(secret.clone().into()),
            global: true,
            ..Default::default()
        });
        let _passport_module = passport::PassportModule::register(passport::AuthModuleOptions {
            defaultStrategy: Some(passport::AuthStrategyType::One("jwt".to_string())),
            ..Default::default()
        });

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
