# Config Port Map

Baseline: `@nestjs/config` `4.0.4` from `nestjs-config-upstream/` commit `0a87de1834f2ebd68b9a3ebaa73524e369a233a9`.

## File Map

| Upstream TypeScript | Rust port | Status |
| --- | --- | --- |
| `lib/index.ts` | `src/lib.rs` | Implemented root export parity for Rust public surface |
| `lib/config.module.ts` | `src/config_module.rs` | Implemented core behavior; env loading, dotenv expansion, process env merge, async factory pre-resolution, metadata, optional `nest-bridge` |
| `lib/config.service.ts` | `src/config_service.rs` | Core behavior implemented |
| `lib/config-host.module.ts` | `src/config_host_module.rs` | Metadata surface implemented |
| `lib/conditional.module.ts` | `src/conditional_module.rs` | Implemented core behavior |
| `lib/config.constants.ts` | `src/config_constants.rs` | Implemented |
| `lib/interfaces/*` | `src/interfaces.rs` | Implemented as Rust equivalents |
| `lib/types/*` | `src/types.rs` | Implemented as Rust equivalents |
| `lib/utils/*` | `src/utils.rs` | Implemented with module integration |

## Porting Model

The upstream package is authored for NestJS decorators, reflection metadata,
provider tokens, and runtime dependency injection. The Rust crate preserves
source paths, token strings, and API concepts in rustdoc, but does not implement
decorators, reflection, or a runtime DI container. Provider/module behavior is
represented as explicit data (`DynamicModule`, `ProviderDefinition`,
`ProviderKind`) and direct Rust construction. With the optional `nest-bridge`
feature, these descriptors can be converted into sibling `nest::core`
`ModuleMetadata` and `ProviderMetadata` values.

## API Map

| TypeScript API | Rust API | Notes |
| --- | --- | --- |
| `ConfigModule.forRoot(options)` | `ConfigModule::for_root(options)` | Returns `Result<DynamicModule, ConfigModuleError>` instead of `Promise<DynamicModule>`. |
| `ConfigModule.createConfigService(...)` provider factory behavior | `ConfigModule::create_config_service(options)` | Builds a configured `ConfigService` from resolved root options for the current Rust metadata model. |
| `ConfigModule.forFeature(config)` | `ConfigModule::for_feature(config)` | Accepts `ConfigFactoryRegistration`. |
| `ConfigModule.envVariablesLoaded` | `ConfigModule::env_variables_loaded()` | Boolean readiness marker, not a promise. |
| `ConfigHostModule` | `ConfigHostModule::definition()` / `ConfigHostModule::nest_metadata()` with `nest-bridge` | Returns dynamic module metadata and optional `nest` metadata. |
| `ConditionalModule.registerWhen(...)` | `ConditionalModule::register_when(...)` / `register_when_async(...)` | Supports synchronous and async-friendly readiness/timeout handling. |
| `ConfigService` constructor | `ConfigService::new(internal_config)` / `Default` | Uses `serde_json::Value` for the internal host. |
| `configService.changes$` | `ConfigService::changes()` | Returns a `tokio::sync::broadcast::Receiver<ConfigChangeEvent>`. |
| `configService.get(path)` | `ConfigService::get(path)` | Returns `Option<Value>`. |
| `configService.get(path, default)` | `ConfigService::get_or_default(path, default)` | Rust separates overloads into named methods. |
| `configService.getOrThrow(path)` | `ConfigService::get_or_throw(path)` | Returns `Result<Value, ConfigError>`. |
| `configService.getOrThrow(path, default)` | `ConfigService::get_or_throw_with_default(path, default)` | Rust separates overloads into named methods. |
| `configService.set(path, value)` | `ConfigService::set(path, value)` | Returns `Result<(), ConfigError>` because env file reparsing can fail. |
| `setEnvFilePaths(paths)` | `ConfigService::set_env_file_paths(paths)` | Uses `PathBuf` inputs. |
| `setParser(parser)` | `ConfigService::set_parser(parser)` | Parser returns a JSON map or `ConfigError`. |
| `parser` module option | `ConfigModuleOptions::parser` | Optional parser is used during root env loading and bridged into `ConfigService` by `create_config_service`; layer-specific parser aliases remain. |
| `validationSchema` | `ConfigModuleOptions::validation_schema` / `JsonValidationSchema` | Dependency-free Rust JSON schema shape for required/type/default checks; full Joi parity requires a custom `ValidationSchema` adapter. |
| `CONFIGURATION_SERVICE_TOKEN` | `CONFIGURATION_SERVICE_TOKEN` | Stable string token for upstream symbol. |
| `CONFIGURATION_TOKEN` | `CONFIGURATION_TOKEN` | Preserved token name. |
| `CONFIGURATION_LOADER` | `CONFIGURATION_LOADER` | Preserved token name. |
| `VALIDATED_ENV_LOADER` | `VALIDATED_ENV_LOADER` | Preserved token name. |
| `VALIDATED_ENV_PROPNAME` | `VALIDATED_ENV_PROPNAME` | Preserved property name. |
| `PARTIAL_CONFIGURATION_KEY` | `PARTIAL_CONFIGURATION_KEY` | Preserved metadata key name. |
| `PARTIAL_CONFIGURATION_PROPNAME` | `PARTIAL_CONFIGURATION_PROPNAME` | Preserved property name. |
| `AS_PROVIDER_METHOD_KEY` | `AS_PROVIDER_METHOD_KEY` | Preserved method key name. |
| `ConfigModuleOptions` | `config_module::ConfigModuleOptions` and `interfaces::ConfigModuleOptions` | Runtime module options and public interface mirror currently coexist. |
| `ConfigFactory` | `interfaces::ConfigFactory` / `ConfigFactoryRegistration` | Rust uses closures and explicit registrations. |
| `ConfigChangeEvent` | `config_service::ConfigChangeEvent` / `interfaces::ConfigChangeEvent` | Service event uses optional old value; interface event is generic. |
| `ConfigObject` | `types::ConfigObject` / `config_module::ConfigObject` | Uses JSON map types. |
| `Parser` | `types::Parser` / `utils::Parser` / `config_service::Parser` | Signatures differ by layer; adapters bridge the public module/service paths. |
| `Path<T>` | `types::Path` | Runtime string alias. |
| `PathValue<T, P>` | `types::PathValue` and `PathValueExt` | Runtime JSON value lookup replaces TS compile-time inference. |
| `NoInferType<T>` | `types::NoInferType<T>` | Traceability alias. |
| `getConfigToken(token)` | `get_config_token(token)` | Implemented in `utils`. |
| `createConfigProvider(factory)` | `create_config_provider(token)` / `create_registered_config_provider(factory)` | Rust descriptors replace Nest factory providers. |
| `getRegistrationToken(factory)` | `get_registration_token(factory)` | Implemented for registered factories. |
| `registerAs(...).asProvider()` | `RegisteredConfigFactory::as_provider()` | Descriptor-only; no function metadata mutation or Nest runtime DI. |
| `getDefaultParser()` | `get_default_parser()` | Returns dotenv parser. |
| `mergeConfigObject(host, partial, token)` | `merge_config_object(host, partial, token)` | Uses `serde_json::Value` host. |
| `registerAs(token, factory)` | `register_as(token, factory)` | Returns `RegisteredConfigFactory<F>` with `as_provider()`. |

