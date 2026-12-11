use crate::InjectionToken;
pub fn generateOptionsInjectionToken() -> InjectionToken {
    InjectionToken::named(format!(
        "CONFIGURABLE_MODULE_OPTIONS[{}]",
        crate::utils::random_string_generator::randomStringGenerator()
    ))
}
