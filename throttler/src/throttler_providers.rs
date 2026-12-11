//! Port map for upstream `src/throttler.providers.ts`.

use crate::interfaces::ThrottlerModuleOptions;
use crate::throttler_constants::THROTTLER_OPTIONS;
use crate::throttler_module::Provider;

pub fn createThrottlerProviders(options: ThrottlerModuleOptions) -> Vec<Provider> {
    vec![Provider::value(THROTTLER_OPTIONS, options)]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThrottlerStorageProviderDescriptor {
    pub provide: &'static str,
    pub inject: [&'static str; 1],
}

pub const ThrottlerStorageProvider: ThrottlerStorageProviderDescriptor =
    ThrottlerStorageProviderDescriptor {
        provide: "ThrottlerStorage",
        inject: [THROTTLER_OPTIONS],
    };

pub const fn getOptionsToken() -> &'static str {
    THROTTLER_OPTIONS
}

pub const fn getStorageToken() -> &'static str {
    ThrottlerStorageProvider.provide
}
