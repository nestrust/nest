# nestrs-mongoose

Rust port of `@nestjs/mongoose` 11.0.4 from `mongoose-upstream`.

There is no mature Rust crate that is a drop-in replacement for Mongoose and
also preserves NestJS module/provider behavior. This crate therefore keeps the
upstream `@nestjs/mongoose` surface and uses the official `mongodb` Rust driver
as the database backend.

## Upstream Map

| Upstream | Rust |
| --- | --- |
| `lib/mongoose.module.ts` | `src/mongoose_module.rs` |
| `lib/mongoose-core.module.ts` | `src/mongoose_core_module.rs` |
| `lib/mongoose.providers.ts` | `src/mongoose_providers.rs` |
| `lib/mongoose.constants.ts` | `src/mongoose_constants.rs` |
| `lib/common/mongoose.utils.ts` | `src/common/mongoose_utils.rs` |
| `lib/common/mongoose.decorators.ts` | `src/common/mongoose_decorators.rs` |
| `lib/decorators/*.ts` | `src/decorators/*_decorator.rs` |
| `lib/factories/*.ts` | `src/factories/*_factory.rs` |
| `lib/interfaces/*.ts` | `src/interfaces/*_interface.rs` |
| `lib/metadata/*.ts` | `src/metadata/*_metadata_interface.rs` |
| `lib/pipes/*.ts` | `src/pipes/*_pipe.rs` |
| `lib/storages/type-metadata.storage.ts` | `src/storages/type_metadata_storage.rs` |
| `lib/utils/*.ts` | `src/utils/*_util.rs` |

Public functions retain upstream names such as `forRoot`, `forFeature`,
`getModelToken`, and `createMongooseProviders`, with snake_case aliases where
the Rust API benefits from them.
