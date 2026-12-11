use super::{
    container::NestContainer,
    injector::{DependencyPreparationError, Injector},
    instance_wrapper::InstanceWrapper,
    module::{HostCollection, Module, WrapperCollection},
};
use crate::inspector::GraphInspector;
use std::{
    collections::HashSet,
    future::Future,
    pin::pin,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    task::{Context, Poll, Wake, Waker},
    thread,
};
type Logger = Arc<dyn Fn(&str) + Send + Sync>;
struct ThreadWake(thread::Thread);
impl Wake for ThreadWake {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.0.unpark();
    }
}
#[derive(Default)]
struct Cancellation {
    cancelled: AtomicBool,
    workers: Mutex<Vec<thread::Thread>>,
}
impl Cancellation {
    fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
    fn register_worker(&self) {
        self.workers.lock().unwrap().push(thread::current());
    }
    fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
        for worker in self.workers.lock().unwrap().iter() {
            worker.unpark();
        }
    }
}
struct CancelOnDrop(Arc<Cancellation>);
impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.cancel();
    }
}
fn drive<F: Future>(future: F, cancellation: Option<&Cancellation>) -> Option<F::Output> {
    let waker = Waker::from(Arc::new(ThreadWake(thread::current())));
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        if cancellation.is_some_and(Cancellation::is_cancelled) {
            return None;
        }
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return Some(value),
            Poll::Pending => thread::park(),
        }
    }
}
pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
    drive(future, None).unwrap()
}
#[derive(Clone)]
pub struct InstanceLoader {
    container: Arc<NestContainer>,
    injector: Injector,
    workers: usize,
    logger: Option<Logger>,
    lazy_build: bool,
}
impl InstanceLoader {
    pub fn new(container: Arc<NestContainer>, injector: Injector, workers: usize) -> Self {
        Self {
            container,
            injector,
            workers: workers.max(1),
            logger: None,
            lazy_build: false,
        }
    }
    pub(crate) fn for_lazy_build(mut self) -> Self {
        self.lazy_build = true;
        self
    }
    pub fn setLogger(&mut self, logger: Option<Logger>) {
        self.logger = logger;
    }
    pub async fn createInstancesOfDependencies(
        &self,
        modules: Option<Vec<Arc<Module>>>,
    ) -> Result<(), String> {
        self.create_instances_detailed(modules)
            .await
            .map_err(|error| error.to_string())
    }
    pub(crate) async fn create_instances_detailed(
        &self,
        modules: Option<Vec<Arc<Module>>>,
    ) -> Result<(), DependencyPreparationError> {
        let _graph = self.container.tryGraphRead()?;
        if !Arc::ptr_eq(&self.container, self.injector.container()) {
            return Err("instance loader injector belongs to another container".into());
        }
        let mut seen = HashSet::new();
        let mut modules = modules.unwrap_or_else(|| self.container.getModules().values());
        modules.retain(|module| seen.insert(Arc::as_ptr(module) as usize));
        for module in &modules {
            self.ensure_module(module)?;
        }
        for module in &modules {
            module.set_bootstrap_ready(false);
        }
        let result = async {
            self.createPrototypes(&modules);
            // Validate graph before any provider factory executes. All phases
            // share the same preparation and loader options.
            for module in &modules {
                for (_, w) in module
                    .providers()
                    .into_iter()
                    .chain(module.injectables())
                    .chain(module.controllers())
                {
                    if !w.isDetached() {
                        self.injector.prepare_detailed(module, &w)?;
                    }
                }
            }
            self.createInstances(modules.clone())
                .await
                .map_err(DependencyPreparationError::from)
        }
        .await;
        // Inspect a coherent full live graph, including already loaded modules
        // when this invocation handles only a lazy-load subset. Discovery
        // itself reads live collections, so no alias/removed-wrapper index is needed.
        if self.container.contextOptions().snapshot && !self.lazy_build {
            let inspector = GraphInspector::new(self.container.clone());
            inspector.inspectModules(None);
            if let Err(error) = &result {
                inspector.registerPartial(error.graph_cause());
            }
        }
        if result.is_ok() {
            for module in &modules {
                module.set_bootstrap_ready(true);
            }
        }
        result
    }
    fn ensure_module(&self, module: &Arc<Module>) -> Result<(), String> {
        if self
            .container
            .getModuleByKey(&module.token())
            .is_some_and(|current| Arc::ptr_eq(&current, module))
        {
            Ok(())
        } else {
            Err(format!(
                "module {} was removed or is not registered in this container",
                module.name()
            ))
        }
    }
    fn createPrototypes(&self, modules: &[Arc<Module>]) {
        for m in modules {
            self.createPrototypesOfProviders(m);
            self.createPrototypesOfInjectables(m);
            self.createPrototypesOfControllers(m);
        }
    }
    fn createPrototypesOfProviders(&self, m: &Module) {
        self.create_prototypes(m.providers());
    }
    fn createPrototypesOfInjectables(&self, m: &Module) {
        self.create_prototypes(m.injectables());
    }
    fn createPrototypesOfControllers(&self, m: &Module) {
        self.create_prototypes(m.controllers());
    }
    fn create_prototypes(&self, wrappers: WrapperCollection) {
        for (_, w) in wrappers {
            if !w.isDetached() {
                self.injector.loadPrototype(&w);
            }
        }
    }
    async fn load_job(
        &self,
        module: &Arc<Module>,
        wrapper: &Arc<InstanceWrapper>,
        phase: HostCollection,
    ) -> Result<(), String> {
        if wrapper.isDetached() {
            return Ok(());
        }
        self.ensure_module(module)?;
        // Catch panics at the job boundary on both executors. The Injector's
        // settlement guard is dropped before the error is returned.
        let mut task = pin!(async {
            match phase {
                HostCollection::Providers => self.injector.loadProvider(wrapper, module).await,
                HostCollection::Injectables => self.injector.loadInjectable(wrapper, module).await,
                HostCollection::Controllers => self.injector.loadController(wrapper, module).await,
                _ => unreachable!(),
            }
        });
        std::future::poll_fn(|cx| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if self.lazy_build {
                    crate::injector::lazy_module_loader::lazy_module_loader::with_lazy_build_scope(
                        &self.container,
                        || {
                            self.container
                                .with_graph_internal_read(|| task.as_mut().poll(cx))
                        },
                    )
                } else {
                    task.as_mut().poll(cx)
                }
            }))
            .unwrap_or_else(|_| {
                Poll::Ready(Err(format!(
                    "provider initialization panicked: {}",
                    wrapper.name
                )))
            })
        })
        .await
    }
    fn log_modules(&self, modules: &[Arc<Module>]) -> Result<(), String> {
        for module in modules {
            self.ensure_module(module)?;
            if self.isModuleWhitelisted(module.name())
                && let Some(logger) = &self.logger
            {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    if self.lazy_build { crate::injector::lazy_module_loader::lazy_module_loader::with_lazy_build_scope(&self.container, || self.container.with_graph_internal_read(|| logger(module.name()))) } else { logger(module.name()) }
                }))
                    .map_err(|_| {
                        format!("module initialization logger panicked: {}", module.name())
                    })?;
            }
        }
        Ok(())
    }
    async fn createInstances(&self, modules: Vec<Arc<Module>>) -> Result<(), String> {
        // Keep async constructors inside Tokio when a reactor is available.
        if tokio::runtime::Handle::try_current().is_ok() {
            return self.createInstancesOnRuntime(&modules).await;
        }
        self.createInstancesOnThreads(modules).await
    }
    async fn createInstancesOnThreads(&self, modules: Vec<Arc<Module>>) -> Result<(), String> {
        let loader = self.clone();
        let cancel = Arc::new(Cancellation::default());
        let guard = CancelOnDrop(cancel.clone());
        let completion = Arc::new(Mutex::new((None::<Result<(), String>>, None::<Waker>)));
        let worker_completion = completion.clone();
        thread::Builder::new()
            .name("nest-core-init".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    loader.createInstancesOfProviders(&modules, &cancel)?;
                    loader.createInstancesOfInjectables(&modules, &cancel)?;
                    loader.createInstancesOfControllers(&modules, &cancel)?;
                    if cancel.is_cancelled() {
                        return Err("instance loading cancelled".into());
                    }
                    loader.log_modules(&modules)
                }))
                .unwrap_or_else(|_| Err("provider initialization panicked".into()));
                let waker = {
                    let mut s = worker_completion.lock().unwrap();
                    s.0 = Some(result);
                    s.1.take()
                };
                if let Some(waker) = waker {
                    waker.wake();
                }
            })
            .map_err(|e| e.to_string())?;
        let result = std::future::poll_fn(|cx| {
            let mut s = completion.lock().unwrap();
            if let Some(result) = s.0.take() {
                Poll::Ready(result)
            } else {
                s.1 = Some(cx.waker().clone());
                Poll::Pending
            }
        })
        .await;
        drop(guard);
        result
    }
    async fn createInstancesOnRuntime(&self, modules: &[Arc<Module>]) -> Result<(), String> {
        for (collection, phase) in [
            (
                Module::providers as fn(&Module) -> WrapperCollection,
                HostCollection::Providers,
            ),
            (
                Module::injectables as fn(&Module) -> WrapperCollection,
                HostCollection::Injectables,
            ),
            (
                Module::controllers as fn(&Module) -> WrapperCollection,
                HostCollection::Controllers,
            ),
        ] {
            let mut jobs = modules
                .iter()
                .flat_map(|m| collection(m).into_iter().map(move |(_, w)| (m.clone(), w)))
                .enumerate();
            let mut running = tokio::task::JoinSet::new();
            let mut errors = Vec::new();
            loop {
                while running.len() < self.workers {
                    let Some((i, (module, wrapper))) = jobs.next() else {
                        break;
                    };
                    let loader = self.clone();
                    running
                        .spawn(async move { (i, loader.load_job(&module, &wrapper, phase).await) });
                }
                let Some(result) = running.join_next().await else {
                    break;
                };
                let (i, result) =
                    result.map_err(|e| format!("provider initialization task failed: {e}"))?;
                if let Err(error) = result {
                    errors.push((i, error));
                }
            }
            Self::first_error(errors)?;
        }
        self.log_modules(modules)
    }
    fn createInstancesOfProviders(
        &self,
        modules: &[Arc<Module>],
        cancel: &Cancellation,
    ) -> Result<(), String> {
        self.run_phase(
            modules,
            Module::providers,
            HostCollection::Providers,
            cancel,
        )
    }
    fn createInstancesOfInjectables(
        &self,
        modules: &[Arc<Module>],
        cancel: &Cancellation,
    ) -> Result<(), String> {
        self.run_phase(
            modules,
            Module::injectables,
            HostCollection::Injectables,
            cancel,
        )
    }
    fn createInstancesOfControllers(
        &self,
        modules: &[Arc<Module>],
        cancel: &Cancellation,
    ) -> Result<(), String> {
        self.run_phase(
            modules,
            Module::controllers,
            HostCollection::Controllers,
            cancel,
        )
    }
    fn first_error(mut errors: Vec<(usize, String)>) -> Result<(), String> {
        errors.sort_by_key(|(i, _)| *i);
        errors.into_iter().next().map_or(Ok(()), |(_, e)| Err(e))
    }
    fn run_phase(
        &self,
        modules: &[Arc<Module>],
        collection: fn(&Module) -> WrapperCollection,
        phase: HostCollection,
        cancel: &Cancellation,
    ) -> Result<(), String> {
        let jobs = modules
            .iter()
            .flat_map(|m| collection(m).into_iter().map(move |(_, w)| (m, w)))
            .collect::<Vec<_>>();
        let next = AtomicUsize::new(0);
        let errors = Mutex::new(Vec::new());
        thread::scope(|scope| {
            for _ in 0..self.workers.min(jobs.len()) {
                scope.spawn(|| {
                    cancel.register_worker();
                    while !cancel.is_cancelled() {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some((m, w)) = jobs.get(i) else {
                            break;
                        };
                        match drive(self.load_job(m, w, phase), Some(cancel)) {
                            Some(Ok(())) => {}
                            Some(Err(error)) => errors.lock().unwrap().push((i, error)),
                            None => break,
                        }
                    }
                });
            }
        });
        cancel.workers.lock().unwrap().clear();
        if cancel.is_cancelled() {
            return Err("instance loading cancelled".into());
        }
        Self::first_error(errors.into_inner().unwrap())
    }
    fn isModuleWhitelisted(&self, name: &str) -> bool {
        name != "InternalCoreModule"
    }
}
