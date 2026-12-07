use axum::{
    Json,
    extract::{
        Path,
        State,
    },
    http::StatusCode,
    response::IntoResponse,
};
use serde_json::json;
use utoipa::ToSchema;

use crate::{
    App,
    entity::{
        CreateOrder,
        DisplayOrder,
        Order,
    },
};

use serde::Serialize;

#[derive(Serialize, ToSchema)]
struct ErrorResponse {
    pub error: String,
}

#[utoipa::path(
    post,
    path = "/orders",
    tag = "orders",
    request_body = CreateOrder,
    responses(
        (
            status = 201,
            description = "Order created successfully",
            body = Order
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
    let res = state.order_repository.create(new_order).await;

    match res {
        Ok(order) => (StatusCode::CREATED, Json(order)).into_response(),
        Err(e) => {
            let status_code = handle_db_error(e);
            let json = Json(ErrorResponse {
                error: "could not create order".to_string(),
            });
            (status_code, json).into_response()
        }
    }
}

#[utoipa::path(
    get,
    path = "/orders/{id}",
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
