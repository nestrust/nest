# Contributing to `cli`

## Workflow

1. Read `AGENTS.md` before changing code.
2. Check `TASKS.md` and pick a narrowly scoped unchecked item.
3. Keep Rust file, module, type, and function names traceable to upstream `../nest-cli`.
4. Treat Nest-owned dependencies such as `@nestjs/schematics` as separate packages. Keep `cli` on typed placeholder contracts and avoid binding directly to sibling implementation crates unless a task explicitly asks for an integration adapter.
5. Add or update tests for deterministic behavior.
6. Update `TASKS.md` only when the item is actually complete.

## Verification

Run format and type checks from the repository root:

```powershell
cargo fmt --manifest-path .\cli\Cargo.toml
cargo fmt --manifest-path .\cli\Cargo.toml -- --check
cargo check --manifest-path .\cli\Cargo.toml --tests
```

Run tests when the host has a working linker:

```powershell
cargo test --manifest-path .\cli\Cargo.toml
```

On Windows MSVC targets, `cargo check` and `cargo test` need `link.exe` from Visual Studio Build Tools with the C++ workload.

## Compatibility

Prefer upstream-compatible behavior over new semantics. When the Rust port intentionally differs from TypeScript behavior, document the reason in code comments or `docs/`.
