use super::ConfigurableModuleClass;
use crate::{InjectionToken, ModuleMetadata, interfaces::modules::ConfigurableModuleMetadata};
pub struct ConfigurableModuleHost<T, E = (), M: ConfigurableModuleMetadata = ModuleMetadata> {
    pub ConfigurableModuleClass: ConfigurableModuleClass<T, E, M>,
    pub MODULE_OPTIONS_TOKEN: InjectionToken,
}
