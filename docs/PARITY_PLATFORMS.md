# HTTP Platform Parity

Scope: upstream `nestjs-upstream/packages/platform-express/**` is mapped into the Rust default HTTP adapter direction under `nest/src/platform_axum/**`. Upstream `nestjs-upstream/packages/platform-fastify/**` is mapped onto the Rust Actix Web direction under `nest/src/platform_actix/**`, not mixed into `platform_axum`.

Status legend:

- `implemented`: core behavior is represented with Rust tests.
- `partial`: public shape or a Rust analogue exists, but upstream behavior is not complete.
- `missing`: no Rust counterpart yet.
- `not-runtime`: package metadata/docs/build config; tracked for parity but not compiled into Rust runtime.

## Platform Axum Runtime Manifest

| Upstream file | Rust path | Status |
| --- | --- | --- |
| `index.ts` | `nest/src/platform_axum/mod.rs` | partial |
| `adapters/express-adapter.ts` | `nest/src/platform_axum/adapters/axum_adapter.rs` | partial |
| `adapters/index.ts` | `nest/src/platform_axum/adapters/mod.rs` | partial |
| `adapters/utils/get-body-parser-options.util.ts` | `nest/src/platform_axum/adapters/utils/get_body_parser_options_util.rs` | implemented |
| `interfaces/index.ts` | `nest/src/platform_axum/interfaces/mod.rs` | partial |
| `interfaces/nest-express-application.interface.ts` | `nest/src/platform_axum/interfaces/nest_axum_application_interface.rs` | implemented |
| `interfaces/nest-express-body-parser-options.interface.ts` | `nest/src/platform_axum/interfaces/nest_axum_body_parser_options_interface.rs` | partial |
| `interfaces/nest-express-body-parser.interface.ts` | `nest/src/platform_axum/interfaces/nest_axum_body_parser_interface.rs` | partial |
| `interfaces/serve-static-options.interface.ts` | `nest/src/platform_axum/interfaces/serve_static_options_interface.rs` | partial |
| `multer/files.constants.ts` | `nest/src/platform_axum/multer/files_constants.rs` | implemented |
| `multer/index.ts` | `nest/src/platform_axum/multer/mod.rs` | partial |
| `multer/interceptors/any-files.interceptor.ts` | `nest/src/platform_axum/multer/interceptors/any_files_interceptor.rs` | implemented |
| `multer/interceptors/file-fields.interceptor.ts` | `nest/src/platform_axum/multer/interceptors/file_fields_interceptor.rs` | implemented |
| `multer/interceptors/file.interceptor.ts` | `nest/src/platform_axum/multer/interceptors/file_interceptor.rs` | implemented |
| `multer/interceptors/files.interceptor.ts` | `nest/src/platform_axum/multer/interceptors/files_interceptor.rs` | implemented |
| `multer/interceptors/index.ts` | `nest/src/platform_axum/multer/interceptors/mod.rs` | partial |
| `multer/interceptors/no-files.interceptor.ts` | `nest/src/platform_axum/multer/interceptors/no_files_interceptor.rs` | implemented |
| `multer/interfaces/files-upload-module.interface.ts` | `nest/src/platform_axum/multer/interfaces/files_upload_module_interface.rs` | implemented |
| `multer/interfaces/index.ts` | `nest/src/platform_axum/multer/interfaces/mod.rs` | partial |
| `multer/interfaces/multer-options.interface.ts` | `nest/src/platform_axum/multer/interfaces/multer_options_interface.rs` | implemented |
| `multer/multer.constants.ts` | `nest/src/platform_axum/multer/multer_constants.rs` | implemented |
| `multer/multer.module.ts` | `nest/src/platform_axum/multer/multer_module.rs` | implemented |
| `multer/multer/multer.constants.ts` | `nest/src/platform_axum/multer/multer/multer_constants.rs` | implemented |
| `multer/multer/multer.utils.ts` | `nest/src/platform_axum/multer/multer/multer_utils.rs` | implemented |

## Platform Fastify To Actix Semantics Manifest

