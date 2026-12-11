# CI commands

The minimum CI gate for `cli` should run:

```powershell
cargo fmt --manifest-path .\cli\Cargo.toml -- --check
cargo clippy --manifest-path .\cli\Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path .\cli\Cargo.toml
```

Until the Windows host has MSVC `link.exe`, local verification can only reliably run:

```powershell
cargo fmt --manifest-path .\cli\Cargo.toml
cargo fmt --manifest-path .\cli\Cargo.toml -- --check
```

`cargo check --manifest-path .\cli\Cargo.toml --tests` is still the intended type-check command, but it currently stops while compiling dependency build scripts if the linker is missing.

## Suggested GitHub Actions job

```yaml
name: cli

on:
  push:
    paths:
      - "cli/**"
  pull_request:
    paths:
      - "cli/**"

jobs:
  rust:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: clippy, rustfmt
      - run: cargo fmt --manifest-path ./cli/Cargo.toml -- --check
      - run: cargo clippy --manifest-path ./cli/Cargo.toml --all-targets -- -D warnings
      - run: cargo test --manifest-path ./cli/Cargo.toml
```
