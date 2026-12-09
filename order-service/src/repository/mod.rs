mod postgres;

use async_trait::async_trait;

pub use postgres::PgOrderRepository;
pub use postgres::PgProductRepository;

use crate::entity::Product;
use crate::entity::{
    CreateOrder,
    DisplayOrder,
    Order,
};

#[async_trait]
pub trait OrderRepository: Send + Sync {
    async fn create(&self, order: CreateOrder) -> sqlx::Result<DisplayOrder>;

    async fn create_with_outbox(
        &self,
        order: CreateOrder,
    ) -> sqlx::Result<DisplayOrder>;

    async fn get_by_id(&self, id: i32) -> sqlx::Result<DisplayOrder>;

    async fn update_order(
        &self,
        id: i32,
        cancelled: bool,
    ) -> sqlx::Result<Order>;

    async fn delete(&self, id: i32) -> sqlx::Result<bool>;
}

#[async_trait]
pub trait ProductRepository: Send + Sync {
    async fn get_by_id(&self, id: i32) -> sqlx::Result<Product>;

    async fn get_many(
        &self,
        from_id: i32,
        limit: i32,
    ) -> sqlx::Result<Vec<Product>>;
}
