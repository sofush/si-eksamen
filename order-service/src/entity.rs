use serde::{
    Deserialize,
    Serialize,
};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct Product {
    pub id: i32,
    pub name: String,
    pub price: f64,
    pub stock: i32,
}

#[derive(Debug, Deserialize)]
pub struct ProductQuery {
    pub from: Option<i32>,
    pub limit: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DisplayOrder {
    pub id: i32,
    pub cancelled: bool,
    pub order_lines: Vec<DisplayOrderLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DisplayOrderLine {
    pub product: i32,
    pub quantity: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct Order {
    pub id: i32,
    pub cancelled: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateOrder {
    pub cancelled: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateOrder {
    pub products: Vec<CreateOrderLine>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateOrderLine {
    pub product: i32,
    pub quantity: u32,
}
