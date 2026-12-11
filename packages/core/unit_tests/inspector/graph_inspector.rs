use crate::unit_tests::support::executor::block_on;
use crate::{
    NestFactory, NestFactoryOptions,
    injector::instance_wrapper::InjectionToken,
    inspector::{
        GraphInspector,
        interfaces::{edge_interface::*, node_interface::*},
        serialized_graph::SerializedGraphStatus,
    },
    interfaces::module_definition_interface::NativeModule,
};
use std::sync::Arc;
#[derive(Default)]
#[crate::Injectable]
struct Dep;
struct Service {
    dep: Arc<Dep>,
}
#[crate::Injectable]
impl Service {
    #[Inject]
    fn new(dep: Arc<Dep>) -> Self {
        Self { dep }
    }
}
#[crate::Module(providers=[Dep,Service])]
#[derive(Default)]
struct Root;
#[test]
fn inspected_constructor_edges_match_real_instances() {
    let mut opt = NestFactoryOptions::default();
    opt.context.snapshot = true;
    let app = block_on(NestFactory::createApplicationContext(
        &Root::definition(),
        opt,
    ))
    .unwrap();
    let graph = app.container().serializedGraph();
    let snapshot = graph.toJSON();
    let source = snapshot
        .nodes
        .values()
        .find(|n| matches!(&n.metadata,NodeMetadata::Class(m) if m.token==InjectionToken::of::<Service>()))
        .unwrap();
    let target = snapshot.nodes.values().find(|n| matches!(&n.metadata,NodeMetadata::Class(m) if m.token==InjectionToken::of::<Dep>())).unwrap();
    assert!(snapshot.edges.values().any(|e|e.source==source.id&&e.target==target.id&&matches!(&e.metadata,EdgeMetadata::ClassToClass(m) if m.injectionType==InjectionType::Constructor)));
    assert!(
        matches!(&source.metadata,NodeMetadata::Class(m) if m.token==InjectionToken::of::<Service>())
    );
    let service = app
        .get(&InjectionToken::of::<Service>(), Default::default())
        .unwrap();
    let _ = &service;
    let service = match service {
        crate::injector::abstract_instance_resolver::InstanceResult::One(v) => {
            v.downcast::<Service>().unwrap()
        }
        _ => panic!("not single"),
    };
    let _ = &service.dep;
    assert_eq!(snapshot.status, SerializedGraphStatus::Complete);
    GraphInspector::new(app.container().clone()).inspectModules(None);
    assert_eq!(graph.toJSON().edges.len(), snapshot.edges.len());
}
#[test]
fn snapshot_disabled_does_not_collect_graph() {
    let app = block_on(NestFactory::createApplicationContext(
        &Root::definition(),
        NestFactoryOptions::default(),
    ))
    .unwrap();
    assert!(app.container().serializedGraph().toJSON().nodes.is_empty());
}
