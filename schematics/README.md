# schematics

Rust port of `@nestjs/schematics`.

The upstream project is cloned at `../schematics-upstream` for reference. This crate keeps the
schematic names and option surface, but the embedded templates under `assets/` are Rust-native
`.rs`/`Cargo.toml` templates.

## Current usage

```powershell
cargo run -- generate controller cats --path src --language rs
```

The initial generator supports collection lookup, aliases, name/path normalization, template file
copying, `<%= ... %>` replacements, basic `<% if ... %>` blocks, and `--no-spec` filtering.

## Verification

Smoke coverage lives in `tests/generation_smoke.rs`. It calls `generate` directly against a unique
folder under `std::env::temp_dir()` and verifies golden paths/content for:

- controller generation in Rust mode
- service generation with `--no-spec`
- controller alias `co`
- flat module generation under `--path`

Compat coverage lives in `tests/compat_generation.rs` and `tests/factory_golden.rs`. These tests
exercise the Rust templates directly without Node/npm and cover `--path`, `--flat`, and `--no-spec`
cases.

Run formatting and test compilation with:

```powershell
cargo fmt --manifest-path schematics\Cargo.toml
cargo check --manifest-path schematics\Cargo.toml --tests
```

When a full linker toolchain is installed, the smoke tests can be executed with:

```powershell
cargo test --manifest-path schematics\Cargo.toml
```

On Windows machines without the MSVC linker, `cargo test` may fail during linking even when the
crate and integration tests compile. Use `cargo check --manifest-path schematics\Cargo.toml --tests`
as the portable verification step in that environment.

See `TASKS.md` for the remaining port checklist.
