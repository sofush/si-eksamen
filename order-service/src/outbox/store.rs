use sqlx::{
    Postgres,
    Transaction,
};

use crate::signal::OrderEvent;

pub async fn insert(
    transaction: &mut Transaction<'_, Postgres>,
    event: &OrderEvent,
) -> sqlx::Result<i64> {
    let payload = serde_json::to_string(event)
        .map_err(|error| sqlx::Error::Encode(Box::new(error)))?;

    let (id,) = sqlx::query_as::<_, (i64,)>(
        r#"
        INSERT INTO outbox (aggregate_type, aggregate_id, event_type, payload)
        VALUES ($1, $2, $3, $4::jsonb)
        RETURNING id
        "#,
    )
    .bind(event.aggregate_type())
    .bind(event.aggregate_id())
    .bind(event.event_type())
    .bind(payload)
    .fetch_one(&mut **transaction)
    .await?;

    Ok(id)
}
