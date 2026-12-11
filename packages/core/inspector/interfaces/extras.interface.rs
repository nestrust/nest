#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachedEnhancerDefinition {
    pub nodeId: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrphanedEnhancerDefinition {
    pub subtype: String,
    pub r#ref: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Extras {
    pub orphanedEnhancers: Vec<OrphanedEnhancerDefinition>,
    pub attachedEnhancers: Vec<AttachedEnhancerDefinition>,
}
