use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClassSerializerContextOptions {
    pub groups: Vec<String>,
    pub version: Option<f64>,
    pub excludePrefixes: Vec<String>,
    pub excludeExtraneousValues: bool,
    pub strategy: Option<String>,
    pub r#type: Option<String>,
}