| Upstream file | Rust path | Status |
| --- | --- | --- |
| `constants.ts` | `nest/src/platform_actix/constants.rs` | implemented |
| `index.ts` | `nest/src/platform_actix/mod.rs` | partial |
| `adapters/fastify-adapter.ts` | `nest/src/platform_actix/adapters/actix_adapter.rs` | partial |
| `adapters/index.ts` | `nest/src/platform_actix/adapters/mod.rs` | partial |
| `adapters/middie/fastify-middie.ts` | `nest/src/platform_actix/adapters/middie/actix_middie.rs` | implemented |
| `decorators/index.ts` | `nest/src/platform_actix/decorators/mod.rs` | partial |
| `decorators/route-config.decorator.ts` | `nest/src/platform_actix/decorators/route_config.rs` | implemented |
| `decorators/route-constraints.decorator.ts` | `nest/src/platform_actix/decorators/route_constraints.rs` | implemented |
| `decorators/route-schema.decorator.ts` | `nest/src/platform_actix/decorators/route_schema.rs` | implemented |
| `interfaces/index.ts` | `nest/src/platform_actix/interfaces/mod.rs` | partial |
| `interfaces/nest-fastify-application.interface.ts` | `nest/src/platform_actix/interfaces/nest_actix_application.rs` | implemented |
| `interfaces/nest-fastify-body-parser-options.interface.ts` | `nest/src/platform_actix/interfaces/nest_actix_body_parser_options.rs` | implemented |
| `interfaces/external/fastify-static-options.interface.ts` | `nest/src/platform_actix/interfaces/external/actix_static_options.rs` | implemented |
| `interfaces/external/fastify-view-options.interface.ts` | `nest/src/platform_actix/interfaces/external/actix_view_options.rs` | implemented |
| `interfaces/external/index.ts` | `nest/src/platform_actix/interfaces/external/mod.rs` | partial |

## Non-Runtime Package Files

| Upstream file | Rust path | Status |
| --- | --- | --- |
| `platform-express/Readme.md` | `docs/PLATFORMS_AND_TRANSPORTS.md` | partial |
| `platform-express/package.json` | `nest/Cargo.toml` | partial |
| `platform-express/tsconfig.json` | `nest/Cargo.toml` | not-runtime |
| `platform-express/tsconfig.build.json` | `nest/Cargo.toml` | not-runtime |
| `platform-express/test/tsconfig.json` | `nest/Cargo.toml` | not-runtime |
| `platform-fastify/Readme.md` | `docs/PLATFORMS_AND_TRANSPORTS.md` | partial |
| `platform-fastify/package.json` | `nest/Cargo.toml` | partial |
| `platform-fastify/tsconfig.json` | `nest/Cargo.toml` | not-runtime |
| `platform-fastify/tsconfig.build.json` | `nest/Cargo.toml` | not-runtime |
| `platform-fastify/test/tsconfig.json` | `nest/Cargo.toml` | not-runtime |

## Upstream Test Manifest

| Upstream test file | Rust path | Status |
| --- | --- | --- |
| `platform-express/test/adapters/express-adapter.spec.ts` | `nest/tests/platform_axum_parity.rs` | implemented |
| `platform-express/test/adapters/utils/get-body-parser-options.util.spec.ts` | `nest/tests/platform_axum_parity.rs` | implemented |
| `platform-express/test/multer/interceptors/any-files.interceptor.spec.ts` | `nest/tests/platform_axum_parity.rs` | implemented |
| `platform-express/test/multer/interceptors/file-fields.interceptor.spec.ts` | `nest/tests/platform_axum_parity.rs` | implemented |
| `platform-express/test/multer/interceptors/file.interceptor.spec.ts` | `nest/tests/platform_axum_parity.rs` | implemented |
| `platform-express/test/multer/interceptors/files.interceptor.spec.ts` | `nest/tests/platform_axum_parity.rs` | implemented |
| `platform-express/test/multer/interceptors/no-files.inteceptor.spec.ts` | `nest/tests/platform_axum_parity.rs` | implemented |
| `platform-express/test/multer/multer/multer.module.spec.ts` | `nest/tests/platform_axum_parity.rs` | implemented |
| `platform-express/test/multer/multer/multer.utils.spec.ts` | `nest/tests/platform_axum_parity.rs` | implemented |
| `platform-express/test/tsconfig.json` | `nest/Cargo.toml` | not-runtime |
| `platform-fastify/test/decorators/router-config.decorator.spec.ts` | `nest/src/platform_actix/decorators/route_config.rs` | implemented |
| `platform-fastify/test/decorators/router-constraints.decorator.spec.ts` | `nest/src/platform_actix/decorators/route_constraints.rs` | implemented |
| `platform-fastify/test/decorators/router-schema.decorator.spec.ts` | `nest/src/platform_actix/decorators/route_schema.rs` | implemented |
| `platform-fastify/test/tsconfig.json` | `nest/Cargo.toml` | not-runtime |

Baseline note: at upstream commit `1bd5129a374b9f2613088679c3a4a49eec066505`, `packages/platform-fastify/test/**` contains the three decorator specs listed above plus `tsconfig.json`. There are no upstream `platform-fastify/test/adapters/**` specs in this checkout.

