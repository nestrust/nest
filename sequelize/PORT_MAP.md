# Sequelize Upstream To Rust Map

Baseline upstream: `sequelize-upstream` commit
`1534748aee96f94d072fa01a80477e496ba91ef8`.

Rust ORM replacement decision: `sea-orm` 1.1.x is used for real database
connections because Rust has no Sequelize-compatible decorator/reflection ORM.
The Nest integration layer is ported 1-1 where it maps cleanly to Rust.

| Upstream file | Rust file | Status |
| --- | --- | --- |
| `lib/index.ts` | `src/lib.rs` | Public exports ported |
| `lib/sequelize.constants.ts` | `src/sequelize_constants.rs` | Constants ported |
| `lib/sequelize.module.ts` | `src/sequelize_module.rs` | `forRoot`, `forFeature`, `forRootAsync` ported as Rust methods |
| `lib/sequelize-core.module.ts` | `src/sequelize_core_module.rs` | Dynamic module/provider shape, retry, connection factory, shutdown ported |
| `lib/sequelize.providers.ts` | `src/sequelize_providers.rs` | Model provider metadata ported |
| `lib/entities-metadata.storage.ts` | `src/entities_metadata_storage.rs` | Entity/model metadata registry ported |
| `lib/common/index.ts` | `src/common/mod.rs` | Barrel exports ported |
| `lib/common/sequelize.decorators.ts` | `src/common/sequelize_decorators.rs` | `InjectModel`, `InjectConnection` descriptors ported |
| `lib/common/sequelize.utils.ts` | `src/common/sequelize_utils.rs` | Token helpers, retry, connection name, id generator ported |
| `lib/exceptions/circular-dependency.exception.ts` | `src/exceptions/circular_dependency_exception.rs` | Error message ported |
| `lib/interfaces/index.ts` | `src/interfaces/mod.rs` | Barrel exports ported |
| `lib/interfaces/sequelize-options.interface.ts` | `src/interfaces/sequelize_options_interface.rs` | Options and factory contracts ported |

## Test Map

| Upstream test area | Rust coverage |
| --- | --- |
| `tests/e2e/sequelize.spec.ts` | `tests/sequelize_tokens.rs::for_feature_registers_model_providers_and_entity_metadata` |
| `tests/e2e/sequelize-authenticate.spec.ts` | `tests/postgres_integration.rs` when `NESTRS_SEQUELIZE_POSTGRES_URL` is set |
| `tests/e2e/sequelize-async*.spec.ts` | `tests/sequelize_tokens.rs::async_options_shape_matches_upstream_branches` |
| named/default connection token behavior | `tests/sequelize_tokens.rs::token_helpers_match_upstream_naming_rules` |

## Intentional Rust Mapping

- `sequelize` and `sequelize-typescript` are replaced by `sea-orm`.
- Sequelize `sync()` has no safe 1-1 SeaORM equivalent; migrations are the
  Rust-side replacement. The `synchronize` option is retained for API parity.
- Upstream has no data-source duplicate registry; TypeORM/Sea-only registry
  files were not kept in this crate.
