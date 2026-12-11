//! Port path for upstream `packages/testing/interfaces/mock-factory.ts`.

use crate::core::{InjectionToken, ProviderFactoryKind, ProviderMetadata};

pub type MockFactory = Box<dyn Fn(&InjectionToken) -> Option<MockProvider>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MockProvider {
    pub metadata: ProviderMetadata,
}

impl MockProvider {
    pub fn value(token: InjectionToken) -> Self {
        Self {
            metadata: ProviderMetadata::new(token).with_factory_kind(ProviderFactoryKind::Value),
        }
    }

    pub fn factory(token: InjectionToken) -> Self {
        Self {
            metadata: ProviderMetadata::new(token).with_factory_kind(ProviderFactoryKind::Factory),
        }
    }

    pub fn class(token: InjectionToken) -> Self {
        Self {
            metadata: ProviderMetadata::new(token).with_factory_kind(ProviderFactoryKind::Type),
        }
    }

    pub fn with_metadata(metadata: ProviderMetadata) -> Self {
        Self { metadata }
    }
}
