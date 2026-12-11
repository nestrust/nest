use crate::{
    NestFactory, NestFactoryOptions,
    hooks::{HookCallback, NativeLifecycle},
    injector::{
        instance_wrapper::{
            DependencySpec, InjectionToken, Instance, NativeConstructor, Provider, Scope,
        },
        module::ProviderRegistration,
    },
    interfaces::module_definition_interface::{ModuleDefinition, ModuleMetadata, NativeProvider},
    unit_tests::support::executor::block_on,
};
use std::sync::{Arc, Mutex};
#[derive(Default)]
struct Root;
#[derive(Default)]
struct Child;
fn callback(log: &Arc<Mutex<Vec<String>>>, name: String) -> HookCallback {
    let log = log.clone();
    Arc::new(move |_, signal| {
        let log = log.clone();
        let name = name.clone();
        Box::pin(async move {
            log.lock().unwrap().push(if let Some(s) = signal {
                format!("{name}:{s}")
            } else {
                name
            });
            Ok(())
        })
    })
}
fn lifecycle(log: &Arc<Mutex<Vec<String>>>, name: &str) -> NativeLifecycle {
    NativeLifecycle {
        onModuleInit: Some(callback(log, format!("init:{name}"))),
        onApplicationBootstrap: Some(callback(log, format!("boot:{name}"))),
        onModuleDestroy: Some(callback(log, format!("destroy:{name}"))),
        beforeApplicationShutdown: Some(callback(log, format!("before:{name}"))),
        onApplicationShutdown: Some(callback(log, format!("shutdown:{name}"))),
    }
}
#[test]
fn lifecycle_module_and_dependency_order_and_shutdown_single_flight() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut child = ModuleMetadata::new::<Child>("Child");
    child.module = child.module.with_lifecycle(lifecycle(&log, "child"));
    let mut root = ModuleMetadata::new::<Root>("Root");
    root.module = root.module.with_lifecycle(lifecycle(&log, "root"));
    root.imports.push(ModuleDefinition::static_module(child));
    let a = NativeProvider::value(InjectionToken::named("A"), "A", Arc::new(1usize))
        .with_lifecycle(lifecycle(&log, "A"));
    let b = NativeProvider::new(ProviderRegistration::custom(
        InjectionToken::named("B"),
        "B",
        Provider::Factory {
            inject: vec![InjectionToken::named("A")],
        },
    ))
    .with_constructor(NativeConstructor::sync(
        vec![DependencySpec::required(InjectionToken::named("A"))],
        |args| Ok(args[0].clone().unwrap()),
    ))
    .with_lifecycle(lifecycle(&log, "B"));
    root.providers = vec![b, a];
    let app = block_on(NestFactory::createApplicationContext(
        &ModuleDefinition::static_module(root),
        NestFactoryOptions::default(),
    ))
    .unwrap();
    assert!(app.isInitialized());
    assert_eq!(
        &log.lock().unwrap()[..8],
        [
            "init:child",
            "init:A",
            "init:B",
            "init:root",
            "boot:child",
            "boot:A",
            "boot:B",
            "boot:root"
        ]
    );
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| block_on(app.close(Some("SIGTERM".into()))).unwrap());
        }
    });
    let expected = [
        "destroy:B",
        "destroy:A",
        "destroy:root",
        "destroy:child",
        "before:B:SIGTERM",
        "before:A:SIGTERM",
        "before:root:SIGTERM",
        "before:child:SIGTERM",
        "shutdown:B:SIGTERM",
        "shutdown:A:SIGTERM",
        "shutdown:root:SIGTERM",
        "shutdown:child:SIGTERM",
    ];
    assert_eq!(&log.lock().unwrap()[8..], expected);
}
#[test]
fn preview_does_not_construct_user_factory() {
    let mut root = ModuleMetadata::new::<Root>("Root");
    root.providers.push(
        NativeProvider::new(ProviderRegistration::class::<String>(
            "Never",
            Scope::DEFAULT,
            None,
        ))
        .with_constructor(NativeConstructor::sync(
            vec![],
            |_| -> Result<Instance, String> { panic!("preview should not construct user factory") },
        )),
    );
    let mut options = NestFactoryOptions::default();
    options.context.preview = true;
    let app = block_on(NestFactory::createApplicationContext(
        &ModuleDefinition::static_module(root),
        options,
    ))
    .unwrap();
    assert!(app.get(&InjectionToken::of::<String>(), None).is_err());
    assert!(block_on(app.resolve(&InjectionToken::of::<String>(), None, None)).is_err());
}

