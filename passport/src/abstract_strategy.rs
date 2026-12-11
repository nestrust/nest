use crate::passport::{AuthCallback, PassportError};
use serde_json::Value;

/// Rust equivalent of upstream `AbstractStrategy`.
pub trait AbstractStrategy: Send + Sync {
    fn validate(&self, args: &[Value]) -> Result<Value, PassportError>;

    fn authenticate(&self, args: &[Value], done: AuthCallback) {
        match self.validate(args) {
            Ok(user) => done(Ok((user, None, None))),
            Err(err) => done(Err(err)),
        }
    }
}
