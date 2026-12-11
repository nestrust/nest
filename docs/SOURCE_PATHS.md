# Source Path Traceability

Rust modules should keep upstream paths visible either in module-level docs or
in the API map.

## Current Trace Map

- `nest/src/common/*` maps to `nestjs-upstream/packages/common/*`.
- `nest/src/core/*` maps to `nestjs-upstream/packages/core/*`.
- `nest/src/platform_axum` maps adapter behavior from upstream `platform-express` into Rust's default Axum adapter direction.
- `nest/src/platform_actix` maps upstream `platform-fastify` behavior onto Actix Web, the chosen Rust framework equivalent for the high-performance HTTP adapter path. There is intentionally no Fastify-named Rust platform module.
- `nest/src/websockets/*` maps `packages/websockets`.
- `nest/src/platform_ws/*` maps `packages/platform-ws`.
- `nest/src/platform_socket_io/*` maps `packages/platform-socket.io`.
- `nest/src/microservices/*` maps `packages/microservices`.
- `nest/src/testing/*` maps `packages/testing`.

Detailed file naming rules live in `docs/API_MAP.md`. New modules should add a
short module doc comment naming the upstream package or file when the Rust path
is not a direct path conversion.

