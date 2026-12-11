use crate::{
    Reflector,
    injector::{
        instance_wrapper::{DependencySpec, Instance, NativeConstructor, Provider, Scope},
        module::ProviderRegistration,
    },
    interfaces::module_definition_interface::{
        ForwardReference, ModuleDefinition, ModuleMetadata, NativeInjectable, NativeProvider,
    },
};
use nest_common::{
    MetadataReader, Provider as CommonProvider,
    interfaces::modules::{ConfigurableModuleMetadata, ProviderKind},
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, Weak},
};

impl From<CommonProvider> for NativeProvider {
    fn from(provider: CommonProvider) -> Self {
        let (kind, constructor) = match provider.kind {
            ProviderKind::Value(value) => (Provider::Value(value), None),
            ProviderKind::Existing(token) => (Provider::Existing(token), None),
            ProviderKind::Factory { inject, factory } => {
                let tokens = inject.iter().map(|dep| dep.token.clone()).collect();
                let dependencies = inject
                    .into_iter()
                    .map(|dep| {
                        if dep.optional {
                            DependencySpec::optional(dep.token)
                        } else {
                            DependencySpec::required(dep.token)
                        }
                    })
                    .collect();
                (
                    Provider::Factory { inject: tokens },
                    Some(NativeConstructor {
                        dependencies,
                        properties: Vec::new(),
                        factory,
                    }),
                )
            }
        };
        let mut registration = ProviderRegistration::custom(provider.token, provider.name, kind);
        registration.scope = provider.scope;
        registration.durable = provider.durable;
        let mut native = NativeProvider::new(registration);
        native.constructor = constructor;
        native
    }
}

impl ConfigurableModuleMetadata for ModuleMetadata {
    type Definition = ModuleDefinition;
    fn addImports(&mut self, imports: Vec<ModuleDefinition>) {
        self.imports.extend(imports);
    }
    fn addProviders(&mut self, providers: Vec<CommonProvider>) {
        self.providers
            .extend(providers.into_iter().map(NativeProvider::from));
    }
    fn setDynamicFingerprint(&mut self, id: &str) {
        self.dynamicFingerprint
            .get_or_insert_with(String::new)
            .push_str(id);
    }
    fn intoDynamic(self) -> ModuleDefinition {
        ModuleDefinition::dynamic_module(self)
    }
}

struct ConvertedModule {
    _source: Weak<nest_common::ModuleMetadata>,
    target: Weak<ModuleMetadata>,
}
type ModuleConversions = Arc<Mutex<HashMap<(usize, bool), ConvertedModule>>>;

impl From<nest_common::DynamicModule> for ModuleDefinition {
    fn from(definition: nest_common::DynamicModule) -> Self {
        convertModule(definition, &ModuleConversions::default())
    }
}

fn convertModule(
    definition: nest_common::DynamicModule,
    cache: &ModuleConversions,
) -> ModuleDefinition {
    use nest_common::DynamicModule;
    let (source, dynamic) = match definition {
        DynamicModule::Static(source) => (source, false),
        DynamicModule::Dynamic(source) => (source, true),
        DynamicModule::Forward(reference) => {
            let cache = cache.clone();
            return ModuleDefinition::Forward(ForwardReference::new(move || {
                reference
                    .resolve()
                    .map(|definition| convertModule(definition, &cache))
            }));
        }
    };
    let key = (Arc::as_ptr(&source) as usize, dynamic);
    let definition = if dynamic {
        ModuleDefinition::Dynamic
    } else {
        ModuleDefinition::Static
    };
    if let Some(native) = cache
        .lock()
        .unwrap()
        .get(&key)
        .and_then(|cached| cached.target.upgrade())
    {
        return definition(native);
    }

    let mut native = ModuleMetadata::fromProvider(source.module.clone().into());
    native.imports = source
        .imports
        .iter()
        .cloned()
        .map(|import| convertModule(import, cache))
        .collect();
    native.providers = source
        .providers
        .iter()
        .cloned()
        .map(NativeProvider::from)
        .collect();
    native.controllers = source
        .controllers
        .iter()
        .cloned()
        .map(NativeProvider::from)
        .collect();
    native.exports = source.exports.clone();
    native.modulePath = source.modulePath.clone();
    native.global = source.global;
    native.dynamicFingerprint = source.dynamicFingerprint.clone();

    // Keep a single live definition when the same source is imported twice.
    // Weak targets let deferred references hold the cache without retaining modules.
    let mut converted = cache.lock().unwrap();
    if let Some(existing) = converted
        .get(&key)
        .and_then(|cached| cached.target.upgrade())
    {
        return definition(existing);
    }
    let target = Arc::new(native);
    converted.insert(
        key,
        ConvertedModule {
            _source: Arc::downgrade(&source),
            target: Arc::downgrade(&target),
        },
    );
    definition(target)
}

fn builtinProvider<T: Send + Sync + 'static>(
    dependencies: Vec<DependencySpec>,
    create: impl Fn(Vec<Option<Instance>>) -> Result<T, String> + Send + Sync + 'static,
) -> NativeProvider {
    NativeProvider::new(ProviderRegistration::class::<T>(
        std::any::type_name::<T>(),
        Scope::DEFAULT,
        None,
    ))
    .with_constructor(NativeConstructor::sync(dependencies, move |args| {
        Ok(Arc::new(create(args)?) as Instance)
    }))
}

macro_rules! native_pipe_provider {
    ($($pipe:ty),* $(,)?) => {$(
        impl NativeInjectable for $pipe {
            fn provider() -> NativeProvider {
                builtinProvider(Vec::new(), |_| Ok(Self::default()))
            }
        }
    )*};
}

