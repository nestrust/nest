# Cargo releases

The root workspace publishes ecosystem crates and CRUD adapters. The workspace
at `nest-rust-core/` publishes Core, Common, Macros, the native adapters and the
CLI. Keep the `nestrs-*` registry names and each package's repository, homepage,
documentation and README fields in its `Cargo.toml`.

## Build and release

Clone the parent repository with `--recurse-submodules` so Cargo can follow the
path dependencies between the two workspaces.

```powershell
./scripts/Release-Check.ps1
```

Use the package's owning manifest when publishing. Before publishing a crate,
list its package files and verify that its dependencies are already available
at the required versions on crates.io.

```powershell
cargo +1.90.0 package --manifest-path nest-rust-core/Cargo.toml -p nestrs-nest-macros --list
cargo +1.90.0 publish --manifest-path nest-rust-core/Cargo.toml --registry crates-io -p nestrs-nest-macros
cargo +1.90.0 publish --manifest-path nest-rust-core/Cargo.toml --registry crates-io -p nestrs-nest
```

Cargo resolves registry dependencies by version when it verifies an unpacked
package. Publish changed dependencies first and confirm that they are indexed
before their dependents. Test a fresh Cargo project against the published
versions before yanking a superseded release.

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
