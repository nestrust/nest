//! Injection provider discovery utility.

use crate::common::module_utils::interfaces::{InjectionTokenOrOptional, ModuleUtilsProvider};
use crate::core::metadata::InjectionToken;
use std::collections::HashSet;

pub fn get_injection_providers(
    providers: &[ModuleUtilsProvider],
    tokens: &[InjectionTokenOrOptional],
) -> Vec<ModuleUtilsProvider> {
    let mut result = Vec::new();
    let mut result_indexes = HashSet::new();
    let mut search: Vec<InjectionToken> = tokens.iter().map(|item| item.token().clone()).collect();

    while !search.is_empty() {
        let matches: Vec<(usize, ModuleUtilsProvider)> = providers
            .iter()
            .enumerate()
            .filter(|(index, provider)| {
                !result_indexes.contains(index)
                    && search
                        .iter()
                        .any(|token| provider_matches_token(provider, token))
            })
            .map(|(index, provider)| (index, provider.clone()))
            .collect();

        for (index, provider) in &matches {
            result_indexes.insert(*index);
            result.push(provider.clone());
        }

        search = matches
            .iter()
            .flat_map(|(_, provider)| provider.inject().iter())
            .map(|item| item.token().clone())
            .collect();
    }

    result
}

fn provider_matches_token(provider: &ModuleUtilsProvider, token: &InjectionToken) -> bool {
    match provider {
        ModuleUtilsProvider::Token(provider_token) => provider_token == token,
        _ => provider.token() == token,
    }
}
