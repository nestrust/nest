use crate::{
    hooks::{HookCallback, HookPhase, NativeLifecycle},
    injector::{
        constants::STATIC_CONTEXT,
        instance_wrapper::{InjectionToken, InstancePerContext, InstanceWrapper, Provider, Scope},
        module::{Module, ProviderRegistration},
    },
    unit_tests::support::executor::block_on,
};
use std::sync::{Arc, Mutex};
#[derive(Default)]
struct SampleModule;
pub type Log = Arc<Mutex<Vec<String>>>;
pub fn hook(log: &Log, name: &'static str) -> HookCallback {
    let log = log.clone();
    Arc::new(move |_, signal| {
        let log = log.clone();
        Box::pin(async move {
            log.lock().unwrap().push(match signal {
                Some(s) => format!("{name}:{s}"),
                None => name.into(),
            });
            Ok(())
        })
    })
}
pub fn lifecycle(phase: HookPhase, callback: HookCallback) -> NativeLifecycle {
    let mut l = NativeLifecycle::default();
    match phase {
        HookPhase::Init => l.onModuleInit = Some(callback),
        HookPhase::Bootstrap => l.onApplicationBootstrap = Some(callback),
        HookPhase::Destroy => l.onModuleDestroy = Some(callback),
        HookPhase::BeforeShutdown => l.beforeApplicationShutdown = Some(callback),
        HookPhase::Shutdown => l.onApplicationShutdown = Some(callback),
    }
    l
}
pub fn fixture(phase: HookPhase, log: &Log) -> Arc<Module> {
    let module = Module::new::<SampleModule>("SampleModule");
    let wrapper = module.getProviderByKey(module.metatype()).unwrap();
    wrapper.setInstanceByContextId(
        &STATIC_CONTEXT,
        InstancePerContext {
            instance: Some(Arc::new(SampleModule)),
            isResolved: true,
            ..Default::default()
        },
        None,
    );
    wrapper.set_lifecycle(lifecycle(phase, hook(log, "module")));
    add(&module, "sample", phase, hook(log, "provider"));
    module.addProvider(ProviderRegistration::custom(
        InjectionToken::named("no-hook"),
        "no-hook",
        Provider::Value(Arc::new(2usize)),
    ));
    module
}
pub fn add(
    module: &Module,
    name: &str,
    phase: HookPhase,
    callback: HookCallback,
) -> Arc<InstanceWrapper> {
    let token = module.addProvider(ProviderRegistration::custom(
        InjectionToken::named(name),
        name,
        Provider::Value(Arc::new(1usize)),
    ));
    let wrapper = module.getProviderByKey(&token).unwrap();
    wrapper.set_lifecycle(lifecycle(phase, callback));
    wrapper
}
pub fn fail(message: &'static str) -> HookCallback {
    Arc::new(move |_, _| Box::pin(async move { Err(message.into()) }))
}
pub fn teardown_contract(phase: HookPhase, signal: Option<String>) {
    let log = Log::default();
    let errors = Log::default();
    let module = fixture(phase, &log);
    add(&module, "failure", phase, fail("provider rejected"));
    add(
        &module,
        "sync-panic",
        phase,
        Arc::new(|_, _| panic!("sync hook panic")),
    );
    add(
        &module,
        "async-panic",
        phase,
        Arc::new(|_, _| Box::pin(async { panic!("async hook panic") })),
    );
    module
        .getProviderByKey(module.metatype())
        .unwrap()
        .set_lifecycle(lifecycle(phase, fail("module rejected")));
    add(&module, "success", phase, hook(&log, "remaining"));
    let sink = |msg: &str| errors.lock().unwrap().push(msg.to_string());
    block_on(crate::hooks::call_module_with_logger(
        &module,
        phase,
        signal.clone(),
        &sink,
    ))
    .unwrap();
    let suffix = signal.map(|s| format!(":{s}")).unwrap_or_default();
    assert_eq!(
        *log.lock().unwrap(),
        vec![format!("provider{suffix}"), format!("remaining{suffix}")]
    );
    let errors = errors.lock().unwrap();
    assert_eq!(errors.len(), 4);
    for message in [
        "provider rejected",
        "sync hook panic",
        "async hook panic",
        "module rejected",
    ] {
        assert!(
            errors.iter().any(|s| s.contains(message)),
            "{message} missing from {errors:?}"
        );
    }
}
pub fn unresolved_and_alias_contract(phase: HookPhase) {
    let log = Log::default();
    let module = fixture(phase, &log);
    let alias = module.addProvider(ProviderRegistration::custom(
        InjectionToken::named("alias"),
        "alias",
        Provider::Existing(InjectionToken::named("sample")),
    ));
    let wrapper = module.getProviderByKey(&alias).unwrap();
    wrapper.setInstanceByContextId(
        &STATIC_CONTEXT,
        InstancePerContext {
            instance: Some(Arc::new(1usize)),
            isResolved: true,
            ..Default::default()
        },
        None,
    );
    wrapper.set_lifecycle(lifecycle(phase, hook(&log, "alias")));
    let token = module.addProvider(ProviderRegistration::class::<String>(
        "prototype",
        Scope::DEFAULT,
        None,
    ));
    let prototype = module.getProviderByKey(&token).unwrap();
    prototype.set_instance(Arc::new(String::new())); // unresolved prototype
    prototype.set_lifecycle(lifecycle(phase, hook(&log, "prototype")));
    let detached = add(&module, "detached", phase, hook(&log, "detached"));
    detached.detachFromDependencies();
    let request = module.addProvider(ProviderRegistration::class::<usize>(
        "request",
        Scope::REQUEST,
        None,
    ));
    let scoped = module.getProviderByKey(&request).unwrap();
    scoped.set_lifecycle(lifecycle(phase, hook(&log, "request")));
    block_on(crate::hooks::call_module(&module, phase, None)).unwrap();
    assert_eq!(*log.lock().unwrap(), vec!["provider", "module"]);
}
