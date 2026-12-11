# Core Package Parity

Scope: upstream `nestjs-upstream/packages/core/**` to Rust crate paths under `nest/src/core/**`.

Status legend:

- `implemented`: core behavior is represented with Rust tests.
- `partial`: public shape or a Rust analogue exists, but upstream behavior is not complete.
- `missing`: no Rust counterpart yet.
- `not-runtime`: package metadata/docs/build config; tracked for parity but not compiled into Rust runtime.

## Runtime Source Manifest

| Upstream file | Rust path | Status |
| --- | --- | --- |
| `adapters/http-adapter.ts` | `nest/src/core/adapters/mod.rs` | partial |
| `adapters/index.ts` | `nest/src/core/adapters/mod.rs` | partial |
| `application-config.ts` | `nest/src/core/application_config.rs` | partial |
| `constants.ts` | `nest/src/core/mod.rs` | implemented |
| `discovery/discoverable-meta-host-collection.ts` | `nest/src/core/discovery/mod.rs` | implemented |
| `discovery/discovery-module.ts` | `nest/src/core/discovery/mod.rs` | implemented |
| `discovery/discovery-service.ts` | `nest/src/core/discovery/mod.rs` | implemented |
| `discovery/index.ts` | `nest/src/core/discovery/mod.rs` | partial |
| `errors/exception-handler.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/circular-dependency.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/index.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/invalid-class-module.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/invalid-class-scope.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/invalid-class.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/invalid-exception-filter.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/invalid-middleware-configuration.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/invalid-middleware.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/invalid-module.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/runtime.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/undefined-dependency.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/undefined-forwardref.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/undefined-module.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/unknown-dependencies.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/unknown-element.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/unknown-export.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/unknown-module.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions/unknown-request-mapping.exception.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/exceptions-zone.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `errors/messages.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `exceptions/base-exception-filter-context.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `exceptions/base-exception-filter.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `exceptions/exceptions-handler.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `exceptions/external-exception-filter-context.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `exceptions/external-exception-filter.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `exceptions/external-exceptions-handler.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `exceptions/index.ts` | `nest/src/core/exceptions/mod.rs` | implemented |
| `guards/constants.ts` | `nest/src/core/guards/mod.rs` | implemented |
| `guards/guards-consumer.ts` | `nest/src/core/guards/mod.rs` | implemented |
| `guards/guards-context-creator.ts` | `nest/src/core/guards/mod.rs` | implemented |
| `guards/index.ts` | `nest/src/core/guards/mod.rs` | partial |
| `helpers/application-ref-host.ts` | `nest/src/core/helpers/mod.rs` | implemented |
| `helpers/barrier.ts` | `nest/src/core/helpers/mod.rs` | implemented |
| `helpers/context-creator.ts` | `nest/src/core/helpers/mod.rs` | partial |
| `helpers/context-id-factory.ts` | `nest/src/core/helpers/mod.rs` | partial |
| `helpers/context-utils.ts` | `nest/src/core/helpers/mod.rs` | implemented |
| `helpers/execution-context-host.ts` | `nest/src/core/helpers/mod.rs` | partial |
| `helpers/external-context-creator.ts` | `nest/src/core/helpers/mod.rs` | partial |
| `helpers/external-proxy.ts` | `nest/src/core/helpers/mod.rs` | implemented |
| `helpers/get-class-scope.ts` | `nest/src/core/helpers/mod.rs` | implemented |
| `helpers/handler-metadata-storage.ts` | `nest/src/core/helpers/mod.rs` | implemented |
| `helpers/http-adapter-host.ts` | `nest/src/core/helpers/mod.rs` | implemented |
| `helpers/index.ts` | `nest/src/core/helpers/mod.rs` | partial |
| `helpers/interfaces/external-handler-metadata.interface.ts` | `nest/src/core/helpers/mod.rs` | implemented |
| `helpers/interfaces/index.ts` | `nest/src/core/helpers/mod.rs` | implemented |
| `helpers/interfaces/params-metadata.interface.ts` | `nest/src/core/helpers/mod.rs` | implemented |
| `helpers/is-durable.ts` | `nest/src/core/helpers/mod.rs` | implemented |
| `helpers/load-adapter.ts` | `nest/src/core/helpers/mod.rs` | implemented |
| `helpers/messages.ts` | `nest/src/core/helpers/mod.rs` | missing |
| `helpers/optional-require.ts` | `nest/src/core/helpers/mod.rs` | implemented |
| `helpers/rethrow.ts` | `nest/src/core/helpers/mod.rs` | implemented |
| `helpers/router-method-factory.ts` | `nest/src/core/helpers/mod.rs` | implemented |
| `hooks/before-app-shutdown.hook.ts` | `nest/src/core/hooks/mod.rs` | partial |
| `hooks/index.ts` | `nest/src/core/hooks/mod.rs` | partial |
| `hooks/on-app-bootstrap.hook.ts` | `nest/src/core/hooks/mod.rs` | partial |
| `hooks/on-app-shutdown.hook.ts` | `nest/src/core/hooks/mod.rs` | partial |
| `hooks/on-module-destroy.hook.ts` | `nest/src/core/hooks/mod.rs` | partial |
| `hooks/on-module-init.hook.ts` | `nest/src/core/hooks/mod.rs` | partial |
| `index.ts` | `nest/src/core/mod.rs` | partial |
| `injector/abstract-instance-resolver.ts` | `nest/src/core/injector/mod.rs` | partial |
| `injector/compiler.ts` | `nest/src/core/injector/mod.rs` | partial |
| `injector/constants.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/container.ts` | `nest/src/core/injector/mod.rs` | partial |
| `injector/helpers/provider-classifier.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/helpers/silent-logger.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/helpers/transient-instances.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/index.ts` | `nest/src/core/injector/mod.rs` | partial |
| `injector/injector.ts` | `nest/src/core/injector/mod.rs` | partial |
| `injector/inquirer/index.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/inquirer/inquirer-constants.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/inquirer/inquirer-providers.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/instance-links-host.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/instance-loader.ts` | `nest/src/core/injector/mod.rs` | partial |
| `injector/instance-wrapper.ts` | `nest/src/core/injector/mod.rs` | partial |
| `injector/internal-core-module/index.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/internal-core-module/internal-core-module-factory.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/internal-core-module/internal-core-module.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/internal-providers-storage.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/lazy-module-loader/lazy-module-loader-options.interface.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/lazy-module-loader/lazy-module-loader.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/module-ref.ts` | `nest/src/core/injector/mod.rs` | partial |
| `injector/module.ts` | `nest/src/core/injector/mod.rs` | partial |
| `injector/modules-container.ts` | `nest/src/core/injector/mod.rs` | partial |
| `injector/opaque-key-factory/by-reference-module-opaque-key-factory.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/opaque-key-factory/deep-hashed-module-opaque-key-factory.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/opaque-key-factory/interfaces/module-opaque-key-factory.interface.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/settlement-signal.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/topology-tree/topology-tree.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `injector/topology-tree/tree-node.ts` | `nest/src/core/injector/mod.rs` | implemented |
| `inspector/deterministic-uuid-registry.ts` | `nest/src/core/inspector/mod.rs` | implemented |
| `inspector/graph-inspector.ts` | `nest/src/core/inspector/mod.rs` | partial |
| `inspector/index.ts` | `nest/src/core/inspector/mod.rs` | partial |
| `inspector/initialize-on-preview.allowlist.ts` | `nest/src/core/inspector/mod.rs` | implemented |
| `inspector/interfaces/edge.interface.ts` | `nest/src/core/inspector/mod.rs` | implemented |
| `inspector/interfaces/enhancer-metadata-cache-entry.interface.ts` | `nest/src/core/inspector/mod.rs` | implemented |
| `inspector/interfaces/entrypoint.interface.ts` | `nest/src/core/inspector/mod.rs` | implemented |
| `inspector/interfaces/extras.interface.ts` | `nest/src/core/inspector/mod.rs` | implemented |
| `inspector/interfaces/node.interface.ts` | `nest/src/core/inspector/mod.rs` | implemented |
| `inspector/interfaces/serialized-graph-json.interface.ts` | `nest/src/core/inspector/mod.rs` | implemented |
| `inspector/interfaces/serialized-graph-metadata.interface.ts` | `nest/src/core/inspector/mod.rs` | implemented |
| `inspector/noop-graph-inspector.ts` | `nest/src/core/inspector/mod.rs` | partial |
| `inspector/partial-graph.host.ts` | `nest/src/core/inspector/mod.rs` | implemented |
| `inspector/serialized-graph.ts` | `nest/src/core/inspector/mod.rs` | partial |
| `inspector/uuid-factory.ts` | `nest/src/core/inspector/mod.rs` | implemented |
| `interfaces/module-definition.interface.ts` | `nest/src/core/mod.rs` | missing |
| `interfaces/module-override.interface.ts` | `nest/src/core/mod.rs` | missing |
| `interceptors/index.ts` | `nest/src/core/interceptors/mod.rs` | partial |
| `interceptors/interceptors-consumer.ts` | `nest/src/core/interceptors/mod.rs` | partial |
| `interceptors/interceptors-context-creator.ts` | `nest/src/core/interceptors/mod.rs` | partial |
| `metadata-scanner.ts` | `nest/src/core/metadata.rs` | partial |
| `middleware/builder.ts` | `nest/src/core/middleware/mod.rs` | partial |
| `middleware/container.ts` | `nest/src/core/middleware/mod.rs` | partial |
| `middleware/index.ts` | `nest/src/core/middleware/mod.rs` | partial |
| `middleware/middleware-module.ts` | `nest/src/core/middleware/mod.rs` | partial |
| `middleware/resolver.ts` | `nest/src/core/middleware/mod.rs` | partial |
| `middleware/route-info-path-extractor.ts` | `nest/src/core/middleware/mod.rs` | implemented |
| `middleware/routes-mapper.ts` | `nest/src/core/middleware/mod.rs` | implemented |
| `middleware/utils.ts` | `nest/src/core/middleware/mod.rs` | implemented |
| `nest-application-context.ts` | `nest/src/core/nest_application_context.rs` | partial |
| `nest-application.ts` | `nest/src/core/nest_application.rs` | partial |
| `nest-factory.ts` | `nest/src/core/nest_factory.rs` | partial |
| `pipes/index.ts` | `nest/src/core/pipes/mod.rs` | partial |
| `pipes/params-token-factory.ts` | `nest/src/core/pipes/mod.rs` | implemented |
| `pipes/pipes-consumer.ts` | `nest/src/core/pipes/mod.rs` | implemented |
| `pipes/pipes-context-creator.ts` | `nest/src/core/pipes/mod.rs` | implemented |
| `repl/assign-to-object.util.ts` | `nest/src/core/repl/mod.rs` | implemented |
| `repl/constants.ts` | `nest/src/core/repl/mod.rs` | implemented |
| `repl/index.ts` | `nest/src/core/repl/mod.rs` | partial |
| `repl/native-functions/debug-repl-fn.ts` | `nest/src/core/repl/mod.rs` | implemented |
| `repl/native-functions/get-repl-fn.ts` | `nest/src/core/repl/mod.rs` | implemented |
| `repl/native-functions/help-repl-fn.ts` | `nest/src/core/repl/mod.rs` | implemented |
| `repl/native-functions/index.ts` | `nest/src/core/repl/mod.rs` | implemented |
| `repl/native-functions/methods-repl-fn.ts` | `nest/src/core/repl/mod.rs` | implemented |
| `repl/native-functions/resolve-repl-fn.ts` | `nest/src/core/repl/mod.rs` | implemented |
| `repl/native-functions/select-relp-fn.ts` | `nest/src/core/repl/mod.rs` | implemented |
| `repl/repl-context.ts` | `nest/src/core/repl/mod.rs` | partial |
| `repl/repl-function.ts` | `nest/src/core/repl/mod.rs` | implemented |
| `repl/repl.interfaces.ts` | `nest/src/core/repl/mod.rs` | implemented |
| `repl/repl-logger.ts` | `nest/src/core/repl/mod.rs` | implemented |
| `repl/repl-native-commands.ts` | `nest/src/core/repl/mod.rs` | implemented |
| `repl/repl.ts` | `nest/src/core/repl/mod.rs` | implemented |
| `router/index.ts` | `nest/src/core/router/mod.rs` | partial |
| `router/interfaces/exceptions-filter.interface.ts` | `nest/src/core/router/mod.rs` | implemented |
| `router/interfaces/exclude-route-metadata.interface.ts` | `nest/src/core/router/mod.rs` | implemented |
| `router/interfaces/index.ts` | `nest/src/core/router/mod.rs` | implemented |
| `router/interfaces/resolver.interface.ts` | `nest/src/core/router/mod.rs` | implemented |
| `router/interfaces/route-params-factory.interface.ts` | `nest/src/core/router/mod.rs` | implemented |
| `router/interfaces/route-path-metadata.interface.ts` | `nest/src/core/router/mod.rs` | partial |
| `router/interfaces/routes.interface.ts` | `nest/src/core/router/mod.rs` | implemented |
| `router/legacy-route-converter.ts` | `nest/src/core/router/mod.rs` | implemented |
| `router/paths-explorer.ts` | `nest/src/core/router/mod.rs` | partial |
| `router/request/index.ts` | `nest/src/core/router/mod.rs` | implemented |
| `router/request/request-constants.ts` | `nest/src/core/router/mod.rs` | implemented |
| `router/request/request-providers.ts` | `nest/src/core/router/mod.rs` | implemented |
| `router/route-params-factory.ts` | `nest/src/core/router/mod.rs` | missing |
| `router/route-path-factory.ts` | `nest/src/core/router/mod.rs` | partial |
| `router/router-exception-filters.ts` | `nest/src/core/router/mod.rs` | missing |
| `router/router-execution-context.ts` | `nest/src/core/router/mod.rs` | partial |
| `router/router-explorer.ts` | `nest/src/core/router/mod.rs` | partial |
| `router/router-module.ts` | `nest/src/core/router/mod.rs` | partial |
| `router/router-proxy.ts` | `nest/src/core/router/mod.rs` | implemented |
| `router/router-response-controller.ts` | `nest/src/core/router/mod.rs` | implemented |
| `router/routes-resolver.ts` | `nest/src/core/router/mod.rs` | partial |
| `router/sse-stream.ts` | `nest/src/core/router/mod.rs` | implemented |
| `router/utils/exclude-route.util.ts` | `nest/src/core/router/mod.rs` | implemented |
| `router/utils/flatten-route-paths.util.ts` | `nest/src/core/router/mod.rs` | implemented |
| `router/utils/index.ts` | `nest/src/core/router/mod.rs` | missing |
| `scanner.ts` | `nest/src/core/scanner.rs` | partial |
| `services/index.ts` | `nest/src/core/services/mod.rs` | implemented |
| `services/reflector.service.ts` | `nest/src/core/services/reflector_service.rs` | implemented |

## Non-Runtime Package Files

| Upstream file | Rust path | Status |
| --- | --- | --- |
| `Readme.md` | `nest/README.md` | partial |
| `PACKAGE.md` | `docs/PARITY_CORE.md` | not-runtime |
| `package.json` | `nest/Cargo.toml` | partial |
| `tsconfig.json` | `nest/Cargo.toml` | not-runtime |
| `tsconfig.build.json` | `nest/Cargo.toml` | not-runtime |

## Upstream Test Manifest

Upstream `packages/core/test/**` has not been ported file-by-file yet. Existing inline Rust tests cover selected slices in application config, router path creation, metadata scanning, injector scaffolding, and the newly ported legacy route converter. Full test parity remains tracked by `TASKS.md`.

## Recently Covered

- `injector/constants.ts`, `instance-links-host.ts`, `opaque-key-factory/**`, `lazy-module-loader/**`, `internal-core-module/**`, and `internal-providers-storage.ts` -> `nest/src/core/injector/mod.rs`: added static context constants, token-to-module instance links with `each` and module-scoped lookup, SHA-256 deep/reference opaque module key factories with safe stringification, lazy module registration/reuse with logger suppression, internal core dynamic provider registration/factory metadata, adapter storage, and Rust tests.
- `injector/helpers/provider-classifier.ts`, `silent-logger.ts`, `transient-instances.ts`, `inquirer/**`, `settlement-signal.ts`, and `topology-tree/**` -> `nest/src/core/injector/mod.rs`: added provider variant classifiers, no-op logger service, static transient/non-transient filtering, transient `INQUIRER` factory provider metadata, settlement cycle state, topology tree traversal/relinking/cycle avoidance, and Rust tests.
- `router/legacy-route-converter.ts` -> `nest/src/core/router/mod.rs`: added `LegacyRouteConverter`, `LegacyRouteConversion`, conversion for `(.*)`, `*`, `+`, middle wildcard segments, warning/error message generation, and Rust tests.
- `constants.ts`, `guards/**`, `pipes/**`, and REPL stale files -> `nest/src/core/mod.rs`, `nest/src/core/guards/mod.rs`, `nest/src/core/pipes/mod.rs`, `nest/src/core/repl/mod.rs`: added core messages and enhancer token mapping, forbidden guard message, guard result/context creation and module/global request-scoped resolution analogues, route param token exchange plus sequential metadata-aware pipe application and pipe resolution, REPL function definitions/logger filtering/default help command/bootstrap/native-function index behavior, and Rust tests.
- `router/utils/exclude-route.util.ts` -> `nest/src/core/router/mod.rs`: added `ExcludeRouteMetadata`, method-all matching including the legacy `-1` analogue, leading-slash normalization, route exclusion checks, and Rust tests.
- `router/utils/flatten-route-paths.util.ts` -> `nest/src/core/router/mod.rs`: added route tree flattening with nested path normalization, module children handling, and Rust tests.
- `errors/**` and `exceptions/**` -> `nest/src/core/exceptions/mod.rs`: added upstream message builders, RuntimeException-style variants, HTTP/unknown base filter response shaping, custom exception filter metadata dispatch, external filter rethrow/result behavior, exception-handler capture, exceptions-zone teardown/log-flush outcome, and Rust tests.
- `application-config.ts`, `middleware/route-info-path-extractor.ts`, `injector/modules-container.ts`, `injector/module-ref.ts`, `injector/abstract-instance-resolver.ts`, and `router/request/**` -> `nest/src/core/application_config.rs`, `nest/src/core/middleware/mod.rs`, `nest/src/core/injector/mod.rs`, and `nest/src/core/router/mod.rs`: added global prefix options, io adapter/versioning storage with default-version dedupe, request-scoped global enhancer wrapper storage, middleware path extraction from application config, modules container application ids/RPC target registry/get-by-id behavior, static `ModuleRef` lookup with invalid-scope rejection, introspection, per-module wrapper scope preservation, router request constants/request-scoped noop provider metadata, and Rust tests.
- `services/reflector.service.ts`, `helpers/interfaces/*`, and `router/interfaces/*` -> `nest/src/core/services/reflector_service.rs`, `nest/src/core/helpers/mod.rs`, and `nest/src/core/router/mod.rs`: added `Reflector` decorator key/transform/get/getAll/getAllAndMerge/getAllAndOverride behavior, helper metadata records, router resolver/filter/routes/route-param interface traits, and Rust tests.

## Highest Remaining Gaps

- Injector internals still needing deeper parity: full `injector.ts`, `instance-wrapper.ts`, `instance-loader.ts`, `module-ref.ts`, `module.ts`, `container.ts`, `compiler.ts`, and `abstract-instance-resolver.ts` behavior beyond the Rust analogues already present.
- Router request pipeline still needing deeper live integration: exception filters/execution context/explorer/module/resolver behavior beyond current Rust records and helpers.
- Middleware route module/resolver registration behavior beyond path extraction and route mapping.
- REPL application context integration remains a Rust metadata analogue rather than a live Node.js `repl` session.
- Full `Reflector` decorator integration with the broader Rust decorator metadata registry.

