use axum::{
    Router,
    http::StatusCode,
    routing::{
        get,
        post,
    },
};
use color_eyre::eyre::eyre;
use sqlx::postgres::PgPoolOptions;
use std::{
    sync::Arc,
    time::Duration,
};
use tower_http::trace::TraceLayer;
use tracing::info;
use tracing_subscriber::EnvFilter;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    crud::{
        create_order,
        delete_order,
        read_order,
        read_product,
        read_products,
        update_order,
    },
    repository::{
        OrderRepository,
        PgOrderRepository,
        PgProductRepository,
        ProductRepository,
    },
    signal::MessageBroker,
};

mod crud;
mod entity;
mod flags;
mod outbox;
mod repository;
mod reservation;
mod signal;

#[derive(Clone)]
pub struct App {
    order_repository: Arc<dyn OrderRepository>,
    product_repository: Arc<dyn ProductRepository>,
    signal: Arc<MessageBroker>,
    features: flags::FeatureFlags,
}

#[utoipa::path(
    get,
    path = "/health/orders",
    tag = "health",
    responses(
        (status = 200, description = "Service is healthy"),
    ),
)]
async fn health() -> StatusCode {
    StatusCode::OK
}

#[derive(OpenApi)]
#[openapi(
    paths(
        health,
        crud::create_order,
        crud::delete_order,
        crud::read_order,
        crud::read_product,
        crud::read_products,
        crud::update_order,
        flags::get_features,
        flags::update_features,
    ),
    tags(
        (name = "orders", description = "Order management endpoints"),
        (name = "products", description = "Product catalog endpoints"),
        (name = "features", description = "Runtime feature flag endpoints"),
        (name = "health", description = "Health check endpoint"),
    ),
)]
struct ApiDoc;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .or_else(|_| {
                    EnvFilter::try_new("order_service=trace,tower_http=trace")
                })
                .unwrap(),
        )
        .init();

    let db_connection = std::env::var("DATABASE_URL")?;
    let db_pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_connection)
        .await?;

    let reservation_pool = db_pool.clone();
    let stream_pool = db_pool.clone();
    let order_repository: Arc<dyn OrderRepository> =
        Arc::new(PgOrderRepository::new(db_pool.clone()));
    let product_repository: Arc<dyn ProductRepository> =
        Arc::new(PgProductRepository::new(db_pool));

    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_millis(500));
        loop {
            ticker.tick().await;
            match reservation::reserve_one(&reservation_pool).await {
                Ok(true) => tracing::info!("reserved one order from the outbox"),
                Ok(false) => {}
                Err(error) => {
                    tracing::warn!(%error, "could not reserve order from the outbox");
                }
            }
        }
    });

    let signal = Arc::new(signal::try_connect().await?);

    tokio::spawn(async move {
        if let Err(error) = signal::consume(stream_pool).await {
            tracing::warn!(%error, "RabbitMQ consumer stopped");
        }
    });

    let features = flags::FeatureFlags::from_env();

    tracing::info!(
        flags = ?features.snapshot(),
        "runtime feature flags loaded"
    );

    let state = App {
        order_repository,
        product_repository,
        signal,
        features,
    };

    let app = Router::new()
        .merge(
            SwaggerUi::new("/swagger-ui")
                .url("/api-docs/openapi.json", ApiDoc::openapi()),
        )
        .route("/orders", post(create_order))
        .route(
            "/orders/{id}",
            get(read_order).patch(update_order).delete(delete_order),
        )
        .route("/products", get(read_products))
        .route("/products/{id}", get(read_product))
        .route(
            "/features",
            get(flags::get_features).patch(flags::update_features),
        )
        .route("/health", get(health))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    info!("Server running on http://0.0.0.0:3000");
    axum::serve(listener, app).await.map_err(|e| eyre!(e))
}
