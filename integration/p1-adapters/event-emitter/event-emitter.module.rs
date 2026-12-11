use event_emitter::{ConstructorOptions, EventEmitter2};
use nest_core::{
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, NativeProvider},
};
use std::sync::Arc;

#[derive(Default)]
pub struct EventEmitterModule;

impl EventEmitterModule {
    pub fn for_root(options: ConstructorOptions) -> ModuleDefinition {
        let token = InjectionToken::of::<EventEmitter2>();
        let provider = NativeProvider::value(
            token.clone(),
            "EventEmitter2",
            Arc::new(EventEmitter2::new(options)),
        );
        crate::module::<Self>("EventEmitterModule", vec![(token, provider)])
    }
}
