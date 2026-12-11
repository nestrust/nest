use std::{num::NonZeroU32, time::Duration};

use nest_outbox::{
    Delivery, MySqlOutboxStore, NewOutboxMessage, OutboxInboxService, OutboxRelay, OutboxRetry,
    OutboxStore, PostgresOutboxStore,
    outbox_schemas::{MYSQL_MIGRATIONS, POSTGRES_MIGRATIONS},
};
use nest_store_kit::{MySqlExecutor, MySqlStoreSchema, PgExecutor, StoreSchema};
use serde_json::json;

const SCHEMA: &str = "p1_outbox";

#[tokio::test]
#[ignore = "requires the P1 PostgreSQL container"]
async fn postgres_outbox_retry_dead_letter_redrive_and_inbox() {
    let db = PgExecutor::connect(&std::env::var("P1_POSTGRES_URL").unwrap(), 4)
        .await
        .unwrap();
    let schema = StoreSchema::new(SCHEMA, POSTGRES_MIGRATIONS).unwrap();
    assert_eq!(schema.migrate(&db).await.unwrap(), [1, 2]);
    let store = PostgresOutboxStore::new(db.clone(), SCHEMA).unwrap();
    let mut tx = db.begin(Default::default()).await.unwrap();
    let id = store
        .enqueue(&mut tx, message(&json!({"order": 42})))
        .await
        .unwrap();
    tx.commit().await.unwrap();
    check_delivery(OutboxStore::Postgres(store), id).await;

    let inbox = OutboxInboxService::postgres(SCHEMA).unwrap();
    let mut tx = db.begin(Default::default()).await.unwrap();
    assert!(
        inbox
            .record_postgres(&mut tx, "orders", "42")
            .await
            .unwrap()
    );
    tx.rollback().await.unwrap();
    let mut tx = db.begin(Default::default()).await.unwrap();
    assert!(
        inbox
            .record_postgres(&mut tx, "orders", "42")
            .await
            .unwrap()
    );
    tx.commit().await.unwrap();
    let mut tx = db.begin(Default::default()).await.unwrap();
    assert!(
        !inbox
            .record_postgres(&mut tx, "orders", "42")
            .await
            .unwrap()
    );
    assert!(
        inbox
            .record_postgres(&mut tx, "billing", "42")
            .await
            .unwrap()
    );
    tx.commit().await.unwrap();
}

#[tokio::test]
#[ignore = "requires the P1 MySQL container"]
async fn mysql_outbox_retry_dead_letter_redrive_and_inbox() {
    let db = MySqlExecutor::connect(&std::env::var("P1_MYSQL_URL").unwrap(), 4)
        .await
        .unwrap();
    let schema = MySqlStoreSchema::new(SCHEMA, MYSQL_MIGRATIONS).unwrap();
    assert_eq!(schema.migrate(&db).await.unwrap(), [1, 2]);
    let store = MySqlOutboxStore::new(db.clone(), SCHEMA).unwrap();
    let mut tx = db.begin(Default::default()).await.unwrap();
    let id = store
        .enqueue(&mut tx, message(&json!({"order": 42})))
        .await
        .unwrap();
    tx.commit().await.unwrap();
    check_delivery(OutboxStore::MySql(store), id).await;

    let inbox = OutboxInboxService::mysql(SCHEMA).unwrap();
    let mut tx = db.begin(Default::default()).await.unwrap();
    assert!(inbox.record_mysql(&mut tx, "orders", "42").await.unwrap());
    tx.rollback().await.unwrap();
    let mut tx = db.begin(Default::default()).await.unwrap();
    assert!(inbox.record_mysql(&mut tx, "orders", "42").await.unwrap());
    tx.commit().await.unwrap();
    let mut tx = db.begin(Default::default()).await.unwrap();
    assert!(!inbox.record_mysql(&mut tx, "orders", "42").await.unwrap());
    assert!(inbox.record_mysql(&mut tx, "billing", "42").await.unwrap());
    tx.commit().await.unwrap();
}

fn message(payload: &serde_json::Value) -> NewOutboxMessage<'_> {
    NewOutboxMessage {
        key: "order:42",
        topic: "orders.created",
        payload,
    }
}

async fn check_delivery(store: OutboxStore, id: i64) {
    let relay = OutboxRelay::new(store.clone(), Duration::from_secs(2));
    let options = OutboxRetry {
        attempts: NonZeroU32::new(2).unwrap(),
        delay: Duration::from_millis(400),
        max_delay: Duration::from_millis(400),
    };
    let reject = |_| async { Err("broker unavailable".into()) };
    assert_eq!(
        relay.run_once_with_retry(options, reject).await.unwrap(),
        Delivery::Rescheduled(id)
    );
    assert_eq!(
        relay.run_once_with_retry(options, reject).await.unwrap(),
        Delivery::Idle
    );
    tokio::time::sleep(Duration::from_millis(420)).await;
    // Rebuild the relay to verify the retry count comes from the database.
    let relay = OutboxRelay::new(store, Duration::from_secs(2));
    assert_eq!(
        relay.run_once_with_retry(options, reject).await.unwrap(),
        Delivery::DeadLettered(id)
    );
    assert_eq!(
        relay.run_once_with_retry(options, reject).await.unwrap(),
        Delivery::Idle
    );
    assert!(relay.redrive(id).await.unwrap());
    assert!(!relay.redrive(id).await.unwrap());
    let published = relay
        .run_once_with_retry(options, |message| async move {
            assert_eq!(message.topic, "orders.created");
            assert_eq!(message.payload, json!({"order": 42}));
            Ok(())
        })
        .await
        .unwrap();
    assert_eq!(published, Delivery::Published(id));
    assert_eq!(
        relay.run_once_with_retry(options, reject).await.unwrap(),
        Delivery::Idle
    );
}
