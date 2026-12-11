//! Source: nestjs-upstream/packages/core/inspector/interfaces/node.interface.ts.

use std::collections::HashSet;

use crate::core::metadata::{InjectionToken, ProviderScope};

use super::EnhancerDefinition;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub id: String,
    pub label: String,
    pub parent: Option<String>,
    pub metadata: NodeMetadata,
}

impl Node {
    pub fn module(
        id: impl Into<String>,
        label: impl Into<String>,
        metadata: ModuleNodeMetadata,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            parent: None,
            metadata: NodeMetadata::Module(metadata),
        }
    }

    pub fn class(
        id: impl Into<String>,
        label: impl Into<String>,
        parent: impl Into<String>,
        metadata: ClassNodeMetadata,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            parent: Some(parent.into()),
            metadata: NodeMetadata::Class(metadata),
        }
    }

    pub(crate) fn to_json_string(&self) -> String {
        let parent = self
            .parent
            .as_ref()
            .map(|parent| format!(",\"parent\":{}", json_string(parent)))
            .unwrap_or_default();
        format!(
            "{{\"id\":{},\"label\":{}{parent},\"metadata\":{}}}",
            json_string(&self.id),
            json_string(&self.label),
            self.metadata.to_json_string()
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeMetadata {
    Module(ModuleNodeMetadata),
    Class(ClassNodeMetadata),
}

impl NodeMetadata {
    pub(crate) fn is_internal_provider(&self) -> bool {
        matches!(
            self,
            Self::Class(ClassNodeMetadata {
                node_type: ClassNodeType::Provider,
                token,
                ..
            }) if internal_providers().contains(&token.label())
        )
    }

    pub(crate) fn set_internal(&mut self, value: bool) {
        match self {
            Self::Module(metadata) => metadata.internal = value,
            Self::Class(metadata) => metadata.internal = value,
        }
    }

    pub(crate) fn kind_label(&self) -> &'static str {
        match self {
            Self::Module(_) => "module",
            Self::Class(metadata) => metadata.node_type.as_str(),
        }
    }

    fn to_json_string(&self) -> String {
        match self {
            Self::Module(metadata) => metadata.to_json_string(),
            Self::Class(metadata) => metadata.to_json_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleNodeMetadata {
    pub global: bool,
    pub dynamic: bool,
    pub internal: bool,
}

impl ModuleNodeMetadata {
    fn to_json_string(&self) -> String {
        format!(
            "{{\"type\":\"module\",\"global\":{},\"dynamic\":{},\"internal\":{}}}",
            self.global, self.dynamic, self.internal
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassNodeMetadata {
    pub node_type: ClassNodeType,
    pub subtype: Option<super::EnhancerSubtype>,
    pub source_module_name: String,
    pub durable: bool,
    pub static_dependency_tree: bool,
    pub transient: bool,
    pub exported: bool,
    pub scope: ProviderScope,
    pub token: InjectionToken,
    pub init_time: u64,
    pub enhancers: Vec<EnhancerDefinition>,
    pub global: bool,
    pub internal: bool,
}

impl ClassNodeMetadata {
    fn to_json_string(&self) -> String {
        format!(
            "{{\"type\":{},\"sourceModuleName\":{},\"durable\":{},\"static\":{},\"transient\":{},\"exported\":{},\"scope\":{},\"token\":{},\"initTime\":{},\"global\":{},\"internal\":{}}}",
            json_string(self.node_type.as_str()),
            json_string(&self.source_module_name),
            self.durable,
            self.static_dependency_tree,
            self.transient,
            self.exported,
            json_string(scope_name(self.scope)),
            json_string(self.token.label()),
            self.init_time,
            self.global,
            self.internal
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassNodeType {
    Provider,
    Controller,
    Middleware,
    Injectable,
}

impl ClassNodeType {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Provider => "provider",
            Self::Controller => "controller",
            Self::Middleware => "middleware",
            Self::Injectable => "injectable",
        }
    }
}

fn internal_providers() -> HashSet<&'static str> {
    HashSet::from([
        "ApplicationConfig",
        "ModuleRef",
        "HttpAdapterHost",
        "LazyModuleLoader",
        "ExternalContextCreator",
        "ModulesContainer",
        "Reflector",
        "SerializedGraph",
        "REQUEST",
        "INQUIRER",
    ])
}

fn scope_name(scope: ProviderScope) -> &'static str {
    match scope {
        ProviderScope::Singleton => "singleton",
        ProviderScope::Request => "request",
        ProviderScope::Transient => "transient",
    }
}

fn json_string(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len() + 2);
    escaped.push('"');
    for ch in value.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            ch if ch.is_control() => escaped.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => escaped.push(ch),
        }
    }
    escaped.push('"');
    escaped
}
