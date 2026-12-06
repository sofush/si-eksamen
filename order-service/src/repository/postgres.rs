use async_trait::async_trait;

use crate::{
    entity::{
        CreateOrder,
        Order,
    },
    repository::{
        OrderRepository,
        ProductRepository,
    },
};

pub struct PgOrderRepository {
    pool: sqlx::PgPool,
}

impl PgOrderRepository {
    pub fn new(pool: sqlx::PgPool) -> Self {
        Self { pool }
    }
}

pub struct PgProductRepository {
    pool: sqlx::PgPool,
}

impl PgProductRepository {
    pub fn new(pool: sqlx::PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl OrderRepository for PgOrderRepository {
    async fn create(&self, order: CreateOrder) -> sqlx::Result<Order> {
        todo!()
    }

    async fn get_by_id(&self, id: i32) -> sqlx::Result<Order> {
        todo!()
    }

    async fn get_many(
        &self,
        from_id: i32,
        limit: i32,
    ) -> sqlx::Result<Vec<Order>> {
        todo!()
    }

    async fn cancel_order(&self, id: i32) -> sqlx::Result<Vec<Order>> {
        todo!()
    }

    async fn delete(&self, id: i32) -> sqlx::Result<bool> {
        todo!()
    }
}

#[async_trait]
impl ProductRepository for PgProductRepository {
    async fn get_by_id(&self, id: i32) -> sqlx::Result<Order> {
        todo!()
    }

    async fn get_many(
        &self,
        from_id: i32,
        limit: i32,
    ) -> sqlx::Result<Vec<Order>> {
        todo!()
    }
}
