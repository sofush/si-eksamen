CREATE TABLE IF NOT EXISTS outbox (
    id BIGSERIAL PRIMARY KEY,
    order_id INTEGER NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    resolved_at TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS outbox_unresolved_idx
    ON outbox (id)
    WHERE resolved_at IS NULL;
