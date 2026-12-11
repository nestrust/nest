//! Port path for upstream `packages/testing/testing-injector.ts`.

use std::collections::HashSet;

use crate::core::{
    InjectionToken, ProviderScope,
    injector::{Injector, InjectorError, InstanceWrapper, NestContainer},
};

use super::interfaces::{MockFactory, MockProvider};

pub struct TestingInjector {
    injector: Injector,
    mocker: Option<MockFactory>,
    container: NestContainer,
    internal_core_exports: HashSet<InjectionToken>,
}

impl TestingInjector {
    pub fn new() -> Self {
        Self {
            injector: Injector,
            mocker: None,
            container: NestContainer::new(),
            internal_core_exports: HashSet::new(),
        }
    }

    /// Port of upstream `TestingInjector.setMocker()`.
    pub fn set_mocker<F>(&mut self, mocker: F)
    where
        F: Fn(&InjectionToken) -> Option<MockProvider> + 'static,
    {
        self.mocker = Some(Box::new(mocker));
    }

    /// Port of upstream `TestingInjector.setContainer()`.
    pub fn set_container(&mut self, container: NestContainer) {
        self.container = container;
    }

    pub fn container(&self) -> &NestContainer {
        &self.container
    }

    pub fn internal_core_exports(&self) -> &HashSet<InjectionToken> {
        &self.internal_core_exports
    }

    /// Port of upstream `TestingInjector.resolveComponentWrapper()`.
    pub fn resolve_component_wrapper(
        &mut self,
        name: &InjectionToken,
        wrapper: &InstanceWrapper,
    ) -> Result<InstanceWrapper, InjectorError> {
        self.resolve_or_mock(name, wrapper)
    }

    /// Port of upstream `TestingInjector.resolveComponentHost()`.
    pub fn resolve_component_host(
        &mut self,
        instance_wrapper: &InstanceWrapper,
    ) -> Result<InstanceWrapper, InjectorError> {
        let Some(name) = instance_wrapper.token.as_ref() else {
            return Err(InjectorError::ProviderNotFound(InjectionToken::named(
                "<anonymous>",
            )));
        };
        self.resolve_or_mock(&name.clone(), instance_wrapper)
    }

    fn resolve_or_mock(
        &mut self,
        name: &InjectionToken,
        wrapper: &InstanceWrapper,
    ) -> Result<InstanceWrapper, InjectorError> {
        match self.injector.lookup(&self.container, name) {
            Ok(existing_provider_wrapper) => Ok(existing_provider_wrapper.clone()),
            Err(err) => self.mock_wrapper(err, name, wrapper),
        }
    }

    fn mock_wrapper(
        &mut self,
        err: InjectorError,
        name: &InjectionToken,
        wrapper: &InstanceWrapper,
    ) -> Result<InstanceWrapper, InjectorError> {
        let Some(mocker) = &self.mocker else {
            return Err(err);
        };

        let Some(mocked_provider) = mocker(name) else {
            return Err(err);
        };

        let mut mocked_metadata = mocked_provider.metadata;
        mocked_metadata.token = name.clone();
        mocked_metadata.scope = provider_scope_for_wrapper(wrapper);
        self.container
            .metadata_mut()
            .register_provider(mocked_metadata.clone());
        self.container.register_value(name.clone());
        self.internal_core_exports.insert(name.clone());

        Ok(InstanceWrapper::resolved(name.clone()))
    }
}

impl Default for TestingInjector {
    fn default() -> Self {
        Self::new()
    }
}

fn provider_scope_for_wrapper(wrapper: &InstanceWrapper) -> ProviderScope {
    wrapper.scope()
}
