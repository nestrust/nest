# cli release plan

## Package Shape

Initial shape: keep `cli` as a library crate while conversion work builds a typed compatibility core.

Next decision point: add a binary entrypoint once command parsing, configuration loading, runner execution, and at least one command flow can run end-to-end.

## Publication Names

Current crate name: `cli`.

Current binary target name: `cli`.

Registry verification note: `cli` depends on the workspace crate `schematics`. During package verification, Cargo rewrites the local workspace dependency into a registry dependency at the workspace version. That means `cargo package -p cli` is expected to fail until `schematics` has already been published to the configured registry.

## First Milestone

- JSON configuration loading with upstream defaults.
- Command/action descriptors wired to parser-ready models.
- Package manager detection and command generation parity.
- Runner execution API with mockable boundaries.
- Schematics discovery and command construction.
- Compiler build/watch plan generation without invoking TypeScript toolchains directly.
- Focused compatibility tests for local deterministic behavior.

## Verification Commands

Run these before merging changes to `cli`:

```powershell
cargo fmt --manifest-path .\cli\Cargo.toml
cargo check --manifest-path .\cli\Cargo.toml --tests
```

Run the workspace release check from the repository root before publishing:

```powershell
.\scripts\Release-Check.ps1
```

That script packages `cli` with `--no-verify`, unpacks the generated crate, patches only the temporary unpacked manifest to use local `schematics`, and runs `cargo check --all-targets` against the packaged source. This is a safe local artifact check, not a fake publish and not a replacement for the real registry-backed `cli` package verification.

Run this when the host has a working linker:

```powershell
cargo test --manifest-path .\cli\Cargo.toml
```

## Known Local Caveat

On this Windows machine, `cargo test` may fail if MSVC `link.exe` is missing. `cargo check --tests` still verifies type-checking for test targets, but it does not execute tests.

## Release Readiness Gates

- README documents current status and development workflow.
- Upstream MIT license attribution is present.
- Compatibility matrix identifies supported, partial, and deferred Nest CLI behavior.
- CI runs format, clippy, and tests on at least one configured platform.
- First binary command flow is exercised in an integration test.
- `schematics` is published and visible on the configured registry before `cli` dry-run or publish.
