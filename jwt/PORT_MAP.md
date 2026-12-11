# JWT Port Map

Source baseline: `jwt-upstream` package `@nestjs/jwt` 11.0.2.

| Upstream file | Rust file | Ported surface |
| --- | --- | --- |
| `lib/index.ts` | `src/lib.rs` | Public re-exports for interfaces, errors, module, providers, service, and `jsonwebtoken` error types. |
| `lib/jwt.constants.ts` | `src/jwt_constants.rs` | `JWT_MODULE_OPTIONS`. |
| `lib/jwt.errors.ts` | `src/jwt_errors.rs` | `WrongSecretProviderError`, `JwtServiceError`. |
| `lib/jwt.providers.ts` | `src/jwt_providers.rs` | `createJwtProvider`. |
| `lib/jwt.module.ts` | `src/jwt_module.rs` | `JwtModule::register`, `JwtModule::registerAsync`, provider and dynamic module descriptors. |
| `lib/jwt.service.ts` | `src/jwt_service.rs` | `JwtService::sign`, `signAsync`, `verify`, `verifyAsync`, `decode`, and helper methods mirroring upstream names. |
| `lib/interfaces/index.ts` | `src/interfaces/mod.rs` | Interface re-exports. |
| `lib/interfaces/jwt-module-options.interface.ts` | `src/interfaces/jwt_module_options_interface.rs` | `JwtSecretRequestType`, `JwtModuleOptions`, `JwtOptionsFactory`, `JwtModuleAsyncOptions`, `JwtSignOptions`, `JwtVerifyOptions`, `GetSecretKeyResult`. |
| `lib/jwt.service.spec.ts` | `tests/jwt_service_spec.rs` | Parity tests for provider token, module registration, secret precedence, provider selection, deprecated secret override, string payload option guard, and decode. |
| `package.json` | `Cargo.toml` | Crate metadata and Rust dependencies. |

Root `index.ts`, `index.js`, and `index.d.ts` are package entrypoints in the
TypeScript package. Their Rust equivalent is the crate root `src/lib.rs`.
