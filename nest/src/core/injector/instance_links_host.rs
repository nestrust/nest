//! Source: nestjs-upstream/packages/core/injector/instance-links-host.ts.

use std::collections::HashMap;

use crate::core::metadata::{InjectionToken, ModuleId};

use super::{InjectorError, InstanceWrapper, NestContainer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostCollection {
    Providers,
    Controllers,
    Injectables,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstanceLink {
    pub token: InjectionToken,
    pub wrapper_ref: InstanceWrapper,
    pub collection: HostCollection,
    pub module_id: ModuleId,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstanceLinksHost {
    instance_links: HashMap<InjectionToken, Vec<InstanceLink>>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InstanceLinksGetOptions<'a> {
    pub module_id: Option<&'a ModuleId>,
    pub each: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstanceLinksLookup {
    One(InstanceLink),
    Many(Vec<InstanceLink>),
}

impl InstanceLinksHost {
    pub fn from_container(container: &NestContainer) -> Self {
        let mut host = Self::default();
        host.initialize(container);
        host
    }

    pub fn get(&self, token: &InjectionToken) -> Result<InstanceLink, InjectorError> {
        match self.get_with_options(token, InstanceLinksGetOptions::default())? {
            InstanceLinksLookup::One(link) => Ok(link),
            InstanceLinksLookup::Many(_) => unreachable!("default lookup returns one link"),
        }
    }

    pub fn get_with_options(
        &self,
        token: &InjectionToken,
        options: InstanceLinksGetOptions<'_>,
    ) -> Result<InstanceLinksLookup, InjectorError> {
        let links = self
            .instance_links
            .get(token)
            .ok_or_else(|| InjectorError::UnknownElement(token.label().to_owned()))?;

        if options.each {
            return Ok(InstanceLinksLookup::Many(links.clone()));
        }

        let link = if let Some(module_id) = options.module_id {
            links.iter().find(|item| &item.module_id == module_id)
        } else {
            links.last()
        };

        link.cloned()
            .map(InstanceLinksLookup::One)
            .ok_or_else(|| InjectorError::UnknownElement(token.label().to_owned()))
    }

    pub fn module_for(&self, token: &InjectionToken) -> Option<&ModuleId> {
        self.instance_links
            .get(token)
            .and_then(|links| links.last())
            .map(|link| &link.module_id)
    }

    pub fn links_for(&self, token: &InjectionToken) -> Option<&[InstanceLink]> {
        self.instance_links.get(token).map(Vec::as_slice)
    }

    fn initialize(&mut self, container: &NestContainer) {
        for module in container.modules().ordered_values() {
            for provider in &module.providers {
                let wrapper = container
                    .get_provider(&provider.token)
                    .cloned()
                    .unwrap_or_else(|| InstanceWrapper::pending(provider.token.clone()))
                    .with_scope(provider.scope)
                    .with_factory_kind(provider.factory_kind)
                    .with_dependencies(provider.dependencies.iter().map(|dep| dep.token.clone()));
                self.add_link(
                    wrapper,
                    provider.token.clone(),
                    &module.id,
                    HostCollection::Providers,
                );
            }
            for controller in &module.controllers {
                self.add_link(
                    InstanceWrapper::pending(controller.token.clone()),
                    controller.token.clone(),
                    &module.id,
                    HostCollection::Controllers,
                );
            }
        }
    }

    fn add_link(
        &mut self,
        wrapper_ref: InstanceWrapper,
        token: InjectionToken,
        module_id: &ModuleId,
        collection: HostCollection,
    ) {
        let link = InstanceLink {
            token: token.clone(),
            wrapper_ref,
            collection,
            module_id: module_id.clone(),
        };
        self.instance_links.entry(token).or_default().push(link);
    }
}
