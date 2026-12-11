//! Source: nestjs-upstream/packages/core/injector/inquirer/inquirer-providers.ts.

use crate::core::metadata::{InjectionToken, ProviderFactoryKind, ProviderMetadata, ProviderScope};

use super::INQUIRER;

pub fn inquirer_provider() -> ProviderMetadata {
    ProviderMetadata::new(InjectionToken::named(INQUIRER))
        .with_scope(ProviderScope::Transient)
        .with_factory_kind(ProviderFactoryKind::Factory)
}
