use async_trait::async_trait;

use crate::{
    entity::{
        CreateOrder,
        DisplayOrder,
        DisplayOrderLine,
        Order,
        Product,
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

    async fn get_by_id(&self, id: i32) -> sqlx::Result<DisplayOrder> {
        let order = sqlx::query_as::<_, Order>(
            "SELECT id, cancelled FROM orders WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        let order_lines = sqlx::query_as::<_, (i32, i32)>(
            "SELECT product_id, quantity FROM order_lines WHERE order_id = $1 ORDER BY id",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|(product, quantity)| DisplayOrderLine {
            product,
            quantity: quantity as u32,
        })
        .collect();

        Ok(DisplayOrder {
            id: order.id,
            cancelled: order.cancelled,
            order_lines,
        })
    }

    async fn update_order(
        &self,
        id: i32,
        cancelled: bool,
    ) -> sqlx::Result<Order> {
        sqlx::query_as::<_, Order>(
            "UPDATE orders SET cancelled = $1 WHERE id = $2 RETURNING id, cancelled",
        )
        .bind(cancelled)
        .bind(id)
        .fetch_one(&self.pool)
        .await
    }

    async fn delete(&self, id: i32) -> sqlx::Result<bool> {
        let result = sqlx::query("DELETE FROM orders WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}

#[async_trait]
impl ProductRepository for PgProductRepository {
    async fn get_by_id(&self, id: i32) -> sqlx::Result<Product> {
        todo!()
    }

    async fn get_many(
        &self,
        from_id: i32,
        limit: i32,
    ) -> sqlx::Result<Vec<Product>> {
        todo!()
    }
}
