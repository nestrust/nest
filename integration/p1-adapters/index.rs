#[path = "bull/bull.module.rs"]
mod bull_module;
#[path = "cache-manager/cache.module.rs"]
mod cache_module;
#[path = "cqrs/cqrs.module.rs"]
mod cqrs_module;
#[path = "event-emitter/event-emitter.module.rs"]
mod event_emitter_module;
#[path = "schedule/schedule.module.rs"]
mod schedule_module;
#[path = "serve-static/serve-static.module.rs"]
mod serve_static_module;
#[path = "terminus/terminus.module.rs"]
mod terminus_module;
#[path = "throttler/throttler.module.rs"]
mod throttler_module;

pub use bull_module::{BullModule, get_queue_token};
pub use cache_module::CacheModule;
pub use cqrs_module::CqrsModule;
pub use event_emitter_module::EventEmitterModule;
pub use schedule_module::{ScheduleModule, Scheduler};
pub use serve_static_module::ServeStaticModule;
pub use terminus_module::TerminusModule;
pub use throttler_module::{ThrottlerGuard, ThrottlerModule, ThrottlerPolicy};
pub use {bull, cache_manager, cqrs, event_emitter, schedule, serve_static, terminus, throttler};

use nest_core::{
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, ModuleMetadata, NativeProvider},
};

fn module<T: Default + Send + Sync + 'static>(
    name: &str,
    providers: Vec<(InjectionToken, NativeProvider)>,
) -> ModuleDefinition {
    let mut metadata = ModuleMetadata::new::<T>(name);
    (metadata.exports, metadata.providers) = providers.into_iter().unzip();
    ModuleDefinition::dynamic_module(metadata)
}
