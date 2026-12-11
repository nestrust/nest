# Port Map

| Upstream | Rust |
| --- | --- |
| `index.ts` | `src/lib.rs` |
| `lib/index.ts` | `src/lib.rs` re-exports |
| `lib/abstract.strategy.ts` | `src/abstract_strategy.rs` |
| `lib/auth.guard.ts` | `src/auth_guard.rs` |
| `lib/options.ts` | `src/options.rs` |
| `lib/passport.module.ts` | `src/passport_module.rs` |
| `lib/interfaces/index.ts` | `src/interfaces/mod.rs` |
| `lib/interfaces/auth-module.options.ts` | `src/interfaces/auth_module_options_interface.rs` |
| `lib/interfaces/type.interface.ts` | `src/interfaces/type_interface.rs` |
| `lib/passport/passport.strategy.ts` | `src/passport/passport_strategy.rs` |
| `lib/passport/passport.serializer.ts` | `src/passport/passport_serializer.rs` |
| `lib/utils/memoize.util.ts` | `src/utils/memoize_util.rs` |

## Exported Surface Notes

- `auth_guard.rs`: `IAuthGuard`, `AuthGuard`, `createAuthGuard`, `createPassportContext`, `NO_STRATEGY_ERROR`.
- `passport_strategy.rs`: `AllConstructorParameters`, `PassportStrategyMixin`, `PassportStrategy`, `getPassportInstance`.
- `passport_serializer.rs`: `PassportSerializer`, `serializeUser`, `deserializeUser`, `getPassportInstance`.
