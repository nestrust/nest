use cache_manager::{CacheManager, CacheManagerOptions};
use nest_core::{
    hooks::NativeLifecycle,
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, NativeProvider},
};
use std::sync::Arc;

#[derive(Default)]
pub struct CacheModule;

impl CacheModule {
    pub fn register(options: CacheManagerOptions) -> ModuleDefinition {
        let token = InjectionToken::of::<CacheManager>();
        let provider = NativeProvider::value(
            token.clone(),
            "CacheManager",
            Arc::new(CacheManager::new(options)),
        )
        .with_lifecycle(NativeLifecycle {
            onModuleDestroy: Some(Arc::new(|instance, _| {
                Box::pin(async move {
                    let cache = instance
                        .downcast::<CacheManager>()
                        .map_err(|_| "invalid CacheManager provider")?;
                    cache
                        .onModuleDestroy()
                        .await
                        .map_err(|error| error.to_string())
                })
            })),
            ..Default::default()
        });
        crate::module::<Self>("CacheModule", vec![(token, provider)])
    }
}
