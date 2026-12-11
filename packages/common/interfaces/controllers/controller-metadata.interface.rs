#[derive(Clone, Debug, Default)]
pub struct ControllerMetadata {
    pub path: Vec<String>,
    pub host: Vec<String>,
    pub version: Vec<String>,
    pub scope: crate::ScopeOptions,
}
