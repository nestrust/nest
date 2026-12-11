# Migrating from `@nestjs/config` to `nestrs config`

This guide maps common NestJS TypeScript usage to the current Rust API in the
`config` crate. The crate is a port-in-progress of `@nestjs/config` 4.0.4, so
the examples focus on the implemented Rust surface instead of promising full
Nest runtime parity.

## Module Setup: `forRoot`

NestJS:

```ts
ConfigModule.forRoot({
  isGlobal: true,
  envFilePath: ['.env.local', '.env'],
  expandVariables: true,
  cache: true,
});
```

Nestrs:

```rust
use config::{ConfigModule, ConfigModuleOptions, EnvFilePath};
use std::path::PathBuf;

let module = ConfigModule::for_root(ConfigModuleOptions {
    is_global: true,
    env_file_path: Some(EnvFilePath::from(vec![
        PathBuf::from(".env.local"),
        PathBuf::from(".env"),
    ])),
    expand_variables: true,
    cache: true,
    ..Default::default()
})?;

assert_eq!(module.module, "ConfigModule");
# Ok::<(), config::ConfigModuleError>(())
```

Key differences:

- Rust uses `snake_case` option names.
- `for_root` returns `Result<DynamicModule, ConfigModuleError>`.
- `env_variables_loaded()` returns a process-local `bool`, not a promise.
- Dynamic module/provider metadata is represented by Rust structs, with optional
  `nest-bridge` conversion to sibling `nest::core` metadata. Runtime DI
  execution is still outside this crate.

## Feature Config: `registerAs` and `forFeature`

NestJS commonly uses `registerAs`:

```ts
export default registerAs('database', () => ({
  host: process.env.DATABASE_HOST,
  port: Number(process.env.DATABASE_PORT ?? 5432),
}));

ConfigModule.forFeature(databaseConfig);
```

Current Nestrs feature registration uses `ConfigFactoryRegistration`:

```rust
use config::{ConfigFactoryRegistration, ConfigModule};
use serde_json::{Map, Value, json};

let feature = ConfigModule::for_feature(ConfigFactoryRegistration::new("database", || {
    let mut values = Map::new();
    values.insert("host".to_string(), json!("localhost"));
    values.insert("port".to_string(), json!(5432));
    values
}));

assert!(feature.exports.contains(&"database".to_string()));
```

The utility-level `register_as` helper is available when you need registration
metadata similar to Nest's `registerAs(...).asProvider()` shape:

```rust
use config::utils::register_as;
use serde_json::json;

let database = register_as("database", || json!({
    "host": "localhost",
    "port": 5432
}));

assert_eq!(database.key(), "database");
assert_eq!(database.config_token(), "CONFIGURATION(database)");
let provider = database.as_provider();
assert_eq!(provider.inject, vec!["CONFIGURATION(database)"]);
```

Runtime provider execution is still outside this crate. Treat these descriptors
as the current Rust metadata model, optionally convertible through
`nest-bridge`, rather than final Nest DI behavior.

## ConfigService Lookup

NestJS:

```ts
const host = configService.get<string>('database.host');
const port = configService.get<number>('database.port', 5432);
const secret = configService.getOrThrow<string>('auth.secret');
```

Nestrs:

```rust
use config::ConfigService;
use serde_json::{json, Value};

let mut service = ConfigService::new(json!({
    "database": {
        "host": "localhost"
    }
}));

assert_eq!(service.get("database.host"), Some(json!("localhost")));
assert_eq!(service.get_or_default("database.port", json!(5432)), json!(5432));
assert_eq!(
    service.get_or_throw("database.host")?,
    Value::String("localhost".to_string())
);
# Ok::<(), config::ConfigError>(())
```

Lookup order follows the ported service behavior:

1. Internal config object.
2. Validated env object under `_PROCESS_ENV_VALIDATED`.
3. Process environment, unless `skip_process_env` is enabled.
4. Default value, for the methods that accept one.

