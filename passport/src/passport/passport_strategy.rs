use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub type AuthOutcome = (Value, Option<Value>, Option<Value>);
pub type AuthCallback = Box<dyn FnOnce(Result<AuthOutcome, PassportError>) + Send>;
pub type AllConstructorParameters<T> = T;

pub trait PassportStrategyMixin<TValidationResult>: Send + Sync {
    fn validate(&self, args: &[Value]) -> Result<TValidationResult, PassportError>;
}

#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum PassportError {
    #[error("strategy `{0}` is not registered")]
    UnknownStrategy(String),
    #[error("authentication failed")]
    AuthenticationFailed,
    #[error("{0}")]
    Message(String),
}

pub trait Strategy: Send + Sync {
    fn name(&self) -> Option<&str> {
        None
    }

    fn authenticate(&self, request: &Value, done: AuthCallback);
}

/// Rust equivalent of upstream `PassportStrategy(...)` mixin.
pub struct PassportStrategy<S> {
    strategy: Arc<S>,
    name: Option<String>,
}

impl<S> PassportStrategy<S>
where
    S: Strategy + 'static,
{
    pub fn new(strategy: S, name: Option<String>) -> Self {
        let wrapped = Self {
            strategy: Arc::new(strategy),
            name,
        };
        let passport = wrapped.getPassportInstance();
        let strategy: Arc<dyn Strategy> = wrapped.strategy.clone();
        passport.use_strategy(wrapped.registration_name(), strategy);
        wrapped
    }

    pub fn registration_name(&self) -> String {
        self.name
            .clone()
            .or_else(|| self.strategy.name().map(ToOwned::to_owned))
            .unwrap_or_else(|| "default".to_string())
    }

    pub fn getPassportInstance(&self) -> &'static PassportRegistry {
        globalPassport()
    }

    pub fn strategy(&self) -> Arc<S> {
        Arc::clone(&self.strategy)
    }
}

pub struct PassportRegistry {
    strategies: Mutex<HashMap<String, Arc<dyn Strategy>>>,
}

impl PassportRegistry {
    pub fn new() -> Self {
        Self {
            strategies: Mutex::new(HashMap::new()),
        }
    }

    pub fn use_strategy(&self, name: impl Into<String>, strategy: Arc<dyn Strategy>) {
        self.strategies
            .lock()
            .expect("passport strategy registry lock poisoned")
            .insert(name.into(), strategy);
    }

    pub fn use_default(&self, strategy: Arc<dyn Strategy>) {
        let name = strategy
            .name()
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| "default".to_string());
        self.use_strategy(name, strategy);
    }

    pub fn authenticate(&self, type_: &str, request: &Value) -> Result<AuthOutcome, PassportError> {
        let strategy = self
            .strategies
            .lock()
            .expect("passport strategy registry lock poisoned")
            .get(type_)
            .cloned()
            .ok_or_else(|| PassportError::UnknownStrategy(type_.to_string()))?;

        let result = Arc::new(Mutex::new(None));
        let result_for_callback = Arc::clone(&result);
        strategy.authenticate(
            request,
            Box::new(move |outcome| {
                *result_for_callback
                    .lock()
                    .expect("passport auth callback lock poisoned") = Some(outcome);
            }),
        );
        result
            .lock()
            .expect("passport auth result lock poisoned")
            .clone()
            .unwrap_or(Err(PassportError::AuthenticationFailed))
    }

    pub fn clear(&self) {
        self.strategies
            .lock()
            .expect("passport strategy registry lock poisoned")
            .clear();
    }
}

impl Default for PassportRegistry {
    fn default() -> Self {
        Self::new()
    }
}

pub fn globalPassport() -> &'static PassportRegistry {
    static PASSPORT: OnceLock<PassportRegistry> = OnceLock::new();
    PASSPORT.get_or_init(PassportRegistry::new)
}
