use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router, extract::Path, extract::State};
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::app_module::{AppState, database, http_error};
use crate::auth::{JwtAuthGuard, RateLimitGuard};

pub struct PhotosModule;

impl PhotosModule {
    pub fn routes() -> Router<AppState> {
        Router::new()
            .route("/photos", get(PhotosController::find_all))
            .route("/photos", post(PhotosController::create))
            .route("/photos/{id}", get(PhotosController::find_one))
    }
}

#[derive(Debug, Deserialize)]
struct CreatePhotoDto {
    name: String,
}

#[derive(Debug, Serialize)]
struct PhotoEntity {
    id: i32,
    name: String,
}

struct PhotosController;

impl PhotosController {
    async fn create(
        State(state): State<AppState>,
        headers: HeaderMap,
        Json(payload): Json<CreatePhotoDto>,
    ) -> Result<Json<PhotoEntity>, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "PhotosController", "create")?;
        JwtAuthGuard::can_activate(&state, &headers)?;
        PhotosService::create(&state, payload).await.map(Json)
    }

    async fn find_all(
        State(state): State<AppState>,
        headers: HeaderMap,
    ) -> Result<Json<Vec<PhotoEntity>>, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "PhotosController", "find_all")?;
        JwtAuthGuard::can_activate(&state, &headers)?;
        PhotosService::find_all(&state).await.map(Json)
    }

    async fn find_one(
        State(state): State<AppState>,
        headers: HeaderMap,
        Path(id): Path<i32>,
    ) -> Result<Json<PhotoEntity>, (StatusCode, Json<Value>)> {
        RateLimitGuard::can_activate(&state, "PhotosController", "find_one")?;
        JwtAuthGuard::can_activate(&state, &headers)?;
        PhotosService::find_one(&state, id).await.map(Json)
    }
}

struct PhotosService;

impl PhotosService {
    async fn create(
        state: &AppState,
        payload: CreatePhotoDto,
    ) -> Result<PhotoEntity, (StatusCode, Json<Value>)> {
        let database = database(state)?;
        let row = database
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "INSERT INTO nestrs_example_photos (name) VALUES ($1) RETURNING id, name",
                [payload.name.into()],
            ))
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?
            .ok_or_else(|| http_error(StatusCode::INTERNAL_SERVER_ERROR, "insert returned no row"))?;
        row_to_photo(row)
    }

    async fn find_all(state: &AppState) -> Result<Vec<PhotoEntity>, (StatusCode, Json<Value>)> {
        let database = database(state)?;
        let rows = database
            .query_all(Statement::from_string(
                DbBackend::Postgres,
                "SELECT id, name FROM nestrs_example_photos ORDER BY id DESC LIMIT 25".to_string(),
            ))
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;

        rows.into_iter().map(row_to_photo).collect()
    }

    async fn find_one(
        state: &AppState,
        id: i32,
    ) -> Result<PhotoEntity, (StatusCode, Json<Value>)> {
        let database = database(state)?;
        let row = database
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "SELECT id, name FROM nestrs_example_photos WHERE id = $1",
                [id.into()],
            ))
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?
            .ok_or_else(|| http_error(StatusCode::NOT_FOUND, "photo not found"))?;
        row_to_photo(row)
    }
}

fn row_to_photo(row: sea_orm::QueryResult) -> Result<PhotoEntity, (StatusCode, Json<Value>)> {
    Ok(PhotoEntity {
        id: row
            .try_get("", "id")
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?,
        name: row
            .try_get("", "name")
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?,
    })
}

