//! Source: nestjs-upstream/packages/core/injector/instance-wrapper.ts.

use crate::core::metadata::{InjectionToken, ProviderFactoryKind, ProviderScope};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstanceWrapper {
    pub token: Option<InjectionToken>,
    resolved: bool,
    dependencies: Vec<InjectionToken>,
    scope: ProviderScope,
    factory_kind: ProviderFactoryKind,
    dependency_tree_static: bool,
    static_transient_instances: Vec<InstanceWrapper>,
}

impl InstanceWrapper {
    pub fn pending(token: InjectionToken) -> Self {
        Self {
            token: Some(token),
            resolved: false,
            dependencies: Vec::new(),
            scope: ProviderScope::default(),
            factory_kind: ProviderFactoryKind::default(),
            dependency_tree_static: true,
            static_transient_instances: Vec::new(),
        }
    }

    pub fn resolved(token: InjectionToken) -> Self {
        Self {
            token: Some(token),
            resolved: true,
            dependencies: Vec::new(),
            scope: ProviderScope::default(),
            factory_kind: ProviderFactoryKind::default(),
            dependency_tree_static: true,
            static_transient_instances: Vec::new(),
        }
    }

    pub fn is_resolved(&self) -> bool {
        self.resolved
    }

    pub fn mark_resolved(&mut self) {
        self.resolved = true;
    }

    pub fn dependencies(&self) -> &[InjectionToken] {
        &self.dependencies
    }

    pub fn scope(&self) -> ProviderScope {
        self.scope
    }

    pub fn factory_kind(&self) -> ProviderFactoryKind {
        self.factory_kind
    }

    pub fn is_transient(&self) -> bool {
        self.scope == ProviderScope::Transient
    }

    pub fn is_dependency_tree_static(&self) -> bool {
        self.dependency_tree_static
    }

    pub fn static_transient_instances(&self) -> &[InstanceWrapper] {
        &self.static_transient_instances
    }

    pub fn with_dependencies(
        mut self,
        dependencies: impl IntoIterator<Item = InjectionToken>,
    ) -> Self {
        self.dependencies = dependencies.into_iter().collect();
        self
    }

    pub fn with_scope(mut self, scope: ProviderScope) -> Self {
        self.scope = scope;
        if scope == ProviderScope::Request {
            self.dependency_tree_static = false;
        }
        self
    }

    pub fn with_factory_kind(mut self, factory_kind: ProviderFactoryKind) -> Self {
        self.factory_kind = factory_kind;
        self
    }

    pub fn with_dependency_tree_static(mut self, dependency_tree_static: bool) -> Self {
        self.dependency_tree_static = dependency_tree_static;
        self
    }

    pub fn with_static_transient_instance(mut self, instance: InstanceWrapper) -> Self {
        self.static_transient_instances.push(instance);
        self
    }
}
