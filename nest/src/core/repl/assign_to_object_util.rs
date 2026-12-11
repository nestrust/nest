//! Source: nestjs-upstream/packages/core/repl/assign-to-object.util.ts.

use std::collections::BTreeMap;

use crate::core::metadata::{InjectionToken, ModuleId};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReplObject {
    properties: BTreeMap<String, ReplPropertyDescriptor>,
}

impl ReplObject {
    pub fn define_property(&mut self, name: impl Into<String>, descriptor: ReplPropertyDescriptor) {
        self.properties.insert(name.into(), descriptor);
    }

    pub fn get_own_property_descriptor(&self, name: &str) -> Option<&ReplPropertyDescriptor> {
        self.properties.get(name)
    }

    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.properties
            .iter()
            .filter_map(|(key, descriptor)| descriptor.enumerable.then_some(key))
    }

    pub fn properties(&self) -> &BTreeMap<String, ReplPropertyDescriptor> {
        &self.properties
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplPropertyDescriptor {
    pub value: ReplValue,
    pub enumerable: bool,
    pub configurable: bool,
    pub writable: bool,
    pub getter: Option<String>,
    pub setter: Option<String>,
}

impl ReplPropertyDescriptor {
    pub fn data(value: impl Into<ReplValue>) -> Self {
        Self {
            value: value.into(),
            enumerable: true,
            configurable: true,
            writable: true,
            getter: None,
            setter: None,
        }
    }

    pub fn non_writable(value: impl Into<ReplValue>) -> Self {
        Self {
            writable: false,
            ..Self::data(value)
        }
    }

    pub fn accessor(getter: impl Into<String>, value: impl Into<ReplValue>) -> Self {
        Self {
            value: value.into(),
            enumerable: true,
            configurable: true,
            writable: false,
            getter: Some(getter.into()),
            setter: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ReplValue {
    #[default]
    Unit,
    Text(String),
    Token(InjectionToken),
    Module(ModuleId),
    Function(String),
}

impl From<&str> for ReplValue {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for ReplValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<InjectionToken> for ReplValue {
    fn from(value: InjectionToken) -> Self {
        Self::Token(value)
    }
}

impl From<ModuleId> for ReplValue {
    fn from(value: ModuleId) -> Self {
        Self::Module(value)
    }
}

/// `assignToObject` analogue: copy enumerable own properties with descriptors.
pub fn assign_to_object<'a>(target: &'a mut ReplObject, source: &ReplObject) -> &'a mut ReplObject {
    for key in source.keys() {
        if let Some(descriptor) = source.get_own_property_descriptor(key) {
            target.define_property(key.clone(), descriptor.clone());
        }
    }

    target
}
