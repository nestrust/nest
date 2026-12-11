use super::interfaces::{
    edge_interface::*, entrypoint_interface::Entrypoint, extras_interface::*, node_interface::*,
    serialized_graph_json_interface::SerializedGraphJson, serialized_graph_metadata_interface::*,
};
use crate::{
    adapters::HttpValue as V,
    injector::instance_wrapper::{InjectionToken, Scope},
};
use std::sync::RwLock;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SerializedGraphStatus {
    Partial,
    #[default]
    Complete,
}
#[derive(Default)]
pub struct SerializedGraph {
    state: RwLock<SerializedGraphJson>,
    pub(crate) refresh: std::sync::Mutex<()>,
}
fn internal(token: &InjectionToken) -> bool {
    matches!(token,InjectionToken::String(s) if ["ApplicationConfig","ModuleRef","HttpAdapterHost","LazyModuleLoader","ExternalContextCreator","ModulesContainer","Reflector","SerializedGraph","REQUEST","INQUIRER"].contains(&s.as_str()))
        || [
            InjectionToken::of::<crate::application_config::ApplicationConfig>(),
            InjectionToken::of::<crate::injector::module_ref::ModuleRef>(),
            InjectionToken::of::<crate::helpers::http_adapter_host::HttpAdapterHost>(),
            InjectionToken::of::<crate::injector::modules_container::ModulesContainer>(),
            InjectionToken::of::<crate::services::reflector_service::Reflector>(),
            InjectionToken::of::<SerializedGraph>(),
            InjectionToken::of::<crate::injector::lazy_module_loader::LazyModuleLoader>(),
            InjectionToken::of::<crate::helpers::external_context_creator::ExternalContextCreator>(
            ),
        ]
        .contains(token)
}
impl SerializedGraph {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn set_status(&self, status: SerializedGraphStatus) {
        self.state.write().unwrap().status = status;
    }
    pub fn set_metadata(&self, metadata: SerializedGraphMetadata) {
        self.state.write().unwrap().metadata = Some(metadata);
    }
    pub fn insertNode(&self, mut node: Node) -> Node {
        if let NodeMetadata::Class(m) = &mut node.metadata
            && m.kind == "provider"
            && internal(&m.token)
        {
            m.internal = true;
        }
        self.state
            .write()
            .unwrap()
            .nodes
            .entry(node.id.clone())
            .or_insert(node)
            .clone()
    }
    pub fn insertEdge(&self, mut edge: Edge) -> Edge {
        if let EdgeMetadata::ClassToClass(m) = &mut edge.metadata
            && (internal(&m.sourceClassToken) || internal(&m.targetClassToken))
        {
            m.internal = true;
        }
        let mut s = self.state.write().unwrap();
        if edge.id.is_empty() {
            edge.id = Self::generateUuidByEdgeDefinition(&edge, &s);
        }
        s.edges.insert(edge.id.clone(), edge.clone());
        edge
    }
    pub(crate) fn replaceHttpEntrypoints(&self, entries: Vec<(String, Entrypoint)>) {
        let mut s = self.state.write().unwrap();
        for list in s.entrypoints.values_mut() {
            list.retain(|e| e.kind != "http-endpoint");
        }
        s.entrypoints.retain(|_, list| !list.is_empty());
        for (parent, entry) in entries {
            Self::upsertEntrypoint(s.entrypoints.entry(parent).or_default(), entry);
        }
    }
    pub fn insertEntrypoint(&self, definition: Entrypoint, parentId: &str) {
        let mut state = self.state.write().unwrap();
        Self::upsertEntrypoint(
            state.entrypoints.entry(parentId.into()).or_default(),
            definition,
        );
    }
    fn upsertEntrypoint(entries: &mut Vec<Entrypoint>, definition: Entrypoint) {
        if let Some(id) = definition.id.as_ref()
            && let Some(existing) = entries
                .iter_mut()
                .find(|entry| entry.id.as_ref() == Some(id))
        {
            *existing = definition;
        } else if !entries.contains(&definition) {
            entries.push(definition);
        }
    }
    pub fn insertOrphanedEnhancer(&self, entry: OrphanedEnhancerDefinition) {
        let mut state = self.state.write().unwrap();
        if !state.extras.orphanedEnhancers.contains(&entry) {
            state.extras.orphanedEnhancers.push(entry);
        }
    }
    pub fn insertAttachedEnhancer(&self, nodeId: &str) {
        let mut s = self.state.write().unwrap();
        if let Some(Node {
            metadata: NodeMetadata::Class(m),
            ..
        }) = s.nodes.get_mut(nodeId)
        {
            m.global = true;
        }
        if !s
            .extras
            .attachedEnhancers
            .iter()
            .any(|e| e.nodeId == nodeId)
        {
            s.extras.attachedEnhancers.push(AttachedEnhancerDefinition {
                nodeId: nodeId.into(),
            });
        }
    }
    pub fn appendEnhancer(&self, id: &str, entry: EnhancerNode) {
        if let Some(Node {
            metadata: NodeMetadata::Class(m),
            ..
        }) = self.state.write().unwrap().nodes.get_mut(id)
            && !m.enhancers.contains(&entry)
        {
            m.enhancers.push(entry);
        }
    }
    pub fn getNodeById(&self, id: &str) -> Option<Node> {
        self.state.read().unwrap().nodes.get(id).cloned()
    }
    pub fn toJSON(&self) -> SerializedGraphJson {
        self.state.read().unwrap().clone()
    }
    pub(crate) fn publish(&self, mut state: SerializedGraphJson) {
        let mut current = self.state.write().unwrap();
        for (parent, entries) in std::mem::take(&mut current.entrypoints) {
            let target = state.entrypoints.entry(parent).or_default();
            for entry in entries {
                if entry
                    .id
                    .as_ref()
                    .is_none_or(|id| !target.iter().any(|e| e.id.as_ref() == Some(id)))
                {
                    Self::upsertEntrypoint(target, entry);
                }
            }
        }
        let old = std::mem::take(&mut current.extras);
        for entry in old.orphanedEnhancers {
            if !state.extras.orphanedEnhancers.contains(&entry) {
                state.extras.orphanedEnhancers.push(entry);
            }
        }
        for entry in old.attachedEnhancers {
            if !state.extras.attachedEnhancers.contains(&entry) {
                state.extras.attachedEnhancers.push(entry);
            }
        }
        state.edges.retain(|_, edge| {
            state.nodes.contains_key(&edge.source) && state.nodes.contains_key(&edge.target)
        });
        state.entrypoints.retain(|parent, entries| {
            entries.retain(|entry| state.nodes.contains_key(&entry.classNodeId));
            state.nodes.contains_key(parent) && !entries.is_empty()
        });
        state
            .extras
            .attachedEnhancers
            .retain(|entry| state.nodes.contains_key(&entry.nodeId));
        for attached in &state.extras.attachedEnhancers {
            if let Some(Node {
                metadata: NodeMetadata::Class(m),
                ..
            }) = state.nodes.get_mut(&attached.nodeId)
            {
                m.global = true;
            }
        }
        *current = state;
    }
    pub(crate) fn markPartial(&self, metadata: SerializedGraphMetadata) {
        let mut s = self.state.write().unwrap();
        s.status = SerializedGraphStatus::Partial;
        s.metadata = Some(metadata);
    }
    fn generateUuidByEdgeDefinition(edge: &Edge, s: &SerializedGraphJson) -> String {
        // Graph-local collision handling: clearing a global registry cannot disturb concurrent apps.
        let key = format!("{}:{}:{:?}", edge.source, edge.target, edge.metadata);
        for n in 0u64.. {
            let value = if n == 0 {
                key.clone()
            } else {
                format!("{key}_{n}")
            };
            let id =
                super::deterministic_uuid_registry::DeterministicUuidRegistry::hashCode(&value);
            if !s.edges.contains_key(&id) {
                return id;
            }
        }
        unreachable!()
    }
    pub fn toString(&self) -> String {
        let s = self.toJSON();
        let nodes = s
            .nodes
            .into_iter()
            .map(|(id, n)| {
                let m = match n.metadata {
                    NodeMetadata::Module(m) => obj([
                        ("type", v("module")),
                        ("global", V::Bool(m.global)),
                        ("dynamic", V::Bool(m.dynamic)),
                        ("internal", V::Bool(m.internal)),
                    ]),
                    NodeMetadata::Class(m) => obj([
                        ("type", v(&m.kind)),
                        ("sourceModuleName", v(&m.sourceModuleName)),
                        ("durable", V::Bool(m.durable)),
                        ("static", V::Bool(m.is_static)),
                        ("transient", V::Bool(m.transient)),
                        ("exported", V::Bool(m.exported)),
                        (
                            "scope",
                            V::Number(match m.scope {
                                Scope::DEFAULT => 0.,
                                Scope::TRANSIENT => 1.,
                                Scope::REQUEST => 2.,
                            }),
                        ),
                        ("token", token(&m.token, &n.label)),
                        ("subtype", opt(m.subtype)),
                        (
                            "initTime",
                            m.initTime.map_or(V::Null, |n| V::Number(n as f64)),
                        ),
                        ("internal", V::Bool(m.internal)),
                        ("global", V::Bool(m.global)),
                        (
                            "enhancers",
                            V::Array(
                                m.enhancers
                                    .into_iter()
                                    .map(|e| {
                                        obj([
                                            ("id", opt(e.id)),
                                            ("name", opt(e.name)),
                                            ("methodKey", opt(e.methodKey)),
                                            ("subtype", v(&e.subtype)),
                                        ])
                                    })
                                    .collect(),
                            ),
                        ),
                    ]),
                };
                (
                    id,
                    obj([
                        ("id", v(&n.id)),
                        ("label", v(&n.label)),
                        ("parent", opt(n.parent)),
                        ("metadata", m),
                    ]),
                )
            })
            .collect();
        let edges = s
            .edges
            .into_iter()
            .map(|(id, e)| {
                let m = match e.metadata {
                    EdgeMetadata::ModuleToModule(m) => obj([
                        ("type", v("module-to-module")),
                        ("sourceModuleName", v(&m.common.sourceModuleName)),
                        ("targetModuleName", v(&m.common.targetModuleName)),
                    ]),
                    EdgeMetadata::ClassToClass(m) => obj([
                        ("type", v("class-to-class")),
                        ("sourceModuleName", v(&m.common.sourceModuleName)),
                        ("targetModuleName", v(&m.common.targetModuleName)),
                        ("sourceClassName", v(&m.sourceClassName)),
                        ("targetClassName", v(&m.targetClassName)),
                        (
                            "sourceClassToken",
                            token(&m.sourceClassToken, &m.sourceClassName),
                        ),
                        (
                            "targetClassToken",
                            token(&m.targetClassToken, &m.targetClassName),
                        ),
                        (
                            "injectionType",
                            v(match m.injectionType {
                                InjectionType::Constructor => "constructor",
                                InjectionType::Property => "property",
                                InjectionType::Decorator => "decorator",
                            }),
                        ),
                        (
                            "keyOrIndex",
                            match m.keyOrIndex {
                                Some(KeyOrIndex::Key(k)) => v(&k),
                                Some(KeyOrIndex::Index(i)) => V::Number(i as f64),
                                None => V::Null,
                            },
                        ),
                        ("internal", V::Bool(m.internal)),
                    ]),
                };
                (
                    id,
                    obj([
                        ("id", v(&e.id)),
                        ("source", v(&e.source)),
                        ("target", v(&e.target)),
                        ("metadata", m),
                    ]),
                )
            })
            .collect();
        let entrypoints = s
            .entrypoints
            .into_iter()
            .map(|(id, entries)| {
                (
                    id,
                    V::Array(
                        entries
                            .into_iter()
                            .map(|e| {
                                let mut metadata = match e.metadata {
                                    V::Object(m) => m,
                                    _ => Default::default(),
                                };
                                metadata.insert("key".into(), v(&e.key));
                                // JSON.stringify maps non-finite numbers to null. Diagnostic
                                // metadata must not make the entire graph unserializable.
                                for value in metadata.values_mut() {
                                    normalize_graph_value(value);
                                }
                                obj([
                                    ("id", opt(e.id)),
                                    ("type", v(&e.kind)),
                                    ("methodName", v(&e.methodName)),
                                    ("className", v(&e.className)),
                                    ("classNodeId", v(&e.classNodeId)),
                                    ("metadata", V::Object(metadata)),
                                ])
                            })
                            .collect(),
                    ),
                )
            })
            .collect();
        let extras = obj([
            (
                "orphanedEnhancers",
                V::Array(
                    s.extras
                        .orphanedEnhancers
                        .into_iter()
                        .map(|e| obj([("subtype", v(&e.subtype)), ("ref", v(&e.r#ref))]))
                        .collect(),
                ),
            ),
            (
                "attachedEnhancers",
                V::Array(
                    s.extras
                        .attachedEnhancers
                        .into_iter()
                        .map(|e| obj([("nodeId", v(&e.nodeId))]))
                        .collect(),
                ),
            ),
        ]);
        let metadata = s.metadata.map_or(V::Null, |m| {
            obj([(
                "cause",
                match m.cause {
                    GraphCause::Unknown { error } => {
                        obj([("type", v("unknown")), ("error", v(&error))])
                    }
                    GraphCause::UnknownDependenciesStructured {
                        context,
                        moduleId,
                        nodeId,
                    } => {
                        let describe = |t: &InjectionToken| token(t, &format!("{t:?}"));
                        let mut fields = std::collections::BTreeMap::new();
                        if let Some(key) = context.key {
                            fields.insert("key".into(), V::String(key));
                        }
                        if let Some(name) = context.name {
                            fields.insert("name".into(), describe(&name));
                        }
                        if let Some(index) = context.index {
                            fields.insert("index".into(), V::Number(index as f64));
                        }
                        fields.insert(
                            "dependencies".into(),
                            V::Array(context.dependencies.iter().map(describe).collect()),
                        );
                        obj([
                            ("type", v("unknown-dependencies")),
                            ("context", V::Object(fields)),
                            ("moduleId", opt(moduleId)),
                            ("nodeId", opt(nodeId)),
                        ])
                    }
                    GraphCause::UnknownDependencies {
                        context,
                        moduleId,
                        nodeId,
                    } => obj([
                        ("type", v("unknown-dependencies")),
                        ("context", v(&context)),
                        ("moduleId", opt(moduleId)),
                        ("nodeId", opt(nodeId)),
                    ]),
                },
            )])
        });
        crate::router::streaming_body::json(&obj([
            ("nodes", V::Object(nodes)),
            ("edges", V::Object(edges)),
            ("entrypoints", V::Object(entrypoints)),
            ("extras", extras),
            (
                "status",
                v(if s.status == SerializedGraphStatus::Complete {
                    "complete"
                } else {
                    "partial"
                }),
            ),
            ("metadata", metadata),
        ]))
        .expect("graph contains finite JSON values")
    }
}
fn obj<const N: usize>(values: [(&str, V); N]) -> V {
    V::Object(values.into_iter().map(|(k, v)| (k.into(), v)).collect())
}
fn v(s: &str) -> V {
    V::String(s.into())
}
fn opt(s: Option<String>) -> V {
    s.map_or(V::Null, V::String)
}
fn token(t: &InjectionToken, label: &str) -> V {
    match t {
        InjectionToken::String(s) => v(s),
        InjectionToken::Type(_) => v(label),
        InjectionToken::Symbol(i) => v(&format!("Symbol({i})")),
    }
}

fn normalize_graph_value(value: &mut V) {
    match value {
        V::Number(n) if !n.is_finite() => *value = V::Null,
        V::Array(values) => values.iter_mut().for_each(normalize_graph_value),
        V::Object(values) => values.values_mut().for_each(normalize_graph_value),
        _ => {}
    }
}
