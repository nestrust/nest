# Testing Package Parity

Scope: upstream `nestjs-upstream/packages/testing/**` to Rust crate paths under `nest/src/testing/**` and tests under `nest/tests/testing_*`.

Status legend:

- `implemented`: behavior is represented with Rust tests.
- `partial`: public shape or a Rust analogue exists, but upstream behavior is not complete.
- `missing`: no Rust counterpart yet.
- `not-runtime`: package metadata/docs/build config; tracked for parity but not compiled into Rust runtime.

## Runtime Source Manifest

| Upstream file | Rust path | Status |
| --- | --- | --- |
| `index.ts` | `nest/src/testing/mod.rs` | partial |
| `test.ts` | `nest/src/testing/test.rs` | implemented |
| `testing-module.builder.ts` | `nest/src/testing/testing_module_builder.rs` | partial |
| `testing-module.ts` | `nest/src/testing/testing_module.rs` | partial |
| `testing-injector.ts` | `nest/src/testing/testing_injector.rs` | implemented |
| `testing-instance-loader.ts` | `nest/src/testing/testing_instance_loader.rs` | implemented |
| `interfaces/index.ts` | `nest/src/testing/interfaces/mod.rs` | partial |
| `interfaces/mock-factory.ts` | `nest/src/testing/interfaces/mock_factory.rs` | partial |
| `interfaces/override-by.interface.ts` | `nest/src/testing/interfaces/override_by.rs` | implemented |
| `interfaces/override-by-factory-options.interface.ts` | `nest/src/testing/interfaces/override_by_factory_options_interface.rs` | implemented |
| `interfaces/override-module.interface.ts` | `nest/src/testing/interfaces/override_module_interface.rs` | implemented |
| `services/testing-logger.service.ts` | `nest/src/testing/services/testing_logger_service.rs` | implemented |

## Package And Build Files

| Upstream file | Rust path | Status |
| --- | --- | --- |
| `package.json` | `nest/Cargo.toml` | not-runtime |
| `Readme.md` | `nest/README.md` | not-runtime |
| `tsconfig.json` | `nest/Cargo.toml` | not-runtime |
| `tsconfig.build.json` | `nest/Cargo.toml` | not-runtime |

## Test Manifest

The upstream `packages/testing` package has no colocated `*.spec.ts` or `test/**` files in the tracked baseline. Rust parity coverage for this package currently lives in:

| Rust test file | Upstream behavior covered | Status |
| --- | --- | --- |
| `nest/src/testing/mod.rs` | `Test.createTestingModule`, provider/controller/module overrides, mocker metadata, app bootstrap shell | partial |
| `nest/tests/testing_parity.rs` | `TestingModuleBuilder.overridePipe`, `overrideFilter`, `overrideGuard`, `overrideInterceptor` sharing `OverrideBy` semantics; `TestingLogger` noop/delegated logging; `TestingInjector` mock fallback; `TestingInstanceLoader.createInstancesOfDependencies` mocker setup | implemented |

## Port Notes

- `TestingModuleBuilder.overridePipe`, `overrideFilter`, `overrideGuard`, and `overrideInterceptor` are now represented as Rust-style `override_pipe`, `override_filter`, `override_guard`, and `override_interceptor`.
- `TestingModuleBuilder.setLogger` and `compile(options)` are represented as Rust-style `set_logger` and `compile_with_options`, including tests for custom logger application and compile-time option override behavior.
- The Rust port preserves upstream traceability through type and method names while mapping JavaScript overloads to explicit builder types.
- The package now exposes Rust files matching upstream source files, with shared implementation still centralized in `mod.rs` and file-level re-exports preserving the source map while the implementation continues to be split safely.
- `TestingInjector` and `TestingInstanceLoader` are represented as metadata-level Rust analogues. Missing provider resolution preserves upstream rethrow behavior when no mock is available, and successful mocks are registered as resolved value providers plus exported internal-core-module tokens.

