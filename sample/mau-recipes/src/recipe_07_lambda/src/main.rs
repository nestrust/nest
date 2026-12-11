use serde::{Deserialize, Serialize};

use super::app_module::AppModule;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LambdaEvent {
    pub path: String,
    pub http_method: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LambdaResponse {
    pub status_code: u16,
    pub body: String,
}

pub fn bootstrap() -> AppModule {
    AppModule::default()
}

pub fn handler(event: LambdaEvent) -> LambdaResponse {
    let _app = bootstrap();
    if event.path == "__force_error__" {
        LambdaResponse {
            status_code: 500,
            body: serde_json::json!({ "message": "Internal server error" }).to_string(),
        }
    } else {
        LambdaResponse {
            status_code: 200,
            body: serde_json::to_string(bootstrap().app_service.get_hello()).unwrap(),
        }
    }
}
