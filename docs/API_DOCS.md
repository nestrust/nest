# Rustdoc API Documentation

`nest` uses rustdoc as the source of truth for public Rust APIs.

## Rules

- Every public module should explain the upstream path it maps to.
- Public types should describe the NestJS concept they replace or model.
- Public functions should describe behavior, compatibility notes, and failure modes.
- When a Rust API differs from TypeScript because decorators or reflection are unavailable, link the type-level docs back to `docs/DECORATORS_AND_REFLECTION.md`.
- Examples should compile once the corresponding API is implemented; until then, keep target examples in Markdown docs instead of rustdoc code blocks.

## Current Public Module Map

- `nest::common`: upstream `packages/common`.
- `nest::core`: upstream `packages/core`.
- `nest::platform_axum`: Rust default HTTP adapter direction for upstream `platform-express` behavior, currently represented as Axum/tower decision records plus compatibility helpers.
- `nest::platform_actix`: Actix Web-backed Rust equivalent for upstream `platform-fastify` behavior. This is not a Fastify-backed runtime.
- `nest::websockets`: upstream `packages/websockets` metadata, gateway, context, decorator, exception, factory, and adapter contracts.
- `nest::platform_ws`: upstream `packages/platform-ws` adapter package path, currently backed by the shared Rust WebSocket adapter implementation.
- `nest::platform_socket_io`: upstream `packages/platform-socket.io` adapter package path, currently backed by the shared Rust Socket.IO adapter implementation.
- `nest::microservices`: upstream `packages/microservices` metadata, packet, client/server, and transport skeleton surfaces.
- `nest::testing`: upstream `packages/testing`.

## Verification

Run from `nest/`:

```powershell
cargo doc --no-deps
```

Rustdoc warnings should be treated as API design feedback before public releases.

