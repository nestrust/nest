# Publish Guide

This crate is prepared for release as the `config/` member of the repository
Cargo workspace. Run release checks from the repository root with `-p nestrs-config`.

This guide is intentionally conservative. It documents the release path,
blockers, and the local verification state from 2026-05-25.

## Preflight

Run from the repository root first:

```powershell
git status --short
```

Before publishing, confirm that only intended release changes are present and
that parallel worker changes are not reverted or overwritten.

Then run all release checks from the repository root:

```powershell
cargo fmt -p nestrs-config --check
cargo clippy -p nestrs-config --all-targets --all-features -- -D warnings
cargo test -p nestrs-config --all-features
$env:RUSTDOCFLAGS='-D warnings'; cargo doc -p nestrs-config --all-features --no-deps
cargo package -p nestrs-config --list
cargo publish -p nestrs-config --dry-run
```

Record the toolchain, operating system, and result of each command in the
release notes or PR summary.

Local status on 2026-05-25:

- `cargo fmt -p nestrs-config --check` passed.
- `cargo clippy -p nestrs-config --all-targets --all-features -- -D warnings` passed.
- `cargo test -p nestrs-config --all-features` passed.
- `$env:RUSTDOCFLAGS='-D warnings'; cargo doc -p nestrs-config --all-features --no-deps` passed.
- `cargo publish -p nestrs-config --dry-run --allow-dirty` passed package verification
  because the crate is not committed yet.
- The publishable package name is `nestrs-config`; the folder and Rust
  lib/import crate remain `config`.
- The optional `nest-bridge` feature compiles locally with the sibling `nest`
  crate and is disabled by default for package verification.

## Package Contents

Review `cargo package --list` before every publish. The package should contain
only:

- `Cargo.toml`
- `Cargo.lock`, unless a later policy intentionally excludes it
- `src/**`
- `tests/**`
- `README.md`
- `MIGRATION.md`
- `PORT_MAP.md`
- `RELEASE.md`
- `ATTRIBUTION.md`
- `PUBLISH.md`

Block the release if the package includes build output, local logs, upstream
vendored sources, credentials, worker scratch files, generated archives, or files
outside the `config/` crate boundary.

## Publish Blockers

Do not run `cargo publish` until:

- The exact package contents have a passing `cargo publish --dry-run`.
- Formatting, clippy, tests, and docs verification pass on the release toolchain
  or in CI.
- `README.md`, `PORT_MAP.md`, `MIGRATION.md`, `RELEASE.md`, and
  `ATTRIBUTION.md` all describe the same upstream baseline and compatibility
  scope.
- The release notes avoid claiming full NestJS runtime parity or full
  `@nestjs/config` parity.
- Any local environment failures are clearly separated from crate failures.
- The `nest-bridge` feature release policy is resolved if publishing with
  all-features; it depends on a compatible `nest` package on the same registry.

Only publish after those checks pass for the artifact being released.
