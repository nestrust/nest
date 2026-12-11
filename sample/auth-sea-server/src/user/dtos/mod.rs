use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use swagger::{API_MODEL_PROPERTIES, ApiProperty, ApiPropertyOptional};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserEntity {
    pub id: String,
    pub email: String,
    pub phone: Option<String>,
    pub registration_method: String,
    pub is_active: bool,
    pub is_banned: bool,
    pub is_admin: bool,
    pub social_id: Option<String>,
    pub avatar_id: Option<String>,
    pub detail: Option<UserDetailDto>,
    pub roles: Vec<RoleRefDto>,
    pub devices: Vec<UserDeviceDto>,
}

impl UserEntity {
    pub fn register_transformer_metadata() {
        expose::<Self>(&[
            "id",
            "email",
            "phone",
            "registration_method",
            "is_active",
            "is_banned",
            "is_admin",
            "social_id",
            "avatar_id",
            "detail",
            "roles",
            "devices",
        ]);
    }

    pub fn schema() -> Value {
        object_schema(
            &[],
            [
                (
                    "id",
                    required_property(json!({ "type": "string", "format": "uuid" })),
                ),
                (
                    "email",
                    required_property(json!({ "type": "string", "format": "email" })),
                ),
                (
                    "phone",
                    optional_property(json!({ "type": "string", "nullable": true })),
                ),
                (
                    "registration_method",
                    required_property(json!({ "type": "string", "example": "email" })),
                ),
                ("is_active", required_property(json!({ "type": "boolean" }))),
                ("is_banned", required_property(json!({ "type": "boolean" }))),
                ("is_admin", required_property(json!({ "type": "boolean" }))),
                (
                    "social_id",
                    optional_property(json!({ "type": "string", "nullable": true })),
                ),
                (
                    "avatar_id",
                    optional_property(
                        json!({ "type": "string", "format": "uuid", "nullable": true }),
                    ),
                ),
                (
                    "detail",
                    optional_property(json!({ "$ref": "#/components/schemas/UserDetailDto" })),
                ),
                (
                    "roles",
                    required_property(json!({
                        "type": "array",
                        "items": { "$ref": "#/components/schemas/RoleRefDto" }
                    })),
                ),
                (
                    "devices",
                    required_property(json!({
                        "type": "array",
                        "items": { "$ref": "#/components/schemas/UserDeviceDto" }
                    })),
                ),
            ],
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserDetailDto {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub display_name: Option<String>,
    pub gender: Option<String>,
    pub is_alert: bool,
}

impl UserDetailDto {
    pub fn register_transformer_metadata() {
        expose::<Self>(&[
            "first_name",
            "last_name",
            "display_name",
            "gender",
            "is_alert",
        ]);
    }

    pub fn schema() -> Value {
        object_schema(
            &[],
            [
                (
                    "first_name",
                    optional_property(json!({ "type": "string", "nullable": true })),
                ),
                (
                    "last_name",
                    optional_property(json!({ "type": "string", "nullable": true })),
                ),
                (
                    "display_name",
                    optional_property(json!({ "type": "string", "nullable": true })),
                ),
                (
                    "gender",
                    optional_property(json!({ "type": "string", "nullable": true })),
                ),
                ("is_alert", required_property(json!({ "type": "boolean" }))),
            ],
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleRefDto {
    pub id: String,
    pub name: String,
}

impl RoleRefDto {
    pub fn register_transformer_metadata() {
        expose::<Self>(&["id", "name"]);
    }

    pub fn schema() -> Value {
        object_schema(
            &[],
            [
                (
                    "id",
                    required_property(json!({ "type": "string", "format": "uuid" })),
                ),
                ("name", required_property(json!({ "type": "string" }))),
            ],
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserDeviceDto {
    pub id: String,
    pub ua: String,
    pub ip: String,
}

impl UserDeviceDto {
    pub fn register_transformer_metadata() {
        expose::<Self>(&["id", "ua", "ip"]);
    }

    pub fn schema() -> Value {
        object_schema(
            &[],
            [
                (
                    "id",
                    required_property(json!({ "type": "string", "format": "uuid" })),
                ),
                ("ua", required_property(json!({ "type": "string" }))),
                ("ip", required_property(json!({ "type": "string" }))),
            ],
        )
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdatePublicUserDto {
    pub avatar_id: Option<String>,
    pub phone: Option<String>,
    pub detail: Option<UpdateUserDetailDto>,
}

impl UpdatePublicUserDto {
    pub fn validate(&self) -> Result<(), String> {
        validate_optional_uuid("avatar_id", self.avatar_id.as_deref())?;
        validate_optional_string("phone", self.phone.as_deref())?;
        if let Some(detail) = &self.detail {
            detail.validate()?;
        }
        Ok(())
    }

    pub fn schema() -> Value {
        object_schema(
            &[],
            [
                (
                    "avatar_id",
                    optional_property(
                        json!({ "type": "string", "format": "uuid", "nullable": true }),
                    ),
                ),
                (
                    "phone",
                    optional_property(json!({ "type": "string", "nullable": true })),
                ),
                (
                    "detail",
                    optional_property(
                        json!({ "$ref": "#/components/schemas/UpdateUserDetailDto" }),
                    ),
                ),
            ],
        )
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateUserDetailDto {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub display_name: Option<String>,
    pub gender: Option<String>,
    pub is_alert: Option<bool>,
}

impl UpdateUserDetailDto {
    pub fn validate(&self) -> Result<(), String> {
        validate_optional_string("first_name", self.first_name.as_deref())?;
        validate_optional_string("last_name", self.last_name.as_deref())?;
        validate_optional_string("display_name", self.display_name.as_deref())?;
        validate_optional_string("gender", self.gender.as_deref())?;
        Ok(())
    }

    pub fn schema() -> Value {
        object_schema(
            &[],
            [
                (
                    "first_name",
                    optional_property(json!({ "type": "string", "nullable": true })),
                ),
                (
                    "last_name",
                    optional_property(json!({ "type": "string", "nullable": true })),
                ),
                (
                    "display_name",
                    optional_property(json!({ "type": "string", "nullable": true })),
                ),
                (
                    "gender",
                    optional_property(json!({ "type": "string", "nullable": true })),
                ),
                (
                    "is_alert",
                    optional_property(json!({ "type": "boolean", "nullable": true })),
                ),
            ],
        )
    }
}

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: String,
    pub email: String,
    pub password: Option<String>,
    pub salt: Option<String>,
    pub is_active: bool,
    pub is_banned: bool,
    pub is_admin: bool,
}

fn expose<T: 'static>(fields: &[&str]) {
    for field in fields {
        class_transformer::Expose(
            std::any::type_name::<T>(),
            Some(*field),
            class_transformer::ExposeOptions::default(),
        );
    }
}

fn validate_optional_string(field: &str, value: Option<&str>) -> Result<(), String> {
    if let Some(value) = value {
        let value = json!(value);
        if !class_validator::validate_named("isString", &value) {
            return Err(format!("{field} must be a string"));
        }
    }
    Ok(())
}

fn validate_optional_uuid(field: &str, value: Option<&str>) -> Result<(), String> {
    if let Some(value) = value {
        let value = json!(value);
        if !class_validator::validate_named("isUUID", &value) {
            return Err(format!("{field} must be a uuid"));
        }
    }
    Ok(())
}

fn object_schema<const N: usize>(required: &[&str], properties: [(&str, Value); N]) -> Value {
    let properties = properties
        .into_iter()
        .map(|(name, property)| (name.to_string(), property))
        .collect::<serde_json::Map<_, _>>();

    json!({
        "type": "object",
        "required": required,
        "properties": properties
    })
}

fn required_property(options: Value) -> Value {
    property_options(ApiProperty(Some(options)))
}

fn optional_property(options: Value) -> Value {
    property_options(ApiPropertyOptional(Some(options)))
}

fn property_options(metadata: Value) -> Value {
    metadata
        .get(API_MODEL_PROPERTIES)
        .cloned()
        .unwrap_or_else(|| json!({}))
}
