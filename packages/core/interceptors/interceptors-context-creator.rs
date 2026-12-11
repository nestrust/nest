use super::interceptors_consumer::NestInterceptor;
use crate::helpers::context_creator::ContextCreator;
#[derive(Default)]
pub struct InterceptorsContextCreator;
impl ContextCreator<NestInterceptor> for InterceptorsContextCreator {}
impl InterceptorsContextCreator {
    pub fn create(
        &self,
        global: &[NestInterceptor],
        class: &[NestInterceptor],
        method: &[NestInterceptor],
    ) -> Vec<NestInterceptor> {
        self.createContext(global, class, method)
    }
    pub fn getGlobalMetadata(&self, global: &[NestInterceptor]) -> Vec<NestInterceptor> {
        global.to_vec()
    }
}