TypeScript overloads and generic inference become explicit Rust methods over
`serde_json::Value`.

## ConfigService Updates

NestJS:

```ts
configService.set('feature.enabled', true);
configService.changes$.subscribe(event => console.log(event));
```

Nestrs:

```rust
use config::ConfigService;
use serde_json::json;

let mut service = ConfigService::default();
let mut changes = service.changes();

service.set("feature.enabled", json!(true))?;

let event = changes.try_recv().expect("change event");
assert_eq!(event.path, "feature.enabled");
assert_eq!(event.new_value, json!(true));
# Ok::<(), config::ConfigError>(())
```

`changes$` is represented by `tokio::sync::broadcast`. `set` updates the
internal config, writes the value to the process environment, updates cached
values when cache is enabled, and refreshes simple interpolated env-file values
for configured env file paths.

## Validation

NestJS supports a `validate` callback and Joi `validationSchema`.

Current Nestrs supports:

- `ConfigModuleOptions.validate`, a callback that receives and returns a
  `ConfigObject`.
- `validation_schema_adapter`, a Rust trait-backed schema adapter surface.

Example callback:

```rust
use config::{ConfigModule, ConfigModuleError, ConfigModuleOptions};
use serde_json::Value;

let module = ConfigModule::for_root(ConfigModuleOptions {
    validate: Some(Box::new(|mut config| {
        if !config.contains_key("DATABASE_URL") {
            return Err(ConfigModuleError::Validation(
                "DATABASE_URL is required".to_string(),
            ));
        }

        config.insert("CONFIG_VALIDATED".to_string(), Value::String("true".to_string()));
        Ok(config)
    })),
    ..Default::default()
})?;
# Ok::<(), config::ConfigModuleError>(())
```

Joi itself is not ported. Prefer a Rust validation callback or a crate-specific
schema adapter until a dedicated Joi-equivalent integration exists.

## Env Files and Variable Expansion

NestJS:

```ts
ConfigModule.forRoot({
  envFilePath: '.env',
  expandVariables: true,
});
```

Nestrs:

```rust
use config::{ConfigModule, ConfigModuleOptions, EnvFilePath};

let module = ConfigModule::for_root(ConfigModuleOptions {
    env_file_path: Some(EnvFilePath::from(".env")),
    expand_variables: true,
    ..Default::default()
})?;
# Ok::<(), config::ConfigModuleError>(())
```

The default parser uses `dotenvy`. Expansion supports `$NAME` and `${NAME}` and
can use explicit `ExpandOptions` through `expand_variable_options`.

Important behavior notes:

- `ignore_env_file: true` skips env file reads.
- `ignore_env_vars: true` skips merging predefined process environment values
  during root config resolution.
- `skip_process_env: true` configures `ConfigService` lookups to ignore process
  env values.
- `override_existing` controls whether loaded env values replace existing
  process env entries when assigning variables.

## What Is Not 1:1 Yet

- No Joi package parity.
- No TypeScript compile-time path inference or overload model.
- Symbol-like provider/registration keys are modeled with `ConfigKey` and
  `SymbolKey`; JSON object lookup remains path-oriented.
- Promise-based APIs are represented by process-local readiness,
  async-friendly timeout APIs, and pre-resolved async factory registration.
- Provider/module metadata is Rust-native, with optional `nest-bridge`
  conversion; runtime DI execution remains outside this crate.

## Verification and Releases

The config crate has a dedicated GitHub workflow at
`.github/workflows/config.yml` for formatting, clippy, tests, and docs. Release
policy and publish dry-run notes live in `RELEASE.md`.

Local Windows verification passed on 2026-05-25 for formatting, clippy, tests,
rustdoc warnings, benchmark smoke, and package dry-run with `--allow-dirty`.
The publishable package name is `nestrs-config`; the folder and Rust lib/import
crate remain `config`.
