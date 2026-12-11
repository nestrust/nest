use std::time::Duration;

#[derive(Clone, Debug)]
pub struct RedisOptions {
    pub url: String,
    pub timeout: Duration,
    pub maxInFlight: usize,
    pub maxPayloadBytes: usize,
}
impl Default for RedisOptions {
    fn default() -> Self {
        Self {
            url: "redis://127.0.0.1:6379/".into(),
            timeout: Duration::from_secs(5),
            maxInFlight: 128,
            maxPayloadBytes: 1024 * 1024,
        }
    }
}
impl RedisOptions {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.timeout.is_zero()
            || self.maxInFlight == 0
            || self.maxInFlight > tokio::sync::Semaphore::MAX_PERMITS
            || self.maxPayloadBytes == 0
        {
            return Err("invalid Redis transport limits".into());
        }
        Ok(())
    }
}
pub(crate) fn replyChannel(channel: &str) -> String {
    format!("{channel}.reply")
}
