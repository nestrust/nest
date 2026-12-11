use crate::interfaces::{ClassTransformOptions, Strategy};

/// These are the default options used by any transformation operation.
pub fn defaultOptions() -> ClassTransformOptions {
    ClassTransformOptions {
        strategy: None,
        excludeExtraneousValues: false,
        groups: None,
        version: None,
        excludePrefixes: None,
        ignoreDecorators: false,
        targetMaps: None,
        enableCircularCheck: false,
        enableImplicitConversion: false,
        exposeDefaultValues: false,
        exposeUnsetFields: true,
    }
}

pub fn exposeAllStrategy() -> Strategy {
    Strategy::exposeAll
}
