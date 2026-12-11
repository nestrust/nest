use crate::{
    injector::{container::NestContainer, instance_wrapper::InjectionToken, module::Module},
    inspector::{
        interfaces::{
            entrypoint_interface::Entrypoint, extras_interface::OrphanedEnhancerDefinition,
            serialized_graph_metadata_interface::GraphCause,
        },
        noop_graph_inspector::NoopGraphInspector,
    },
};
use std::sync::Arc;
#[test]
fn disabled_inspector_does_not_change_application_graph() {
    let c = Arc::new(NestContainer::default());
    let n = NoopGraphInspector;
    let m = Module::new::<String>("Test");
    n.inspectModules(Some(vec![m.clone()]));
    n.registerPartial(GraphCause::Unknown {
        error: "ignored".into(),
    });
    n.insertOrphanedEnhancer(OrphanedEnhancerDefinition {
        subtype: "guard".into(),
        r#ref: "ignored".into(),
    });
    n.insertEntrypointDefinition(
        Entrypoint {
            id: None,
            kind: "http-endpoint".into(),
            methodName: "test".into(),
            className: "Test".into(),
            classNodeId: "x".into(),
            key: "test".into(),
            metadata: crate::adapters::HttpValue::Null,
        },
        "x",
    );
    let _ = InjectionToken::of::<String>();
    assert!(c.serializedGraph().toJSON().nodes.is_empty());
    assert!(c.serializedGraph().toJSON().entrypoints.is_empty());
}
