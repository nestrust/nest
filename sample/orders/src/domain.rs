use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, class_validator::Validate, utoipa::ToSchema)]
pub struct CreateOrder {
    #[validate(IsNotEmpty, MaxLength(64))]
    pub order_id: String,
    #[validate(IsNotEmpty)]
    pub sku: String,
    pub quantity: u32,
}

impl CreateOrder {
    pub fn validate(&self) -> Result<(), Problem> {
        if self.order_id.is_empty()
            || self.order_id.len() > 64
            || !self
                .order_id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            || self.sku.is_empty()
            || self.quantity == 0
            || self.quantity > 100
        {
            return Err(Problem::InvalidOrder);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Reservation {
    pub order_id: String,
    pub sku: String,
    pub quantity: u32,
    pub remaining: u32,
    pub created: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Stock {
    pub sku: String,
    pub available: u32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "action", content = "data", rename_all = "snake_case")]
pub enum InventoryRequest {
    Reserve(CreateOrder),
    Stock(String),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum InventoryReply {
    Reserved(Reservation),
    Stock(Stock),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Problem {
    InvalidOrder,
    UnknownProduct,
    InsufficientStock,
    OrderConflict,
    Unavailable,
    Storage,
}

impl Problem {
    pub fn message(self) -> &'static str {
        match self {
            Self::InvalidOrder => "Invalid order id, SKU or quantity",
            Self::UnknownProduct => "Product was not found",
            Self::InsufficientStock => "Insufficient stock",
            Self::OrderConflict => "Order id is already in use with different details",
            Self::Unavailable => "Inventory service is unavailable",
            Self::Storage => "Inventory storage failure",
        }
    }
}
