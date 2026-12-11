# CQRS Rust Port Checklist

Source repository: `../nestjs-cqrs`

Rust crate: `cqrs`

Naming note: TypeScript files use kebab-case, but Rust modules cannot contain `-`, so ported Rust files use `snake_case` while preserving public type and function names as closely as Rust conventions allow.

Dependency policy: `@nestjs/common`, `@nestjs/core`, and `@nestjs/testing` map to the workspace `nest` crate. `cqrs` depends on `nest = { workspace = true }` and re-exports selected compatibility APIs from `nest::{common,core,testing}`. For other dependencies, prefer reputable Rust crates; if none fits, implement the exact behavior used by the TypeScript library.

## Dependency Map

- [x] Isolate the initial `@nestjs/common` compatibility surface before moving it to `nest::common`
- [x] Replace the local `nest_common` compatibility boundary with workspace crate `nest::common`
- [x] Move the CQRS-used `@nestjs/core` module/provider boundary traits/types to `nest::core`
- [x] Move the CQRS-used test harness boundary traits/types to `nest::testing`
- [x] Decide final `reflect-metadata` replacement for now: explicit metadata descriptors; revisit procedural macros after the `nest` reflection/module APIs mature
- [x] Decide final `rxjs` replacement for now: std channels; revisit async stream crate if saga parity needs it
- [x] Decide `uuid` replacement for now: do not add `uuid`; use `TypeId`/`type_name` for current in-process identity and revisit only for stable metadata IDs

## Milestones

- [x] Clone `nestjs/cqrs` into `../nestjs-cqrs`
- [x] Create Rust library crate named `cqrs`
- [x] Add first compilable CQRS core: command bus, query bus, event bus, aggregate root, async context, errors
- [x] Port metadata/decorator behavior to Rust registration APIs or macros
- [x] Port RxJS observable behavior to Rust streams/channels
- [x] Port Nest provider discovery concepts into Rust-friendly explicit registration
- [ ] Port all tests from `test/` into Rust integration tests
  - [x] Port `test/e2e/*.spec.ts` assertions that are expressible through the current public Rust CQRS API
  - [x] Port representative fixtures and flows from `test/src/heroes/**`, `test/src/scoped/**`, `test/src/errors/**`, `test/src/noop/**`, and `test/src/sync-event-handlers/**`
  - [ ] Blocked until future `nest::core`/runtime support: Nest DI module wiring, request-scoped provider construction and `REQUEST` injection, automatic context creation on bus calls, and async publisher/non-awaited handler timing
- [x] Add documentation examples equivalent to `README.md`
- [x] Run parity review against upstream public API

## Active Subtasks

- [x] Implement real `AsyncContext` attachment/lookup semantics
- [x] Add request-scope parity tests that exercise attached context behavior
- [x] Add saga registration/execution API with command dispatch parity
- [x] Add unhandled exception capture/forwarding paths for event handlers
- [x] Add unhandled exception capture/forwarding paths for sagas
- [x] Add sync event handler parity tests
- [x] Port representative heroes/scoped/errors/noop fixtures into Rust integration tests
- [x] Audit Nest compatibility boundaries and document which APIs are re-exported from the workspace `nest` crate
- [x] Stabilize scoped saga context propagation tests after `AsyncContext` attachment storage moved to thread-local state
- [x] Add fallible command handler API and direct error-return parity coverage
- [x] Add nested aggregate commit coverage from an event handler into the same `EventBus`
- [x] Add request-scope no-context command result coverage through the public `CommandBus` API
- [x] Add `EventPublisher::merge_object_context` coverage for command-handler-style aggregate commits
- [x] Re-export CQRS interface traits and decorator helper functions from the crate root
- [x] Add `ASYNC_CONTEXT_ATTRIBUTE` and context-aware event publish helpers
- [x] Relax `AggregateRootStorage` registration to track aggregate types instead of only event types
- [x] Add metadata-only `CqrsModule` provider/export wiring for the workspace `nest::core` metadata API
- [x] Apply `CqrsModuleOptions::rethrow_unhandled` to the owned `EventBus`
- [x] Add context-aware command/query execution APIs and saga command context propagation
- [x] Add context-aware `EventPublisher` aggregate commit helpers

