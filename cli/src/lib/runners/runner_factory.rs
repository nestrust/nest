//! Upstream source: `../nest-cli/lib/runners/runner.factory.ts`.

use std::path::Path;

use super::{ProcessRunner, RunnerKind};

pub fn create(kind: RunnerKind) -> ProcessRunner {
    super::RunnerFactory::create(kind)
}

pub fn create_schematic(schematics_binary: impl AsRef<Path>) -> ProcessRunner {
    super::RunnerFactory::create_schematic(schematics_binary)
}
