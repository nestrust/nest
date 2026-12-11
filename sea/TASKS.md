# Sea Port Checklist

Muc tieu: convert `nestjs/typeorm` sang Rust trong crate `sea`, giu cau
truc folder/file/function de trace nguoc ve upstream va dung SeaORM lam ORM
Rust thay the cho Sea.

## Setup

- [x] Clone upstream `nestjs/typeorm` vao `typeorm-upstream/`.
- [x] Baseline upstream: `017a7cf34b74773e99b3fb5d9b15c836604a9a34`.
- [x] Tao Rust crate `Sea/` va add vao workspace.
- [x] Chon ORM Rust thay the: SeaORM 1.1.x.

## 1-1 Structure

- [x] Map `lib/typeorm.module.ts` -> `sea/src/sea_module.rs`.
- [x] Map `lib/typeorm-core.module.ts` -> `sea/src/sea_core_module.rs`.
- [x] Map `lib/typeorm.providers.ts` -> `sea/src/sea_providers.rs`.
- [x] Map `lib/typeorm.constants.ts` -> `sea/src/sea_constants.rs`.
- [x] Map `lib/entities-metadata.storage.ts` -> `sea/src/entities_metadata_storage.rs`.
- [x] Map `lib/data-source-name.registry.ts` -> `sea/src/data_source_name_registry.rs`.
- [x] Map `lib/common/**` -> `sea/src/common/**`.
- [x] Map `lib/exceptions/**` -> `sea/src/exceptions/**`.
- [x] Map `lib/interfaces/**` -> `sea/src/interfaces/**`.

## Behavior

- [x] Port token naming helpers.
- [x] Port duplicate data source registry.
- [x] Port entities metadata storage.
- [x] Port `for_root`, `for_feature`, `for_root_async` metadata shape.
- [x] Port retry helper with async delay.
- [x] Add SeaORM-backed data source factory.
- [x] Add live PostgreSQL integration test against local Docker container `pg`.
- [ ] @todo Add live database integration tests for MySQL/SQLite.
