//! Source: nestjs-upstream/packages/core/injector/modules-container.ts.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::core::metadata::{ModuleId, ModuleMetadata};

static APPLICATION_ID_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModulesContainer {
    application_id: String,
    names: Vec<String>,
    modules: HashMap<ModuleId, ModuleMetadata>,
    rpc_targets: Vec<String>,
}

impl Default for ModulesContainer {
    fn default() -> Self {
        Self {
            application_id: next_application_id(),
            names: Vec::new(),
            modules: HashMap::new(),
            rpc_targets: Vec::new(),
        }
    }
}

impl ModulesContainer {
    pub fn application_id(&self) -> &str {
        &self.application_id
    }

    pub fn add(&mut self, name: impl Into<String>) {
        self.names.push(name.into());
    }

    pub fn names(&self) -> &[String] {
        &self.names
    }

    pub fn add_module(&mut self, module: ModuleMetadata) {
        self.names.push(module.id.as_str().to_owned());
        self.modules.insert(module.id.clone(), module);
    }

    pub fn get(&self, id: &ModuleId) -> Option<&ModuleMetadata> {
        self.modules.get(id)
    }

    pub fn get_by_id(&self, id: &str) -> Option<&ModuleMetadata> {
        self.modules
            .values()
            .find(|module| module.id.as_str() == id)
    }

    pub fn values(&self) -> impl Iterator<Item = &ModuleMetadata> {
        self.modules.values()
    }

    pub fn ordered_values(&self) -> impl Iterator<Item = &ModuleMetadata> {
        self.names
            .iter()
            .filter_map(|name| self.modules.get(&ModuleId::named(name.clone())))
    }

    pub fn add_rpc_target(&mut self, target: impl Into<String>) {
        self.rpc_targets.push(target.into());
    }

    pub fn rpc_targets(&self) -> &[String] {
        &self.rpc_targets
    }
}

fn next_application_id() -> String {
    let counter = APPLICATION_ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("application-{counter:021}")
}