## Future Nest Boundary Subtasks

- [x] Define the CQRS-used common compatibility API that now lives in `nest::common`
- [x] Define the CQRS-used core compatibility API that now lives in `nest::core`
- [x] Define the CQRS-used testing compatibility API that now lives in `nest::testing`
- [x] Document command/query/event identity strategy and current `uuid` decision in `IDENTITY.md`
- [x] Move `nest_common` compatibility API into workspace crate `nest::common`
- [x] Move `nest_core` compatibility API into workspace crate `nest::core`
- [x] Move `nest_testing` compatibility API into workspace crate `nest::testing`
- [x] Make `cqrs` consume the workspace `nest` crate instead of owning Nest compatibility modules
- [x] Add CQRS integration coverage for public `nest::core`/`nest::testing` re-exports with bus API

## Source File Port Map

- [x] `src/aggregate-root.ts` -> `src/aggregate_root.rs`
- [x] `src/command-bus.ts` -> `src/command_bus.rs`
- [x] `src/constants.ts` -> `src/constants.rs`
- [x] `src/cqrs.module.ts` -> `src/cqrs_module.rs`
- [x] `src/event-bus.ts` -> `src/event_bus.rs`
- [x] `src/event-publisher.ts` -> `src/event_publisher.rs`
- [x] `src/index.ts` -> `src/lib.rs`
- [x] `src/query-bus.ts` -> `src/query_bus.rs`
- [x] `src/event-bus.ts` saga registration/dispatch subset -> `src/saga_bus.rs`
- [x] `src/unhandled-exception-bus.ts` -> `src/unhandled_exception_bus.rs`
- [x] `src/classes/command.ts` -> `src/classes/command.rs`
- [x] `src/classes/constants.ts` -> `src/classes/constants.rs`
- [x] `src/classes/index.ts` -> `src/classes/mod.rs`
- [x] `src/classes/query.ts` -> `src/classes/query.rs`
- [x] `src/decorators/command-handler.decorator.ts` -> metadata API design in `src/decorators/mod.rs`
- [x] `src/decorators/constants.ts` -> `src/decorators/constants.rs`
- [x] `src/decorators/events-handler.decorator.ts` -> metadata API design in `src/decorators/mod.rs`
- [x] `src/decorators/index.ts` -> `src/decorators/mod.rs`
- [x] `src/decorators/publishable.decorator.ts` -> aggregate storage marker design
- [x] `src/decorators/query-handler.decorator.ts` -> metadata API design in `src/decorators/mod.rs`
- [x] `src/decorators/saga.decorator.ts` -> metadata API design in `src/decorators/mod.rs`
- [x] `src/exceptions/command-not-found.exception.ts` -> `src/exceptions.rs`
- [x] `src/exceptions/index.ts` -> `src/exceptions.rs`
- [x] `src/exceptions/invalid-command-handler.exception.ts` -> `src/exceptions.rs`
- [x] `src/exceptions/invalid-events-handler.exception.ts` -> `src/exceptions.rs`
- [x] `src/exceptions/invalid-query-handler.exception.ts` -> `src/exceptions.rs`
- [x] `src/exceptions/invalid-saga.exception.ts` -> `src/exceptions.rs`
- [x] `src/exceptions/query-not-found.exception.ts` -> `src/exceptions.rs`
- [x] `src/exceptions/unsupported-saga-scope.exception.ts` -> `src/exceptions.rs`
- [x] `src/helpers/default-command-pubsub.ts` -> `src/helpers/default_command_pubsub.rs`
- [x] `src/helpers/default-event-id-provider.ts` -> `src/helpers/default_event_id_provider.rs`
- [x] `src/helpers/default-pubsub.ts` -> `src/helpers/default_pubsub.rs`
- [x] `src/helpers/default-query-pubsub.ts` -> `src/helpers/default_query_pubsub.rs`
- [x] `src/helpers/default-unhandled-exception-pubsub.ts` -> `src/helpers/default_unhandled_exception_pubsub.rs`
- [x] `src/interfaces/aggregate-root.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/commands/command-bus.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/commands/command-handler.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/commands/command-metadata.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/commands/command-publisher.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/commands/command.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/cqrs-module-options.interface.ts` -> `src/options.rs`
- [x] `src/interfaces/events/event-bus.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/events/event-handler.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/events/event-id-provider.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/events/event-publisher.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/events/event.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/events/message-source.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/exceptions/unhandled-exception-info.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/exceptions/unhandled-exception-publisher.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/index.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/providers-introspection-result.interface.ts` -> `src/services/explorer_service.rs`
- [x] `src/interfaces/queries/query-bus.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/queries/query-handler.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/queries/query-metadata.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/queries/query-publisher.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/queries/query-result.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/queries/query.interface.ts` -> `src/interfaces.rs`
- [x] `src/interfaces/saga.type.ts` -> `src/interfaces.rs`
- [x] `src/mixins/index.ts` -> `src/mixins/mod.rs`
- [x] `src/mixins/with-aggregate-root.mixin.ts` -> aggregate extension design in `src/aggregate_root.rs`
- [x] `src/operators/index.ts` -> `src/operators/mod.rs`
- [x] `src/operators/of-type.spec.ts` -> Rust tests
- [x] `src/operators/of-type.ts` -> `src/operators/of_type.rs`
- [x] `src/scopes/async.context.ts` -> `src/async_context.rs`
- [x] `src/scopes/index.ts` -> `src/scopes/mod.rs`
- [x] `src/services/explorer.service.ts` -> `src/services/explorer_service.rs`
- [x] `src/storages/aggregate-root.storage.ts` -> `src/storages/aggregate_root_storage.rs`
- [x] `src/utils/index.ts` -> `src/utils/mod.rs`
- [x] `src/utils/observable-bus.ts` -> stream/channel bus abstraction

