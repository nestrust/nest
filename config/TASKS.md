# Config Port Checklist

Muc tieu: convert hoan toan du an `nestjs/config` sang Rust trong project `config`, giu API va hanh vi tuong duong nhieu nhat co the voi upstream `@nestjs/config`.

Quy uoc tien do:

- [x] Hoan thanh.
- [ ] @todo Chua hoan thanh / dang cho lam tiep.
- [ ] @wip Da co scaffold/partial implementation, chua du parity.

## Setup

- [x] Clone upstream `nestjs/config` vao `nestjs-config-upstream/`.
- [x] Don sach clone `nestjs-config-upstream/` sau khi port va verification hoan tat.
- [x] Tao project folder ten `config/`.
- [x] Tao checklist theo doi tien do port trong `config/TASKS.md`.
- [x] Xac dinh phien ban/commit upstream dung lam baseline port: `0a87de1834f2ebd68b9a3ebaa73524e369a233a9` (`2026-05-11 14:01:56 +0000`, `@nestjs/config` `4.0.4`).
- [x] Tao Rust library project ten `config` trong thu muc `config/`.
- [x] Lap ban do API TypeScript -> Rust cho tung file trong `lib/` trong `config/PORT_MAP.md`.
- [x] Chon chien luoc tich hop voi crate `nest`: giu metadata Rust-native `DynamicModule`, `ProviderDefinition`, `ModuleImport`, co feature optional `nest-bridge` sang `nest::core::ModuleMetadata`/`ProviderMetadata` va helper `create_config_service`.
- [x] Thiet lap CI rieng cho `config`: format, clippy, test, doc.
- [x] Local Windows verification da pass: `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features`, docs build, benchmark smoke, va `cargo publish -p nestrs-config --dry-run --allow-dirty`.
- [x] Ghi dependency policy: uu tien crate Rust uy tin, tu viet utility khi khong co equivalent tot.

## Naming Rules

- [x] Ten folder/project va Rust lib/import crate la `config`; ten Cargo package publish la `nestrs-config` de tranh xung dot crates.io.
- [x] Thu muc upstream dung de doi chieu la `nestjs-config-upstream/`, khong de xung dot voi project `config/`.
- [x] Ten folder port phai giong upstream nhieu nhat co the; khi can theo Rust format thi chuyen sang kebab-case.
- [x] Ten file port phai giong upstream nhieu nhat co the; khi can theo Rust format thi chuyen sang kebab-case hoac snake_case theo ngu canh module/test.
- [x] Ten ham, method, trait, struct phai de tra nguoc ve upstream de dang; khi can theo Rust format thi chuyen camelCase/PascalCase sang snake_case/PascalCase tuong ung.
- [x] Moi module port ghi source path/baseline upstream trong module docs hoac mapping docs khi ten Rust khac TypeScript.
- [x] Cac token/constant co y nghia public phai giu ten semantic goc: `CONFIGURATION_TOKEN`, `CONFIGURATION_SERVICE_TOKEN`, `VALIDATED_ENV_PROPNAME`, ...

## Dependency Mapping

- [x] Thay `dotenv` bang crate Rust uy tin, uu tien `dotenvy` neu dap ung parser parity.
- [x] Thay `dotenv-expand` bang crate Rust co parity tot neu co; neu khong co thi viet utility expand bien moi truong rieng.
- [x] Thay `es-toolkit/compat/get`, `has`, `set` bang crate/utility path traversal tren `serde_json::Value` hoac map object tuong duong.
- [x] Thay `rxjs` `Subject` cho `changes$` bang `tokio::sync::broadcast`, `async-broadcast`, hoac stream abstraction phu hop.
- [x] Thay Node `fs`/`path` bang `std::fs`, `std::path`, va helper parse bytes/string an toan.
- [x] Thay Joi validation schema bang trait validation generic; hien co callback `validate` va `validation_schema_adapter`, raw Joi `validation_schema` tuong duong con khong tu dong port.
- [x] Danh gia `serde`, `serde_json`, `serde_path_to_error`, `indexmap`, `thiserror`, `parking_lot`/`std::sync` cho core config model.
- [x] Neu khong co crate tuong ung cho token/path utility, tu viet utility rieng trong `utils/` va test parity theo upstream.

## Public API Surface

