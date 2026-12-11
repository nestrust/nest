# Dependency Port Plan

This crate ports `@nestjs/cqrs`, but it should not become the owner of the whole Nest runtime.

## Workspace Nest Dependency

These TypeScript packages are owned by the workspace `nest` crate. `cqrs/Cargo.toml` depends on `nest = { workspace = true }`, and `cqrs/src/lib.rs` re-exports the selected `nest::{common,core,testing}` APIs it needs.

| TypeScript package | Rust owner | CQRS usage |
| --- | --- | --- |
| `@nestjs/common` | `nest::common` | warning logging, injectable metadata, type tokens, lifecycle hooks |
| `@nestjs/core` | `nest::core` | provider wrappers, module refs, request context registration, and module container introspection; `CqrsModule`, `ExplorerService`, explicit provider registration remain CQRS-owned adapters |
| `@nestjs/testing` | `nest::testing` | testing-module metadata/testing boundary |

## CQRS Nest Migration Notes

- `cqrs/Cargo.toml` uses `nest = { workspace = true }`.
- The old local adapter modules `src/nest_common.rs`, `src/nest_core.rs`, and `src/nest_testing.rs` were removed.
- `cqrs/src/lib.rs` re-exports selected APIs from `nest::{common,core,testing}` to preserve the CQRS public surface while keeping ownership in `nest`.

## Currently Re-exported APIs

| Rust module owner | Re-exported through `cqrs` |
| --- | --- |
| `nest::common` | `Injectable`, `InjectableMetadata`, `InjectableScope`, `NoopWarningLogger`, lifecycle hooks, `TypeName`, `TypeToken`, `WarningLogger` |
| `nest::core` | `NestContextId`, in-memory module/request context registries, module refs/container/introspection types, provider descriptors/tokens/wrappers/scopes |
| `nest::testing` | `NestTestingModule`, `NestTestingModuleBuilderPlaceholder`, `NestTestingModulePlaceholder` |

CQRS users should import these compatibility types from `cqrs` when following CQRS examples or tests. Depend on `nest` directly only for Nest runtime, container, or testing behavior that is outside CQRS.

## External Dependency Replacements

| TypeScript dependency | Rust strategy |
| --- | --- |
| `reflect-metadata` | keep explicit descriptors now; consider proc macros once richer `nest` module/provider runtime support exists |
| `rxjs` | std channels for current behavior; consider `futures`/`tokio-stream` if async stream parity is required |
| `crypto.randomUUID` | do not add `uuid` now; current identity uses `TypeId`/`type_name`, and `uuid` is reserved for future stable metadata IDs |

See [`IDENTITY.md`](IDENTITY.md) for the command/query/event identity decision.

## Rules For Future Work

- Prefer the workspace `nest` crate for container, module, reflection, scope, and testing behavior.
- Prefer reputable Rust crates for non-Nest dependencies when they closely match the upstream behavior.
- Implement locally only the behavior used by `@nestjs/cqrs`.
- Keep CQRS-local adapters small and clearly scoped to CQRS behavior.
