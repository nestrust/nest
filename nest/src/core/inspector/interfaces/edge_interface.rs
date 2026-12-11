//! Source: nestjs-upstream/packages/core/inspector/interfaces/edge.interface.ts.

use std::collections::HashSet;

use crate::core::metadata::InjectionToken;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub id: String,
    pub source: String,
    pub target: String,
    pub metadata: EdgeMetadata,
}

impl Edge {
    pub fn module_to_module(
        source: impl Into<String>,
        target: impl Into<String>,
        source_module_name: impl Into<String>,
        target_module_name: impl Into<String>,
    ) -> Self {
        Self {
            id: String::new(),
            source: source.into(),
            target: target.into(),
            metadata: EdgeMetadata::ModuleToModule {
                source_module_name: source_module_name.into(),
                target_module_name: target_module_name.into(),
            },
        }
    }

    pub fn class_to_class(
        source: impl Into<String>,
        target: impl Into<String>,
        source_module_name: impl Into<String>,
        target_module_name: impl Into<String>,
        source_class_token: InjectionToken,
        target_class_token: InjectionToken,
        injection_type: InjectionType,
    ) -> Self {
        Self {
            id: String::new(),
            source: source.into(),
            target: target.into(),
            metadata: EdgeMetadata::ClassToClass {
                source_module_name: source_module_name.into(),
                target_module_name: target_module_name.into(),
                source_class_name: source_class_token.label().to_owned(),
                target_class_name: target_class_token.label().to_owned(),
                source_class_token,
                target_class_token,
                injection_type,
                key_or_index: None,
                internal: false,
            },
        }
    }

    pub(crate) fn deterministic_payload(&self) -> String {
        format!(
            "{}|{}|{}",
            self.source,
            self.target,
            self.metadata.deterministic_payload()
        )
    }

    pub(crate) fn to_json_string(&self) -> String {
        format!(
            "{{\"id\":{},\"source\":{},\"target\":{},\"metadata\":{}}}",
            json_string(&self.id),
            json_string(&self.source),
            json_string(&self.target),
            self.metadata.to_json_string()
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EdgeMetadata {
    ModuleToModule {
        source_module_name: String,
        target_module_name: String,
    },
    ClassToClass {
        source_module_name: String,
        target_module_name: String,
        source_class_name: String,
        target_class_name: String,
        source_class_token: InjectionToken,
        target_class_token: InjectionToken,
        injection_type: InjectionType,
        key_or_index: Option<String>,
        internal: bool,
    },
}

impl EdgeMetadata {
    pub(crate) fn kind_label(&self) -> &'static str {
        match self {
            Self::ModuleToModule { .. } => "module-to-module",
            Self::ClassToClass { .. } => "class-to-class",
        }
    }

    pub(crate) fn touches_internal_provider(&self) -> bool {
        match self {
            Self::ClassToClass {
                source_class_token,
                target_class_token,
                ..
            } => {
                let internal = internal_providers();
                internal.contains(&source_class_token.label())
                    || internal.contains(&target_class_token.label())
            }
            Self::ModuleToModule { .. } => false,
        }
    }

    pub(crate) fn set_internal(&mut self, value: bool) {
        if let Self::ClassToClass { internal, .. } = self {
            *internal = value;
        }
    }

    fn deterministic_payload(&self) -> String {
        match self {
            Self::ModuleToModule {
                source_module_name,
                target_module_name,
            } => format!("module-to-module|{source_module_name}|{target_module_name}"),
            Self::ClassToClass {
                source_module_name,
                target_module_name,
                source_class_name,
                target_class_name,
                injection_type,
                key_or_index,
                ..
            } => format!(
                "class-to-class|{source_module_name}|{target_module_name}|{source_class_name}|{target_class_name}|{}|{}",
                injection_type.as_str(),
                key_or_index.as_deref().unwrap_or("")
            ),
        }
    }

    fn to_json_string(&self) -> String {
        match self {
            Self::ModuleToModule {
                source_module_name,
                target_module_name,
            } => format!(
                "{{\"type\":\"module-to-module\",\"sourceModuleName\":{},\"targetModuleName\":{}}}",
                json_string(source_module_name),
                json_string(target_module_name)
            ),
            Self::ClassToClass {
                source_module_name,
                target_module_name,
                source_class_name,
                target_class_name,
                injection_type,
                key_or_index,
                internal,
                ..
            } => {
                let key_or_index = key_or_index
                    .as_ref()
                    .map(|value| format!(",\"keyOrIndex\":{}", json_string(value)))
                    .unwrap_or_default();
                format!(
                    "{{\"type\":\"class-to-class\",\"sourceModuleName\":{},\"targetModuleName\":{},\"sourceClassName\":{},\"targetClassName\":{},\"injectionType\":{}{key_or_index},\"internal\":{}}}",
                    json_string(source_module_name),
                    json_string(target_module_name),
                    json_string(source_class_name),
                    json_string(target_class_name),
                    json_string(injection_type.as_str()),
                    internal
                )
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InjectionType {
    Constructor,
    Property,
    Decorator,
}

impl InjectionType {
    fn as_str(self) -> &'static str {
        match self {
            Self::Constructor => "constructor",
            Self::Property => "property",
            Self::Decorator => "decorator",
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
