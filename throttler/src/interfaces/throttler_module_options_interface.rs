//! Port map for upstream `src/throttler-module-options.interface.ts`.

use regex::Regex;

#[derive(Debug, Clone)]
pub struct ThrottlerOptions {
    pub name: Option<String>,
    pub limit: u64,
    pub ttl: u64,
    pub blockDuration: Option<u64>,
    pub ignoreUserAgents: Option<Vec<Regex>>,
    pub skipIf: bool,
    pub getTracker: Option<String>,
    pub generateKey: Option<String>,
    pub setHeaders: Option<bool>,
}

impl ThrottlerOptions {
    pub fn new(limit: u64, ttl: u64) -> Self {
        Self {
            name: None,
            limit,
            ttl,
            blockDuration: None,
            ignoreUserAgents: None,
            skipIf: false,
            getTracker: None,
            generateKey: None,
            setHeaders: None,
        }
    }

    pub fn normalized_name(&self) -> String {
        self.name.clone().unwrap_or_else(|| "default".to_string())
    }
}

#[derive(Debug, Clone, Default)]
pub struct ThrottlerModuleObjectOptions {
    pub ignoreUserAgents: Option<Vec<Regex>>,
    pub skipIf: bool,
    pub getTracker: Option<String>,
    pub generateKey: Option<String>,
    pub errorMessage: Option<String>,
    pub storage: bool,
    pub throttlers: Vec<ThrottlerOptions>,
    pub setHeaders: Option<bool>,
}

#[derive(Debug, Clone)]
pub enum ThrottlerModuleOptions {
    Array(Vec<ThrottlerOptions>),
    Object(ThrottlerModuleObjectOptions),
}

impl Default for ThrottlerModuleOptions {
    fn default() -> Self {
        Self::Array(Vec::new())
    }
}

impl ThrottlerModuleOptions {
    pub fn throttlers(&self) -> Vec<ThrottlerOptions> {
        match self {
            Self::Array(options) => options.clone(),
            Self::Object(options) => options.throttlers.clone(),
        }
    }

    pub fn object_options(&self) -> Option<&ThrottlerModuleObjectOptions> {
        match self {
            Self::Array(_) => None,
            Self::Object(options) => Some(options),
        }
    }
}

pub trait ThrottlerOptionsFactory {
    fn createThrottlerOptions(&self) -> ThrottlerModuleOptions;
}
