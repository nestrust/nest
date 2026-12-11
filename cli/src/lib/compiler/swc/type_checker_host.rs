//! Upstream source: `../nest-cli/lib/compiler/swc/type-checker-host.ts`.

use std::path::PathBuf;

pub use super::super::SwcTypeCheckerHostPlan;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TypeCheckerHostRunOptions {
    pub ts_config_path: PathBuf,
    pub output_dir: PathBuf,
    pub watch: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TypeCheckerHost;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeCheckerHostRunResult {
    pub options: TypeCheckerHostRunOptions,
    pub errors: usize,
    pub metadata_generated: bool,
}

impl TypeCheckerHost {
    pub fn create_run_options(plan: &SwcTypeCheckerHostPlan) -> TypeCheckerHostRunOptions {
        TypeCheckerHostRunOptions {
            ts_config_path: plan.ts_config_path.clone(),
            output_dir: plan.output_dir.clone(),
            watch: plan.watch,
        }
    }

    pub fn run(plan: &SwcTypeCheckerHostPlan, diagnostics: &[String]) -> TypeCheckerHostRunResult {
        TypeCheckerHostRunResult {
            options: Self::create_run_options(plan),
            errors: diagnostics.len(),
            metadata_generated: diagnostics.is_empty(),
        }
    }
}
