# nestrs-axios

Rust port of `@nestjs/axios` backed by `reqwest`.

Source baseline: `axios-upstream`, package `@nestjs/axios` 4.0.1.

## Port map

- `lib/http.constants.ts` -> `src/http_constants.rs`
- `lib/http.module.ts` -> `src/http_module.rs`
- `lib/http.service.ts` -> `src/http_service.rs`
- `lib/interfaces/http-module.interface.ts` -> `src/interfaces/http_module_interface.rs`
- `lib/interfaces/index.ts` -> `src/interfaces/mod.rs`
- `lib/index.ts` -> `src/lib.rs`

`axios` from npm has no direct, established Rust replacement with the same API.
This crate uses `reqwest`, the standard high-level Rust HTTP client, as the
underlying Axios instance equivalent.
