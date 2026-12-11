use axios::{AxiosBody, AxiosRequestConfig, HttpService};
use serde_json::json;
use std::time::Duration;

#[test]
fn request_config_preserves_axios_names_and_builders() {
    let config = AxiosRequestConfig::url("/users")
        .method("POST")
        .base_url("https://api.example.test")
        .header("x-test", "yes")
        .param("page", "1")
        .data(json!({ "name": "nest" }))
        .timeout(Duration::from_millis(250));

    assert_eq!(config.url.as_deref(), Some("/users"));
    assert_eq!(config.method.as_deref(), Some("POST"));
    assert_eq!(config.base_url.as_deref(), Some("https://api.example.test"));
    assert_eq!(
        config.headers.get("x-test").map(String::as_str),
        Some("yes")
    );
    assert_eq!(config.params.get("page").map(String::as_str), Some("1"));
    assert_eq!(config.timeout_ms, Some(250));
    assert!(matches!(config.data, Some(AxiosBody::Json(_))));
}

#[test]
fn http_service_exposes_axios_ref() {
    let service = HttpService::new();
    let _ = service.axiosRef();
}
