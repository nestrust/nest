# Common Package Parity

Scope: upstream `nestjs-upstream/packages/common/**` to Rust crate paths under `nest/src/common/**`.

Status legend:

- `implemented`: core behavior is represented with Rust tests.
- `partial`: public shape or a Rust analogue exists, but upstream behavior is not complete.
- `missing`: no Rust counterpart yet.

## Runtime Source Manifest

| Upstream file | Rust path | Status |
| --- | --- | --- |
| `constants.ts` | `nest/src/common/constants.rs` | partial |
| `index.ts` | `nest/src/common/mod.rs` | partial |
| `decorators/core/apply-decorators.ts` | `nest/src/common/decorators/mod.rs` | implemented |
| `decorators/core/bind.decorator.ts` | `nest/src/common/decorators/mod.rs` | implemented |
| `decorators/core/catch.decorator.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/core/controller.decorator.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/core/dependencies.decorator.ts` | `nest/src/common/decorators/mod.rs` | implemented |
| `decorators/core/exception-filters.decorator.ts` | `nest/src/common/decorators/mod.rs` | implemented |
| `decorators/core/index.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/core/inject.decorator.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/core/injectable.decorator.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/core/optional.decorator.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/core/set-metadata.decorator.ts` | `nest/src/common/decorators/mod.rs` | implemented |
| `decorators/core/use-guards.decorator.ts` | `nest/src/common/decorators/mod.rs` | implemented |
| `decorators/core/use-interceptors.decorator.ts` | `nest/src/common/decorators/mod.rs` | implemented |
| `decorators/core/use-pipes.decorator.ts` | `nest/src/common/decorators/mod.rs` | implemented |
| `decorators/core/version.decorator.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/http/create-route-param-metadata.decorator.ts` | `nest/src/common/decorators/mod.rs` | implemented |
| `decorators/http/header.decorator.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/http/http-code.decorator.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/http/index.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/http/redirect.decorator.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/http/render.decorator.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/http/request-mapping.decorator.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/http/route-params.decorator.ts` | `nest/src/common/decorators/mod.rs` | implemented |
| `decorators/http/sse.decorator.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/index.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/modules/global.decorator.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/modules/index.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `decorators/modules/module.decorator.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `enums/http-status.enum.ts` | `nest/src/common/enums/mod.rs` | implemented |
| `enums/index.ts` | `nest/src/common/enums/mod.rs` | implemented |
| `enums/request-method.enum.ts` | `nest/src/common/enums/mod.rs` | implemented |
| `enums/route-paramtypes.enum.ts` | `nest/src/common/enums/mod.rs` | implemented |
| `enums/shutdown-signal.enum.ts` | `nest/src/common/enums/mod.rs` | implemented |
| `enums/version-type.enum.ts` | `nest/src/common/enums/mod.rs` | implemented |
| `exceptions/bad-gateway.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/bad-request.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/conflict.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/forbidden.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/gateway-timeout.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/gone.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/http.exception.ts` | `nest/src/common/exceptions/mod.rs` | partial |
| `exceptions/http-version-not-supported.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/im-a-teapot.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/index.ts` | `nest/src/common/exceptions/mod.rs` | partial |
| `exceptions/internal-server-error.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/intrinsic.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/method-not-allowed.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/misdirected.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/not-acceptable.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/not-found.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/not-implemented.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/payload-too-large.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/precondition-failed.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/request-timeout.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/service-unavailable.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/unauthorized.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/unprocessable-entity.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `exceptions/unsupported-media-type.exception.ts` | `nest/src/common/exceptions/mod.rs` | implemented |
| `file-stream/index.ts` | `nest/src/common/file_stream/mod.rs` | partial |
| `file-stream/interfaces/index.ts` | `nest/src/common/file_stream/mod.rs` | partial |
| `file-stream/interfaces/streamable-handler-response.interface.ts` | `nest/src/common/file_stream/mod.rs` | implemented |
| `file-stream/interfaces/streamable-options.interface.ts` | `nest/src/common/file_stream/mod.rs` | partial |
| `file-stream/streamable-file.ts` | `nest/src/common/file_stream/mod.rs` | partial |
| `interfaces/abstract.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/controllers/controller.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/controllers/controller-metadata.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/controllers/index.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/exceptions/exception-filter.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/exceptions/exception-filter-metadata.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/exceptions/index.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/exceptions/rpc-exception-filter.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/exceptions/rpc-exception-filter-metadata.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/exceptions/ws-exception-filter.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/external/class-transform-options.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/external/cors-options.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/external/https-options.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/external/transformer-package.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/external/validation-error.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/external/validator-options.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/external/validator-package.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/features/arguments-host.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/features/can-activate.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/features/custom-route-param-factory.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/features/execution-context.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/features/nest-interceptor.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/features/paramtype.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/features/pipe-transform.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/global-prefix-options.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/hooks/before-application-shutdown.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/hooks/index.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/hooks/on-application-bootstrap.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/hooks/on-application-shutdown.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/hooks/on-destroy.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/hooks/on-init.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/http/http-exception-body.interface.ts` | `nest/src/common/exceptions/mod.rs` | partial |
| `interfaces/http/http-redirect-response.interface.ts` | `nest/src/common/decorators/mod.rs` | partial |
| `interfaces/http/http-server.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/http/index.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/http/message-event.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/http/raw-body-request.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/index.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/injectable.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/microservices/nest-hybrid-application-options.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/microservices/nest-microservice-options.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/middleware/index.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/middleware/middleware-config-proxy.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/middleware/middleware-configuration.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/middleware/middleware-consumer.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/middleware/nest-middleware.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/modules/dynamic-module.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/modules/forward-reference.interface.ts` | `nest/src/common/utils/mod.rs` | partial |
| `interfaces/modules/index.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/modules/injection-token.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/modules/introspection-result.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/modules/module-metadata.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/modules/nest-module.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/modules/optional-factory-dependency.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/modules/provider.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/nest-application.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/nest-application-context.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/nest-application-context-options.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/nest-application-options.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/nest-microservice.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/scope-options.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/shutdown-hooks-options.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/type.interface.ts` | `nest/src/common/interfaces/mod.rs` | partial |
| `interfaces/version-options.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `interfaces/websockets/web-socket-adapter.interface.ts` | `nest/src/common/interfaces/mod.rs` | implemented |
| `module-utils/configurable-module.builder.ts` | `nest/src/common/module_utils/mod.rs` | implemented |
| `module-utils/constants.ts` | `nest/src/common/module_utils/mod.rs` | implemented |
| `module-utils/index.ts` | `nest/src/common/module_utils/mod.rs` | implemented |
| `module-utils/interfaces/configurable-module-async-options.interface.ts` | `nest/src/common/module_utils/mod.rs` | implemented |
| `module-utils/interfaces/configurable-module-cls.interface.ts` | `nest/src/common/module_utils/mod.rs` | implemented |
| `module-utils/interfaces/configurable-module-host.interface.ts` | `nest/src/common/module_utils/mod.rs` | implemented |
| `module-utils/interfaces/index.ts` | `nest/src/common/module_utils/mod.rs` | partial |
| `module-utils/utils/generate-options-injection-token.util.ts` | `nest/src/common/module_utils/mod.rs` | implemented |
| `module-utils/utils/get-injection-providers.util.ts` | `nest/src/common/module_utils/mod.rs` | implemented |
| `module-utils/utils/index.ts` | `nest/src/common/module_utils/mod.rs` | implemented |
| `pipes/default-value.pipe.ts` | `nest/src/common/pipes/mod.rs` | partial |
| `pipes/file/file-type.validator.ts` | `nest/src/common/pipes/mod.rs` | implemented |
| `pipes/file/file-validator.interface.ts` | `nest/src/common/pipes/mod.rs` | implemented |
| `pipes/file/file-validator-context.interface.ts` | `nest/src/common/pipes/mod.rs` | implemented |
| `pipes/file/index.ts` | `nest/src/common/pipes/mod.rs` | implemented |
| `pipes/file/interfaces/file.interface.ts` | `nest/src/common/pipes/mod.rs` | implemented |
| `pipes/file/interfaces/index.ts` | `nest/src/common/pipes/mod.rs` | implemented |
| `pipes/file/max-file-size.validator.ts` | `nest/src/common/pipes/mod.rs` | implemented |
| `pipes/file/parse-file-options.interface.ts` | `nest/src/common/pipes/mod.rs` | implemented |
| `pipes/file/parse-file-pipe.builder.ts` | `nest/src/common/pipes/mod.rs` | implemented |
| `pipes/file/parse-file.pipe.ts` | `nest/src/common/pipes/mod.rs` | implemented |
| `pipes/index.ts` | `nest/src/common/pipes/mod.rs` | partial |
| `pipes/parse-array.pipe.ts` | `nest/src/common/pipes/mod.rs` | partial |
| `pipes/parse-bool.pipe.ts` | `nest/src/common/pipes/mod.rs` | partial |
| `pipes/parse-date.pipe.ts` | `nest/src/common/pipes/mod.rs` | partial |
| `pipes/parse-enum.pipe.ts` | `nest/src/common/pipes/mod.rs` | partial |
| `pipes/parse-float.pipe.ts` | `nest/src/common/pipes/mod.rs` | partial |
| `pipes/parse-int.pipe.ts` | `nest/src/common/pipes/mod.rs` | partial |
| `pipes/parse-uuid.pipe.ts` | `nest/src/common/pipes/mod.rs` | partial |
| `pipes/validation.pipe.ts` | `nest/src/common/pipes/mod.rs` | partial |
| `serializer/class-serializer.constants.ts` | `nest/src/common/serializer/mod.rs` | implemented |
| `serializer/class-serializer.interceptor.ts` | `nest/src/common/serializer/mod.rs` | partial |
| `serializer/class-serializer.interfaces.ts` | `nest/src/common/serializer/mod.rs` | partial |
| `serializer/decorators/index.ts` | `nest/src/common/serializer/decorators/mod.rs` | partial |
| `serializer/decorators/serialize-options.decorator.ts` | `nest/src/common/serializer/mod.rs` | implemented |
| `serializer/index.ts` | `nest/src/common/serializer/mod.rs` | partial |
| `services/console-logger.service.ts` | `nest/src/common/services/mod.rs` | implemented |
| `services/index.ts` | `nest/src/common/services/mod.rs` | implemented |
| `services/logger.service.ts` | `nest/src/common/services/mod.rs` | implemented |
| `services/utils/filter-log-levels.util.ts` | `nest/src/common/services/mod.rs` | implemented |
| `services/utils/index.ts` | `nest/src/common/services/mod.rs` | implemented |
| `services/utils/is-log-level-enabled.util.ts` | `nest/src/common/services/mod.rs` | implemented |
| `services/utils/is-log-level.util.ts` | `nest/src/common/services/mod.rs` | implemented |
| `utils/assign-custom-metadata.util.ts` | `nest/src/common/utils/mod.rs` | implemented |
| `utils/cli-colors.util.ts` | `nest/src/common/utils/mod.rs` | implemented |
| `utils/extend-metadata.util.ts` | `nest/src/common/utils/mod.rs` | implemented |
| `utils/forward-ref.util.ts` | `nest/src/common/utils/mod.rs` | implemented |
| `utils/http-error-by-code.util.ts` | `nest/src/common/utils/mod.rs` | implemented |
| `utils/index.ts` | `nest/src/common/utils/mod.rs` | partial |
| `utils/load-package.util.ts` | `nest/src/common/utils/load_package_util.rs` | implemented |
| `utils/merge-with-values.util.ts` | `nest/src/common/utils/mod.rs` | implemented |
| `utils/random-string-generator.util.ts` | `nest/src/common/utils/mod.rs` | implemented |
| `utils/select-exception-filter-metadata.util.ts` | `nest/src/common/utils/mod.rs` | implemented |
| `utils/shared.utils.ts` | `nest/src/common/utils/mod.rs` | implemented |
| `utils/validate-each.util.ts` | `nest/src/common/utils/mod.rs` | implemented |
| `utils/validate-module-keys.util.ts` | `nest/src/common/utils/mod.rs` | implemented |

