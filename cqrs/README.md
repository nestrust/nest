# cqrs

Rust port of [`@nestjs/cqrs`](../nestjs-cqrs), keeping the same CQRS concepts while using Rust-style explicit registration instead of Nest decorators and dependency injection.

## Current Scope

- Command, query, and event buses
- In-memory pub/sub helpers
- Aggregate root event staging and commit
- Event publisher wrapper
- Async context attachment and lookup helpers
- Metadata descriptor APIs replacing TypeScript decorators
- Public Nest compatibility re-exports from `nest::{common,core,testing}`
- Integration tests that cover the currently available API

## Basic Usage

```rust
use cqrs::{CommandBus, CommandHandler};

struct KillDragonCommand {
    hero_id: String,
}

struct KillDragonHandler;

impl CommandHandler<KillDragonCommand, String> for KillDragonHandler {
    fn execute(&self, command: &KillDragonCommand) -> String {
        format!("{} killed the dragon", command.hero_id)
    }
}

let mut command_bus = CommandBus::new();
command_bus.bind::<KillDragonCommand, String, _>(KillDragonHandler);

let result = command_bus
    .execute::<KillDragonCommand, String>(KillDragonCommand {
        hero_id: "hero-1".to_string(),
    })
    .unwrap();

assert_eq!(result, "hero-1 killed the dragon");
```

See [`examples/basic_flow.rs`](examples/basic_flow.rs) for a fuller command/query/event/aggregate flow.
For Nest compatibility re-export usage, see [`tests/nest_testing_integration.rs`](tests/nest_testing_integration.rs).

## Nest Compatibility Imports

CQRS-facing Nest compatibility types can be imported through `cqrs` directly:

```rust
use cqrs::{
    Injectable, NestModuleMetadata, NestProviderDescriptor, NestProviderScope, NestProviderToken,
    NestTestingModuleBuilderPlaceholder,
};
```

Depend on `nest` directly only when building Nest runtime, container, or testing behavior outside CQRS.

## Naming

The upstream TypeScript project uses kebab-case files. Rust modules use `snake_case`, so files such as `command-bus.ts` are ported as `command_bus.rs` while keeping public type names close to upstream.

## Dependency Policy

`@nestjs/common`, `@nestjs/core`, and `@nestjs/testing` concepts are owned by the workspace `nest` crate. `cqrs` depends on `nest = { workspace = true }` and re-exports the Nest compatibility APIs it needs from `nest::{common,core,testing}` instead of implementing those Nest runtime surfaces locally.

For upstream dependencies that are not planned as internal Nest crates:

- Prefer established Rust crates when they match the TypeScript dependency's role.
- If no reputable crate fits, implement the required behavior locally inside `cqrs`.
- Keep the replacement narrow: port the behavior used by `@nestjs/cqrs`, not unrelated runtime surface.

Current dependency mapping:

| TypeScript package | Rust direction |
| --- | --- |
| `@nestjs/common` | selected compatibility APIs re-exported from `nest::common` |
| `@nestjs/core` | selected compatibility APIs re-exported from `nest::core`; CQRS keeps explicit registration adapters |
| `@nestjs/testing` | selected compatibility APIs re-exported from `nest::testing` |
| `reflect-metadata` | explicit Rust metadata descriptors or a procedural macro later |
| `rxjs` | Rust streams/channels; use a reputable async/stream crate if full stream parity is needed |
| `crypto.randomUUID` | use `uuid` crate if stable IDs are required beyond `TypeId`/type names |

See [`DEPENDENCIES.md`](DEPENDENCIES.md) for the working dependency port plan and [`IDENTITY.md`](IDENTITY.md) for the current TypeId/type-name identity decision.

## Parity Notes

Nest-specific runtime behavior such as decorators, reflection metadata, automatic provider discovery, request-scoped resolution, and RxJS sagas is represented by explicit Rust APIs. The remaining gaps are tracked in [`TASKS.md`](TASKS.md).
