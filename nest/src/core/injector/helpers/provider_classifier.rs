//! Source: nestjs-upstream/packages/core/injector/helpers/provider-classifier.ts.

use crate::common::interfaces::ProviderDefinition;

pub fn is_class_provider<T>(provider: &ProviderDefinition<T>) -> bool {
    matches!(provider, ProviderDefinition::Class(_))
}

pub fn is_value_provider<T>(provider: &ProviderDefinition<T>) -> bool {
    matches!(provider, ProviderDefinition::Value(_))
}

pub fn is_factory_provider<T>(provider: &ProviderDefinition<T>) -> bool {
    matches!(provider, ProviderDefinition::Factory(_))
}
