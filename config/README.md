# nestrs config

Rust port of `@nestjs/config` 4.0.4 for Nestrs.

This package lives as the `config/` crate in the repository Cargo workspace.
Run checks and package dry-runs from the repository root with `-p nestrs-config`, or
from `config/` when explicitly checking only this crate.

Baseline upstream:

- Package: `@nestjs/config` `4.0.4`
- Source tree: `nestjs-config-upstream/`
- Commit: `0a87de1834f2ebd68b9a3ebaa73524e369a233a9`

This crate is no longer only a scaffold. It now exposes the main module surface, a functional `ConfigService`, constants, public interfaces/types, and utilities that mirror the upstream package where a direct Rust equivalent is practical. The crate root mirrors upstream `lib/index.ts` by re-exporting the public Rust symbols from `conditional_module`, `config_module`, `config_service`, `types`, `utils`, and `interfaces`.

## Rust Port Model

Upstream `@nestjs/config` is built for NestJS decorators, reflection metadata,
provider tokens, and a runtime dependency-injection container. This Rust crate
does not implement decorators, reflection, or runtime DI. Instead, it keeps
upstream source paths and API names traceable in rustdoc and exposes explicit
Rust values:

- module metadata is represented by `DynamicModule`, `ProviderDefinition`, and
  `ProviderKind`
- TypeScript overloads are split into named Rust methods such as
  `get_or_default` and `get_or_throw_with_default`
- `registerAs()` metadata and `asProvider()` are represented by
  `RegisteredConfigFactory` and descriptor structs
- TypeScript path inference and helper types are represented by runtime JSON
  path helpers over `serde_json::Value`

## Implemented Surface

- `ConfigModule`
  - `for_root`
  - `for_feature`
  - `env_variables_loaded`
  - env file path handling, custom parser option, dotenv expansion, process env assignment, validation callback/schema adapter hooks, and Nest-like dynamic module metadata
- `ConfigHostModule`
  - global host module metadata for configuration and service tokens
- `ConditionalModule`
  - synchronous conditional dynamic module metadata based on env keys or
    predicates, plus async-friendly readiness/timeout APIs
- `ConfigService`
  - `get`, `get_or_default`, `get_or_throw`, `get_or_throw_with_default`
  - `set`
  - `changes` broadcast receiver
  - process env cache controls
  - `skip_process_env`
  - env file paths and custom parser support
  - validated env lookup through `VALIDATED_ENV_PROPNAME`
- Constants
  - `CONFIGURATION_SERVICE_TOKEN`
  - `CONFIGURATION_TOKEN`
  - `CONFIGURATION_LOADER`
  - `VALIDATED_ENV_LOADER`
  - `PARTIAL_CONFIGURATION_KEY`
  - `PARTIAL_CONFIGURATION_PROPNAME`
  - `VALIDATED_ENV_PROPNAME`
  - `AS_PROVIDER_METHOD_KEY`
- Interfaces and types
  - Rust equivalents for config factories, module options, change events, parser, config object, path/value helpers, and TypeScript helper aliases
- Utils
  - config token helpers
  - default dotenv parser
  - registered config factory descriptors
  - merge helpers
  - dotted path helpers
  - dotenv-style variable expansion utility

See `PORT_MAP.md` for the TypeScript-to-Rust API and file mapping,
`MIGRATION.md` for usage migration examples, `RELEASE.md` for versioning and
publish dry-run notes, `PUBLISH.md` for release preflight/package contents, and
`ATTRIBUTION.md` for the upstream attribution and license summary.

## Basic Usage

```rust
use config::{ConfigModule, ConfigModuleOptions, EnvFilePath};

let module = ConfigModule::for_root(ConfigModuleOptions {
    is_global: true,
    env_file_path: Some(EnvFilePath::from(".env")),
    ..Default::default()
})?;

assert_eq!(module.module, "ConfigModule");
assert!(ConfigModule::env_variables_loaded());
# Ok::<(), config::ConfigModuleError>(())
```

Partial feature registration:

```rust
use config::{ConfigFactoryRegistration, ConfigModule};
use serde_json::{Map, Value};

let feature = ConfigModule::for_feature(ConfigFactoryRegistration::new("database", || {
    let mut values = Map::new();
    values.insert("host".to_string(), Value::String("localhost".to_string()));
    values
}));

assert!(feature.exports.contains(&"database".to_string()));
```

Config service lookup and updates:

```rust
use config::ConfigService;
use serde_json::json;

let mut service = ConfigService::new(json!({
    "database": { "host": "localhost" }
}));

assert_eq!(service.get("database.host"), Some(json!("localhost")));
service.set("database.port", json!(5432))?;
assert_eq!(service.get_or_throw("database.port")?, json!(5432));
# Ok::<(), config::ConfigError>(())
```

## Compatibility Matrix

