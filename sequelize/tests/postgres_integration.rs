use sea_orm::{ConnectionTrait, DbBackend, Statement};
use sequelize::{SequelizeCoreModule, SequelizeModuleOptions};

#[tokio::test]
async fn sequelize_core_module_connects_to_configured_postgres_and_runs_queries() {
    let Ok(url) = std::env::var("NESTRS_SEQUELIZE_POSTGRES_URL") else {
        eprintln!("skipping live test: set NESTRS_SEQUELIZE_POSTGRES_URL");
        return;
    };
    let mut module =
        SequelizeCoreModule::new(SequelizeModuleOptions::named("pg_live").with_uri(url));

    module
        .initialize()
        .await
        .expect("configured postgres connection should initialize");
    assert!(module.is_initialized());
    let db = module
        .connection()
        .expect("connection should be available")
        .clone();

    db.execute(Statement::from_string(
        DbBackend::Postgres,
        "DROP TABLE IF EXISTS nestrs_sequelize_live_photos".to_string(),
    ))
    .await
    .expect("drop old test table");
    db.execute(Statement::from_string(
        DbBackend::Postgres,
        "CREATE TABLE nestrs_sequelize_live_photos (
            id SERIAL PRIMARY KEY,
            name TEXT NOT NULL
        )"
        .to_string(),
    ))
    .await
    .expect("create test table");
    db.execute(Statement::from_string(
        DbBackend::Postgres,
        "INSERT INTO nestrs_sequelize_live_photos (name) VALUES ('first-photo')".to_string(),
    ))
    .await
    .expect("insert test row");

    let row = db
        .query_one(Statement::from_string(
            DbBackend::Postgres,
            "SELECT name FROM nestrs_sequelize_live_photos WHERE id = 1".to_string(),
        ))
        .await
        .expect("select query should succeed")
        .expect("inserted row should exist");
    let name: String = row.try_get("", "name").expect("name column should decode");
    assert_eq!(name, "first-photo");

    db.execute(Statement::from_string(
        DbBackend::Postgres,
        "DROP TABLE nestrs_sequelize_live_photos".to_string(),
    ))
    .await
    .expect("cleanup test table");

    module
        .on_application_shutdown()
        .await
        .expect("shutdown should close connection");
    assert!(!module.is_initialized());
}
