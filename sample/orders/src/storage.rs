use crate::domain::{CreateOrder, InventoryReply, InventoryRequest, Problem, Reservation, Stock};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use std::{path::PathBuf, sync::Arc, time::Duration};
use tokio::sync::Mutex;

pub mod migrations;
pub mod mysql;
pub mod postgres;
use mysql::MySqlInventoryStore;
use postgres::PostgresInventoryStore;

#[derive(Clone)]
pub enum InventoryStore {
    Sqlite(Arc<Mutex<Connection>>),
    Postgres(PostgresInventoryStore),
    MySql(MySqlInventoryStore),
}

impl From<rusqlite::Error> for Problem {
    fn from(error: rusqlite::Error) -> Self {
        eprintln!("SQLite: {error}");
        Self::Storage
    }
}

impl From<nest_store_kit::sqlx::Error> for Problem {
    fn from(error: nest_store_kit::sqlx::Error) -> Self {
        eprintln!("SQL storage: {error}");
        Self::Storage
    }
}

impl InventoryStore {
    pub async fn open(path: PathBuf) -> Result<Self, String> {
        let db = tokio::task::spawn_blocking(move || {
            let db = Connection::open(path)?;
            db.busy_timeout(Duration::from_secs(3))?;
            db.execute_batch(
                "PRAGMA foreign_keys=ON;
                 PRAGMA journal_mode=WAL;
                 CREATE TABLE IF NOT EXISTS stock (
                     sku TEXT PRIMARY KEY,
                     available INTEGER NOT NULL CHECK(available >= 0)
                 );
                 CREATE TABLE IF NOT EXISTS reservation (
                     order_id TEXT PRIMARY KEY,
                     sku TEXT NOT NULL REFERENCES stock(sku),
                     quantity INTEGER NOT NULL CHECK(quantity > 0),
                     remaining INTEGER NOT NULL CHECK(remaining >= 0)
                 );
                 INSERT OR IGNORE INTO stock VALUES ('DESK', 5), ('LAMP', 3);",
            )?;
            Ok::<_, rusqlite::Error>(db)
        })
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?;
        Ok(Self::Sqlite(Arc::new(Mutex::new(db))))
    }

    pub async fn call(&self, request: InventoryRequest) -> Result<InventoryReply, Problem> {
        let db = match self {
            Self::Sqlite(db) => db,
            Self::Postgres(db) => return db.call(request).await,
            Self::MySql(db) => return db.call(request).await,
        };
        // Wait for the one SQLite connection without taking a blocking worker.
        let mut db = db.clone().lock_owned().await;
        tokio::task::spawn_blocking(move || match request {
            InventoryRequest::Reserve(order) => {
                reserve(&mut db, order).map(InventoryReply::Reserved)
            }
            InventoryRequest::Stock(sku) => stock(&db, &sku).map(InventoryReply::Stock),
        })
        .await
        .map_err(|error| {
            eprintln!("Inventory worker: {error}");
            Problem::Storage
        })?
    }
}

fn stock(db: &Connection, sku: &str) -> Result<Stock, Problem> {
    let available = db
        .query_row("SELECT available FROM stock WHERE sku = ?1", [sku], |row| {
            row.get(0)
        })
        .optional()?
        .ok_or(Problem::UnknownProduct)?;
    Ok(Stock {
        sku: sku.into(),
        available,
    })
}

fn reserve(db: &mut Connection, order: CreateOrder) -> Result<Reservation, Problem> {
    order.validate()?;
    let transaction = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let existing: Option<Reservation> = transaction
        .query_row(
            "SELECT sku, quantity, remaining FROM reservation WHERE order_id = ?1",
            [&order.order_id],
            |row| {
                Ok(Reservation {
                    order_id: order.order_id.clone(),
                    sku: row.get(0)?,
                    quantity: row.get(1)?,
                    remaining: row.get(2)?,
                    created: false,
                })
            },
        )
        .optional()?;
    if let Some(reservation) = existing {
        if reservation.sku == order.sku && reservation.quantity == order.quantity {
            transaction.commit()?;
            return Ok(reservation);
        }
        return Err(Problem::OrderConflict);
    }
    let current = stock(&transaction, &order.sku)?;
    let remaining = current
        .available
        .checked_sub(order.quantity)
        .ok_or(Problem::InsufficientStock)?;

    transaction.execute(
        "UPDATE stock SET available = ?1 WHERE sku = ?2",
        params![remaining, order.sku],
    )?;
    transaction.execute(
        "INSERT INTO reservation(order_id, sku, quantity, remaining) VALUES (?1, ?2, ?3, ?4)",
        params![order.order_id, order.sku, order.quantity, remaining],
    )?;
    transaction.commit()?;
    Ok(Reservation {
        order_id: order.order_id,
        sku: order.sku,
        quantity: order.quantity,
        remaining,
        created: true,
    })
}
