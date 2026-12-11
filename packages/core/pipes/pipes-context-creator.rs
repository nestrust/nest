use super::pipes_consumer::PipeTransform;
use crate::helpers::context_creator::ContextCreator;
#[derive(Default)]
pub struct PipesContextCreator;
impl ContextCreator<PipeTransform> for PipesContextCreator {}
impl PipesContextCreator {
    pub fn create(
        &self,
        global: &[PipeTransform],
        class: &[PipeTransform],
        method: &[PipeTransform],
    ) -> Vec<PipeTransform> {
        self.createContext(global, class, method)
    }
    pub fn getGlobalMetadata(&self, global: &[PipeTransform]) -> Vec<PipeTransform> {
        global.to_vec()
    }
}
