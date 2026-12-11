//! Upstream source: `../nest-cli/lib/runners/runner.ts`.

pub type Runner = super::RunnerKind;

pub fn binary(runner: Runner) -> &'static str {
    runner.binary()
}