- [x] Port root exports tu `index.ts`, `index.js`, `index.d.ts`: `src/lib.rs` re-export cac public Rust symbols tu cac module upstream-mapped; cac ten trung nhau dung alias ro rang.
- [x] Port `lib/index.ts`.
- [x] Port `ConfigModule`: da co env loading/process env/dotenv expansion/parser option/validation callback/schema adapter/raw JSON schema/module metadata, async factory pre-resolution, va bridge sang `nest` metadata.
- [x] Port `ConfigHostModule`.
- [x] Port `ConditionalModule`: da co env key/predicate sync metadata va async-friendly wait/timeout API.
- [x] Port `ConfigService`.
- [x] Port constants trong `config.constants.ts`.
- [x] Port interfaces trong `lib/interfaces/`.
- [x] Port types trong `lib/types/` bang Rust generics/traits/type aliases tuong duong.
- [x] Port utils trong `lib/utils/`.
- [x] Viet rustdoc cho public API, ghi ro khac biet do Rust khong co TypeScript decorator/runtime reflection.

## `ConfigModule`

- [x] Port `ConfigModule::env_variables_loaded` tu `envVariablesLoaded`.
- [x] Port `for_root` tu `forRoot`: sync runtime behavior chinh, async factory pre-resolution, provider metadata, va bridge `nest` metadata da co.
- [x] Port `for_feature` tu `forFeature`.
- [x] Port logic `envFilePath`: string/single path/list path/default `.env`.
- [x] Port `ignoreEnvFile`.
- [x] Port `ignoreEnvVars`.
- [x] Port `skipProcessEnv`.
- [x] Port `validatePredefined`.
- [x] Port `override` priority giua env file va process env.
- [x] Port `cache`.
- [x] Port `expandVariables` voi options tuong duong: utility va `ConfigModule::for_root` integration da co cho `$VAR`/`${VAR}`, escaped `$`, braced dotted keys, default/alternate operators, progressive order, va recursion-to-empty behavior theo `dotenv-expand`.
- [x] Port `load` custom config factories va merge order: sync factory execution/merge theo token da co, async factories duoc await/pre-resolve truoc khi vao sync `ConfigModule` pipeline.
- [x] Port `validate` callback.
- [x] Port `validationSchema` abstraction va default validation options: Rust `validation_schema_adapter`, raw JSON schema equivalent, va defaults da co; Joi nang cao can custom adapter.
- [x] Port `assignVariablesToProcess`.
- [x] Port `loadEnvFile`.
- [x] Port `mergePartial`: utility merge theo token va wiring trong resolved module config da co.
- [x] Port provider export/import behavior voi crate `nest`: feature `nest-bridge` cung cap `DynamicModule::to_nest_module_metadata`, `ProviderDefinition::to_nest_provider_metadata`, va `ConfigHostModule::nest_metadata`.

## Runtime Integration

- [x] `for_root` va `create_config_service` assign env file vao process env ngay ca khi `skip_process_env` bat, dung voi upstream `assignVariablesToProcess`.
- [x] `create_config_service` khong dong bang env chua validate trong internal config khi service duoc phep doc process env; cache-off se doc gia tri process env moi nhat.
- [x] Env da validate duoc luu dung duong dan `_PROCESS_ENV_VALIDATED` de giu lookup order internal config -> validated env -> process env -> default.
- [x] Khi `skip_process_env` bat, service van co snapshot env file trong internal config de doc duoc gia tri da load ma khong can doc process env.
- [x] Feature `nest-bridge` co `ConfigModule::for_root_runtime` tra ve `ConfigNestRuntimeModule` gom metadata va `NestInMemoryModuleRef` co `ConfigService` instance that.
- [x] Them parity tests cho runtime env assignment, live process env lookup, va Nest runtime module ref.

## `ConfigService`

- [x] Port constructor voi internal config host tu `CONFIGURATION_TOKEN`.
- [x] Port `changes$` thanh Rust stream/broadcast receiver.
- [x] Port `get`.
- [x] Port `getOrThrow`.
- [x] Port `set`.
- [x] Port `setEnvFilePaths`.
- [x] Port `setParser`.
- [x] Port internal lookup order: internal config -> validated env -> process env -> default.
- [x] Port cache behavior cho process env.
- [x] Port `skipProcessEnv`.
- [x] Port validated env lookup qua `VALIDATED_ENV_PROPNAME`.
- [x] Port dotted path get/has/set.
- [x] Port symbol-key behavior bang Rust token/key model phu hop.
- [x] Port `updateInterpolatedEnv`.
- [x] Port error message cua missing config key cho parity.

## Utils

