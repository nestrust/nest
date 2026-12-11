# Platforms And Transports Status

Baseline upstream: `nestjs-upstream/` at NestJS commit recorded in `TASKS.md`.

Scope cua tai lieu nay: trang thai port cho HTTP platform adapters, WebSockets, va microservices transports. Fastify names below refer to upstream NestJS source paths only. The Rust target for upstream `packages/platform-fastify` is `nest::platform_actix`.

Quy uoc trang thai:

- `[x]` Da co code/test Rust cho contract hien tai.
- `[ ] @wip` Da co scaffold/decision records/metadata, nhung chua du live runtime parity.
- `[ ] @todo` Chua implemented trong Rust hoac can live backend that.

## 1. HTTP Adapter Boundary

- [x] Implement `nest::core::adapters::HttpAdapter` trait co `name`, `register_route`, `listen`, va `close`.
- [x] Co adapter conformance coverage qua `AxumAdapter`, `ActixAdapter`, va scaffold integration tests.
- [ ] @wip Mo rong boundary de gan hon upstream `AbstractHttpAdapter`.

Da co:

- `nest/src/core/adapters/mod.rs`: trait `HttpAdapter` va `HttpAdapterHost`.
- `nest/src/platform_axum/mod.rs`: `AxumAdapter` implements `HttpAdapter`.
- `nest/src/platform_actix/adapters/actix_adapter.rs`: `ActixAdapter` implements `HttpAdapter`.

Con thieu that:

- Full upstream-style lifecycle methods: `init`, `init_http_server`, `get_http_server`, `set_http_server`.
- Stable request/response wrapper API khong expose truc tiep web framework internals.
- Live middleware factory/error handler/not-found handler parity.

## 2. Default HTTP Adapter

- [x] Chon default adapter direction: `axum`/`tower`/`hyper` tren `tokio`.
- [x] Implement default Axum adapter decision surface.
- [ ] @todo Wire `NestFactory::create()` tuong duong su dung default adapter khi user khong truyen adapter.
- [x] Map route registry sang live Axum `tower::Service` router.
- [x] Gan live Axum router vao Tokio/Hyper server/listener lifecycle.

Da co:

- `AxumAdapterConfig` cho body parser, CORS, versioning, static files, upload, va shutdown/listen decisions.
- `AxumAdapter::application_plan()` record routes, tower layers, body parser, CORS, version matcher, static file, multipart, va listen/close state.
- `AxumAdapter::listen_live()` va `AxumListenerLifecycle` bind `TcpListener`, expose `local_addr`, record shutdown decision, va wait async cho server task.
- Tests cover route registration, lifecycle state, parser selection, raw body option injection, CORS, versioning, static config, va multipart limit metadata.

Con thieu that:

- Force-close connection policy beyond graceful shutdown signalling.
- `setOnRequestHook` / `setOnResponseHook` equivalent runtime hooks.

## 3. Axum Parity From Upstream HTTP

- [x] Lap plan parity cho upstream `platform-express`.
- [x] Port Axum application operation records converted from upstream.
- [x] Port body parser option merging/raw-body verify behavior.
- [x] Port Multer module/interceptor metadata, option merging, validation, and error transform behavior.
- [x] Wire Axum records converted from upstream into live Axum/tower router behavior.

Da co:

- Request/response helper decisions: status/reply/end/render/redirect/header helpers.
- Static asset config records.
- CORS config records.
- Body parser records for JSON, urlencoded, text, raw, raw-body preservation option.
- Multer-style module registration, async options, interceptor modes, file field validation, limits, filter skip/error cases, and transformed exceptions.
- Ported upstream tests in `nest/tests/platform_axum_parity.rs` for body parser options and Multer interceptors.

Con thieu that:

- Full request extractor/parser pipeline beyond typed runtime decisions.
- Actual Axum extractor/custom parser layer.
- Real multipart extraction/storage backends.
- Force-close policy and richer lifecycle hooks beyond current Tokio/Hyper graceful shutdown path.

## 4. Fastify Parity Mapped To Actix

- [x] Lap plan parity cho upstream `platform-fastify` mapped to `platform_actix`.
- [x] Add Actix Web-backed adapter surface using `actix-web` types where useful.
- [x] Port route config/constraints/schema metadata.
- [x] Port application/body-parser/static/view option records.
- [x] Port adapter route option injection, version constraints, response/header semantics, and middleware decoded-prefix matching.
- [x] Wire recorded route/static/view decisions into live `actix_web::App` service configuration.

Da co:

