//! Source: nestjs-upstream/packages/core/middleware/container.ts.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MiddlewareContainer {
    entries: Vec<String>,
}

impl MiddlewareContainer {
    pub fn add(&mut self, entry: impl Into<String>) {
        self.entries.push(entry.into());
    }

    pub fn entries(&self) -> &[String] {
        &self.entries
    }
}
