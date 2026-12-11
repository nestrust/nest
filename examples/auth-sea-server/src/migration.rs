use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement};

use crate::user::PasswordHasher;

pub struct AuthUserMigration;

impl AuthUserMigration {
    pub async fn up(database: &DatabaseConnection) -> Result<(), sea_orm::DbErr> {
        for sql in [
            r#"CREATE EXTENSION IF NOT EXISTS "pgcrypto""#,
            r#"CREATE TABLE IF NOT EXISTS "user" (
                id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
                email TEXT NOT NULL UNIQUE,
                phone TEXT UNIQUE NULL,
                password TEXT NULL,
                salt TEXT NULL,
                registration_method TEXT NOT NULL DEFAULT 'email',
                is_active BOOLEAN NOT NULL DEFAULT false,
                is_banned BOOLEAN NOT NULL DEFAULT false,
                is_admin BOOLEAN NOT NULL DEFAULT false,
                social_id TEXT NULL UNIQUE,
                avatar_id UUID NULL,
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                deleted_at TIMESTAMPTZ NULL
            )"#,
            r#"CREATE INDEX IF NOT EXISTS idx_user_is_active ON "user"(is_active)"#,
            r#"CREATE INDEX IF NOT EXISTS idx_user_is_banned ON "user"(is_banned)"#,
            r#"CREATE INDEX IF NOT EXISTS idx_user_is_admin ON "user"(is_admin)"#,
            r#"CREATE INDEX IF NOT EXISTS idx_user_registration_method ON "user"(registration_method)"#,
            r#"CREATE TABLE IF NOT EXISTS user_detail (
                id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
                user_id UUID NOT NULL UNIQUE REFERENCES "user"(id) ON DELETE CASCADE,
                first_name TEXT NULL,
                last_name TEXT NULL,
                display_name TEXT NULL,
                gender TEXT NULL,
                is_alert BOOLEAN NOT NULL DEFAULT false,
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            )"#,
            r#"CREATE TABLE IF NOT EXISTS user_device (
                id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
                user_id UUID NOT NULL REFERENCES "user"(id) ON DELETE CASCADE,
                access_token TEXT NULL,
                refresh_token TEXT NULL,
                ua TEXT NOT NULL,
                ip VARCHAR NOT NULL,
                others JSONB NULL,
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                CONSTRAINT uq_user_device_ip_ua_user UNIQUE (ip, ua, user_id)
            )"#,
            r#"CREATE TABLE IF NOT EXISTS role (
                id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
                name TEXT NOT NULL UNIQUE
            )"#,
            r#"CREATE TABLE IF NOT EXISTS permission (
                id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
                code TEXT NOT NULL UNIQUE
            )"#,
            r#"CREATE TABLE IF NOT EXISTS user_role (
                user_id UUID NOT NULL REFERENCES "user"(id) ON DELETE CASCADE,
                role_id UUID NOT NULL REFERENCES role(id) ON DELETE CASCADE,
                PRIMARY KEY (user_id, role_id)
            )"#,
            r#"CREATE TABLE IF NOT EXISTS role_permission (
                role_id UUID NOT NULL REFERENCES role(id) ON DELETE CASCADE,
                permission_id UUID NOT NULL REFERENCES permission(id) ON DELETE CASCADE,
                PRIMARY KEY (role_id, permission_id)
            )"#,
        ] {
            database
                .execute(Statement::from_string(DbBackend::Postgres, sql.to_string()))
                .await?;
        }

        seed_auth_user(database).await
    }
}

async fn seed_auth_user(database: &DatabaseConnection) -> Result<(), sea_orm::DbErr> {
    let salt = "nestrs-seed-salt";
    let password = PasswordHasher::hash("Password@123", salt);
    database
        .execute(Statement::from_sql_and_values(
            DbBackend::Postgres,
            r#"INSERT INTO "user" (email, password, salt, registration_method, is_active, is_admin)
               VALUES ($1, $2, $3, 'email', true, true)
               ON CONFLICT (email) DO UPDATE SET
                 password = EXCLUDED.password,
                 salt = EXCLUDED.salt,
                 is_active = true,
                 is_admin = true,
                 updated_at = NOW()"#,
            ["sysadmin@iscssoft.com".into(), password.into(), salt.into()],
        ))
        .await?;
    database
        .execute(Statement::from_string(
            DbBackend::Postgres,
            r#"INSERT INTO role (name) VALUES ('super-admin') ON CONFLICT (name) DO NOTHING"#
                .to_string(),
        ))
        .await?;
    database
        .execute(Statement::from_string(
            DbBackend::Postgres,
            r#"INSERT INTO user_role (user_id, role_id)
               SELECT u.id, r.id FROM "user" u, role r
               WHERE u.email = 'sysadmin@iscssoft.com' AND r.name = 'super-admin'
               ON CONFLICT DO NOTHING"#
                .to_string(),
        ))
        .await?;
    Ok(())
}
