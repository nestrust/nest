//! Upstream source: `../nest-cli/lib/package-managers/project.dependency.ts`.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectDependency {
    pub name: String,
    pub version: String,
}

impl ProjectDependency {
    pub fn new(name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
        }
    }
}
