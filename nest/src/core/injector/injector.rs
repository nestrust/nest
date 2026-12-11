//! Source: nestjs-upstream/packages/core/injector/injector.ts.

use crate::core::metadata::InjectionToken;

use super::{InstanceWrapper, NestContainer};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Injector;

impl Injector {
    pub fn lookup<'a>(
        &self,
        container: &'a NestContainer,
        token: &InjectionToken,
    ) -> Result<&'a InstanceWrapper, InjectorError> {
        container
            .get_provider(token)
            .ok_or_else(|| InjectorError::ProviderNotFound(token.clone()))
    }

    pub fn assert_no_circular_dependencies(
        &self,
        container: &NestContainer,
    ) -> Result<(), InjectorError> {
        for token in container.provider_tokens() {
            let mut stack = Vec::new();
            detect_cycle(container, token, &mut stack)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CircularDependencyDiagnostic {
    pub chain: Vec<InjectionToken>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InjectorError {
    ProviderNotFound(InjectionToken),
    UnknownElement(String),
    InvalidClassScope(InjectionToken),
    CircularDependency(CircularDependencyDiagnostic),
}

pub(crate) fn detect_cycle(
    container: &NestContainer,
    token: &InjectionToken,
    stack: &mut Vec<InjectionToken>,
) -> Result<(), InjectorError> {
    if let Some(position) = stack.iter().position(|item| item == token) {
        let mut chain = stack[position..].to_vec();
        chain.push(token.clone());
        return Err(InjectorError::CircularDependency(
            CircularDependencyDiagnostic { chain },
        ));
    }

    let Some(wrapper) = container.get_provider(token) else {
        return Ok(());
    };

    stack.push(token.clone());
    for dependency in wrapper.dependencies() {
        detect_cycle(container, dependency, stack)?;
    }
    stack.pop();
    Ok(())
}
