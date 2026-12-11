//! Source: nestjs-upstream/packages/core/helpers/handler-metadata-storage.ts.

use std::collections::HashMap;

use crate::core::helpers::{ClassMetadata, ParamProperties};

pub struct HandlerMetadataStorage<TValue> {
    cache: HashMap<String, TValue>,
}

impl<TValue> HandlerMetadataStorage<TValue> {
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    pub fn set(&mut self, controller: &ClassMetadata, method_name: &str, metadata: TValue) {
        self.cache
            .insert(Self::metadata_key(controller, method_name), metadata);
    }

    pub fn get(&self, controller: &ClassMetadata, method_name: &str) -> Option<&TValue> {
        self.cache.get(&Self::metadata_key(controller, method_name))
    }

    pub fn metadata_key(controller: &ClassMetadata, method_name: &str) -> String {
        format!("{}{}", controller.controller_key(), method_name)
    }
}

/// Compact Rust representation of upstream `HandlerMetadata`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandlerMetadata {
    pub args_length: usize,
    pub paramtypes: Vec<String>,
    pub http_status_code: u16,
    pub response_headers: Vec<(String, String)>,
    pub has_custom_headers: bool,
    pub params_metadata: Vec<ParamProperties>,
    pub handle_response_name: String,
}
