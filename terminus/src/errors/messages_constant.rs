pub const CONNECTION_NOT_FOUND: &str = "Connection provider not found in application context";
pub const DATABASE_NOT_CONNECTED: &str = "Not connected to database";

pub fn TIMEOUT_EXCEEDED(timeout: u64) -> String {
    format!("Timeout of {timeout}ms exceeded")
}

pub fn STORAGE_EXCEEDED(keyword: &str) -> String {
    format!("Used {keyword} exceeded the set threshold")
}

pub fn UNHEALTHY_RESPONSE_CODE(responseCode: impl ToString) -> String {
    format!(
        "The service returned an unhealthy response code: {}",
        responseCode.to_string()
    )
}
