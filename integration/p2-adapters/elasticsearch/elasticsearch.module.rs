use elasticsearch_nest::{
    ElasticsearchModuleOptions, ElasticsearchService, ElasticsearchServiceError,
};
use nest_core::{
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, NativeProvider},
};
use std::sync::Arc;

#[derive(Default)]
pub struct ElasticsearchModule;

impl ElasticsearchModule {
    pub fn register(
        options: ElasticsearchModuleOptions,
    ) -> Result<ModuleDefinition, ElasticsearchServiceError> {
        Ok(Self::register_service(ElasticsearchService::new(options)?))
    }

    pub fn register_service(service: ElasticsearchService) -> ModuleDefinition {
        let token = InjectionToken::of::<ElasticsearchService>();
        let provider =
            NativeProvider::value(token.clone(), "ElasticsearchService", Arc::new(service));
        crate::module::<Self>("ElasticsearchModule", token, provider)
    }
}
