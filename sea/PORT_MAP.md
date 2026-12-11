# Sea Upstream To Rust Map

Baseline upstream: `typeorm-upstream` commit `017a7cf34b74773e99b3fb5d9b15c836604a9a34`.

Rust ORM replacement decision: SeaORM 1.1.x is used as the backend for
`DataSource` creation because Rust has no TypeORM-compatible decorator and
runtime-reflection ORM. The Nest integration layer is ported 1-1.

| Upstream file | Rust file | Status |
| --- | --- | --- |
| `lib/index.ts` | `src/lib.rs` | Public exports ported |
| `lib/typeorm.constants.ts` | `src/sea_constants.rs` | Constants ported |
| `lib/typeorm.module.ts` | `src/sea_module.rs` | `forRoot`, `forFeature`, `forRootAsync` ported as Rust methods |
| `lib/typeorm-core.module.ts` | `src/sea_core_module.rs` | Dynamic module/provider shape, registry, retry, SeaORM factory ported |
| `lib/typeorm.providers.ts` | `src/sea_providers.rs` | Repository provider metadata ported |
| `lib/data-source-name.registry.ts` | `src/data_source_name_registry.rs` | Duplicate-name registry ported |
| `lib/entities-metadata.storage.ts` | `src/entities_metadata_storage.rs` | Entity metadata registry ported |
| `lib/common/index.ts` | `src/common/mod.rs` | Barrel exports ported |
| `lib/common/typeorm-compat.ts` | `src/common/sea_compat.rs` | Compatibility markers ported |
| `lib/common/typeorm.decorators.ts` | `src/common/sea_decorators.rs` | Injection descriptor helpers ported |
| `lib/common/typeorm.utils.ts` | `src/common/sea_utils.rs` | Token helpers, retry, data source name, id generator ported |
| `lib/exceptions/circular-dependency.exception.ts` | `src/exceptions/circular_dependency_exception.rs` | Error message ported |
| `lib/exceptions/duplicate-data-source.exception.ts` | `src/exceptions/duplicate_data_source_exception.rs` | Error message ported |
| `lib/interfaces/index.ts` | `src/interfaces/mod.rs` | Barrel exports ported |
| `lib/interfaces/entity-class-or-schema.type.ts` | `src/interfaces/entity_class_or_schema_type.rs` | Rust enum descriptor ported |
| `lib/interfaces/typeorm-options.interface.ts` | `src/interfaces/sea_options_interface.rs` | Options and factory contracts ported |

## Test Map

| Upstream test | Rust coverage |
| --- | --- |
| `tests/e2e/Sea-module.spec.ts` | `tests/Sea_tokens.rs::for_root_name_argument_overrides_options_name` |
| `tests/e2e/Sea-duplicate-data-source.spec.ts` | `tests/Sea_tokens.rs::duplicate_data_source_registry_rejects_reused_names` |
| `tests/e2e/Sea.spec.ts` | `tests/Sea_tokens.rs::for_feature_registers_repository_providers_and_entity_metadata` |
| `tests/e2e/Sea-schema.spec.ts` | `tests/Sea_tokens.rs::token_helpers_match_upstream_naming_rules` |
| `tests/e2e/Sea-async*.spec.ts` | `tests/Sea_tokens.rs::async_options_shape_matches_upstream_branches` |

## Remaining Live Integration Work

- Add database-backed SeaORM integration tests for SQLite/MySQL.
- Add examples that show `SeaModule::create_data_source_factory` with real
  SeaORM entities.
