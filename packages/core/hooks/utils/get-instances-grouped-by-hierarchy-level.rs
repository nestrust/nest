use crate::injector::instance_wrapper::{InjectionToken, Instance, InstanceWrapper};
use std::collections::HashMap;
use std::sync::Arc;
pub fn getInstancesGroupedByHierarchyLevel(
    collections: &[&[(InjectionToken, Arc<InstanceWrapper>)]],
) -> HashMap<usize, Vec<Instance>> {
    let mut grouped = HashMap::<usize, Vec<Instance>>::new();
    for collection in collections {
        for (_, wrapper) in *collection {
            if !wrapper.isDependencyTreeStatic() {
                continue;
            }
            let group = grouped.entry(wrapper.hierarchyLevel()).or_default();
            if wrapper.isTransient() {
                group.extend(
                    wrapper
                        .getStaticTransientInstances()
                        .iter()
                        .filter_map(|i| i.lock().unwrap().instance.clone()),
                );
            } else if let Some(instance) = wrapper.instance() {
                group.push(instance);
            }
        }
    }
    grouped
}
