use nest_store_kit::cli::{CliStoreSchema, SqlDialect};

pub const SCHEMAS: &[CliStoreSchema] = &[
    CliStoreSchema {
        dialect: SqlDialect::Postgres,
        default_schema: "orders",
        migrations: super::postgres::MIGRATIONS,
    },
    CliStoreSchema {
        dialect: SqlDialect::MySql,
        default_schema: "orders",
        migrations: super::mysql::MIGRATIONS,
    },
];
