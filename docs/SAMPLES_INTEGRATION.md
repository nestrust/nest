# Samples And Integration Inventory

Baseline upstream: `nestjs-upstream/` at `1bd5129a374b9f2613088679c3a4a49eec066505`.

## Scope

This inventory covers:

- `nestjs-upstream/sample/`: runnable example applications maintained as user-facing NestJS examples.
- `nestjs-upstream/integration/`: integration fixtures and e2e specs used as compatibility oracles.

The first Rust port should be small enough to complete end-to-end, but broad enough to exercise the framework shape: module registration, controller routing, service injection, response mapping, and HTTP testing.

## Sample Inventory

| Upstream sample | Main feature surface | Port priority |
| --- | --- | --- |
| `01-cats-app` | Basic HTTP app, modules, controller, service, DTO, guard, pipes, filters, interceptors, middleware, testing override | First end-to-end target |
| `02-gateways` | WebSocket gateways with Socket.IO-style flow | Later, after gateway metadata and adapter traits |
| `03-microservices` | TCP microservice request/response | Later, after transport abstraction |
| `04-grpc` | gRPC microservice and protobuf loading | Later, external protocol/tooling decision needed |
| `05-sql-typeorm` | TypeORM SQL persistence | Later, database integration strategy needed |
| `06-mongoose` | Mongoose document model | Later, Mongo abstraction decision needed |
| `07-sequelize` | Sequelize SQL persistence | Later, database integration strategy needed |
| `08-webpack` | Build pipeline behavior | CLI/build concern, not first framework sample |
| `09-babel-example` | Babel build example, no TypeScript source in sample | Out of scope for initial framework parity |
| `10-fastify` | HTTP app on upstream Fastify adapter semantics, mapped to `platform_actix` in Rust | Useful after live HTTP adapter wiring exists |
| `11-swagger` | OpenAPI metadata generation | Later, metadata model required |
| `12-graphql-schema-first` | GraphQL schema-first resolver wiring | Later, GraphQL package surface required |
| `13-mongo-typeorm` | TypeORM Mongo persistence | Later, persistence strategy needed |
| `14-mongoose-base` | Mongoose base model patterns | Later |
| `15-mvc` | Template rendering with Axum \| Later, view engine adapter needed |
| `16-gateways-ws` | WebSocket gateway with `ws` adapter | Candidate after WebSocket core |
| `17-mvc-fastify` | Template rendering through upstream Fastify semantics, mapped to `platform_actix` in Rust | Later |
| `18-context` | Application context and dynamic module behavior | Good DI milestone after HTTP hello |
| `19-auth-jwt` | Auth guards, JWT, strategy integration | Later, auth ecosystem choices needed |
| `20-cache` | Cache module usage | Later |
| `21-serializer` | Class serializer interceptor behavior | Later, serialization strategy needed |
| `22-graphql-prisma` | GraphQL plus Prisma | Later, external dependency heavy |
| `23-graphql-code-first` | GraphQL code-first metadata | Later |
| `24-serve-static` | Static file serving | Later, adapter feature |
| `25-dynamic-modules` | Dynamic module builder patterns | DI milestone after basic modules |
| `26-queues` | Queue integration | Later, external service dependency |
| `27-scheduling` | Scheduler decorators | Later, runtime task scheduler needed |
| `28-sse` | Server-sent events and observable responses | Later, streaming response milestone |
| `29-file-upload` | Multipart upload | Later, multipart abstraction needed |
| `30-event-emitter` | Event emitter module | Later |
| `31-graphql-federation-code-first` | GraphQL federation code-first | Later |
| `32-graphql-federation-schema-first` | GraphQL federation schema-first | Later |
| `33-graphql-mercurius` | GraphQL on Mercurius/Fastify upstream stack; Rust equivalent is undecided | Later |
| `34-using-esm-packages` | ESM package interop | Node-specific, document compatibility only |
| `35-use-esm-package-after-node22` | Node 22 ESM interop | Node-specific, document compatibility only |
| `36-hmr-esm` | HMR plus ESM build behavior | CLI/build concern, not first framework sample |

## Integration Inventory

