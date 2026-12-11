//! Discovery utilities ported from `packages/core/discovery`.

pub mod discoverable_meta_host_collection;
pub mod discovery_module;
pub mod discovery_service;

pub use discoverable_meta_host_collection::DiscoverableMetaHostCollection;
pub use discovery_module::DiscoveryModule;
pub use discovery_service::{
    DiscoverableDecorator, DiscoverableMetadataTarget, DiscoveryOptions, DiscoveryService,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::metadata::{
        ControllerMetadata, InjectionToken, MetadataRegistry, ModuleId, ModuleMetadata,
        ProviderMetadata,
    };

    #[test]
    fn discovery_service_lists_registered_providers() {
        let token = InjectionToken::named("CACHE");
        let module = ModuleMetadata::new(ModuleId::named("App"))
            .with_provider(ProviderMetadata::new(token.clone()));
        let mut registry = MetadataRegistry::new();
        registry.register_module(module);

        let discovery = DiscoveryService::from_registry(&registry);

        assert_eq!(discovery.modules().len(), 1);
        assert!(discovery.provider(&token).is_some());
    }

    #[test]
    fn get_providers_honors_include_whitelist() {
        let included = ModuleId::named("Included");
        let skipped = ModuleId::named("Skipped");
        let discovery = DiscoveryService::from_modules(vec![
            ModuleMetadata::new(included.clone())
                .with_provider(ProviderMetadata::new(InjectionToken::named("A"))),
            ModuleMetadata::new(skipped)
                .with_provider(ProviderMetadata::new(InjectionToken::named("B"))),
        ]);

        let providers = discovery.get_providers(DiscoveryOptions::include([included]));

        assert_eq!(providers.len(), 1);
        assert_eq!(providers[0].token, InjectionToken::named("A"));
    }

    #[test]
    fn discoverable_meta_host_collection_indexes_providers_and_controllers() {
        let provider_token = InjectionToken::named("JobsService");
        let controller_token = InjectionToken::named("JobsController");
        let mut hosts = DiscoverableMetaHostCollection::default();
        hosts.add_class_meta_host_link(provider_token.clone(), "processor");
        hosts.add_class_meta_host_link(controller_token.clone(), "processor");

        hosts.inspect_provider(&ProviderMetadata::new(provider_token.clone()));
        hosts.inspect_controller(&ControllerMetadata::new(controller_token.clone(), "/jobs"));

        assert!(
            hosts
                .get_providers_by_meta_key("processor")
                .contains(&provider_token)
        );
        assert!(
            hosts
                .get_controllers_by_meta_key("processor")
                .contains(&controller_token)
        );
        assert!(hosts.get_providers_by_meta_key("missing").is_empty());
    }

    #[test]
    fn get_metadata_by_decorator_reads_class_and_method_metadata() {
        let token = InjectionToken::named("Worker");
        let decorator = DiscoverableDecorator::<String>::new("queue");
        let mut discovery = DiscoveryService::default();
        discovery.set_metadata(
            DiscoverableMetadataTarget::class(token.clone()),
            decorator.key(),
            "critical",
        );
        discovery.set_metadata(
            DiscoverableMetadataTarget::method(token.clone(), "run"),
            decorator.key(),
            "manual",
        );

        assert_eq!(
            discovery.get_metadata_by_decorator(&decorator, &token, None),
            Some("critical")
        );
        assert_eq!(
            discovery.get_metadata_by_decorator(&decorator, &token, Some("run")),
            Some("manual")
        );
    }
}
