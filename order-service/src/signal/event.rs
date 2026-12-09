use serde::{
    Deserialize,
    Serialize,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum OrderEvent {
    OrderPlaced { order_id: i32 },
}

impl OrderEvent {
    pub fn event_type(&self) -> &'static str {
        match self {
            Self::OrderPlaced { .. } => "order_placed",
        }
    }

    pub fn aggregate_type(&self) -> &'static str {
        match self {
            Self::OrderPlaced { .. } => "order",
        }
    }

    pub fn aggregate_id(&self) -> String {
        match self {
            Self::OrderPlaced { order_id } => order_id.to_string(),
        }
    }
}
