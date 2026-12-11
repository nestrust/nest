use axum::Json;
use axum::http::StatusCode;
use nest::common::decorators::Injectable;
use nest::core::metadata::{InjectionToken, ProviderMetadata};
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::Set,
    ColumnTrait, ConnectionTrait, DbBackend, EntityTrait, IntoActiveModel, QueryFilter, QueryOrder,
    QueryResult, QuerySelect, Statement,
    sea_query::{Alias, Expr},
};
use serde_json::Value;
use uuid::Uuid;

use crate::app_module::{AppState, database, http_error};
use crate::user::dtos::UpdateUserDetailDto;
use crate::user::dtos::{
    AuthUser, RoleRefDto, UpdatePublicUserDto, UserDetailDto, UserDeviceDto, UserEntity,
};
use crate::user::entities::user as user_entity;
use crate::user::entities::user_detail as user_detail_entity;
use crate::user::entities::user_device as user_device_entity;
use crate::user::password_hasher::PasswordHasher;

pub struct UserService;

impl UserService {
    pub fn provider() -> ProviderMetadata {
        Injectable::new().metadata_for(InjectionToken::of::<Self>())
    }

    pub async fn validate_login(
        state: &AppState,
        email: &str,
        password: &str,
    ) -> Result<Option<AuthUser>, (StatusCode, Json<Value>)> {
        let Some(user) = Self::find_auth_user_by_email(state, email).await? else {
            return Ok(None);
        };
        let Some(stored_password) = &user.password else {
            return Ok(None);
        };
        let Some(salt) = &user.salt else {
            return Ok(None);
        };
        if PasswordHasher::verify(password, salt, stored_password) {
            Ok(Some(user))
        } else {
            Ok(None)
        }
    }

    pub async fn register_email(
        state: &AppState,
        email: &str,
        password: &str,
    ) -> Result<AuthUser, (StatusCode, Json<Value>)> {
        let database = database(state)?;
        let salt = Uuid::new_v4().to_string();
        let password_hash = PasswordHasher::hash(password, &salt);
        let model = user_entity::ActiveModel {
            id: Set(Uuid::new_v4()),
            email: Set(email.to_string()),
            password: Set(Some(password_hash)),
            salt: Set(Some(salt)),
            registration_method: Set("email".to_string()),
            is_active: Set(false),
            is_banned: Set(false),
            is_admin: Set(false),
            ..Default::default()
        }
        .insert(database)
        .await
        .map_err(|err| {
            if err.to_string().contains("duplicate") {
                http_error(StatusCode::CONFLICT, "Conflict")
            } else {
                http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
            }
        })?;
        Ok(model_to_auth_user(model))
    }

