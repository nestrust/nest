use cqrs::{
    CommandBus, CommandHandler, NestModuleMetadata, NestModuleRef, NestProviderDescriptor,
    NestProviderScope, NestProviderToken, NestTestingModule, NestTestingModuleBuilderPlaceholder,
};

struct AppModule;
struct CqrsGateway;

#[derive(Clone, Debug, PartialEq, Eq)]
struct PingCommand {
    value: String,
}

struct PingHandler;

impl CommandHandler<PingCommand, String> for PingHandler {
    fn execute(&self, command: &PingCommand) -> String {
        format!("pong:{}", command.value)
    }
}

#[test]
fn cqrs_public_reexports_support_nest_testing_and_command_bus() {
    let imported_module = NestModuleMetadata::new("app", "AppModule")
        .with_provider(NestProviderDescriptor::of::<AppModule>().named("AppModule"));
    let provider = NestProviderDescriptor::of::<CqrsGateway>()
        .named("CqrsGateway")
        .scoped(NestProviderScope::Request);

    let testing_module = NestTestingModuleBuilderPlaceholder::new()
        .import(imported_module)
        .provider(provider.clone())
        .compile();

    assert_eq!(testing_module.module_id().as_str(), "testing");
    assert_eq!(testing_module.metadata().imports()[0].as_str(), "app");
    assert_eq!(testing_module.metadata().providers(), &[provider]);
    assert!(!testing_module.contains_provider(&NestProviderToken::of::<CqrsGateway>()));

    let mut command_bus = CommandBus::new();
    command_bus.bind::<PingCommand, String, _>(PingHandler);

    let result = command_bus
        .execute::<PingCommand, String>(PingCommand {
            value: "from-nest-testing".to_owned(),
        })
        .expect("command handler should be registered");

    assert_eq!(result, "pong:from-nest-testing");
    assert_eq!(command_bus.published().len(), 1);
}
