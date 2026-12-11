# CQRS Parity Review

Review date: 2026-05-25

Compared upstream `nestjs-cqrs/src` and `nestjs-cqrs/test` against Rust crate `cqrs/src` and `cqrs/tests`.

## Completed Parity Areas

- Public export surface is represented in Rust modules and re-exports for aggregate roots, command/query/event buses, event publisher, exceptions, interfaces, operators, scopes, module options, explorer service, storage, unhandled exception bus, and observable-bus-style helpers.
- Command bus parity covers explicit handler binding, command execution, publisher history, missing handler errors, invalid handler/type mismatch errors, and typed command result markers.
- Query bus parity covers explicit handler binding, query execution, publisher history, missing handler errors, invalid handler/type mismatch errors, and typed query result markers.
- Event bus parity covers handler binding, multi-handler dispatch, no-handler publish behavior, `publish_all`, synchronous handler completion, event handler error forwarding, and `rethrow_unhandled` behavior.
- Saga parity covers explicit event-to-command mapping, boxed saga registration, ignored empty saga output, multiple sagas for one event, command dispatch through `CommandBus`, captured dispatch errors, and `rethrow_unhandled` for saga-triggered command dispatch failures.
- Aggregate root parity covers staging events, commit, auto-commit, load-from-history behavior, merge-context support through `AsyncContext`, and event publisher usage.
- `ofType` operator behavior is represented with Rust type checks over concrete event values/references.
- Representative upstream fixture flows are covered for heroes, noop handler isolation, synchronous event handlers, generic command/query result typing, request-context attachment APIs, and unhandled event-handler exceptions.
- `CqrsModule::for_root`, value/factory async options, explorer-driven bootstrap, and explicit provider registration are present as Rust-friendly equivalents of the Nest module bootstrap path.

## Deliberate Rust Deviations

- Decorators and `reflect-metadata` are replaced with explicit metadata descriptors and typed registration APIs. Rust does not attempt to emulate runtime TypeScript decorators.
- Runtime message IDs use `TypeId` and Rust type names instead of random UUID metadata attached to constructors.
- The Rust buses are synchronous APIs returning `Result` instead of Promise/Observable APIs. RxJS stream behavior is approximated with direct dispatch and in-memory publish history.
- Handler discovery is explicit through `ExplorerService` registration. There is no implicit Nest container scan in this crate.
- `CqrsModuleAsyncOptions.use_class` and `use_existing` intentionally return an error because they require an external dependency injection container.
- `AsyncContext` attaches to concrete message identities through a small in-crate registry. This covers CQRS-local attach/lookup/merge semantics but is not a Nest request provider registry.
- Saga support is separated into `SagaBus` instead of being fully embedded in `EventBus` subscriptions. This keeps the current Rust implementation explicit until a stream/runtime decision exists.
- Error payloads are Rust enums and typed cause structs, not arbitrary JavaScript `Error` objects or original event/command instances.

## Future Nest Crate Blockers

- `nest::common` now owns shared Nest common compatibility APIs used by CQRS, including lifecycle hooks, type tokens, injectable metadata, and warning logger surfaces.
- `nest::core` now owns provider/module/request-context boundary types used by CQRS. Full dependency-tree static checks, scoped handler construction, and container scanning remain runtime work.
- `nest::testing` now owns testing-module boundary types. True module-compiled CQRS e2e parity still depends on richer runtime behavior in `nest::core`/`nest::testing`.
- Nest reflection/provider metadata should continue moving toward `nest` ownership. CQRS-local metadata structs remain CQRS-specific descriptors.
- A future async/runtime decision is needed before exact RxJS saga and async handler timing semantics can be claimed.

## Remaining Test Gaps

- Full upstream e2e parity is not complete. The current tests cover representative public API behavior, not the Nest module compiler path.
- Request-scoped command/query/event/saga fixtures are only covered at the `AsyncContext` API level. Rust does not yet resolve scoped handler instances through a DI container.
- Upstream saga error parity is represented through explicit fallible saga APIs, including saga function errors, command-dispatch failures, captured unhandled exceptions, and `rethrow_unhandled`.
- Command handler failures are represented by `CommandBus` returning `CqrsError` for missing handlers, type/result mismatches, and explicit fallible command handlers. Rust panics are intentionally not caught as JavaScript-style arbitrary exceptions.
- Async event-handler behavior from `AsyncHandlersAppModule` is intentionally not implemented. Current Rust coverage is for synchronous event-handler completion.
- `test/src/errors/**` is represented by focused Rust fixtures and flows for command/query errors, event handler forwarding, and saga forwarding. The full Nest module fixture graph remains out of scope until richer `nest::testing` and `nest::core` runtime behavior exists.
- Scoped fixtures under `test/src/scoped/**` are not fully ported. The current Rust tests cover context attach/lookup/merge plus representative typed flow behavior.
- Scoped no-context command/query result paths are covered through the public bus APIs; automatic context creation and request-scoped provider resolution remain `nest::core` runtime work.
- Heroes fixture coverage includes command-handler-style aggregate commits and nested aggregate commit from an event handler back into the same `EventBus` through the Rust `EventPublisher` API.
- Crate-root exports include CQRS interface traits, decorator helper functions, `ASYNC_CONTEXT_ATTRIBUTE`, and context-aware event publishing helpers where they are expressible without Nest DI/runtime.
- Context-aware command/query execution, saga command propagation, and `EventPublisher` aggregate commits are covered by explicit Rust APIs. Automatic creation of request contexts and scoped provider construction still belong to future `nest::core` runtime work.
- `CqrsModule` exposes metadata-only provider/export wiring for `nest::core::ModuleMetadata`; this does not yet imply runtime DI resolution.
- Full `cqrs` integration/example test execution now passes in this environment. Use `cargo test -p cqrs --tests --examples` plus `cargo check -p nest --tests` as the current verification baseline.

## Dependency Decisions

- `cqrs` depends on the workspace `nest` crate with `nest = { workspace = true }`.
- No external Rust dependencies beyond workspace crates are currently required by `cqrs`.
- `reflect-metadata` replacement: keep explicit descriptors and typed registration for now; revisit procedural macros after the `nest` reflection/module APIs mature.
- `rxjs` replacement: keep std/direct synchronous dispatch for current behavior; revisit `futures`, `tokio-stream`, or another async stream crate only when exact async saga/handler parity is in scope.
- `crypto.randomUUID` replacement: do not add `uuid` yet. Current command/query/event identity uses Rust type identity; add `uuid` only if stable random metadata IDs become required.
- Nest compatibility APIs used by CQRS are re-exported from `nest::{common,core,testing}`. See [`DEPENDENCIES.md`](DEPENDENCIES.md#currently-re-exported-apis) for the current public re-export surface. CQRS-specific adapters should stay limited to CQRS behavior.

## Parity Status

The upstream public API has been reviewed against the Rust crate, and this document records the current truthful status. Source-file parity is broad, but full test parity is not complete.
