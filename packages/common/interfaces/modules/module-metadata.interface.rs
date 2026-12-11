use super::{DynamicModule, InjectionToken, NativeInjectable, Provider};
use std::sync::Arc;

#[derive(Clone)]
pub struct ModuleMetadata {
    pub module: Provider,
    pub imports: Vec<DynamicModule>,
    pub providers: Vec<Provider>,
    pub controllers: Vec<Provider>,
    pub exports: Vec<InjectionToken>,
    pub global: bool,
    pub modulePath: Vec<String>,
    pub dynamicFingerprint: Option<String>,
}
impl ModuleMetadata {
    pub fn new<T: Default + Send + Sync + 'static>(name: &str) -> Self {
        Self::fromProvider(Provider::class::<T>(name))
    }

    pub fn fromInjectable<T: NativeInjectable>() -> Self {
        Self::fromProvider(T::provider())
    }

    pub fn fromProvider(module: Provider) -> Self {
        Self {
            module,
            imports: Vec::new(),
            providers: Vec::new(),
            controllers: Vec::new(),
            exports: Vec::new(),
            global: false,
            modulePath: Vec::new(),
            dynamicFingerprint: None,
        }
    }
}

pub trait NativeModule: Send + Sync + 'static {
    fn definition() -> DynamicModule;
}

/// Configuration metadata plus the native application's module definition type.
pub trait ConfigurableModuleMetadata: Clone {
    type Definition: Clone;
    fn addImports(&mut self, imports: Vec<Self::Definition>);
    fn addProviders(&mut self, providers: Vec<Provider>);
    fn setDynamicFingerprint(&mut self, id: &str);
    fn intoDynamic(self) -> Self::Definition;
}
impl ConfigurableModuleMetadata for ModuleMetadata {
    type Definition = DynamicModule;
    fn addImports(&mut self, imports: Vec<DynamicModule>) {
        self.imports.extend(imports);
    }
    fn addProviders(&mut self, providers: Vec<Provider>) {
        self.providers.extend(providers);
    }
    fn setDynamicFingerprint(&mut self, id: &str) {
        self.dynamicFingerprint
            .get_or_insert_with(String::new)
            .push_str(id);
    }
    fn intoDynamic(self) -> DynamicModule {
        DynamicModule::Dynamic(Arc::new(self))
    }
}
