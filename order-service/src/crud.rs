use axum::{
    Json,
    extract::{
        Path,
        Query,
        State,
    },
    http::StatusCode,
    response::IntoResponse,
};
use utoipa::ToSchema;

use crate::{
    App,
    entity::{
        CreateOrder,
        DisplayOrder,
        Order,
        Product,
        ProductQuery,
        UpdateOrder,
    },
    signal::OrderEvent,
};

use serde::Serialize;

#[derive(Serialize, ToSchema)]
struct ErrorResponse {
    pub error: String,
}

#[utoipa::path(
    post,
    path = "/api/orders",
    tag = "orders",
    request_body = CreateOrder,
    responses(
        (
            status = 201,
            description = "Order created successfully",
            body = DisplayOrder
        ),
        (
            status = 400,
            description = "Invalid request or database constraint violation",
            body = ErrorResponse
        ),
        (
            status = 500,
            description = "Internal server error",
            body = ErrorResponse
        ),
    ),
)]
pub async fn create_order(
    State(state): State<App>,
    Json(new_order): Json<CreateOrder>,
) -> impl IntoResponse {
    let flags = state.features.snapshot();
    let line_count = new_order.products.len();

    tracing::info!(
        outbox = flags.outbox,
        skip_events = flags.skip_events,
        line_count,
        "creating order"
    );

    let res = if flags.outbox {
        state.order_repository.create_with_outbox(new_order).await
    } else {
        state.order_repository.create(new_order).await
    };

    match res {
        Ok(order) => {
            let event = OrderEvent::OrderPlaced { order_id: order.id };

            if flags.outbox {
                tracing::info!(
                    order_id = order.id,
                    "order and reservation request committed transactionally to the outbox"
                );
            }

            if flags.skip_events {
                tracing::warn!(
                    order_id = order.id,
                    outbox = flags.outbox,
                    "SKIP_EVENTS feature flag is enabled: OrderPlaced event intentionally not published to message queue"
                );
            }

            let publish_directly = !flags.outbox && !flags.skip_events;

            if publish_directly {
                match state.signal.publish(&event).await {
                    Ok(()) => {
                        tracing::info!(
                            order_id = order.id,
                            "OrderPlaced event published to message queue"
                        );
                    }
                    Err(error) => {
                        tracing::error!(
                            order_id = order.id,
                            %error,
                            "order committed to database but OrderPlaced event publication failed"
                        );

                        let json = Json(ErrorResponse {
                            error: "could not publish order event".to_string(),
                        });
                        return (StatusCode::INTERNAL_SERVER_ERROR, json)
                            .into_response();
                    }
                }
            } else if flags.outbox && !flags.skip_events {
                tracing::info!(
                    order_id = order.id,
                    "outbox-only mode: reservation worker will process the outbox row"
                );
            }

            (StatusCode::CREATED, Json(order)).into_response()
        }
        Err(error) => {
            tracing::error!(
                %error,
                outbox = flags.outbox,
                "order transaction failed and was rolled back"
            );

            let status_code = handle_db_error(error);
            let json = Json(ErrorResponse {
                error: "could not create order".to_string(),
            });
            (status_code, json).into_response()
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/orders/{id}",
    tag = "orders",
    params(
        ("id" = i32, Path, description = "Order ID")
    ),
    responses(
        (
            status = 200,
            description = "Order retrieved successfully",
            body = DisplayOrder
        ),
        (
            status = 404,
            description = "Order not found",
            body = ErrorResponse
        ),
        (
            status = 500,
            description = "Internal server error",
            body = ErrorResponse
        ),
    ),
)]
pub async fn read_order(
    State(state): State<App>,
    Path(order_id): Path<i32>,
) -> impl IntoResponse {
    let res = state.order_repository.get_by_id(order_id).await;

    match res {
        Ok(order) => (StatusCode::OK, Json(order)).into_response(),
        Err(e) => {
            let status_code = handle_db_error(e);
            let json = Json(ErrorResponse {
                error: "could not find order".to_string(),
            });
            (status_code, json).into_response()
        }
    }
}

#[utoipa::path(
    patch,
    path = "/api/orders/{id}",
    tag = "orders",
    params(
        ("id" = i32, Path, description = "Order ID")
    ),
    request_body = UpdateOrder,
    responses(
        (
            status = 200,
            description = "Order updated successfully",
            body = Order
        ),
        (
            status = 404,
            description = "Order not found",
            body = ErrorResponse
        ),
        (
            status = 500,
            description = "Internal server error",
            body = ErrorResponse
        ),
    ),
)]
pub async fn update_order(
    State(state): State<App>,
    Path(order_id): Path<i32>,
    Json(update): Json<UpdateOrder>,
) -> impl IntoResponse {
    let res = state
        .order_repository
        .update_order(order_id, update.cancelled)
        .await;

    match res {
        Ok(order) => (StatusCode::OK, Json(order)).into_response(),
        Err(e) => {
            let status_code = handle_db_error(e);
            let json = Json(ErrorResponse {
                error: "could not update order".to_string(),
            });
            (status_code, json).into_response()
        }
    }
}

