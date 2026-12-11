use crate::{InjectionToken, Provider, interfaces::modules::ProviderKind};
use std::collections::{HashMap, HashSet};
pub fn getInjectionProviders(providers: &[Provider], inject: &[InjectionToken]) -> Vec<Provider> {
    let lookup: HashMap<_, _> = providers
        .iter()
        .map(|provider| (&provider.token, provider))
        .collect();
    let mut pending: Vec<_> = inject.iter().rev().collect();
    let mut included = HashSet::new();
    let mut result = Vec::new();
    while let Some(token) = pending.pop() {
        let Some(&provider) = lookup.get(token) else {
            continue;
        };
        if !included.insert(token) {
            continue;
        }
        result.push(provider.clone());
        match &provider.kind {
            ProviderKind::Factory { inject, .. } => {
                pending.extend(inject.iter().rev().map(|dependency| &dependency.token))
            }
            ProviderKind::Existing(target) => pending.push(target),
            ProviderKind::Value(_) => {}
        }
    }
    result
}
