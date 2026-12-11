# Porting Plan

## Status Marks

- `@todo` not started.
- `@wip` in progress or partially shaped.
- `@gap` known mismatch with upstream behavior.
- `@hold` blocked until the related surface is designed.
- `@done` ported enough for the current Rust API contract.

## Upstream Baseline

- Main framework source: `nestjs-upstream`, aligned to `@nestjs/common` and `@nestjs/core` `11.1.23`.
- CLI source: `nest-cli`, aligned to `@nestjs/cli` `11.0.21`.
- CQRS source: `nestjs-cqrs`, aligned to `@nestjs/cqrs` `11.0.3`.
- Treat these directories as read-only references. Rust behavior should be checked against upstream public APIs, examples, and tests before widening scope.

## Naming Rules

- Rust crates use lowercase crate names: `nest`, `cqrs`, `nestrs-cli`.
- Rust modules use `snake_case`; public types and traits use `PascalCase`; functions, methods, and fields use `snake_case`.
- Keep upstream concept names recognizable: `Module`, `Provider`, `Injectable`, `Controller`, `Guard`, `Interceptor`, `Pipe`, `Filter`, `CommandBus`, `QueryBus`, and `EventBus`.
- Prefer Rust-native suffixes where the TypeScript shape depends on decorators or reflection, for example `*Metadata`, `*Builder`, `*Registry`, or `*Factory`.
- Avoid JavaScript package prefixes in Rust item names. Use docs to point back to `@nestjs/*` names when needed.

## Package Mapping

- `@nestjs/common` -> `nest`: public framework contracts, decorators-as-builders/macros, metadata models, HTTP abstractions, exceptions, pipes, guards, interceptors, and filters. `@wip`
- `@nestjs/core` -> `nest`: dependency injection container, module graph, lifecycle hooks, application context, discovery, routing orchestration, and runtime execution pipeline. `@wip`
- `@nestjs/testing` -> `nest::testing`: testing module builder, override metadata, mocker behavior, and test application helpers. `@wip`
- `@nestjs/platform-express` -> `nest::platform_axum`: Axum-mapped upstream behavior with live Axum/tower router and Tokio/Hyper listener coverage, plus remaining extractor/parser and backend storage gaps. `@wip`
- `@nestjs/platform-fastify` -> `nest::platform_actix`: upstream Fastify semantics mapped to Actix Web with live service configuration records. There is no Fastify-backed Rust module. `@wip`
- `@nestjs/microservices` -> `nest::microservices`: transport metadata, packet/client/server abstractions, TCP, and broker/gRPC skeleton surfaces. `@wip`
- `@nestjs/websockets` -> `nest::websockets`: gateway metadata, context/filter surfaces, decorators, params, factories, and shared adapter contracts. `@wip`
- `@nestjs/platform-ws` -> `nest::platform_ws`: upstream-shaped WS adapter package path backed by the current Rust WebSocket adapter records. `@wip`
- `@nestjs/platform-socket.io` -> `nest::platform_socket_io`: upstream-shaped Socket.IO adapter package path backed by the current Rust Socket.IO compatibility records. `@wip`
- `@nestjs/cli` -> `nestrs-cli`: project generation, build orchestration, schematics equivalents, and workspace commands. `@todo`
- `@nestjs/cqrs` -> `cqrs`: command, query, event buses and handler registration. `@wip`

## Unfinished State

- `@gap` Decorators and runtime reflection still need proc-macro ergonomics beyond the explicit metadata/builders.
- `@gap` DI metadata, module scanning, and lifecycle ordering need more file-by-file upstream parity tests.
- `@gap` HTTP adapter boundaries have Rust traits plus Axum/Actix live service surfaces; remaining gaps are real extractor/parser backends, multipart runtime storage depth, and Actix middleware/body execution parity.
- `@gap` CLI schematics need Rust-native templates and workspace discovery.
- `@gap` CQRS integration with the `nest` DI container is still pending.
- `@hold` Compatibility targets should stay at the baseline versions above until the first API slice is implemented and tested.