#[utoipa::path(
    delete,
    path = "/api/orders/{id}",
    tag = "orders",
    params(
        ("id" = i32, Path, description = "Order ID")
    ),
    responses(
        (
            status = 204,
            description = "Order deleted successfully"
        ),
        (
            status = 404,
            description = "Order not found",
            body = ErrorResponse
        ),
        (
            status = 500,
            description = "Internal server error",
            body = ErrorResponse
        ),
    ),
)]
pub async fn delete_order(
    State(state): State<App>,
    Path(order_id): Path<i32>,
) -> impl IntoResponse {
    let res = state.order_repository.delete(order_id).await;

    match res {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => {
            let json = Json(ErrorResponse {
                error: "could not find order".to_string(),
            });
            (StatusCode::NOT_FOUND, json).into_response()
        }
        Err(e) => {
            let status_code = handle_db_error(e);
            let json = Json(ErrorResponse {
                error: "could not delete order".to_string(),
            });
            (status_code, json).into_response()
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/products/{id}",
    tag = "products",
    params(
        ("id" = i32, Path, description = "Product ID")
    ),
    responses(
        (
            status = 200,
            description = "Product retrieved successfully",
            body = Product
        ),
        (
            status = 404,
            description = "Product not found",
            body = ErrorResponse
        ),
        (
            status = 500,
            description = "Internal server error",
            body = ErrorResponse
        ),
    ),
)]
pub async fn read_product(
    State(state): State<App>,
    Path(product_id): Path<i32>,
) -> impl IntoResponse {
    let res = state.product_repository.get_by_id(product_id).await;

    match res {
        Ok(product) => (StatusCode::OK, Json(product)).into_response(),
        Err(e) => {
            let status_code = handle_db_error(e);
            let json = Json(ErrorResponse {
                error: "could not find product".to_string(),
            });
            (status_code, json).into_response()
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/products",
    tag = "products",
    params(
        ("from" = Option<i32>, Query, description = "First product id to include (default 0)"),
        ("limit" = Option<i32>, Query, description = "Maximum products to return (default 10)"),
    ),
    responses(
        (
            status = 200,
            description = "Products retrieved successfully",
            body = Vec<Product>
        ),
        (
            status = 400,
            description = "Invalid query parameters",
            body = ErrorResponse
        ),
        (
            status = 500,
            description = "Internal server error",
            body = ErrorResponse
        ),
    ),
)]
pub async fn read_products(
    State(state): State<App>,
    Query(query): Query<ProductQuery>,
) -> impl IntoResponse {
    let from = query.from.unwrap_or(0);
    let limit = query.limit.unwrap_or(10);

    if from < 0 || limit < 0 {
        let json = Json(ErrorResponse {
            error: "from and limit must be non-negative".to_string(),
        });
        return (StatusCode::BAD_REQUEST, json).into_response();
    }

    let res = state.product_repository.get_many(from, limit).await;

    match res {
        Ok(products) => (StatusCode::OK, Json(products)).into_response(),
        Err(e) => {
            let status_code = handle_db_error(e);
            let json = Json(ErrorResponse {
                error: "could not list products".to_string(),
            });
            (status_code, json).into_response()
        }
    }
}

fn handle_db_error(error: sqlx::Error) -> StatusCode {
    use sqlx::Error;

    match error {
        Error::RowNotFound => {
            eprintln!("No matching row");
            return StatusCode::NOT_FOUND;
        }
        Error::Database(db_err) => {
            eprintln!("Database error: {}", db_err);
            eprintln!("Error code: {:?}", db_err.code());
            eprintln!("Constraint: {:?}", db_err.constraint());

            if let Some(code) = db_err.code()
                && (code.starts_with("22") || code.starts_with("23"))
            {
                return StatusCode::BAD_REQUEST;
            }
        }
        Error::PoolTimedOut => {
            eprintln!("Timed out waiting for a connection");
        }
        Error::PoolClosed => {
            eprintln!("Connection pool is closed");
        }
        other => {
            eprintln!("SQLx error: {:?}", other);
        }
    }

    StatusCode::INTERNAL_SERVER_ERROR
}
