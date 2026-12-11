use nest_core::{
    hooks::NativeLifecycle,
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, NativeProvider},
};
use std::sync::Arc;
use terminus::HealthCheckExecutor;

#[derive(Default)]
pub struct TerminusModule;

impl TerminusModule {
    pub fn register() -> ModuleDefinition {
        let token = InjectionToken::of::<HealthCheckExecutor>();
        let provider = NativeProvider::value(
            token.clone(),
            "HealthCheckExecutor",
            Arc::new(HealthCheckExecutor::new()),
        )
        .with_lifecycle(NativeLifecycle {
            beforeApplicationShutdown: Some(Arc::new(|value, _| {
                Box::pin(async move {
                    let health = value
                        .downcast::<HealthCheckExecutor>()
                        .map_err(|_| "invalid Terminus provider")?;
                    health.beforeApplicationShutdown();
                    Ok(())
                })
            })),
            ..Default::default()
        });
        crate::module::<Self>("TerminusModule", vec![(token, provider)])
    }
}
