use indexmap::IndexMap;

#[derive(Debug, Clone, PartialEq)]
pub struct TargetMap {
    pub target: String,
    pub properties: IndexMap<String, String>,
}
