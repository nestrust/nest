mod app_module;
mod auth;
mod docs;
mod health;
mod migration;
mod smoke;
mod user;

use std::net::SocketAddr;

use app_module::AppModule;

#[tokio::main]
async fn main() {
    let app = AppModule::bootstrap().await;
    let port = std::env::var("NESTRS_EXAMPLE_PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(3008);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));

    println!("nestrs Nest-style auth/user sea example listening on http://{addr}");
    println!("database URL: {}", app.database_url());

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("example server should bind");
    axum::serve(listener, app.into_router())
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("example server should run");
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}

#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use nest::core::metadata::{HandlerId, InjectionToken, ModuleId};
    use tower::ServiceExt;

    use crate::auth::auth_controller::AuthController;
    use crate::auth::auth_service::AuthService;
    use crate::user::user_controller::UserController;
    use crate::user::user_service::UserService;

    use super::AppModule;

    #[test]
    fn app_modules_register_nest_decorator_metadata() {
        let registry = AppModule::metadata_registry();

        let auth_module = registry
            .module(&ModuleId::of::<crate::auth::AuthModule>())
            .unwrap();
        assert!(
            auth_module
                .controllers
                .iter()
                .any(|controller| controller.token == InjectionToken::of::<AuthController>())
        );
        assert!(
            auth_module
                .providers
                .iter()
                .any(|provider| provider.token == InjectionToken::of::<AuthService>())
        );
        assert!(
            auth_module
                .exports
                .contains(&InjectionToken::of::<AuthService>())
        );

        let user_module = registry
            .module(&ModuleId::of::<crate::user::UserModule>())
            .unwrap();
        assert!(
            user_module
                .controllers
                .iter()
                .any(|controller| controller.token == InjectionToken::of::<UserController>())
        );
        assert!(
            user_module
                .providers
                .iter()
                .any(|provider| provider.token == InjectionToken::of::<UserService>())
        );
        assert!(
            user_module
                .exports
                .contains(&InjectionToken::of::<UserService>())
        );

        assert!(
            registry
                .route(&HandlerId::for_type::<AuthController>("login"))
                .is_some()
        );
        assert!(
            registry
                .route(&HandlerId::for_type::<UserController>("profile"))
                .is_some()
        );
    }

    #[tokio::test]
    async fn docs_json_exposes_openapi_paths_and_schemas() {
        let app = AppModule::bootstrap().await.into_router();
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/docs-json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let document: serde_json::Value = serde_json::from_slice(&body).unwrap();

        assert_eq!(
            document["info"]["title"],
            "Nestrs Auth/User Axum + SEA Example"
        );
        assert!(document["paths"]["/auth/login/{mode}"]["post"].is_object());
        assert!(document["paths"]["/auth/register/email"]["post"].is_object());
        assert!(document["paths"]["/users/profile"]["get"].is_object());
        assert_eq!(
            document["components"]["schemas"]["LoginRequestDto"]["required"][0],
            "email"
        );
        assert_eq!(
            document["components"]["securitySchemes"]["bearer"]["scheme"],
            "bearer"
        );
    }

    #[tokio::test]
    async fn docs_ui_points_to_generated_document() {
        let app = AppModule::bootstrap().await.into_router();
        let response = app
            .oneshot(Request::builder().uri("/docs").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let html = String::from_utf8(body.to_vec()).unwrap();

        assert!(html.contains("SwaggerUIBundle"));
        assert!(html.contains("url: \"/docs-json\""));
    }
}
