mod postgres;

use async_trait::async_trait;

pub use postgres::PgOrderRepository;
pub use postgres::PgProductRepository;

use crate::entity::{
    CreateOrder,
    DisplayOrder,
    Order,
};

#[async_trait]
pub trait OrderRepository: Send + Sync {
    async fn create(&self, order: CreateOrder) -> sqlx::Result<Order>;

    async fn get_by_id(&self, id: i32) -> sqlx::Result<DisplayOrder>;

    async fn get_many(
        &self,
        from_id: i32,
        limit: i32,
    ) -> sqlx::Result<Vec<Order>>;

    async fn cancel_order(&self, id: i32) -> sqlx::Result<Vec<Order>>;

    async fn delete(&self, id: i32) -> sqlx::Result<bool>;
}

#[async_trait]
pub trait ProductRepository: Send + Sync {
    async fn get_by_id(&self, id: i32) -> sqlx::Result<Order>;

    async fn get_many(
        &self,
        from_id: i32,
        limit: i32,
    ) -> sqlx::Result<Vec<Order>>;
}
