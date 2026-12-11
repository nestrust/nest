//! Interface ports from upstream `src/*.interface.ts`.

pub mod throttler_guard_interface;
pub mod throttler_module_options_interface;
pub mod throttler_storage_interface;
pub mod throttler_storage_options_interface;
pub mod throttler_storage_record_interface;

pub use throttler_guard_interface::{ThrottlerLimitDetail, ThrottlerRequest};
pub use throttler_module_options_interface::{
    ThrottlerModuleObjectOptions, ThrottlerModuleOptions, ThrottlerOptions, ThrottlerOptionsFactory,
};
pub use throttler_storage_interface::ThrottlerStorage;
pub use throttler_storage_options_interface::ThrottlerStorageOptions;
pub use throttler_storage_record_interface::ThrottlerStorageRecord;
