use super::ConfigurableModuleAsyncOptions;
use crate::{
    FactoryProvider, InjectionToken, Instance, ModuleMetadata, Provider, Scope,
    interfaces::modules::ConfigurableModuleMetadata,
    module_utils::{constants::CONFIGURABLE_MODULE_ID, utils::getInjectionProviders},
    utils::random_string_generator::randomStringGenerator,
};
use std::{marker::PhantomData, sync::Arc};

pub(crate) type DefinitionTransform<M, E> = Arc<dyn Fn(M, &E) -> M + Send + Sync>;
pub struct ConfigurableModuleClass<T, E = (), M: ConfigurableModuleMetadata = ModuleMetadata> {
    pub(crate) module: M,
    pub(crate) optionsToken: InjectionToken,
    pub(crate) method: String,
    pub(crate) factoryMethod: String,
    pub(crate) extras: E,
    pub(crate) transform: DefinitionTransform<M, E>,
    pub(crate) alwaysTransient: bool,
    pub(crate) optionsType: PhantomData<fn(T)>,
}
impl<T: Send + Sync + 'static, E, M: ConfigurableModuleMetadata> ConfigurableModuleClass<T, E, M> {
    pub fn register(&self, options: T) -> M::Definition {
        self.registerWithExtras(options, &self.extras)
    }
    pub fn registerWithExtras(&self, options: T, extras: &E) -> M::Definition {
        let mut module = self.module.clone();
        module.addProviders(vec![Provider::value(
            self.optionsToken.clone(),
            "ModuleOptions",
            Arc::new(options),
        )]);
        self.finish(module, extras)
    }
    pub fn registerAsync(
        &self,
        options: ConfigurableModuleAsyncOptions<T, M::Definition>,
    ) -> M::Definition {
        self.registerAsyncWithExtras(options, &self.extras)
    }
    pub fn registerAsyncWithExtras(
        &self,
        options: ConfigurableModuleAsyncOptions<T, M::Definition>,
        extras: &E,
    ) -> M::Definition {
        let mut module = self.module.clone();
        module.addImports(options.imports);
        let inject = options
            .inject
            .iter()
            .map(|dependency| dependency.token.clone())
            .collect::<Vec<_>>();
        let mut providers = getInjectionProviders(&options.provideInjectionTokensFrom, &inject);
        providers.extend(options.providers);
        let factory = options.useFactory;
        providers.push(
            FactoryProvider {
                provide: self.optionsToken.clone(),
                inject: options.inject,
                useFactory: Arc::new(move |args| {
                    let factory = factory.clone();
                    Box::pin(async move { Ok(Arc::new(factory(args).await?) as Instance) })
                }),
                scope: Scope::DEFAULT,
                durable: None,
            }
            .intoProvider("ModuleOptions"),
        );
        module.addProviders(providers);
        self.finish(module, extras)
    }
    fn finish(&self, mut module: M, extras: &E) -> M::Definition {
        if self.alwaysTransient {
            let id = randomStringGenerator();
            module.setDynamicFingerprint(&id);
            module.addProviders(vec![Provider::value(
                InjectionToken::named(CONFIGURABLE_MODULE_ID),
                CONFIGURABLE_MODULE_ID,
                Arc::new(id),
            )]);
        }
        (self.transform)(module, extras).intoDynamic()
    }
    pub fn classMethodName(&self) -> &str {
        &self.method
    }
    pub fn asyncMethodName(&self) -> String {
        format!(
            "{}{}",
            self.method,
            crate::module_utils::constants::ASYNC_METHOD_SUFFIX
        )
    }
    pub fn factoryMethodName(&self) -> &str {
        &self.factoryMethod
    }
}