#[test]
fn logger_buffer_flushes_to_override_and_is_app_local() {
    use crate::nest_application_context::LoggerOptions;
    let previous = Arc::new(Mutex::new(Vec::<String>::new()));
    let old = previous.clone();
    let mut options = NestFactoryOptions::default();
    options.context.logger = LoggerOptions {
        sink: Some(Arc::new(move |msg| {
            old.lock().unwrap().push(msg.to_owned())
        })),
        bufferLogs: true,
        autoFlushLogs: true,
    };
    options.context.preview = true;
    let definition = ModuleDefinition::static_module(ModuleMetadata::new::<Root>("Root"));
    let first = block_on(NestFactory::createApplicationContext(
        &definition,
        options.clone(),
    ))
    .unwrap();
    let second = block_on(NestFactory::createApplicationContext(&definition, options)).unwrap();
    assert!(previous.lock().unwrap().is_empty());
    let captured = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = captured.clone();
    first.useLogger(Some(Arc::new(move |msg| {
        sink.lock().unwrap().push(msg.to_owned())
    })));
    let messages = captured.lock().unwrap().clone();
    assert_eq!(messages.len(), 3);
    assert!(messages[0].contains("Starting Nest"));
    assert_eq!(messages[1], "Root dependencies initialized");
    assert!(messages[2].contains("PREVIEW"));
    first.flushLogs();
    assert_eq!(captured.lock().unwrap().len(), 3);
    assert!(previous.lock().unwrap().is_empty());
    second.flushLogs();
    assert_eq!(*previous.lock().unwrap(), messages);
}

#[test]
fn logger_flushes_failed_bootstrap_before_context_is_returned() {
    use crate::nest_application_context::LoggerOptions;
    let mut root = ModuleMetadata::new::<Root>("Root");
    root.providers.push(
        NativeProvider::new(ProviderRegistration::class::<String>(
            "broken",
            Scope::DEFAULT,
            None,
        ))
        .with_constructor(NativeConstructor::sync(
            vec![DependencySpec::required(InjectionToken::named("missing"))],
            |_| unreachable!(),
        )),
    );
    let captured = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = captured.clone();
    let mut options = NestFactoryOptions::default();
    options.context.logger = LoggerOptions {
        sink: Some(Arc::new(move |msg| {
            sink.lock().unwrap().push(msg.to_owned())
        })),
        bufferLogs: true,
        autoFlushLogs: true,
    };
    assert!(
        block_on(NestFactory::createApplicationContext(
            &ModuleDefinition::static_module(root),
            options
        ))
        .is_err()
    );
    let log = captured.lock().unwrap();
    assert_eq!(log.len(), 2);
    assert!(log[1].contains("missing"));
}

#[test]
fn logger_concurrent_flush_is_once_and_sink_may_reenter() {
    use crate::nest_application_context::{ApplicationLogger, LoggerOptions};
    let logger = Arc::new(ApplicationLogger::new(&LoggerOptions {
        bufferLogs: true,
        autoFlushLogs: false,
        ..Default::default()
    }));
    let captured = Arc::new(Mutex::new(Vec::<String>::new()));
    let weak = Arc::downgrade(&logger);
    let sink = captured.clone();
    logger.useLogger(Some(Arc::new(move |msg| {
        sink.lock().unwrap().push(msg.to_owned());
        if msg == "start" {
            weak.upgrade().unwrap().log("reentrant");
        }
    })));
    logger.log("start");
    std::thread::scope(|s| {
        for i in 0..8 {
            let logger = &logger;
            s.spawn(move || {
                logger.log(format!("worker-{i}"));
            });
        }
    });
    assert!(captured.lock().unwrap().is_empty());
    logger.flushLogsOnOverride();
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| logger.flushLogs());
        }
    });
    let messages = captured.lock().unwrap();
    assert_eq!(messages.len(), 10);
    assert_eq!(messages[0], "start");
    assert_eq!(messages[9], "reentrant");
    assert_eq!(
        messages
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        10
    );
}

#[test]
fn resetting_selected_module_returns_original_root_not_internal_core() {
    let child = ModuleDefinition::static_module(ModuleMetadata::new::<Child>("Child"));
    let mut root = ModuleMetadata::new::<Root>("Root");
    root.imports.push(child.clone());
    let app = block_on(NestFactory::createApplicationContext(
        &ModuleDefinition::static_module(root),
        Default::default(),
    ))
    .unwrap();
    let original = app.selectedModuleKey();
    let mut selected = block_on(app.select(&child)).unwrap();
    assert_ne!(selected.selectedModuleKey(), original);
    selected.selectContextModule();
    assert_eq!(selected.selectedModuleKey(), original);
    block_on(app.close(None)).unwrap();
}

#[test]
fn factory_tears_down_constructed_resources_when_init_hook_fails() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut root = ModuleMetadata::new::<Root>("Root");
    let mut hooks = lifecycle(&log, "root");
    hooks.onModuleInit = Some(Arc::new(|_, _| {
        Box::pin(async { Err("init failed".into()) })
    }));
    root.module = root.module.with_lifecycle(hooks);
    let result = block_on(NestFactory::createApplicationContext(
        &ModuleDefinition::static_module(root),
        Default::default(),
    ));
    assert_eq!(result.err().as_deref(), Some("init failed"));
    assert_eq!(
        *log.lock().unwrap(),
        ["destroy:root", "before:root", "shutdown:root"]
    );
}
