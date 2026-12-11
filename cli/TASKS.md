# cli conversion checklist

Source project: `../nest-cli` cloned from `https://github.com/nestjs/nest-cli`.

## Setup

- [x] Clone upstream `nestjs/nest-cli` into `../nest-cli`.
- [x] Create Rust library crate `cli`.
- [x] Add first-pass Rust module map matching the upstream CLI domains.
- [x] Rename Rust crate/folder from `nestrs-cli` to `cli`.
- [x] Decide final package shape: library plus `cli` binary wrapper.
- [x] Add baseline dependencies after API boundaries are clear.
- [x] Define dependency port strategy: Nest-owned packages become separate `nestrs` crates; other dependencies use reputable Rust crates or local behavior ports when needed.
- [x] Keep `@nestjs/schematics` behavior behind a typed Rust boundary implemented by the separate `schematics` package.
- [x] Add CI commands for `cargo fmt`, `cargo clippy`, and `cargo test`.

## Upstream inventory

- [x] Identify high-level upstream areas: commands, actions, compiler, configuration, schematics, package managers, runners, UI, and utils.
- [x] Document public CLI commands and flags from `commands/*.ts`.
- [x] Document action behavior from `actions/*.ts`.
- [x] Document configuration schema and defaults from `lib/configuration`.
- [x] Document process execution behavior from `lib/runners`.
- [x] Document package manager behavior from `lib/package-managers`.
- [x] Document schematics collection loading and execution model.
- [x] Document compiler flow for TypeScript, SWC, webpack, watch mode, and assets.

## Naming rules

- [x] Rust crate/folder name is `cli`; the surrounding organization/repository carries the `nestrs` name.
- [x] Folder names should match upstream names as closely as possible, converting casing only when Rust/module conventions require it.
- [x] File names should match upstream names as closely as possible, converting to Rust-friendly `snake_case` when needed.
- [x] Function and method names should preserve upstream words and order, converting TypeScript `camelCase` to Rust `snake_case`.
- [x] Add upstream source path docs when a Rust name cannot obviously map back to the TypeScript source.
- [x] Mirror upstream CLI source folders in Rust: `actions`, `commands`, `bin`, and `lib/{compiler,configuration,package_managers,questions,readers,runners,schematics,ui,utils}`.
- [x] Re-audit upstream `../nest-cli` and add 1-1 Rust module files for actions, commands, configuration, compiler subareas, package managers, questions, readers, runners, schematics, UI, and utils.
- [x] Move schematic CLI binary discovery from `actions/add_action.rs` into `lib/runners/schematic_runner.rs` while preserving the old action re-export for compatibility.
- [x] Move filesystem reader API out of `lib/configuration` into `lib/readers` to match upstream ownership.
- [x] Replace 1-1 mirror placeholders with real Rust implementations or typed wrappers for upstream command, action, compiler, package manager, runner, schematics, configuration, reader, question, UI, and utility files.

## Rust architecture

- [x] Define error types and result aliases.
- [x] Define command input and option models.
- [x] Define initial configuration structs and default merge behavior.
- [x] Define configuration structs with serde-compatible parsing.
- [x] Define runner traits and concrete npm/yarn/pnpm/git runners.
- [x] Define package manager detection and command generation APIs.
- [x] Define schematic collection abstraction.
- [x] Define compiler abstraction and build pipeline contracts.
- [x] Define terminal UI output helpers.

## Feature conversion

- [x] Port `nest new`.
- [x] Port `nest generate`.
- [x] Port `nest build`.
- [x] Port `nest build` action planning into Rust compiler build plan data.
- [x] Port `nest start`.
- [x] Port `nest start` action planning into Rust build and process restart plan data.
- [x] Port `nest add`.
- [x] Port `nest info`.
- [x] Port configuration loading.
- [x] Port package manager selection.
- [x] Port runner execution.
- [x] Port schematics discovery.
- [x] Port asset copying and output cleanup helpers.
- [x] Port asset copying, output cleanup, and unlink cleanup as build action plan data.
- [x] Model SWC compiler options, type-checker selection, output, and watch behavior as plan data.
- [ ] Port remaining SWC/compiler-related behavior where practical.
- [x] Port watch/manual restart behavior.
- [x] Port watch, manual restart, preserveWatchOutput, and start process restart behavior as plan data.
- [x] Add executable `cli` entrypoint for parsed commands.
- [x] Wire `cli new` to the `schematics` package and write generated project files.
- [x] Wire `cli generate` to the `schematics` package and write generated source/spec files.
- [x] Implement `nest add` schematic dispatch after package installation through the local Angular schematics CLI runtime.
- [x] Turn `nest build` from build-plan output into executable Rust `cargo build` behavior.
- [x] Port Rust-native `nest-add` execution for `@nestjs/config`, `@nestjs/cqrs`, and `@nestjs/microservices` without requiring Node schematics runtime.
- [x] Port dependency-only native `nest-add` handling for Nest runtime packages already covered by the `nest` crate, including common/core/testing/websockets/platform packages, without fake module scaffolds.
- [x] Generate Rust-native local facade modules for Nest add packages that do not have dedicated Rust runtime crates yet, such as Swagger, GraphQL, Schedule, Terminus, Passport, and JWT.
- [x] Make native `nest-add` mutate project files: module file, `AppModule::imports()`, and `Cargo.toml` dependency entries.
- [x] Make `nest start` execute generated Rust apps with `cargo run`.
- [x] Make `nest build --watch` run a real polling rebuild loop for source/assets.
- [x] Make `nest start --watch` rebuild and restart the Rust process after successful source or asset changes.
- [ ] Port native `nest-add` package-specific options and richer runtime configuration.

## Compatibility and tests

- [x] Convert upstream unit tests into Rust tests where behavior is local.
- [x] Add integration tests for command parsing.
- [x] Add fixture-based tests for configuration loading.
- [x] Add fixture-based tests for schematics collection lookup.
- [x] Add process-runner tests with mocked commands.
- [x] Add representative behavior comparison matrix for upstream CLI vs Rust plans.
- [x] Add pure representative behavior assertions for current Rust plan outputs.
- [x] Add compatibility snapshots for generated command strings and warnings.
- [x] Verify full workspace with `cargo test --workspace --quiet` on Windows MSVC toolchain.
- [x] Verify `cargo build -p cli` on Windows MSVC toolchain.
- [x] Smoke test the built `cli.exe` with `new`, `generate service`, `build`, `start`, and native `add @nestjs/config`.
- [x] Compare behavior against upstream CLI for representative projects.
  - [ ] Execute the documented comparison matrix against upstream `@nestjs/cli` fixtures and record differences.

## Release readiness

- [x] Add README usage for Rust crate and CLI.
- [x] Add license attribution notes for upstream Nest CLI.
- [x] Add contribution notes for the conversion workflow.
- [x] Decide crate publication name and binary name.
- [x] Prepare first milestone release plan.
- [x] Finalize publish metadata for every crate.
- [x] Package-verify registry-independent crates: `nest`, default-feature `nestrs-config`, and `schematics`.
- [x] Add local patched packaged-artifact checks for dependent crates through root `scripts/Release-Check.ps1`.
- [x] Document registry publish blockers for `nestrs-config --all-features`, `cqrs`, and `cli`.
- [ ] Package-verify `nestrs-config --all-features` after the workspace `nest` crate is published or otherwise available from the configured registry.
- [ ] Package-verify `cqrs` after the workspace `nest` crate is published or otherwise available from the configured registry.
- [ ] Package-verify `cli` after `schematics` is published or otherwise available from the configured registry.
