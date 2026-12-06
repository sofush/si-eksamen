use axum::{
    Router,
    routing::post,
};
use color_eyre::eyre::eyre;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;

use crate::{
    crud::create_order,
    repository::{
        OrderRepository,
        PgOrderRepository,
        PgProductRepository,
        ProductRepository,
    },
};

mod crud;
mod entity;
mod repository;

#[derive(Clone)]
pub struct App {
    order_repository: Arc<dyn OrderRepository>,
    product_repository: Arc<dyn ProductRepository>,
}

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    let db_connection = std::env::var("DATABASE_URL")?;
    let db_pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_connection)
        .await?;

    let order_repository: Arc<dyn OrderRepository> =
        Arc::new(PgOrderRepository::new(db_pool.clone()));
    let product_repository: Arc<dyn ProductRepository> =
        Arc::new(PgProductRepository::new(db_pool));

    let state = App {
        order_repository,
        product_repository,
    };

    let app = Router::new()
        .route("/orders", post(create_order))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.map_err(|e| eyre!(e))
}
