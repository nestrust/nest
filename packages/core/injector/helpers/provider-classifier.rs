use crate::injector::instance_wrapper::Provider;
pub fn isClassProvider(provider: &Provider) -> bool {
    matches!(provider, Provider::Class { .. })
}
pub fn isValueProvider(provider: &Provider) -> bool {
    matches!(provider, Provider::Value(_))
}
pub fn isFactoryProvider(provider: &Provider) -> bool {
    matches!(provider, Provider::Factory { .. })
}
