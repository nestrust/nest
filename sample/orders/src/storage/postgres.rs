use crate::domain::{CreateOrder, InventoryReply, InventoryRequest, Problem, Reservation, Stock};
use nest_outbox::{NewOutboxMessage, PostgresOutboxStore};
use nest_store_kit::{
    PgExecutor, SqlIsolationLevel, SqlTransaction, SqlTransactionOptions, StoreMigration,
    StoreSchema, postgres::advisory_lock::advisory_lock, sqlx,
};
use serde_json::json;

pub const MIGRATIONS: &[StoreMigration] = &[
    StoreMigration {
        version: 1,
        name: "orders_initial",
        up: |schema| {
            vec![
                format!(
                    "CREATE TABLE {schema}.stock (
            sku text PRIMARY KEY,
            available integer NOT NULL CHECK (available >= 0)
        )"
                ),
                format!(
                    "CREATE TABLE {schema}.reservation (
            order_id text PRIMARY KEY,
            sku text NOT NULL REFERENCES {schema}.stock(sku),
            quantity integer NOT NULL CHECK (quantity > 0),
            remaining integer NOT NULL CHECK (remaining >= 0)
        )"
                ),
                format!(
                    "CREATE TABLE {schema}.outbox (
            id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
            order_id text NOT NULL UNIQUE REFERENCES {schema}.reservation(order_id),
            topic text NOT NULL,
            payload jsonb NOT NULL,
            published_at timestamptz
        )"
                ),
                format!(
                    "CREATE INDEX outbox_pending ON {schema}.outbox(id) WHERE published_at IS NULL"
                ),
                format!("INSERT INTO {schema}.stock VALUES ('DESK', 5), ('LAMP', 3)"),
            ]
        },
    },
    StoreMigration {
        version: 2,
        name: "outbox_message_key",
        up: |schema| {
            vec![format!(
                "ALTER TABLE {schema}.outbox RENAME COLUMN order_id TO message_key"
            )]
        },
    },
    StoreMigration {
        version: 3,
        name: "outbox_retry_and_inbox",
        up: nest_outbox::outbox_schemas::postgres_retry_tables,
    },
];

#[derive(Clone)]
pub struct PostgresInventoryStore {
    db: PgExecutor,
    outbox: PostgresOutboxStore,
}

impl PostgresInventoryStore {
    pub async fn open(db: PgExecutor) -> Result<Self, String> {
        StoreSchema::new("orders", MIGRATIONS.to_vec())
            .map_err(|error| error.to_string())?
            .ready(&db, true)
            .await
            .map_err(|error| error.to_string())?;
        let outbox =
            PostgresOutboxStore::new(db.clone(), "orders").map_err(|error| error.to_string())?;
        Ok(Self { db, outbox })
    }

    pub fn outbox(&self) -> PostgresOutboxStore {
        self.outbox.clone()
    }

    pub async fn call(&self, request: InventoryRequest) -> Result<InventoryReply, Problem> {
        match request {
            InventoryRequest::Reserve(order) => {
                order.validate()?;
                let outbox = self.outbox.clone();
                self.db
                    .transaction(
                        move |tx| Box::pin(async move { reserve(tx, order, &outbox).await }),
                        SqlTransactionOptions {
                            isolation_level: Some(SqlIsolationLevel::ReadCommitted),
                            ..Default::default()
                        },
                    )
                    .await
                    .map(InventoryReply::Reserved)
            }
            InventoryRequest::Stock(sku) => {
                let available: i32 =
                    sqlx::query_scalar("SELECT available FROM orders.stock WHERE sku = $1")
                        .bind(&sku)
                        .fetch_optional(self.db.pool())
                        .await?
                        .ok_or(Problem::UnknownProduct)?;
                Ok(InventoryReply::Stock(Stock {
                    sku,
                    available: available as u32,
                }))
            }
        }
    }
}

async fn reserve(
    tx: &mut SqlTransaction<'_>,
    order: CreateOrder,
    outbox: &PostgresOutboxStore,
) -> Result<Reservation, Problem> {
    advisory_lock(tx, &format!("orders:reservation:{}", order.order_id)).await?;
    let existing: Option<(String, i32, i32)> = sqlx::query_as(
        "SELECT sku, quantity, remaining FROM orders.reservation WHERE order_id = $1",
    )
    .bind(&order.order_id)
    .fetch_optional(&mut **tx)
    .await?;
    if let Some((sku, quantity, remaining)) = existing {
        if sku != order.sku || quantity as u32 != order.quantity {
            return Err(Problem::OrderConflict);
        }
        return Ok(Reservation {
            order_id: order.order_id,
            sku,
            quantity: quantity as u32,
            remaining: remaining as u32,
            created: false,
        });
    }

    let available: i32 =
        sqlx::query_scalar("SELECT available FROM orders.stock WHERE sku = $1 FOR UPDATE")
            .bind(&order.sku)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or(Problem::UnknownProduct)?;
    let remaining = (available as u32)
        .checked_sub(order.quantity)
        .ok_or(Problem::InsufficientStock)?;
    sqlx::query("UPDATE orders.stock SET available = $1 WHERE sku = $2")
        .bind(remaining as i32)
        .bind(&order.sku)
        .execute(&mut **tx)
        .await?;
    sqlx::query("INSERT INTO orders.reservation (order_id, sku, quantity, remaining) VALUES ($1, $2, $3, $4)")
        .bind(&order.order_id).bind(&order.sku).bind(order.quantity as i32).bind(remaining as i32)
        .execute(&mut **tx).await?;
    let reservation = Reservation {
        order_id: order.order_id,
        sku: order.sku,
        quantity: order.quantity,
        remaining,
        created: true,
    };
    outbox
        .enqueue(
            tx,
            NewOutboxMessage {
                key: &reservation.order_id,
                topic: "order.created",
                payload: &json!(reservation),
            },
        )
        .await?;
    Ok(reservation)
}
