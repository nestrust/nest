//! Source: nestjs-upstream/packages/core/inspector/graph-inspector.ts.

use crate::core::injector::NestContainer;
use crate::core::metadata::{InjectionToken, ProviderScope};

use super::{
    ClassNodeMetadata, ClassNodeType, Edge, InjectionType, ModuleNodeMetadata, Node,
    SerializedGraph,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GraphInspector;

impl GraphInspector {
    pub fn inspect_container(&self, container: &NestContainer) -> SerializedGraph {
        let mut graph = SerializedGraph::default();
        for module in container.modules().values() {
            graph.insert_node(Node::module(
                module.id.as_str(),
                module.id.as_str(),
                ModuleNodeMetadata {
                    global: module.global,
                    dynamic: false,
                    internal: false,
                },
            ));
            for import in &module.imports {
                graph.insert_edge(Edge::module_to_module(
                    module.id.as_str(),
                    import.as_str(),
                    module.id.as_str(),
                    import.as_str(),
                ));
            }
            for provider in &module.providers {
                let provider_id = provider.token.label().to_owned();
                graph.insert_node(Node::class(
                    provider_id.clone(),
                    provider.token.label(),
                    module.id.as_str(),
                    ClassNodeMetadata {
                        node_type: ClassNodeType::Provider,
                        source_module_name: module.id.as_str().to_owned(),
                        durable: false,
                        static_dependency_tree: provider.scope != ProviderScope::Request,
                        transient: provider.scope == ProviderScope::Transient,
                        exported: module.exports.contains(&provider.token),
                        scope: provider.scope,
                        token: provider.token.clone(),
                        init_time: 0,
                        subtype: None,
                        enhancers: Vec::new(),
                        global: false,
                        internal: false,
                    },
                ));
                graph.insert_edge(Edge::class_to_class(
                    module.id.as_str(),
                    provider_id,
                    module.id.as_str(),
                    module.id.as_str(),
                    InjectionToken::named(module.id.as_str()),
                    provider.token.clone(),
                    InjectionType::Decorator,
                ));
            }
            for controller in &module.controllers {
                let controller_id = controller.token.label().to_owned();
                graph.insert_node(Node::class(
                    controller_id.clone(),
                    controller.token.label(),
                    module.id.as_str(),
                    ClassNodeMetadata {
                        node_type: ClassNodeType::Controller,
                        source_module_name: module.id.as_str().to_owned(),
                        durable: false,
                        static_dependency_tree: true,
                        transient: false,
                        exported: false,
                        scope: ProviderScope::Singleton,
                        token: controller.token.clone(),
                        init_time: 0,
                        subtype: None,
                        enhancers: Vec::new(),
                        global: false,
                        internal: false,
                    },
                ));
                graph.insert_edge(Edge::class_to_class(
                    module.id.as_str(),
                    controller_id,
                    module.id.as_str(),
                    module.id.as_str(),
                    InjectionToken::named(module.id.as_str()),
                    controller.token.clone(),
                    InjectionType::Decorator,
                ));
            }
        }
        graph
    }
}
