use sqlx::{
    Postgres,
    Transaction,
};

pub async fn insert(
    transaction: &mut Transaction<'_, Postgres>,
    order_id: i32,
) -> sqlx::Result<i64> {
    let (id,) = sqlx::query_as::<_, (i64,)>(
        r#"
        INSERT INTO outbox (order_id)
        VALUES ($1)
        RETURNING id
        "#,
    )
    .bind(order_id)
    .fetch_one(&mut **transaction)
    .await?;

    Ok(id)
}
