use crate::injector::instance_wrapper::InjectionToken;
#[derive(Clone, Debug)]
pub struct RouteTreeEntry {
    pub path: String,
    pub module: Option<InjectionToken>,
    pub children: Vec<RouteTreeEntry>,
}
pub type Routes = Vec<RouteTreeEntry>;

/// Upstream public name for the native route tree descriptor.
pub type RouteTree = RouteTreeEntry;

/// A route tree retaining the distinction between a bare module child and a
/// route descriptor with an explicit path (including the empty string).
#[derive(Clone, Debug)]
pub struct RouteTreeNode {
    pub path: String,
    pub module: Option<InjectionToken>,
    pub children: Vec<RouteTreeChild>,
}

#[derive(Clone, Debug)]
pub enum RouteTreeChild {
    Module(InjectionToken),
    Route(RouteTreeNode),
}

pub type NestedRoutes = Vec<RouteTreeNode>;

impl From<&RouteTreeEntry> for RouteTreeNode {
    fn from(entry: &RouteTreeEntry) -> Self {
        Self {
            path: entry.path.clone(),
            module: entry.module.clone(),
            children: entry
                .children
                .iter()
                .map(|child| RouteTreeChild::Route(Self::from(child)))
                .collect(),
        }
    }
}
