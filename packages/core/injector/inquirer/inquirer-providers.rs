use crate::injector::{
    instance_wrapper::{InjectionToken, Provider, Scope},
    module::ProviderRegistration,
};
use crate::interfaces::module_definition_interface::NativeProvider;
pub fn inquirerProvider() -> NativeProvider {
    let mut registration = ProviderRegistration::custom(
        InjectionToken::named(super::inquirer_constants::INQUIRER),
        "INQUIRER",
        Provider::Factory { inject: Vec::new() },
    );
    registration.scope = Scope::TRANSIENT;
    NativeProvider::new(registration)
}