## Root Export Notes

Upstream `lib/index.ts` re-exports `conditional.module`, `config.module`,
`config.service`, `types`, `utils`, and `interfaces`; package-level
`index.js`/`index.d.ts` forward to `dist`. Rust mirrors this from `src/lib.rs`
by exposing each source module and re-exporting the public Rust symbols from
those modules at the crate root.

Names that collide across Rust modules keep the runtime-facing root name and
also expose explicit aliases for the other upstream surfaces, for example
`TypesConfigObject`, `TypesParser`, `DotenvParser`, `ConfigServiceParser`,
`InterfaceConfigModuleOptions`, and `InterfaceEnvFilePath`.

## Known Mapping Gaps

- `DynamicModule`, provider metadata, imports, and exports are Rust structs; the optional `nest-bridge` feature wires them to sibling `nest::core` metadata.
- Nest decorators, reflection metadata, and runtime dependency injection are not ported; explicit Rust metadata and constructors replace them.
- TypeScript generics, overloads, and compile-time path inference are represented by Rust methods, aliases, traits, and runtime `Value` lookups; symbol-like provider tokens use `ConfigKey`/`SymbolKey`.
- Full Joi parity has not been ported; current schema support is a Rust adapter surface, validation callback hooks, and a small JSON schema equivalent.
- `expandVariables` is wired into `ConfigModule::for_root` for `$VAR`, `${VAR}`, escaped `$`, braced dotted keys, default/alternate operators, progressive order, and recursion-to-empty behavior.
- Async config factories are represented by awaited/pre-resolved registrations before entering the synchronous module pipeline.

## CI and Release Status

- The config crate workflow is `.github/workflows/config.yml`; it runs
  formatting, clippy, tests, and docs on GitHub's Ubuntu runner.
- See `RELEASE.md` for the pre-1.0 versioning policy and publish dry-run notes.
- Local Windows verification passed on 2026-05-25 for formatting, clippy, tests,
  rustdoc warnings, benchmark smoke, and package dry-run with `--allow-dirty`.
  The publishable package name is `nestrs-config`; the Rust lib/import crate
  remains `config`.
