use crate::injector::instance_wrapper::{
    InjectionToken, Instance, NativeConstructor, Provider, Scope,
};
use crate::injector::module::ProviderRegistration;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock, Weak};
use std::thread::ThreadId;

#[derive(Clone)]
pub struct NativeProvider {
    pub registration: ProviderRegistration,
    pub constructor: Option<NativeConstructor>,
    pub lifecycle: crate::hooks::NativeLifecycle,
    pub controller: Option<NativeControllerMetadata>,
    pub inherited_http_enhancers: Vec<NativeHttpEnhancerMetadata>,
    pub own_http_enhancers: Option<NativeHttpEnhancerMetadata>,
    pub external_enhancers:
        Vec<crate::helpers::external_context_creator::NativeExternalEnhancerMetadata>,
    pub metadata: Vec<NativeMetadataEntry>,
    pub enhancer_references: Vec<NativeEnhancerReference>,
}
impl NativeProvider {
    pub fn new(registration: ProviderRegistration) -> Self {
        Self {
            registration,
            constructor: None,
            lifecycle: Default::default(),
            controller: None,
            inherited_http_enhancers: Vec::new(),
            own_http_enhancers: None,
            external_enhancers: Vec::new(),
            metadata: Vec::new(),
            enhancer_references: Vec::new(),
        }
    }
    pub fn with_metadata(mut self, metadata: Vec<NativeMetadataEntry>) -> Self {
        self.metadata.extend(metadata);
        self
    }
    /// Explicit descriptor inheritance for Rust composition. Parents are applied
    /// in order, followed by the child's own entries. No constructors or routes
    /// are inherited; inherited method metadata refers to child method names.
    pub fn with_metadata_from(mut self, parents: Vec<NativeProvider>) -> Self {
        let mut inherited = parents
            .iter()
            .flat_map(|p| p.external_enhancers.iter().cloned())
            .collect::<Vec<_>>();
        inherited.append(&mut self.external_enhancers);
        self.external_enhancers = inherited;
        if !self.external_enhancers.is_empty() {
            self.registration.entry = true;
        }
        let mut http = Vec::new();
        for parent in &parents {
            http.extend(parent.inherited_http_enhancers.iter().cloned());
            http.extend(parent.own_http_enhancers.iter().cloned());
        }
        http.append(&mut self.inherited_http_enhancers);
        self.inherited_http_enhancers = http;
        let mut references = parents
            .iter()
            .flat_map(|parent| {
                parent
                    .enhancer_references
                    .iter()
                    .filter(|reference| reference.parameter.is_none())
                    .cloned()
            })
            .collect::<Vec<_>>();
        references.append(&mut self.enhancer_references);
        self.enhancer_references = references;
        let mut entries = Vec::<NativeMetadataEntry>::new();
        for entry in parents
            .into_iter()
            .flat_map(|p| p.metadata)
            .chain(self.metadata)
        {
            if entry.key == crate::repl::native_functions::NATIVE_METHODS_METADATA
                && entry.method.is_none()
            {
                continue;
            }
            entries.retain(|old| old.key != entry.key || old.method != entry.method);
            entries.push(entry);
        }
        self.metadata = entries;
        self
    }
    /// Compile-time method discovery for native REPL and metadata consumers.
    pub fn with_public_methods(mut self, methods: Vec<String>) -> Self {
        use crate::services::reflector_service::MetadataValue;
        let key = crate::repl::native_functions::NATIVE_METHODS_METADATA;
        self.metadata
            .retain(|entry| entry.key != key || entry.method.is_some());
        self.metadata.push(NativeMetadataEntry {
            key: key.into(),
            method: None,
            value: MetadataValue::Array(methods.into_iter().map(MetadataValue::String).collect()),
        });
        self
    }
    pub fn with_external_enhancers(
        mut self,
        metadata: crate::helpers::external_context_creator::NativeExternalEnhancerMetadata,
    ) -> Self {
        self.external_enhancers.push(metadata);
        self.registration.entry = true;
        self
    }
    pub fn with_enhancer_references(mut self, references: Vec<NativeEnhancerReference>) -> Self {
        self.enhancer_references.extend(references);
        self
    }
    pub fn with_http_enhancers(mut self, metadata: NativeHttpEnhancerMetadata) -> Self {
        self.own_http_enhancers = Some(metadata);
        self
    }
    pub fn with_controller(mut self, metadata: NativeControllerMetadata) -> Self {
        self.controller = Some(metadata);
        self
    }
    pub fn with_lifecycle(mut self, lifecycle: crate::hooks::NativeLifecycle) -> Self {
        self.lifecycle = lifecycle;
        self
    }
    pub fn with_constructor(mut self, constructor: NativeConstructor) -> Self {
        self.constructor = Some(constructor);
        self
    }
    pub fn value(token: InjectionToken, name: &str, value: Instance) -> Self {
        Self::new(ProviderRegistration::custom(
            token,
            name,
            Provider::Value(value),
        ))
    }
}
/// Rust compile-time reflection contracts. Both macros and hand-written registration
/// use these same descriptors; no global mutable metadata registry is needed.
/// Declarative graph metadata, without executing a route or enhancer factory.
#[derive(Clone)]
pub struct NativeEnhancerReference {
    pub parameter: Option<usize>,
    pub token: Option<InjectionToken>,
    pub name: String,
    pub method: Option<String>,
    pub subtype: crate::constants::EnhancerSubtype,
}
pub use nest_common::contracts::metadata::NativeMetadataEntry;
pub trait NativeInjectable: Send + Sync + 'static {
    fn provider() -> NativeProvider;
}
pub trait NativeController: NativeInjectable {}
pub trait NativeModule: Send + Sync + 'static {
    fn definition() -> ModuleDefinition;
}
pub type HttpEnhancerFactory = Arc<
    dyn Fn(
            &crate::ModuleRef,
            &InjectionToken,
        ) -> crate::router::router_execution_context::NativeHttpEnhancers
        + Send
        + Sync,
