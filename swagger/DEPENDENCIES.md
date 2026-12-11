# Dependency Port Decisions

This crate is the Rust port of `@nestjs/swagger`, not the earlier TypeORM/SeaORM port in `sea/`.

| Upstream dependency | Rust replacement |
|---|---|
| `openapi-types` / local OpenAPI interfaces | Local `serde_json::Value`-backed OpenAPI metadata now, with `utoipa` available for typed OpenAPI integration. |
| `js-yaml` | `yaml-rust2`, the maintained fork in the Rust YAML ecosystem. |
| `lodash` | Local utilities over `serde_json::Map`, iterators, and `indexmap` where stable ordering matters. |
| `path-to-regexp` | Local path normalization utilities over `regex`; route matching is not required for document generation parity. |
| `swagger-ui-dist` | `utoipa-swagger-ui` behind the `swagger-ui` feature for Swagger UI assets/serving integration. |
| `reflect-metadata` | Local explicit metadata modules/decorators, because Rust has no direct runtime reflection equivalent. |
| `@nestjs/mapped-types` | Local `type_helpers` and `mapped_types_utils` modules mirroring upstream helper names. |
| TypeScript compiler APIs / `@microsoft/tsdoc` | Local `plugin` module placeholders by upstream file; exact TS AST parity should use a Rust TS parser stack such as Oxc when implementation is filled in. |
