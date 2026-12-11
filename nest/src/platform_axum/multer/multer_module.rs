//! Port path for upstream `packages/platform-express/multer/multer.module.ts`.

use std::sync::atomic::{AtomicU64, Ordering};

use super::files_constants::MULTER_MODULE_OPTIONS;
use super::interfaces::MulterOptions;
use super::multer_constants::MULTER_MODULE_ID;

static MULTER_MODULE_ID_SEQUENCE: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MulterModuleDefinition {
    pub module: &'static str,
    pub options_provider: &'static str,
    pub options: MulterOptions,
    pub module_id_provider: &'static str,
    pub module_id: String,
    pub exports: Vec<&'static str>,
}

impl MulterModuleDefinition {
    pub fn register(options: MulterOptions) -> Self {
        Self {
            module: "MulterModule",
            options_provider: MULTER_MODULE_OPTIONS,
            options,
            module_id_provider: MULTER_MODULE_ID,
            module_id: next_multer_module_id(),
            exports: vec![MULTER_MODULE_OPTIONS],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MulterAsyncModuleDefinition {
    pub module: &'static str,
    pub imports: Vec<String>,
    pub options_provider: MulterAsyncOptionsProvider,
    pub class_provider: Option<String>,
    pub module_id_provider: &'static str,
    pub module_id: String,
    pub exports: Vec<&'static str>,
}

impl MulterAsyncModuleDefinition {
    pub fn register_async(options: MulterModuleAsyncOptions) -> Self {
        let options_provider = if let Some(factory) = options.use_factory.clone() {
            MulterAsyncOptionsProvider::Factory {
                factory,
                inject: options.inject,
            }
        } else {
            MulterAsyncOptionsProvider::OptionsFactory {
                factory_type: options
                    .use_existing
                    .clone()
                    .or_else(|| options.use_class.clone())
                    .unwrap_or_default(),
            }
        };

        let class_provider =
            if options.use_existing.is_none() && options.use_factory.as_ref().is_none() {
                options.use_class
            } else {
                None
            };

        Self {
            module: "MulterModule",
            imports: options.imports,
            options_provider,
            class_provider,
            module_id_provider: MULTER_MODULE_ID,
            module_id: next_multer_module_id(),
            exports: vec![MULTER_MODULE_OPTIONS],
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MulterModuleAsyncOptions {
    pub imports: Vec<String>,
    pub use_existing: Option<String>,
    pub use_class: Option<String>,
    pub use_factory: Option<String>,
    pub inject: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MulterAsyncOptionsProvider {
    Factory {
        factory: String,
        inject: Vec<String>,
    },
    OptionsFactory {
        factory_type: String,
    },
}

fn next_multer_module_id() -> String {
    let id = MULTER_MODULE_ID_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    format!("multer-module-{id}")
}
