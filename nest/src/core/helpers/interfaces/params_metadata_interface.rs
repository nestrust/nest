//! Source: nestjs-upstream/packages/core/helpers/interfaces/params-metadata.interface.ts.

use std::collections::HashMap;

pub type ParamsMetadata = HashMap<usize, ParamMetadata>;

/// Port of upstream `helpers/interfaces/params-metadata.interface.ts`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParamMetadata {
    pub index: usize,
    pub data: Option<String>,
}

impl ParamMetadata {
    pub fn new(index: usize) -> Self {
        Self { index, data: None }
    }

    pub fn with_data(mut self, data: impl Into<String>) -> Self {
        self.data = Some(data.into());
        self
    }
}
