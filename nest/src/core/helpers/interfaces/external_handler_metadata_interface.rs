//! Source: nestjs-upstream/packages/core/helpers/interfaces/external-handler-metadata.interface.ts.

use crate::core::helpers::ParamProperties;

pub struct ExternalHandlerMetadata {
    pub args_length: usize,
    pub paramtypes: Vec<String>,
    params_metadata: Vec<ParamProperties>,
}

impl ExternalHandlerMetadata {
    pub fn new(
        args_length: usize,
        paramtypes: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            args_length,
            paramtypes: paramtypes.into_iter().map(Into::into).collect(),
            params_metadata: Vec::new(),
        }
    }

    pub fn with_params_metadata(mut self, params_metadata: Vec<ParamProperties>) -> Self {
        self.params_metadata = params_metadata;
        self
    }

    pub fn get_params_metadata(
        &self,
        _module_key: &str,
        _context_id: Option<crate::core::injector::ContextId>,
        _inquirer_id: Option<&str>,
    ) -> Vec<ParamProperties> {
        self.params_metadata.clone()
    }
}