| Upstream integration | Main feature surface | Use in Rust plan |
| --- | --- | --- |
| `hello-world` | Default HTTP adapter, controller routes, headers, async/promise, observable responses, host-based routing, local pipes | Primary HTTP oracle after `01-cats-app` skeleton |
| `nest-application` | Application lifecycle and HTTP adapter behavior | Use after `NestFactory`/application API exists |
| `injector` | DI edge cases, optional deps, circular refs, scopes | Use to harden container |
| `scopes` | Singleton/request/transient scopes | Use after initial DI works |
| `module-utils` | Module token/factory utilities | Use with dynamic modules |
| `lazy-modules` | Lazy module loading | Later DI milestone |
| `hooks` | Lifecycle hooks | Use after module bootstrap/shutdown |
| `discovery` | Discovery service metadata scans | Use after metadata replacement is defined |
| `inspector` | Dependency graph inspector | Later diagnostics milestone |
| `auto-mock` | Testing mock factory behavior | Use with testing package |
| `testing-module-override` | Provider/module override APIs | Directly relevant to `01-cats-app` e2e override |
| `cors` | CORS configuration | HTTP adapter feature |
| `versioning` | URI/header/media/custom versioning | HTTP router feature |
| `send-files` | File responses across adapters | HTTP response feature |
| `websockets` | Gateway routing, namespaces, ACKs, errors | WebSocket milestone |
| `microservices` | TCP, TLS, Redis, NATS, MQTT, Kafka, RMQ, gRPC | Microservice milestone |
| `typeorm` | TypeORM module integration | Persistence milestone |
| `mongoose` | Mongoose module integration | Persistence milestone |
| `graphql-code-first` | GraphQL code-first integration | GraphQL milestone |
| `graphql-schema-first` | GraphQL schema-first integration | GraphQL milestone |
| `repl` | REPL helpers | Later developer tooling |

## First End-To-End Port Choice

Chosen sample: `sample/01-cats-app`.

Why this comes first:

- It is the first upstream sample by name/order.
- It exercises the smallest meaningful NestJS app shape: `AppModule` imports `CoreModule` and `CatsModule`; `CatsModule` registers `CatsController` and `CatsService`.
- The e2e spec is concrete and compact: override `CatsService.findAll()` to return `["test"]`, request `GET /cats`, and expect `{"data":["test"]}` through the transform interceptor.
- It forces early compatibility decisions that every later sample needs: module metadata, provider lookup, controller route registration, global/local pipes, guard/interceptor/filter traits, and testing overrides.

The first Rust pass should not try to complete every decorator-like feature at once. The end-to-end milestone can be staged:

1. Manual builder API for the app graph: `AppModule -> CoreModule + CatsModule`.
2. `CatsService` as a provider stored in a simple container.
3. `GET /cats` route returning a vector through a transform interceptor equivalent.
4. Test override API for replacing `CatsService` in the test module.
5. Add `POST /cats`, `GET /cats/:id`, body binding, param parsing, guard checks, and validation once the core route path is stable.

## Mapping For `01-cats-app`

| Upstream path | Rust target shape |
| --- | --- |
| `sample/01-cats-app/src/main.ts` | Example or integration fixture bootstrapping a Rust `NestFactory` equivalent |
| `src/app.module.ts` | Explicit `AppModule` builder/import list |
| `src/cats/cats.module.ts` | `CatsModule` fixture registering `CatsController` and `CatsService` |
| `src/cats/cats.controller.ts` | Controller fixture with `GET /cats`, `POST /cats`, and `GET /cats/:id` handlers |
| `src/cats/cats.service.ts` | Stateful provider storing `Cat` values |
| `src/cats/dto/create-cat.dto.ts` | Rust DTO struct for request body validation |
| `src/cats/interfaces/cat.interface.ts` | Rust `Cat` struct |
| `src/core/interceptors/transform.interceptor.ts` | Response wrapper/interceptor producing `{ data: value }` |
| `src/common/guards/roles.guard.ts` and `roles.decorator.ts` | Guard metadata compatibility test after basic route works |
| `src/common/pipes/parse-int.pipe.ts` | Param parser milestone |
| `src/common/pipes/validation.pipe.ts` | Validation milestone |
| `src/common/filters/http-exception.filter.ts` | Exception mapping milestone |
| `src/common/middleware/logger.middleware.ts` | Middleware pipeline milestone |
| `e2e/cats/cats.e2e-spec.ts` | Rust integration test for override + `GET /cats` response envelope |

## Minimal Example Added First

`nest/examples/hello_http.rs` is a deliberately tiny standard-library HTTP server. It is not the final Nest-like API; it is a smoke-testable example placeholder that can run without adding dependencies or editing `Cargo.toml`.

Expected behavior:

- Binds to `127.0.0.1:3000` unless `NESTRS_HELLO_ADDR` is set.
- `GET /` and `GET /hello` return `Hello world!`.
- Any other path returns `404 Not Found`.

## Tasks Eligible To Tick

The following `TASKS.md` items are now eligible to mark complete:

- `Samples And Integration` / `Inventory sample/ va integration/.`
- `Samples And Integration` / `Chon sample dau tien de port end-to-end.`
- `Samples And Integration` / `Tao examples Rust tuong ung.`

`TASKS.md` was intentionally not edited in this pass.

