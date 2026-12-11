//! Upstream source: `../nest-cli/lib/runners/git.runner.ts`.

use super::{ProcessRunner, Runner, RunnerKind};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitRunner {
    inner: ProcessRunner,
}

impl GitRunner {
    pub fn new() -> Self {
        Self {
            inner: ProcessRunner::new(RunnerKind::Git),
        }
    }

    pub fn inner(&self) -> &ProcessRunner {
        &self.inner
    }

    pub fn into_inner(self) -> ProcessRunner {
        self.inner
    }
}

impl Default for GitRunner {
    fn default() -> Self {
        Self::new()
    }
}

impl Runner for GitRunner {
    fn kind(&self) -> RunnerKind {
        self.inner.kind()
    }

    fn binary(&self) -> &str {
        self.inner.binary()
    }

    fn prefix_args(&self) -> &[String] {
        self.inner.prefix_args()
    }
}