- [x] Port `get-config-token.util.ts`.
- [x] Port `create-config-factory.util.ts`.
- [x] Port `get-registration-token.util.ts`.
- [x] Port `get-default-parser.util.ts`.
- [x] Port `merge-configs.util.ts`.
- [x] Port `register-as.util.ts`.
- [x] Port `utils/index.ts`.
- [x] Dam bao utility names co the trace ve upstream: `get_config_token`, `create_config_provider`, `get_registration_token`, `get_default_parser`, `merge_config_object`, `register_as`.

## Interfaces And Types

- [x] Port `config-module-options.interface.ts`.
- [x] Port `config-factory.interface.ts`.
- [x] Port `config-change-event.interface.ts`.
- [x] Port `config.type.ts`.
- [x] Port `config-object.type.ts`.
- [x] Port `parser.type.ts`.
- [x] Port `path-value.type.ts` bang trait/path extraction phu hop Rust.
- [x] Port `no-infer.type.ts` neu can bang API design thay the, neu khong thi ghi decision.
- [x] Port `interfaces/index.ts` va `types/index.ts`.

## Conditional Module

- [x] Port `ConditionalModule`.
- [x] Port async condition resolution neu upstream co: sync wait loop va async-friendly future API da co.
- [x] Port error/timeout behavior neu co trong tests.
- [x] Port integration voi `ConfigModule` va Nest dynamic module model qua `ModuleImport::Dynamic` va feature optional `nest-bridge` sang `nest::core::ModuleMetadata`.

## Test Parity

- [x] Port `tests/e2e/cache.spec.ts`.
- [x] Port `tests/e2e/custom-parser.spec.ts`.
- [x] Port `tests/e2e/conditional.module.spec.ts`.
- [x] Port `tests/e2e/load-env.spec.ts`.
- [x] Port `tests/e2e/load-env-expanded.spec.ts`.
- [x] Port `tests/e2e/load-env-expanded-ignore-process-env.spec.ts`.
- [x] Port `tests/e2e/for-feature.spec.ts`.
- [x] Port `tests/e2e/override-env.spec.ts`.
- [x] Port `tests/e2e/optional.spec.ts`.
- [x] Port `tests/e2e/optional-generic.spec.ts`.
- [x] Port `tests/e2e/load-symbol-files.spec.ts`.
- [x] Port `tests/e2e/load-priority.spec.ts`.
- [x] Port `tests/e2e/type-inference-validated.spec.ts`.
- [x] Port `tests/e2e/skip-predefined.spec.ts`.
- [x] Port `tests/e2e/update-env.spec.ts`.
- [x] Port `tests/e2e/validate-function.spec.ts`.
- [x] Port `tests/e2e/load-nested-files.spec.ts`.
- [x] Port `tests/e2e/load-multiple-env.spec.ts`.
- [x] Port `tests/e2e/load-files.spec.ts`.
- [x] Port `tests/e2e/load-files-async.spec.ts`: Rust parity bang pre-resolved/awaited async factory registration truoc khi vao sync `ConfigModule` pipeline.
- [x] Port `tests/e2e/validation-schema.spec.ts`.
- [x] Port fixtures trong `tests/src/`: `database.config`, `nested-database.config`, `symbol-database.config`, `app.module`.

## Documentation

- [x] Viet README cho crate `config`.
- [x] Cap nhat README tu scaffold wording sang actual implemented modules/services/utils/types.
- [x] Ghi compatibility matrix voi `@nestjs/config` v4.0.4.
- [x] Ghi API/file mapping TypeScript -> Rust trong `config/PORT_MAP.md`.
- [x] Ghi migration guide tu NestJS TypeScript sang Nestrs Rust.
- [x] Ghi examples: env file, multiple env files, override env, validation, custom parser, for-feature, change stream.
- [x] Ghi attribution/license cho upstream NestJS Config.
- [x] Ghi verification status local: Windows Rust checks da pass; publish dry-run can `--allow-dirty`; package publish la `nestrs-config`, folder/lib import van la `config`.

## Release

- [x] Quyet dinh crate layout: crate doc lap hay member cua workspace `nestrs`.
- [x] Versioning policy map voi upstream `@nestjs/config`.
- [x] Benchmark parse/load/get/set config: `benches/config_benchmarks.rs`, smoke pass voi `NESTRS_CONFIG_BENCH_ITERS=10`.
- [x] Publish dry run: `cargo publish -p nestrs-config --dry-run --allow-dirty` pass package verify local; package publish la `nestrs-config`, folder/lib import van la `config`.
