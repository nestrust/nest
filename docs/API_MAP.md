# API Map

Baseline upstream: `nestjs-upstream/` at `1bd5129a374b9f2613088679c3a4a49eec066505`.

## Naming Conversion

- `packages/common/**` -> `nest/src/common/**`.
- `packages/core/**` -> `nest/src/core/**`.
- `index.ts` -> `mod.rs`.
- TypeScript `camelCase` functions and methods -> Rust `snake_case`.
- TypeScript classes, interfaces, and types -> Rust `PascalCase`.
- Keep upstream suffixes for traceability:
  - `.decorator.ts` -> `_decorator.rs`
  - `.interface.ts` -> `_interface.rs`
  - `.exception.ts` -> `_exception.rs`
  - `.pipe.ts` -> `_pipe.rs`
  - `.util.ts` -> `_util.rs`
  - `.service.ts` -> `_service.rs`
  - `.enum.ts` -> `_enum.rs`

## `@nestjs/common` -> `nest::common`

| Upstream | Rust |
| --- | --- |
| `packages/common/index.ts` | `nest/src/common/mod.rs` |
| `packages/common/constants.ts` | `nest/src/common/constants.rs` |
| `packages/common/decorators/index.ts` | `nest/src/common/decorators/mod.rs` |
| `packages/common/decorators/core/*.decorator.ts` | `nest/src/common/decorators/core/*_decorator.rs` |
| `packages/common/decorators/http/*.decorator.ts` | `nest/src/common/decorators/http/*_decorator.rs` |
| `packages/common/decorators/modules/*.decorator.ts` | `nest/src/common/decorators/modules/*_decorator.rs` |
| `packages/common/enums/*.enum.ts` | `nest/src/common/enums/*_enum.rs` |
| `packages/common/exceptions/*.exception.ts` | `nest/src/common/exceptions/*_exception.rs` |
| `packages/common/interfaces/**/*.interface.ts` | `nest/src/common/interfaces/**/*_interface.rs` |
| `packages/common/pipes/*.pipe.ts` | `nest/src/common/pipes/*_pipe.rs` |
| `packages/common/services/*.service.ts` | `nest/src/common/services/*_service.rs` |
| `packages/common/utils/*.util.ts` | `nest/src/common/utils/*_util.rs` |
| `packages/common/file-stream/*` | `nest/src/common/file_stream/*` |
| `packages/common/serializer/*` | `nest/src/common/serializer/*` |
| `packages/common/module-utils/*` | `nest/src/common/module_utils/*` |

## `@nestjs/core` -> `nest::core`

| Upstream | Rust |
| --- | --- |
| `packages/core/index.ts` | `nest/src/core/mod.rs` |
| `packages/core/constants.ts` | `nest/src/core/constants.rs` |
| `packages/core/application-config.ts` | `nest/src/core/application_config.rs` |
| `packages/core/nest-factory.ts` | `nest/src/core/nest_factory.rs` |
| `packages/core/nest-application.ts` | `nest/src/core/nest_application.rs` |
| `packages/core/nest-application-context.ts` | `nest/src/core/nest_application_context.rs` |
| `packages/core/metadata-scanner.ts` | `nest/src/core/metadata_scanner.rs` |
| `packages/core/scanner.ts` | `nest/src/core/scanner.rs` |
| `packages/core/adapters/http-adapter.ts` | `nest/src/core/adapters/http_adapter.rs` |
| `packages/core/discovery/*.ts` | `nest/src/core/discovery/*.rs` |
| `packages/core/errors/*.ts` | `nest/src/core/errors/*.rs` |
| `packages/core/errors/exceptions/*.exception.ts` | `nest/src/core/errors/exceptions/*_exception.rs` |
| `packages/core/exceptions/*.ts` | `nest/src/core/exceptions/*.rs` |
| `packages/core/guards/*.ts` | `nest/src/core/guards/*.rs` |
| `packages/core/interceptors/*.ts` | `nest/src/core/interceptors/*.rs` |
| `packages/core/pipes/*.ts` | `nest/src/core/pipes/*.rs` |
| `packages/core/helpers/*.ts` | `nest/src/core/helpers/*.rs` |
| `packages/core/injector/*.ts` | `nest/src/core/injector/*.rs` |
| `packages/core/middleware/*.ts` | `nest/src/core/middleware/*.rs` |
| `packages/core/router/*.ts` | `nest/src/core/router/*.rs` |
| `packages/core/router/request/*` | `nest/src/core/router/request/*` |
| `packages/core/router/utils/*.util.ts` | `nest/src/core/router/utils/*_util.rs` |
| `packages/core/inspector/*.ts` | `nest/src/core/inspector/*.rs` |
| `packages/core/hooks/*.hook.ts` | `nest/src/core/hooks/*_hook.rs` |
| `packages/core/repl/*.ts` | `nest/src/core/repl/*.rs` |
| `packages/core/interfaces/*.interface.ts` | `nest/src/core/interfaces/*_interface.rs` |

