# Compatibility Matrix

Compatibility is tracked against the pinned upstream sources in this repository,
not against floating npm releases.

## Baselines

| Area | Upstream reference | Nestrs target |
| --- | --- | --- |
| NestJS framework | `nestjs-upstream/` commit `1bd5129a374b9f2613088679c3a4a49eec066505` | `nest` crate |
| `@nestjs/common` | `11.1.23` | `nest::common` |
| `@nestjs/core` | `11.1.23` | `nest::core` |
| `@nestjs/cli` | `11.0.21` | `nestrs-cli` |
| `@nestjs/cqrs` | `11.0.3` | `cqrs` crate |

## Feature Status

| Feature area | Status | Notes |
| --- | --- | --- |
| Module metadata | Planned | Target record: `ModuleMetadata`. |
| Provider metadata and DI | Planned | Needs provider tokens, scopes, factories, and dependency metadata. |
| Controller and route metadata | Planned | Target records: `ControllerMetadata` and `RouteMetadata`. |
| Decorator replacement | Designed | Proc macros plus explicit builders replace TypeScript runtime decorators. |
| HTTP adapter abstraction | Designed | Default direction is `axum`/`tower`/`hyper` behind `HttpAdapter`. |
| Guards, pipes, interceptors, filters | Planned | Metadata records are identified; execution pipeline is pending. |
| Lifecycle hooks | Planned | Init, bootstrap, destroy, and shutdown ordering still need implementation. |
| Dynamic modules | Planned | Configurable module builder parity is pending. |
| WebSockets | Planned | Gateway metadata is identified; adapters are pending. |
| Microservices | Planned | Pattern metadata and transports are pending. |
| Testing package | On hold | Expected after core DI stabilizes. |
| CQRS integration | Partial | `cqrs` exists separately; integration with `nest` DI is pending. |
| CLI | Partial | `nestrs-cli` exists separately; parity is tracked outside `nest`. |

## Compatibility Notes

- Nestrs aims for concept parity before one-for-one runtime behavior parity.
- Node-specific platform APIs are adapter concerns, not direct `nest::core`
  dependencies.
- TypeScript reflection behavior must be made explicit in Rust metadata.
- Compatibility targets should remain pinned until the first tested framework
  slice is available.

