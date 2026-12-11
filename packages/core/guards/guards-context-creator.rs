use super::guards_consumer::Guard;
use crate::helpers::context_creator::ContextCreator;
#[derive(Default)]
pub struct GuardsContextCreator;
impl ContextCreator<Guard> for GuardsContextCreator {}
impl GuardsContextCreator {
    pub fn create(&self, global: &[Guard], class: &[Guard], method: &[Guard]) -> Vec<Guard> {
        self.createContext(global, class, method)
    }
    pub fn getGlobalMetadata(&self, global: &[Guard]) -> Vec<Guard> {
        global.to_vec()
    }
}