- `ActixAdapter`, `ActixInstanceState`, registered routes, plugin registrations, content type parser records, CORS/static/view records, and listen options.
- `RouteConfig`, `RouteConstraints`, `RouteSchema` metadata and upstream decorator tests.
- Actix request/response state helpers, streamable file response rules, headers-sent checks, and request inspectors.
- `ActixMiddie` compatibility records for middleware matching/path normalization.

Con thieu that:

- Full Actix request body extraction and handler injection equivalent.
- Actix CORS wrapping and middleware execution parity at app construction.
- Schema validation/OpenAPI role decision beyond adapter metadata.
- Full static serving option parity.

## 5. Body Parsing, CORS, Versioning, Static Files

- [x] Cross-adapter option/decision models exist.
- [ ] @wip Live extractor/backend wiring is incomplete.

Da co:

- Body parser option records for Axum and Actix surfaces.
- Raw-body capture option behavior in Axum parity helpers.
- CORS option records, tower layer decisions, and Axum `CorsLayer` conversion.
- Versioning values/config and Actix header/media/custom constraint derivation.
- Static file option records for Axum and Actix surfaces; Axum static routes can use `tower-http::ServeDir`.

Con thieu that:

- Full body extraction and parser error mapping during live HTTP requests.
- Deeper CORS edge-case parity for preflight, credentials, wildcard/denied origins, and global prefix cases.
- Live URI/header/media/custom route selection against real requests.
- Actix static file serving backend parity with `actix-files`.

## 6. Upload And Multipart

- [x] Multer concept model exists for module registration, async registration, interceptors, options, limits, file filters, and error normalization.
- [x] Uploaded file/form metadata structs exist for recorded multipart forms.
- [ ] @wip Real multipart runtime extraction/storage is not implemented.

Da co:

- `MulterOptions`, `MulterLimits`, `MulterField`, `MultipartFormMetadata`, `UploadedFileMetadata`.
- Interceptor plans for single file, array files, fields, any file, and no files.
- Validation for field count, file count, file size, part count, unexpected field, missing field name, and filter skip/error outcomes.

Con thieu that:

- Live multipart extraction before route handler execution.
- Memory/disk storage engines and safe path handling.
- Decorator/proc-macro binding into route params beyond metadata.

## 7. WebSockets Status

- [x] Gateway metadata model exists.
- [x] Subscribe message metadata, gateway hook traits, socket containers, and metadata explorer exist.
- [x] `WebSocketAdapter` trait and platform `ws`/Socket.IO compatibility surfaces exist.
- [x] WebSocket context creator, proxy, params factory, and exception filters have Rust tests.
- [ ] @wip Live network server integration remains limited to adapter records/skeletons.

Con thieu that:

- Full live websocket backend execution with Hyper/Axum integration.
- Remaining upstream websocket/platform tests added in future upstream baselines.
- Final Socket.IO ecosystem decision for production backend compatibility.

## 8. Microservices Status

- [x] Transport enum, pattern metadata, packet types, client proxy abstraction, server abstraction, serializers/deserializers, and RPC context/filter/params surfaces exist.
- [x] TCP transport has in-memory/client-server behavior and tests.
- [x] Redis, NATS, MQTT, Kafka, RMQ, and gRPC option/client/server skeletons plus packet/context/serializer helpers exist.
- [ ] @wip Broker/gRPC transports are not wired to real external network clients.

Con thieu that:

- Real Redis/NATS/MQTT/Kafka/RMQ/gRPC backend clients/servers behind feature gates.
- Integration tests that require external broker services.
- Dynamic proto loading limitations and gRPC runtime backend decision.

## 9. Test Matrix

- [x] Rust tests cover current Axum/Actix platform records and selected upstream platform adapter tests.
- [x] Rust tests cover current WebSocket metadata/adapters/context surfaces.
- [x] Rust tests cover current microservices metadata/client/server/transport skeleton surfaces.
- [x] Port current upstream runtime adapter tests from `packages/platform-express/test`.
- [x] Port current upstream decorator tests from `packages/platform-fastify/test` into `platform_actix` tests.
- [x] Port current upstream websocket tests from `packages/websockets/test`, `platform-ws`, and `platform-socket.io` covered by Rust parity tests.
- [ ] @todo Port remaining microservices tests from `packages/microservices/test`.

Priority:

1. Real body/CORS/static/multipart backends.
2. Full Actix request extraction, CORS wrapping, middleware execution, and static serving.
3. Live websocket backend integration.
4. Broker/gRPC transports behind optional features and integration environment.

