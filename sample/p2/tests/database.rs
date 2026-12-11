use nest_drizzle::{DrizzleDatabase, DrizzleModule, get_drizzle_token};
use nest_locks::{LockStore, Locks, LocksOptions, PostgresLockStore};
use nest_store_kit::{MySqlStoreSchema, PgExecutor, StoreMigration, StoreSchema, sqlx};
use nest_workflows::{
    PostgresWorkflows, StepOutcome, WorkflowDefinition, WorkflowPolicy, WorkflowStep,
};
use serde_json::json;
use std::{sync::Arc, time::Duration};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires the P2 PostgreSQL container"]
async fn postgres_leases_and_durable_workflows() {
    let pg = PgExecutor::connect(&std::env::var("P2_POSTGRES_URL").unwrap(), 6)
        .await
        .unwrap();
    StoreSchema::new("p2_locks", nest_locks::MIGRATIONS)
        .unwrap()
        .migrate(&pg)
        .await
        .unwrap();
    StoreSchema::new("p2_workflows", nest_workflows::MIGRATIONS)
        .unwrap()
        .migrate(&pg)
        .await
        .unwrap();

    let store = Arc::new(PostgresLockStore::new(pg.clone(), "p2_locks").unwrap());
    let locks = Locks::new(
        store.clone(),
        LocksOptions {
            ttl: Duration::from_secs(2),
            store_timeout: Duration::from_millis(600),
        },
    )
    .unwrap();
    let ready = tokio::sync::Notify::new();
    let release = tokio::sync::Notify::new();
    let (ready_first, release_first) = (&ready, &release);
    let (first, other) = tokio::join!(
        locks.with_lock("nightly", |lease| async move {
            ready_first.notify_one();
            release_first.notified().await;
            assert!(!lease.signal.is_cancelled());
            lease.fencing_token
        }),
        async {
            ready.notified().await;
            tokio::time::sleep(Duration::from_millis(2250)).await;
            let busy = locks.with_lock("nightly", |_| async {}).await.unwrap();
            release.notify_one();
            busy
        }
    );
    assert_eq!(first.unwrap(), Some(1));
    assert_eq!(other, None);
    let fence = store
        .acquire("nightly", "later", Duration::from_secs(3))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(fence, 2);
    assert!(!store.release("nightly", "old", 1).await.unwrap());
    assert!(store.release("nightly", "later", fence).await.unwrap());

    let factory = |db: PgExecutor| {
        PostgresWorkflows::new(
            db,
            "p2_workflows",
            WorkflowPolicy {
                retry_delay: Duration::ZERO,
                max_attempts: 2,
                ..Default::default()
            },
            [
                WorkflowDefinition {
                    name: "orders".into(),
                    steps: vec![
                        WorkflowStep::new("reserve", |ctx| async move {
                            assert_eq!(ctx.idempotency_key, "a:0:run");
                            Ok(StepOutcome::Sleep {
                                output: ctx.input,
                                delay: Duration::from_millis(120),
                            })
                        }),
                        WorkflowStep::new("approval", |ctx| async move {
                            Ok(StepOutcome::WaitForSignal {
                                output: ctx.input,
                                name: "confirm".into(),
                            })
                        }),
                        WorkflowStep::new("complete", |ctx| async move {
                            Ok(StepOutcome::Complete(json!([ctx.input, ctx.signal])))
                        }),
                    ],
                },
                WorkflowDefinition {
                    name: "undo".into(),
                    steps: vec![
                        WorkflowStep::new("reserve", |_| async {
                            Ok(StepOutcome::Continue(json!("reserved")))
                        })
                        .compensate_with(|ctx| async move {
                            assert_eq!(ctx.input, "reserved");
                            Ok(())
                        }),
                        WorkflowStep::new("fail", |_| async { Err("unavailable".into()) }),
                    ],
                },
            ],
        )
        .unwrap()
    };
    let engine = factory(pg.clone());
    assert!(engine.start("a", "orders", &json!(17)).await.unwrap());
    assert!(!engine.start("a", "orders", &json!(17)).await.unwrap());
    let (a, b) = tokio::join!(engine.run_once(), engine.run_once());
    assert_ne!(a.unwrap(), b.unwrap());
    assert!(!engine.run_once().await.unwrap());
    drop(engine);

    tokio::time::sleep(Duration::from_millis(145)).await;
    let engine = factory(pg.clone());
    assert!(engine.run_once().await.unwrap());
    assert_eq!(engine.status("a").await.unwrap().unwrap().0, "waiting");
    assert!(!engine.run_once().await.unwrap());
    assert!(engine.signal("a", "confirm", &json!(true)).await.unwrap());
    assert!(!engine.signal("a", "confirm", &json!(true)).await.unwrap());
    assert!(engine.run_once().await.unwrap());
    assert_eq!(
        engine.status("a").await.unwrap().unwrap(),
        ("completed".into(), json!([17, true]))
    );

    engine.start("b", "undo", &json!(null)).await.unwrap();
    for _ in 0..4 {
        assert!(engine.run_once().await.unwrap());
    }
    assert_eq!(engine.status("b").await.unwrap().unwrap().0, "failed");
    let compensated: bool =
        sqlx::query_scalar("SELECT compensated FROM p2_workflows.steps WHERE run_id='b'")
            .fetch_one(pg.pool())
            .await
            .unwrap();
    assert!(compensated);

    engine.start("crashed", "undo", &json!(null)).await.unwrap();
    sqlx::query(
        "UPDATE p2_workflows.runs SET state='running', attempts=2,
        lease_id='former-instance', lease_until=clock_timestamp()-interval '1 second'
        WHERE id='crashed'",
    )
    .execute(pg.pool())
    .await
    .unwrap();
    let restarted = factory(pg.clone());
    assert!(restarted.run_once().await.unwrap());
    assert_eq!(
        restarted.status("crashed").await.unwrap().unwrap().0,
        "failed"
    );
    let journal: i64 =
        sqlx::query_scalar("SELECT count(*) FROM p2_workflows.steps WHERE run_id='crashed'")
            .fetch_one(pg.pool())
            .await
            .unwrap();
    assert_eq!(journal, 0);
}

#[tokio::test]
#[ignore = "requires the P2 MySQL container"]
async fn drizzle_registers_named_mysql_and_migrates() {
    let db = DrizzleDatabase::mysql(&std::env::var("P2_MYSQL_URL").unwrap(), 3)
        .await
        .unwrap();
    let migrations = vec![StoreMigration {
        version: 1,
        name: "create_orders",
        up: |prefix| {
            vec![format!(
                "CREATE TABLE `{prefix}_orders` (id integer PRIMARY KEY)"
            )]
        },
    }];
    let schema = MySqlStoreSchema::new("p2_drizzle", migrations).unwrap();
    assert_eq!(db.migrate_mysql(&schema).await.unwrap(), [1]);
    let module = DrizzleModule::for_root(Some("orders"), db);
    let app = nest_core::NestFactory::createApplicationContext(&module, Default::default())
        .await
        .unwrap();
    let db = app
        .get(&get_drizzle_token(Some("orders")), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<DrizzleDatabase>()
        .unwrap();
    let DrizzleDatabase::MySql(db) = db.as_ref() else {
        panic!("expected registered MySQL connection");
    };
    sqlx::query("INSERT INTO p2_drizzle_orders VALUES (?)")
        .bind(7_i32)
        .execute(db.pool())
        .await
        .unwrap();
    let found: i32 = sqlx::query_scalar("SELECT id FROM p2_drizzle_orders")
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(found, 7);
    app.close(None).await.unwrap();
}
