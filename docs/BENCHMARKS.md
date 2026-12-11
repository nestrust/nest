# Benchmark Baseline

Benchmarks are not implemented yet. This document defines the first baseline targets so benchmark work stays tied to framework behavior.

## Initial Targets

- Metadata registration: modules, controllers, providers, routes.
- Provider lookup: singleton, request scope, transient scope.
- Route execution pipeline: guards, pipes, interceptors, handler, filters.
- HTTP adapter dispatch: method/path match and response conversion.
- Microservice packet serialization/deserialization once transports exist.

## Tooling Direction

Prefer reputable Rust tooling:

- `criterion` for local microbenchmarks.
- CI artifacts for benchmark reports once measurements are stable.

Do not add benchmark dependencies until a measurable runtime path exists.

