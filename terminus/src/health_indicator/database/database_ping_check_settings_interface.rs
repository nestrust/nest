#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DatabasePingCheckSettings {
    pub timeout: Option<u64>,
}

pub const DEFAULT_TIMEOUT_MS: u64 = 1000;
