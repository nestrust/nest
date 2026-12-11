//! Port path for upstream `packages/testing/testing-instance-loader.ts`.

use crate::core::{
    InjectionToken,
    injector::{InstanceLoadReport, InstanceLoader, InstanceWrapper, NestContainer},
};

use super::interfaces::MockProvider;
use super::testing_injector::TestingInjector;

pub struct TestingInstanceLoader {
    injector: TestingInjector,
    container: NestContainer,
}

impl TestingInstanceLoader {
    pub fn new(container: NestContainer) -> Self {
        Self {
            injector: TestingInjector::new(),
            container,
        }
    }

    pub fn injector(&self) -> &TestingInjector {
        &self.injector
    }

    pub fn container(&self) -> &NestContainer {
        &self.container
    }

    /// Port of upstream `TestingInstanceLoader.createInstancesOfDependencies()`.
    pub fn create_instances_of_dependencies<F>(&mut self, mocker: Option<F>) -> InstanceLoadReport
    where
        F: Fn(&InjectionToken) -> Option<MockProvider> + 'static,
    {
        self.injector.set_container(self.container.clone());
        if let Some(mocker) = mocker {
            self.injector.set_mocker(mocker);
            self.apply_dependency_mocks();
            self.injector.set_container(self.container.clone());
        }

        InstanceLoader.load(&mut self.container)
    }

    fn apply_dependency_mocks(&mut self) {
        let dependencies = self
            .container
            .metadata()
            .modules()
            .flat_map(|module| module.providers.iter())
            .flat_map(|provider| provider.dependencies.iter())
            .filter(|dependency| !self.container.contains_provider(&dependency.token))
            .map(|dependency| dependency.token.clone())
            .collect::<Vec<_>>();

        for token in dependencies {
            let wrapper = InstanceWrapper::pending(token.clone());
            if self
                .injector
                .resolve_component_wrapper(&token, &wrapper)
                .is_ok()
            {
                self.container = self.injector.container().clone();
            }
        }
    }
}
