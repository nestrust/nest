use crate::injector::instance_wrapper::{InjectionToken, Scope};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleNode {
    pub global: bool,
    pub dynamic: bool,
    pub internal: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnhancerNode {
    pub id: Option<String>,
    pub name: Option<String>,
    pub methodKey: Option<String>,
    pub subtype: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassNode {
    pub kind: String,
    pub sourceModuleName: String,
    pub durable: bool,
    pub is_static: bool,
    pub transient: bool,
    pub exported: bool,
    pub scope: Scope,
    pub token: InjectionToken,
    pub subtype: Option<String>,
    pub initTime: Option<u64>,
    pub global: bool,
    pub internal: bool,
    pub enhancers: Vec<EnhancerNode>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeMetadata {
    Module(ModuleNode),
    Class(Box<ClassNode>),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub id: String,
    pub label: String,
    pub parent: Option<String>,
    pub metadata: NodeMetadata,
}
