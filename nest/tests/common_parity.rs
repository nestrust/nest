use nest::common::constants::{GUARDS_METADATA, enhancer_subtype_for_key};
use nest::common::decorators::{Controller, Injectable, Module, Route};
use nest::common::enums::{HttpStatus, RequestMethod};
use nest::common::exceptions::{BadRequestException, HttpException};
use nest::common::file_stream::{StreamableFile, StreamableFileOptions};
use nest::common::interfaces::{ParamType, Scope};
use nest::common::module_utils::ConfigurableModuleBuilder;
use nest::common::pipes::{
    DefaultValuePipe, ParseArrayPipe, ParseBoolPipe, ParseDatePipe, ParseEnumPipe, ParseFloatPipe,
    ParseIntPipe, ParseUuidPipe, UuidVersion,
};
use nest::common::serializer::{ClassSerializerInterceptor, ClassSerializerOptions, PlainValue};
use nest::common::{
    Injectable as InjectableProvider, InjectableMetadata, InjectableScope, NoopWarningLogger,
    OnApplicationBootstrap, OnApplicationShutdown, OnModuleDestroy, OnModuleInit, TypeName,
    TypeToken, WarningLogger,
};
use nest::core::{HandlerId, InjectionToken, ModuleId, ProviderScope};

struct CatsController;
struct CatsService;

impl InjectableProvider for CatsService {}

#[test]
fn common_parity_covers_metadata_enums_exceptions_and_decorators() {
    assert!(enhancer_subtype_for_key(GUARDS_METADATA).is_some());
    assert_eq!(RequestMethod::Post.as_str(), "POST");
    assert_eq!(HttpStatus::ImATeapot.as_u16(), 418);

    let exception: HttpException = BadRequestException::new("bad cat").into();
    assert_eq!(exception.get_status(), HttpStatus::BadRequest);
    assert_eq!(exception.get_response().message, "bad cat");

    let controller = Controller::new("cats").metadata_for(InjectionToken::of::<CatsController>());
    let provider = Injectable::new()
        .with_scope(Scope::Transient)
        .metadata_for(InjectionToken::of::<CatsService>());
    let module = Module::new()
        .with_controller(controller)
        .with_provider(provider.clone())
        .with_export(provider.token.clone())
        .metadata_for(ModuleId::named("CatsModule"));
    let route = Route::post("cats")
        .with_status(201)
        .with_header("x-test", "1")
        .metadata_for(HandlerId::for_type::<CatsController>("create"));

    assert_eq!(module.controllers[0].base_path, "cats");
    assert_eq!(module.providers[0].scope, ProviderScope::Transient);
    assert_eq!(route.status, Some(201));
    assert_eq!(ParamType::Body, ParamType::Body);
}

#[test]
fn common_parity_covers_pipes_file_stream_serializer_and_module_utils() {
    assert_eq!(
        DefaultValuePipe::new("guest").transform_empty_str(None),
        "guest"
    );
    assert_eq!(ParseIntPipe::transform::<i32>("7").unwrap(), 7);
    assert_eq!(ParseFloatPipe::transform("1.5").unwrap(), 1.5);
    assert!(ParseBoolPipe::transform("true").unwrap());
    assert_eq!(
        ParseArrayPipe::new().transform::<u8>("1,2").unwrap(),
        vec![1, 2]
    );
    assert_eq!(
        ParseDatePipe::new().transform("2024-01-01").unwrap().raw,
        "2024-01-01"
    );
    assert!(
        ParseUuidPipe::new()
            .version(UuidVersion::V4)
            .transform("550e8400-e29b-41d4-a716-446655440000")
            .is_ok()
    );
    assert_eq!(
        ParseEnumPipe::new(&["cat", "dog"])
            .unwrap()
            .transform("cat")
            .unwrap(),
        "cat"
    );

    let file = StreamableFile::with_options(
        vec![1, 2, 3],
        StreamableFileOptions::new()
            .with_content_type("application/octet-stream")
            .with_disposition("attachment"),
    );
    assert_eq!(file.bytes(), &[1, 2, 3]);
    assert_eq!(file.content_type(), Some("application/octet-stream"));

    let serializer =
        ClassSerializerInterceptor::new(ClassSerializerOptions::new().with_exclude_prefix("_"));
    let value = PlainValue::object([
        ("name", PlainValue::string("Luna")),
        ("_secret", PlainValue::string("hidden")),
    ]);
    assert_eq!(
        serializer.serialize(value),
        PlainValue::object([("name", PlainValue::string("Luna"))])
    );

    let host = ConfigurableModuleBuilder::new()
        .set_module_name("CacheModule")
        .build();
    assert_eq!(host.module.as_str(), "CacheModule");
}

#[test]
fn common_parity_exposes_nest_common_compatibility_api() {
    let token = TypeToken::of::<CatsService>();
    assert_eq!(token.type_id(), std::any::TypeId::of::<CatsService>());
    assert_eq!(token.type_name(), <CatsService as TypeName>::type_name());
    assert_eq!(<CatsService as TypeName>::type_token(), token);

    let metadata = InjectableMetadata::of::<CatsService>();
    assert_eq!(metadata.token, token);
    assert_eq!(metadata.scope, InjectableScope::Default);
    assert_eq!(
        InjectableMetadata::scoped::<CatsService>(InjectableScope::Request).scope,
        InjectableScope::Request
    );

    NoopWarningLogger.warn("ignored");

    #[derive(Default)]
    struct LifecycleProbe {
        calls: Vec<&'static str>,
    }

    impl OnModuleInit for LifecycleProbe {
        fn on_module_init(&mut self) {
            self.calls.push("init");
        }
    }

    impl OnModuleDestroy for LifecycleProbe {
        fn on_module_destroy(&mut self) {
            self.calls.push("destroy");
        }
    }

    impl OnApplicationBootstrap for LifecycleProbe {
        fn on_application_bootstrap(&mut self) {
            self.calls.push("bootstrap");
        }
    }

    impl OnApplicationShutdown for LifecycleProbe {
        fn on_application_shutdown(&mut self) {
            self.calls.push("shutdown");
        }
    }

    let mut probe = LifecycleProbe::default();
    probe.on_module_init();
    probe.on_application_bootstrap();
    probe.on_application_shutdown();
    probe.on_module_destroy();
    assert_eq!(probe.calls, ["init", "bootstrap", "shutdown", "destroy"]);
}
