use cqrs::{CommandBus, CommandHandler, CqrsModule, NestProviderToken};
use nest_testing::Test;
use std::sync::Mutex;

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

#[tokio::test]
async fn cqrs_native_testing_module_exposes_the_command_bus() {
    let module = Test::createTestingModule(CqrsModule::definition())
        .compile(Default::default())
        .await
        .expect("CQRS native module should compile");
    let bus = module
        .get(&NestProviderToken::of::<Mutex<CommandBus>>(), None)
        .and_then(|instance| instance.one())
        .expect("command bus provider")
        .downcast::<Mutex<CommandBus>>()
        .expect("command bus type");
    let mut command_bus = bus.lock().expect("command bus lock");
    command_bus.bind::<PingCommand, String, _>(PingHandler);

    let result = command_bus
        .execute::<PingCommand, String>(PingCommand {
            value: "from-nest-testing".to_owned(),
        })
        .expect("command handler should be registered");

    assert_eq!(result, "pong:from-nest-testing");
    assert_eq!(command_bus.published().len(), 1);
}
