use serde_json::{Value, json};

use crate::health_check::HealthCheckStatus;

pub fn getHealthCheckSchema(status: HealthCheckStatus) -> Value {
    json!({
        "type": "object",
        "properties": {
            "status": { "type": "string", "example": status.as_str() },
            "info": { "type": "object" },
            "error": { "type": "object" },
            "details": { "type": "object" }
        }
    })
}
