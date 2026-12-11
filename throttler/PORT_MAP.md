# Upstream To Rust Map

Source: `throttler-upstream/src`.

| Upstream | Rust |
| --- | --- |
| `index.ts` | `src/lib.rs` |
| `hash.ts` | `src/hash.rs` |
| `utilities.ts` | `src/utilities.rs` |
| `throttler.constants.ts` | `src/throttler_constants.rs` |
| `throttler.decorator.ts` | `src/throttler_decorator.rs` |
| `throttler.exception.ts` | `src/throttler_exception.rs` |
| `throttler.guard.ts` | `src/throttler_guard.rs` |
| `throttler.guard.interface.ts` | `src/interfaces/throttler_guard_interface.rs` |
| `throttler.module.ts` | `src/throttler_module.rs` |
| `throttler-module-options.interface.ts` | `src/interfaces/throttler_module_options_interface.rs` |
| `throttler.providers.ts` | `src/throttler_providers.rs` |
| `throttler.service.ts` | `src/throttler_service.rs` |
| `throttler-storage.interface.ts` | `src/interfaces/throttler_storage_interface.rs` |
| `throttler-storage-options.interface.ts` | `src/interfaces/throttler_storage_options_interface.rs` |
| `throttler-storage-record.interface.ts` | `src/interfaces/throttler_storage_record_interface.rs` |

`governor` and `tower_governor` are reputable Rust rate limiting crates, but
they do not replace the NestJS throttler API or its per-hit TTL plus block
duration storage behavior one-to-one. This port keeps the upstream behavior and
uses `sha2` as the Rust replacement for Node's `crypto.createHash('sha256')`.
