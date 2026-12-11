use super::FileValidator;
use crate::PipeOptions;
use std::sync::Arc;
#[derive(Clone)]
pub struct ParseFileOptions {
    pub validators: Vec<Arc<dyn FileValidator>>,
    pub fileIsRequired: bool,
    pub pipe: PipeOptions,
}
impl Default for ParseFileOptions {
    fn default() -> Self {
        Self {
            validators: Vec::new(),
            fileIsRequired: true,
            pipe: PipeOptions::default(),
        }
    }
}