>;
#[derive(Clone)]
pub struct NativeHttpEnhancerMetadata {
    pub registrations: Vec<NativeProvider>,
    pub class: HttpEnhancerFactory,
    pub methods: std::collections::BTreeMap<String, HttpEnhancerFactory>,
}
#[derive(Clone)]
pub struct NativeControllerMetadata {
    pub enhancers: Vec<NativeProvider>,
    pub paths: Vec<String>,
    pub version: Option<Vec<Option<String>>>,
    pub host: Option<String>,
    /// Additional host alternatives; an empty list uses the legacy `host`.
    pub hosts: Vec<String>,
    pub routes: fn(
        crate::injector::module_ref::ModuleRef,
    ) -> Vec<crate::router::paths_explorer::RouteDefinition>,
}
#[derive(Clone)]
pub struct ModuleMetadata {
    pub module: NativeProvider,
    pub imports: Vec<ModuleDefinition>,
    pub providers: Vec<NativeProvider>,
    pub controllers: Vec<NativeProvider>,
    pub exports: Vec<InjectionToken>,
    pub global: bool,
    pub modulePath: Vec<String>,
    /// Optional compile-time registration of NestModule::configure.
    pub middlewareConfigurer: Option<crate::middleware::builder::MiddlewareConfigurer>,
    /// Explicit canonical data for the deep-hash strategy. A closure cannot be serialized.
    pub dynamicFingerprint: Option<String>,
    pub dynamicIdentity: u64,
}
static IDENTITY: AtomicU64 = AtomicU64::new(1);
impl ModuleMetadata {
    pub fn withMiddleware<T: crate::middleware::builder::NestModule>(mut self) -> Self {
        self.middlewareConfigurer = Some(|instance, consumer, module| {
            let instance = instance
                .downcast::<T>()
                .map_err(|_| "module middleware configurer type mismatch".to_owned())?;
            instance.configure(consumer, module)
        });
        self
    }
    pub fn new<T: Default + Send + Sync + 'static>(name: &str) -> Self {
        Self::fromProvider(
            NativeProvider::new(ProviderRegistration::class::<T>(name, Scope::DEFAULT, None))
                .with_constructor(NativeConstructor::sync(Vec::new(), |_| {
                    Ok(Arc::new(T::default()) as Instance)
                })),
        )
    }
    /// Module classes participate in the same DI and lifecycle pipeline as
    /// providers. This supports module constructors without requiring Default.
    pub fn fromInjectable<T: NativeInjectable>() -> Self {
        Self::fromProvider(T::provider())
    }
    pub(crate) fn fromProvider(module: NativeProvider) -> Self {
        Self {
            module,
            imports: Vec::new(),
            providers: Vec::new(),
            controllers: Vec::new(),
            exports: Vec::new(),
            global: false,
            modulePath: Vec::new(),
            middlewareConfigurer: None,
            dynamicFingerprint: None,
            dynamicIdentity: IDENTITY.fetch_add(1, Ordering::Relaxed),
        }
    }
}
/// A successful forward reference is published once; failed attempts are retryable.
/// User code is never executed under the state mutex. The compiler owns its own
/// cache (matching upstream's compiler-local WeakMap); direct resolve() callers
/// retain the reference-local cache for compatibility with the native API.
#[derive(Clone)]
pub struct ForwardReference {
    resolver: Arc<dyn Fn() -> Result<Option<ModuleDefinition>, String> + Send + Sync>,
    identity: Arc<()>,
    cache: Arc<ForwardResolution>,
}
#[derive(Default)]
enum ForwardState {
    #[default]
    Empty,
    Resolving(ThreadId),
    Ready(ModuleDefinition),
}
#[derive(Default)]
pub(crate) struct ForwardResolution {
    state: Mutex<ForwardState>,
    ready: Condvar,
}
// Protect against cycles of synchronous forward resolvers waiting on other
// resolver owners, including on different OS threads. It cannot detect arbitrary
// joins or locks acquired by application callbacks.
static FORWARD_WAITS: OnceLock<Mutex<HashMap<ThreadId, ThreadId>>> = OnceLock::new();
struct ForwardWait(ThreadId);
impl ForwardWait {
    fn register(waiter: ThreadId, owner: ThreadId) -> Result<Self, String> {
        let mut waits = FORWARD_WAITS.get_or_init(Default::default).lock().unwrap();
        let mut cursor = owner;
        // A waiter has at most one edge. Check before inserting to avoid a cycle.
        loop {
            if cursor == waiter {
                return Err("circular forward reference resolution".into());
            }
            match waits.get(&cursor) {
                Some(next) => cursor = *next,
                None => break,
            }
        }
        waits.insert(waiter, owner);
        Ok(Self(waiter))
    }
}
impl Drop for ForwardWait {
    fn drop(&mut self) {
        FORWARD_WAITS
            .get_or_init(Default::default)
            .lock()
            .unwrap()
            .remove(&self.0);
    }
}
impl ForwardResolution {
    pub(crate) fn resolve_optional(
        &self,
        reference: &ForwardReference,
    ) -> Result<Option<ModuleDefinition>, String> {
        let current = std::thread::current().id();
        let mut state = self.state.lock().unwrap();
        loop {
            match &*state {
                ForwardState::Ready(result) => return Ok(Some(result.clone())),
                ForwardState::Empty => {
                    *state = ForwardState::Resolving(current);
                    break;
                }
                ForwardState::Resolving(owner) => {
                    let wait = ForwardWait::register(current, *owner)?;
                    state = self.ready.wait(state).unwrap();
                    drop(wait);
                }
            }
        }
        drop(state);
        // Reset the flight even if an application resolver unwinds. Preserve
        // the panic for the caller rather than poisoning this cache or hanging
        // other callers forever.
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let result = (reference.resolver)()?;
            if matches!(result, Some(ModuleDefinition::Forward(_))) {
                return Err("forward reference must resolve to a static or dynamic module".into());
            }
            Ok(result)
        }));
        let mut state = self.state.lock().unwrap();
        *state = match &result {
            Ok(Ok(Some(definition))) => ForwardState::Ready(definition.clone()),
            _ => ForwardState::Empty,
        };
        drop(state);
        self.ready.notify_all();
        match result {
            Ok(result) => result,
            Err(panic) => std::panic::resume_unwind(panic),
        }
    }
}
impl ForwardReference {
    pub fn new(f: impl Fn() -> Result<ModuleDefinition, String> + Send + Sync + 'static) -> Self {
        Self::optional(move || f().map(Some))
    }
    /// None corresponds to an unresolved JS null/undefined. It is not cached.
    /// Resolver errors are separate from absence and are also retryable.
    pub fn optional(
        f: impl Fn() -> Result<Option<ModuleDefinition>, String> + Send + Sync + 'static,
    ) -> Self {
        Self {
            resolver: Arc::new(f),
            identity: Arc::new(()),
            cache: Arc::new(ForwardResolution::default()),
        }
    }
    pub(crate) fn identity(&self) -> Weak<()> {
        Arc::downgrade(&self.identity)
    }
    pub fn try_resolve(&self) -> Result<Option<ModuleDefinition>, String> {
        self.cache.resolve_optional(self)
    }
    pub fn resolve(&self) -> Result<ModuleDefinition, String> {
        self.try_resolve()?
            .ok_or_else(|| "forward reference is not resolved yet".to_owned())
    }
}
#[derive(Clone)]
pub enum ModuleDefinition {
    Static(Arc<ModuleMetadata>),
    Dynamic(Arc<ModuleMetadata>),
    Forward(ForwardReference),
}
impl ModuleDefinition {
    pub fn static_module(metadata: ModuleMetadata) -> Self {
        Self::Static(Arc::new(metadata))
    }
    pub fn dynamic_module(mut metadata: ModuleMetadata) -> Self {
        metadata.dynamicIdentity = IDENTITY.fetch_add(1, Ordering::Relaxed);
        Self::Dynamic(Arc::new(metadata))
    }
}
