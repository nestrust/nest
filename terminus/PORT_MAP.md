# Port Map

Source baseline: `terminus-upstream` (`@nestjs/terminus` 11.1.1).

| Upstream | Rust |
| --- | --- |
| `lib/index.ts` | `src/lib.rs` |
| `lib/terminus.constants.ts` | `src/terminus_constants.rs` |
| `lib/terminus-options.interface.ts` | `src/terminus_options_interface.rs` |
| `lib/terminus.providers.ts` | `src/terminus_providers.rs` |
| `lib/terminus.module.ts` | `src/terminus_module.rs` |
| `lib/errors/*.ts` | `src/errors/*.rs` |
| `lib/graceful-shutdown-timeout/graceful-shutdown-timeout.service.ts` | `src/graceful_shutdown_timeout/graceful_shutdown_timeout_service.rs` |
| `lib/health-check/*.ts` | `src/health_check/*.rs` |
| `lib/health-check/error-logger/*.ts` | `src/health_check/error_logger/*.rs` |
| `lib/health-check/logger/noop-logger.ts` | `src/health_check/logger/noop_logger.rs` |
| `lib/health-indicator/*.ts` | `src/health_indicator/*.rs` |
| `lib/health-indicator/database/*.ts` | `src/health_indicator/database/*.rs` |
| `lib/health-indicator/disk/*.ts` | `src/health_indicator/disk/*.rs` |
| `lib/health-indicator/http/*.ts` | `src/health_indicator/http/*.rs` |
| `lib/health-indicator/memory/*.ts` | `src/health_indicator/memory/*.rs` |
| `lib/health-indicator/microservice/*.ts` | `src/health_indicator/microservice/*.rs` |
| `lib/utils/*.ts` | `src/utils.rs` |
