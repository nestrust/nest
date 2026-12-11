use serde_json::json;
use terminus::HealthIndicatorService;

#[test]
fn session_up_matches_upstream_shape() {
    let service = HealthIndicatorService::new();
    let result = service.check("database").up(json!({ "message": "ready" }));

    assert_eq!(result["database"]["status"], "up");
    assert_eq!(result["database"]["message"], "ready");
}

#[test]
fn session_down_string_maps_to_message() {
    let service = HealthIndicatorService::new();
    let result = service.check("redis").down("connection failed");

    assert_eq!(result["redis"]["status"], "down");
    assert_eq!(result["redis"]["message"], "connection failed");
}

#[test]
#[should_panic(expected = "\"status\" is a reserved key")]
fn session_rejects_status_in_additional_data() {
    let service = HealthIndicatorService::new();
    let _ = service.check("bad").up(json!({ "status": "oops" }));
}
