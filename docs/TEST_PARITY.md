# Test Parity Map

This file maps upstream NestJS test areas to the Rust scaffold tests that now
cover the equivalent behavior slice.

## Common

- `packages/common/test/utils/*` -> `nest/tests/common_parity.rs`
- `packages/common/test/exceptions/*` -> `nest/tests/common_parity.rs`
- `packages/common/test/pipes/*` -> `nest/tests/common_parity.rs`
- `packages/common/test/serializer/*` -> `nest/tests/common_parity.rs`
- `packages/common/test/module-utils/*` -> `nest/tests/common_parity.rs`

## Core

- `packages/core/test/nest-application*.spec.ts` -> `nest/tests/core_parity.rs`
- `packages/core/test/injector/*` -> `nest/tests/core_parity.rs`
- `packages/core/test/router/*` -> `nest/tests/scaffold_integration.rs`
- `packages/core/test/guards`, `pipes`, `interceptors`, `exceptions` -> module-level tests and integration scaffolds.

## WebSockets, Microservices, Testing

- `packages/websockets/test/*` -> `nest/tests/scaffold_integration.rs`
- `packages/microservices/test/*` -> `nest/tests/scaffold_integration.rs` plus microservice module tests.
- `packages/testing/*` -> `nest/src/testing/mod.rs` module tests.

These are parity scaffolds rather than exhaustive upstream ports. The test names
and assertions stay aligned with upstream concepts so additional cases can be
ported file-by-file.

