use crate::HttpValue;
#[derive(Clone, Default)]
pub struct StandardSchemaSerializerContextOptions {
    pub schema: Option<String>,
    pub validateOptions: Option<HttpValue>,
}
