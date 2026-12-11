//! Upstream source: `../nest-cli/lib/compiler/swc/forked-type-checker.ts`.

pub use super::super::SwcForkedTypeCheckerPlan;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForkedTypeCheckerPlan {
    pub ts_config_path: std::path::PathBuf,
    pub app_name: Option<String>,
    pub source_root: std::path::PathBuf,
    pub watch: bool,
    pub process_name: String,
}

impl From<&SwcForkedTypeCheckerPlan> for ForkedTypeCheckerPlan {
    fn from(plan: &SwcForkedTypeCheckerPlan) -> Self {
        Self {
            ts_config_path: plan.ts_config_path.clone(),
            app_name: plan.app_name.clone(),
            source_root: plan.source_root.clone(),
            watch: plan.watch,
            process_name: "nest-swc-type-checker".to_string(),
        }
    }
}
