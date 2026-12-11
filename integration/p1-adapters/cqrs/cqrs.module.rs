use cqrs::{CommandBus, EventBus, QueryBus};
use nest_core::{
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, NativeProvider},
};
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct CqrsModule;

impl CqrsModule {
    pub fn for_root(command: CommandBus, query: QueryBus, event: EventBus) -> ModuleDefinition {
        crate::module::<Self>(
            "CqrsModule",
            vec![
                bus("CommandBus", command),
                bus("QueryBus", query),
                bus("EventBus", event),
            ],
        )
    }
}

fn bus<T: Send + 'static>(name: &str, bus: T) -> (InjectionToken, NativeProvider) {
    let token = InjectionToken::of::<Mutex<T>>();
    let provider = NativeProvider::value(token.clone(), name, Arc::new(Mutex::new(bus)));
    (token, provider)
}
