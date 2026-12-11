#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphCause {
    UnknownDependencies {
        context: String,
        moduleId: Option<String>,
        nodeId: Option<String>,
    },
    /// Native structured form of the upstream InjectorDependencyContext.
    /// Keep the legacy string variant for callers constructing diagnostics manually.
    UnknownDependenciesStructured {
        context: crate::injector::injector::InjectorDependencyContext,
        moduleId: Option<String>,
        nodeId: Option<String>,
    },
    Unknown {
        error: String,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SerializedGraphMetadata {
    pub cause: GraphCause,
}
