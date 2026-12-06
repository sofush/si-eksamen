use axum::{
    Json,
    Router,
    extract::State,
    http::StatusCode,
    routing::get,
};
use std::sync::Arc;
use tokio::sync::Mutex;

async fn create_order(
    State(state): State<AppState>,
    Json(payload): Json<CreateOrder>,
) -> (StatusCode, Json<Order>) {
}

async fn get_orders(State(state): State<AppState>) -> Json<Vec<Order>> {}

#[tokio::main]
async fn main() {
    let state: AppState = Arc::new(Mutex::new(Vec::new()));

    let app = Router::new()
        .route("/orders", get(get_orders).post(create_order))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
