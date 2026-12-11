# Command, Query, And Event Identity

This crate currently identifies commands, queries, and events with Rust type identity:

- `CommandBus` stores command handlers in `HashMap<TypeId, ...>` and records published command `TypeId`s.
- `QueryBus` stores query handlers in `HashMap<TypeId, ...>` and records published query `TypeId`s.
- `EventBus` stores event handlers in `HashMap<TypeId, Vec<...>>`, records published event `TypeId`s, and carries `type_name::<E>()` for diagnostics.
- `DefaultEventIdProvider` supports explicit string event IDs registered by type, but it does not generate IDs automatically.

## Upstream Behavior

`@nestjs/cqrs` uses decorators plus `reflect-metadata` to attach metadata to message constructors. When a command, query, or event constructor has no existing metadata, the handler decorators define metadata with a new `crypto.randomUUID()` value:

- `@CommandHandler(...)` writes `COMMAND_METADATA` with `{ id: randomUUID() }`.
- `@QueryHandler(...)` writes `QUERY_METADATA` with `{ id: randomUUID() }`.
- `@EventsHandler(...)` writes `EVENT_METADATA` with `{ id: randomUUID() }` for each event type.

Those IDs are decorator metadata attached to JavaScript constructors. They let the Nest runtime discover handlers and relate providers to message types without relying on constructor names.

## When `TypeId` Is Sufficient

`TypeId` is sufficient for the current Rust port because identity is only needed inside one compiled Rust process:

- Handler lookup happens through explicit generic registration such as `bind::<MyCommand, ...>(...)`.
- Dispatch uses the concrete Rust type at compile time.
- Tests and diagnostics can compare `TypeId` or show `type_name`.
- No public API currently serializes command/query/event IDs.
- No cross-process, plugin, dynamic loading, or persisted metadata registry currently needs a stable identifier.

For that scope, `TypeId` is simpler and more idiomatic than generating UUIDs. It also avoids pretending that Rust has the same runtime decorator metadata model as TypeScript.

## When `uuid` Would Be Required

Add the `uuid` crate only if the port grows a real need for stable, data-level metadata IDs rather than process-local type identity. Examples:

- The workspace `nest` reflection/provider boundary needs decorator-like metadata records with generated IDs.
- Command/query/event IDs must be serialized, persisted, logged as stable public identifiers, or compared across process boundaries.
- Dynamic provider discovery needs an ID that is independent of Rust `TypeId` and independent of compiler/build boundaries.
- Upstream parity requires exposing the random metadata `id` value through a public Rust API.
- Event ID provider behavior must match upstream's automatic random ID fallback instead of explicit string registration.

If that happens, prefer `uuid` with v4 generation and keep it at the metadata boundary. Bus internals can still use `TypeId` for efficient in-process dispatch unless the new API specifically requires otherwise.

## Current Decision

Do not add `uuid` now.

The current crate uses `TypeId` plus `type_name` for in-process command/query/event identity and diagnostics. Upstream `randomUUID` exists to support JavaScript decorator metadata and Nest provider discovery; those responsibilities belong at the workspace `nest` reflection/core boundary if they are added, not in CQRS bus internals.
