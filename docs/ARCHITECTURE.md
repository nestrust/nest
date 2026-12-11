# Architecture Decisions

Baseline upstream: `nestjs-upstream/`.

## Async Runtime

`nest` uses `tokio` as the required async runtime.

NestJS is async across HTTP, WebSockets, microservices, lifecycle hooks, request scope, timers, and shutdown. A single runtime keeps DI scopes, request context, and transport concurrency simpler than a runtime-agnostic core.

## HTTP Stack

The default Rust HTTP stack direction is `axum` + `tower` + `hyper`, behind a Nest-style `HttpAdapter` abstraction.

`nest::core` defines adapter traits and does not depend directly on `axum`. The current default adapter surface lives under `nest::platform_axum`, records route/layer/config decisions, can build a live Axum/tower router, and can bind it through a Tokio/Hyper listener lifecycle. Deeper extractor/parser, multipart storage, and richer middleware execution remain platform-runtime gaps.

Upstream `platform-express` behavior maps to `nest::platform_axum`.

Upstream Fastify behavior maps to the separate Actix Web-backed `nest::platform_actix` surface. There is no Fastify-backed Rust module; Fastify names in docs or comments are upstream traceability labels only.

## Metadata Model

Rust has no runtime equivalent for TypeScript decorators plus `reflect-metadata`. The port uses compile-time metadata generation with proc macros, plus explicit builder APIs as fallback.

Expected macro surface:

- `#[module]`
- `#[controller]`
- `#[injectable]`
- `#[routes]`
- `#[get]`, `#[post]`, `#[put]`, `#[patch]`, `#[delete]`

The generated metadata should populate a runtime registry keyed by `TypeId`, stable tokens, module ids, and handler ids.

## Registry Records

- `ModuleMetadata`: imports, providers, controllers, exports, global flag.
- `ProviderMetadata`: token, scope, factory kind, dependencies, optional dependencies.
- `ControllerMetadata`: base path, host, version, enhancers.
- `RouteMetadata`: method, path, params, status, headers, redirect, render, SSE, version.
- `EnhancerMetadata`: guards, pipes, interceptors, filters.
- `GatewayMetadata`: gateway options, message handlers, server field injection.
- `MicroservicePatternMetadata`: pattern, transport, extras, params.
- `CustomMetadata`: typed replacement for `SetMetadata`.

## Dependency Policy

Use reputable Rust crates when they provide the equivalent platform capability or replace an upstream TypeScript dependency cleanly. The current preferred direction is:

- Async/runtime: `tokio`.
- HTTP core: `hyper`.
- HTTP ergonomics/default adapter: `axum`.
- High-performance upstream Fastify parity direction: `actix-web` via `nest::platform_actix`.
- Middleware/service pipeline: `tower`.
- Serialization/config metadata: `serde` where structured data is needed.
- Errors: `thiserror` once error surfaces are larger than simple enums.
- Observability: `tracing` once logger/lifecycle work begins.

When no mature Rust equivalent exists, implement the smallest compatible Rust surface from the TypeScript package behavior needed by `nestjs-upstream`, keep it traceable to the upstream path, and add tests before expanding it.

## Example Shape

```rust
#[module(
    imports = [ConfigModule],
    controllers = [CatsController],
    providers = [CatsService],
    exports = [CatsService]
)]
pub struct AppModule;

#[controller("/cats")]
pub struct CatsController {
    service: Inject<CatsService>,
}

#[routes]
impl CatsController {
    #[get("")]
    async fn find_all(&self) -> Vec<CatDto> {
        self.service.find_all().await
    }
}
```

