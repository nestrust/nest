# Release Policy

The crates.io release follows the dependency graph across the root workspace and `nest-rust-core/`.

## NestJS 12.6.3 Release

Publish the Core, Common, and Macros packages from `nest-rust-core/`.

```powershell
cargo +1.90.0 publish --registry crates-io -p nestrs-nest-macros@0.2.0 -p nestrs-common@0.1.0 -p nestrs-nest@0.2.0
```

Use Cargo's package selectors with versions when both workspaces contain a crate of the same name. The 0.2 releases of `nestrs-nest`, `nestrs-config`, `nestrs-jwt`, `nestrs-passport`, `nestrs-sea`, and `nestrs-swagger` expose the v12.6.3 implementation. Adapters that reuse the earlier implementation resolve its 0.1 releases. Publish the 0.1 dependency from the root workspace before publishing a dependent adapter from `nest-rust-core/`.

The MCP and AI packages use `nestrs-nest-mcp` and `nestrs-nest-ai` on crates.io. After the Core release appears in the index, publish them with `cargo +1.90.0 publish --registry crates-io -p nestrs-nest-mcp -p nestrs-nest-ai`.

## Earlier Release Checklist

## Crate Layout

Current packages:

| Package | Directory | Notes |
| --- | --- | --- |
| `nest` | `nest/` | Framework crate. |
| `nestrs-config` | `config/` | Published crate name differs from the directory; library target is `config`. |
| `cqrs` | `cqrs/` | Depends on `nest`. |
| `schematics` | `schematics/` | Generator crate used by `cli`. |
| `cli` | `cli/` | CLI crate and binary wrapper; depends on `schematics`. |

The root `Cargo.toml` owns the workspace package version, edition, license, and workspace dependencies. Keep dependency entries as `path + version` in `[workspace.dependencies]` so local development uses workspace crates while package metadata contains registry-compatible version requirements.

## Versioning

- Use `0.x` while public API and NestJS parity are actively changing.
- Keep compatibility docs pinned to the upstream baseline commit.
- When a feature reaches parity with a NestJS package area, record it in `docs/COMPATIBILITY.md`.
- Stabilize `1.0` only after DI, modules, HTTP routing, lifecycle, testing, and at least one adapter have integration tests.
- Choose a version for each crate that reflects its API changes and available registry versions.

## License And Attribution

- Preserve attribution to NestJS and its license in release materials.
- Document which upstream commit each release targets.
- Avoid copying TypeScript implementation wholesale; port behavior and public contracts into idiomatic Rust.

## Publish Order

Publish in this order:

1. `nest`
2. `nestrs-config`
3. `cqrs`
4. `schematics`
5. `cli`

`cqrs`, `nestrs-config --all-features`, and `cli` must be verified only after their internal dependencies exist on the configured registry at the exact workspace version. When Cargo packages a crate, the local `path` dependency is rewritten to a registry dependency with the workspace version. The package verifier then builds the unpacked package as if it were downloaded from the registry.

Current practical blockers found on 2026-05-25:

- `cargo package -p cqrs --offline --allow-dirty` resolves `nest v0.1.0` from the registry/cache and fails because that crate does not expose the workspace API (`nest::core`, `nest::common`, or `nest::testing`). Publish or rename the workspace `nest` crate before verifying/publishing `cqrs`.
- `cargo package -p nestrs-config --all-features --offline --allow-dirty` has the same `nest::core` failure when the optional `nest-bridge` feature is enabled. Default-feature packaging passes, but the feature-complete package gate depends on the correct `nest` crate being available.
- `cargo package -p cli --offline --allow-dirty` cannot resolve `schematics`, so `schematics` must be published or renamed before verifying/publishing `cli`.

These are registry/package-resolution blockers, not local workspace build blockers. The local workspace can still validate dependent artifacts with temporary `[patch.crates-io]` entries through `scripts/Release-Check.ps1`.

## Local Release Check

Run the root release check before publishing:

```powershell
.\scripts\Release-Check.ps1
```

The script runs:

```powershell
cargo metadata --no-deps --format-version 1
cargo test --workspace --quiet
cargo package -p nest
cargo package -p nestrs-config
cargo package -p schematics
cargo package -p nestrs-config --no-verify --offline --config "patch.crates-io.nest.path='nest'"
cargo package -p cqrs --no-verify --offline --config "patch.crates-io.nest.path='nest'"
cargo package -p cli --no-verify --offline --config "patch.crates-io.schematics.path='schematics'"
```

It also unpacks generated dependent package artifacts, adds an empty `[workspace]` table so the unpacked package is checked outside the root workspace, sets a short per-package `CARGO_TARGET_DIR`, patches only those temporary unpacked manifests to use local workspace dependencies, and runs:

```powershell
cargo check --manifest-path .\target\release-check\nestrs-config\nestrs-config-<version>\Cargo.toml --all-targets --all-features --offline
cargo check --manifest-path .\target\release-check\cqrs\cqrs-<version>\Cargo.toml --all-targets --offline
cargo check --manifest-path .\target\release-check\cli\cli-<version>\Cargo.toml --all-targets --offline
```

This validates dependent package artifacts as far as possible without publishing or faking a registry. It is not a substitute for the real registry-backed checks below, because the real verifier must resolve internal dependencies from the configured registry:

```powershell
cargo package -p nestrs-config --all-features
cargo package -p cqrs
cargo package -p cli
```

Use `.\scripts\Release-Check.ps1 -NoAllowDirty` for a stricter clean-tree check. The default allows a dirty tree because this repository is often worked on by multiple workers in parallel; real publishing should be done from an intentional commit.

## Publish Commands

After the release check is green and the repository state is intentional:

```powershell
cargo publish -p nest
cargo publish -p nestrs-config
cargo publish -p cqrs
cargo publish -p schematics
cargo publish -p cli
```

Wait for each crate to appear on the configured registry before publishing any crate that depends on it. In particular, wait for the workspace `nest` crate before verifying `nestrs-config --all-features` or `cqrs`, and wait for `schematics` before running `cargo package -p cli` or `cargo publish -p cli`.

Name availability is a separate gate from package verification. This workspace currently uses short package names (`nest`, `cqrs`, `schematics`, `cli`) by design, but the default crates.io registry may already contain some of them. Before publishing to crates.io, check ownership with:

```powershell
cargo owner -l nest
cargo owner -l cqrs
cargo owner -l schematics
cargo owner -l cli
cargo owner -l nestrs-config
```

If a name is already owned by another project on the target registry, choose the final organization-prefixed crate name before publishing dependents.

On Windows, `cargo test` requires the MSVC linker. CI should run the same checks on Linux.

