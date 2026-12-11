//! Source: nestjs-upstream/packages/core/inspector/interfaces/serialized-graph-metadata.interface.ts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerializedGraphMetadata {
    pub cause: SerializedGraphCause,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerializedGraphCause {
    pub cause_type: SerializedGraphCauseType,
    pub context: Option<String>,
    pub module_id: Option<String>,
    pub node_id: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SerializedGraphCauseType {
    UnknownDependencies,
    Unknown,
}
