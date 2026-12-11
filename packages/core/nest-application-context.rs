use crate::errors::exception_handler::LogSink;
use crate::{
    hooks::{HookPhase, HookProgress, call_module_progress},
    injector::{
        abstract_instance_resolver::InstanceResult,
        container::NestContainer,
        instance_wrapper::{ContextId, InjectionToken, Instance},
        module::Module,
        module_ref::{ModuleRef, ModuleRefGetOrResolveOpts},
        settlement_signal::SettlementSignal,
    },
    interfaces::module_definition_interface::ModuleDefinition,
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

pub use nest_common::interfaces::nest_application_context_options::LoggerOptions;
struct LoggerState {
    sink: Option<LogSink>,
    buffering: bool,
    flushOnOverride: bool,
    buffered: Vec<String>,
    pending: VecDeque<(LogSink, String)>,
    draining: bool,
}
/// Application-local counterpart of Nest's global logger buffer.
/// Sink callbacks are serialized and never called with the mutex held.
pub(crate) struct ApplicationLogger {
    state: Mutex<LoggerState>,
    autoFlush: bool,
}
impl ApplicationLogger {
    pub(crate) fn new(options: &LoggerOptions) -> Self {
        Self {
            state: Mutex::new(LoggerState {
                sink: options.sink.clone(),
                buffering: options.bufferLogs,
                flushOnOverride: options.autoFlushLogs,
                buffered: Vec::new(),
                pending: VecDeque::new(),
                draining: false,
            }),
            autoFlush: options.autoFlushLogs,
        }
    }
    fn start_drain(state: &mut LoggerState) -> bool {
        if !state.draining && !state.pending.is_empty() {
            state.draining = true;
            true
        } else {
            false
        }
    }
    fn drain(&self) {
        loop {
            let item = {
                let mut state = self.state.lock().unwrap();
                match state.pending.pop_front() {
                    Some(item) => item,
                    None => {
                        state.draining = false;
                        return;
                    }
                }
            };
            // A broken user log sink must not prevent DI cleanup.
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (item.0)(&item.1))).is_err()
            {
                eprintln!("Nest application log sink panicked");
            }
        }
    }
    pub(crate) fn log(&self, message: impl Into<String>) {
        let message = message.into();
        let drain = {
            let mut state = self.state.lock().unwrap();
            if state.buffering {
                state.buffered.push(message);
            } else if let Some(sink) = state.sink.clone() {
                state.pending.push_back((sink, message));
            }
            Self::start_drain(&mut state)
        };
        if drain {
            self.drain();
        }
    }
    fn flush_locked(state: &mut LoggerState) {
        state.buffering = false;
        let buffered = std::mem::take(&mut state.buffered);
        if let Some(sink) = state.sink.clone() {
            state
                .pending
                .extend(buffered.into_iter().map(|message| (sink.clone(), message)));
        }
    }
    pub(crate) fn useLogger(&self, logger: Option<LogSink>) {
        let (drain, old) = {
            let mut state = self.state.lock().unwrap();
            let old = std::mem::replace(&mut state.sink, logger);
            if state.flushOnOverride {
                Self::flush_locked(&mut state);
            }
            (Self::start_drain(&mut state), old)
        };
        drop(old);
        if drain {
            self.drain();
        }
    }
    pub(crate) fn flushLogs(&self) {
        let drain = {
            let mut state = self.state.lock().unwrap();
            Self::flush_locked(&mut state);
            Self::start_drain(&mut state)
        };
        if drain {
            self.drain();
        }
    }
    pub(crate) fn flushLogsOnOverride(&self) {
        self.state.lock().unwrap().flushOnOverride = true;
    }
    pub(crate) fn flushLogsIfAutoFlushEnabled(&self) {
        if self.autoFlush {
            self.flushLogs();
        }
    }
}
#[derive(Default)]
struct State {
    initialized: bool,
    initialization_error: Option<String>,
    closing: bool,
    closed: bool,
    shutdown_progress: usize,
    hook_progress: Arc<HookProgress>,
    shutdown_first_error: Option<String>,
    shutdown_signal: Option<String>,
    shutdown_error: Option<String>,
    initialization: Option<Arc<SettlementSignal>>,
    shutdown: Option<Arc<SettlementSignal>>,
}
struct Operation {
    state: Arc<Mutex<State>>,
    signal: Arc<SettlementSignal>,
    is_init: bool,
    finished: bool,
}
impl Operation {
    fn finish(mut self, result: Result<(), String>) -> Result<(), String> {
        {
            let mut state = self.state.lock().unwrap();
            if self.is_init {
                state.initialized = result.is_ok();
                state.initialization_error = result.as_ref().err().cloned();
                state.initialization = None;
            } else {
                state.closed = true;
                state.initialized = false;
                state.shutdown_error = result.as_ref().err().cloned();
                state.shutdown = None;
            }
        }
        match &result {
            Ok(()) => self.signal.complete(),
            Err(error) => self.signal.error(error.as_str()),
        }
        self.finished = true;
        result
    }
}
impl Drop for Operation {
    fn drop(&mut self) {
        if !self.finished {
            let mut state = self.state.lock().unwrap();
            if self.is_init {
                state.initialization = None;
                state.initialization_error = Some(
                    "application initialization cancelled; close and recreate the context".into(),
                );
            } else {
                state.shutdown = None;
            }
            drop(state);
            self.signal
                .error("application lifecycle operation cancelled");
        }
    }
}
#[derive(Clone)]
pub struct NestApplicationContext {
    container: Arc<NestContainer>,
    contextModule: Arc<Module>,
    rootModule: Arc<Module>,
    state: Arc<Mutex<State>>,
    shutdownHooks: Arc<crate::hooks::shutdown_signals::AutomaticShutdownHooks>,
    applicationConfigOverride: Option<Arc<crate::ApplicationConfig>>,
}
impl NestApplicationContext {
    pub fn new(container: Arc<NestContainer>, contextModule: Arc<Module>) -> Self {
        let context = Self::new_for_bootstrap(container, contextModule);
        context.printInPreviewModeWarning();
        context
    }
    pub(crate) fn new_for_bootstrap(
        container: Arc<NestContainer>,
        contextModule: Arc<Module>,
    ) -> Self {
        Self {
            container,
            rootModule: contextModule.clone(),
            contextModule,
            state: Arc::new(Mutex::new(State::default())),
            shutdownHooks: Arc::new(Default::default()),
            applicationConfigOverride: None,
        }
    }
    pub fn useLogger(&self, logger: Option<LogSink>) {
        self.container.logger().useLogger(logger);
    }
    pub fn flushLogs(&self) {
        self.container.logger().flushLogs();
    }
    pub fn flushLogsOnOverride(&self) {
        self.container.logger().flushLogsOnOverride();
    }
    fn flushLogsIfAutoFlushEnabled(&self) {
        self.container.logger().flushLogsIfAutoFlushEnabled();
    }
    pub(crate) fn printInPreviewModeWarning(&self) {
        if self.container.contextOptions().preview {
            self.container.logger().log("Application is running in the PREVIEW mode! Providers/controllers will not be instantiated.");
        }
    }
    pub(crate) fn assertNotInPreviewMode(&self, methodName: &str) -> Result<(), String> {
        if self.container.contextOptions().preview {
            let error =
                format!("Calling the \"{methodName}\" in the preview mode is not supported.");
            self.container.logger().log(error.clone());
            return Err(error);
        }
        Ok(())
    }
    pub fn container(&self) -> &Arc<NestContainer> {
        &self.container
    }
    /// Effective application-level configuration. A hybrid transport can share
    /// the DI graph without inheriting HTTP-global enhancers or settings.
    pub fn applicationConfig(&self) -> Arc<crate::ApplicationConfig> {
        self.applicationConfigOverride
            .clone()
            .unwrap_or_else(|| self.container.applicationConfig())
    }
    pub(crate) fn withApplicationConfig(mut self, config: Arc<crate::ApplicationConfig>) -> Self {
        self.applicationConfigOverride = Some(config);
        self
    }
    pub fn selectContextModule(&mut self) {
        self.contextModule = self.rootModule.clone();
    }
    pub async fn select(&self, definition: &ModuleDefinition) -> Result<Self, String> {
        self.assertOpen()?;
        let token = self
            .container
            .getModuleCompiler()
            .compile(definition)
            .await?
            .token;
        let _graph = self.container.tryGraphRead()?;
        let contextModule = self
            .container
            .getModuleByKey(&token)
            .ok_or("unknown module")?;
        Ok(Self {
            container: self.container.clone(),
            contextModule,
            rootModule: self.rootModule.clone(),
            state: self.state.clone(),
            shutdownHooks: self.shutdownHooks.clone(),
            applicationConfigOverride: self.applicationConfigOverride.clone(),
        })
    }
    /// Select an already compiled module key (used by the native REPL).
    pub fn selectByKey(&self, key: &str) -> Result<Self, String> {
        self.assertOpen()?;
        let _graph = self.container.tryGraphRead()?;
        let contextModule = self.container.getModuleByKey(key).ok_or("unknown module")?;
        Ok(Self {
            container: self.container.clone(),
            contextModule,
            rootModule: self.rootModule.clone(),
            state: self.state.clone(),
            shutdownHooks: self.shutdownHooks.clone(),
            applicationConfigOverride: self.applicationConfigOverride.clone(),
        })
    }
    pub fn selectedModuleKey(&self) -> String {
        self.contextModule.token()
    }
    fn module_ref(&self) -> ModuleRef {
        ModuleRef::new(&self.container, &self.contextModule)
    }
    pub fn get(
        &self,
        token: &InjectionToken,
        options: Option<ModuleRefGetOrResolveOpts>,
    ) -> Result<InstanceResult, String> {
        if self.state.lock().unwrap().closed {
            return Err("application context is closed".into());
        }
        self.module_ref().get(
            token,
            options.unwrap_or(ModuleRefGetOrResolveOpts {
                strict: false,
                each: false,
            }),
        )
    }
    pub async fn resolve(
        &self,
        token: &InjectionToken,
        context: Option<ContextId>,
        options: Option<ModuleRefGetOrResolveOpts>,
    ) -> Result<InstanceResult, String> {
        if self.state.lock().unwrap().closed {
            return Err("application context is closed".into());
        }
        self.module_ref()
            .resolve(
                token,
                context,
                options.unwrap_or(ModuleRefGetOrResolveOpts {
                    strict: false,
                    each: false,
                }),
            )
            .await
    }
    pub fn registerRequestByContextId(
        &self,
        request: Instance,
        context: &ContextId,
    ) -> Result<(), String> {
        self.assertOpen()?;
        self.container.registerRequestProvider(request, context)
    }
    pub fn isInitialized(&self) -> bool {
        self.state.lock().unwrap().initialized
    }
    pub(crate) fn assertOpen(&self) -> Result<(), String> {
        let state = self.state.lock().unwrap();
        if state.closed || state.closing {
            Err("application context is closing or closed".into())
        } else if let Some(error) = &state.initialization_error {
            Err(error.clone())
        } else {
            Ok(())
        }
    }
    pub async fn init(&self) -> Result<(), String> {
        self.assertOpen()?;
        if self.isInitialized() {
            return Ok(());
        }
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let context = self.clone();
            // Once entered, initialization belongs to the application, not to
            // a single waiter. Dropping JoinHandle leaves the owner running.
            return runtime
                .spawn(async move { context.init_inner().await })
                .await
                .map_err(|e| format!("application initialization task failed: {e}"))?;
        }
        self.init_inner().await
    }
    async fn init_inner(&self) -> Result<(), String> {
        let (signal, owner) = {
            let mut state = self.state.lock().unwrap();
            if state.closed || state.closing {
                return Err("application context is closing or closed".into());
            }
            if state.initialized {
                return Ok(());
            }
            if let Some(error) = &state.initialization_error {
                return Err(error.clone());
            }
            if let Some(signal) = state.initialization.clone() {
                (signal, false)
            } else {
                let signal = Arc::new(SettlementSignal::new());
                state.initialization = Some(signal.clone());
                (signal, true)
            }
        };
        if !owner {
            return signal.asPromise().await.map_err(|e| e.to_string());
        }
        let guard = Operation {
            state: self.state.clone(),
            signal,
            is_init: true,
            finished: false,
        };
        let result = async {
            self.callInitHook().await?;
            self.callBootstrapHook().await
        }
        .await;
        if let Err(error) = &result {
            self.container
                .logger()
                .log(format!("Application initialization failed: {error}"));
            self.flushLogsIfAutoFlushEnabled();
        }
        guard.finish(result)
    }
    pub async fn close(&self, signal: Option<String>) -> Result<(), String> {
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let context = self.clone();
            return runtime
                .spawn(async move { context.closeWithDisposer(signal, || async { Ok(()) }).await })
                .await
                .map_err(|e| format!("application shutdown task failed: {e}"))?;
        }
        self.closeWithDisposer(signal, || async { Ok(()) }).await
    }
    pub(crate) async fn closeWithDisposer<F, Fut>(
        &self,
        signal: Option<String>,
        dispose: F,
    ) -> Result<(), String>
    where
        F: FnOnce() -> Fut + Send,
        Fut: std::future::Future<Output = Result<(), String>> + Send,
    {
        self.shutdown(signal, dispose).await
    }
    /// Wait for a supported OS shutdown signal and close the application context.
    /// Explicit future: dropping it cancels the wait, not a detached background task.
    /// Unlike Node's automatic process termination, the Rust caller owns process exit.
    pub async fn waitForShutdownSignal(&self) -> Result<(), String> {
        let signal = Self::listenToShutdownSignals().await?;
        self.close(Some(signal)).await
    }
    /// Install automatic shutdown hooks. The returned future is an optional join,
    /// not a requirement to drive signal handling. Process exit remains caller-owned.
    pub fn enableShutdownHooks(
        &self,
        signals: &[crate::hooks::shutdown_signals::ShutdownSignal],
    ) -> Result<impl std::future::Future<Output = Result<(), String>> + Send + use<>, String> {
        self.assertOpen()?;
        let context = self.clone();
        self.registerShutdownHooks(signals, move |signal| async move {
            context.close(Some(signal)).await
        })
    }
    pub(crate) fn registerShutdownHooks<F, Fut>(
        &self,
        signals: &[crate::hooks::shutdown_signals::ShutdownSignal],
        close: F,
    ) -> Result<impl std::future::Future<Output = Result<(), String>> + Send + use<F, Fut>, String>
    where
        F: FnOnce(String) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = Result<(), String>> + Send + 'static,
    {
        self.assertOpen()?;
        self.shutdownHooks.register(signals, close)
    }
    pub(crate) async fn listenToShutdownSignals() -> Result<String, String> {
        use crate::hooks::shutdown_signals::{ShutdownSubscription, defaultShutdownSignals};
        ShutdownSubscription::new(&defaultShutdownSignals())?
            .wait()
            .await
    }
    async fn shutdown<F, Fut>(&self, signal: Option<String>, dispose: F) -> Result<(), String>
    where
        F: FnOnce() -> Fut + Send,
        Fut: std::future::Future<Output = Result<(), String>> + Send,
    {
        self.shutdownHooks.cancel();
        let (settlement, owner, initialization) = {
            let mut state = self.state.lock().unwrap();
            if state.closed {
                return state.shutdown_error.clone().map_or(Ok(()), Err);
            }
            let initialization = state.initialization.clone();
            if let Some(s) = state.shutdown.clone() {
                (s, false, initialization)
            } else {
                let s = Arc::new(SettlementSignal::new());
                state.shutdown = Some(s.clone());
                if !state.closing {
                    state.closing = true;
                    state.shutdown_signal = signal.clone();
                }
                (s, true, initialization)
            }
        };
        if !owner {
            return settlement.asPromise().await.map_err(|e| e.to_string());
        }
        let guard = Operation {
            state: self.state.clone(),
            signal: settlement,
            is_init: false,
            finished: false,
        };
        if let Some(initialization) = initialization {
            let _ = initialization.asPromise().await;
        }
        guard.finish(self.runShutdownSequence(dispose).await)
    }
    async fn runShutdownSequence<F, Fut>(&self, dispose: F) -> Result<(), String>
    where
        F: FnOnce() -> Fut + Send,
        Fut: std::future::Future<Output = Result<(), String>> + Send,
    {
        let signal = self.state.lock().unwrap().shutdown_signal.clone();
        let mut dispose = Some(dispose);
        loop {
            let phase = self.state.lock().unwrap().shutdown_progress;
            let result = match phase {
                0 => self.callDestroyHook().await,
                1 => self.callBeforeShutdownHook(signal.clone()).await,
                2 => {
                    let callback = dispose.take().ok_or("shutdown disposer missing")?;
                    crate::helpers::rethrow::invoke_callback(callback)
                        .await
                        .and_then(|v| v)
                }
                3 => self.callShutdownHook(signal.clone()).await,
                _ => {
                    return self
                        .state
                        .lock()
                        .unwrap()
                        .shutdown_first_error
                        .clone()
                        .map_or(Ok(()), Err);
                }
            };
            let mut state = self.state.lock().unwrap();
            if let Err(error) = result
                && state.shutdown_first_error.is_none()
            {
                state.shutdown_first_error = Some(error);
            }
            state.shutdown_progress = phase + 1;
            match phase {
                0 => state.hook_progress.clear(HookPhase::Destroy),
                1 => state.hook_progress.clear(HookPhase::BeforeShutdown),
                3 => state.hook_progress.clear(HookPhase::Shutdown),
                _ => {}
            }
        }
    }
    fn compareFn(a: &Arc<Module>, b: &Arc<Module>) -> std::cmp::Ordering {
        b.distance().cmp(&a.distance())
    }
    fn getModulesToTriggerHooksOn(&self) -> Vec<Arc<Module>> {
        let mut modules = self.container.getModules().values();
        if self.container.contextOptions().preview {
            modules.retain(|m| m.initOnPreview());
        }
        // Stable sorting retains container insertion order for equal distances.
        modules.sort_by(Self::compareFn);
        modules
    }
    async fn call_phase(
        &self,
        phase: HookPhase,
        signal: Option<String>,
        reverse: bool,
    ) -> Result<(), String> {
        let mut modules = self.getModulesToTriggerHooksOn();
        if reverse {
            modules.reverse();
        }
        let logger = |message: &str| self.container.logger().log(message);
        let progress = phase
            .teardown()
            .then(|| self.state.lock().unwrap().hook_progress.clone());
        let mut first_error = None;
        for module in modules {
            if let Err(error) =
                call_module_progress(&module, phase, signal.clone(), &logger, progress.as_ref())
                    .await
            {
                if !phase.teardown() {
                    return Err(error);
                }
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
        }
        first_error.map_or(Ok(()), Err)
    }
    async fn callInitHook(&self) -> Result<(), String> {
        self.call_phase(HookPhase::Init, None, false).await
    }
    async fn callBootstrapHook(&self) -> Result<(), String> {
        self.call_phase(HookPhase::Bootstrap, None, false).await
    }
    async fn callDestroyHook(&self) -> Result<(), String> {
        self.call_phase(HookPhase::Destroy, None, true).await
    }
    async fn callBeforeShutdownHook(&self, signal: Option<String>) -> Result<(), String> {
        self.call_phase(HookPhase::BeforeShutdown, signal, true)
            .await
    }
    async fn callShutdownHook(&self, signal: Option<String>) -> Result<(), String> {
        self.call_phase(HookPhase::Shutdown, signal, true).await
    }
}
