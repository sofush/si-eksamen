use serde::{
    Deserialize,
    Serialize,
};

#[derive(Debug, Clone, Deserialize)]
pub struct Product {
    pub id: i32,
    pub name: String,
    pub price: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: i32,
    pub cancelled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderLine {
    pub id: i32,
    pub order: i32,
    pub product: i32,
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