    pub async fn activate_email(
        state: &AppState,
        user_id: &str,
    ) -> Result<bool, (StatusCode, Json<Value>)> {
        let database = database(state)?;
        let result = database
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                r#"UPDATE "user" SET is_active = true, updated_at = NOW() WHERE id = $1::uuid"#,
                [user_id.into()],
            ))
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn change_password(
        state: &AppState,
        user_id: &str,
        current_password: &str,
        new_password: &str,
    ) -> Result<bool, (StatusCode, Json<Value>)> {
        let user = Self::find_auth_user_by_id(state, user_id)
            .await?
            .ok_or_else(|| http_error(StatusCode::NOT_FOUND, "Not found"))?;
        let Some(password) = user.password else {
            return Err(http_error(
                StatusCode::BAD_REQUEST,
                "Invalid current password",
            ));
        };
        let Some(salt) = user.salt else {
            return Err(http_error(
                StatusCode::BAD_REQUEST,
                "Invalid current password",
            ));
        };
        if !PasswordHasher::verify(current_password, &salt, &password) {
            return Err(http_error(
                StatusCode::BAD_REQUEST,
                "Invalid current password",
            ));
        }
        let new_salt = Uuid::new_v4().to_string();
        let new_password_hash = PasswordHasher::hash(new_password, &new_salt);
        let database = database(state)?;
        let result = database
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                r#"UPDATE "user" SET password = $1, salt = $2, updated_at = NOW() WHERE id = $3::uuid"#,
                [new_password_hash.into(), new_salt.into(), user_id.into()],
            ))
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn get_profile(
        state: &AppState,
        user_id: &str,
    ) -> Result<UserEntity, (StatusCode, Json<Value>)> {
        let user = Self::get_user_by_id(state, user_id).await?;
        if !user.is_active {
            return Err(http_error(StatusCode::UNAUTHORIZED, "inactive user"));
        }
        Ok(user)
    }

    pub async fn update_profile(
        state: &AppState,
        user_id: &str,
        profile: UpdatePublicUserDto,
    ) -> Result<UserEntity, (StatusCode, Json<Value>)> {
        let database = database(state)?;
        if let Some(phone) = profile.phone {
            database
                .execute(Statement::from_sql_and_values(
                    DbBackend::Postgres,
                    r#"UPDATE "user" SET phone = $1, avatar_id = COALESCE($2::uuid, avatar_id), updated_at = NOW()
                       WHERE id = $3::uuid"#,
                    [phone.into(), profile.avatar_id.clone().into(), user_id.into()],
                ))
                .await
                .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        } else if let Some(avatar_id) = profile.avatar_id {
            database
                .execute(Statement::from_sql_and_values(
                    DbBackend::Postgres,
                    r#"UPDATE "user" SET avatar_id = $1::uuid, updated_at = NOW() WHERE id = $2::uuid"#,
                    [avatar_id.into(), user_id.into()],
                ))
                .await
                .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        }
        if let Some(detail) = profile.detail {
            Self::save_user_detail(database, parse_uuid(user_id)?, detail).await?;
        }
        Self::get_user_by_id(state, user_id).await
    }

    pub async fn find_all(state: &AppState) -> Result<Vec<UserEntity>, (StatusCode, Json<Value>)> {
        let database = database(state)?;
        let models = user_entity::Entity::find()
            .filter(not_deleted())
            .order_by_desc(user_entity::Column::Id)
            .limit(50)
            .all(database)
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        let mut users = Vec::with_capacity(models.len());
        for model in models {
            users.push(Self::hydrate_user(state, model).await?);
        }
        Ok(users)
    }

    pub async fn get_user_by_id(
        state: &AppState,
        id: &str,
    ) -> Result<UserEntity, (StatusCode, Json<Value>)> {
        let database = database(state)?;
        let id = parse_uuid(id)?;
        let model = user_entity::Entity::find_by_id(id)
            .filter(not_deleted())
            .one(database)
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?
            .ok_or_else(|| http_error(StatusCode::NOT_FOUND, "Not found"))?;
        Self::hydrate_user(state, model).await
    }

    pub async fn delete_forever(
        state: &AppState,
        id: &str,
    ) -> Result<bool, (StatusCode, Json<Value>)> {
        let database = database(state)?;
        let result = user_entity::Entity::delete_by_id(parse_uuid(id)?)
            .exec(database)
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        Ok(result.rows_affected > 0)
    }

    pub async fn find_auth_user_by_email(
        state: &AppState,
        email: &str,
    ) -> Result<Option<AuthUser>, (StatusCode, Json<Value>)> {
        let database = database(state)?;
        let model = user_entity::Entity::find()
            .filter(user_entity::Column::Email.eq(email))
            .filter(not_deleted())
            .one(database)
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        Ok(model.map(model_to_auth_user))
    }

    pub async fn find_auth_user_by_id(
        state: &AppState,
        id: &str,
    ) -> Result<Option<AuthUser>, (StatusCode, Json<Value>)> {
        let database = database(state)?;
        let model = user_entity::Entity::find_by_id(parse_uuid(id)?)
            .filter(not_deleted())
            .one(database)
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        Ok(model.map(model_to_auth_user))
    }

    async fn hydrate_user(
        state: &AppState,
        model: user_entity::Model,
    ) -> Result<UserEntity, (StatusCode, Json<Value>)> {
        let database = database(state)?;
        let detail = user_detail_entity::Entity::find()
            .filter(user_detail_entity::Column::UserId.eq(model.id))
            .one(database)
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?
            .map(model_to_detail);
        let roles = database
            .query_all(Statement::from_sql_and_values(
                DbBackend::Postgres,
                r#"SELECT r.id, r.name FROM user_role ur
                   INNER JOIN role r ON r.id = ur.role_id
                   WHERE ur.user_id = $1::uuid
                   ORDER BY r.name"#,
                [model.id.to_string().into()],
            ))
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?
            .into_iter()
            .map(row_to_role)
            .collect::<Result<Vec<_>, _>>()?;
        let devices = user_device_entity::Entity::find()
            .filter(user_device_entity::Column::UserId.eq(model.id))
            .order_by_desc(user_device_entity::Column::Id)
            .all(database)
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?
            .into_iter()
            .map(model_to_device)
            .collect();
        Ok(UserEntity {
            id: model.id.to_string(),
            email: model.email,
            phone: model.phone,
            registration_method: model.registration_method,
            is_active: model.is_active,
            is_banned: model.is_banned,
            is_admin: model.is_admin,
            social_id: model.social_id,
            avatar_id: model.avatar_id.map(|id| id.to_string()),
            detail,
            roles,
            devices,
        })
    }

    async fn save_user_detail(
        database: &sea_orm::DatabaseConnection,
        user_id: Uuid,
        detail: UpdateUserDetailDto,
    ) -> Result<(), (StatusCode, Json<Value>)> {
        let existing = user_detail_entity::Entity::find()
            .filter(user_detail_entity::Column::UserId.eq(user_id))
            .one(database)
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;

        if let Some(model) = existing {
            let mut active = model.into_active_model();
            if let Some(first_name) = detail.first_name {
                active.first_name = Set(Some(first_name));
            }
            if let Some(last_name) = detail.last_name {
                active.last_name = Set(Some(last_name));
            }
            if let Some(display_name) = detail.display_name {
                active.display_name = Set(Some(display_name));
            }
            if let Some(gender) = detail.gender {
                active.gender = Set(Some(gender));
            }
            if let Some(is_alert) = detail.is_alert {
                active.is_alert = Set(is_alert);
            }
            active
                .update(database)
                .await
                .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        } else {
            user_detail_entity::ActiveModel {
                user_id: Set(user_id),
                first_name: Set(detail.first_name),
                last_name: Set(detail.last_name),
                display_name: Set(detail.display_name),
                gender: Set(detail.gender),
                is_alert: Set(detail.is_alert.unwrap_or(false)),
                ..Default::default()
            }
            .insert(database)
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        }

        Ok(())
    }
}

