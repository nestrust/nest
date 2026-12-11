use crate::{
    helpers::class_ref_registry::{classHierarchy, getClassRef},
    injector::{instance_wrapper::InstanceWrapper, modules_container::ModulesContainer},
};
use std::{
    any::TypeId,
    collections::{HashMap, HashSet},
    sync::{Arc, LazyLock, RwLock},
};
static META_HOST_LINKS: LazyLock<RwLock<HashMap<TypeId, HashSet<String>>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));
pub struct DiscoverableMetaHostCollection;
impl DiscoverableMetaHostCollection {
    pub fn addClassMetaHostLink(target: TypeId, key: &str) {
        META_HOST_LINKS
            .write()
            .unwrap()
            .entry(target)
            .or_default()
            .insert(key.into());
    }
    pub fn getMetaKeysByInstanceWrapper(wrapper: &InstanceWrapper) -> HashSet<String> {
        // Compute class identity before acquiring the global index lock. It may
        // access a wrapper's instance lock; never nest those lock domains.
        if wrapper.isDetached() || wrapper.isAlias() {
            return HashSet::new();
        }
        let classes = Self::getClassRef(wrapper)
            .into_iter()
            .flat_map(classHierarchy)
            .collect::<Vec<_>>();
        let links = META_HOST_LINKS.read().unwrap();
        classes
            .into_iter()
            .filter_map(|id| links.get(&id))
            .flatten()
            .cloned()
            .collect()
    }
    pub(crate) fn getClassRef(wrapper: &InstanceWrapper) -> Option<TypeId> {
        if wrapper.isNotMetatype() {
            wrapper.instance().as_ref().map(getClassRef)
        } else {
            wrapper.class_ref()
        }
    }
    /// Compute live results from the container rather than keeping stale wrapper indexes.
    pub fn getProvidersByMetaKey(
        container: &ModulesContainer,
        key: &str,
    ) -> Vec<Arc<InstanceWrapper>> {
        Self::get_by_key(container, key, false)
    }
    pub fn getControllersByMetaKey(
        container: &ModulesContainer,
        key: &str,
    ) -> Vec<Arc<InstanceWrapper>> {
        Self::get_by_key(container, key, true)
    }
    fn get_by_key(
        container: &ModulesContainer,
        key: &str,
        controllers: bool,
    ) -> Vec<Arc<InstanceWrapper>> {
        let Ok(_graph) = container.tryGraphRead() else {
            return Vec::new();
        };
        container
            .values()
            .into_iter()
            .flat_map(|module| {
                if controllers {
                    module.controllers()
                } else {
                    module.providers()
                }
            })
            .map(|(_, wrapper)| wrapper)
            .filter(|wrapper| {
                !wrapper.isAlias()
                    && !wrapper.isDetached()
                    && Self::getMetaKeysByInstanceWrapper(wrapper).contains(key)
            })
            .collect()
    }
}
