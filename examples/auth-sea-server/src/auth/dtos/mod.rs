use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use swagger::{API_MODEL_PROPERTIES, ApiProperty, ApiPropertyOptional};

#[derive(Debug, Deserialize)]
pub struct LoginRequestDto {
    pub email: String,
    pub password: String,
}

impl LoginRequestDto {
    pub fn validate(&self) -> Result<(), String> {
        validate_email_without_plus("email", &self.email)?;
        validate_password("password", &self.password)?;
        Ok(())
    }

    pub fn schema() -> Value {
        object_schema(
            &["email", "password"],
            [
                (
                    "email",
                    required_property(json!({
                        "type": "string",
                        "format": "email",
                        "example": "sysadmin@iscssoft.com"
                    })),
                ),
                (
                    "password",
                    required_property(json!({
                        "type": "string",
                        "format": "password",
                        "minLength": 8,
                        "example": "Password@123"
                    })),
                ),
            ],
        )
    }
}

#[derive(Debug, Deserialize)]
pub struct RegisterByEmailRequestDto {
    pub email: String,
    pub password: String,
    pub confirm_password: String,
}

impl RegisterByEmailRequestDto {
    pub fn validate(&self) -> Result<(), String> {
        validate_email_without_plus("email", &self.email)?;
        validate_password("password", &self.password)?;
        validate_password("confirm_password", &self.confirm_password)?;
        if self.password != self.confirm_password {
            return Err("Confirm password does not match password".to_string());
        }
        Ok(())
    }

    pub fn schema() -> Value {
        object_schema(
            &["email", "password", "confirm_password"],
            [
                (
                    "email",
                    required_property(json!({
                        "type": "string",
                        "format": "email",
                        "example": "user@example.com"
                    })),
                ),
                (
                    "password",
                    required_property(json!({
                        "type": "string",
                        "format": "password",
                        "minLength": 8,
                        "maxLength": 50,
                        "example": "Password1!"
                    })),
                ),
                (
                    "confirm_password",
                    required_property(json!({
                        "type": "string",
                        "format": "password",
                        "minLength": 8,
                        "maxLength": 50,
                        "example": "Password1!"
                    })),
                ),
            ],
        )
    }
}

#[derive(Debug, Deserialize)]
pub struct TokenOnlyRequestDto {
    pub token: String,
}

impl TokenOnlyRequestDto {
    pub fn schema() -> Value {
        object_schema(
            &["token"],
            [("token", required_property(json!({ "type": "string" })))],
        )
    }
}

#[derive(Debug, Deserialize)]
pub struct ForgotPasswordRequestDto {
    pub email: String,
}

impl ForgotPasswordRequestDto {
    pub fn validate(&self) -> Result<(), String> {
        validate_email_without_plus("email", &self.email)
    }

    pub fn schema() -> Value {
        object_schema(
            &["email"],
            [(
                "email",
                required_property(json!({
                    "type": "string",
                    "format": "email",
                    "example": "sysadmin@iscssoft.com"
                })),
            )],
        )
    }
}

#[derive(Debug, Deserialize)]
pub struct ResetPasswordRequestDto {
    pub token: String,
    pub password: String,
    pub confirm_password: String,
}

impl ResetPasswordRequestDto {
    pub fn validate(&self) -> Result<(), String> {
        validate_string("token", &self.token)?;
        validate_password("password", &self.password)?;
        validate_password("confirm_password", &self.confirm_password)?;
        if self.password != self.confirm_password {
            return Err("Confirm password does not match password".to_string());
        }
        Ok(())
    }

    pub fn schema() -> Value {
        object_schema(
            &["token", "password", "confirm_password"],
            [
                ("token", required_property(json!({ "type": "string" }))),
                (
                    "password",
                    required_property(json!({
                        "type": "string",
                        "format": "password",
                        "minLength": 8,
                        "maxLength": 50
                    })),
                ),
                (
                    "confirm_password",
                    required_property(json!({
                        "type": "string",
                        "format": "password",
                        "minLength": 8,
                        "maxLength": 50
                    })),
                ),
            ],
        )
    }
}

#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequestDto {
    pub current_password: String,
    pub new_password: String,
}

impl ChangePasswordRequestDto {
    pub fn validate(&self) -> Result<(), String> {
        validate_password("current_password", &self.current_password)?;
        validate_password("new_password", &self.new_password)?;
        Ok(())
    }

    pub fn schema() -> Value {
        object_schema(
            &["current_password", "new_password"],
            [
                (
                    "current_password",
                    required_property(json!({
                        "type": "string",
                        "format": "password",
                        "minLength": 8
                    })),
                ),
                (
                    "new_password",
                    required_property(json!({
                        "type": "string",
                        "format": "password",
                        "minLength": 8,
                        "maxLength": 50
                    })),
                ),
            ],
        )
    }
}

#[derive(Debug, Deserialize)]
pub struct RefreshTokenRequestDto {
    pub refresh_token: Option<String>,
}

impl RefreshTokenRequestDto {
    pub fn schema() -> Value {
        object_schema(
            &[],
            [(
                "refresh_token",
                optional_property(json!({ "type": "string", "nullable": true })),
            )],
        )
    }
}

#[derive(Debug, Serialize)]
pub struct TokenResponseDto {
    pub access_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
}

impl TokenResponseDto {
    pub fn register_transformer_metadata() {
        class_transformer::Expose(
            std::any::type_name::<Self>(),
            Some("access_token"),
            class_transformer::ExposeOptions::default(),
        );
        class_transformer::Expose(
            std::any::type_name::<Self>(),
            Some("refresh_token"),
            class_transformer::ExposeOptions::default(),
        );
    }

    pub fn schema() -> Value {
        object_schema(
            &[],
            [
                (
                    "access_token",
                    required_property(json!({ "type": "string" })),
                ),
                (
                    "refresh_token",
                    optional_property(json!({ "type": "string", "nullable": true })),
                ),
            ],
        )
    }
}

fn validate_email_without_plus(field: &str, value: &str) -> Result<(), String> {
    validate_string(field, value)?;
    if !class_validator::validate_named("isEmail", &json!(value)) || value.contains('+') {
        return Err(format!("{field} must be an email without plus addressing"));
    }
    Ok(())
}

fn validate_password(field: &str, value: &str) -> Result<(), String> {
    validate_string(field, value)?;
    if value.len() < 8 || value.len() > 50 {
        return Err(format!("{field} must be between 8 and 50 characters"));
    }
    Ok(())
}

fn validate_string(field: &str, value: &str) -> Result<(), String> {
    let value = json!(value);
    if !class_validator::validate_named("isString", &value)
        || !class_validator::validate_named("isNotEmpty", &value)
    {
        return Err(format!("{field} must be a non-empty string"));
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