fn model_to_auth_user(model: user_entity::Model) -> AuthUser {
    AuthUser {
        id: model.id.to_string(),
        email: model.email,
        password: model.password,
        salt: model.salt,
        is_active: model.is_active,
        is_banned: model.is_banned,
        is_admin: model.is_admin,
    }
}

fn model_to_detail(model: user_detail_entity::Model) -> UserDetailDto {
    UserDetailDto {
        first_name: model.first_name,
        last_name: model.last_name,
        display_name: model.display_name,
        gender: model.gender,
        is_alert: model.is_alert,
    }
}

fn row_to_role(row: QueryResult) -> Result<RoleRefDto, (StatusCode, Json<Value>)> {
    let id: Uuid = row
        .try_get("", "id")
        .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
    Ok(RoleRefDto {
        id: id.to_string(),
        name: row
            .try_get("", "name")
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?,
    })
}

fn model_to_device(model: user_device_entity::Model) -> UserDeviceDto {
    UserDeviceDto {
        id: model.id.to_string(),
        ua: model.ua,
        ip: model.ip,
    }
}

fn parse_uuid(value: &str) -> Result<Uuid, (StatusCode, Json<Value>)> {
    Uuid::parse_str(value).map_err(|_| http_error(StatusCode::BAD_REQUEST, "invalid uuid"))
}

fn not_deleted() -> sea_orm::sea_query::SimpleExpr {
    Expr::col(Alias::new("deleted_at")).is_null()
}
