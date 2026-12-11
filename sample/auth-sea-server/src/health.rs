use axum::Json;
use axum::routing::get;
use axum::{Router, extract::State};
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use serde_json::{Value, json};

use crate::app_module::AppState;

pub struct HealthModule;

impl HealthModule {
    pub fn routes() -> Router<AppState> {
        Router::new()
            .route("/", get(HealthController::index))
            .route("/health", get(HealthController::check))
    }
}

struct HealthController;

impl HealthController {
    async fn index() -> Json<Value> {
        Json(json!({
            "service": "nestrs Nest-style auth/user + sea example",
            "routes": ["/docs", "/docs-json", "/docs-yaml", "/health", "/smoke", "/auth/login/json", "/auth/register/email", "/auth/tokens/check", "/users/profile"]
        }))
    }

    async fn check(State(state): State<AppState>) -> Json<Value> {
        let database = match state.database.as_ref() {
            Some(database) => match database
                .query_one(Statement::from_string(
                    DbBackend::Postgres,
                    "SELECT 1 AS ok".to_string(),
                ))
                .await
            {
                Ok(Some(_)) => "up",
                _ => "error",
            },
            None => "unavailable",
        };

        Json(json!({
            "status": "ok",
            "database": database,
            "jwt": "configured",
            "cache": "ready"
        }))
    }
}