| Upstream `@nestjs/config` v4.0.4 area | Rust status | Notes |
| --- | --- | --- |
| Root exports from `lib/index.ts` | Implemented for Rust surface | `lib.rs` re-exports the public Rust symbols from the upstream-mapped modules. Conflicting Rust names keep explicit aliases such as `TypesParser`, `DotenvParser`, `ConfigServiceParser`, and `InterfaceConfigModuleOptions`. |
| `ConfigModule.forRoot` | Implemented core behavior | Loads env files, supports a custom parser, expands dotenv variables, merges process env, supports validation callback/schema adapter/raw JSON schema hooks, assigns process env, builds module metadata, supports pre-resolved async factories, and exposes optional `nest-bridge` metadata conversion. Full Joi package parity remains adapter-based. |
| `ConfigModule.forFeature` | Implemented metadata surface | Returns provider/export metadata for partial config registration. Runtime provider execution still depends on final module integration. |
| `ConfigModule.envVariablesLoaded` | Partial | Rust exposes a process-local boolean instead of upstream's promise. |
| `ConfigHostModule` | Implemented metadata surface | Uses Rust metadata structs and stable token strings. |
| `ConditionalModule` | Implemented core behavior | Supports env key/predicate evaluation synchronously and async-friendly readiness/timeout APIs. |
| `ConfigService.get` | Implemented core behavior | Lookup order matches internal config, validated env, process env, default. TypeScript overloads/infer options are represented by Rust methods and runtime values. |
| `ConfigService.getOrThrow` | Implemented core behavior | Missing-key message is preserved. |
| `ConfigService.set` and `changes$` | Implemented core behavior | Rust uses `tokio::sync::broadcast` instead of RxJS `Subject`. |
| Process env cache and `skipProcessEnv` | Implemented | Exposed through Rust setters/getters. |
| Custom parser and env file paths | Implemented core behavior | Parser can be set on `ConfigService`; `ConfigModuleOptions.parser` is used during root loading and bridged into created services. |
| Dotenv parsing | Implemented core behavior | Utils and `ConfigModule` use `dotenvy`; parser signatures differ by layer and are bridged by adapters. |
| Dotenv expansion | Implemented core behavior | `ConfigModule.expand_variables` and utility expansion support `$VAR`, `${VAR}`, escaped `$`, braced dotted keys, default/alternate operators, progressive order, and recursion-to-empty behavior. |
| Joi `validationSchema` | Partial replacement | Current Rust API has a `validate` callback hook, Rust schema adapter surface, and dependency-free JSON schema shape for required/type/default checks, but no full Joi package parity. |
| Interfaces/types | Implemented with Rust equivalents | TypeScript compile-time helpers become runtime aliases/traits where possible. |
| Symbol-key support | Implemented token model | Rust exposes `ConfigKey`/`SymbolKey` for provider token and registration helper parity; object lookup remains JSON path oriented. |

## Dependency Replacements

- `dotenv` maps to `dotenvy`.
- `dotenv-expand` maps to `expand_variables` / `expand_variables_with_options`, wired into `ConfigModule.expand_variables`.
- `es-toolkit/compat/get`, `has`, and `set` map to Rust dotted path helpers over `serde_json::Value`.
- RxJS `Subject` maps to `tokio::sync::broadcast`.
- Node `fs`, `path`, and `process.env` map to `std::fs`, `std::path`, and `std::env`.
- Joi schema validation is not ported; use the Rust validation callback hook or schema adapter surface for now.
- Nest `DynamicModule`, providers, imports, and exports are represented by Rust metadata structs. The optional `nest-bridge` feature converts them to sibling `nest::core` metadata for local workspace integration.
- Nest decorators, reflection metadata, and runtime dependency injection are not
  present in this crate; callers use explicit Rust constructors, options, and
  metadata descriptors.

## Additional Docs

- `MIGRATION.md` maps common NestJS TypeScript config usage to the current Rust API.
- `RELEASE.md` documents the crate's pre-1.0 versioning policy, release
  checklist, workspace-member layout, package contents, release blockers, and
  publish dry-run notes.
- `PUBLISH.md` gives the operator-facing publish preflight and package review
  checklist, including the local dry-run status and registry-name caveat.
- `ATTRIBUTION.md` summarizes the upstream NestJS Config baseline and MIT license context.

## Verification

Local Windows verification has passed for:

- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-features`
- `$env:RUSTDOCFLAGS='-D warnings'; cargo doc --all-features --no-deps`
- `$env:NESTRS_CONFIG_BENCH_ITERS='10'; cargo test --bench config_benchmarks -- --ignored --nocapture`
- `cargo publish -p nestrs-config --dry-run --allow-dirty`

The publish dry-run verifies packaging for the `nestrs-config` package. The
folder and Rust lib/import crate remain `config`.

GitHub CI for this crate lives in `.github/workflows/config.yml` and runs
formatting, clippy, tests, and documentation builds on `ubuntu-latest`.
