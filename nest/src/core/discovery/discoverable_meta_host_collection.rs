//! Source: nestjs-upstream/packages/core/discovery/discoverable-meta-host-collection.ts.

use std::collections::{HashMap, HashSet};

use crate::core::metadata::{ControllerMetadata, InjectionToken, ProviderMetadata};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiscoverableMetaHostCollection {
    meta_host_links: HashMap<InjectionToken, String>,
    providers_by_meta_key: HashMap<String, HashSet<InjectionToken>>,
    controllers_by_meta_key: HashMap<String, HashSet<InjectionToken>>,
}

impl DiscoverableMetaHostCollection {
    pub fn add_class_meta_host_link(
        &mut self,
        target: InjectionToken,
        metadata_key: impl Into<String>,
    ) {
        self.meta_host_links.insert(target, metadata_key.into());
    }

    pub fn inspect_provider(&mut self, provider: &ProviderMetadata) {
        if let Some(meta_key) = self.get_meta_key(&provider.token).map(ToOwned::to_owned) {
            Self::insert_by_meta_key(
                meta_key,
                provider.token.clone(),
                &mut self.providers_by_meta_key,
            );
        }
    }

    pub fn inspect_controller(&mut self, controller: &ControllerMetadata) {
        if let Some(meta_key) = self.get_meta_key(&controller.token).map(ToOwned::to_owned) {
            Self::insert_by_meta_key(
                meta_key,
                controller.token.clone(),
                &mut self.controllers_by_meta_key,
            );
        }
    }

    pub fn insert_by_meta_key(
        meta_key: impl Into<String>,
        token: InjectionToken,
        collection: &mut HashMap<String, HashSet<InjectionToken>>,
    ) {
        collection.entry(meta_key.into()).or_default().insert(token);
    }

    pub fn get_providers_by_meta_key(&self, meta_key: impl AsRef<str>) -> HashSet<InjectionToken> {
        self.providers_by_meta_key
            .get(meta_key.as_ref())
            .cloned()
            .unwrap_or_default()
    }

    pub fn get_controllers_by_meta_key(
        &self,
        meta_key: impl AsRef<str>,
    ) -> HashSet<InjectionToken> {
        self.controllers_by_meta_key
            .get(meta_key.as_ref())
            .cloned()
            .unwrap_or_default()
    }

    pub fn get_meta_key(&self, token: &InjectionToken) -> Option<&str> {
        self.meta_host_links.get(token).map(String::as_str)
    }
}
