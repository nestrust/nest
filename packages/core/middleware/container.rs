use super::builder::MiddlewareConfiguration;
use std::sync::{Arc, RwLock};
pub type ModuleConfigurations = Vec<(String, Arc<[MiddlewareConfiguration]>)>;
#[derive(Default)]
struct State {
    manual: ModuleConfigurations,
    generated: ModuleConfigurations,
}
#[derive(Default)]
pub struct MiddlewareContainer {
    configurations: RwLock<State>,
}
impl MiddlewareContainer {
    pub fn addConfig(&self, config: Vec<MiddlewareConfiguration>, moduleKey: impl Into<String>) {
        let moduleKey = moduleKey.into();
        let mut state = self.configurations.write().unwrap();
        let c = &mut state.manual;
        if let Some((_, values)) = c.iter_mut().find(|(k, _)| *k == moduleKey) {
            let mut combined = values.to_vec();
            combined.extend(config);
            *values = combined.into()
        } else {
            c.push((moduleKey, config.into()))
        }
    }
    pub fn getConfigs(&self) -> Vec<MiddlewareConfiguration> {
        self.getConfigurations()
            .into_iter()
            .flat_map(|(_, configs)| configs.to_vec())
            .collect()
    }
    /// Snapshot module-ordered entries; read lock is released before callbacks run.
    pub fn getConfigurations(&self) -> ModuleConfigurations {
        let state = self.configurations.read().unwrap();
        state
            .manual
            .iter()
            .chain(&state.generated)
            .cloned()
            .collect()
    }
    pub fn replaceGeneratedConfigurations(&self, config: ModuleConfigurations) {
        let previous =
            std::mem::replace(&mut self.configurations.write().unwrap().generated, config);
        drop(previous);
    }
    pub fn getMiddlewareCollection(
        &self,
        moduleKey: &str,
    ) -> Option<Arc<[MiddlewareConfiguration]>> {
        let configs = self.getConfigurations();
        let mut matching = configs.into_iter().filter(|(key, _)| key == moduleKey);
        let (_, first) = matching.next()?;
        let mut result = first.to_vec();
        for (_, rest) in matching {
            result.extend(rest.iter().cloned());
        }
        Some(result.into())
    }
}
