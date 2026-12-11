//! Source: nestjs-upstream/packages/core/helpers/is-durable.ts.

use crate::core::helpers::ClassMetadata;

/// Port of upstream `helpers/is-durable.ts`.
pub fn is_durable(provider: &ClassMetadata) -> Option<bool> {
    provider
        .scope_options()
        .and_then(|metadata| metadata.durable)
}
