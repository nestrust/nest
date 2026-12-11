//! Source: nestjs-upstream/packages/core/injector/abstract-instance-resolver.ts.

use crate::core::metadata::{InjectionToken, ModuleId};

use super::{
    InjectorError, InstanceLinksGetOptions, InstanceLinksHost, InstanceLinksLookup,
    InstanceWrapper, NestContainer,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbstractInstanceResolver<'a> {
    instance_links_host: InstanceLinksHost,
    container: &'a NestContainer,
}

impl<'a> AbstractInstanceResolver<'a> {
    pub fn new(container: &'a NestContainer) -> Self {
        Self {
            instance_links_host: InstanceLinksHost::from_container(container),
            container,
        }
    }

    pub fn container(&self) -> &'a NestContainer {
        self.container
    }

    pub fn find(
        &self,
        token: &InjectionToken,
        module_id: Option<&ModuleId>,
        each: bool,
    ) -> Result<AbstractInstanceResolverLookup, InjectorError> {
        match self
            .instance_links_host
            .get_with_options(token, InstanceLinksGetOptions { module_id, each })?
        {
            InstanceLinksLookup::One(link) => Ok(AbstractInstanceResolverLookup::One(
                super::pluck_static_instance(token, link)?,
            )),
            InstanceLinksLookup::Many(links) => links
                .into_iter()
                .map(|link| super::pluck_static_instance(token, link))
                .collect::<Result<Vec<_>, _>>()
                .map(AbstractInstanceResolverLookup::Many),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbstractInstanceResolverLookup {
    One(InstanceWrapper),
    Many(Vec<InstanceWrapper>),
}
