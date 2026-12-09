use async_trait::async_trait;

use crate::{
    entity::{
        CreateOrder,
        DisplayOrder,
        DisplayOrderLine,
        Order,
        Product,
    },
    outbox,
    repository::{
        OrderRepository,
        ProductRepository,
    },
    signal::OrderEvent,
};

pub struct PgOrderRepository {
    pool: sqlx::PgPool,
}

impl PgOrderRepository {
    pub fn new(pool: sqlx::PgPool) -> Self {
        Self { pool }
    }

    async fn create_inner(
        &self,
        order: CreateOrder,
        write_outbox: bool,
    ) -> sqlx::Result<DisplayOrder> {
        let mut tx = self.pool.begin().await?;

        let created = sqlx::query_as::<_, Order>(
            "INSERT INTO orders DEFAULT VALUES RETURNING id, cancelled",
        )
        .fetch_one(&mut *tx)
        .await?;

        let mut order_lines = Vec::with_capacity(order.products.len());

        for (i, line) in order.products.into_iter().enumerate() {
            sqlx::query(
                "INSERT INTO order_lines (order_id, \"index\", product_id, quantity) \
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(created.id)
            .bind(i as i32 + 1)
            .bind(line.product)
            .bind(line.quantity as i32)
            .execute(&mut *tx)
            .await?;

            order_lines.push(DisplayOrderLine {
                product: line.product,
                quantity: line.quantity,
            });
        }

        let outbox_id = if write_outbox {
            let event = OrderEvent::OrderPlaced {
                order_id: created.id,
            };
            Some(outbox::insert(&mut tx, &event).await?)
        } else {
            None
        };

        tx.commit().await?;

        tracing::info!(
            order_id = created.id,
            ?outbox_id,
            "order transaction committed"
        );

        Ok(DisplayOrder {
            id: created.id,
            cancelled: created.cancelled,
            order_lines,
        })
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
    async fn create(&self, order: CreateOrder) -> sqlx::Result<DisplayOrder> {
        self.create_inner(order, false).await
    }

    async fn create_with_outbox(
        &self,
        order: CreateOrder,
    ) -> sqlx::Result<DisplayOrder> {
        self.create_inner(order, true).await
    }

    async fn get_by_id(&self, id: i32) -> sqlx::Result<DisplayOrder> {
        let order = sqlx::query_as::<_, Order>(
            "SELECT id, cancelled FROM orders WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        let order_lines = sqlx::query_as::<_, (i32, i32)>(
            "SELECT product_id, quantity FROM order_lines WHERE order_id = $1 ORDER BY \"index\"",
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
        sqlx::query_as::<_, Product>(
            "SELECT id, name, price FROM products WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
    }

    async fn get_many(
        &self,
        from_id: i32,
        limit: i32,
    ) -> sqlx::Result<Vec<Product>> {
        sqlx::query_as::<_, Product>(
            "SELECT id, name, price FROM products WHERE id >= $1 ORDER BY id LIMIT $2",
        )
        .bind(from_id)
        .bind(i64::from(limit))
        .fetch_all(&self.pool)
        .await
    }
}
