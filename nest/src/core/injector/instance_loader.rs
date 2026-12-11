//! Source: nestjs-upstream/packages/core/injector/instance-loader.ts.

use crate::core::metadata::InjectionToken;

use super::NestContainer;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstanceLoader;

impl InstanceLoader {
    pub fn load(&self, container: &mut NestContainer) -> InstanceLoadReport {
        let tokens = container.provider_tokens().cloned().collect::<Vec<_>>();
        let mut resolved = Vec::new();
        for token in tokens {
            if let Some(wrapper) = container.get_provider_mut(&token) {
                wrapper.mark_resolved();
                resolved.push(token);
            }
        }
        InstanceLoadReport { resolved }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstanceLoadReport {
    pub resolved: Vec<InjectionToken>,
}
