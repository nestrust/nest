use axum::Router;
use axum::http::{StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use serde_json::{Value, json};
use swagger::openapi::{DocumentBuilder, SwaggerController, SwaggerModule, SwaggerRoute};

use crate::app_module::AppState;
use crate::auth::dtos::{
    ChangePasswordRequestDto, ForgotPasswordRequestDto, LoginRequestDto, RefreshTokenRequestDto,
    RegisterByEmailRequestDto, ResetPasswordRequestDto, TokenOnlyRequestDto, TokenResponseDto,
};
use crate::user::dtos::{
    RoleRefDto, UpdatePublicUserDto, UpdateUserDetailDto, UserDetailDto, UserDeviceDto, UserEntity,
};

pub struct DocsModule;

impl DocsModule {
    pub fn routes() -> Router<AppState> {
        Router::new()
            .route("/docs", get(DocsController::ui))
            .route("/docs-json", get(DocsController::json))
            .route("/docs-yaml", get(DocsController::yaml))
    }
}

struct DocsController;

impl DocsController {
    async fn ui() -> Html<String> {
        Html(SwaggerDocsService::html())
    }

    async fn json() -> Response {
        let definitions = SwaggerModule::serveDefinitions(&SwaggerDocsService::document());
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
            definitions.json,
        )
            .into_response()
    }

    async fn yaml() -> Response {
        let definitions = SwaggerModule::serveDefinitions(&SwaggerDocsService::document());
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/yaml; charset=utf-8")],
            definitions.yaml,
        )
            .into_response()
    }
}

struct SwaggerDocsService;

impl SwaggerDocsService {
    fn document() -> Value {
        register_dto_transformers();
        let mut builder = DocumentBuilder::new();
        let mut config = builder
            .setTitle("Nestrs Auth/User Axum + SEA Example")
            .setDescription("NestJS-template style auth and user modules ported to Rust with Axum and nestrs-sea.")
            .setVersion("0.1.0")
            .setOpenAPIVersion("3.0.3")
            .addBearerAuth(None, Some("bearer"))
            .addTag("health", Some("Health and root endpoints"), None, None)
            .addTag("auth", Some("Authentication endpoints"), None, None)
            .addTag("user", Some("Protected user endpoints"), None, None)
            .addTag("smoke", Some("Cross-library smoke checks"), None, None)
            .build();
        config["components"]["schemas"] = schemas();

        SwaggerModule::createDocument(config, controllers(), None)
    }