The runtime upstream specs under `platform-express/test/**` are now represented file-by-file in `nest/tests/platform_axum_parity.rs`; `tsconfig.json` is tracked as non-runtime Cargo metadata. Existing Rust tests in `nest/src/platform_actix/**`, `nest/tests/scaffold_integration.rs`, and `nest/tests/platform_axum_parity.rs` cover route registration, lifecycle state, body parser selection, raw body parser option injection, CORS, versioning, static file config, Axum application operation records converted from upstream, Actix-backed metadata/options/middleware decisions, Multer module metadata, Multer transformException mappings, and multipart limit metadata.

Fastify appears here only as the upstream package being mapped. The Rust runtime direction for that package is `platform_actix`.

## Recently Covered

- `platform-express/adapters/express-adapter.ts` -> `nest/src/platform_axum/adapters/axum_adapter.rs`: relocated Axum adapter config/plan decisions, Axum reply/header semantics converted from upstream, parser middleware state, and response decision records out of the root module.
- `platform-express/interfaces/nest-express-application.interface.ts` -> `nest/src/platform_axum/interfaces/nest_axum_application_interface.rs`: added fluent operation records for `set`, `engine`, `enable`, `disable`, static assets, CORS, body parsers, views, and locals.
- `platform-express/adapters/utils/get-body-parser-options.util.ts` -> `nest/src/platform_axum/adapters/utils/get_body_parser_options_util.rs`: added raw-body verify option injection and raw body capture behavior.
- `platform-express/test/adapters/utils/get-body-parser-options.util.spec.ts` -> `nest/tests/platform_axum_parity.rs`: ported rawBody false/true option merging and raw-body parser assignment tests.
- `platform-express/test/adapters/express-adapter.spec.ts` -> `nest/tests/platform_axum_parity.rs`: ported default Axum parser registration and custom-parser idempotency coverage from upstream Express adapter tests.
- `platform-express/test/multer/interceptors/*.spec.ts` -> `nest/tests/platform_axum_parity.rs`: ported File, Files, FileFields, AnyFiles, and NoFiles interceptor metatype, upload-mode parameter, and transformed error cases.
- `platform-express/test/multer/multer/multer.module.spec.ts` -> `nest/tests/platform_axum_parity.rs`: ported register/registerAsync provider and export behavior to Axum Multer module records.
- `platform-express/test/multer/multer/multer.utils.spec.ts` -> `nest/tests/platform_axum_parity.rs`: ported transformException identity, Multer error, busboy error, and field suffix behavior.
- `platform-Axum/Multer/**` -> `nest/src/platform_axum/multer/**`: aligned Multer constants, module metadata, async provider branches, interceptor upload modes, shallow option spread, optional `preservePath`, file field validation, file-filter skip/error outcomes, and `transformException` identity/mapping behavior in file-level Rust modules.
- `platform-express/**` -> `nest/src/platform_axum/**`: root module now acts as an index/re-export surface while implementation lives under upstream-shaped adapter, interface, and Multer files.
- `platform-express/adapters/express-adapter.ts` listen lifecycle semantics -> `nest/src/platform_axum/adapters/axum_adapter.rs`: added Axum-facing `listen_live`/`AxumListenerLifecycle` with Tokio `TcpListener` bind, `local_addr`, graceful shutdown decision, and async wait handle.
- `platform-fastify/**` -> `nest/src/platform_actix/**`: mapped Fastify adapter semantics onto Actix Web, including route config/constraints/schema metadata, application/body-parser/static/view option records, adapter route option injection, version constraints, response/header semantics, and middleware decoded-prefix matching.
- `platform-fastify/test/decorators/**` -> `nest/src/platform_actix/decorators/**`: ported upstream decorator metadata tests to Actix, retaining comments that identify the platform-fastify source tests as mapped to Actix.
- `platform-fastify` adapter behavior -> `nest/src/platform_actix/adapters/actix_adapter.rs`: added Rust Actix parity tests for Fastify-style route param/wildcard conversion, router URL sanitization, pending middie middleware flush on init, and extended HTTP method recording.

## Highest Remaining Gaps

- Axum route decisions now build a live Axum/tower router and can bind a Tokio/Hyper listener; remaining Axum runtime gaps are full extractor/parser layers, static serving, CORS middleware depth, multipart storage, and richer lifecycle hooks.
- Actix route/static/view decisions can now be wired into live `actix_web::App` service configuration; remaining Actix runtime gaps are deeper request-body extraction, CORS wrapping at app construction, middleware execution, and full static serving option parity.
- Current upstream platform runtime/decorator test files in this checkout are represented in Rust; future upstream additions still need file-by-file parity.

