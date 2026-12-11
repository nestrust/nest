#[derive(Debug, Clone, Default, PartialEq)]
pub struct TransformOptions {
    pub since: Option<f64>,
    pub until: Option<f64>,
    pub groups: Option<Vec<String>>,
    pub toClassOnly: bool,
    pub toPlainOnly: bool,
}
