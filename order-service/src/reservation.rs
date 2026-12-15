use sqlx::{
    PgPool,
    Postgres,
    Transaction,
};

pub async fn reserve_one(pool: &PgPool) -> sqlx::Result<bool> {
    let mut tx = pool.begin().await?;

    let Some((outbox_id, order_id)) = pending_order(&mut tx).await? else {
        tx.commit().await?;
        return Ok(false);
    };

    let reserved = reserve_order_in_tx(&mut tx, order_id).await?;

    sqlx::query("UPDATE outbox SET resolved_at = NOW() WHERE id = $1")
        .bind(outbox_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;
    Ok(reserved)
}

pub async fn reserve_order(pool: &PgPool, order_id: i32) -> sqlx::Result<bool> {
    let mut tx = pool.begin().await?;
    let reserved = reserve_order_in_tx(&mut tx, order_id).await?;
    tx.commit().await?;
    Ok(reserved)
}

async fn reserve_order_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    order_id: i32,
) -> sqlx::Result<bool> {
    let cancelled: Option<bool> =
        sqlx::query_scalar("SELECT cancelled FROM orders WHERE id = $1")
            .bind(order_id)
            .fetch_optional(&mut **tx)
            .await?;

    if cancelled.unwrap_or(true) {
        return Ok(false);
    }

    let reservation = sqlx::query(
        "INSERT INTO reservations (order_id) VALUES ($1) \
         ON CONFLICT (order_id) DO NOTHING",
    )
    .bind(order_id)
    .execute(&mut **tx)
    .await?;

    if reservation.rows_affected() == 0 {
        return Ok(false);
    }

    let lines = sqlx::query_as::<_, (i32, i32)>(
        r#"
        SELECT order_lines.product_id, order_lines.quantity
        FROM order_lines
        WHERE order_lines.order_id = $1
        "#,
    )
    .bind(order_id)
    .fetch_all(&mut **tx)
    .await?;

    for (product_id, quantity) in lines {
        let result = sqlx::query(
            "UPDATE products \
             SET stock = stock - $1 \
             WHERE id = $2 AND stock >= $1",
        )
        .bind(quantity)
        .bind(product_id)
        .execute(&mut **tx)
        .await?;

        if result.rows_affected() != 1 {
            return Err(sqlx::Error::Protocol(format!(
                "insufficient stock for product {product_id}"
            )));
        }
    }

    Ok(true)
}

async fn pending_order(
    tx: &mut Transaction<'_, Postgres>,
) -> sqlx::Result<Option<(i64, i32)>> {
    sqlx::query_as::<_, (i64, i32)>(
        r#"
        SELECT id, order_id
        FROM outbox
        WHERE resolved_at IS NULL
        ORDER BY id
        FOR UPDATE SKIP LOCKED
        LIMIT 1
        "#,
    )
    .fetch_optional(&mut **tx)
    .await
}
