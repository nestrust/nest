pub mod dtos;
pub mod entities;
pub mod guards;
pub mod password_hasher;
pub mod user_controller;
pub mod user_service;

use axum::Router;
use axum::routing::{delete, get, patch};
use nest::common::decorators::Module;
use nest::core::metadata::{InjectionToken, MetadataRegistry, ModuleId, ModuleMetadata};

use crate::app_module::AppState;
use crate::user::guards::AdminGuard;
use crate::user::user_controller::UserController;

pub struct UserModule;

impl UserModule {
    pub fn metadata() -> ModuleMetadata {
        Module::new()
            .with_provider(UserService::provider())
            .with_provider(AdminGuard::provider())
            .with_controller(UserController::controller())
            .with_export(InjectionToken::of::<UserService>())
            .metadata_for(ModuleId::of::<Self>())
    }

    pub fn register_metadata(registry: &mut MetadataRegistry) {
        registry.register_module(Self::metadata());
        for route in UserController::routes_metadata() {
            registry.register_route(route);
        }
    }

    pub fn routes() -> Router<AppState> {
        Router::new()
            .route("/users", get(UserController::find_all))
            .route("/users/profile", get(UserController::profile))
            .route("/users/profile", patch(UserController::update_profile))
            .route("/users/{id}", get(UserController::find_one))
            .route(
                "/users/{id}/forever",
                delete(UserController::delete_forever),
            )
    }
}

pub use dtos::AuthUser;
pub use password_hasher::PasswordHasher;
pub use user_service::UserService;
