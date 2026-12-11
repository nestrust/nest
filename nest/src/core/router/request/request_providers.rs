//! Source: nestjs-upstream/packages/core/router/request/request-providers.ts.

use crate::core::metadata::{InjectionToken, ProviderFactoryKind, ProviderMetadata, ProviderScope};
use crate::core::router::request::REQUEST;

pub fn request_provider() -> ProviderMetadata {
    ProviderMetadata::new(InjectionToken::named(REQUEST))
        .with_scope(ProviderScope::Request)
        .with_factory_kind(ProviderFactoryKind::Factory)
}
