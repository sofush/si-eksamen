use serde::{
    Deserialize,
    Serialize,
};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize)]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub price: f64,
}

pub type Order = Vec<OrderLine>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderLine {
    pub id: Uuid,
    pub product: Uuid,
    pub quantity: u32,
}

#[derive(Debug, Deserialize)]
pub struct CreateOrder {
    pub products: Vec<CreateOrderLine>,
}

#[derive(Debug, Deserialize)]
pub struct CreateOrderLine {
    pub product: String,
    pub quantity: u32,
}
