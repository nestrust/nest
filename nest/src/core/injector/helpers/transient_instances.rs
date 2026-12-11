//! Source: nestjs-upstream/packages/core/injector/helpers/transient-instances.ts.

use crate::core::metadata::InjectionToken;

use super::super::InstanceWrapper;

pub fn get_transient_instances(
    instances: &[(InjectionToken, InstanceWrapper)],
) -> Vec<InstanceWrapper> {
    instances
        .iter()
        .filter(|(_, wrapper)| wrapper.is_dependency_tree_static())
        .flat_map(|(_, wrapper)| wrapper.static_transient_instances().iter().cloned())
        .collect()
}

pub fn get_non_transient_instances(
    instances: &[(InjectionToken, InstanceWrapper)],
) -> Vec<InstanceWrapper> {
    instances
        .iter()
        .filter(|(_, wrapper)| wrapper.is_dependency_tree_static() && !wrapper.is_transient())
        .map(|(_, wrapper)| wrapper.clone())
        .collect()
}
