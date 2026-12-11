//! Compatibility API for Nest common concepts shared by workspace crates.
//!
//! These types mirror the small `@nestjs/common` surface that early ports used
//! through local compatibility modules. Keep them independent from runtime DI
//! metadata so crates can depend on stable type identity without pulling in a
//! specific container representation.

use std::any::{Any, TypeId, type_name};

/// Stable Rust-side token for a provider, message, or handler type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TypeToken {
    type_id: TypeId,
    type_name: &'static str,
}

impl TypeToken {
    pub fn of<T: ?Sized + 'static>() -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            type_name: type_name::<T>(),
        }
    }

    pub fn type_id(&self) -> TypeId {
        self.type_id
    }

    pub fn type_name(&self) -> &'static str {
        self.type_name
    }
}

/// Helper trait for values that need Nest-like type identity metadata.
pub trait TypeName: 'static {
    fn type_name() -> &'static str
    where
        Self: Sized,
    {
        type_name::<Self>()
    }

    fn type_token() -> TypeToken
    where
        Self: Sized,
    {
        TypeToken::of::<Self>()
    }
}

impl<T: 'static> TypeName for T {}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum InjectableScope {
    #[default]
    Default,
    Request,
    Transient,
}

/// Minimal metadata carried by Nest `@Injectable()` providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InjectableMetadata {
    pub token: TypeToken,
    pub scope: InjectableScope,
}

impl InjectableMetadata {
    pub fn of<T: Injectable>() -> Self {
        T::injectable_metadata()
    }

    pub fn scoped<T: ?Sized + 'static>(scope: InjectableScope) -> Self {
        Self {
            token: TypeToken::of::<T>(),
            scope,
        }
    }
}

/// Marker for types that stand in for Nest injectable providers.
pub trait Injectable: Any + Send + Sync {
    fn injectable_metadata() -> InjectableMetadata
    where
        Self: Sized,
    {
        InjectableMetadata::scoped::<Self>(InjectableScope::Default)
    }
}

/// Logger surface needed by Nest-compatible warning behavior.
pub trait WarningLogger: Send + Sync {
    fn warn(&self, message: &str);
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NoopWarningLogger;

impl WarningLogger for NoopWarningLogger {
    fn warn(&self, _message: &str) {}
}
