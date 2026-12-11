use crate::domain::{CreateOrder, InventoryReply, InventoryRequest, Problem, Reservation, Stock};
use nest_outbox::{MySqlOutboxStore, NewOutboxMessage, outbox_schemas::mysql_tables};
use nest_store_kit::{
    MySqlExecutor, MySqlStoreSchema, MySqlTransaction, StoreMigration, mysql::lock_keys::lock_key,
    sqlx,
};
use serde_json::json;

pub const MIGRATIONS: &[StoreMigration] = &[
    StoreMigration {
        version: 1,
        name: "orders_initial",
        up: |prefix| {
            let mut statements = vec![
                format!(
                    "CREATE TABLE `{prefix}_stock` (
                sku varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_bin PRIMARY KEY,
                available int unsigned NOT NULL
            ) ENGINE=InnoDB"
                ),
                format!(
                    "CREATE TABLE `{prefix}_reservation` (
                order_id varchar(64) CHARACTER SET ascii COLLATE ascii_bin PRIMARY KEY,
                sku varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_bin NOT NULL,
                quantity int unsigned NOT NULL CHECK (quantity > 0),
                remaining int unsigned NOT NULL,
                FOREIGN KEY (sku) REFERENCES `{prefix}_stock` (sku)
            ) ENGINE=InnoDB"
                ),
            ];
            statements.extend(mysql_tables(prefix));
            statements
        },
    },
    StoreMigration {
        version: 2,
        name: "outbox_retry_and_inbox",
        up: nest_outbox::outbox_schemas::mysql_retry_tables,
    },
];

#[derive(Clone)]
pub struct MySqlInventoryStore {
    db: MySqlExecutor,
    outbox: MySqlOutboxStore,
}

impl MySqlInventoryStore {
    pub async fn open(db: MySqlExecutor) -> Result<Self, String> {
        MySqlStoreSchema::new("orders", MIGRATIONS.to_vec())
            .map_err(|error| error.to_string())?
            .ready(&db, true)
            .await
            .map_err(|error| error.to_string())?;
        sqlx::query(
            "INSERT INTO orders_stock (sku, available) VALUES ('DESK', 5), ('LAMP', 3)
             ON DUPLICATE KEY UPDATE available = orders_stock.available",
        )
        .execute(db.pool())
        .await
        .map_err(|error| error.to_string())?;
        let outbox =
            MySqlOutboxStore::new(db.clone(), "orders").map_err(|error| error.to_string())?;
        Ok(Self { db, outbox })
    }

    pub fn outbox(&self) -> MySqlOutboxStore {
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
                        Default::default(),
                    )
                    .await
                    .map(InventoryReply::Reserved)
            }
            InventoryRequest::Stock(sku) => {
                let available =
                    sqlx::query_scalar("SELECT available FROM orders_stock WHERE sku = ?")
                        .bind(&sku)
                        .fetch_optional(self.db.pool())
                        .await?
                        .ok_or(Problem::UnknownProduct)?;
                Ok(InventoryReply::Stock(Stock { sku, available }))
            }
        }
    }
}

async fn reserve(
    tx: &mut MySqlTransaction<'_>,
    order: CreateOrder,
    outbox: &MySqlOutboxStore,
) -> Result<Reservation, Problem> {
    lock_key(tx, "orders", &order.order_id)
        .await
        .map_err(|error| {
            eprintln!("MySQL reservation lock: {error}");
            Problem::Storage
        })?;
    let existing: Option<(String, u32, u32)> = sqlx::query_as(
        "SELECT sku COLLATE utf8mb4_0900_ai_ci, quantity, remaining
         FROM orders_reservation WHERE order_id = ?",
    )
    .bind(&order.order_id)
    .fetch_optional(&mut **tx)
    .await?;
    if let Some((sku, quantity, remaining)) = existing {
        if sku != order.sku || quantity != order.quantity {
            return Err(Problem::OrderConflict);
        }
        return Ok(Reservation {
            order_id: order.order_id,
            sku,
            quantity,
            remaining,
            created: false,
        });
    }

    let available: u32 =
        sqlx::query_scalar("SELECT available FROM orders_stock WHERE sku = ? FOR UPDATE")
            .bind(&order.sku)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or(Problem::UnknownProduct)?;
    let remaining = available
        .checked_sub(order.quantity)
        .ok_or(Problem::InsufficientStock)?;
    sqlx::query("UPDATE orders_stock SET available = ? WHERE sku = ?")
        .bind(remaining)
        .bind(&order.sku)
        .execute(&mut **tx)
        .await?;
    sqlx::query(
        "INSERT INTO orders_reservation (order_id, sku, quantity, remaining) VALUES (?, ?, ?, ?)",
    )
    .bind(&order.order_id)
    .bind(&order.sku)
    .bind(order.quantity)
    .bind(remaining)
    .execute(&mut **tx)
    .await?;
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
