# Sequelize Port Checklist

Muc tieu: convert `nestjs/sequelize` sang Rust trong crate `sequelize`, giu cau
truc folder/file/function de trace nguoc ve upstream va dung `sea-orm` lam ORM
Rust thay the cho Sequelize.

## Setup

- [x] Clone upstream `nestjs/sequelize` vao `sequelize-upstream/`.
- [x] Tao Rust crate `sequelize/` va add vao workspace.
- [x] Xac minh khong co Sequelize-compatible Rust ORM mature/drop-in.
- [x] Chon ORM Rust thay the: `sea-orm` 1.1.x.

## 1-1 Structure

- [x] Map `lib/sequelize.module.ts` -> `sequelize/src/sequelize_module.rs`.
- [x] Map `lib/sequelize-core.module.ts` -> `sequelize/src/sequelize_core_module.rs`.
- [x] Map `lib/sequelize.providers.ts` -> `sequelize/src/sequelize_providers.rs`.
- [x] Map `lib/sequelize.constants.ts` -> `sequelize/src/sequelize_constants.rs`.
- [x] Map `lib/entities-metadata.storage.ts` -> `sequelize/src/entities_metadata_storage.rs`.
- [x] Map `lib/common/**` -> `sequelize/src/common/**`.
- [x] Map `lib/exceptions/**` -> `sequelize/src/exceptions/**`.
- [x] Map `lib/interfaces/**` -> `sequelize/src/interfaces/**`.

## Behavior

- [x] Port token naming helpers: `get_model_token`, `get_connection_token`, `get_connection_prefix`.
- [x] Port `InjectModel` and `InjectConnection` as injection descriptors.
- [x] Port entities metadata storage by connection.
- [x] Port `for_root`, `for_feature`, `for_root_async` metadata shape.
- [x] Port retry helper with async delay.
- [x] Add SeaORM-backed connection factory.
- [x] Add env-gated PostgreSQL integration test.
- [ ] @todo Add live database integration tests for MySQL/SQLite.
