use axum::{
    Json,
    Router,
    extract::State,
    http::StatusCode,
    routing::get,
};
use color_eyre::eyre::eyre;

use crate::entity::{
    CreateOrder,
    Order,
};

mod entity;

#[derive(Default, Debug, Clone)]
pub struct App {
    // db: sqlx::PgPool,
}

async fn create_order(
    State(state): State<App>,
    Json(payload): Json<CreateOrder>,
) -> (StatusCode, Json<Order>) {
    todo!()
}

async fn get_orders(State(state): State<App>) -> Json<Vec<Order>> {
    todo!()
}

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    let state = App::default();

    let app = Router::new()
        .route("/orders", get(get_orders).post(create_order))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.map_err(|e| eyre!(e))
}
