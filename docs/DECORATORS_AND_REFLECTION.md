# Decorators And Reflection

NestJS relies on TypeScript decorators plus `reflect-metadata` to attach
runtime data to classes, methods, parameters, and design types. Rust does not
have an equivalent runtime metadata system, so Nestrs models the same intent
with generated metadata and explicit registration.

## Target Rust Model

- Proc macros generate metadata for common Nest concepts:
  `#[module]`, `#[controller]`, `#[injectable]`, `#[routes]`, `#[get]`,
  `#[post]`, `#[put]`, `#[patch]`, and `#[delete]`.
- Generated records populate a registry keyed by Rust-friendly identifiers such
  as `TypeId`, stable provider tokens, module ids, and handler ids.
- Builder APIs remain available for cases where macros are too implicit or
  where users want dynamic registration in tests or integration code.

## Practical Differences

| TypeScript NestJS | Nestrs Rust port |
| --- | --- |
| Decorators run as JavaScript metadata emit. | Proc macros generate metadata at compile time. |
| `reflect-metadata` can infer constructor parameter types. | Dependencies should be explicit through generated metadata, provider tokens, or builders. |
| Metadata keys are often strings or symbols. | Metadata should use typed records such as `ModuleMetadata`, `ProviderMetadata`, and `RouteMetadata`. |
| Decorator composition uses functions such as `applyDecorators`. | Composition should be macro-supported where stable, or expressed through builders. |
| Runtime monkey patching is possible. | Metadata is expected to be deterministic and validated early. |

## Metadata Records

The architecture docs define these registry records as the current target:

- `ModuleMetadata`: imports, providers, controllers, exports, global flag.
- `ProviderMetadata`: token, scope, factory kind, dependencies, optional
  dependencies.
- `ControllerMetadata`: base path, host, version, enhancers.
- `RouteMetadata`: method, path, params, status, headers, redirect, render,
  SSE, version.
- `EnhancerMetadata`: guards, pipes, interceptors, filters.
- `GatewayMetadata` and `MicroservicePatternMetadata` for later transport work.
- `CustomMetadata` as a typed replacement for `SetMetadata`.

## Migration Notes

- Prefer explicit provider tokens when a TypeScript app depends on reflected
  constructor types.
- Treat custom decorators as custom metadata records or builder extensions.
- Keep route, module, and provider metadata near the Rust item that owns it.
- Expect compile-time errors for metadata shapes that NestJS would only fail at
  runtime.

