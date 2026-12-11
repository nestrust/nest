use super::internal_core_module::InternalCoreModule;
use crate::{
    helpers::http_adapter_host::HttpAdapterHost,
    injector::container::NestContainer,
    injector::instance_wrapper::InjectionToken,
    inspector::initialize_on_preview_allowlist::InitializeOnPreviewAllowlist,
    interfaces::module_definition_interface::{ModuleDefinition, NativeProvider},
};
use std::sync::Arc;
pub struct InternalCoreModuleFactory;
impl InternalCoreModuleFactory {
    pub fn create(container: &Arc<NestContainer>) -> ModuleDefinition {
        Self::create_with_overrides(container, &[])
    }
    pub(crate) fn create_with_overrides(
        container: &Arc<NestContainer>,
        overrides: &[crate::interfaces::module_override_interface::ModuleOverride],
    ) -> ModuleDefinition {
        InitializeOnPreviewAllowlist::add(std::any::TypeId::of::<InternalCoreModule>());
        // A weak handle avoids ModulesContainer -> module -> ModulesContainer ownership cycles.
        let modules = Arc::downgrade(&container.getModules());
        use crate::injector::lazy_module_loader::LazyModuleLoader;
        InternalCoreModule::registerWithReflector(
            vec![
                NativeProvider::value(
                    InjectionToken::of::<crate::inspector::SerializedGraph>(),
                    "SerializedGraph",
                    container.serializedGraph(),
                ),
                NativeProvider::value(
                    InjectionToken::of::<LazyModuleLoader>(),
                    "LazyModuleLoader",
                    Arc::new(LazyModuleLoader::with_overrides(
                        container,
                        std::thread::available_parallelism().map_or(1, usize::from),
                        overrides.to_vec(),
                    )),
                ),
                NativeProvider::value(InjectionToken::of::<crate::helpers::external_context_creator::ExternalContextCreator>(),"ExternalContextCreator",Arc::new(crate::helpers::external_context_creator::ExternalContextCreator::fromContainer(container))),
                NativeProvider::value(
                    InjectionToken::of::<HttpAdapterHost>(),
                    "HttpAdapterHost",
                    container.getHttpAdapterHostRef(),
                ),
                NativeProvider::value(
                    InjectionToken::of::<
                        std::sync::Weak<crate::injector::modules_container::ModulesContainer>,
                    >(),
                    "ModulesContainer",
                    Arc::new(modules),
                ),
            ],
            Arc::new(crate::services::Reflector::with_container(container)),
        )
    }
}
