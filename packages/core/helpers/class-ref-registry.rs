use crate::injector::instance_wrapper::Instance;
use std::{
    any::TypeId,
    collections::HashMap,
    sync::{LazyLock, RwLock},
};
#[derive(Default)]
struct ClassRegistry {
    classes: HashMap<TypeId, TypeId>,
    paramsHosts: HashMap<(TypeId, String), TypeId>,
    parents: HashMap<TypeId, TypeId>,
}
static REGISTRY: LazyLock<RwLock<ClassRegistry>> =
    LazyLock::new(|| RwLock::new(ClassRegistry::default()));
/// Native types have no JS prototype; callers may register explicit runtime-to-class mappings.
pub fn registerClassRef(runtime: TypeId, classRef: TypeId) {
    REGISTRY.write().unwrap().classes.insert(runtime, classRef);
}
pub fn getClassRef(instance: &Instance) -> TypeId {
    let runtime = instance.as_ref().type_id();
    REGISTRY
        .read()
        .unwrap()
        .classes
        .get(&runtime)
        .copied()
        .unwrap_or(runtime)
}
pub fn getParamsHost(classRef: TypeId, methodName: &str) -> TypeId {
    let registry = REGISTRY.read().unwrap();
    let name = methodName.to_owned();
    let mut visited = std::collections::HashSet::new();
    let mut current = classRef;
    while visited.insert(current) {
        if let Some(host) = registry.paramsHosts.get(&(current, name.clone())) {
            return *host;
        }
        let Some(parent) = registry.parents.get(&current) else {
            break;
        };
        current = *parent;
    }
    classRef
}
pub fn registerParamsHost(classRef: TypeId, methodName: &str, host: TypeId) {
    REGISTRY
        .write()
        .unwrap()
        .paramsHosts
        .insert((classRef, methodName.into()), host);
}
pub fn registerParent(classRef: TypeId, parent: TypeId) {
    REGISTRY.write().unwrap().parents.insert(classRef, parent);
}
pub fn classHierarchy(classRef: TypeId) -> Vec<TypeId> {
    let registry = REGISTRY.read().unwrap();
    let mut hierarchy = vec![classRef];
    let mut visited = std::collections::HashSet::from([classRef]);
    let mut current = classRef;
    while let Some(parent) = registry.parents.get(&current).copied() {
        if !visited.insert(parent) {
            break;
        }
        hierarchy.push(parent);
        current = parent;
    }
    hierarchy
}
