//! Upstream source: `../nest-cli/lib/runners/npm.runner.ts`.

use super::{ProcessRunner, Runner, RunnerKind};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NpmRunner {
    inner: ProcessRunner,
}

impl NpmRunner {
    pub fn new() -> Self {
        Self {
            inner: ProcessRunner::new(RunnerKind::Npm),
        }
    }

    pub fn inner(&self) -> &ProcessRunner {
        &self.inner
    }

    pub fn into_inner(self) -> ProcessRunner {
        self.inner
    }
}

impl Default for NpmRunner {
    fn default() -> Self {
        Self::new()
    }
}

impl Runner for NpmRunner {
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
