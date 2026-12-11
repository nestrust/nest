use super::router_execution_context::HandlerMetadata;
#[derive(Clone)]
pub struct RouteDefinition {
    pub path: Vec<String>,
    pub requestMethod: String,
    pub targetCallback: HandlerMetadata,
    pub methodName: String,
    pub version: Option<Vec<Option<String>>>,
    pub filters: Vec<super::interfaces::exceptions_filter_interface::ExceptionFilterMetadata>,
}
pub struct PathsExplorer;
impl PathsExplorer {
    /// Native method metadata is supplied by the controller registration (no JS prototype reflection).
    pub fn scanForPaths(&self, methods: &[RouteDefinition]) -> Vec<RouteDefinition> {
        methods
            .iter()
            .filter(|m| !m.path.is_empty())
            .map(|m| {
                let mut m = m.clone();
                m.path = m
                    .path
                    .iter()
                    .map(|p| {
                        if p.is_empty() || p.starts_with('/') || p.starts_with("{/") {
                            p.clone()
                        } else {
                            format!("/{p}")
                        }
                    })
                    .collect();
                m
            })
            .collect()
    }
    pub fn exploreMethodMetadata(
        &self,
        methods: &[RouteDefinition],
        methodName: &str,
    ) -> Option<RouteDefinition> {
        self.scanForPaths(methods)
            .into_iter()
            .find(|m| m.methodName == methodName)
    }
}