## Test Port Map

- [x] `test/e2e/basic-flows.spec.ts` -> `tests/basic_flows.rs`
- [x] `test/e2e/generics.spec.ts` -> `tests/generics_and_scope.rs`
- [x] saga event-to-command dispatch coverage -> `tests/sagas.rs`
- [x] `test/e2e/request-scope.spec.ts` -> API-level `AsyncContext` attach/lookup/merge parity in `tests/request_scope.rs`; Nest request-scoped handler resolution remains `nest::core` runtime work
- [x] `test/e2e/sync-event-handlers-app.spec.ts` -> `tests/sync_event_handlers.rs`; covers current synchronous `EventBus` behavior, async publisher/non-awaited handler parity is not implemented
- [x] `test/e2e/unhandled-exceptions.spec.ts` -> command handler direct rethrow/missing-handler errors, event handler forwarding/rethrow, saga function forwarding/rethrow, saga dispatch-error forwarding, and `publishAll` coverage in `tests/errors_flows.rs`, `tests/unhandled_exceptions.rs`, and `tests/saga_unhandled.rs`
- [x] `test/src/heroes/**` -> representative fixtures in `tests/fixtures/heroes.rs` and flows in `tests/heroes_flows.rs`; includes explicit public API registration, aggregate commit through `EventPublisher`, and nested publish from an event handler into the same `EventBus`; Nest DI/module wiring remains future runtime work
- [x] `test/src/scoped/**` -> representative scoped command/event/query/saga fixture behavior in `tests/scoped_flows.rs`; Nest request-scoped provider construction, `REQUEST` injection, automatic context creation, and context propagation across bus ownership moves remain `nest::core` runtime work
- [x] `test/src/errors/**` -> representative fixtures in `tests/fixtures/errors.rs` and flows in `tests/errors_flows.rs`; command/query errors, fallible command handler returns, fallible event handler forwarding, and saga forwarding are covered. The full Nest module fixture graph remains future `nest::testing`/`nest::core` runtime work
- [x] `test/src/noop/**` -> representative fixture in `tests/fixtures/noop.rs` and coverage in `tests/heroes_flows.rs`
- [x] `test/src/sync-event-handlers/**` -> representative fixtures in `tests/fixtures/sync_event_handlers.rs` and coverage in `tests/sync_event_handlers.rs`; async handler app behavior remains a documented API gap
