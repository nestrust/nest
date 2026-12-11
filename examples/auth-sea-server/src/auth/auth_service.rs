use axum::Json;
use axum::http::StatusCode;
use nest::common::decorators::Injectable;
use nest::core::metadata::{DependencyMetadata, InjectionToken, ProviderMetadata};
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use serde_json::{Value, json};

use crate::app_module::{AppState, database, http_error};
use crate::auth::dtos::{RegisterByEmailRequestDto, TokenResponseDto};
use crate::user::{AuthUser, PasswordHasher, UserService};

pub struct AuthService;

impl AuthService {
    pub fn provider() -> ProviderMetadata {
        Injectable::new()
            .metadata_for(InjectionToken::of::<Self>())
            .with_dependency(DependencyMetadata::required(InjectionToken::of::<
                UserService,
            >()))
    }

    pub async fn login(
        state: &AppState,
        user: &AuthUser,
        ua: &str,
        ip: &str,
    ) -> Result<TokenResponseDto, (StatusCode, Json<Value>)> {
        if user.is_banned {
            return Err(http_error(StatusCode::FORBIDDEN, "user is banned"));
        }
        let tokens = Self::generate_tokens(state, user)?;
        Self::upsert_device(state, user, ua, ip, &tokens).await?;
        state
            .events
            .emit_single(
                "auth.login",
                json!({"email": user.email, "ip": ip, "ua": ua}),
            )
            .ok();
        Ok(tokens)
    }

    pub async fn logout(
        state: &AppState,
        user_id: &str,
        ua: &str,
    ) -> Result<bool, (StatusCode, Json<Value>)> {
        let database = database(state)?;
        let result = database
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "UPDATE user_device SET access_token = NULL, refresh_token = NULL, updated_at = NOW()
                 WHERE user_id = $1::uuid AND ua = $2",
                [user_id.into(), ua.into()],
            ))
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn refresh_token(
        state: &AppState,
        user_id: &str,
        access_token: &str,
        refresh_token: &str,
        ua: &str,
        ip: &str,
    ) -> Result<TokenResponseDto, (StatusCode, Json<Value>)> {
        let user = UserService::find_auth_user_by_id(state, user_id)
            .await?
            .ok_or_else(|| http_error(StatusCode::BAD_REQUEST, "What are you doing?"))?;
        let database = database(state)?;
        let device = database
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "SELECT id, access_token, refresh_token FROM user_device
                 WHERE user_id = $1::uuid AND ua = $2 AND ip = $3",
                [user_id.into(), ua.into(), ip.into()],
            ))
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?
            .ok_or_else(|| http_error(StatusCode::BAD_REQUEST, "What are you doing?"))?;
        let stored_access: Option<String> = device
            .try_get("", "access_token")
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        let stored_refresh: Option<String> = device
            .try_get("", "refresh_token")
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        let salt = user
            .salt
            .as_deref()
            .ok_or_else(|| http_error(StatusCode::BAD_REQUEST, "What are you doing?"))?;
        if stored_access.as_deref() != Some(access_token)
            || stored_refresh.as_deref() != Some(&PasswordHasher::hash(refresh_token, salt))
        {
            return Err(http_error(StatusCode::BAD_REQUEST, "What are you doing?"));
        }
        let tokens = Self::generate_tokens(state, &user)?;
        Self::upsert_device(state, &user, ua, ip, &tokens).await?;
        Ok(tokens)
    }

    pub async fn register(
        state: &AppState,
        dto: RegisterByEmailRequestDto,
    ) -> Result<bool, (StatusCode, Json<Value>)> {
        let user = UserService::register_email(state, &dto.email, &dto.password).await?;
        let token = Self::issue_user_token(state, &user)?;
        state
            .events
            .emit_single(
                "auth.registered",
                json!({"email": dto.email, "token": token}),
            )
            .ok();
        Ok(true)
    }

    pub async fn get_verification_token(
        state: &AppState,
        email: &str,
    ) -> Result<bool, (StatusCode, Json<Value>)> {
        if let Some(user) = UserService::find_auth_user_by_email(state, email).await?
            && !user.is_active
        {
            let token = Self::issue_user_token(state, &user)?;
            state
                .events
                .emit_single(
                    "auth.verification_requested",
                    json!({"email": email, "token": token}),
                )
                .ok();
        }
        Ok(true)
    }

    pub async fn forgot_password(
        state: &AppState,
        email: &str,
    ) -> Result<bool, (StatusCode, Json<Value>)> {
        if let Some(user) = UserService::find_auth_user_by_email(state, email).await?
            && user.is_active
        {
            let token = Self::issue_user_token(state, &user)?;
            state
                .events
                .emit_single(
                    "auth.forgot_password",
                    json!({"email": email, "token": token}),
                )
                .ok();
        }
        Ok(true)
    }

    pub async fn force_password_reset(
        state: &AppState,
        user_id: &str,
        password: &str,
    ) -> Result<bool, (StatusCode, Json<Value>)> {
        let database = database(state)?;
        let salt = uuid::Uuid::new_v4().to_string();
        let password_hash = PasswordHasher::hash(password, &salt);
        let result = database
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                r#"UPDATE "user" SET password = $1, salt = $2, updated_at = NOW() WHERE id = $3::uuid"#,
                [password_hash.into(), salt.into(), user_id.into()],
            ))
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        Ok(result.rows_affected() > 0)
    }

    fn generate_tokens(
        state: &AppState,
        user: &AuthUser,
    ) -> Result<TokenResponseDto, (StatusCode, Json<Value>)> {
        let payload = json!({
            "id": user.id,
            "email": user.email,
            "isAdmin": user.is_admin
        });
        let access_token = state
            .jwt
            .sign(payload.clone(), None)
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        let refresh_token = state
            .jwt
            .sign(json!({"id": user.id, "typ": "refresh"}), None)
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        Ok(TokenResponseDto {
            access_token,
            refresh_token: Some(refresh_token),
        })
    }

    fn issue_user_token(
        state: &AppState,
        user: &AuthUser,
    ) -> Result<String, (StatusCode, Json<Value>)> {
        state
            .jwt
            .sign(json!({ "id": user.id, "email": user.email }), None)
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))
    }

    async fn upsert_device(
        state: &AppState,
        user: &AuthUser,
        ua: &str,
        ip: &str,
        tokens: &TokenResponseDto,
    ) -> Result<(), (StatusCode, Json<Value>)> {
        let database = database(state)?;
        let salt = user
            .salt
            .as_deref()
            .ok_or_else(|| http_error(StatusCode::INTERNAL_SERVER_ERROR, "user salt is missing"))?;
        let refresh_token = tokens.refresh_token.as_deref().ok_or_else(|| {
            http_error(StatusCode::INTERNAL_SERVER_ERROR, "refresh token missing")
        })?;
        let hashed_refresh = PasswordHasher::hash(refresh_token, salt);
        database
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "INSERT INTO user_device (user_id, access_token, refresh_token, ua, ip)
                 VALUES ($1::uuid, $2, $3, $4, $5)
                 ON CONFLICT (ip, ua, user_id) DO UPDATE SET
                   access_token = EXCLUDED.access_token,
                   refresh_token = EXCLUDED.refresh_token,
                   updated_at = NOW()",
                [
                    user.id.as_str().into(),
                    tokens.access_token.as_str().into(),
                    hashed_refresh.into(),
                    ua.into(),
                    ip.into(),
                ],
            ))
            .await
            .map_err(|err| http_error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
        Ok(())
    }
}
