//! Source: nestjs-upstream/packages/core/injector/module-ref.ts.

use crate::core::metadata::{InjectionToken, ModuleId, ProviderScope};

use super::{
    InjectorError, InstanceLink, InstanceLinksGetOptions, InstanceLinksHost, InstanceLinksLookup,
    InstanceWrapper, NestContainer,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleRef<'a> {
    container: &'a NestContainer,
    module_id: Option<ModuleId>,
}

impl<'a> ModuleRef<'a> {
    pub fn new(container: &'a NestContainer) -> Self {
        Self {
            container,
            module_id: None,
        }
    }

    pub fn for_module(container: &'a NestContainer, module_id: ModuleId) -> Self {
        Self {
            container,
            module_id: Some(module_id),
        }
    }

    pub fn module_id(&self) -> Option<&ModuleId> {
        self.module_id.as_ref()
    }

    pub fn get(&self, token: &InjectionToken) -> Option<&'a InstanceWrapper> {
        self.container.get_provider(token)
    }

    pub fn has(&self, token: &InjectionToken) -> bool {
        self.container.contains_provider(token)
    }

    pub fn find(
        &self,
        token: &InjectionToken,
        options: ModuleRefGetOrResolveOptions<'_>,
    ) -> Result<ModuleRefLookup, InjectorError> {
        let instance_links_host = InstanceLinksHost::from_container(self.container);
        let module_id = options.module_id.or(self.module_id.as_ref());
        match instance_links_host.get_with_options(
            token,
            InstanceLinksGetOptions {
                module_id,
                each: options.each,
            },
        )? {
            InstanceLinksLookup::One(link) => {
                Ok(ModuleRefLookup::One(pluck_static_instance(token, link)?))
            }
            InstanceLinksLookup::Many(links) => links
                .into_iter()
                .map(|link| pluck_static_instance(token, link))
                .collect::<Result<Vec<_>, _>>()
                .map(ModuleRefLookup::Many),
        }
    }

    pub fn introspect(&self, token: &InjectionToken) -> Result<IntrospectionResult, InjectorError> {
        let instance_links_host = InstanceLinksHost::from_container(self.container);
        let link = instance_links_host.get(token)?;
        let scope = if !link.wrapper_ref.is_dependency_tree_static() {
            ProviderScope::Request
        } else if link.wrapper_ref.is_transient() {
            ProviderScope::Transient
        } else {
            ProviderScope::Singleton
        };

        Ok(IntrospectionResult { scope })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ModuleRefGetOrResolveOptions<'a> {
    pub module_id: Option<&'a ModuleId>,
    pub each: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleRefLookup {
    One(InstanceWrapper),
    Many(Vec<InstanceWrapper>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntrospectionResult {
    pub scope: ProviderScope,
}

pub(crate) fn pluck_static_instance(
    token: &InjectionToken,
    link: InstanceLink,
) -> Result<InstanceWrapper, InjectorError> {
    if link.wrapper_ref.scope() == ProviderScope::Request
        || link.wrapper_ref.is_transient()
        || !link.wrapper_ref.is_dependency_tree_static()
    {
        return Err(InjectorError::InvalidClassScope(token.clone()));
    }

    Ok(link.wrapper_ref)
}
