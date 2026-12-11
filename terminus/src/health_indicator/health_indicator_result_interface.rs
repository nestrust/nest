use serde_json::{Map, Value};

pub type HealthIndicatorResult = Map<String, Value>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HealthIndicatorStatus {
    Up,
    Down,
}

impl HealthIndicatorStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
        }
    }
}

pub type InferHealthIndicatorResult = HealthIndicatorResult;
pub type InferHealthIndicatorResults = HealthIndicatorResult;