    fn html() -> String {
        let setup = SwaggerModule::setup("/docs", Self::document());
        format!(
            r##"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Nestrs Auth/User API Docs</title>
  <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5/swagger-ui.css" />
  <style>body {{ margin: 0; background: #fafafa; }}</style>
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
  <script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-standalone-preset.js"></script>
  <script>
    window.onload = function() {{
      window.ui = SwaggerUIBundle({{
        url: "{json_url}",
        dom_id: "#swagger-ui",
        deepLinking: true,
        persistAuthorization: true,
        displayRequestDuration: true,
        presets: [SwaggerUIBundle.presets.apis, SwaggerUIStandalonePreset],
        layout: "StandaloneLayout"
      }});
    }};
  </script>
</body>
</html>"##,
            json_url = setup.json_document_url
        )
    }
}

fn schemas() -> Value {
    json!({
        "LoginRequestDto": LoginRequestDto::schema(),
        "RegisterByEmailRequestDto": RegisterByEmailRequestDto::schema(),
        "TokenResponseDto": TokenResponseDto::schema(),
        "RefreshTokenRequestDto": RefreshTokenRequestDto::schema(),
        "ForgotPasswordRequestDto": ForgotPasswordRequestDto::schema(),
        "TokenOnlyRequestDto": TokenOnlyRequestDto::schema(),
        "ResetPasswordRequestDto": ResetPasswordRequestDto::schema(),
        "ChangePasswordRequestDto": ChangePasswordRequestDto::schema(),
        "UpdatePublicUserDto": UpdatePublicUserDto::schema(),
        "UpdateUserDetailDto": UpdateUserDetailDto::schema(),
        "UserDto": UserEntity::schema(),
        "UserDetailDto": UserDetailDto::schema(),
        "RoleRefDto": RoleRefDto::schema(),
        "UserDeviceDto": UserDeviceDto::schema()
    })
}

fn register_dto_transformers() {
    TokenResponseDto::register_transformer_metadata();
    UserEntity::register_transformer_metadata();
    UserDetailDto::register_transformer_metadata();
    RoleRefDto::register_transformer_metadata();
    UserDeviceDto::register_transformer_metadata();
}

fn controllers() -> Vec<SwaggerController> {
    let json_body = |schema: &str| {
        json!({
            "required": true,
            "content": { "application/json": { "schema": { "$ref": format!("#/components/schemas/{schema}") } } }
        })
    };

    vec![
        SwaggerController::new("/")
            .with_tag("health")
            .with_route(SwaggerRoute::new("/", "GET", json!({
                "operationId": "HealthController_index",
                "summary": "Service index",
                "responses": { "200": { "description": "Available routes" } }
            })))
            .with_route(SwaggerRoute::new("/health", "GET", json!({
                "operationId": "HealthController_check",
                "summary": "Health check",
                "responses": { "200": { "description": "Health status" } }
            }))),
        SwaggerController::new("/auth")
            .with_tag("auth")
            .with_route(SwaggerRoute::new("/login/{mode}", "POST", json!({
                "operationId": "AuthController_login",
                "summary": "Login by email/password",
                "parameters": [mode_param()],
                "requestBody": json_body("LoginRequestDto"),
                "responses": { "200": token_response(), "401": { "description": "Invalid credentials" } }
            })))
            .with_route(SwaggerRoute::new("/logout", "POST", json!({
                "operationId": "AuthController_logout",
                "summary": "Logout current device",
                "security": [{ "bearer": [] }],
                "responses": { "200": bool_response() }
            })))
            .with_route(SwaggerRoute::new("/tokens/{mode}", "PATCH", json!({
                "operationId": "AuthController_refreshToken",
                "summary": "Refresh access and refresh tokens",
                "security": [{ "bearer": [] }],
                "parameters": [mode_param(), {
                    "name": "x-refresh-token",
                    "in": "header",
                    "required": false,
                    "schema": { "type": "string" }
                }],
                "requestBody": json_body("RefreshTokenRequestDto"),
                "responses": { "200": token_response(), "400": { "description": "Invalid device or refresh token" } }
            })))
            .with_route(SwaggerRoute::new("/register/email", "POST", json!({
                "operationId": "AuthController_registerEmail",
                "summary": "Register by email",
                "requestBody": json_body("RegisterByEmailRequestDto"),
                "responses": { "200": bool_response(), "409": { "description": "Email already exists" } }
            })))
            .with_route(SwaggerRoute::new("/email/get-verification-token", "POST", json!({
                "operationId": "AuthController_getVerificationToken",
                "summary": "Request email verification token",
                "requestBody": json_body("ForgotPasswordRequestDto"),
                "responses": { "200": bool_response() }
            })))
            .with_route(SwaggerRoute::new("/email/active", "POST", json!({
                "operationId": "AuthController_activeEmail",
                "summary": "Activate email by token",
                "requestBody": json_body("TokenOnlyRequestDto"),
                "responses": { "200": bool_response() }
            })))
            .with_route(SwaggerRoute::new("/password/forgot", "POST", json!({
                "operationId": "AuthController_forgot",
                "summary": "Request password reset token",
                "requestBody": json_body("ForgotPasswordRequestDto"),
                "responses": { "200": bool_response() }
            })))
            .with_route(SwaggerRoute::new("/password/reset", "PATCH", json!({
                "operationId": "AuthController_reset",
                "summary": "Reset password by token",
                "requestBody": json_body("ResetPasswordRequestDto"),
                "responses": { "200": bool_response() }
            })))
            .with_route(SwaggerRoute::new("/password/change", "PATCH", json!({
                "operationId": "AuthController_changePassword",
                "summary": "Change current password",
                "security": [{ "bearer": [] }],
                "requestBody": json_body("ChangePasswordRequestDto"),
                "responses": { "200": bool_response() }
            })))
            .with_route(SwaggerRoute::new("/tokens/check", "GET", json!({
                "operationId": "AuthController_check",
                "summary": "Check access token",
                "security": [{ "bearer": [] }],
                "responses": { "200": bool_response() }
            }))),
        SwaggerController::new("/users")
            .with_tag("user")
            .with_route(SwaggerRoute::new("/", "GET", json!({
                "operationId": "UserController_findAll",
                "summary": "List users as admin",
                "security": [{ "bearer": [] }],
                "responses": { "200": user_list_response() }
            })))
            .with_route(SwaggerRoute::new("/profile", "GET", json!({
                "operationId": "UserController_profile",
                "summary": "Get current user profile",
                "security": [{ "bearer": [] }],
                "responses": { "200": user_response() }
            })))
            .with_route(SwaggerRoute::new("/profile", "PATCH", json!({
                "operationId": "UserController_updateProfile",
                "summary": "Update current user profile",
                "security": [{ "bearer": [] }],
                "requestBody": json_body("UpdatePublicUserDto"),
                "responses": { "200": user_response() }
            })))
            .with_route(SwaggerRoute::new("/{id}", "GET", json!({
                "operationId": "UserController_findOne",
                "summary": "Get one user as admin",
                "security": [{ "bearer": [] }],
                "parameters": [id_param()],
                "responses": { "200": user_response(), "404": { "description": "Not found" } }
            })))
            .with_route(SwaggerRoute::new("/{id}/forever", "DELETE", json!({
                "operationId": "UserController_deleteForever",
                "summary": "Delete one user permanently as admin",
                "security": [{ "bearer": [] }],
                "parameters": [id_param()],
                "responses": { "200": bool_response(), "403": { "description": "Cannot delete self" } }
            }))),
        SwaggerController::new("/smoke")
            .with_tag("smoke")
            .with_route(SwaggerRoute::new("/", "GET", json!({
                "operationId": "SmokeController_check",
                "summary": "Run cross-library smoke checks",
                "responses": { "200": { "description": "Smoke result" } }
            }))),
    ]
}

fn mode_param() -> Value {
    json!({
        "name": "mode",
        "in": "path",
        "required": true,
        "schema": { "type": "string", "enum": ["json", "cookie"] },
        "description": "Token response mode"
    })
}

fn id_param() -> Value {
    json!({
        "name": "id",
        "in": "path",
        "required": true,
        "schema": { "type": "string", "format": "uuid" }
    })
}

fn token_response() -> Value {
    json!({
        "description": "Token response",
        "content": { "application/json": { "schema": { "$ref": "#/components/schemas/TokenResponseDto" } } }
    })
}

fn bool_response() -> Value {
    json!({
        "description": "Boolean response",
        "content": { "application/json": { "schema": { "type": "boolean" } } }
    })
}

fn user_response() -> Value {
    json!({
        "description": "User response",
        "content": { "application/json": { "schema": { "$ref": "#/components/schemas/UserDto" } } }
    })
}

fn user_list_response() -> Value {
    json!({
        "description": "User list",
        "content": { "application/json": { "schema": { "type": "array", "items": { "$ref": "#/components/schemas/UserDto" } } } }
    })
}