## Upstream Tests, Docs, And Package Metadata

Upstream `test/**` files map to inline Rust `#[cfg(test)]` tests in the Rust file named by the runtime source row above. Existing Rust tests cover enums, exceptions, decorator metadata builders, file stream basics, interfaces, module utils, pipes, serializer basics, and utils including the newly ported `load-package`, `validate-each`, and `validate-module-keys` behavior.

The following upstream non-runtime files have no direct Rust runtime path and are tracked as package/documentation metadata: `Readme.md`, `PACKAGE.md`, `package.json`, `tsconfig.json`, `tsconfig.build.json`, and `test/tsconfig.json`.

## Recently Covered

- `utils/load-package.util.ts` -> `nest/src/common/utils/load_package_util.rs`: added `load_package`, `LoadPackageError`, upstream missing-dependency message formatting, `PackageLoader` logging, logger flush behavior, and Rust tests for loader success plus missing dependency logging. Rust callers pass the package-specific loader closure instead of Node's dynamic `require()`.
- `utils/validate-each.util.ts` -> `nest/src/common/utils/mod.rs`: added `InvalidDecoratorItemException`, `validate_each`, and tests for the upstream context guard plus invalid item error.
- `utils/validate-module-keys.util.ts` -> `nest/src/common/utils/mod.rs`: added `MODULE_METADATA_KEYS`, `InvalidModuleConfigError`, `validate_module_keys`, and tests for accepted module keys plus invalid key errors.
- `services/**` -> `nest/src/common/services/mod.rs`: added log-level constants and utilities, `LoggerService`, `ConsoleLogger`, `Logger` facade buffering, and Rust tests for parser, threshold, context, and buffer behavior.
- `module-utils/**` -> `nest/src/common/module_utils/mod.rs`: added configurable module constants, generated options tokens, module-name token construction, sync/async configurable module definition creation, extras omission/extraction, transient module IDs, async options provider creation, type-proxy errors, and recursive injection-provider filtering with Rust tests.
- `decorators/core/{apply-decorators,bind,set-metadata,use-guards,use-interceptors,use-pipes,exception-filters}.ts` and `decorators/http/{route-params,create-route-param-metadata}.decorator.ts` -> `nest/src/common/decorators/mod.rs`: added composable decorator metadata, custom metadata keys, enhancer array extension/validation, route parameter metadata keying, Bind behavior, response passthrough, and custom parameter factories with Rust tests.
- `interfaces/{nest-application,nest-application-context,nest-microservice,version-options,shutdown-hooks-options}.interface.ts`, `interfaces/http/**`, `interfaces/microservices/**`, and `interfaces/websockets/web-socket-adapter.interface.ts` -> `nest/src/common/interfaces/mod.rs`: added Rust option records and public traits for application context, HTTP server, application, microservice, and WebSocket adapter contracts with Rust tests.
- `interfaces/abstract.interface.ts`, `interfaces/exceptions/{exception-filter-metadata,rpc-exception-filter,rpc-exception-filter-metadata,ws-exception-filter}.interface.ts`, `interfaces/external/**`, `interfaces/features/custom-route-param-factory.interface.ts`, `interfaces/global-prefix-options.interface.ts`, `interfaces/modules/{introspection-result,optional-factory-dependency}.interface.ts`, `interfaces/middleware/{middleware-config-proxy,middleware-configuration,middleware-consumer}.interface.ts`, `exceptions/intrinsic.exception.ts`, and `file-stream/interfaces/streamable-handler-response.interface.ts`: added Rust analogues for prototype-bearing abstract constructors, exception filter metadata/catch contracts, external validation/transform/CORS/HTTPS option records, custom param factories, route/global prefix exclusion records, module introspection/optional dependencies, middleware fluent contracts, intrinsic exception marker semantics, streamable response handlers, and mirror tests.
- `utils/shared.utils.ts` -> `nest/src/common/utils/mod.rs`: added Rust `SharedValue` predicates for `isUndefined`, `isNil`, `isObject`, `isPlainObject`, `isFunction`, `isString`, `isNumber`, `isConstructor`, `isSymbol`, upstream-shaped `isEmpty`, and fixed `normalizePath("///")` to return `/`.
- `utils/cli-colors.util.ts` -> `nest/src/common/utils/mod.rs`: added `CliColors`/`CLC`, `clc()`, `yellow`, and the `NO_COLOR` gate with focused escape-code tests.
- `decorators/core/dependencies.decorator.ts` -> `nest/src/common/decorators/mod.rs`: added `Dependencies`, nested dependency flattening, and `PARAMTYPES_METADATA` storage through `DecoratorMetadata`.
- `decorators/http/route-params.decorator.ts` and `decorators/http/request-mapping.decorator.ts` -> `nest/src/common/decorators/mod.rs`: added route method builders for the remaining upstream HTTP/WebDAV methods plus parameter helpers/aliases for request/response/next/ip/session/uploaded file(s)/raw body.

## Highest Remaining Gaps

- Several pipe implementations remain partial compared with Nest's full TypeScript option surface and exception factory behavior.
- Full decorator/runtime metadata fidelity is still partial for controller/module/injectable/watermark behavior and method metadata interop.