native_pipe_provider!(
    nest_common::DefaultValuePipe,
    nest_common::ParseArrayPipe,
    nest_common::ParseBoolPipe,
    nest_common::ParseDatePipe,
    nest_common::ParseEnumPipe,
    nest_common::ParseFilePipe,
    nest_common::ParseFloatPipe,
    nest_common::ParseIntPipe,
    nest_common::ParseUUIDPipe,
    nest_common::StandardSchemaValidationPipe,
    nest_common::ValidationPipe,
);

fn serializerProvider<T: Send + Sync + 'static>(
    create: fn(Arc<dyn MetadataReader>) -> T,
) -> NativeProvider {
    use crate::injector::instance_wrapper::InjectionToken;
    builtinProvider(
        vec![DependencySpec::required(InjectionToken::of::<Reflector>())],
        move |args| {
            let reflector = args
                .into_iter()
                .next()
                .flatten()
                .ok_or("serializer requires Reflector")?
                .downcast::<Reflector>()
                .map_err(|_| "invalid serializer Reflector")?;
            Ok(create(reflector))
        },
    )
}
impl NativeInjectable for nest_common::ClassSerializerInterceptor {
    fn provider() -> NativeProvider {
        serializerProvider(Self::new)
    }
}
impl NativeInjectable for nest_common::StandardSchemaSerializerInterceptor {
    fn provider() -> NativeProvider {
        serializerProvider(Self::new)
    }
}

use crate::{
    AbstractHttpAdapter, ApplicationConfig, NestApplication, NestApplicationContext,
    adapters::StreamFuture,
    injector::{
        abstract_instance_resolver::InstanceResult, instance_wrapper::InjectionToken,
        module_ref::ModuleRef,
    },
    interfaces::native_transport_interface::{
        NativeMicroservice, NativeTransport, NativeWebSocketAdapter,
    },
    middleware::{
        MiddlewareBuilder,
        builder::{ConfigProxy, MiddlewareEntry, NestModule},
    },
};
use nest_common::{
    GetOrResolveOptions, INestApplication, INestApplicationContext, INestMicroservice,
    ITransportServer, MiddlewareConsumer, WebSocketAdapter,
    interfaces::{ApplicationFuture, MiddlewareConfigProxy, RouteInfo},
};
use std::net::SocketAddr;

impl INestApplicationContext for NestApplicationContext {
    type InstanceResult = InstanceResult;
    fn get(
        &self,
        token: &InjectionToken,
        options: Option<GetOrResolveOptions>,
    ) -> Result<InstanceResult, String> {
        self.get(token, options)
    }
    fn close(&self, signal: Option<String>) -> ApplicationFuture<'_, ()> {
        Box::pin(self.close(signal))
    }
}
impl INestApplication for NestApplication {
    type Context = NestApplicationContext;
    fn getApplicationContext(&self) -> &Self::Context {
        self.getApplicationContext()
    }
    fn init(&self) -> ApplicationFuture<'_, ()> {
        Box::pin(async move { self.init().await.map(|_| ()) })
    }
    fn listen(&self, port: u16) -> ApplicationFuture<'_, SocketAddr> {
        Box::pin(self.listen(port))
    }
    fn close(&self) -> ApplicationFuture<'_, ()> {
        Box::pin(self.close())
    }
}
impl INestMicroservice for NativeMicroservice {
    type Context = NestApplicationContext;
    fn getApplicationContext(&self) -> &Self::Context {
        self.getApplicationContext()
    }
    fn listen(&self) -> ApplicationFuture<'_, ()> {
        Box::pin(self.listen())
    }
    fn close(&self) -> ApplicationFuture<'_, ()> {
        Box::pin(self.close())
    }
}

impl ITransportServer<NestApplicationContext> for dyn NativeTransport {
    fn start(&self, context: NestApplicationContext) -> StreamFuture {
        NativeTransport::start(self, context)
    }
    fn stop(&self) -> StreamFuture {
        NativeTransport::stop(self)
    }
}
impl WebSocketAdapter<NestApplicationContext, Arc<ApplicationConfig>, Arc<dyn AbstractHttpAdapter>>
    for dyn NativeWebSocketAdapter
{
    fn rejectClients(&self) -> Result<(), String> {
        NativeWebSocketAdapter::rejectClients(self)
    }
    fn register(
        &self,
        context: NestApplicationContext,
        config: Arc<ApplicationConfig>,
        server: Arc<dyn AbstractHttpAdapter>,
    ) -> StreamFuture {
        NativeWebSocketAdapter::register(self, context, config, server)
    }
    fn acceptClients(&self) -> Result<(), String> {
        NativeWebSocketAdapter::acceptClients(self)
    }
    fn close(&self) -> StreamFuture {
        NativeWebSocketAdapter::close(self)
    }
}

impl MiddlewareConsumer for MiddlewareBuilder {
    type Entry = MiddlewareEntry;
    type Config<'a> = ConfigProxy<'a>;
    fn apply(&mut self, middleware: Vec<Self::Entry>) -> Self::Config<'_> {
        self.applyEntries(middleware)
    }
}
impl MiddlewareConfigProxy for ConfigProxy<'_> {
    type Result = ();
    fn exclude(self, routes: Vec<RouteInfo>) -> Self {
        self.exclude(routes)
    }
    fn forRoutes(self, routes: Vec<RouteInfo>) -> Result<(), String> {
        self.forRoutes(routes)
    }
}
impl nest_common::NestModule<MiddlewareBuilder, ModuleRef> for dyn NestModule {
    fn configure(&self, consumer: &mut MiddlewareBuilder, module: ModuleRef) -> Result<(), String> {
        NestModule::configure(self, consumer, module)
    }
}
