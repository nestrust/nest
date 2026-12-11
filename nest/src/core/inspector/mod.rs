//! Graph inspector utilities ported from `packages/core/inspector`.

pub mod deterministic_uuid_registry;
pub mod graph_inspector;
pub mod initialize_on_preview_allowlist;
pub mod interfaces;
pub mod noop_graph_inspector;
pub mod partial_graph_host;
pub mod serialized_graph;
pub mod uuid_factory;

pub use deterministic_uuid_registry::DeterministicUuidRegistry;
pub use graph_inspector::GraphInspector;
pub use initialize_on_preview_allowlist::InitializeOnPreviewAllowlist;
pub use interfaces::{
    AttachedEnhancerDefinition, ClassNodeMetadata, ClassNodeType, Edge, EdgeMetadata,
    EnhancerDefinition, EnhancerMetadataCacheEntry, EnhancerSubtype, Entrypoint,
    EntrypointMetadata, Extras, HttpEntrypointMetadata, InjectionType,
    MiddlewareEntrypointMetadata, ModuleNodeMetadata, Node, NodeMetadata,
    OrphanedEnhancerDefinition, SerializedGraphCause, SerializedGraphCauseType,
    SerializedGraphJson, SerializedGraphMetadata,
};
pub use noop_graph_inspector::NoopGraphInspector;
pub use partial_graph_host::PartialGraphHost;
pub use serialized_graph::{SerializedGraph, SerializedGraphStatus};
pub use uuid_factory::{UuidFactory, UuidFactoryMode};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::injector::NestContainer;
    use crate::core::metadata::{
        ControllerMetadata, DependencyMetadata, InjectionToken, ModuleId, ModuleMetadata,
        ProviderMetadata, RequestMethod,
    };
    use std::sync::{Mutex, MutexGuard};

    static UUID_TEST_LOCK: Mutex<()> = Mutex::new(());

    fn uuid_test_guard() -> MutexGuard<'static, ()> {
        UUID_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[test]
    fn deterministic_uuid_registry_uses_javascript_hash_and_avoids_collisions() {
        let _guard = uuid_test_guard();
        DeterministicUuidRegistry::clear();

        let first = DeterministicUuidRegistry::get("abc");
        let second = DeterministicUuidRegistry::get("abc");

        assert_eq!(first, "96354");
        assert_eq!(second, "92599188");
    }

    #[test]
    fn uuid_factory_switches_between_random_and_deterministic_modes() {
        let _guard = uuid_test_guard();
        DeterministicUuidRegistry::clear();
        UuidFactory::set_mode(UuidFactoryMode::Deterministic);

        assert_eq!(UuidFactory::get("edge"), "3108285");

        UuidFactory::set_mode(UuidFactoryMode::Random);
        assert_ne!(UuidFactory::get("edge"), UuidFactory::get("edge"));
    }

    #[test]
    fn partial_graph_host_registers_serialized_graph() {
        PartialGraphHost::clear();
        let mut graph = SerializedGraph::default();
        graph.set_status(SerializedGraphStatus::Partial);
        graph.insert_attached_enhancer("provider-a");

        PartialGraphHost::register(graph);

        let json = PartialGraphHost::to_json().expect("partial graph should be registered");
        assert_eq!(json.status, Some(SerializedGraphStatus::Partial));
        assert_eq!(json.extras.attached_enhancers[0].node_id, "provider-a");
        assert!(
            PartialGraphHost::to_string()
                .expect("partial graph should stringify")
                .contains("\"status\":\"partial\"")
        );
    }

    #[test]
    fn initialize_on_preview_allowlist_tracks_tokens() {
        InitializeOnPreviewAllowlist::clear();
        let token = InjectionToken::named("PreviewProvider");

        InitializeOnPreviewAllowlist::add(token.clone());

        assert!(InitializeOnPreviewAllowlist::has(&token));
        assert!(!InitializeOnPreviewAllowlist::has(&InjectionToken::named(
            "Other"
        )));
    }

    #[test]
    fn serialized_graph_inserts_nodes_edges_entrypoints_and_extras() {
        let _guard = uuid_test_guard();
        DeterministicUuidRegistry::clear();
        let mut graph = SerializedGraph::default();
        graph.insert_node(Node::module(
            "App",
            "App",
            ModuleNodeMetadata {
                global: true,
                dynamic: false,
                internal: false,
            },
        ));
        let edge = graph.insert_edge(Edge::module_to_module("App", "Config", "App", "Config"));
        let edge_id = edge.id.clone();
        graph.insert_entrypoint(
            Entrypoint {
                id: Some("route-a".to_owned()),
                entrypoint_type: "http".to_owned(),
                method_name: "findAll".to_owned(),
                class_name: "CatsController".to_owned(),
                class_node_id: "CatsController".to_owned(),
                metadata: EntrypointMetadata::Http(HttpEntrypointMetadata {
                    key: "handler".to_owned(),
                    path: "/cats".to_owned(),
                    request_method: RequestMethod::Get,
                    method_version: None,
                    controller_version: None,
                }),
            },
            "CatsController",
        );
        graph.insert_orphaned_enhancer(OrphanedEnhancerDefinition {
            subtype: EnhancerSubtype::Guard,
            ref_label: "AuthGuard".to_owned(),
        });

        assert!(graph.get_node_by_id("App").is_some());
        assert!(!edge_id.is_empty());
        assert_eq!(graph.to_json().entrypoints["CatsController"].len(), 1);
        assert_eq!(graph.extras().orphaned_enhancers.len(), 1);
    }

    #[test]
    fn graph_inspector_serializes_modules_providers_controllers_and_dependencies() {
        let _guard = uuid_test_guard();
        DeterministicUuidRegistry::clear();
        let mut container = NestContainer::new();
        container.register_module(
            ModuleMetadata::new(ModuleId::named("App"))
                .with_import(ModuleId::named("Config"))
                .with_provider(
                    ProviderMetadata::new(InjectionToken::named("CACHE")).with_dependency(
                        DependencyMetadata::required(InjectionToken::named("ConfigService")),
                    ),
                )
                .with_controller(ControllerMetadata::new(
                    InjectionToken::named("CatsController"),
                    "/cats",
                )),
        );

        let graph = GraphInspector.inspect_container(&container);

        assert!(graph.get_node_by_id("App").is_some());
        assert!(graph.get_node_by_id("CACHE").is_some());
        assert!(graph.get_node_by_id("CatsController").is_some());
        assert!(graph.to_debug_string().contains("module-to-module"));
        assert!(graph.to_json_string().contains("\"controller\""));
    }
}
